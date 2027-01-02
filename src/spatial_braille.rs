//! Spatial (two-dimensional) braille: <https://github.com/daisy/MathCAT/issues/317>
//!
//! When the `BrailleLineLength` preference is not 0, the braille rules mark the parts of a two-dimensional layout
//! (matrices, determinants, systems of equations, and piecewise functions) with layout markers instead of brailling them linearly.
//! [`layout`] turns that marked-up raw braille into lines of braille:
//! * the text outside of the layout and each piece of the layout are cleaned up separately by the braille code's
//!   cleanup function, so the width of each piece is known;
//! * the columns of the layout are lined up and the rows are put on separate lines;
//! * anything before or after the layout goes on its top line, except that a table of data is on lines of its own.
//!
//! The layout markers never make it into the braille that is returned. The lines are separated by [`LINE_SEPARATOR`],
//! a three-byte char like the braille chars, so that the code that works with braille positions continues to work.
//! The interface functions turn it into `'\n'`.
//!
//! The rules that write the layout markers are in `Rules/Braille/shared_spatial_rules.yaml`, except for those that are only for one
//! braille code. What a table is and what its rows are is decided before that, in `table_analysis.rs`. The layout markers are:
//! * [`BLOCK_START`] ... [`BLOCK_END`] (⟦ ... ⟧) enclose a layout (e.g., a matrix)
//! * [`ROW_START`] ... [`ROW_END`] (〔 ... 〕) enclose each row of the layout
//! * [`ELEMENT_SEPARATOR`] (│) separates the elements of a row: the left fence, the cells, and the right fence
//!   (a fence can be empty)
//! * [`ALIGN_LEFT`], [`ALIGN_CENTER`], [`ALIGN_RIGHT`], or [`ALIGN_DECIMAL`] at the start of a cell set its alignment in
//!   its column (the default is left)
//! * [`FILL`] at the start of the only cell of a row means that the following char fills the row
//!
//! Lines of math (e.g., a system of equations, a piecewise function, or an expression on several lines) are also a layout, but the rows
//! are equations or expressions that are split into cells, not separate entries (see [`layout_math_lines`]):
//! * [`MATH_LINES`] or [`MATH_LINES_UNALIGNED`] (right after [`BLOCK_START`]) marks them
//! * [`LINE_ABOVE`] (right after [`ROW_START`]) means that there is a separation line above the row
//!
//! A table of data is also a layout (see [`layout_table`]):
//! * [`TABLE`] or [`TABLE_IN_BOX`] (right after [`BLOCK_START`]) marks it
//! * [`LINE_BELOW`] (right after [`ROW_START`]) marks a row of column headings and [`LINE_ABOVE`] the row with the totals
//! * [`TABLE_NUMBER`] at the start of a cell means that the entry is a number, and [`HIDE_BOLD`] that its bold isn't shown
//! * [`CONTINUES_LEFT`] or [`CONTINUES_UP`] is the only thing in a cell if the entry on its left or above it spans its column
//!
//! The label of an equation or of a row, such as "(1)", is enclosed by [`LABEL_START`] ... [`LABEL_END`]. It is either the first thing
//! in a row or outside of a layout (it is then for all of the math). The labels are in a column of their own (see [`add_labels`]).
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
/// At the start of a piece that is passed to `cleanup`: the piece is in a numeric passage (see [`StackStyle::numeric_passage`])
pub const IN_NUMERIC_PASSAGE: char = '⎀';
/// When an entry is the only one in its row and starts with this, the char that follows it fills the row
/// (e.g., Nemeth dots across all the columns of a matrix)
pub const FILL: char = '┉';
/// At the start of a cell, how the cell is aligned in its column (e.g., from the MathML `columnalign` attr)
pub const ALIGN_LEFT: char = '⇤';
pub const ALIGN_CENTER: char = '⇹';
pub const ALIGN_RIGHT: char = '⇥';
/// The numbers in the column are lined up on their decimal points (see [`LayoutStyle::decimal_point`])
pub const ALIGN_DECIMAL: char = '⇸';

/// After [`BLOCK_START`]: the layout is lines of math (e.g., a system of equations or a piecewise function) whose columns are lined up
pub const MATH_LINES: char = '☰';
/// Like [`MATH_LINES`], but only the comparison signs are lined up in print, so the alignment isn't kept unless the terms happen
/// to line up too
pub const MATH_LINES_UNALIGNED: char = '☷';
/// After [`BLOCK_START`]: the layout is a table of data
pub const TABLE: char = '▦';
/// Like [`TABLE`], but with a box around it (the lines at the sides aren't shown)
pub const TABLE_IN_BOX: char = '▣';
/// After [`ROW_START`]: the row has the totals, so there is a separation line above it
pub const LINE_ABOVE: char = '▔';
/// After [`ROW_START`]: the row has column headings, so there is a separation line below it
pub const LINE_BELOW: char = '▁';
/// At the start of a cell of a table of data: the entry is a number
pub const TABLE_NUMBER: char = '⌗';
/// At the start of a cell of a table of data: the entry is only bold because it is a heading, so the bold isn't shown
pub const HIDE_BOLD: char = '◌';
/// The only thing in a cell of a table of data: the entry on its left spans this column
pub const CONTINUES_LEFT: char = '⇷';
/// The only thing in a cell of a table of data: the entry above it spans this row
pub const CONTINUES_UP: char = '⇡';

/// Enclose the label of a row or, outside of a layout, of all of the math
pub const LABEL_START: char = '⸢';
pub const LABEL_END: char = '⸣';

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
    /// Number of cells in a line (the `BrailleLineLength` preference)
    pub line_length: usize,
    /// Number of blank cells between columns of a matrix
    pub column_gap: usize,
    /// Changes the raw braille of a grouping symbol to the enlarged one that is used for an array (Nemeth 19.6, UEB GTM 5.2)
    pub enlarge_fence: fn(&str) -> String,
    /// If an entry starts with this sign, it sticks out to the left of the column (UEB minus signs)
    pub outdented_sign: Option<&'static str>,
    /// True if labels such as "(1)" are on the left, wherever they are in print (Nemeth 26.4.4); otherwise, they are on the right
    pub labels_on_left: bool,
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
    /// Removes the bold from the raw braille of a heading of a table
    pub remove_bold: fn(&str) -> String,
    /// The chars of the lines above and below a table of data that is in a box in print (if they are used)
    pub box_lines: Option<(char, char)>,
    /// True if the columns of lines of math are lined up as in print even if only the comparison signs are lined up (UEB,
    /// GTM 15.7). Otherwise, they are only if that lines up the terms (Nemeth, NFB Lesson 17.2c).
    pub keeps_math_lines_alignment: bool,
    /// True if a line of math is next to the enlarged fence when it is cleaned up (UEB: a letter that touches it
    /// isn't standing alone). In Nemeth, it is next to one with its normal size because there isn't a numeric indicator after the
    /// fence of a system of equations (25.10), although there is one after the enlarged fence of a matrix (3.3.3).
    pub math_lines_touch_enlarged_fence: bool,
    /// True if the blanks that are added to line up the terms of an equation affect the indicators (in UEB, a letter after
    /// them might stand alone; in Nemeth, they don't lead to a numeric indicator)
    pub alignment_blanks_count: bool,
    /// The signs that separate the terms of an equation (in the cleaned up braille)
    pub term_signs: &'static [&'static str],
    /// If the code has a format for a series of links ("f(x) = ..." followed by rows that start with "="), this is true if the
    /// raw braille starts with a comparison sign. Otherwise, the links are laid out as in print.
    pub is_link: Option<fn(&str) -> bool>,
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
    /// What starts a separation line (UEB's horizontal line mode indicator)
    pub line_start: &'static str,
    /// True if a separation line extends one cell past the arrangement on each side (Nemeth 25.3.4); otherwise it is as
    /// wide as the arrangement (including the signs on the left)
    pub line_extends_past: bool,
    /// The numeric indicator, if it is placed in a column of its own to the left of the numbers (UEB, GTM 4.1.1)
    pub number_indicator: Option<&'static str>,
    /// Number of blank cells between an arrangement (including its separation lines) and what is to the left of it
    pub gap: usize,
    /// The numeric passage indicator and terminator (on lines of their own) and how far the arrangement is indented
    pub numeric_passage: Option<(&'static str, &'static str, usize)>,
}

impl Default for StackStyle {
    fn default() -> Self {
        return StackStyle {
            prepare_cell: |raw| raw.to_string(),
            has_digit: |_| false,
            clean_with_next_cell: false,
            line_start: "",
            line_extends_past: true,
            number_indicator: None,
            gap: 1,             // Nemeth 26.6.2, 26.6.3a
            numeric_passage: None,
        };
    }
}

impl Default for LayoutStyle {
    fn default() -> Self {
        return LayoutStyle {
            line_length: 0,
            column_gap: 1,
            enlarge_fence: |raw| raw.to_string(),
            outdented_sign: None,
            labels_on_left: false,
            space_after_number: false,
            prepare_entry: |raw| raw.to_string(),
            clean_entries_with_fences: false,
            decimal_point: |braille| braille.len(),
            remove_bold: |raw| raw.replace('B', ""),
            box_lines: None,
            keeps_math_lines_alignment: false,
            math_lines_touch_enlarged_fence: false,
            alignment_blanks_count: false,
            term_signs: &[],
            is_link: None,
            stack: StackStyle::default(),
        };
    }
}

/// The raw braille with the layout markers replaced so that it is a linear (one line) expression with a space between
/// the entries and between the rows.
/// This is useful for decisions that depend upon the whole expression (e.g., whether UEB should use a grade 1 passage).
pub fn linearize(raw_braille: &str, style: &LayoutStyle) -> String {
    return parse(raw_braille).into_iter()
        .map(|item| match item {
            Item::Text(text) => text,
            Item::Label(label) => label + "W",
            Item::Block(rows) | Item::Table(_, rows) => linearize_rows(&rows, "W", style),
            Item::MathLines(_, rows) => linearize_rows(&rows, "", style),      // the cells are parts of an equation
            Item::Stack(_, rows) => rows.iter()
                .filter_map(|row| match row {
                    StackRow::Cells(cells) => Some(cells.iter().map(|cell| cell.raw.as_str()).collect::<String>()),
                    StackRow::Line => None,
                })
                .collect::<Vec<String>>().join("W"),
        })
        .collect();

    fn linearize_rows(rows: &[Row], separator: &str, style: &LayoutStyle) -> String {
        return rows.iter()
            .map(|row| {
                let cells = row.cells.iter().filter(|cell| !cell.continues_left && !cell.continues_up)
                    .map(|cell| cell.raw.as_str()).collect::<Vec<&str>>();
                let label = if row.label.is_empty() {String::new()} else {row.label.clone() + "W"};
                return label + &(style.enlarge_fence)(&row.prefix) + &cells.join(separator) + &(style.enlarge_fence)(&row.suffix);
            })
            .collect::<Vec<String>>().join("W");
    }
}

