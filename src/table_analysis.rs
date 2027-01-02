//! Decides how the tables are laid out in spatial braille (see `spatial_braille.rs`).
//!
//! A braille rule looks at one element at a time, but what a table is and what its parts are depends upon the whole table.
//! So [`mark_tables`] looks at each table once, before the rules are used, and writes what it finds on the elements:
//!
//! | attribute          | on                   | value                                                                                 |
//! |--------------------|----------------------|---------------------------------------------------------------------------------------|
//! | `data-table-kind`  | `mtable`             | "matrix", "lines", or "table" (see [`Table::kind`]); nothing if it isn't laid out     |
//! |                    |                      | "labeled" if it is only there for a label (see [`labeled_row`])                       |
//! | `data-table-fence` | `mo` next to a table | "left" or "right" if it is a grouping symbol of the table                              |
//! | `data-row-kind`    | row                  | "heading" or "total"                                                                  |
//! | `data-entry-kind`  | `mtd`                | "blank" or "number"                                                                   |
//! | `data-entry-align` | `mtd`                | "left", "center", "right", or "decimalpoint"                                          |
//! | `data-entry-join`  | `mtd`                | how its column goes with the one before it in a line of math (see [`Join`])           |
//! | `data-hide-bold`   | `mtd`                | "true" if it is only bold because it is a heading                                     |
//! | `data-covered-...` | `mtd`                | how many columns next to it are covered by another entry (see [`Table::mark_entries`]) |
//!
//! MathML doesn't say what a table is for or which rows have the headings or totals, so this goes by what it looks like in print.
//! The author can say what it is with an `intent` property.
#![allow(clippy::needless_return)]

use sxd_document_no_unsafe::dom::Element;
use sxd_document_no_unsafe::as_str;
use crate::canonicalize::{as_text, get_parent, mathml_element_children, name};
use crate::definitions::BRAILLE_DEFINITIONS;
use crate::xpath_functions::{has_visible_table_line, is_leaf, TableLineAxis};

/// Mark the tables that are laid out (see the comment at the start of the file) and remove the marks from an earlier call.
/// Only the tables at the top level of the math are laid out. If `is_spatial` is false, none are.
pub fn mark_tables(mathml: Element, is_spatial: bool) {
    let mut elements = vec![];
    add_top_level_elements(mathml, &mut elements);
    for element in &elements {
        set_mark(*element, "data-table-kind", None);
        set_mark(*element, "data-table-fence", None);
    }
    if !is_spatial {
        return;
    }
    for (i, element) in elements.iter().enumerate() {
        if labeled_row(*element).is_some() {
            set_mark(*element, "data-table-kind", Some("labeled"));
            Table::new(*element).mark_joins();
        } else if name(*element) == "mtable" {
            Table::new(*element).mark(is_on_own_lines(&elements[..i], &elements[i+1..]));
        }
    }

    /// The elements that aren't inside of anything but mrows or a table that is only there for a label
    fn add_top_level_elements<'a>(parent: Element<'a>, result: &mut Vec<Element<'a>>) {
        for child in mathml_element_children(parent) {
            if name(child) == "mrow" {
                add_top_level_elements(child, result);
            } else {
                result.push(child);
                if let Some(row) = labeled_row(child) {
                    mathml_element_children(row).into_iter().skip(1).for_each(|mtd| add_top_level_elements(mtd, result));
                }
            }
        }
    }

    /// A table of data is on lines of its own, so only text or an item number ("1.") can be before it, and only text or
    /// punctuation can be after it.
    fn is_on_own_lines(before: &[Element], after: &[Element]) -> bool {
        let before = match before {
            [number, rest @ ..] if name(*number) == "mn" && as_text(*number).ends_with('.') => rest,
            _ => before,
        };
        let after = match after {
            [rest @ .., sign] if name(*sign) == "mo" && matches!(as_str!(as_text(*sign)), "." | "," | ";" | ":") => rest,
            _ => after,
        };
        return before.iter().chain(after).all(|element| name(*element) == "mtext" || is_leaf(*element) && as_text(*element) == "\u{2062}");
    }
}

/// If a table has only one row and that row has a label, the table is there for the label (e.g., MathJax does this for TeX's "\tag").
/// What it has is laid out as if it weren't in a table. Returns the row.
fn labeled_row(table: Element) -> Option<Element> {
    if name(table) != "mtable" {
        return None;
    }
    return match mathml_element_children(table).as_slice() {
        [row] if name(*row) == "mlabeledtr" && mathml_element_children(*row).len() > 1 => Some(*row),
        _ => None,
    };
}

/// Set the attribute or remove it if there isn't a value
fn set_mark(element: Element, attr: &str, value: Option<&str>) {
    if let Some(value) = value {
        element.set_attribute_value(attr, value);
    } else {
        element.remove_attribute(attr);
    }
}

/// How two entries next to each other in a row go together. The order matters: the most significant one in any row says how
/// the columns go together.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Join {
    /// They are different things (e.g., a value and its condition)
    Separate,
    /// The second one is a number with a sign: a term if it is known that the rows are equations; otherwise, it is an entry
    SignedNumber,
    /// They are parts of an expression that is split at an operation sign (e.g., columns for "2x", "+", "3y")
    Operation,
    /// They are parts of an equation that is split at its comparison sign (e.g., TeX's "x + y &= 2")
    Comparison,
}

impl Join {
    fn new(previous: &[Element], entry: &[Element]) -> Join {
        let is_split_at = |is_sign: fn(Element) -> bool| previous.last().into_iter().chain(entry.first()).any(|part| is_sign(*part));
        if is_split_at(is_comparison) {
            return Join::Comparison;
        }
        if !is_split_at(is_operation) {
            return Join::Separate;
        }
        return match entry {
            _ if previous.last().is_some_and(|part| is_operation(*part)) => Join::Operation,
            [_, number] if name(*number) == "mn" || is_leaf(*number) && as_text(*number) == "∞" => Join::SignedNumber,
            // "-1 < x" is a condition, but "-3y" is a term in the column after "2x"
            [sign, rest @ ..] if matches!(as_str!(as_text(*sign)), "-" | "−") && rest.iter().any(|part| is_comparison(*part)) => Join::Separate,
            _ => Join::Operation,
        };
    }

    fn mark(self) -> &'static str {
        return match self {
            Join::Separate => "separate",
            Join::SignedNumber | Join::Operation => "operation",
            Join::Comparison => "comparison",
        };
    }
}

