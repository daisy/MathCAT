//! Spatial (two-dimensional) braille: <https://github.com/daisy/MathCAT/issues/317>
//!
//! When the `BrailleLineLength` preference is not 0, the braille rules mark the parts of a two-dimensional layout
//! (currently, matrices and determinants) with layout markers instead of brailling them linearly.
//! [`layout`] turns that marked-up raw braille into lines of braille:
//! * the text outside of the layout and each piece of the layout are cleaned up separately by the braille code's
//!   cleanup function, so the width of each piece is known;
//! * the columns of the layout are lined up and the rows are put on separate lines;
//! * anything before or after the layout goes on its top line.
//!
//! The layout markers never make it into the braille that is returned. The lines are separated by [`LINE_SEPARATOR`],
//! a three-byte char like the braille chars, so that the code that works with braille positions continues to work.
//! The interface functions turn it into `'\n'`.
//!
//! The layout markers are:
//! * [`BLOCK_START`] ... [`BLOCK_END`] (⟦ ... ⟧) enclose a layout (e.g., a matrix)
//! * [`ROW_START`] ... [`ROW_END`] (〔 ... 〕) enclose each row of the layout
//! * [`ELEMENT_SEPARATOR`] (│) separates the elements of a row: the left fence, the cells, and the right fence
//!   (a fence can be empty)
//! * [`FILL`] at the start of the only cell of a row means that the following char fills the row
//! * [`ALIGN_LEFT`], [`ALIGN_CENTER`], [`ALIGN_RIGHT`], or [`ALIGN_DECIMAL`] at the start of a cell set its alignment in
//!   its column (the default is left)
//!
//! Elementary math (an `mstack`) uses its own markers because it is laid out on a grid of columns (see [`layout_stack`]):
//! * [`STACK_START`] ... [`STACK_END`] (⟪ ... ⟫) enclose the stack; the rows are enclosed by [`ROW_START`] ... [`ROW_END`]
//!   and their cells (one per column) are separated by [`ELEMENT_SEPARATOR`]
//! * [`SEPARATION_LINE`] is the only thing in the row of a separation line
//! * [`STACK_SIGN`] at the start of a cell marks a sign that starts the row (plus, minus, or a monetary symbol)
//! * [`ALIGN_RIGHT`] at the start of a cell marks an operator
//! * [`STACK_OUTSIDE`] at the start of a cell marks the start of what isn't part of the arrangement (e.g., "= 15")
//! * [`SUB_CELL`] splits a cell into parts that line up with the parts of the cells above and below it
//! * [`STACK_SKIP_COLUMN`] at the start of a cell in the answer of a multiplication marks a decimal point or comma that the
//!   partial products leave a blank column for
//!
//! The navigation highlight (dots 7 & 8) is on every highlighted cell of the raw braille (except blanks), and `cleanup`
//! returns each piece with its part of the highlight. It must not change the layout, so comparisons here ignore it.
#![allow(clippy::needless_return)]

use crate::braille::unhighlight;

/// Separates the lines of spatial braille inside of MathCAT (the interface functions turn it into '\n').
pub const LINE_SEPARATOR: char = '\u{2028}';        // see comment above as to why not use '\n`
pub const BLOCK_START: char = '⟦';
pub const BLOCK_END: char = '⟧';
pub const ROW_START: char = '〔';
pub const ROW_END: char = '〕';
pub const ELEMENT_SEPARATOR: char = '│';
/// When an entry is the only one in its row and starts with this, the char that follows it fills the row
/// (e.g., Nemeth dots across all the columns of a matrix)
pub const FILL: char = '┉';
/// At the start of a cell, how the cell is aligned in its column (e.g., from the MathML `columnalign` attr)
pub const ALIGN_LEFT: char = '⇤';
pub const ALIGN_CENTER: char = '⇹';
pub const ALIGN_RIGHT: char = '⇥';
/// The numbers in the column are lined up on their decimal points (see [`LayoutStyle::decimal_point`])
pub const ALIGN_DECIMAL: char = '⇸';

/// The start of an elementary math layout (an `mstack`)
pub const STACK_START: char = '⟪';
pub const STACK_END: char = '⟫';
/// The only thing in the row of a separation line in a stack
pub const SEPARATION_LINE: char = '━';
/// At the start of a cell in a stack: a sign that starts the row (plus, minus, or a monetary symbol)
pub const STACK_SIGN: char = '⇠';
/// At the start of a cell in a stack: this cell and the ones after it aren't part of the arrangement
pub const STACK_OUTSIDE: char = '⇢';
/// At the start of a cell in the last row of a stack (the answer to a multiplication): a decimal point or comma that the
/// partial products leave a blank column for (Nemeth 25.4.7)
pub const STACK_SKIP_COLUMN: char = '⁞';
/// Splits a cell of a stack into parts that are lined up with the parts of the cells above and below it (e.g., the parts of
/// a fraction); [`ALIGN_LEFT`] at the start of a part left justifies it (the default is right justified)
pub const SUB_CELL: char = '┊';

const BLANK: char = '⠀';

/// The parts of the spatial layout that depend upon the braille code.
pub struct LayoutStyle {
    /// Number of blank cells between columns of a matrix
    pub column_gap: usize,
    /// If an entry starts with this sign, it sticks out to the left of the column (UEB minus signs)
    pub outdented_sign: Option<&'static str>,
    /// If the text before a layout ends with a number, add a space before the layout (UEB)
    pub space_after_number: bool,
    /// Changes the raw braille of an entry before it is cleaned up (e.g., Nemeth doesn't use English letter indicators
    /// in arrays)
    pub prepare_entry: fn(&str) -> String,
    /// An entry in the first/last column that is in contact with the left/right fence is cleaned up along with the fence
    /// (e.g., Nemeth needs a baseline indicator between a subscript and the fence; a UEB letter next to a vertical bar
    /// isn't "standing alone")
    pub clean_entries_with_fences: bool,
    /// Where the decimal point of a cleaned up entry is (the number of chars before it) for entries that are lined up on
    /// their decimal points. If there isn't a decimal point, it is the implied one after the number.
    pub decimal_point: fn(&[char]) -> usize,
    /// How elementary math (an `mstack`) is laid out
    pub stack: StackStyle,
}

/// The parts of the layout of elementary math (an `mstack`) that depend upon the braille code
pub struct StackStyle {
    /// Changes the raw braille of a cell before it is cleaned up (e.g., to remove the marker that leads to a numeric
    /// indicator because numeric indicators aren't used in the arrangement)
    pub prepare_cell: fn(&str) -> String,
    /// True if the raw braille of a cell has a digit in it (used for `number_indicator`)
    pub has_digit: fn(&str) -> bool,
    /// True if a cell is cleaned up along with the next cell in its row because that can change it (e.g., Nemeth needs
    /// a baseline indicator after a superscript, even if the next cell isn't right after it -- NC 25.3.10)
    pub clean_with_next_cell: bool,
    /// The char used for a separation line
    pub line_char: char,
    /// What starts a separation line (UEB's horizontal line mode indicator)
    pub line_start: &'static str,
    /// True if a separation line extends one cell past the arrangement on each side (Nemeth 25.3.4); otherwise it is as
    /// wide as the arrangement (including the signs on the left)
    pub line_extends_past: bool,
    /// The numeric indicator, if it is placed in a column of its own to the left of the numbers (UEB, GTM 4.1.1)
    pub number_indicator: Option<&'static str>,
    /// The numeric passage indicator and terminator (on lines of their own) and how far the arrangement is indented
    pub numeric_passage: Option<(&'static str, &'static str, usize)>,
}