/// True if the raw braille has a layout that [`layout`] needs to lay out.
pub fn has_layout(raw_braille: &str) -> bool {
    return raw_braille.contains([BLOCK_START, STACK_START, LABEL_START]);
}

/// True if the raw braille has a table of data. Its entries are separate things, so there isn't an indicator for all of it.
pub fn has_table(raw_braille: &str) -> bool {
    return raw_braille.contains([TABLE, TABLE_IN_BOX]);
}

/// Turn the raw braille, which contains layout markers, into lines of braille separated by [`LINE_SEPARATOR`].
/// `cleanup` is the braille code's cleanup function; it is called on each piece of the layout and on the text around it.
/// `passage` is a pair of start and end indicators that enclose the whole expression (e.g., a UEB grade 1 passage):
/// the start indicator begins the first line and the end indicator follows the last symbol (on the top line if there is
/// text after the last layout, otherwise on the last line).
///
/// If a piece has [`ELEMENT_SEPARATOR`]s in it, `cleanup` cleans it up as if they aren't there and returns it with the same number
/// of separators, which show where each part is in the cleaned up braille (a blank between two parts is next to a separator).
pub fn layout(raw_braille: &str, style: &LayoutStyle, passage: Option<(&str, &str)>,
              cleanup: &mut dyn FnMut(String) -> String) -> String {
    let items = parse(raw_braille);
    // A numeric passage encloses everything, such as the item numbers and all of the problems in a series (GTM 4.1.7, BANA 2026 §6).
    //   It also sets grade 1 mode (GTM 4.1), so there isn't a grade 1 passage.
    let numeric_passage = style.stack.numeric_passage.filter(|_| items.iter().any(|item| matches!(item, Item::Stack(_, _))));
    let passage = passage.filter(|_| numeric_passage.is_none());
    let cleanup: &mut dyn FnMut(String) -> String = if numeric_passage.is_some() {
        &mut |raw| cleanup(IN_NUMERIC_PASSAGE.to_string() + &raw)
    } else {
        cleanup
    };
    let mut lines = vec![String::new()];
    let mut labels: Vec<(usize, String)> = vec![];      // the line that each label is on
    // the labels on the left are before the start of the passage, and those on the right are before its end
    let mut passage_end = 0;                            // the line that the passage ends on
    if let Some((start, _)) = passage {
        lines[0].push_str(start);
    }
    // what is before the text that follows a layout: its raw and cleaned up braille
    let mut previous_block_end: Option<(String, String)> = None;
    let mut text_line = 0;      // text goes on the top line, except that punctuation goes after the last entry of a table
    let mut is_after_table = false;
    for (i, item) in items.iter().enumerate() {
        match item {
            Item::Label(raw) => labels.push((0, clean_piece(raw, cleanup))),
            Item::Text(raw) if is_after_table && raw.starts_with(['W', BLANK]) => {
                // it isn't punctuation; there is a blank line between a table and text (Braille Formats 11.2.5d)
                lines.extend([String::new(), clean_text(raw, None, cleanup).trim_matches(BLANK).to_string()]);
            },
            Item::Text(raw) if i > 0 && matches!(items[i-1], Item::Stack(_, _)) && (raw.starts_with(['W', BLANK]) || raw.contains(['N', 'L'])) => {
                // it isn't punctuation (e.g., it is the number of the next problem -- Nemeth 26.6.3b)
                pad_lines(&mut lines, style.stack.gap.max(2));
                lines[0].push_str(clean_text(raw, None, cleanup).trim_start_matches(BLANK));
                passage_end = 0;
            },
            Item::Text(raw) => {
                let context = previous_block_end.as_ref().map(|(raw, cleaned)| (raw.as_str(), cleaned.as_str()));
                let text = clean_text(raw, context, cleanup);
                let text = if i == 0 { text.trim_start_matches(BLANK).to_string() } else { text };
                if !text.starts_with(BLANK) {
                    // the first line of math, if there isn't a right fence, can be shorter than the others: punctuation goes right after it
                    let trimmed_len = lines[text_line].trim_end_matches(BLANK).len();
                    if previous_block_end.is_some() {
                        lines[text_line].truncate(trimmed_len);
                    }
                }
                lines[text_line].push_str(&text);
                text_line = 0;
                previous_block_end = None;
                passage_end = 0;
            },
            Item::Block(_) | Item::MathLines(_, _) | Item::Table(_, _) | Item::Stack(_, _) => {
                is_after_table = matches!(item, Item::Table(_, _));
                if style.space_after_number && !is_after_table && ends_with_ueb_number(&lines[0]) {
                    lines[0].push(BLANK);
                }
                let mut first_line = 0;
                let (block_lines, block_end) = match item {
                    Item::Block(rows) => {
                        let (block_lines, suffix) = layout_block(rows, style, cleanup);
                        labels.extend(clean_labels(rows, cleanup));
                        (block_lines, (suffix.clone(), suffix))
                    },
                    Item::MathLines(keep_alignment, rows) => {
                        let (block_lines, first_lines, block_end) = layout_math_lines(rows, *keep_alignment, style, cleanup);
                        labels.extend(clean_labels(rows, cleanup).into_iter().map(|(i_row, label)| (first_lines[i_row], label)));
                        (block_lines, block_end)
                    },
                    Item::Table(has_box, rows) => {
                        let (block_lines, i_last_row, block_end) = layout_table(rows, *has_box, style, cleanup);
                        // a table begins in cell 1, and there is a blank line between text and it (NFB Practice 18C, Braille Formats 11.2.5d)
                        if lines.iter().any(|line| !line.trim_matches(BLANK).is_empty()) {
                            lines.push(String::new());
                            first_line = lines.len();
                        }
                        text_line = first_line + i_last_row;
                        (block_lines, block_end)
                    },
                    Item::Stack(row_align, rows) => {
                        pad_lines(&mut lines, style.stack.gap);
                        (layout_stack(rows, *row_align, &style.stack, cleanup), Default::default())
                    },
                    Item::Text(_) | Item::Label(_) => unreachable!(),
                };
                // the top line isn't always the longest one
                let start_column = lines[first_line.min(lines.len())..].iter().map(|line| line.chars().count()).max().unwrap_or(0);
                for (i_line, block_line) in block_lines.iter().enumerate() {
                    if first_line + i_line == lines.len() {
                        lines.push(String::new());
                    }
                    let line = &mut lines[first_line + i_line];
                    let width = line.chars().count();
                    line.extend(std::iter::repeat_n(BLANK, start_column.saturating_sub(width)));
                    line.push_str(block_line);
                }
                previous_block_end = Some(block_end);
                passage_end = first_line + block_lines.len().max(1) - 1;    // after the last row of the layout
            },
        }
    }
    for line in &mut lines {
        line.truncate(line.trim_end_matches(BLANK).len());
    }
    add_labels(&mut lines, &labels, style.labels_on_left);
    if let Some((_, end)) = passage {
        if !style.labels_on_left {
            passage_end = labels.iter().map(|(i_line, _)| *i_line).fold(passage_end, usize::max);
        }
        lines[passage_end].push_str(end);
    }
    if let Some((start, end, indent)) = numeric_passage {
        let indent = if matches!(items[0], Item::Stack(_, _)) {indent} else {0};     // an item number starts in cell 1 (GTM 4.1.7)
        lines = std::iter::once(start.to_string())
            .chain(lines.into_iter().map(|line| blanks(indent) + &line))
            .chain([end.to_string()])
            .collect();
    }
    return lines.join(&LINE_SEPARATOR.to_string());

    /// Make the first line extend `gap` cells past everything that is in the lines so far (if there is anything)
    fn pad_lines(lines: &mut [String], gap: usize) {
        for line in lines.iter_mut() {
            line.truncate(line.trim_end_matches(BLANK).len());
        }
        let width = lines.iter().map(|line| line.chars().count()).max().unwrap_or(0);
        if width > 0 {
            let n_blanks = width + gap - lines[0].chars().count();
            lines[0].push_str(&blanks(n_blanks));
        }
    }

    /// The cleaned up labels and which rows they are for
    fn clean_labels(rows: &[Row], cleanup: &mut dyn FnMut(String) -> String) -> Vec<(usize, String)> {
        return rows.iter().enumerate()
            .filter(|(_, row)| !row.label.is_empty())
            .map(|(i_row, row)| (i_row, clean_piece(&row.label, cleanup)))
            .collect();
    }
}

/// Add the labels (each with the line it is on) in a column of their own that is separated from everything else by a blank (NC 26.6.2)
fn add_labels(lines: &mut [String], labels: &[(usize, String)], on_left: bool) {
    if labels.is_empty() {
        return;
    }
    let mut label_column = vec![String::new(); lines.len()];
    for (i_line, label) in labels {
        let text = &mut label_column[*i_line];
        if !text.is_empty() {
            text.push(BLANK);
        }
        text.push_str(label);
    }
    let (left, right) = if on_left {(&label_column[..], &lines[..])} else {(&lines[..], &label_column[..])};
    let left_width = left.iter().map(|line| line.chars().count()).max().unwrap_or(0);
    let joined: Vec<String> = left.iter().zip(right)
        .map(|(left, right)| {
            if right.is_empty() {
                return left.clone();
            }
            return left.clone() + &blanks(left_width - left.chars().count() + 1) + right;
        })
        .collect();
    lines.clone_from_slice(&joined);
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
    label: String,          // e.g., "(1)"
    prefix: String,         // the left fence
    cells: Vec<Cell>,
    suffix: String,         // the right fence
    is_heading: bool,       // there is a separation line below it
    is_total: bool,         // there is a separation line above it
}

/// A cell of a row: its raw braille and what the markers at its start say
#[derive(Debug, Default)]
struct Cell {
    raw: String,
    align: Align,
    is_fill: bool,
    is_number: bool,
    hide_bold: bool,
    continues_left: bool,
    continues_up: bool,
}

impl Row {
    /// The elements of a row are its left fence, its cells, and its right fence
    fn from_elements(mut elements: Vec<String>) -> Row {
        if elements.len() < 2 {
            return Row::default();      // shouldn't happen
        }
        let suffix = elements.pop().unwrap();
        let prefix = elements.remove(0);
        let (label, prefix) = match prefix.split_once(LABEL_END) {
            Some((label, prefix)) => (label.replace(LABEL_START, ""), prefix.to_string()),
            None => (String::new(), prefix),
        };
        return Row {
            label,
            cells: elements.iter().map(|element| Cell::new(element)).collect(),
            suffix,
            is_heading: prefix.starts_with(LINE_BELOW),
            is_total: prefix.starts_with(LINE_ABOVE),
            prefix: prefix.replace([LINE_ABOVE, LINE_BELOW], ""),
        };
    }
}