/// The first of the properties that is in the author's `intent`
fn intent_property(element: Element, properties: &[&'static str]) -> Option<&'static str> {
    let intent = element.attribute_value("intent")?;
    return intent.split(|ch: char| !(ch.is_alphanumeric() || ch == '-' || ch == '_'))
        .find_map(|word| properties.iter().copied().find(|property| *property == word));
}

/// The arrows that show that a function increases or decreases are entries of a table
fn is_comparison(part: Element) -> bool {
    return name(part) == "mo" && !matches!(as_str!(as_text(part)), "↗" | "↘") && BRAILLE_DEFINITIONS.with(|definitions| {
        return definitions.borrow().get_hashset("NemethComparisonOperators")
                    .is_some_and(|comparison_operators| comparison_operators.contains(as_str!(as_text(part))));
    });
}

fn is_operation(part: Element) -> bool {
    return name(part) == "mo" && matches!(as_str!(as_text(part)), "+" | "-" | "−" | "±" | "∓" | "×" | "⋅" | "·" | "÷");
}

/// An entry of a table and where it is when `columnspan` and `rowspan` are taken into account
struct Entry<'a> {
    mtd: Element<'a>,
    /// What is in the entry without the mrows, invisible operators, and empty elements. Only a sign in this list splits an
    /// equation (e.g., not the "=" under a summation sign).
    parts: Vec<Element<'a>>,
    is_blank: bool,
    is_number: bool,
    is_bold: bool,
    column: usize,
    n_columns: usize,
    n_rows: usize,
    /// How many columns just before this entry are covered by entries of the rows above
    n_covered_before: usize,
}

impl<'a> Entry<'a> {
    fn new(mtd: Element<'a>) -> Entry<'a> {
        let (mut parts, mut leaves) = (vec![], vec![]);
        add_parts(mtd, &mut parts);
        add_leaves(mtd, &mut leaves);
        return Entry {
            mtd, parts,
            is_blank: leaves.is_empty(),
            is_number: leaves.iter().any(|leaf| name(*leaf) == "mn") &&
                       !leaves.iter().any(|leaf| name(*leaf) != "mn" && as_text(*leaf).chars().any(char::is_alphabetic)),
            is_bold: is_bold(&leaves),
            column: 0, n_columns: 1, n_rows: 1, n_covered_before: 0,
        };

        fn add_parts<'a>(parent: Element<'a>, parts: &mut Vec<Element<'a>>) {
            for child in mathml_element_children(parent) {
                if name(child) == "mrow" {
                    add_parts(child, parts);
                } else if !is_empty(child) {
                    parts.push(child);
                }
            }
        }

        fn add_leaves<'a>(parent: Element<'a>, leaves: &mut Vec<Element<'a>>) {
            for child in mathml_element_children(parent) {
                if !is_leaf(child) {
                    add_leaves(child, leaves);
                } else if !is_empty(child) {
                    leaves.push(child);
                }
            }
        }

        fn is_empty(element: Element) -> bool {
            return is_leaf(element) && as_text(element).chars().all(|ch| ch.is_whitespace() || ('\u{2061}'..='\u{2064}').contains(&ch));
        }

        /// True if all of the letters and digits are bold (signs often aren't)
        fn is_bold(leaves: &[Element]) -> bool {
            let mut leaves = leaves.iter().filter(|leaf| as_text(**leaf).chars().any(char::is_alphanumeric)).peekable();
            return leaves.peek().is_some() && leaves.all(|leaf| {
                // canonicalization changes the chars based on 'mathvariant'
                return leaf.attribute_value("mathvariant").is_some_and(|variant| variant.contains("bold")) ||
                       as_text(*leaf).chars().filter(|ch| ch.is_alphanumeric()).all(is_bold_char);
            });
        }

        /// The bold chars in the "Mathematical Alphanumeric Symbols" block
        fn is_bold_char(ch: char) -> bool {
            return matches!(ch, '\u{1D400}'..='\u{1D433}' | '\u{1D468}'..='\u{1D49B}' | '\u{1D4D0}'..='\u{1D503}' | '\u{1D56C}'..='\u{1D59F}' |
                                '\u{1D5D4}'..='\u{1D607}' | '\u{1D63C}'..='\u{1D66F}' | '\u{1D6A8}'..='\u{1D6E1}' | '\u{1D71C}'..='\u{1D7CB}' |
                                '\u{1D7CE}'..='\u{1D7D7}' | '\u{1D7EC}'..='\u{1D7F5}');
        }
    }

    /// True if the entry is just an operation sign
    fn is_lone_operation(&self) -> bool {
        return matches!(self.parts.as_slice(), [sign] if is_operation(*sign));
    }
}

struct Row<'a> {
    row: Element<'a>,
    /// The label of a labeled row isn't an entry
    entries: Vec<Entry<'a>>,
    /// How many columns after the last entry are covered by entries of the rows above
    n_covered_after: usize,
}

struct Table<'a> {
    table: Element<'a>,
    rows: Vec<Row<'a>>,
    n_columns: usize,
    /// The rows that have a line after them (the first row is 1). Column lines aren't used (Braille Formats 11.6.3).
    lines: Vec<usize>,
}

impl<'a> Table<'a> {
    fn new(table: Element<'a>) -> Table<'a> {
        let row_elements = mathml_element_children(table);
        let n_rows = row_elements.len();
        let mut covered: Vec<usize> = vec![];       // for each column, how many more rows are covered by an entry above
        let mut rows = Vec::with_capacity(n_rows);
        for (i_row, row) in row_elements.into_iter().enumerate() {
            let mut entries = vec![];
            let mut new_covered = covered.iter().map(|n| n.saturating_sub(1)).collect::<Vec<usize>>();
            let mut column = 0;
            for mtd in mathml_element_children(row).into_iter().skip(usize::from(name(row) == "mlabeledtr")) {
                let mut entry = Entry::new(mtd);
                entry.n_covered_before = covered.iter().skip(column).take_while(|&&n| n > 0).count();
                column += entry.n_covered_before;
                entry.column = column;
                entry.n_columns = span(mtd, "columnspan").clamp(1, 1000);      // the same limit as in HTML
                entry.n_rows = match span(mtd, "rowspan") {
                    0 => n_rows - i_row,        // the rest of the table
                    n => n.min(n_rows - i_row),
                };
                column += entry.n_columns;
                if new_covered.len() < column {
                    new_covered.resize(column, 0);
                }
                new_covered[entry.column..column].fill(entry.n_rows - 1);
                entries.push(entry);
            }
            let n_covered_after = covered.iter().skip(column).take_while(|&&n| n > 0).count();
            covered = new_covered;
            rows.push(Row { row, entries, n_covered_after });
        }
        // a large columnspan can be used for "all of the columns": a column that no entry starts in doesn't exist
        let n_columns = rows.iter().filter_map(|row| row.entries.last()).map(|entry| entry.column + 1).max().unwrap_or(0);
        for row in &mut rows {
            for entry in &mut row.entries {
                entry.n_columns = entry.n_columns.min(n_columns - entry.column);
            }
            let end = row.entries.last().map_or(0, |entry| entry.column + entry.n_columns);
            row.n_covered_after = row.n_covered_after.min(n_columns - end);
        }
        let lines = (1..n_rows).filter(|&i| has_visible_table_line(table, i, TableLineAxis::Row)).collect();
        return Table { table, rows, n_columns, lines };

        fn span(mtd: Element, attr: &str) -> usize {
            return mtd.attribute_value(attr).and_then(|span| span.trim().parse::<usize>().ok()).unwrap_or(1);
        }
    }

    fn mark(&self, is_on_own_lines: bool) {
        let (left, right) = self.fences();
        let n_headings = self.n_headings();
        let Some(kind) = self.kind(left.is_some(), right.is_some(), n_headings, is_on_own_lines) else {
            return;
        };
        set_mark(self.table, "data-table-kind", Some(kind));
        for (fence, side) in [(left, "left"), (right, "right")] {
            if let Some(fence) = fence {
                set_mark(fence, "data-table-fence", Some(side));
            }
        }
        // the sum of equations can also have a line above it (Nemeth Example 25-75)
        let (n_headings, has_total) = match kind {
            "table" => (n_headings, self.has_total(n_headings) && self.has_numbers(self.rows.len() - 1)),
            "lines" => (0, left.is_none() && right.is_none() && self.has_total(0)),
            _ => (0, false),
        };
        for (i, row) in self.rows.iter().enumerate() {
            let row_kind = if i < n_headings {Some("heading")} else if has_total && i + 1 == self.rows.len() {Some("total")} else {None};
            set_mark(row.row, "data-row-kind", row_kind);
        }
        self.mark_entries(kind, n_headings, has_total);
    }

    /// What the author says the table is
    fn intent_property(&self) -> Option<&'static str> {
        return intent_property(self.table, &["system-of-equations", "lines", "piecewise", "array", "matrix", "determinant"]);
    }