impl Default for StackStyle {
    fn default() -> Self {
        return StackStyle {
            prepare_cell: |raw| raw.to_string(),
            has_digit: |_| false,
            clean_with_next_cell: false,
            line_char: '⠒',
            line_start: "",
            line_extends_past: true,
            number_indicator: None,
            numeric_passage: None,
        };
    }
}

impl Default for LayoutStyle {
    fn default() -> Self {
        return LayoutStyle {
            column_gap: 1,
            outdented_sign: None,
            space_after_number: false,
            prepare_entry: |raw| raw.to_string(),
            clean_entries_with_fences: false,
            decimal_point: |braille| braille.len(),
            stack: StackStyle::default(),
        };
    }
}

/// The raw braille with the layout markers replaced so that it is a linear (one line) expression with a space between
/// the entries and between the rows.
/// This is useful for decisions that depend upon the whole expression (e.g., whether UEB should use a grade 1 passage).
pub fn linearize(raw_braille: &str) -> String {
    let mut result = String::with_capacity(raw_braille.len());
    for item in parse(raw_braille) {
        match item {
            Item::Text(text) => result.push_str(&text),
            Item::Block(rows) => {
                for (i, row) in rows.iter().enumerate() {
                    if i > 0 {
                        result.push('W');
                    }
                    result.push_str(&row.prefix);
                    result.push_str(&row.cells.join("W"));
                    result.push_str(&row.suffix);
                }
            },
            Item::Stack(_, rows) => {
                let rows: Vec<String> = rows.iter()
                    .filter_map(|row| match row {
                        StackRow::Cells(cells) => Some(cells.iter().map(|cell| cell.raw.as_str()).collect::<String>()),
                        StackRow::Line => None,
                    })
                    .collect();
                result.push_str(&rows.join("W"));
            },
        }
    }
    return result;
}

/// True if the raw braille has a layout that [`layout`] needs to lay out.
pub fn has_layout(raw_braille: &str) -> bool {
    return raw_braille.contains(BLOCK_START) || raw_braille.contains(STACK_START);
}

/// Turn the raw braille, which contains layout markers, into lines of braille separated by [`LINE_SEPARATOR`].
/// `cleanup` is the braille code's cleanup function; it is called on each piece of the layout and on the text around it.
/// `passage` is a pair of start and end indicators that enclose the whole expression (e.g., a UEB grade 1 passage):
/// the start indicator begins the first line and the end indicator follows the last symbol (on the top line if there is
/// text after the last layout, otherwise on the last line).
pub fn layout(raw_braille: &str, style: &LayoutStyle, passage: Option<(&str, &str)>,
              cleanup: &mut dyn FnMut(String) -> String) -> String {
    let items = parse(raw_braille);
    let mut lines = vec![String::new()];
    if let Some((start, _)) = passage {
        lines[0].push_str(start);
    }
    let mut previous_block_suffix: Option<String> = None;
    for (i, item) in items.iter().enumerate() {
        match item {
            Item::Text(raw) => {
                let text = clean_text(raw, previous_block_suffix.as_deref(), cleanup);
                let text = if i == 0 { text.trim_start_matches(BLANK).to_string() } else { text };
                lines[0].push_str(&text);
                previous_block_suffix = None;
                if i + 1 == items.len() && let Some((_, end)) = passage {
                    let trimmed_len = lines[0].trim_end_matches(BLANK).len();
                    lines[0].truncate(trimmed_len);
                    lines[0].push_str(end);
                }
            },
            Item::Block(_) | Item::Stack(_, _) => {
                if style.space_after_number && ends_with_ueb_number(&lines[0]) {
                    lines[0].push(BLANK);
                }
                let (block_lines, suffix) = match item {
                    Item::Block(rows) => layout_block(rows, style, cleanup),
                    Item::Stack(row_align, rows) => (layout_stack(rows, *row_align, &style.stack, cleanup), String::new()),
                    Item::Text(_) => unreachable!(),
                };
                let start_column = lines[0].chars().count();
                for (i_line, block_line) in block_lines.iter().enumerate() {
                    if i_line == lines.len() {
                        lines.push(String::new());
                    }
                    let line = &mut lines[i_line];
                    let width = line.chars().count();
                    line.extend(std::iter::repeat_n(BLANK, start_column.saturating_sub(width)));
                    line.push_str(block_line);
                }
                previous_block_suffix = Some(suffix);
                if i + 1 == items.len() && let Some((_, end)) = passage {
                    lines[block_lines.len().max(1) - 1].push_str(end);    // after the last row of the layout
                }
            },
        }
    }
    let lines: Vec<&str> = lines.iter().map(|line| line.trim_end_matches(BLANK)).collect();
    return lines.join(&LINE_SEPARATOR.to_string());
}

#[derive(Debug, Default, Clone, Copy, PartialEq)]
enum Align {
    #[default]
    Left,
    Center,
    Right,
    Decimal,        // lined up on the decimal point (see LayoutStyle::decimal_point)
}

/// A row of a layout (the raw braille of each piece)
#[derive(Debug, Default)]
struct Row {
    prefix: String,
    cells: Vec<String>,
    aligns: Vec<Align>,     // the alignment of each cell
    suffix: String,
}

impl Row {
    /// The elements of a row are its left fence, its cells, and its right fence
    fn from_elements(mut elements: Vec<String>) -> Row {
        let (prefix, suffix) = if elements.len() < 2 {
            (String::new(), String::new())      // shouldn't happen
        } else {
            let suffix = elements.pop().unwrap();
            (elements.remove(0), suffix)
        };
        let mut aligns = Vec::with_capacity(elements.len());
        let cells = elements.into_iter()
            .map(|cell| {
                let (align, rest) = match cell.chars().next() {
                    Some(ALIGN_LEFT) => (Align::Left, &cell[ALIGN_LEFT.len_utf8()..]),
                    Some(ALIGN_CENTER) => (Align::Center, &cell[ALIGN_CENTER.len_utf8()..]),
                    Some(ALIGN_RIGHT) => (Align::Right, &cell[ALIGN_RIGHT.len_utf8()..]),
                    Some(ALIGN_DECIMAL) => (Align::Decimal, &cell[ALIGN_DECIMAL.len_utf8()..]),
                    _ => (Align::Left, cell.as_str()),
                };
                aligns.push(align);
                return rest.to_string();
            })
            .collect();
        return Row { prefix, cells, aligns, suffix };
    }
}

#[derive(Debug)]
enum Item {
    Text(String),
    Block(Vec<Row>),
    Stack(Option<Align>, Vec<StackRow>),     // the alignment of the rows if they are lined up as a whole (see layout_stack)
}

/// What a cell of a stack is
#[derive(Debug, Clone, Copy, PartialEq)]
enum StackCellKind {
    Normal,
    SkipColumn,     // a decimal point or comma in the answer of a multiplication (the partial products have a blank there)
    Sign,           // a sign that starts the row
    Operator,       // right justified; it can stick out into blank cells on its left
    Outside,        // it and the cells after it aren't part of the arrangement
}

#[derive(Debug)]
struct StackCell {
    kind: StackCellKind,
    raw: String,            // all of the cell (without the markers)
    parts: Vec<(Align, String)>,    // the parts of the cell that are lined up with the parts of other cells (see SUB_CELL)
}

#[derive(Debug)]
enum StackRow {
    Cells(Vec<StackCell>),
    Line,
}