impl Cell {
    fn new(element: &str) -> Cell {
        let mut cell = Cell::default();
        let raw = element.trim_start_matches(|ch| {
            match ch {
                ALIGN_LEFT => cell.align = Align::Left,
                ALIGN_CENTER => cell.align = Align::Center,
                ALIGN_RIGHT => cell.align = Align::Right,
                ALIGN_DECIMAL => cell.align = Align::Decimal,
                FILL => cell.is_fill = true,
                TABLE_NUMBER => cell.is_number = true,
                HIDE_BOLD => cell.hide_bold = true,
                CONTINUES_LEFT => cell.continues_left = true,
                CONTINUES_UP => cell.continues_up = true,
                _ => return false,
            }
            return true;
        }).to_string();
        cell.raw = raw;
        return cell;
    }
}

#[derive(Debug)]
enum Item {
    Text(String),
    Label(String),              // the label for all of the math
    Block(Vec<Row>),
    MathLines(bool, Vec<Row>),     // true if the columns are lined up in print (see MATH_LINES and MATH_LINES_UNALIGNED)
    Table(bool, Vec<Row>),      // true if there is a box around it (see TABLE and TABLE_IN_BOX)
    Stack(Option<Align>, Vec<StackRow>),     // the alignment of the rows if they are lined up as a whole (see layout_stack)
}

/// What a cell of a stack is
#[derive(Debug, Clone, Copy, PartialEq)]
enum StackCellKind {
    Normal,
    SkipColumn,     // a decimal point or comma in the answer of a multiplication (the partial products have a blank there)
    Sign,           // a sign that starts the row
    Operator,       // it is right next to what follows it if it starts the row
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
    let mut kind: Option<char> = None;                // the marker for what the rows are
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
            } else if ch == LABEL_START && !text.is_empty() {
                items.push(Item::Text(std::mem::take(&mut text)));
            } else if ch == LABEL_END {
                items.push(Item::Label(std::mem::take(&mut text)));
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
                let rows = rows.take().unwrap();
                items.push(match kind.take() {
                    Some(MATH_LINES) => Item::MathLines(true, rows),
                    Some(MATH_LINES_UNALIGNED) => Item::MathLines(false, rows),
                    Some(TABLE) => Item::Table(false, rows),
                    Some(TABLE_IN_BOX) => Item::Table(true, rows),
                    _ => Item::Block(rows),
                });
            },
            MATH_LINES | MATH_LINES_UNALIGNED | TABLE | TABLE_IN_BOX => kind = Some(ch),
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
    return matches!(ch, BLOCK_START | BLOCK_END | ROW_START | ROW_END | ELEMENT_SEPARATOR | FILL |
                        ALIGN_LEFT | ALIGN_CENTER | ALIGN_RIGHT | ALIGN_DECIMAL |
                        MATH_LINES | MATH_LINES_UNALIGNED | TABLE | TABLE_IN_BOX | LINE_ABOVE | LINE_BELOW |
                        TABLE_NUMBER | HIDE_BOLD | CONTINUES_LEFT | CONTINUES_UP |
                        STACK_START | STACK_END | SEPARATION_LINE | STACK_SIGN | STACK_OUTSIDE | SUB_CELL | STACK_SKIP_COLUMN | IN_NUMERIC_PASSAGE |
                        LABEL_START | LABEL_END);
}

