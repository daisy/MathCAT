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
//! * [`ALIGN_LEFT`], [`ALIGN_CENTER`], or [`ALIGN_RIGHT`] at the start of a cell set its alignment in its column
//!   (the default is left)
#![allow(clippy::needless_return)]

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
}

impl Default for LayoutStyle {
    fn default() -> Self {
        return LayoutStyle {
            column_gap: 1,
            outdented_sign: None,
            space_after_number: false,
            prepare_entry: |raw| raw.to_string(),
            clean_entries_with_fences: false,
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
        }
    }
    return result;
}

/// True if the raw braille has a layout that [`layout`] needs to lay out.
pub fn has_layout(raw_braille: &str) -> bool {
    return raw_braille.contains(BLOCK_START);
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
            Item::Block(rows) => {
                if style.space_after_number && ends_with_ueb_number(&lines[0]) {
                    lines[0].push(BLANK);
                }
                let (block_lines, suffix) = layout_block(rows, style, cleanup);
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
}

/// Split the raw braille into the text outside of layouts and the layouts.
/// Layout markers in unexpected places (which shouldn't happen) are dropped.
fn parse(raw_braille: &str) -> Vec<Item> {
    let mut items = vec![];
    let mut text = String::new();
    let mut rows: Option<Vec<Row>> = None;
    let mut elements: Option<Vec<String>> = None;     // the elements of the current row
    for ch in raw_braille.chars() {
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
    if !text.is_empty() {
        items.push(Item::Text(text));
    }
    return items;
}

fn is_layout_marker(ch: char) -> bool {
    return matches!(ch, BLOCK_START | BLOCK_END | ROW_START | ROW_END | ELEMENT_SEPARATOR |
                        ALIGN_LEFT | ALIGN_CENTER | ALIGN_RIGHT);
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

/// The number of blanks before and after an entry in its column.
/// The body is aligned in the body part of the column (if the space can't be split evenly when centering, the extra
/// space goes on the right); the sign (if any) is right before the body, sticking out to the left.
fn padding(lead_len: usize, body_len: usize, align: Align, lead_width: usize, body_width: usize) -> (usize, usize) {
    let extra = body_width - body_len;
    let n_before_body = match align {
        Align::Left => 0,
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
        match braille.strip_prefix(cleaned) {
            Some(rest) => braille = rest,
            None => return clean_piece(raw, cleanup),
        }
    }
    if let Some((_, cleaned)) = right {
        match braille.strip_suffix(cleaned) {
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
    let mut braille_chars = braille.char_indices();
    for sign_ch in sign.chars() {
        match braille_chars.next() {
            Some((_, ch)) if remove_highlight(ch) == sign_ch => (),
            _ => return 0,
        }
    }
    return match braille_chars.next() {
        Some((i, _)) => i,
        None => 0,
    };
}

fn remove_highlight(ch: char) -> char {
    let ch_as_u32 = ch as u32;
    if (0x28C0..=0x28FF).contains(&ch_as_u32) {
        return char::from_u32(ch_as_u32 & 0x283F).unwrap_or(ch);
    }
    return ch;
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
        if let Some(text) = with_context.strip_prefix(suffix) {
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
    for ch in braille.chars().rev().map(remove_highlight) {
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
            Item::Text(_) => panic!("expected a block"),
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
    fn ueb_number_before_layout() {
        // Purpose: a number before a layout is detected (UEB puts a space between them).
        assert!(ends_with_ueb_number("⠰⠠⠧⠀⠐⠶⠀⠼⠛"));
        assert!(!ends_with_ueb_number("⠐⠶⠀"));
        assert!(!ends_with_ueb_number("⠼⠁⠭"));
    }
}