impl StackCell {
    fn new(raw: &str) -> StackCell {
        let (kind, raw) = match raw.chars().next() {
            Some(STACK_SIGN) => (StackCellKind::Sign, &raw[STACK_SIGN.len_utf8()..]),
            Some(STACK_OUTSIDE) => (StackCellKind::Outside, &raw[STACK_OUTSIDE.len_utf8()..]),
            Some(ALIGN_RIGHT) => (StackCellKind::Operator, &raw[ALIGN_RIGHT.len_utf8()..]),
            Some(STACK_SKIP_COLUMN) => (StackCellKind::SkipColumn, &raw[STACK_SKIP_COLUMN.len_utf8()..]),
            _ => (StackCellKind::Normal, raw),
        };
        let parts = raw.split(SUB_CELL)
            .map(|part| match part.strip_prefix(ALIGN_LEFT) {
                Some(part) => (Align::Left, part.to_string()),
                None => (Align::Right, part.to_string()),
            })
            .collect();
        return StackCell { kind, raw: raw.replace([SUB_CELL, ALIGN_LEFT], ""), parts };
    }
}

/// Parse the raw braille of a stack (the part between [`STACK_START`] and [`STACK_END`]).
/// An alignment marker at the start means that the rows are lined up as a whole (see [`layout_stack`]).
fn parse_stack(raw: &str) -> Item {
    let row_align = match raw.chars().next() {
        Some(ALIGN_LEFT) => Some(Align::Left),
        Some(ALIGN_CENTER) => Some(Align::Center),
        Some(ALIGN_RIGHT) => Some(Align::Right),
        _ => None,
    };
    let mut rows = vec![];
    for row in raw.split(ROW_END) {
        let Some(row) = row.trim_start_matches(|ch| ch != ROW_START).strip_prefix(ROW_START) else {
            continue;
        };
        if row.starts_with(SEPARATION_LINE) {
            rows.push(StackRow::Line);
        } else {
            rows.push(StackRow::Cells(row.split(ELEMENT_SEPARATOR).map(StackCell::new).collect()));
        }
    }
    return Item::Stack(row_align, rows);
}

/// Split the raw braille into the text outside of layouts and the layouts.
/// Layout markers in unexpected places (which shouldn't happen) are dropped.
fn parse(raw_braille: &str) -> Vec<Item> {
    let mut items = vec![];
    let mut text = String::new();
    let mut rows: Option<Vec<Row>> = None;
    let mut elements: Option<Vec<String>> = None;     // the elements of the current row
    let mut stack: Option<String> = None;
    for ch in raw_braille.chars() {
        if let Some(stack_raw) = stack.as_mut() {
            if ch == STACK_END {
                items.push(parse_stack(stack_raw));
                stack = None;
            } else {
                stack_raw.push(ch);
            }
            continue;
        }
        if ch == STACK_START && rows.is_none() {
            if !text.is_empty() {
                items.push(Item::Text(std::mem::take(&mut text)));
            }
            stack = Some(String::new());
            continue;
        }
        let Some(block_rows) = rows.as_mut() else {
            if ch == BLOCK_START {
                if !text.is_empty() {
                    items.push(Item::Text(std::mem::take(&mut text)));
                }
                rows = Some(vec![]);
            } else if !is_layout_marker(ch) {
                text.push(ch);
            }
            continue;
        };
        match ch {
            BLOCK_END => {
                if let Some(row_elements) = elements.take() {
                    block_rows.push(Row::from_elements(row_elements));   // missing ROW_END (shouldn't happen)
                }
                items.push(Item::Block(rows.take().unwrap()));
            },
            ROW_START => {
                if let Some(row_elements) = elements.take() {
                    block_rows.push(Row::from_elements(row_elements));   // missing ROW_END (shouldn't happen)
                }
                elements = Some(vec![String::new()]);
            },
            ROW_END => {
                if let Some(row_elements) = elements.take() {
                    block_rows.push(Row::from_elements(row_elements));
                }
            },
            ELEMENT_SEPARATOR => {
                if let Some(row_elements) = elements.as_mut() {
                    row_elements.push(String::new());
                }
            },
            BLOCK_START => (),      // nested layout -- not supported
            _ => {
                if let Some(row_elements) = elements.as_mut() {
                    row_elements.last_mut().unwrap().push(ch);
                }
            },
        }
    }
    if let Some(block_rows) = rows {
        items.push(Item::Block(block_rows));    // missing BLOCK_END (shouldn't happen)
    }
    if let Some(stack_raw) = stack {
        items.push(parse_stack(&stack_raw));    // missing STACK_END (shouldn't happen)
    }
    if !text.is_empty() {
        items.push(Item::Text(text));
    }
    return items;
}

fn is_layout_marker(ch: char) -> bool {
    return matches!(ch, BLOCK_START | BLOCK_END | ROW_START | ROW_END | ELEMENT_SEPARATOR |
                        ALIGN_LEFT | ALIGN_CENTER | ALIGN_RIGHT | ALIGN_DECIMAL |
                        STACK_START | STACK_END | SEPARATION_LINE | STACK_SIGN | STACK_OUTSIDE | SUB_CELL |
                        STACK_SKIP_COLUMN);
}