    /// Does the author say that a row continues the equation or expression in the row above it?
    fn has_continued_row(&self) -> bool {
        return self.rows.iter().any(|row| intent_property(row.row, &["continued-row"]).is_some());
    }

    /// Does the author say that each row is an equation (or a part of one)? Then the columns are only there for the alignment.
    /// That isn't so for a piecewise function: a value and its condition are different things. If it isn't marked as one but has
    /// a grouping symbol, a continued row doesn't say which it is.
    fn are_rows_equations(&self) -> bool {
        return match self.intent_property() {
            Some(property) => matches!(property, "system-of-equations" | "lines"),
            None => self.has_continued_row() && self.fences() == (None, None),
        };
    }

    /// Mark how each entry goes with the one before it
    fn mark_joins(&self) {
        let mut joins = self.joins();
        if self.are_rows_equations() {
            self.join_equation_parts(&mut joins);
        }
        for row in &self.rows {
            for (i, entry) in row.entries.iter().enumerate() {
                set_mark(entry.mtd, "data-entry-join", i.checked_sub(1).map(|i| joins[i].mark()));
            }
        }
    }

    /// Join the columns that don't have a sign between them (e.g., a coefficient and its variable) because the only blanks in an
    /// equation are the ones that line it up (NC 25.9, GTM 15.7). Columns stay separate if they are different things:
    /// * there is a comparison sign on both sides, so they are two equations or an equation and its condition
    /// * one of them has the labels of the equations
    fn join_equation_parts(&self, joins: &mut [Join]) {
        // the columns with comparison signs in each row
        let comparisons = self.rows.iter()
            .map(|row| (0..row.entries.len()).filter(|&i| row.entries[i].parts.iter().any(|part| is_comparison(*part))).collect())
            .collect::<Vec<Vec<usize>>>();
        let mut start = 0;      // the first column of the current equation
        for (i, join) in joins.iter_mut().enumerate().filter(|(_, join)| **join == Join::Separate) {
            let is_divided = comparisons.iter().any(|columns| {
                let first = columns.get(columns.partition_point(|&column| column < start));
                return first.is_some_and(|&column| column <= i) && columns.last().is_some_and(|&column| column > i);
            });
            if is_divided || self.rows.iter().any(|row| is_label(row.entries.get(i)) || is_label(row.entries.get(i + 1))) {
                start = i + 1;
            } else {
                *join = Join::Operation;
            }
        }

        fn is_label(entry: Option<&Entry>) -> bool {
            return entry.is_some_and(|entry| intent_property(entry.mtd, &["equation-label"]).is_some());
        }
    }

    /// The marks for the columns that an entry or its neighbors cover (they don't have an entry of their own):
    /// * `data-covered-before`: the columns before the entry that are covered by entries of the rows above
    /// * `data-covered-columns`: the other columns of the entry
    /// * `data-covered-after`: the columns after the last entry of the row that are covered by entries of the rows above
    fn mark_entries(&self, kind: &str, n_headings: usize, has_total: bool) {
        let table_aligns = align_list(self.table);
        self.mark_joins();
        let (are_headings_bold, is_first_column_bold) = self.is_bold_hidden(n_headings);
        for (i_row, row) in self.rows.iter().enumerate() {
            let row_aligns = align_list(row.row);
            let aligns = if row_aligns.is_empty() {&table_aligns} else {&row_aligns};
            for (i, entry) in row.entries.iter().enumerate() {
                let align = align_list(entry.mtd).into_iter().next()
                    .or_else(|| aligns.get(entry.column).or(aligns.last()).cloned())
                    .filter(|align| matches!(align.as_str(), "left" | "right" | "decimalpoint"))
                    .unwrap_or_else(|| "center".to_string());
                let is_last = i + 1 == row.entries.len();
                let is_bold_hidden = if i_row < n_headings {are_headings_bold} else {is_first_column_bold && entry.column == 0};
                set_mark(entry.mtd, "data-entry-kind", if entry.is_blank {Some("blank")} else if entry.is_number {Some("number")} else {None});
                // numbers that are added are lined up by place value (GTM 4.3)
                set_mark(entry.mtd, "data-entry-align", Some(if kind == "table" && has_total {"decimalpoint"} else {&align}));
                set_mark(entry.mtd, "data-hide-bold", is_bold_hidden.then_some("true"));
                set_count(entry.mtd, "data-covered-before", entry.n_covered_before);
                set_count(entry.mtd, "data-covered-columns", entry.n_columns - 1);
                set_count(entry.mtd, "data-covered-after", if is_last {row.n_covered_after} else {0});
            }
        }

        /// The values of 'columnalign'. The lists on the table and its rows have one value per column and the last one repeats.
        /// The MathML default is "center". "decimalpoint" is a value of 'stackalign', not of 'columnalign', but someone who
        /// writes it clearly wants the numbers aligned on their decimal points.
        fn align_list(element: Element) -> Vec<String> {
            return element.attribute_value("columnalign")
                .map_or_else(Vec::new, |aligns| aligns.split_whitespace().map(|align| align.to_string()).collect());
        }

        fn set_count(mtd: Element, attr: &str, n: usize) {
            set_mark(mtd, attr, (n > 0).then(|| n.to_string()).as_deref());
        }
    }

    /// The grouping symbols on the left and right of the table
    fn fences(&self) -> (Option<Element<'a>>, Option<Element<'a>>) {
        let parent = get_parent(self.table);
        let siblings = mathml_element_children(parent);
        let i_table = siblings.iter().position(|sibling| *sibling == self.table).unwrap_or(0);
        let left = match i_table {
            0 if name(parent) == "mrow" => {
                // if there isn't a right grouping symbol, canonicalization puts what follows the table (e.g., a period) in an mrow with it
                match mathml_element_children(get_parent(parent)).as_slice() {
                    [left, mrow] if *mrow == parent => Some(*left),
                    _ => None,
                }
            },
            1 => Some(siblings[0]),
            _ => None,
        }.filter(|left| is_mo(*left, "([{|‖⟨"));
        let right = siblings.get(i_table + 1).copied()
            .filter(|right| is_mo(*right, ")]}|‖⟩") && (i_table == 0 || left.is_some()));
        return (left, right);

        fn is_mo(element: Element, chars: &str) -> bool {
            return name(element) == "mo" && as_text(element).chars().count() == 1 && chars.contains(as_str!(as_text(element)));
        }
    }

    /// How the table is laid out (`None` if it is brailled linearly):
    /// * "lines": its rows are lines of math (equations or expressions) whose entries are lined up. This includes systems of
    ///   equations and piecewise functions, but a row doesn't need a comparison sign.
    /// * "matrix": it has grouping symbols and isn't lines of math, or the author says that it is a matrix
    /// * "table": a table of data
    fn kind(&self, has_left: bool, has_right: bool, n_headings: usize, is_on_own_lines: bool) -> Option<&'static str> {
        if self.rows.len() < 2 || contains_2d(self.table) || is_binomial(self.table) {
            return None;
        }
        let has_labels = self.rows.iter().any(|row| name(row.row) == "mlabeledtr");     // equations have labels; rows of data don't
        let are_lines = match self.intent_property() {
            Some("matrix" | "determinant") => return Some("matrix"),        // even if there are no grouping symbols
            Some(property) => property != "array",
            None if has_left && has_right => self.has_comparison(),
            None if has_left || has_right => true,
            None => has_labels || self.is_split(n_headings),
        };
        if are_lines {
            return Some("lines");
        }
        if has_left || has_right {
            return Some("matrix");
        }
        let is_table = is_on_own_lines && !has_labels && self.are_spans_ok(n_headings) &&
            self.rows.iter().flat_map(|row| &row.entries).any(|entry| !entry.is_blank);
        return is_table.then_some("table");