/// Lay out the rows of a block. Returns the lines and the (cleaned up) right fence of the first row.
fn layout_block(rows: &[Row], style: &LayoutStyle, cleanup: &mut dyn FnMut(String) -> String) -> (Vec<String>, String) {
    struct Entry {
        lead: Vec<char>,       // a sign that sticks out to the left of the column
        body: Vec<char>,
    }

    /// The number of blanks before and after an entry (see [`padding`]).
    /// A centered entry (omission dots) is centered on the entry above it if that one isn't centered (GTM 15.4): the other
    /// entries are left adjusted, so the middle of the column can be past the end of most of them.
    fn place_entry(cells: &[Vec<Entry>], aligns: &[Vec<Align>], i_row: usize, i_column: usize, lead_width: usize, body_width: usize) -> (usize, usize) {
        let (lead_len, body_len) = cells[i_row].get(i_column).map_or((0, 0), |cell| (cell.lead.len(), cell.body.len()));
        let align_of = |i_row: usize| aligns[i_row].get(i_column).copied().unwrap_or_default();
        let align = align_of(i_row);
        if align == Align::Center {
            let above = (0..i_row).rev()
                .filter(|&i| align_of(i) != Align::Center)
                .find_map(|i| cells[i].get(i_column).filter(|cell| !cell.body.is_empty()));
            if let Some(above) = above {
                let center_width = above.body.len().max(body_len);
                let (n_before, n_after) = padding(lead_len, body_len, align, lead_width, center_width);
                return (n_before, n_after + body_width.saturating_sub(center_width));
            }
        }
        return padding(lead_len, body_len, align, lead_width, body_width);
    }

    let make_entry = |braille: &str, align: Align| -> Entry {
        // what is left of the decimal point is lined up as a whole
        let n_lead = if align == Align::Decimal {0} else {style.outdented_sign.map_or(0, |sign| sign_len(braille, sign))};
        return Entry { lead: braille[..n_lead].chars().collect(), body: braille[n_lead..].chars().collect() };
    };
    let fences = rows.iter().map(|row| ((style.enlarge_fence)(&row.prefix), (style.enlarge_fence)(&row.suffix))).collect::<Vec<(String, String)>>();
    let prefixes = fences.iter().map(|(prefix, _)| clean_piece(prefix, cleanup)).collect::<Vec<String>>();
    let suffixes = fences.iter().map(|(_, suffix)| clean_piece(suffix, cleanup)).collect::<Vec<String>>();
    let mut aligns: Vec<Vec<Align>> = rows.iter().map(|row| row.cells.iter().map(|cell| cell.align).collect()).collect();
    let mut cells: Vec<Vec<Entry>> = Vec::with_capacity(rows.len());
    let mut fills: Vec<Option<char>> = Vec::with_capacity(rows.len());    // the char that fills a row (if any)
    for row in rows {
        let fill = match row.cells.as_slice() {
            [cell] if cell.is_fill => cell.raw.chars().next(),
            _ => None,
        };
        fills.push(fill);
        if fill.is_some() {
            cells.push(vec![]);
        } else {
            cells.push(row.cells.iter()
                .map(|cell| make_entry(&clean_piece(&(style.prepare_entry)(&cell.raw), cleanup), cell.align))
                .collect());
        }
    }

    let n_columns = cells.iter().map(|row| row.len()).max().unwrap_or(0);
    let mut lead_widths = vec![0; n_columns];
    let mut body_widths = vec![0; n_columns];
    let compute_widths = |cells: &[Vec<Entry>], lead_widths: &mut Vec<usize>, body_widths: &mut Vec<usize>| {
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
    if style.clean_entries_with_fences && n_columns > 0 {
        // An entry in the first/last column that touches the left/right fence (no blank between them) is cleaned up
        // with the fence because that can change it (e.g., Nemeth adds a baseline indicator after a subscript; a UEB
        // letter that touches a fence isn't "standing alone"). Which entries touch a fence depends upon the widths of
        // the columns, which can change when an entry is cleaned up with a fence, so this is repeated until it is stable.
        // There might not be a stable answer: an entry that doesn't touch the fence might need a grade 1 indicator, which
        // makes it wide enough to touch the fence, where it doesn't need the indicator (BANA 2026 Example 5-5, the "c").
        // In that case, the entry is cleaned up with the fence and moved next to it.
        let last = n_columns - 1;
        let n_rows = rows.len();
        let mut touches_left = vec![true; n_rows];
        let mut touches_right = vec![true; n_rows];
        for _ in 0..n_rows + 2 {
            for (i_row, row) in rows.iter().enumerate() {
                if fills[i_row].is_some() || row.cells.len() != n_columns {
                    continue;
                }
                let left = (touches_left[i_row] && !prefixes[i_row].is_empty()).then_some((fences[i_row].0.as_str(), prefixes[i_row].as_str()));
                let right = (touches_right[i_row] && !suffixes[i_row].is_empty()).then_some((fences[i_row].1.as_str(), suffixes[i_row].as_str()));
                if n_columns == 1 {
                    cells[i_row][0] = make_entry(&clean_entry(&(style.prepare_entry)(&row.cells[0].raw), left, right, cleanup), row.cells[0].align);
                } else {
                    // the widest body in the column without this row's entry (from the previous pass)
                    let others_width = |cells: &[Vec<Entry>], i_column: usize| -> usize {
                        return cells.iter().enumerate()
                            .filter(|(i, row)| *i != i_row && row.len() == n_columns)
                            .map(|(_, row)| row[i_column].body.len())
                            .max().unwrap_or(0);
                    };
                    for (i_column, fence, align_to_fence) in [(0, left, Align::Left), (last, right, Align::Right)] {
                        let raw = (style.prepare_entry)(&row.cells[i_column].raw);
                        let (left, right) = if i_column == 0 { (fence, None) } else { (None, fence) };
                        let cell = make_entry(&clean_entry(&raw, left, right, cleanup), row.cells[i_column].align);
                        if fence.is_some() && aligns[i_row][i_column] != align_to_fence {
                            let width = others_width(&cells, i_column);
                            let alone = make_entry(&clean_piece(&raw, cleanup), row.cells[i_column].align);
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
                let (n_before, _) = place_entry(&cells, &aligns, i_row, 0, lead_widths[0], body_widths[0]);
                new_touches_left[i_row] = n_before == 0;
                let (_, n_after) = place_entry(&cells, &aligns, i_row, last, lead_widths[last], body_widths[last]);
                new_touches_right[i_row] = n_after == 0;
            }
            if new_touches_left == touches_left && new_touches_right == touches_right {
                break;
            }
            touches_left = new_touches_left;
            touches_right = new_touches_right;
        }
    }
    for i_column in 0..n_columns {
        let mut entries = cells.iter_mut().zip(&aligns)
            .filter(|(_, aligns)| aligns.get(i_column) == Some(&Align::Decimal))
            .filter_map(|(row, _)| row.get_mut(i_column).map(|cell| &mut cell.body))
            .collect::<Vec<&mut Vec<char>>>();
        line_up_decimal_points(&mut entries, style);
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
            let (n_before, n_after) = place_entry(&cells, &aligns, i_row, i_column, lead_widths[i_column], body_widths[i_column]);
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

/// Lay out lines of math (e.g., a system of equations or a piecewise function). Returns the lines, the line that each row starts on (not
/// counting a separation line above it), and what the text after it follows (the raw and cleaned up braille of the right fence or, if there isn't one, of the last cell of the first row).
///
/// The cells of a row are parts of an equation, so the row is cleaned up as a whole: the numeric indicators, etc., are the same as
/// if the equation were on a line by itself (Nemeth 25.9, NFB Lesson 17.2). Then:
/// * If the alignment is kept, the cells are lined up in their columns. There is a blank between two columns only if the code
///   puts one there in some row (e.g., next to an equals sign, but not next to a plus sign).
/// * Otherwise, each row starts right after the left fence. `keep_alignment` is false if only the comparison signs are lined
///   up in print. The alignment is kept anyway if that lines up the terms (compare Nemeth Example 25-73 with NFB Example 17-2).
/// * If there is a separation line, it is a computation (Nemeth Example 25-75), so the rules for spatial addition are used.
fn layout_math_lines(rows: &[Row], keep_alignment: bool, style: &LayoutStyle,
                     cleanup: &mut dyn FnMut(String) -> String) -> (Vec<String>, Vec<usize>, (String, String)) {
    let has_line = rows.iter().any(|row| row.is_total);
    // the numeric indicators can only be left out if the code doesn't put them somewhere else
    let is_computation = has_line && style.stack.number_indicator.is_none() && style.stack.numeric_passage.is_none();
    let raw_rows: Vec<Vec<String>> = rows.iter()
        .map(|row| {
            return row.cells.iter().enumerate()
                .map(|(i, cell)| {
                    if is_computation {
                        (style.stack.prepare_cell)(&cell.raw)
                    } else if i == 0 && !row.prefix.is_empty() {
                        (style.prepare_entry)(&cell.raw)      // it touches the fence, so it is like an entry of an array
                    } else {
                        cell.raw.clone()
                    }
                })
                .collect();
        })
        .collect();
    let n_rows = rows.len();
    let n_columns = raw_rows.iter().map(|row| row.len()).max().unwrap_or(0);
    let prefixes: Vec<String> = rows.iter().map(|row| clean_piece(&(style.enlarge_fence)(&row.prefix), cleanup)).collect();
    let suffixes: Vec<String> = rows.iter().map(|row| clean_piece(&(style.enlarge_fence)(&row.suffix), cleanup)).collect();
    let prefix_width = prefixes.iter().map(|prefix| prefix.chars().count()).max().unwrap_or(0);
    let context_fence = if style.math_lines_touch_enlarged_fence {style.enlarge_fence} else {|raw: &str| raw.to_string()};
    let context_fences: Vec<(String, String)> = rows.iter().map(|row| (context_fence(&row.prefix), context_fence(&row.suffix))).collect();

    let mut add_blank = vec![vec![false; n_columns]; n_rows];    // blanks before a cell that are only there for the alignment
    let mut touches_right = vec![true; n_rows];                 // the row's last cell touches the right fence
    let mut cells = clean_rows(&raw_rows, &context_fences, &add_blank, &touches_right, cleanup);
    let gaps: Vec<bool> = (0..n_columns).map(|i| cells.iter().any(|row| row.get(i).is_some_and(|cell| cell.blank_before))).collect();
    let keep_alignment = keep_alignment || style.keeps_math_lines_alignment || has_line || are_terms_aligned(&cells, rows, style.term_signs);

    let mut row_lines: Vec<Vec<char>> = vec![];     // the rows without the fences
    // What a row looks like depends upon what its cells touch and that depends upon how wide the columns are, which can change when
    // the rows are cleaned up again. Blanks are only added, never removed, so this ends.
    for _ in 0..n_rows + n_columns + 2 {
        let widths: Vec<usize> = (0..n_columns)
            .map(|i| cells.iter().filter_map(|row| row.get(i)).map(|cell| cell.braille.len()).max().unwrap_or(0))
            .collect();
        let mut new_add_blank = add_blank.clone();
        row_lines = cells.iter().enumerate()
            .map(|(i_row, row)| {
                let mut line = vec![];
                for (i, cell) in row.iter().enumerate() {
                    if !keep_alignment {
                        if cell.blank_before {
                            line.push(BLANK);
                        }
                        line.extend(&cell.braille);
                        continue;
                    }
                    if gaps[i] {
                        line.push(BLANK);
                    }
                    let align = match rows[i_row].cells[i].align {
                        Align::Decimal => Align::Right,     // not worth doing more for something that isn't valid MathML
                        align => align,
                    };
                    let (n_before, n_after) = padding(0, cell.braille.len(), align, 0, widths[i]);
                    line.extend(std::iter::repeat_n(BLANK, n_before));
                    if !cell.braille.is_empty() && line.last() == Some(&BLANK) && !cell.blank_before {
                        new_add_blank[i_row][i] = true;
                    }
                    line.extend(&cell.braille);
                    line.extend(std::iter::repeat_n(BLANK, n_after));
                }
                line.truncate(line.iter().rposition(|&ch| ch != BLANK).map_or(0, |i| i + 1));
                return line;
            })
            .collect();
        let width = row_lines.iter().map(|line| line.len()).max().unwrap_or(0);
        let new_touches_right: Vec<bool> = row_lines.iter().map(|line| line.len() == width).collect();
        if !style.alignment_blanks_count {
            new_add_blank = add_blank.clone();
        }
        if new_touches_right == touches_right && new_add_blank == add_blank {
            break;
        }
        touches_right = new_touches_right;
        add_blank = new_add_blank;
        cells = clean_rows(&raw_rows, &context_fences, &add_blank, &touches_right, cleanup);
    }

    let width = row_lines.iter().map(|line| line.len()).max().unwrap_or(0);
    let has_fences = prefixes.iter().chain(&suffixes).any(|fence| !fence.is_empty());
    let n_extra = usize::from(has_line && style.stack.line_extends_past);       // room for the line on the left
    let mut lines = Vec::with_capacity(n_rows);
    let mut first_lines = Vec::with_capacity(n_rows);
    for (i_row, row) in rows.iter().enumerate() {
        if row.is_total {
            lines.push(separation_line(style.stack.line_start, width + 2*n_extra));
        }
        first_lines.push(lines.len());
        if !keep_alignment && !has_fences && let Some(is_link) = style.is_link {
            // Nemeth 26.5.3b: what the links belong to (the anchor) is on a line of its own, and the links are indented two cells.
            //   A row that continues a link is indented two more cells.
            let starts_with_empty = |i: usize| raw_rows.get(i).is_some_and(|row| row.len() > 1 && cells[i][0].braille.is_empty());
            let is_link_row = |i: usize| starts_with_empty(i) && raw_rows[i].iter().find(|raw| !raw.is_empty()).is_some_and(|raw| is_link(raw));
            if i_row > 0 && starts_with_empty(i_row) {
                let indent = if is_link_row(i_row) {2} else {4};
                lines.push(blanks(indent) + &row_lines[i_row].iter().collect::<String>());
                continue;
            }
            if (i_row + 1..n_rows).take_while(|&i| starts_with_empty(i)).any(is_link_row) {
                let anchor = &cells[i_row][0].braille;
                let link: String = row_lines[i_row][anchor.len()..].iter().collect();
                lines.push(anchor.iter().collect());
                lines.push(blanks(2) + link.trim_start_matches(BLANK));
                continue;
            }
        }
        let mut line = blanks(n_extra);
        pad_left(&mut line, &prefixes[i_row], prefix_width);
        line.extend(&row_lines[i_row]);
        line.push_str(&blanks(width - row_lines[i_row].len()));
        line.push_str(&suffixes[i_row]);
        lines.push(line);
    }

    let end = match suffixes.first() {
        Some(suffix) if !suffix.is_empty() => (suffix.clone(), suffix.clone()),
        _ => {
            let raw = raw_rows.first().and_then(|row| row.iter().rev().find(|raw| !raw.is_empty())).cloned().unwrap_or_default();
            let cleaned = clean_piece(&raw, cleanup);
            (raw, cleaned)
        },
    };
    return (lines, first_lines, end);

    struct CleanCell {
        braille: Vec<char>,
        blank_before: bool,     // the code puts a blank between this cell and the one before it
    }

    /// Clean up each row as a whole and split the result into its cells.
    fn clean_rows(raw_rows: &[Vec<String>], fences: &[(String, String)], add_blank: &[Vec<bool>], touches_right: &[bool],
                  cleanup: &mut dyn FnMut(String) -> String) -> Vec<Vec<CleanCell>> {
        let mut result = Vec::with_capacity(raw_rows.len());
        for (i_row, (left, right)) in fences.iter().enumerate() {
            let mut raw = left.clone();
            for (cell, &add_blank) in raw_rows[i_row].iter().zip(&add_blank[i_row]) {
                raw.push(ELEMENT_SEPARATOR);
                if add_blank {
                    raw.push('W');
                }
                raw.push_str(cell);
            }
            raw.push(ELEMENT_SEPARATOR);
            if touches_right[i_row] {
                raw.push_str(right);
            }
            let cleaned = cleanup(raw);
            let parts: Vec<&str> = cleaned.split(ELEMENT_SEPARATOR).collect();
            let n_cells = raw_rows[i_row].len();
            result.push(parts.iter().enumerate().skip(1).take(n_cells)
                .map(|(i, part)| {
                    // the blank can be at the end of an earlier part if there are empty cells
                    let previous = parts[1..i].iter().rev().find(|part| !part.is_empty());
                    let blank_before = !part.trim_matches(BLANK).is_empty() &&
                        previous.is_some_and(|previous| previous.ends_with(BLANK) || part.starts_with(BLANK));
                    return CleanCell { braille: part.trim_matches(BLANK).chars().collect(), blank_before };
                })
                .collect());
        }
        return result;
    }

    /// True if the terms line up when the first cells of the rows are right justified: the signs between the terms are in the
    /// same columns in all of the rows.
    fn are_terms_aligned(cells: &[Vec<CleanCell>], rows: &[Row], term_signs: &[&str]) -> bool {
        let mut first_places: Option<Vec<usize>> = None;
        for (row, cells) in rows.iter().zip(cells) {
            let Some(cell) = cells.first() else { return false };
            if cells.len() < 2 || row.cells[0].align != Align::Right {
                return false;
            }
            let braille: String = cell.braille.iter().copied().map(unhighlight).collect();
            let mut places: Vec<usize> = term_signs.iter()
                .flat_map(|sign| braille.match_indices(sign).map(|(i, _)| i))
                .filter(|&i| i > 0)          // a sign at the start belongs to the first term
                .map(|i| braille.len() - i)
                .collect();
            places.sort();
            if places.is_empty() || first_places.as_ref().is_some_and(|first_places| *first_places != places) {
                return false;
            }
            first_places = Some(places);
        }
        return first_places.is_some();
    }
}

/// Lay out a table of data. Returns the lines, which of them is the last row, and the (raw and cleaned up) last entry of that row.
///
/// Both Nemeth (NFB Lesson 18) and UEB (GTM 4.3) follow BANA's "Braille Formats" (2016), section 11:
/// * There are two blanks between columns (11.2.5b), or one if all of the data are numbers and the table is too wide otherwise (11.7.1k).
/// * Column headings are left justified and have a separation line under them as wide as the column (11.4.1c, 11.4.2).
/// * The separation line above the totals is only in the columns that have them (11.6.2b).
/// * If an entry is at least three cells shorter than its column, guide dots lead to the next column after a blank (11.6.1f).
///   Guide dots also fill a blank entry (11.6.4), but a blank in the first column is a row heading that isn't repeated (11.5.3).
/// * A heading that spans columns is left justified over them and has a line as wide as they are (or as it is, if that is wider).
///   The sub-headings are below it with lines of their own (11.4.3). A heading without sub-headings is on the line with them (11.4.1d).
/// * Headings that are bold aren't shown as bold (11.7.1d, Nemeth 7.1, NFB Example 18-17).
/// * The box lines are as wide as the page (7.2).
fn layout_table(rows: &[Row], has_box: bool, style: &LayoutStyle,
                cleanup: &mut dyn FnMut(String) -> String) -> (Vec<String>, usize, (String, String)) {
    const GUIDE_DOT: char = '⠐';
    const MIN_COLUMN_WIDTH: usize = 2;      // room for a separation line or guide dots

    #[derive(Default)]
    struct Entry {
        raw: String,
        braille: Vec<char>,
        align: Align,
        is_number: bool,
        continues_left: bool,       // the column belongs to the entry on its left
        n_covered: usize,           // the other columns that the entry spans
    }

    let n_columns = rows.iter().map(|row| row.cells.len()).max().unwrap_or(0);
    let mut entries: Vec<Vec<Entry>> = Vec::with_capacity(rows.len());
    for row in rows {
        let mut row_entries = Vec::with_capacity(row.cells.len());
        for (i_column, cell) in row.cells.iter().enumerate() {
            if cell.continues_up && row.is_heading && let Some(heading) = entries.last_mut().and_then(|above| above.get_mut(i_column)) {
                // all headings end on the same line (11.4.1d), so a heading that spans rows goes on the last one
                row_entries.push(std::mem::take(heading));
                continue;
            }
            let raw = if cell.hide_bold {(style.remove_bold)(&cell.raw)} else {cell.raw.clone()};
            row_entries.push(Entry {
                braille: clean_piece(&raw, cleanup).chars().collect(),
                raw,
                align: if row.is_heading {Align::Left} else {cell.align},
                is_number: cell.is_number,
                continues_left: cell.continues_left,
                n_covered: row.cells[i_column + 1..].iter().take_while(|cell| cell.continues_left).count(),
            });
        }
        entries.push(row_entries);
    }
    for i_column in 0..n_columns {
        let mut column = entries.iter_mut()
            .filter_map(|row| row.get_mut(i_column).filter(|entry| entry.align == Align::Decimal).map(|entry| &mut entry.braille))
            .collect::<Vec<&mut Vec<char>>>();
        line_up_decimal_points(&mut column, style);
    }

    // the widest entry of a column in the headings or the data
    let column_width = |i_column: usize, is_heading: bool| -> usize {
        return rows.iter().zip(&entries).filter(|(row, _)| row.is_heading == is_heading)
            .filter_map(|(_, entries)| entries.get(i_column).filter(|entry| entry.n_covered == 0))
            .map(|entry| entry.braille.len()).max().unwrap_or(0);
    };
    let widths: Vec<usize> = (0..n_columns).map(|i| column_width(i, true).max(column_width(i, false)).max(MIN_COLUMN_WIDTH)).collect();
    // where the columns start and the width of the table; a heading that is wider than the columns it spans moves the next ones to the right
    let column_starts = |gap: usize| -> Vec<usize> {
        let mut starts = vec![0; n_columns + 1];
        for end in 1..=n_columns {
            let gap = if end < n_columns {gap} else {0};
            starts[end] = starts[end - 1] + widths[end - 1] + gap;
            for (i, entry) in entries.iter().flat_map(|row| row.iter().enumerate()).filter(|(i, entry)| i + entry.n_covered + 1 == end) {
                starts[end] = starts[end].max(starts[i] + entry.braille.len() + gap);
            }
        }
        return starts;
    };
    let can_use_one_blank = || rows.iter().zip(&entries).filter(|(row, _)| !row.is_heading).flat_map(|(_, entries)| entries)
            .all(|entry| entry.is_number || entry.braille.is_empty()) &&
        (0..n_columns).all(|i| column_width(i, true) <= column_width(i, false)) &&
        column_starts(1)[n_columns] + 1 == widths.iter().sum::<usize>() + n_columns;      // no heading is wider than what it spans
    let is_too_wide = |gap: usize| column_starts(gap)[n_columns] > style.line_length;
    let gap = if is_too_wide(2) && !is_too_wide(1) && can_use_one_blank() {1} else {2};
    let starts = column_starts(gap);

    /// Under headings or above totals
    fn separation_lines(entries: &[&Entry], starts: &[usize], widths: &[usize], gap: usize) -> String {
        let mut line = String::new();
        for (i, entry) in entries.iter().enumerate().filter(|(_, entry)| !entry.braille.is_empty()) {
            let spanned = &widths[i..=i + entry.n_covered];
            let width = (spanned.iter().sum::<usize>() + gap * entry.n_covered).max(entry.braille.len());
            line.push_str(&blanks(starts[i] - line.chars().count()));
            line.push_str(&separation_line("⠐", width));
        }
        return line;
    }

    let box_line = |ch: char| std::iter::repeat_n(ch, style.line_length).collect::<String>();
    let box_lines = style.box_lines.filter(|_| has_box);
    let mut lines = Vec::with_capacity(rows.len() + 2);
    lines.extend(box_lines.map(|(top, _)| box_line(top)));
    let mut i_last_row = 0;
    for (row, entries) in rows.iter().zip(&entries) {
        let mut line: Vec<char> = Vec::with_capacity(starts[n_columns]);
        for (i, entry) in entries.iter().enumerate() {
            if entry.continues_left || (entry.braille.is_empty() && (i == 0 || row.is_heading)) {
                continue;
            }
            line.resize(starts[i], BLANK);
            let n_extra = widths[i].saturating_sub(entry.braille.len());
            if entry.braille.is_empty() {
                line.extend(std::iter::repeat_n(GUIDE_DOT, widths[i]));
                continue;
            }
            if entry.align == Align::Right {
                line.extend(std::iter::repeat_n(BLANK, n_extra));
            }
            line.extend(&entry.braille);
            if !row.is_heading && entry.align != Align::Right && i + 1 < n_columns && n_extra >= 3 {
                line.push(BLANK);
                line.extend(std::iter::repeat_n(GUIDE_DOT, n_extra - 1));
            }
        }
        if row.is_total {
            let blank = Entry::default();
            let totals = entries.iter().map(|entry| if entry.is_number {entry} else {&blank}).collect::<Vec<&Entry>>();
            lines.push(separation_lines(&totals, &starts, &widths, gap));
        }
        i_last_row = lines.len();
        lines.push(line.into_iter().collect());
        if row.is_heading {
            lines.push(separation_lines(&entries.iter().collect::<Vec<&Entry>>(), &starts, &widths, gap));
        }
    }
    lines.extend(box_lines.map(|(_, bottom)| box_line(bottom)));
    let end = entries.last().and_then(|row| row.last())
        .map(|entry| (entry.raw.clone(), entry.braille.iter().collect::<String>()))
        .unwrap_or_default();
    return (lines, i_last_row, end);
}

/// Lay out elementary math (an `mstack`) and return its lines.
///
/// If the columns aren't place values (e.g., "2 gal 3 qt" -- NC 25-23, 25-24), `row_align` is the alignment of the rows
/// and the rows are lined up as a whole. Otherwise, the columns are lined up.
fn layout_stack(rows: &[StackRow], row_align: Option<Align>, style: &StackStyle,
                cleanup: &mut dyn FnMut(String) -> String) -> Vec<String> {
    return match row_align {
        Some(row_align) => layout_stack_rows(rows, row_align, style, cleanup),
        None => layout_stack_columns(rows, style, cleanup),
    };
}

/// Lay out a stack whose rows are lined up as a whole, as `row_align` says (e.g., right justified): each row is brailled
/// linearly. A separation line is as described by `style` (Nemeth: one cell longer on both sides than the rows).
fn layout_stack_rows(rows: &[StackRow], row_align: Align, style: &StackStyle,
                     cleanup: &mut dyn FnMut(String) -> String) -> Vec<String> {
    let texts: Vec<Option<String>> = rows.iter()
        .map(|row| match row {
            StackRow::Cells(cells) => {
                let raw: String = cells.iter().map(|cell| (style.prepare_cell)(&cell.raw)).collect();
                Some(clean_piece(&raw, cleanup))
            },
            StackRow::Line => None,
        })
        .collect();
    let width = texts.iter().flatten().map(|text| text.chars().count()).max().unwrap_or(0);
    let n_extra = usize::from(style.line_extends_past);       // room for the line on the left
    return texts.into_iter()
        .map(|text| match text {
            Some(text) => {
                let (n_before, _) = padding(0, text.chars().count(), row_align, 0, width);
                blanks(n_extra + n_before) + &text
            },
            None => separation_line(style.line_start, width + 2*n_extra),
        })
        .collect();
}

/// Lay out a stack whose columns are lined up.
/// Canonicalization has turned the stack into a grid: each row has a cell for each column. Then:
/// * Each cell is cleaned up on its own, after [`StackStyle::prepare_cell`] (which removes what leads to numeric indicators).
/// * A column is as wide as its widest cell, but the first cell of a row can stick out to the left of its column. If it is an
///   operator (e.g., a multiplication sign), it is right next to what follows it.
/// * A sign that starts a row (plus, minus, or a monetary symbol) is placed just left of the leftmost column used by the rows
///   above the first separation line, or just left of the row if the row starts further left (Nemeth 25.3.3).
/// * The cells that aren't part of the arrangement (e.g., "= 15") are brailled linearly after the row.
/// * The separation lines and the numeric indicators are added as described by `style`.
fn layout_stack_columns(rows: &[StackRow], style: &StackStyle, cleanup: &mut dyn FnMut(String) -> String) -> Vec<String> {
    let mut grid = StackGrid::new(rows, style, cleanup);
    grid.leave_columns_for_separators();
    let mut rows = grid.place_cells();
    // the rows above the first separation line and the ones below it
    let i_line = rows.iter().position(|row| row.is_none()).filter(|&i| i > 0).unwrap_or(rows.len());
    if let Some(indicator) = style.number_indicator {
        let (above, below) = rows.split_at_mut(i_line);
        add_number_indicators(above, indicator);
        add_number_indicators(below, indicator);
    }
    add_signs(&mut rows, i_line);
    return draw_stack(rows, style);
}

/// A stack after its cells have been cleaned up
struct StackGrid {
    rows: Vec<Option<GridRow>>,     // None for a separation line
    gaps: Vec<bool>,                // gaps[i] -- a blank between column i-1 and column i
    /// The columns where the last row (the answer of a multiplication) has a decimal point or comma
    separator_columns: Vec<usize>,
}

struct GridRow {
    cells: Vec<GridCell>,
    sign: Vec<char>,            // the sign that starts the row (it isn't in the grid)
    outside: Vec<char>,         // what isn't part of the arrangement
    has_number: bool,
}

#[derive(Default, Clone)]
struct GridCell {
    braille: Vec<char>,         // [] for a blank cell
    align: Align,               // how it is justified in its column (left or right)
    is_operator: bool,
}

/// A row of a stack after its cells have been placed
struct PlacedRow {
    pieces: Vec<Piece>,
    row: GridRow,
}

struct Piece {
    start: isize,
    braille: Vec<char>,
    is_operator: bool,
}

impl Piece {
    fn end(&self) -> isize {
        return self.start + self.braille.len() as isize;
    }
}

impl StackGrid {
    /// Clean up the cells. A cell with several parts (see [`SUB_CELL`]) makes several columns.
    fn new(rows: &[StackRow], style: &StackStyle, cleanup: &mut dyn FnMut(String) -> String) -> StackGrid {
        let n_cells = rows.iter().map(|row| match row {
            StackRow::Cells(cells) => cells.len(),
            StackRow::Line => 0,
        }).max().unwrap_or(0);
        // the cells of each row that are in the arrangement and those that aren't
        let rows = rows.iter()
            .map(|row| match row {
                StackRow::Cells(cells) => {
                    let i_outside = cells.iter().position(|cell| cell.kind == StackCellKind::Outside).unwrap_or(cells.len());
                    let (cells_inside, outside) = cells.split_at(i_outside);
                    // canonicalization right justifies the rows without digits instead of padding them with blank cells
                    Some(ArrangementRow { i_first: n_cells - cells.len(), cells: cells_inside, outside })
                },
                StackRow::Line => None,
            })
            .collect::<Vec<Option<ArrangementRow>>>();
        let mut n_parts = vec![1; n_cells];         // the most parts of a cell in each column
        for row in rows.iter().flatten() {
            for (n, cell) in n_parts[row.i_first..].iter_mut().zip(row.cells) {
                *n = cell.parts.len().max(*n);
            }
        }
        let first_columns = (0..n_cells).map(|i| n_parts[..i].iter().sum()).collect::<Vec<usize>>();
        let n_columns = n_parts.iter().sum();
        let mut gaps = vec![false; n_columns];
        let separator_columns = match rows.iter().flatten().next_back() {
            Some(answer) => answer.cells.iter().zip(&first_columns[answer.i_first..])
                .filter(|(cell, _)| cell.kind == StackCellKind::SkipColumn).map(|(_, i_column)| *i_column).collect(),
            None => vec![],
        };
        let rows = rows.into_iter()
            .map(|row| {
                let ArrangementRow { i_first, cells, outside } = row?;
                let first_columns = &first_columns[i_first..];
                let outside = outside.iter().map(|cell| cell.raw.as_str()).collect::<String>();
                // in a numeric passage, it doesn't have numeric indicators either (GTM 4.1)
                let outside = if style.numeric_passage.is_some() {(style.prepare_cell)(&outside)} else {outside};
                let mut grid_row = GridRow {
                    cells: vec![GridCell::default(); n_columns],
                    sign: vec![],
                    outside: clean_piece(&outside, cleanup).chars().collect(),
                    has_number: cells.iter().any(|cell| (style.has_digit)(&cell.raw)),
                };
                let mut previous: Vec<char> = vec![];       // all of the previous cell
                for (i, cell) in cells.iter().enumerate() {
                    let parts = clean_parts(cells, i, style, cleanup);
                    if cell.kind == StackCellKind::Sign {
                        grid_row.sign.extend(parts.concat());
                        continue;
                    }
                    let whole = parts.concat();
                    if !previous.is_empty() && !whole.is_empty() {
                        gaps[first_columns[i]] |= has_blank_between(&cells[i - 1].raw, &previous, &cell.raw, &whole, style, cleanup);
                    }
                    previous = whole;
                    for (i_part, braille) in parts.into_iter().enumerate() {
                        grid_row.cells[first_columns[i] + i_part] =
                            GridCell { braille, align: cell.parts[i_part].0, is_operator: cell.kind == StackCellKind::Operator };
                    }
                }
                return Some(grid_row);
            })
            .collect();
        return StackGrid { rows, gaps, separator_columns };

        struct ArrangementRow<'a> {
            i_first: usize,             // the column of the first cell
            cells: &'a [StackCell],
            outside: &'a [StackCell],   // the cells that aren't part of the arrangement
        }

        /// Clean up each part of a cell. If the style says so, this is done along with the next cell in the row (if there is one).
        fn clean_parts(cells: &[StackCell], i: usize, style: &StackStyle, cleanup: &mut dyn FnMut(String) -> String) -> Vec<Vec<char>> {
            let cell = &cells[i];
            let next = cells[i + 1..].iter()
                .find(|cell| !cell.raw.is_empty() && cell.kind != StackCellKind::Sign)
                .filter(|_| style.clean_with_next_cell && cell.parts.len() == 1 && cell.kind != StackCellKind::Sign)
                .map(|next| (style.prepare_cell)(&next.raw));
            return cell.parts.iter()
                .map(|(_, raw)| {
                    let raw = (style.prepare_cell)(raw);
                    if !raw.is_empty() && raw.chars().all(|ch| matches!(ch, 'W' | 'w' | '𝐖')) {
                        return vec![BLANK];        // a cell that is a space (e.g., a space between blocks of digits)
                    }
                    let next = next.as_ref().map(|next| (next.as_str(), clean_piece(next, cleanup)));
                    return clean_entry(&raw, None, next.as_ref().map(|(raw, cleaned)| (*raw, cleaned.as_str())), cleanup).chars().collect();
                })
                .collect();
        }

        /// True if the braille code puts a space between these neighboring cells (e.g., "3 lb.")
        fn has_blank_between(left_raw: &str, left: &[char], right_raw: &str, right: &[char], style: &StackStyle, cleanup: &mut dyn FnMut(String) -> String) -> bool {
            let together = clean_piece(&(style.prepare_cell)(&format!("{left_raw}{right_raw}")), cleanup);
            return together.chars().map(unhighlight).eq(left.iter().chain(&[BLANK]).chain(right).copied().map(unhighlight));
        }
    }

    /// Nemeth 25.4.7: the partial products (the rows between the first and last lines) leave a blank column where the answer
    /// (the last row) has a decimal point or comma. Their cells are moved left, from the right, to skip those columns
    /// (a column that is blank in the partial product, such as one that the grid has for the comma, is dropped).
    fn leave_columns_for_separators(&mut self) {
        let n_new = self.separator_columns.len();     // room for the cells that are moved left
        if n_new == 0 {
            return;
        }
        let n_columns = self.gaps.len();
        let i_first_line = self.rows.iter().position(|row| row.is_none()).unwrap_or(0);
        let i_last_line = self.rows.iter().rposition(|row| row.is_none()).unwrap_or(0);
        for (i_row, row) in self.rows.iter_mut().enumerate() {
            let Some(row) = row else { continue };
            if !(i_first_line..i_last_line).contains(&i_row) {
                row.cells.splice(0..0, std::iter::repeat_n(GridCell::default(), n_new));
                continue;
            }
            let is_separator = |i: usize| self.separator_columns.contains(&i);
            let mut cells = std::mem::take(&mut row.cells).into_iter().enumerate().rev()
                .filter(|(i, cell)| !(cell.braille.is_empty() && is_separator(*i)))
                .map(|(_, cell)| cell);
            row.cells = (0..n_columns + n_new).rev()
                .map(|i| if i >= n_new && is_separator(i - n_new) {GridCell::default()} else {cells.next().unwrap_or_default()})
                .collect();
            row.cells.reverse();
        }
        self.gaps.splice(0..0, std::iter::repeat_n(false, n_new));
    }

    /// Where the cells go. The signs that start the rows aren't placed yet.
    fn place_cells(self) -> Vec<Option<PlacedRow>> {
        let widths = self.column_widths();
        let mut column_starts = Vec::with_capacity(widths.len());
        let mut end = 0;
        for (&width, &gap) in widths.iter().zip(&self.gaps) {
            column_starts.push(end + isize::from(gap));
            end += isize::from(gap) + width as isize;
        }
        return self.rows.into_iter()
            .map(|row| {
                let row = row?;
                let mut pieces = row.cells.iter().enumerate()
                    .filter(|(_, cell)| !cell.braille.is_empty())
                    .map(|(i, cell)| {
                        let start = match cell.align {
                            Align::Left => column_starts[i],
                            _ => column_starts[i] + widths[i] as isize - cell.braille.len() as isize,
                        };
                        return Piece { start, braille: cell.braille.clone(), is_operator: cell.is_operator };
                    })
                    .collect::<Vec<Piece>>();
                // the multiplication sign is immediately to the left of the multiplier (Nemeth 25.4.3), even if it is in a wide column
                if let [operator, next, ..] = pieces.as_mut_slice() && operator.is_operator {
                    operator.start = next.start - operator.braille.len() as isize;
                }
                return Some(PlacedRow { pieces, row });
            })
            .collect();
    }

    /// The widths of the columns. The first cell of a row isn't counted unless it is left justified: nothing is on its left, so it can stick
    /// out of its column (e.g., a multiplication sign, which is wider than a digit).
    fn column_widths(&self) -> Vec<usize> {
        let mut widths = vec![0; self.gaps.len()];
        for row in self.rows.iter().flatten() {
            let i_first = row.cells.iter().position(|cell| !cell.braille.is_empty());
            for (i, cell) in row.cells.iter().enumerate().filter(|(i, cell)| Some(*i) != i_first || cell.align == Align::Left) {
                widths[i] = cell.braille.len().max(widths[i]);
            }
        }
        return widths;
    }
}

/// The numeric indicators are lined up in a column left of the numbers (GTM 4.1.1). The rows above the first line and the rows below
/// it each have their own column (CNIB UEB Technical, Practice C, question 2). An operator that starts a row (e.g., a
/// multiplication sign) stays right before its number, so it goes left of the numeric indicator.
fn add_number_indicators(rows: &mut [Option<PlacedRow>], indicator: &str) {
    let indicator = indicator.chars().collect::<Vec<char>>();
    let numbers_start = rows.iter().flatten().flat_map(|row| &row.pieces).filter(|piece| !piece.is_operator).map(|piece| piece.start).min();
    let Some(numbers_start) = numbers_start else { return };
    let start = numbers_start - indicator.len() as isize;
    for row in rows.iter_mut().flatten().filter(|row| row.row.has_number) {
        if let Some(operator) = row.pieces.first_mut().filter(|piece| piece.is_operator && piece.end() > start) {
            operator.start = start - operator.braille.len() as isize;
        }
        row.pieces.push(Piece { start, braille: indicator.clone(), is_operator: false });
    }
}

/// The signs that start the rows go left of what is above the first separation line (Nemeth 25.3.3)
fn add_signs(rows: &mut [Option<PlacedRow>], i_line: usize) {
    let row_start = |row: &PlacedRow| row.pieces.iter().map(|piece| piece.start).min();
    let arrangement_start = rows[..i_line].iter().flatten().filter_map(row_start).min().unwrap_or(0);
    for row in rows.iter_mut().flatten().filter(|row| !row.row.sign.is_empty()) {
        let end = row_start(row).unwrap_or(arrangement_start).min(arrangement_start);
        let sign = std::mem::take(&mut row.row.sign);
        row.pieces.push(Piece { start: end - sign.len() as isize, braille: sign, is_operator: false });
    }
}

/// Make the lines. The separation lines are as wide as the arrangement, including the signs on the left (CNIB UEB Technical,
/// Practice C; BANA 2026 Example 6-1); Nemeth's are one cell longer on both sides.
// FIX: GTM 4.1.1 and the APH UEB tutorial (Lesson 3.2) start the line at the numbers -- which is right is being asked
fn draw_stack(rows: Vec<Option<PlacedRow>>, style: &StackStyle) -> Vec<String> {
    let n_extra = isize::from(style.line_extends_past);
    let pieces = || rows.iter().flatten().flat_map(|row| &row.pieces);
    let line_start = pieces().map(|piece| piece.start).min().unwrap_or(0) - n_extra;
    let line_end = pieces().map(|piece| piece.end()).max().unwrap_or(0) + n_extra;
    return rows.into_iter()
        .map(|row| {
            let Some(mut row) = row else {
                return separation_line(style.line_start, (line_end - line_start) as usize);
            };
            row.pieces.sort_by_key(|piece| piece.start);
            let mut line: Vec<char> = vec![];
            for piece in row.pieces {
                line.resize((piece.start - line_start) as usize, BLANK);
                line.extend(piece.braille);
            }
            if !row.row.outside.is_empty() {
                line.push(BLANK);
                line.extend(row.row.outside);
            }
            return line.into_iter().collect();
        })
        .collect();
}

/// A line with the given length (incl. `start`, which is what the line starts with)
fn separation_line(start: &str, length: usize) -> String {
    return start.to_string() + &"⠒".repeat(length.saturating_sub(start.chars().count()));
}

/// Add blanks at the start of the entries so that the decimal points are lined up
fn line_up_decimal_points(entries: &mut [&mut Vec<char>], style: &LayoutStyle) {
    let n_before = entries.iter()
        .map(|entry| (style.decimal_point)(&entry.iter().copied().map(unhighlight).collect::<Vec<char>>()))
        .collect::<Vec<usize>>();
    let max = n_before.iter().copied().max().unwrap_or(0);
    for (entry, n) in entries.iter_mut().zip(n_before) {
        entry.splice(0..0, std::iter::repeat_n(BLANK, max - n));
    }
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

fn blanks(n: usize) -> String {
    return std::iter::repeat_n(BLANK, n).collect();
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
/// The text right after a layout follows its right fence or last cell (`previous` is its raw and cleaned up braille), so that is used
/// as context for the cleanup (e.g., so that a following period keeps its punctuation indicator).
fn clean_text(raw: &str, previous: Option<(&str, &str)>, cleanup: &mut dyn FnMut(String) -> String) -> String {
    fn is_raw_space(ch: char) -> bool {
        return matches!(ch, 'W' | 'w' | '𝐖' | BLANK);
    }
    let has_leading_space = raw.starts_with(is_raw_space);
    let has_trailing_space = raw.ends_with(is_raw_space);

    let mut cleaned = None;
    if let Some((previous_raw, previous_cleaned)) = previous && !previous_raw.is_empty() && !has_leading_space {
        let with_context = cleanup(previous_raw.to_string() + raw);
        if let Some(text) = strip_prefix(&with_context, previous_cleaned) {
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
                assert_eq!(rows[1].cells.iter().map(|cell| cell.raw.as_str()).collect::<Vec<&str>>(), ["⠒", "⠲⠲"]);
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
    fn layout_centered_entry_under_left_justified_entry() {
        // Purpose: omission dots are centered on the entry above them, not in the column, if that entry isn't centered. A second
        // row of dots is under the first one.
        let lines = layout("⟦〔⠷│⇤⠂⠂⠂│⠾〕〔⠷│⇹⠄│⠾〕〔⠷│⇹⠄│⠾〕〔⠷│⇤⠆⠆⠆⠆⠆⠆⠆│⠾〕⟧", &LayoutStyle::default(), None, &mut simple_cleanup);
        assert_eq!(lines, "⠷⠂⠂⠂⠀⠀⠀⠀⠾\u{2028}⠷⠀⠄⠀⠀⠀⠀⠀⠾\u{2028}⠷⠀⠄⠀⠀⠀⠀⠀⠾\u{2028}⠷⠆⠆⠆⠆⠆⠆⠆⠾");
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
        let lines = layout("⟪〔⠂│⠆││〕〔━〕〔⠒│⠲│⇢⠨⠅│⠢〕⟫", &LayoutStyle::default(), None, &mut simple_cleanup);
        assert_eq!(lines, "⠀⠂⠆\u{2028}⠒⠒⠒⠒\u{2028}⠀⠒⠲⠀⠨⠅⠢");
    }

    #[test]
    fn layout_stack_wide_first_cell() {
        // Purpose: a wide cell doesn't separate the digits in the other rows if it is the first one in its row, but it does otherwise.
        let lines = layout("⟪〔⠂│⠆│⠒〕〔│⠠⠭│⠢〕⟫", &LayoutStyle::default(), None, &mut simple_cleanup);
        assert_eq!(lines, "⠀⠂⠆⠒\u{2028}⠀⠠⠭⠢");
        let lines = layout("⟪〔⠂│⠆│⠒〕〔⠢│⠠⠭│⠢〕⟫", &LayoutStyle::default(), None, &mut simple_cleanup);
        assert_eq!(lines, "⠀⠂⠀⠆⠒\u{2028}⠀⠢⠠⠭⠢");
        // a left justified part of a cell needs room on its right
        let lines = layout("⟪〔⠂┊⠆〕〔┊⇤⠒⠒〕⟫", &LayoutStyle::default(), None, &mut simple_cleanup);
        assert_eq!(lines, "⠀⠂⠀⠆\u{2028}⠀⠀⠒⠒");
    }

    #[test]
    fn layout_stack_short_row() {
        // Purpose: a row with fewer cells than the others is right justified.
        let lines = layout("⟪〔⠭│⠬│⠽〕〔⇠⠬│⠭│⠤│⠽〕〔━〕〔││⠆│⠭〕⟫", &LayoutStyle::default(), None, &mut simple_cleanup);
        assert_eq!(lines, "⠀⠀⠭⠬⠽\u{2028}⠀⠬⠭⠤⠽\u{2028}⠒⠒⠒⠒⠒⠒\u{2028}⠀⠀⠀⠆⠭");
    }

    #[test]
    fn layout_math_lines_aligned() {
        // Purpose: the cells of lines of math are lined up if they are in print; there is a blank between two columns only if the code
        // puts one there (next to the "=", but not next to the "+").
        let math_lines = "⟦☰〔│⇥⠂⠭│⇥⠬⠽│⇥W⠨⠅W⠒│〕〔│⇥⠭│⇥⠬⠆⠽│⇥W⠨⠅W⠒⠴│〕⟧";
        let lines = layout(math_lines, &LayoutStyle::default(), None, &mut simple_cleanup);
        assert_eq!(lines, "⠂⠭⠀⠬⠽⠀⠀⠨⠅⠀⠒\u{2028}⠀⠭⠬⠆⠽⠀⠨⠅⠀⠒⠴");
    }

    #[test]
    fn layout_math_lines_only_comparison_signs_aligned() {
        // Purpose: if only the comparison signs are lined up in print, each row starts right after the fence. The alignment is
        // kept if it also lines up the signs between the terms.
        let style = LayoutStyle { term_signs: &["⠬", "⠤"], ..LayoutStyle::default() };
        let lines = layout("⟦☷〔⠷│⇥⠂⠭⠬⠽│⇤W⠨⠅W⠒│〕〔⠷│⇥⠽│⇤W⠨⠅W⠂│〕⟧", &style, None, &mut simple_cleanup);
        assert_eq!(lines, "⠷⠂⠭⠬⠽⠀⠨⠅⠀⠒\u{2028}⠷⠽⠀⠨⠅⠀⠂");
        let lines = layout("⟦☷〔⠷│⇥⠂⠭⠬⠽│⇤W⠨⠅W⠒│〕〔⠷│⇥⠭⠤⠽│⇤W⠨⠅W⠂│〕⟧", &style, None, &mut simple_cleanup);
        assert_eq!(lines, "⠷⠂⠭⠬⠽⠀⠨⠅⠀⠒\u{2028}⠷⠀⠭⠤⠽⠀⠨⠅⠀⠂");
    }

    #[test]
    fn layout_math_lines_right_fences() {
        // Purpose: the right fences are lined up after the longest row, and the text after them is on the top line.
        let lines = layout("⟦☷〔│⇤⠭│⠾〕〔│⇤⠭⠬⠽│⠾〕⟧W⠃", &LayoutStyle::default(), None, &mut simple_cleanup);
        assert_eq!(lines, "⠭⠀⠀⠾⠀⠃\u{2028}⠭⠬⠽⠾");
    }

    #[test]
    fn layout_math_lines_punctuation_without_right_fence() {
        // Purpose: without a right fence, punctuation goes right after the top row, even if it isn't the longest row.
        let lines = layout("⟦☷〔⠷│⇤⠭│〕〔⠷│⇤⠭⠬⠽│〕⟧⠲", &LayoutStyle::default(), None, &mut simple_cleanup);
        assert_eq!(lines, "⠷⠭⠲\u{2028}⠷⠭⠬⠽");
        // a layout after the punctuation starts after the longest line
        let lines = layout("⟦☷〔⠷│⇤⠭│〕〔⠷│⇤⠭⠬⠽│〕⟧⠂⟦☷〔⠷│⇤⠁│〕〔⠷│⇤⠃│〕⟧", &LayoutStyle::default(), None, &mut simple_cleanup);
        assert_eq!(lines, "⠷⠭⠂⠀⠷⠁\u{2028}⠷⠭⠬⠽⠷⠃");
    }

    #[test]
    fn layout_math_lines_separation_line() {
        // Purpose: a separation line is one cell longer than the lines of math on each side, and the cells are lined up.
        let lines = layout("⟦☷〔│⇥⠂⠭│⇥W⠨⠅W⠒│〕〔│⇥⠭│⇥W⠨⠅W⠂│〕〔▔│⇥⠒⠭│⇥W⠨⠅W⠲│〕⟧", &LayoutStyle::default(), None, &mut simple_cleanup);
        assert_eq!(lines, "⠀⠂⠭⠀⠨⠅⠀⠒\u{2028}⠀⠀⠭⠀⠨⠅⠀⠂\u{2028}⠒⠒⠒⠒⠒⠒⠒⠒⠒\u{2028}⠀⠒⠭⠀⠨⠅⠀⠲");
    }

    #[test]
    fn layout_math_lines_nested_links() {
        // Purpose: rows that start with "=" are indented two cells under the first expression, which is on a line of its own. A row
        // that continues a link is indented four cells, even if it is the second row.
        let style = LayoutStyle { is_link: Some(|raw| raw.starts_with("W⠨⠅")), ..LayoutStyle::default() };
        let lines = layout("⟦☷〔│⇥⠋│⇤W⠨⠅W⠁│〕〔│⇥│⇤⠬⠃│〕〔│⇥│⇤W⠨⠅W⠉│〕〔│⇥⠛│⇤W⠨⠅W⠙│〕⟧", &style, None, &mut simple_cleanup);
        assert_eq!(lines, "⠋\u{2028}⠀⠀⠨⠅⠀⠁\u{2028}⠀⠀⠀⠀⠬⠃\u{2028}⠀⠀⠨⠅⠀⠉\u{2028}⠛⠀⠨⠅⠀⠙");
    }

    /// One blank between columns is only used if all of the data are numbers, they are at least as wide as the headings, and two blanks
    /// make the table too wide (but one doesn't) -- Braille Formats 11.7.1k
    #[test]
    fn layout_table_gap() {
        let raw = "⟦▦〔│⇤⌗⠼⠂│⇤⌗⠼⠆⠆│⇤⌗⠼⠒│〕〔│⇤⌗⠼⠲│⇤⌗⠼⠢│⇤⌗⠼⠖│〕⟧";
        let layout_with_width = |raw: &str, line_length: usize| layout(raw, &LayoutStyle { line_length, ..Default::default() }, None, &mut simple_cleanup);
        assert_eq!(layout_with_width(raw, 11), "⠼⠂⠀⠀⠼⠆⠆⠀⠀⠼⠒\u{2028}⠼⠲⠀⠀⠼⠢⠀⠀⠀⠼⠖");
        assert_eq!(layout_with_width(raw, 10), "⠼⠂⠀⠼⠆⠆⠀⠼⠒\u{2028}⠼⠲⠀⠼⠢⠀⠀⠼⠖");
        assert_eq!(layout_with_width(&raw.replace("⌗⠼⠲", "⠭⠭"), 10), "⠼⠂⠀⠀⠼⠆⠆⠀⠀⠼⠒\u{2028}⠭⠭⠀⠀⠼⠢⠀⠀⠀⠼⠖");
        assert_eq!(layout_with_width(raw, 8), "⠼⠂⠀⠀⠼⠆⠆⠀⠀⠼⠒\u{2028}⠼⠲⠀⠀⠼⠢⠀⠀⠀⠼⠖");
        // a heading that is as wide as its column and ones that are wider than it or than the columns that it spans
        let first_line = |headings: &str| -> String {
            return layout_with_width(&raw.replace('▦', &format!("▦〔▁│{headings}│〕")), 10).lines().next().unwrap().split(LINE_SEPARATOR).nth(2).unwrap().to_string();
        };
        assert_eq!(first_line("⠭⠭│⠭⠭⠭│⠭"), "⠼⠂⠀⠼⠆⠆⠀⠼⠒");
        assert_eq!(first_line("⠭⠭⠭│⠭│⠭"), "⠼⠂⠀⠀⠀⠼⠆⠆⠀⠀⠼⠒");
        assert_eq!(first_line("⠭⠭⠭⠭⠭⠭⠭│⇷│⠭"), "⠼⠂⠀⠀⠼⠆⠆⠀⠀⠼⠒");
    }

    /// A blank entry is filled with guide dots, and they lead from an entry that is at least three cells too short to the next column,
    /// but not if it is a heading or in the last column. A blank in the first column stays blank.
    #[test]
    fn layout_table_guide_dots() {
        let raw = "⟦▣〔▁│⇤⠁│⇤⠃⠃⠃⠃│⇤⠉⠉⠉⠉│〕〔│⇤│⇤⠃│⇤⠉│〕〔│⇤⠁│⇤│⇤│〕⟧";
        let braille = layout(raw, &LayoutStyle { line_length: 16, box_lines: Some(('⠶', '⠛')), ..Default::default() }, None, &mut simple_cleanup);
        assert_eq!(braille.split(LINE_SEPARATOR).collect::<Vec<&str>>(),
                   ["⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶⠶", "⠁⠀⠀⠀⠃⠃⠃⠃⠀⠀⠉⠉⠉⠉", "⠐⠒⠀⠀⠐⠒⠒⠒⠀⠀⠐⠒⠒⠒", "⠀⠀⠀⠀⠃⠀⠐⠐⠀⠀⠉", "⠁⠀⠀⠀⠐⠐⠐⠐⠀⠀⠐⠐⠐⠐", "⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛⠛"]);
    }

    /// A heading over two columns has a line as wide as they are; the corner spans both rows of headings, so it is on the lower one.
    /// A heading that is wider than the columns it spans moves the next column to the right.
    #[test]
    fn layout_table_spans() {
        let raw = "⟦▦〔▁│⠁│⠃⠃⠃│⇷│⠉│〕〔▁│⇡│⠙│⠑│⠋⠋│〕〔│⠛│⌗⠼⠂│⌗⠼⠆│⌗⠼⠒│〕〔│⇡│⌗⠼⠂│⌗⠼⠆│⌗⠼⠒│〕⟧";
        let lines = |raw: &str| layout(raw, &LayoutStyle { line_length: 40, ..Default::default() }, None, &mut simple_cleanup)
            .split(LINE_SEPARATOR).map(|line| line.to_string()).collect::<Vec<String>>();
        assert_eq!(lines(raw), ["⠀⠀⠀⠀⠃⠃⠃⠀⠀⠀⠀⠀⠉", "⠀⠀⠀⠀⠐⠒⠒⠒⠒⠒⠀⠀⠐⠒", "⠁⠀⠀⠀⠙⠀⠀⠀⠑⠀⠀⠀⠋⠋", "⠐⠒⠀⠀⠐⠒⠀⠀⠐⠒⠀⠀⠐⠒",
                                "⠛⠀⠀⠀⠼⠂⠀⠀⠼⠆⠀⠀⠼⠒", "⠀⠀⠀⠀⠼⠂⠀⠀⠼⠆⠀⠀⠼⠒"]);
        assert_eq!(lines(&raw.replace("⠃⠃⠃", "⠃⠃⠃⠃⠃⠃⠃⠃"))[..4], ["⠀⠀⠀⠀⠃⠃⠃⠃⠃⠃⠃⠃⠀⠀⠉", "⠀⠀⠀⠀⠐⠒⠒⠒⠒⠒⠒⠒⠀⠀⠐⠒", "⠁⠀⠀⠀⠙⠀⠀⠀⠑⠀⠀⠀⠀⠀⠋⠋", "⠐⠒⠀⠀⠐⠒⠀⠀⠐⠒⠀⠀⠀⠀⠐⠒"]);
        assert_eq!(linearize(raw, &LayoutStyle::default()), "⠁W⠃⠃⠃W⠉W⠙W⠑W⠋⠋W⠛W⠼⠂W⠼⠆W⠼⠒W⠼⠂W⠼⠆W⠼⠒");
    }

    /// Text before and after a table is on lines of its own with a blank line between it and the table, but punctuation goes after the last entry.
    #[test]
    fn layout_table_with_text() {
        let table = "⟦▦〔│⠁│⠃│〕〔│⠉│⠙│〕⟧";
        let braille = |raw: String| layout(&raw, &LayoutStyle { line_length: 40, ..Default::default() }, None, &mut simple_cleanup);
        assert_eq!(braille(format!("⠭W{table}W⠽")), "⠭\u{2028}\u{2028}⠁⠀⠀⠀⠃\u{2028}⠉⠀⠀⠀⠙\u{2028}\u{2028}⠽");
        assert_eq!(braille(format!("⠭{table}⠲")), "⠭\u{2028}\u{2028}⠁⠀⠀⠀⠃\u{2028}⠉⠀⠀⠀⠙⠲");
    }

    #[test]
    fn linearize_math_lines() {
        // Purpose: the cells of a row are parts of an equation, so there is nothing between them.
        assert_eq!(linearize("⠁⟦☰〔⠷│⇥⠭│⇤W⠨⠅W⠂│〕〔▔⠷│⇥⠽│⇤W⠨⠅W⠆│〕⟧", &LayoutStyle::default()), "⠁⠷⠭W⠨⠅W⠂W⠷⠽W⠨⠅W⠆");
    }

    #[test]
    fn ueb_number_before_layout() {
        // Purpose: a number before a layout is detected (UEB puts a space between them).
        assert!(ends_with_ueb_number("⠰⠠⠧⠀⠐⠶⠀⠼⠛"));
        assert!(!ends_with_ueb_number("⠐⠶⠀"));
        assert!(!ends_with_ueb_number("⠼⠁⠭"));
    }
}