/// Lay out the rows of a block. Returns the lines and the (cleaned up) right fence of the first row.
fn layout_block(rows: &[Row], style: &LayoutStyle, cleanup: &mut dyn FnMut(String) -> String) -> (Vec<String>, String) {
    struct Cell {
        lead: Vec<char>,       // a sign that sticks out to the left of the column
        body: Vec<char>,
    }

    let make_cell = |braille: &str| -> Cell {
        let n_lead = style.outdented_sign.map_or(0, |sign| sign_len(braille, sign));
        return Cell { lead: braille[..n_lead].chars().collect(), body: braille[n_lead..].chars().collect() };
    };
    let mut prefixes = Vec::with_capacity(rows.len());
    let mut suffixes = Vec::with_capacity(rows.len());
    let mut cells: Vec<Vec<Cell>> = Vec::with_capacity(rows.len());
    let mut fills: Vec<Option<char>> = Vec::with_capacity(rows.len());    // the char that fills a row (if any)
    for row in rows {
        prefixes.push(clean_piece(&row.prefix, cleanup));
        suffixes.push(clean_piece(&row.suffix, cleanup));
        let fill = match row.cells.as_slice() {
            [cell] => cell.strip_prefix(FILL).and_then(|rest| rest.chars().next()),
            _ => None,
        };
        fills.push(fill);
        if fill.is_some() {
            cells.push(vec![]);
        } else {
            cells.push(row.cells.iter()
                .map(|raw| make_cell(&clean_piece(&(style.prepare_entry)(raw), cleanup)))
                .collect());
        }
    }

    let n_columns = cells.iter().map(|row| row.len()).max().unwrap_or(0);
    let mut lead_widths = vec![0; n_columns];
    let mut body_widths = vec![0; n_columns];
    let compute_widths = |cells: &[Vec<Cell>], lead_widths: &mut Vec<usize>, body_widths: &mut Vec<usize>| {
        lead_widths.iter_mut().for_each(|width| *width = 0);
        body_widths.iter_mut().for_each(|width| *width = 0);
        for row in cells {
            for (i, cell) in row.iter().enumerate() {
                lead_widths[i] = lead_widths[i].max(cell.lead.len());
                body_widths[i] = body_widths[i].max(cell.body.len());
            }
        }
    };
    compute_widths(&cells, &mut lead_widths, &mut body_widths);
    let mut aligns: Vec<Vec<Align>> = rows.iter().map(|row| row.aligns.clone()).collect();
    if style.clean_entries_with_fences && n_columns > 0 {
        // An entry in the first/last column that touches the left/right fence (no blank between them) is cleaned up
        // with the fence because that can change it (e.g., Nemeth adds a baseline indicator after a subscript; a UEB
        // letter that touches a fence isn't "standing alone"). Which entries touch a fence depends upon the widths of
        // the columns, which can change when an entry is cleaned up with a fence, so this is repeated until it is stable.
        // There might not be a stable answer: an entry that doesn't touch the fence might need a grade 1 indicator, which
        // makes it wide enough to touch the fence, where it doesn't need the indicator (BANA 2026 Example 5-5, a "c" in
        // a centered column). In that case, the entry is cleaned up with the fence and moved next to it.
        let last = n_columns - 1;
        let n_rows = rows.len();
        let mut touches_left = vec![true; n_rows];
        let mut touches_right = vec![true; n_rows];
        for _ in 0..n_rows + 2 {
            for (i_row, row) in rows.iter().enumerate() {
                if fills[i_row].is_some() || row.cells.len() != n_columns {
                    continue;
                }
                let left = (touches_left[i_row] && !prefixes[i_row].is_empty()).then_some((row.prefix.as_str(), prefixes[i_row].as_str()));
                let right = (touches_right[i_row] && !suffixes[i_row].is_empty()).then_some((row.suffix.as_str(), suffixes[i_row].as_str()));
                if n_columns == 1 {
                    cells[i_row][0] = make_cell(&clean_entry(&(style.prepare_entry)(&row.cells[0]), left, right, cleanup));
                } else {
                    // the widest body in the column without this row's entry (from the previous pass)
                    let others_width = |cells: &[Vec<Cell>], i_column: usize| -> usize {
                        return cells.iter().enumerate()
                            .filter(|(i, row)| *i != i_row && row.len() == n_columns)
                            .map(|(_, row)| row[i_column].body.len())
                            .max().unwrap_or(0);
                    };
                    for (i_column, fence, align_to_fence) in [(0, left, Align::Left), (last, right, Align::Right)] {
                        let raw = (style.prepare_entry)(&row.cells[i_column]);
                        let (left, right) = if i_column == 0 { (fence, None) } else { (None, fence) };
                        let cell = make_cell(&clean_entry(&raw, left, right, cleanup));
                        if fence.is_some() && aligns[i_row][i_column] != align_to_fence {
                            let width = others_width(&cells, i_column);
                            let alone = make_cell(&clean_piece(&raw, cleanup));
                            if cell.body.len() < width && alone.body.len() >= width {
                                aligns[i_row][i_column] = align_to_fence;    // no stable answer -- see above
                            }
                        }
                        cells[i_row][i_column] = cell;
                    }
                }
            }
            compute_widths(&cells, &mut lead_widths, &mut body_widths);
            let mut new_touches_left = vec![false; n_rows];
            let mut new_touches_right = vec![false; n_rows];
            for (i_row, row) in cells.iter().enumerate() {
                if row.len() != n_columns {
                    continue;
                }
                let (n_before, _) = padding(row[0].lead.len(), row[0].body.len(), aligns[i_row][0], lead_widths[0], body_widths[0]);
                new_touches_left[i_row] = n_before == 0;
                let (_, n_after) = padding(row[last].lead.len(), row[last].body.len(), aligns[i_row][last], lead_widths[last], body_widths[last]);
                new_touches_right[i_row] = n_after == 0;
            }
            if new_touches_left == touches_left && new_touches_right == touches_right {
                break;
            }
            touches_left = new_touches_left;
            touches_right = new_touches_right;
        }
    }
    // line up the decimal points: pad the entries on the left so that they all have the same number of cells before it
    for i_column in 0..n_columns {
        let n_before = |cell: &Cell| {
            let body: Vec<char> = cell.body.iter().copied().map(unhighlight).collect();
            return cell.lead.len() + (style.decimal_point)(&body);
        };
        let max_before = cells.iter().zip(&aligns)
            .filter_map(|(row, aligns)| row.get(i_column).filter(|_| aligns.get(i_column) == Some(&Align::Decimal)))
            .map(n_before)
            .max();
        let Some(max_before) = max_before else { continue };
        for (row, aligns) in cells.iter_mut().zip(&aligns) {
            if aligns.get(i_column) == Some(&Align::Decimal) && let Some(cell) = row.get_mut(i_column) {
                let n_pad = max_before - n_before(cell);
                cell.body.splice(0..0, std::iter::repeat_n(BLANK, n_pad + cell.lead.len()));
                let lead = std::mem::take(&mut cell.lead);
                cell.body.splice(n_pad..n_pad + lead.len(), lead);
            }
        }
    }
    compute_widths(&cells, &mut lead_widths, &mut body_widths);
    let prefix_width = prefixes.iter().map(|prefix| prefix.chars().count()).max().unwrap_or(0);

    let mut lines = Vec::with_capacity(rows.len());
    for (i_row, row) in cells.iter().enumerate() {
        let mut line = String::new();
        pad_left(&mut line, &prefixes[i_row], prefix_width);
        if let Some(fill) = fills[i_row] {
            let width = lead_widths.iter().sum::<usize>() + body_widths.iter().sum::<usize>() +
                        style.column_gap * n_columns.saturating_sub(1);
            line.extend(std::iter::repeat_n(fill, width));
            line.push_str(&suffixes[i_row]);
            lines.push(line);
            continue;
        }
        for i_column in 0..n_columns {
            if i_column > 0 {
                line.extend(std::iter::repeat_n(BLANK, style.column_gap));
            }
            let (lead, body): (&[char], &[char]) = match row.get(i_column) {
                Some(cell) => (&cell.lead, &cell.body),
                None => (&[], &[]),
            };
            let align = aligns[i_row].get(i_column).copied().unwrap_or_default();
            let (n_before, n_after) = padding(lead.len(), body.len(), align, lead_widths[i_column], body_widths[i_column]);
            line.extend(std::iter::repeat_n(BLANK, n_before));
            line.extend(lead.iter());
            line.extend(body.iter());
            line.extend(std::iter::repeat_n(BLANK, n_after));
        }
        line.push_str(&suffixes[i_row]);
        lines.push(line);
    }
    let first_suffix = suffixes.into_iter().next().unwrap_or_default();
    return (lines, first_suffix);
}