        fn contains_2d(element: Element) -> bool {
            return !is_leaf(element) && mathml_element_children(element).into_iter()
                .any(|child| matches!(as_str!(name(child)), "mtable" | "mstack" | "mlongdiv") || contains_2d(child));
        }

        fn is_binomial(table: Element) -> bool {
            return get_parent(table).attribute_value("intent").is_some_and(|intent| intent.contains("binomial("));
        }
    }

    /// Headings can span columns and rows, and a row heading can be for several rows (Braille Formats 11.4.3, 11.5.3).
    /// A table with a huge number of columns (a wrong 'columnspan') can't be laid out.
    fn are_spans_ok(&self, n_headings: usize) -> bool {
        const MAX_COLUMNS: usize = 100;
        return self.n_columns <= MAX_COLUMNS && self.rows.iter().enumerate().all(|(i, row)| row.entries.iter().all(|entry| {
            return if i < n_headings {
                i + entry.n_rows <= n_headings
            } else {
                entry.n_columns == 1 && (entry.n_rows == 1 || entry.column == 0)
            };
        }));
    }

    /// True if the entries are parts of equations or expressions:
    /// * a comparison sign is where two columns meet. If there aren't any headings, one anywhere is enough; otherwise, the
    ///   equations can be entries (NFB Example 18-13).
    /// * an operation sign is where two columns meet or where a row ends and the next one starts
    /// * the author says that a row continues the one above it
    fn is_split(&self, n_headings: usize) -> bool {
        if self.has_continued_row() {
            return true;
        }
        let join = self.joins().into_iter().max().unwrap_or(Join::Separate);
        if join == Join::Comparison {
            return true;
        }
        if n_headings > 0 && self.n_columns > 1 {       // "x + y +" above "3 + 4" isn't a heading if it is the only column
            return false;
        }
        return self.has_comparison() || !self.are_operations_entries() && (join == Join::Operation || self.is_continued());
    }

    /// How each column goes with the one before it (the first column isn't included).
    /// All of the rows are looked at because an entry can be empty or not have a sign.
    fn joins(&self) -> Vec<Join> {
        let mut result = vec![];
        for row in &self.rows {
            for (i, entries) in row.entries.windows(2).enumerate() {
                let join = Join::new(&entries[0].parts, &entries[1].parts);
                if i == result.len() {
                    result.push(join);
                }
                result[i] = join.max(result[i]);
            }
        }
        return result;
    }

    fn has_comparison(&self) -> bool {
        return self.rows.iter().flat_map(|row| &row.entries).flat_map(|entry| &entry.parts).any(|part| is_comparison(*part));
    }

    /// An operation sign that is alone in its entry needs something on both sides of it in its row. If it doesn't have that, the
    /// signs are entries (e.g., the corner of an operation table, or the signs of a function between its zeros).
    fn are_operations_entries(&self) -> bool {
        return self.rows.iter().any(|row| {
            let mut entries = row.entries.iter().filter(|entry| !entry.parts.is_empty());
            let first = entries.next();
            let last = entries.next_back();
            return first.into_iter().chain(last).any(|entry| entry.is_lone_operation());
        });
    }

    /// An expression continues on the next line if a line ends with an operation sign or (if there is only one column) starts with one
    fn is_continued(&self) -> bool {
        return self.rows.windows(2).any(|rows| {
            let end = rows[0].entries.iter().rev().find(|entry| !entry.parts.is_empty());
            return end.and_then(|end| end.parts.last()).is_some_and(|part| is_operation(*part)) ||
                   matches!(rows[1].entries.as_slice(), [entry] if Join::new(&[], &entry.parts) == Join::Operation);
        });
    }

    /// The number of rows at the top that have column headings
    fn n_headings(&self) -> usize {
        let n_rows = self.rows.len();
        // an entry that spans columns is a heading for the headings below it (Braille Formats 11.4.3)
        let n_spanning = self.rows.iter().take_while(|row| row.entries.iter().any(|entry| entry.n_columns > 1)).count();
        if n_spanning + 1 >= n_rows {
            return n_spanning;      // there is at most one row after them, so it has the data
        }
        // two rows of numbers are two sets of data (NFB Example 18-9b)
        let can_have_line = n_rows > 2 || !self.has_numbers(0);
        if can_have_line && let Some(n_headings) = (n_spanning.max(1)..=n_spanning + 1).find(|&i| self.is_separator(i, i)) {
            return n_headings;
        }
        let is_sub_heading = n_spanning > 0 && (!self.has_numbers(n_spanning) || self.rows[..n_spanning].iter().enumerate()
            .any(|(i, row)| row.entries.iter().any(|entry| i + entry.n_rows > n_spanning)));
        let is_heading = is_sub_heading || self.is_only_row_bold(n_spanning) || self.is_only_row_without_numbers(n_spanning);
        return n_spanning + usize::from(is_heading);
    }

    /// True if there is a line that separates the last row, which has totals, from the rows above it (Braille Formats 11.6.2)
    fn has_total(&self, n_headings: usize) -> bool {
        let n_rows = self.rows.len();
        return n_rows > n_headings.max(1) + 1 && self.is_separator(n_rows - 1, n_headings);
    }

    /// True if there is a line after the row (the first row is 1) that separates it from the next one: the other lines are between
    /// headings or above the last row. Lines after every row don't say anything.
    fn is_separator(&self, row: usize, n_headings: usize) -> bool {
        let n_rows = self.rows.len();
        let is_grid = n_rows > 2 && self.lines.len() + 1 == n_rows;
        return !is_grid && self.lines.contains(&row) && self.lines.iter().all(|&line| line <= n_headings || line + 1 == n_rows);
    }

    /// The entries except for the one in the first column, which might be a row heading or the corner of the table
    fn entries_to_check(&self, i_row: usize) -> impl Iterator<Item = &Entry<'a>> {
        let n_skip = usize::from(self.n_columns > 1);
        return self.rows[i_row].entries.iter().filter(move |entry| entry.column >= n_skip && !entry.is_blank);
    }

    fn has_numbers(&self, i_row: usize) -> bool {
        return self.entries_to_check(i_row).any(|entry| entry.is_number);
    }

    /// Is this row bold and are the ones below it not bold (NFB Example 18-17)?
    fn is_only_row_bold(&self, i_row: usize) -> bool {
        return self.entries_to_check(i_row).next().is_some() && self.entries_to_check(i_row).all(|entry| entry.is_bold) &&
               !(i_row + 1..self.rows.len()).flat_map(|i| self.entries_to_check(i)).any(|entry| entry.is_bold);
    }

    /// Is nothing in this row a number and everything below it a number (GTM 4.3)?
    fn is_only_row_without_numbers(&self, i_row: usize) -> bool {
        let mut data = (i_row + 1..self.rows.len()).flat_map(|i| self.entries_to_check(i)).peekable();
        return self.entries_to_check(i_row).next().is_some() && !self.has_numbers(i_row) &&
               data.peek().is_some() && data.all(|entry| entry.is_number);
    }

    /// Are the headings and the first column only bold because they are headings? Then the bold isn't shown
    /// (Braille Formats 11.7.1d, Nemeth 7.1, NFB Example 18-17).
    fn is_bold_hidden(&self, n_headings: usize) -> (bool, bool) {
        let n_rows = self.rows.len();
        let are_headings_bold = (0..n_headings).flat_map(|i| self.entries_to_check(i)).all(|entry| entry.is_bold);
        let mut first_column = self.rows[n_headings..].iter().filter_map(|row| row.entries.first())
            .filter(|entry| entry.column == 0 && !entry.is_blank);
        let is_first_column_bold = self.n_columns > 1 && first_column.all(|entry| entry.is_bold) &&
            !(n_headings..n_rows).flat_map(|i| self.entries_to_check(i)).any(|entry| entry.is_bold);
        return (are_headings_bold, is_first_column_bold);
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::errors::Result;
    use crate::interface::{get_element, init_panic_handler, report_any_panic, trim_element};
    use sxd_document_no_unsafe::{parser, Package};
    use std::panic::{catch_unwind, AssertUnwindSafe};

    fn table_test<F>(f: F) -> Result<()>
    where
        F: FnOnce() -> Result<()> + std::panic::UnwindSafe,
    {
        init_panic_handler();
        return report_any_panic(catch_unwind(AssertUnwindSafe(|| {
            crate::interface::set_rules_dir(crate::abs_rules_dir_path())?;
            crate::definitions::read_definitions_file(false)?;       // for the comparison signs
            return f();
        })));
    }

    /// The marked up math
    fn mark(mathml: &str) -> Result<Package> {
        let package = parser::parse(&format!("<math>{mathml}</math>")).map_err(|e| anyhow::anyhow!("failed to parse XML: {e}"))?;
        let math = get_element(&package);
        trim_element(math, false);
        mark_tables(math, true);
        return Ok(package);
    }

    fn get_mark(element: Element, attr: &str) -> String {
        return element.attribute_value(attr).map_or_else(String::new, |value| value.to_string());
    }

    fn find_table(element: Element) -> Option<Element> {
        return if name(element) == "mtable" {Some(element)} else {mathml_element_children(element).into_iter().find_map(find_table)};
    }

    /// What the table is and the kinds of its rows ("-" for a row of data)
    fn table_kind(mathml: &str) -> Result<(String, String)> {
        let package = mark(mathml)?;
        let table = find_table(get_element(&package)).unwrap();
        let rows = mathml_element_children(table).into_iter()
            .map(|row| get_mark(row, "data-row-kind").chars().next().unwrap_or('-'))
            .collect();
        return Ok((get_mark(table, "data-table-kind"), rows));
    }

    /// "x" and "5" are entries, "*" before an entry makes it bold, "_" is a blank entry, "a>2" spans two columns, and "av2" spans two rows
    fn simple_table(attrs: &str, rows: &[&str]) -> String {
        let rows = rows.iter()
            .map(|row| format!("<mtr>{}</mtr>", row.split(' ').map(entry).collect::<String>()))
            .collect::<String>();
        return format!("<mtable {attrs}>{rows}</mtable>");

        fn entry(entry: &str) -> String {
            let (bold, entry) = entry.strip_prefix('*').map_or(("", entry), |entry| (" mathvariant='bold'", entry));
            let (text, span) = if let Some((text, n)) = entry.split_once('>') {
                (text, format!(" columnspan='{n}'"))
            } else if let Some((text, n)) = entry.split_once('v') {
                (text, format!(" rowspan='{n}'"))
            } else {
                (entry, String::new())
            };
            let tag = if text.chars().all(|ch| ch.is_ascii_digit()) {"mn"} else {"mi"};
            return if text == "_" {"<mtd/>".to_string()} else {format!("<mtd{span}><{tag}{bold}>{text}</{tag}></mtd>")};
        }
    }

    /// Each char is a leaf ("²" is x²), and "|" separates the entries
    fn table_of_leaves(attrs: &str, rows: &[&str]) -> String {
        let leaf = |ch: char| match ch {
            'a'..='z' => format!("<mi>{ch}</mi>"),
            '0'..='9' => format!("<mn>{ch}</mn>"),
            '²' => "<msup><mi>x</mi><mn>2</mn></msup>".to_string(),
            _ => format!("<mo>{ch}</mo>"),
        };
        let rows = rows.iter()
            .map(|row| row.split('|').map(|entry| format!("<mtd>{}</mtd>", entry.chars().map(leaf).collect::<String>())).collect::<String>())
            .map(|row| format!("<mtr>{row}</mtr>"))
            .collect::<String>();
        return format!("<mtable {attrs}>{rows}</mtable>");
    }

    fn check_rows(attrs: &str, rows: &[&str], expected_rows: &str) -> Result<()> {
        assert_eq!(table_kind(&simple_table(attrs, rows))?, ("table".to_string(), expected_rows.to_string()), "{attrs} {rows:?}");
        return Ok(());
    }

    /// Purpose: a line under the headings or above the totals separates them from the data, but lines after every row say nothing.
    #[test]
    fn rows_separated_by_lines() -> Result<()> {
        return table_test(|| {
            check_rows("rowlines='solid none'", &["+ 0 1", "0 0 1", "1 1 0"], "h--")?;
            check_rows("rowlines='none solid'", &["a 1", "b 2", "c 3"], "--t")?;
            check_rows("rowlines='solid none solid'", &["a b", "1 2", "3 4", "4 6"], "h--t")?;
            check_rows("rowlines='solid'", &["a 1", "b 2", "c 3"], "---")?;
            // a line in the middle of the data
            check_rows("rowlines='none solid none'", &["a 1", "b 2", "c 3", "d 4"], "----")?;
            check_rows("rowlines='solid solid none'", &["a 1", "b 2", "c 3", "d 4"], "----")?;
            // the last row has to have numbers to be the totals (Braille Formats 11.6.2), which can also be the only column
            check_rows("rowlines='none solid'", &["a b", "b c", "c d"], "---")?;
            check_rows("rowlines='none solid'", &["1", "2", "3"], "--t")?;
            // two rows: two sets of numbers that have row headings (NFB Example 18-9b) or a heading
            check_rows("rowlines='solid' columnlines='solid'", &["x 1 2", "y 3 4"], "--")?;
            check_rows("rowlines='solid'", &["a b", "c d"], "h-")?;
            return Ok(());
        });
    }

    /// Purpose: without a line, the first row has headings if it is the only bold one (NFB Example 18-17) or the only one without
    /// numbers (GTM 4.3). The first column isn't looked at because it might have row headings.
    #[test]
    fn headings_without_lines() -> Result<()> {
        return table_test(|| {
            check_rows("rowlines='solid'", &["+ *1 *2", "*1 2 3", "*2 3 4"], "h--")?;
            check_rows("", &["*a *b", "*c *d"], "--")?;
            check_rows("", &["x y", "1 2", "3 _"], "h--")?;
            check_rows("", &["x y", "a 2", "b c"], "---")?;
            return Ok(());
        });
    }

    /// Purpose: bold isn't shown if all of the headings are bold (the corner might not be) or only the first column of the data is.
    #[test]
    fn bold_headings_are_hidden() -> Result<()> {
        fn hidden(rows: &[&str]) -> Result<String> {
            let package = mark(&simple_table("rowlines='solid none'", rows))?;
            return Ok(mathml_element_children(find_table(get_element(&package)).unwrap()).into_iter()
                .map(|row| mathml_element_children(row).into_iter()
                    .map(|mtd| if get_mark(mtd, "data-hide-bold") == "true" {'x'} else {'-'}).collect::<String>())
                .collect::<Vec<String>>().join(" "));
        }

        return table_test(|| {
            assert_eq!(hidden(&["+ *a *b", "*1 2 3", "*2 3 4"])?, "xxx x-- x--");
            assert_eq!(hidden(&["a *b c", "*1 2 3", "2 3 4"])?, "--- --- ---");
            // the bold in the data might mean something
            assert_eq!(hidden(&["a b c", "*1 *2 3", "*2 3 4"])?, "--- --- ---");
            return Ok(());
        });
    }

    /// Purpose: the rows are equations if a comparison sign is where two columns meet or if nothing looks like a table of data.
    #[test]
    fn equations() -> Result<()> {
        return table_test(|| {
            let kind = |attrs: &str, rows: &[&str]| -> Result<String> { return Ok(table_kind(&table_of_leaves(attrs, rows))?.0); };
            assert_eq!(kind("", &["x|=2", "y|=3"])?, "lines");
            assert_eq!(kind("rowlines='solid none'", &["x|=2", "y|=3", "z|=4"])?, "lines");
            // equations as entries without and with headings (NFB Example 18-13)
            assert_eq!(kind("", &["x|y=x", "x|y=x", "x|y=x"])?, "lines");
            assert_eq!(kind("rowlines='solid none'", &["x|y=x", "x|y=x", "x|y=x"])?, "table");
            // the author says what it is
            assert_eq!(kind("intent=':system-of-equations' rowlines='solid none'", &["x|y=x", "x|y=x", "x|y=x"])?, "lines");
            assert_eq!(kind("intent=':lines'", &["x|1", "y|2"])?, "lines");
            assert_eq!(kind("intent=':array'", &["x|y=x", "x|y=x", "x|y=x"])?, "table");
            // an "=" in an entry of a matrix doesn't make the rows equations if the author says that it is a matrix
            let fenced_kind = |attrs: &str| -> Result<String> {
                return Ok(table_kind(&format!("<mrow><mo>[</mo>{}<mo>]</mo></mrow>", table_of_leaves(attrs, &["a=1|b", "c|d"])))?.0);
            };
            // and it doesn't need grouping symbols or lines of its own; an array without them is a table of data
            let matrix = table_of_leaves("intent=':matrix'", &["a=1|b", "c|d"]);
            assert_eq!(table_kind(&matrix)?.0, "matrix");
            assert_eq!(table_kind(&format!("<mi>A</mi><mo>=</mo>{matrix}"))?.0, "matrix");
            assert_eq!(fenced_kind("")?, "lines");
            for intent in [":array", ":matrix", ":determinant"] {
                assert_eq!(fenced_kind(&format!("intent='{intent}'"))?, "matrix", "{intent}");
            }
            // the author says that a row continues the one above it (here, an expression), but what the author says about the table is more important
            let continued_kind = |attrs: &str| -> Result<String> {
                return Ok(table_kind(&table_of_leaves(attrs, &["ab|c", "|de"]).replace("</mtr><mtr>", "</mtr><mtr intent=':continued-row'>"))?.0);
            };
            assert_eq!(kind("", &["ab|c", "|de"])?, "table");
            assert_eq!(continued_kind("")?, "lines");
            assert_eq!(continued_kind("intent=':array'")?, "table");
            // the line above the sum of the equations (Nemeth Example 25-75)
            let sum = table_of_leaves("rowlines='none solid'", &["x|=2", "y|=3", "z|=5"]);
            assert_eq!(table_kind(&sum)?, ("lines".to_string(), "--t".to_string()));
            // there is no place for the line if there is a grouping symbol
            assert_eq!(table_kind(&format!("<mrow><mo>{{</mo>{sum}</mrow>"))?, ("lines".to_string(), "---".to_string()));
            return Ok(());
        });
    }

    /// Purpose: operation signs that line up terms or continue an expression make the rows lines of math, but signs that are entries
    /// (the signs of a function between its zeros) are in a table.
    #[test]
    fn operations() -> Result<()> {
        return table_test(|| {
            let kind = |rows: &[&str]| -> Result<String> { return Ok(table_kind(&table_of_leaves("", rows))?.0); };
            assert_eq!(kind(&["2x|+3y", "x|−y"])?, "lines");
            assert_eq!(kind(&["2x|+|3y|−|z", "x|||+|z"])?, "lines");
            assert_eq!(kind(&["²|−²", "²|y"])?, "lines");
            assert_eq!(kind(&["x+y+", "3+4"])?, "lines");
            assert_eq!(kind(&["x+y", "−z+2"])?, "lines");
            assert_eq!(kind(&["x+y", "3+4"])?, "table");
            assert_eq!(kind(&["x|−∞||7||+∞", "2x−3||−|0|+|"])?, "table");
            assert_eq!(kind(&["x||1|", "f|−|0|+"])?, "table");
            assert_eq!(kind(&["x|−∞||+∞", "f|−∞|↗|+∞"])?, "table");
            assert_eq!(kind(&["+|a|b", "a|a|b"])?, "table");
            assert_eq!(kind(&["+|a", "1|−3"])?, "table");
            assert_eq!(kind(&["x|y", "−1|−3"])?, "table");
            // values under "x" and "-x", but "x + y" and "3 + 4" aren't headings and values if they are in the only column
            assert_eq!(kind(&["x|−x", "1|−1", "2|−2"])?, "table");
            return Ok(());
        });
    }

    /// Purpose: how a column goes with the one before it is decided by all of the rows (an entry can be empty or not have a sign).
    /// A "-" that starts a condition doesn't join it to the value before it, and a labeled row's label isn't a column.
    #[test]
    fn column_joins() -> Result<()> {
        fn check_joins(rows: &str, expected: &[&str]) -> Result<()> {
            let package = mark(&format!("<mtable>{rows}{rows}</mtable>"))?;
            for row in mathml_element_children(find_table(get_element(&package)).unwrap()) {
                let n_labels = usize::from(name(row) == "mlabeledtr");
                let joins = mathml_element_children(row).into_iter().skip(n_labels).map(|mtd| get_mark(mtd, "data-entry-join")).collect::<Vec<String>>();
                assert_eq!(joins[0], "");
                assert_eq!(joins[1..], *expected, "{rows}");
            }
            return Ok(());
        }

        return table_test(|| {
            // "x + y &= 2", and a row whose second entry is empty
            check_joins("<mtr><mtd><mi>x</mi></mtd><mtd><mrow><mo>=</mo><mn>2</mn></mrow></mtd></mtr><mtr><mtd><mi>y</mi></mtd><mtd/></mtr>",
                        &["comparison"])?;
            // the sign is at the end of the previous column
            check_joins("<mtr><mtd><mi>x</mi><mo>=</mo></mtd><mtd><mn>2</mn></mtd></mtr>", &["comparison"])?;
            // "2x & - 3y & = 5" and "x & & = 1"
            check_joins("<mtr><mtd><mn>2</mn><mi>x</mi></mtd><mtd><mo>-</mo><mn>3</mn><mi>y</mi></mtd><mtd><mo>=</mo><mn>5</mn></mtd></mtr>
                         <mtr><mtd><mi>x</mi></mtd><mtd/><mtd><mo>=</mo><mn>1</mn></mtd></mtr>", &["operation", "comparison"])?;
            // a number with a sign is a term (or an entry of a table of data, which doesn't use this)
            check_joins("<mtr><mtd><mi>x</mi></mtd><mtd><mo>-</mo><mn>3</mn></mtd></mtr>", &["operation"])?;
            // a value and its condition, which starts with a negative number
            check_joins("<mtr><mtd><mi>x</mi></mtd><mtd><mo>-</mo><mn>1</mn><mo>&lt;</mo><mi>x</mi></mtd></mtr>", &["separate"])?;
            // the "=" under the summation sign isn't where the equation is split
            check_joins("<mtr><mtd><mn>1</mn></mtd><mtd><munder><mo>∑</mo><mrow><mi>i</mi><mo>=</mo><mn>1</mn></mrow></munder></mtd></mtr>",
                        &["separate"])?;
            check_joins("<mlabeledtr><mtd><mtext>(1)</mtext></mtd><mtd><mi>x</mi></mtd><mtd><mo>=</mo><mn>2</mn></mtd></mlabeledtr>",
                        &["comparison"])?;
            return Ok(());
        });
    }

    /// Purpose: if the author says that the rows are equations, columns without a sign between them are joined, except for two equations,
    /// an equation and its condition, and the labels. A value and its condition aren't joined if nothing says that they are an equation.
    #[test]
    fn column_joins_of_equations() -> Result<()> {
        /// How each column goes with the one before it: "s" (separate), "o" (operation), or "c" (comparison)
        fn joins(mathml: &str) -> Result<String> {
            let package = mark(mathml)?;
            let row = mathml_element_children(find_table(get_element(&package)).unwrap())[0];
            return Ok(mathml_element_children(row).into_iter().filter_map(|mtd| get_mark(mtd, "data-entry-join").chars().next()).collect());
        }

        return table_test(|| {
            // the rows and the joins with and without the intent
            for (rows, expected, expected_without) in [
                (["2|x|=4", "|x|=5"], "oc", "sc"),
                (["2|x|+|y|=4", "|x|−3|y|=−4"], "oooc", "sooc"),
                (["2x|−3y=4", "x|+y=5"], "o", "o"),
                (["2x|−3y=4", "x|−y=5"], "o", "s"),
                (["x|=1|y|=2", "y|=3|x|=4"], "csc", "csc"),         // two equations
                (["2|x|=1|3|y|=2", "|y|=3||x|=4"], "ocsoc", "scssc"),
                (["y|=1|x>0", "y|=2|x≤0"], "cs", "cs"),             // an equation and its condition
            ] {
                for intent in [":system-of-equations", ":lines"] {
                    assert_eq!(joins(&table_of_leaves(&format!("intent='{intent}'"), &rows))?, expected, "{rows:?} {intent}");
                }
                assert_eq!(joins(&table_of_leaves("", &rows))?, expected_without, "{rows:?}");
            }
            // a value and its condition
            assert_eq!(joins(&table_of_leaves("intent=':piecewise'", &["1|x>0", "2|x≤0"]))?, "s");

            // a label on either side of the equation
            let labels = |rows: &[&str]| table_of_leaves("intent=':system-of-equations'", rows).replace("<mtd><mi>l</mi>", "<mtd intent=':equation-label'><mi>l</mi>");
            assert_eq!(joins(&labels(&["l|2|x|=4", "l||x|=5"]))?, "soc");
            assert_eq!(joins(&labels(&["2|x|=4|l", "|x|=5|l"]))?, "ocs");

            // a continued row says that the columns are only there for the alignment, but not if they might be a value and its condition
            let continued = |rows: &[&str]| table_of_leaves("", rows).replace("</mtr><mtr>", "</mtr><mtr intent=':continued-row'>");
            assert_eq!(joins(&table_of_leaves("", &["a=b|c", "|de"]))?, "s");
            assert_eq!(joins(&continued(&["a=b|c", "|de"]))?, "o");
            assert_eq!(joins(&format!("<mrow><mo>{{</mo>{}</mrow>", continued(&["1|x>0", "|y>0"])))?, "s");
            return Ok(());
        });
    }

    /// Purpose: headings that span columns have headings below them unless those rows are data (Braille Formats 11.4.3); other spans
    /// aren't supported, except for a row heading that is for several rows (11.5.3). The marks say which columns are covered.
    #[test]
    fn spans() -> Result<()> {
        /// In `expected_spans`, "⇷" is a column covered by the entry before it and "⇡" is one that is covered by an entry above
        fn check_spans(attrs: &str, rows: &[&str], expected_rows: &str, expected_spans: &str) -> Result<()> {
            check_rows(attrs, rows, expected_rows)?;
            let package = mark(&simple_table(attrs, rows))?;
            let covered = |mtd: Element, attr: &str, covered: &str| covered.repeat(get_mark(mtd, attr).parse().unwrap_or(0));
            let spans = mathml_element_children(find_table(get_element(&package)).unwrap()).into_iter()
                .map(|row| mathml_element_children(row).into_iter()
                    .map(|mtd| covered(mtd, "data-covered-before", "⇡") + as_str!(as_text(mathml_element_children(mtd)[0])) +
                               &covered(mtd, "data-covered-columns", "⇷") + &covered(mtd, "data-covered-after", "⇡"))
                    .collect::<String>())
                .collect::<Vec<String>>();
            assert_eq!(spans.join(" "), expected_spans);
            return Ok(());
        }

        return table_test(|| {
            check_spans("", &["av2 b>2 c>2", "d e f g", "h 1 2 3 4"], "hh-", "ab⇷c⇷ ⇡defg h1234")?;
            check_spans("", &["a>2 bv2", "c d", "1 2 3"], "hh-", "a⇷b cd⇡ 123")?;
            check_spans("", &["a>5000", "b 2", "c 4"], "h--", "a⇷ b2 c4")?;            // "all of the columns"
            // the spanning row is followed by data
            check_spans("", &["a>2", "b 2", "c 4"], "h--", "a⇷ b2 c4")?;
            check_spans("rowlines='solid none'", &["a>2", "b c", "d e"], "h--", "a⇷ bc de")?;
            check_spans("", &["a>2", "b c"], "h-", "a⇷ bc")?;
            // sub-headings that don't look different from the data
            check_spans("", &["a>2", "b c", "d e", "f g"], "hh--", "a⇷ bc de fg")?;
            // numbers as sub-headings: there is a line under them (and one above the totals), the corner spans both rows of headings
            // or they are bold
            check_spans("rowlines='none solid solid'", &["a b>2", "c 1 2", "d 3 4", "e 3 4"], "hh-t", "ab⇷ c12 d34 e34")?;
            check_spans("", &["av2 b>2", "1 2", "d 3 4"], "hh-", "ab⇷ ⇡12 d34")?;
            check_spans("", &["a *b>2", "c *1 *2", "d 3 4"], "hh-", "ab⇷ c12 d34")?;
            // a row heading for two rows, but not another entry that spans rows or columns
            check_spans("", &["x y", "av2 1", "2"], "h--", "xy a1 ⇡2")?;
            for rows in [["x y", "a 1v2", "b"], ["x y", "a 1", "2>2"], ["a>200 b", "c 2", "d 3"], ["a bv2", "1", "2 3"]] {
                assert_eq!(table_kind(&simple_table("", &rows))?.0, "");
            }
            return Ok(());
        });
    }

    /// Purpose: a table with one grouping symbol has lines of math and one with two is a matrix unless it has comparison signs.
    /// What is next to the table otherwise doesn't matter to them, but a table of data is on lines of its own.
    #[test]
    fn what_is_around_the_table() -> Result<()> {
        /// Returns what the table is and which elements are its grouping symbols
        fn check(before: &str, rows: &[&str], after: &str) -> Result<String> {
            let package = mark(&format!("{before}{}{after}", table_of_leaves("", rows)))?;
            let math = get_element(&package);
            let mut result = get_mark(find_table(math).unwrap(), "data-table-kind");
            add_fences(math, &mut result);
            return Ok(result);
        }

        fn add_fences(element: Element, result: &mut String) {
            let side = get_mark(element, "data-table-fence");
            if !side.is_empty() {
                result.push_str(&format!(" {side} {}", as_str!(as_text(element))));
            }
            mathml_element_children(element).into_iter().for_each(|child| add_fences(child, result));
        }

        return table_test(|| {
            let entries = ["a|b", "c|d"];
            let equations = ["a=b|c", "c=d|e"];
            assert_eq!(check("<mrow><mo>[</mo>", &entries, "<mo>]</mo></mrow>")?, "matrix left [ right ]");
            assert_eq!(check("<mrow><mo>[</mo>", &equations, "<mo>]</mo></mrow>")?, "lines left [ right ]");
            assert_eq!(check("<mrow><mo>{</mo>", &entries, "</mrow>")?, "lines left {");
            assert_eq!(check("<mrow><mo>{</mo><mrow>", &entries, "<mo>.</mo></mrow></mrow>")?, "lines left {");
            assert_eq!(check("<mrow>", &entries, "<mo>)</mo></mrow>")?, "lines right )");
            assert_eq!(check("<mrow><mo>⌊</mo>", &entries, "<mo>⌋</mo></mrow>")?, "");
            assert_eq!(check("<mrow intent='binomial($n,$k)'><mo>(</mo>", &["a", "b"], "<mo>)</mo></mrow>")?, "");
            assert_eq!(check("", &["a|b"], "")?, "");       // only one row
            // a table in a table
            let fenced = |table: &str| format!("<mrow><mo>[</mo>{table}<mo>]</mo></mrow>");
            let nested = format!("<mtable><mtr><mtd>{}</mtd></mtr><mtr><mtd><mi>x</mi></mtd></mtr></mtable>", table_of_leaves("", &entries));
            assert_eq!(table_kind(&fenced(&nested))?.0, "");
            assert_eq!(table_kind(&nested)?.0, "");

            assert_eq!(check("<mrow><mn>1.</mn><mtext>Graph</mtext><mo>&#x2062;</mo>", &entries, "<mtext>twice</mtext><mo>.</mo></mrow>")?, "table");
            assert_eq!(check("<mrow><mi>A</mi><mo>=</mo>", &entries, "</mrow>")?, "");
            assert_eq!(check("<mrow><mi>A</mi><mo>=</mo>", &equations, "</mrow>")?, "lines");
            return Ok(());
        });
    }

    /// Purpose: equations have labels, but rows of data don't. A table that is only there for a label isn't laid out, but a matrix or
    /// lines of math inside of it are. (A table of data isn't because its label would have to be on a line of its own.)
    #[test]
    fn labels() -> Result<()> {
        /// What the table and the one inside of it (if any) are
        fn kinds(mathml: &str) -> Result<String> {
            let package = mark(mathml)?;
            let table = find_table(get_element(&package)).unwrap();
            let inside = mathml_element_children(table).into_iter().find_map(find_table);
            return Ok(get_mark(table, "data-table-kind") + " " + &inside.map_or_else(String::new, |table| get_mark(table, "data-table-kind")));
        }

        return table_test(|| {
            let fenced = |table: &str| format!("<mrow><mo>[</mo>{table}<mo>]</mo></mrow>");
            let label = |table: &str| table.replacen("<mtr>", "<mlabeledtr><mtd><mtext>(1)</mtext></mtd>", 1).replacen("</mtr>", "</mlabeledtr>", 1);
            let entries = table_of_leaves("", &["a|b", "c|d"]);
            let equations = table_of_leaves("", &["a|=b", "c|=d"]);
            assert_eq!(kinds(&label(&entries))?, "lines ");
            assert_eq!(kinds(&label(&fenced(&entries)))?, "matrix ");
            assert_eq!(kinds(&label(&entries).replace("<mtable ", "<mtable intent=':array'"))?, " ");

            let only_label = |content: &str| format!("<mtable><mlabeledtr><mtd><mtext>(1)</mtext></mtd><mtd>{content}</mtd></mlabeledtr></mtable>");
            assert_eq!(kinds(&only_label("<mi>x</mi>"))?, "labeled ");
            assert_eq!(kinds(&only_label(&fenced(&entries)))?, "labeled matrix");
            assert_eq!(kinds(&only_label(&equations))?, "labeled lines");
            assert_eq!(kinds(&only_label(&entries))?, "labeled ");
            return Ok(());
        });
    }

    /// Purpose: the alignment of an entry comes from its 'columnalign' or the lists on its row or on the table, whose last value repeats.
    /// Columns that are covered by other entries count. Numbers that have a total are lined up by place value (GTM 4.3).
    #[test]
    fn alignment() -> Result<()> {
        fn aligns(table: &str) -> Result<Vec<String>> {
            let package = mark(table)?;
            return Ok(mathml_element_children(find_table(get_element(&package)).unwrap()).into_iter()
                .map(|row| mathml_element_children(row).into_iter().map(|mtd| get_mark(mtd, "data-entry-align")).collect::<Vec<String>>().join(" "))
                .collect());
        }

        return table_test(|| {
            assert_eq!(aligns(&simple_table("", &["a b", "c d"]))?, ["center center", "center center"]);
            assert_eq!(aligns(&simple_table("columnalign='left right'", &["a b c", "d e f"]))?, ["left right right", "left right right"]);
            assert_eq!(aligns(&simple_table("columnalign='wrong decimalpoint'", &["a b", "d e"]))?, ["center decimalpoint", "center decimalpoint"]);
            assert_eq!(aligns("<mtable columnalign='left right'><mtr columnalign='right left'><mtd columnalign='center'><mi>a</mi></mtd><mtd><mi>b</mi></mtd></mtr>
                                                                <mtr><mtd><mi>c</mi></mtd><mtd><mi>d</mi></mtd></mtr></mtable>")?, ["center left", "left right"]);
            assert_eq!(aligns(&simple_table("columnalign='left center right'", &["av2 b>2", "c d", "e f g"]))?, ["left center", "center right", "left center right"]);
            assert_eq!(aligns(&simple_table("rowlines='none solid'", &["a 1", "b 2", "c 3"]))?[0], "decimalpoint decimalpoint");
            return Ok(());
        });
    }

    /// Purpose: the marks from an earlier call don't matter and are removed if the braille isn't spatial.
    #[test]
    fn old_marks_are_removed() -> Result<()> {
        return table_test(|| {
            let package = mark("<mrow><mo>[</mo><mtable><mtr><mtd><mi>a</mi></mtd></mtr><mtr><mtd><mi>b</mi></mtd></mtr></mtable><mo>]</mo></mrow>")?;
            let math = get_element(&package);
            let marks = || {
                let mrow = mathml_element_children(math)[0];
                return mathml_element_children(mrow).into_iter()
                    .map(|child| get_mark(child, "data-table-kind") + &get_mark(child, "data-table-fence")).collect::<Vec<String>>();
            };
            assert_eq!(marks(), ["left", "matrix", "right"]);
            mark_tables(math, false);
            assert_eq!(marks(), ["", "", ""]);
            return Ok(());
        });
    }
}