/// Lay out elementary math (an `mstack`) and return its lines.
/// Canonicalization has turned the stack into a grid: each row has a cell for each column. Then:
/// * Each cell is cleaned up on its own, after [`StackStyle::prepare_cell`] (which removes what leads to numeric indicators).
/// * A column is as wide as its widest cell, but an operator is right justified and can stick out into blank cells on its
///   left (e.g., a multiplication sign that is wider than a digit).
/// * There is a blank between two columns if the braille code puts a space between the cells of some row (e.g., "3 lb.").
/// * A sign that starts a row (plus, minus, or a monetary symbol) is placed just left of the leftmost column used by the rows
///   above the first separation line, or just left of the row if the row starts further left (Nemeth 25.3.3).
/// * The cells that aren't part of the arrangement (e.g., "= 15") are brailled linearly after the row.
/// * The separation lines and the numeric indicators/passage are added as described by `style`.
///
/// If the columns aren't place values (e.g., "2 gal 3 qt" -- NC 25-23, 25-24), `row_align` is the alignment of the rows
/// and the rows are lined up as a whole (see [`layout_stack_rows`]).
fn layout_stack(rows: &[StackRow], row_align: Option<Align>, style: &StackStyle,
                cleanup: &mut dyn FnMut(String) -> String) -> Vec<String> {
    if let Some(row_align) = row_align {
        return layout_stack_rows(rows, row_align, style, cleanup);
    }
    /// A row of cells after cleanup
    struct CellRow {
        cells: Vec<Vec<char>>,      // the cells in the grid ([] for a blank)
        aligns: Vec<Align>,         // how each cell is justified in its column (left or right)
        is_operator: Vec<bool>,
        sign: Vec<char>,            // the sign that starts the row (it isn't in the grid)
        outside: Vec<char>,         // what isn't part of the arrangement
        has_number: bool,
    }

    let cell_lists: Vec<Option<&[StackCell]>> = rows.iter()
        .map(|row| match row {
            StackRow::Cells(cells) => Some(cells.as_slice()),
            StackRow::Line => None,
        })
        .collect();
    let n_grid_columns = cell_lists.iter().flatten().map(|cells| cells.len()).max().unwrap_or(0);
    // a column of the grid is split into as many columns as the most parts of a cell in it
    let mut n_parts = vec![1; n_grid_columns];
    for cells in cell_lists.iter().flatten() {
        for (i, cell) in cells.iter().enumerate() {
            if cell.kind != StackCellKind::Outside {
                n_parts[i] = n_parts[i].max(cell.parts.len());
            }
        }
    }
    let first_columns: Vec<usize> = n_parts.iter()
        .scan(0, |first, n| { let this = *first; *first += n; Some(this) })
        .collect();
    let n_columns: usize = n_parts.iter().sum();
    let mut gaps = vec![false; n_columns];          // gaps[i] -- a blank between column i-1 and column i
    let mut cell_rows: Vec<Option<CellRow>> = Vec::with_capacity(rows.len());   // None for a line
    for cells in &cell_lists {
        let Some(cells) = cells else {
            cell_rows.push(None);
            continue;
        };
        let i_outside = cells.iter().position(|cell| cell.kind == StackCellKind::Outside).unwrap_or(cells.len());
        let mut cell_row = CellRow {
            cells: vec![vec![]; n_columns],
            aligns: vec![Align::Right; n_columns],
            is_operator: vec![false; n_columns],
            sign: vec![],
            outside: vec![],
            has_number: cells[..i_outside].iter().any(|cell| (style.has_digit)(&cell.raw)),
        };
        let mut whole_cells: Vec<Vec<char>> = Vec::with_capacity(i_outside);     // the cleaned up cells (all parts)
        for (i, cell) in cells[..i_outside].iter().enumerate() {
            let mut whole = vec![];
            // the next cell in the row (if any) for cleaning up the cell with it
            let next = cells[i + 1..i_outside].iter()
                .find(|cell| !cell.raw.is_empty() && cell.kind != StackCellKind::Sign)
                .filter(|_| style.clean_with_next_cell && cell.parts.len() == 1 && cell.kind != StackCellKind::Sign);
            for (i_part, (align, raw)) in cell.parts.iter().enumerate() {
                let raw = (style.prepare_cell)(raw);
                let braille = match next {
                    Some(next) => {
                        let next = (style.prepare_cell)(&next.raw);
                        clean_entry(&raw, None, Some((&next, &clean_piece(&next, cleanup))), cleanup)
                    },
                    None => clean_piece(&raw, cleanup),
                };
                let mut braille: Vec<char> = braille.chars().collect();
                if braille.is_empty() && !raw.is_empty() && raw.chars().all(|ch| matches!(ch, 'W' | 'w' | '𝐖')) {
                    braille.push(BLANK);        // a cell that is a space (e.g., a space between blocks of digits)
                }
                whole.extend(&braille);
                if cell.kind == StackCellKind::Sign {
                    cell_row.sign.extend(braille);
                } else {
                    let i_column = first_columns[i] + i_part;
                    cell_row.is_operator[i_column] = cell.kind == StackCellKind::Operator;
                    cell_row.aligns[i_column] = *align;
                    cell_row.cells[i_column] = braille;
                }
            }
            whole_cells.push(if cell.kind == StackCellKind::Sign {vec![]} else {whole});
        }
        // a blank between neighboring cells if the code puts a space between them
        for i in 1..i_outside {
            if whole_cells[i - 1].is_empty() || whole_cells[i].is_empty() || gaps[first_columns[i]] {
                continue;
            }
            let together = (style.prepare_cell)(&(cells[i - 1].raw.clone() + &cells[i].raw));
            let together: Vec<char> = clean_piece(&together, cleanup).chars().map(unhighlight).collect();
            let mut spaced = whole_cells[i - 1].clone();
            spaced.push(BLANK);
            spaced.extend(&whole_cells[i]);
            spaced.iter_mut().for_each(|ch| *ch = unhighlight(*ch));
            gaps[first_columns[i]] = together == spaced;
        }
        if i_outside < cells.len() {
            let raw: String = cells[i_outside..].iter().map(|cell| cell.raw.as_str()).collect();
            cell_row.outside = clean_piece(&raw, cleanup).chars().collect();
        }
        cell_rows.push(Some(cell_row));
    }

    // Nemeth 25.4.7: the partial products (the rows between the first and last lines) leave a blank column where the answer
    //   (the last row) has a decimal point or comma. Their cells are moved left, from the right, to skip those columns
    //   (a column that is blank in the partial product, such as one that the grid has for the comma, is dropped).
    let skip_columns: Vec<usize> = match cell_lists.iter().rev().find_map(|cells| *cells) {
        Some(answer) => answer.iter().enumerate()
            .filter(|(_, cell)| cell.kind == StackCellKind::SkipColumn)
            .map(|(i, _)| first_columns[i])
            .collect(),
        None => vec![],
    };
    if !skip_columns.is_empty() {
        let i_first_line = cell_rows.iter().position(|row| row.is_none()).unwrap_or(0);
        let i_last_line = cell_rows.iter().rposition(|row| row.is_none()).unwrap_or(0);
        let n_new = skip_columns.len();     // room for the cells that are moved left
        let skip_columns: Vec<usize> = skip_columns.iter().map(|i| i + n_new).collect();
        for (i_row, row) in cell_rows.iter_mut().enumerate() {
            let Some(row) = row else { continue };
            let old_cells = std::mem::take(&mut row.cells);
            let old_aligns = std::mem::take(&mut row.aligns);
            let old_is_operator = std::mem::take(&mut row.is_operator);
            row.cells = vec![vec![]; n_columns + n_new];
            row.aligns = vec![Align::Right; n_columns + n_new];
            row.is_operator = vec![false; n_columns + n_new];
            let is_partial_product = i_first_line < i_row && i_row < i_last_line;
            let mut target = n_columns + n_new;          // one past where the next cell (moving left) goes
            for (i, ((cell, align), is_operator)) in old_cells.into_iter().zip(old_aligns).zip(old_is_operator).enumerate().rev() {
                let i = i + n_new;
                let new_i = if is_partial_product {
                    if cell.is_empty() && skip_columns.contains(&i) {
                        continue;
                    }
                    target -= 1;
                    while target > 0 && skip_columns.contains(&target) {
                        target -= 1;
                    }
                    target
                } else {
                    i
                };
                row.cells[new_i] = cell;
                row.aligns[new_i] = align;
                row.is_operator[new_i] = is_operator;
            }
        }
        for _ in 0..n_new {
            gaps.insert(0, false);
        }
    }
    let n_columns = gaps.len();

    // the widths of the columns; an operator can stick out into the blank cells on its left (if they are all blank, as far
    // as it wants to)
    let mut widths = vec![0; n_columns];
    for row in cell_rows.iter().flatten() {
        for i in 0..n_columns {
            if !row.is_operator[i] {
                widths[i] = widths[i].max(row.cells[i].len());
            }
        }
    }
    for row in cell_rows.iter().flatten() {
        for i in 0..n_columns {
            if !row.is_operator[i] || row.cells[i].len() <= widths[i] {
                continue;
            }
            let mut available = widths[i];
            let mut j = i;
            let mut is_open = true;         // all of the cells on the left are blank
            while j > 0 {
                j -= 1;
                if !row.cells[j].is_empty() {
                    is_open = false;
                    break;
                }
                available += widths[j] + usize::from(gaps[j + 1]);
            }
            if !is_open && row.cells[i].len() > available {
                widths[i] += row.cells[i].len() - available;
            }
        }
    }
    let mut column_starts = Vec::with_capacity(n_columns);
    let mut x: isize = 0;
    for i in 0..n_columns {
        if gaps[i] {
            x += 1;
        }
        column_starts.push(x);
        x += widths[i] as isize;
    }

    // where each row's cells go (cells are right justified in their column)
    let cell_start = |row: &CellRow, i: usize| -> isize {
        if row.is_operator[i] && i + 1 < n_columns && !row.cells[i + 1].is_empty() {
            // an operator is right next to what follows it (e.g., NC 25.4.3: the multiplication sign is immediately
            //   left of the multiplier), even if there is a blank between the columns
            return column_starts[i + 1] - row.cells[i].len() as isize;
        }
        return match row.aligns[i] {
            Align::Left => column_starts[i],
            _ => column_starts[i] + widths[i] as isize - row.cells[i].len() as isize,
        };
    };
    let i_first_line = cell_rows.iter().position(|row| row.is_none()).filter(|&i| i > 0).unwrap_or(cell_rows.len());
    // the pieces of each row: (start, braille, is it an operator)
    /// A piece of a row: where it starts, its braille, and whether it is an operator
    type Piece = (isize, Vec<char>, bool);
    let mut row_pieces: Vec<Option<Vec<Piece>>> = cell_rows.iter()
        .map(|row| row.as_ref().map(|row| (0..n_columns)
            .filter(|&i| !row.cells[i].is_empty())
            .map(|i| (cell_start(row, i), row.cells[i].clone(), row.is_operator[i]))
            .collect()))
        .collect();

    // The numeric indicators are lined up in a column left of the numbers (GTM 4.1.1). The rows above the first line and
    //   the rows below it each have their own column (CNIB UEB Technical, Practice C, question 2). An operator that starts
    //   a row (e.g., a multiplication sign) stays right before its number, so it goes left of the numeric indicator.
    if let Some(indicator) = style.number_indicator {
        let indicator: Vec<char> = indicator.chars().collect();
        for section in [0..i_first_line, i_first_line..cell_rows.len()] {
            let numbers_start = row_pieces[section.clone()].iter().flatten()
                .flat_map(|pieces| pieces.iter().filter(|(_, _, is_operator)| !is_operator).map(|(start, _, _)| *start))
                .min();
            let Some(numbers_start) = numbers_start else { continue };
            let indicator_start = numbers_start - indicator.len() as isize;
            for i_row in section {
                let (Some(row), Some(pieces)) = (&cell_rows[i_row], &mut row_pieces[i_row]) else { continue };
                if !row.has_number {
                    continue;
                }
                pieces.sort_by_key(|(start, _, _)| *start);
                if let Some((start, braille, true)) = pieces.first_mut() && *start + braille.len() as isize > indicator_start {
                    *start = indicator_start - braille.len() as isize;
                }
                pieces.push((indicator_start, indicator.clone(), false));
            }
        }
    }

    // signs go left of what is above the first separation line (Nemeth 25.3.3)
    let rows_start = |pieces: &[Piece]| pieces.iter().map(|(start, _, _)| *start).min();
    let sign_end = row_pieces[..i_first_line].iter().flatten().filter_map(|pieces| rows_start(pieces)).min().unwrap_or(0);
    /// A row's pieces (where each starts and its braille) and where the row ends; None for a line
    type PlacedRow = Option<(isize, Vec<(isize, Vec<char>)>)>;
    let mut placed: Vec<PlacedRow> = Vec::with_capacity(cell_rows.len());
    for (row, pieces) in cell_rows.iter().zip(row_pieces) {
        let (Some(row), Some(pieces)) = (row, pieces) else {
            placed.push(None);
            continue;
        };
        let end = pieces.iter().map(|(start, braille, _)| start + braille.len() as isize).max().unwrap_or(sign_end);
        let start = rows_start(&pieces);
        let mut pieces: Vec<(isize, Vec<char>)> = pieces.into_iter().map(|(start, braille, _)| (start, braille)).collect();
        if !row.sign.is_empty() {
            let sign_end = start.map_or(sign_end, |start| start.min(sign_end));
            pieces.push((sign_end - row.sign.len() as isize, row.sign.clone()));
        }
        placed.push(Some((end, pieces)));
    }
    let arrangement_start = placed.iter().flatten()
        .flat_map(|(_, pieces)| pieces.iter().map(|(start, _)| *start))
        .min().unwrap_or(0);
    let arrangement_end = placed.iter().flatten().map(|(end, _)| *end).max().unwrap_or(0);

    // the separation lines: Nemeth's are one cell longer on both sides than the arrangement; otherwise they are as wide
    // as the arrangement, including the signs on the left (CNIB UEB Technical, Practice C; BANA 2026 Example 6-1)
    // FIX: GTM 4.1.1 and the APH UEB tutorial (Lesson 3.2) start the line at the numbers -- which is right is being asked
    let (line_start, line_end) = if style.line_extends_past {
        (arrangement_start - 1, arrangement_end + 1)
    } else {
        (arrangement_start, arrangement_end)
    };
    let indent = style.numeric_passage.map_or(0, |(_, _, indent)| indent) as isize;
    let shift = indent - arrangement_start.min(line_start);

    let mut lines = Vec::with_capacity(rows.len() + 2);
    if let Some((start, _, _)) = style.numeric_passage {
        lines.push(start.to_string());
    }
    for (row, placed) in cell_rows.iter().zip(&placed) {
        let mut line: Vec<char> = vec![];
        let put = |line: &mut Vec<char>, start: isize, braille: &[char]| {
            let start = (start + shift).max(0) as usize;
            if line.len() < start + braille.len() {
                line.resize(start + braille.len(), BLANK);
            }
            line[start..start + braille.len()].copy_from_slice(braille);
        };
        match (row, placed) {
            (Some(row), Some((end, pieces))) => {
                for (start, braille) in pieces {
                    put(&mut line, *start, braille);
                }
                if !row.outside.is_empty() {
                    put(&mut line, *end + 1, &row.outside);
                }
            },
            _ => {
                let length = (line_end - line_start).max(0) as usize;
                let mut braille: Vec<char> = style.line_start.chars().collect();
                braille.extend(std::iter::repeat_n(style.line_char, length.saturating_sub(braille.len())));
                put(&mut line, line_start, &braille);
            },
        }
        lines.push(line.into_iter().collect::<String>());
    }
    if let Some((_, end, _)) = style.numeric_passage {
        lines.push(end.to_string());
    }
    return lines;
}

/// Lay out a stack whose rows are lined up as a whole, as `row_align` says (e.g., right justified): each row is brailled
/// linearly. A separation line is as described by `style` (Nemeth: one cell longer on both sides than the rows).
fn layout_stack_rows(rows: &[StackRow], row_align: Align, style: &StackStyle,
                     cleanup: &mut dyn FnMut(String) -> String) -> Vec<String> {
    let texts: Vec<Option<Vec<char>>> = rows.iter()
        .map(|row| match row {
            StackRow::Cells(cells) => {
                let raw: String = cells.iter().map(|cell| (style.prepare_cell)(&cell.raw)).collect();
                Some(clean_piece(&raw, cleanup).chars().collect())
            },
            StackRow::Line => None,
        })
        .collect();
    let width = texts.iter().flatten().map(|text| text.len()).max().unwrap_or(0);
    let extra = usize::from(style.line_extends_past);       // room for the line on the left
    let indent = style.numeric_passage.map_or(0, |(_, _, indent)| indent) + extra;
    let mut lines = Vec::with_capacity(rows.len() + 2);
    if let Some((start, _, _)) = style.numeric_passage {
        lines.push(start.to_string());
    }
    for text in &texts {
        let line: String = match text {
            Some(text) => {
                let n_before = match row_align {
                    Align::Right => width - text.len(),
                    Align::Center => (width - text.len()) / 2,
                    _ => 0,
                };
                std::iter::repeat_n(BLANK, indent + n_before).chain(text.iter().copied()).collect()
            },
            None => {
                let length = width + 2 * extra;
                let mut braille: Vec<char> = style.line_start.chars().collect();
                braille.extend(std::iter::repeat_n(style.line_char, length.saturating_sub(braille.len())));
                std::iter::repeat_n(BLANK, indent - extra).chain(braille).collect()
            },
        };
        lines.push(line);
    }
    if let Some((_, end, _)) = style.numeric_passage {
        lines.push(end.to_string());
    }
    return lines;
}

/// The number of blanks before and after an entry in its column.
/// The body is aligned in the body part of the column (if the space can't be split evenly when centering, the extra
/// space goes on the right); the sign (if any) is right before the body, sticking out to the left.
fn padding(lead_len: usize, body_len: usize, align: Align, lead_width: usize, body_width: usize) -> (usize, usize) {
    let extra = body_width - body_len;
    let n_before_body = match align {
        Align::Left | Align::Decimal => 0,      // decimal aligned entries were padded on the left to line them up
        Align::Center => extra / 2,
        Align::Right => extra,
    };
    return (lead_width - lead_len + n_before_body, extra - n_before_body);
}

/// Clean up an entry, using the fences it touches as context (`left`/`right` are the raw and cleaned fence).
/// If the cleaned fence isn't found at the edge of the result (the context changed it), the entry is cleaned up alone.
fn clean_entry(raw: &str, left: Option<(&str, &str)>, right: Option<(&str, &str)>,
               cleanup: &mut dyn FnMut(String) -> String) -> String {
    if left.is_none() && right.is_none() {
        return clean_piece(raw, cleanup);
    }
    let with_fences = cleanup(format!("{}{}{}", left.map_or("", |l| l.0), raw, right.map_or("", |r| r.0)));
    let mut braille = with_fences.trim_matches(BLANK);
    if let Some((_, cleaned)) = left {
        match strip_prefix(braille, cleaned) {
            Some(rest) => braille = rest,
            None => return clean_piece(raw, cleanup),
        }
    }
    if let Some((_, cleaned)) = right {
        match strip_suffix(braille, cleaned) {
            Some(rest) => braille = rest,
            None => return clean_piece(raw, cleanup),
        }
    }
    return braille.trim_matches(BLANK).to_string();
}

fn pad_left(line: &mut String, braille: &str, width: usize) {
    line.extend(std::iter::repeat_n(BLANK, width.saturating_sub(braille.chars().count())));
    line.push_str(braille);
}

/// The number of bytes of `sign` at the start of `braille` (ignoring nav highlighting), or 0 if `braille` doesn't start
/// with `sign` or if there is nothing after the sign.
fn sign_len(braille: &str, sign: &str) -> usize {
    return match strip_prefix(braille, sign) {
        Some(rest) if !rest.is_empty() => braille.len() - rest.len(),
        _ => 0,
    };
}

/// Like `str::strip_prefix`, but ignores nav highlighting (it doesn't change the number of bytes)
fn strip_prefix<'a>(braille: &'a str, prefix: &str) -> Option<&'a str> {
    return without_highlight(braille).starts_with(&without_highlight(prefix)).then(|| &braille[prefix.len()..]);
}

/// Like `str::strip_suffix`, but ignores nav highlighting
fn strip_suffix<'a>(braille: &'a str, suffix: &str) -> Option<&'a str> {
    return without_highlight(braille).ends_with(&without_highlight(suffix)).then(|| &braille[..braille.len() - suffix.len()]);
}

fn without_highlight(braille: &str) -> String {
    return braille.chars().map(unhighlight).collect();
}

/// Clean up a piece of a layout (a fence or an entry): it is a separate braille expression.
fn clean_piece(raw: &str, cleanup: &mut dyn FnMut(String) -> String) -> String {
    if raw.is_empty() {
        return String::new();
    }
    return cleanup(raw.to_string()).trim_matches(BLANK).to_string();
}

/// Clean up the text before, between, or after layouts.
/// Cleanup trims spaces at the ends, but the spaces next to a layout (e.g., after an '=') matter, so they are kept.
/// The text right after a layout follows its right fence (`previous_suffix`), so the fence is used as context for the
/// cleanup (e.g., so that a following period keeps its punctuation indicator).
fn clean_text(raw: &str, previous_suffix: Option<&str>, cleanup: &mut dyn FnMut(String) -> String) -> String {
    fn is_raw_space(ch: char) -> bool {
        return matches!(ch, 'W' | 'w' | '𝐖' | BLANK);
    }
    let has_leading_space = raw.starts_with(is_raw_space);
    let has_trailing_space = raw.ends_with(is_raw_space);

    let mut cleaned = None;
    if let Some(suffix) = previous_suffix && !suffix.is_empty() && !has_leading_space {
        let with_context = cleanup(suffix.to_string() + raw);
        if let Some(text) = strip_prefix(&with_context, suffix) {
            cleaned = Some(text.to_string());
        }
    }
    let cleaned = cleaned.unwrap_or_else(|| cleanup(raw.to_string()));
    let cleaned = cleaned.trim_matches(BLANK);
    if cleaned.is_empty() {
        return if has_leading_space || has_trailing_space { BLANK.to_string() } else { String::new() };
    }
    let mut result = String::with_capacity(cleaned.len() + 6);
    if has_leading_space {
        result.push(BLANK);
    }
    result.push_str(cleaned);
    if has_trailing_space {
        result.push(BLANK);
    }
    return result;
}

/// True if the UEB braille ends with a number (digits after a numeric indicator).
fn ends_with_ueb_number(braille: &str) -> bool {
    let mut found_digit = false;
    for ch in braille.chars().rev().map(unhighlight) {
        match ch {
            '⠁' | '⠃' | '⠉' | '⠙' | '⠑' | '⠋' | '⠛' | '⠓' | '⠊' | '⠚' => found_digit = true,
            '⠲' | '⠂' | '⠐' => (),        // decimal point, comma, numeric space
            '⠼' => return found_digit,
            _ => return false,
        }
    }
    return false;
}


#[cfg(test)]
mod tests {
    use super::*;

    /// A cleanup function that only removes the raw 'W' (space) markers
    fn simple_cleanup(raw: String) -> String {
        return raw.replace('W', "⠀");
    }

    #[test]
    fn parse_block() {
        // Purpose: the markers split the raw braille into text, rows, fences, and cells.
        let items = parse("⠁W⟦〔⠷│⠂│⠆│⠾〕〔⠷│⠒│⠲⠲│⠾〕⟧⠃");
        assert_eq!(items.len(), 3);
        match &items[1] {
            Item::Block(rows) => {
                assert_eq!(rows.len(), 2);
                assert_eq!(rows[1].prefix, "⠷");
                assert_eq!(rows[1].cells, vec!["⠒".to_string(), "⠲⠲".to_string()]);
                assert_eq!(rows[1].suffix, "⠾");
            },
            _ => panic!("expected a block"),
        }
    }

    #[test]
    fn layout_columns_are_left_justified() {
        // Purpose: the entries in a column start in the same cell, there is one blank cell between columns, and the right
        // fences line up after the widest entry of the last column.
        let lines = layout("⟦〔⠷│⠂⠂│⠆│⠾〕〔⠷│⠒│⠲⠲│⠾〕⟧", &LayoutStyle::default(), None, &mut simple_cleanup);
        assert_eq!(lines, "⠷⠂⠂⠀⠆⠀⠾\u{2028}⠷⠒⠀⠀⠲⠲⠾");
    }

    #[test]
    fn layout_centered_and_right_aligned_columns() {
        // Purpose: an alignment marker at the start of an entry centers it or right aligns it in its column; when centering
        // can't split the space evenly, the extra cell goes on the right.
        let lines = layout("⟦〔⠷│⇹⠂⠂⠂│⇥⠆│⠾〕〔⠷│⇹⠒│⇥⠲⠲│⠾〕〔⠷│⇹⠒⠒│⇥⠲│⠾〕⟧",
                           &LayoutStyle::default(), None, &mut simple_cleanup);
        assert_eq!(lines, "⠷⠂⠂⠂⠀⠀⠆⠾\u{2028}⠷⠀⠒⠀⠀⠲⠲⠾\u{2028}⠷⠒⠒⠀⠀⠀⠲⠾");
    }

    #[test]
    fn layout_centered_entry_keeps_outdented_sign() {
        // Purpose: a centered entry is centered without its outdented sign, and the sign stays right before it.
        let style = LayoutStyle { outdented_sign: Some("⠐⠤"), ..LayoutStyle::default() };
        let lines = layout("⟦〔⠷│⇹⠼⠁⠚⠚│⠾〕〔⠷│⇹⠐⠤⠼⠃│⠾〕⟧", &style, None, &mut simple_cleanup);
        assert_eq!(lines, "⠷⠀⠀⠼⠁⠚⠚⠾\u{2028}⠷⠀⠐⠤⠼⠃⠀⠾");
    }

    #[test]
    fn layout_text_goes_on_top_line() {
        // Purpose: text before and after the layout is on the first line; the other rows start under the first row.
        let lines = layout("⠁W⟦〔⠷│⠂│⠾〕〔⠷│⠆│⠾〕⟧W⠃", &LayoutStyle::default(), None, &mut simple_cleanup);
        assert_eq!(lines, "⠁⠀⠷⠂⠾⠀⠃\u{2028}⠀⠀⠷⠆⠾");
    }

    #[test]
    fn layout_outdented_sign() {
        // Purpose: with an outdented sign (UEB minus), the sign sticks out to the left of its column.
        let style = LayoutStyle { outdented_sign: Some("⠐⠤"), ..LayoutStyle::default() };
        let lines = layout("⟦〔⠷│⠼⠁│⠾〕〔⠷│⠐⠤⠼⠃│⠾〕⟧", &style, None, &mut simple_cleanup);
        assert_eq!(lines, "⠷⠀⠀⠼⠁⠾\u{2028}⠷⠐⠤⠼⠃⠾");
    }

    #[test]
    fn layout_fill_row() {
        // Purpose: a row whose only entry is a fill marker is filled with the fill char across all of the columns.
        let lines = layout("⟦〔⠷│⠂⠂│⠆│⠾〕〔⠷│┉⠄│⠾〕⟧", &LayoutStyle::default(), None, &mut simple_cleanup);
        assert_eq!(lines, "⠷⠂⠂⠀⠆⠾\u{2028}⠷⠄⠄⠄⠄⠾");
    }

    #[test]
    fn layout_passage_indicators() {
        // Purpose: passage indicators start the first line (shifting the layout) and end the last row of a final layout.
        let lines = layout("⟦〔⠷│⠂│⠾〕〔⠷│⠆│⠾〕⟧", &LayoutStyle::default(), Some(("⠰⠰⠰", "⠰⠄")), &mut simple_cleanup);
        assert_eq!(lines, "⠰⠰⠰⠷⠂⠾\u{2028}⠀⠀⠀⠷⠆⠾⠰⠄");
    }

    #[test]
    fn layout_last_entry_with_fence() {
        // Purpose: the widest entry in the last column is cleaned up with the right fence (here, the cleanup adds '⠐'
        // before the fence), and the other entries are padded to its width.
        let style = LayoutStyle { clean_entries_with_fences: true, ..LayoutStyle::default() };
        let mut cleanup = |raw: String| -> String { raw.replace("⠝⠾", "⠝⠐⠾") };
        let lines = layout("⟦〔⠷│⠁⠝│⠾〕〔⠷│⠃│⠾〕⟧", &style, None, &mut cleanup);
        assert_eq!(lines, "⠷⠁⠝⠐⠾\u{2028}⠷⠃⠀⠀⠾");
    }

    #[test]
    fn parse_stack_rows() {
        // Purpose: a stack is split into rows of cells (with their kinds and parts) and separation lines.
        let items = parse("⟪〔⠂│⠆〕〔⇠⠬│⇥⠈⠡│⠹┊⇤⠒┊⠼〕〔━〕〔⇢⠨⠅〕⟫");
        let Item::Stack(_, rows) = &items[0] else { panic!("expected a stack") };
        assert_eq!(rows.len(), 4);
        let StackRow::Cells(cells) = &rows[1] else { panic!("expected cells") };
        assert_eq!(cells[0].kind, StackCellKind::Sign);
        assert_eq!(cells[1].kind, StackCellKind::Operator);
        assert_eq!(cells[2].parts, vec![(Align::Right, "⠹".to_string()), (Align::Left, "⠒".to_string()), (Align::Right, "⠼".to_string())]);
        assert!(matches!(rows[2], StackRow::Line));
        let StackRow::Cells(cells) = &rows[3] else { panic!("expected cells") };
        assert_eq!(cells[0].kind, StackCellKind::Outside);
    }

    #[test]
    fn layout_stack_sign_and_line() {
        // Purpose: the cells are right justified in their columns, the sign goes left of the numbers above the line, and
        // the (Nemeth style) line is one cell longer than the arrangement on each side.
        let lines = layout("⟪〔⠂│⠆〕〔⇠⠬│⠒〕〔━〕〔⠂│⠢〕⟫", &LayoutStyle::default(), None, &mut simple_cleanup);
        assert_eq!(lines, "⠀⠀⠂⠆\u{2028}⠀⠬⠀⠒\u{2028}⠒⠒⠒⠒⠒\u{2028}⠀⠀⠂⠢");
    }

    #[test]
    fn layout_stack_outside_arrangement() {
        // Purpose: what isn't part of the arrangement is put after its row, after a blank.
        let lines = layout("⟪〔⠂│⠆〕〔━〕〔⠒│⠲│⇢⠨⠅│⠢〕⟫", &LayoutStyle::default(), None, &mut simple_cleanup);
        assert_eq!(lines, "⠀⠂⠆\u{2028}⠒⠒⠒⠒\u{2028}⠀⠒⠲⠀⠨⠅⠢");
    }

    #[test]
    fn ueb_number_before_layout() {
        // Purpose: a number before a layout is detected (UEB puts a space between them).
        assert!(ends_with_ueb_number("⠰⠠⠧⠀⠐⠶⠀⠼⠛"));
        assert!(!ends_with_ueb_number("⠐⠶⠀"));
        assert!(!ends_with_ueb_number("⠼⠁⠭"));
    }
}
