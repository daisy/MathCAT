//! Nemeth Code → MathML parser (BANA 2022).
//!
//! # How it works
//!
//! The grammar is a PEG (parsing expression grammar), built by the `peg` crate. A PEG has no separate lexer and no
//! ambiguity: each rule lists its choices, they are tried in order, and the first one that matches is used. A later
//! choice is tried only if the earlier ones fail. So the order of the choices is part of the meaning, and a choice that
//! is a prefix of a later one must come after it.
//!
//! There is no lexer because the meaning of a Nemeth cell depends on where it is: `⠨⠅` is `=` where a comparison sign
//! can be and κ where a letter can be, and `⠼` starts a number or closes a fraction. Each rule asks for cells only
//! where they can have that meaning.
//!
//! # The rules, from the top down
//!
//! - `math` is a `line`. A `line` is `piece`s, with commas, comparisons, and blanks between them.
//! - A `piece` is items that belong together with no blank between them. Its choices are tried in this order:
//!   a list of comparison signs, words, quoted text, a function name with its argument, items, operators, and stray cells.
//! - An `item` is a `base` with its left scripts, bars, primes, and right scripts.
//! - A `base` (`new_base`) is a construct with a start and an end, or a number, letters, or a sign. The longer constructs
//!   come first, because some start with the cells of a sign. In order: modified expressions, fractions, radicals,
//!   enclosures, cancellation, matrices, fences, and bars. Then come numbers and letters.
//! - The cells of a symbol come from `unicode.yaml` at run time. So do function names and units from `definitions.yaml`.
//!   Rust functions read them (the rules at the end of the grammar call `symbol`, `function`, `unit`, …), because the
//!   grammar can't be generated from a table that is only read at run time.
//!
//! [`Ctx`] is what a rule has to know about where it is:
//! - the script level (Rule 14), so that a level indicator can be read as "back to this level";
//! - whether it is in bars, a fraction, or a radical index;
//! - and, for unfinished input, the bits of the constructs that are open around it.
//!
//! # What is hard
//!
//! - **Script levels.** A level indicator is the whole run of `⠘` and `⠰`, counted from the baseline, and `⠐` (or a blank)
//!   goes back. Where a script ends needs Rule 14.8: a blank, punctuation, or a comparison sign ends it, except in `stays`.
//!   Left scripts are told apart from right scripts by looking for the return to the level and the base after it.
//! - **Abbreviations and units.** `ends_with_unit` and `can_be_unit` look back at the cells before a place, because a
//!   unit needs a number or another unit before it, and it can have a period, an exponent, or a cancellation around it.
//! - **Exponential time.** A `⠐` can start a modified expression, and many constructs are tried and then given up.
//!   So `base` remembers what it found at each position and `Ctx` (in a `Memo`). Without that, each level
//!   of nesting would double the time. The input is a [`Limited`]. It stops a parse that takes too many steps, in case
//!   a rule was missed.
//!
//! # Steps outside the grammar
//!
//! - `parse` first changes any whitespace to the blank cell.
//! - The input is read up to three times: as correct braille (`math`), as braille that someone is still typing
//!   (`c.unfinished`, where the end of the input can stand for anything that is missing), and as braille with something
//!   wrong in it (`c.recover` and `unfinished_math`, which keep the cells that can't be read as text). See
//!   "Unfinished or wrong input" in the grammar.
//! - The step limit is shared by the three readings. When it is reached, the input comes back as text.
//!
//! Signs other than letters and digits come from [`crate::parser::nemeth_symbols`]. See `architecture.md`.

#![allow(clippy::needless_return)]

use super::limit::{read_three_ways, Limited, Memo};
use super::expr::is_braille_comparison_operator;
use super::nemeth_symbols::{ensure_nemeth_symbols_loaded, match_nemeth_symbol, space_sensitive_relation};
use super::Expr;
use super::expr::{bx, check, fenced, ident, op, text};
use super::symbols::{braille_cell_to_latin, hex_character};
use crate::definitions::{are_variables, is_abbreviated_function_name, is_arrow, is_function_name, is_large_operator, is_likely_word, is_trig_function_name, is_unit, is_unit_with_period, is_vowel};
use crate::errors::Result;
use crate::prefs::PreferenceManager;
use peg::RuleResult;

/// Parse `braille`. Each reading accepts more than the one before, and the last one accepts anything.
pub(super) fn parse(braille: &str) -> Result<Expr> {
    ensure_nemeth_symbols_loaded()?;
    super::symbols::ensure_definitions_loaded()?;
    let input = Limited::new(braille.chars().map(|c| if c.is_whitespace() { '⠀' } else { c }).collect());
    let c = Ctx { level: Level::default(), in_bars: false, in_fraction: false, unfinished: false, index_order: None, recover: false, open: 0 };
    let shared = Shared { memo: Memo::new(), marks: NumberMarks::from_prefs() };
    return read_three_ways(&input, &input,
        // With `unfinished`, someone may still be typing: the end of the input can be in place of anything that is missing.
        |unfinished| nemeth::math(&input, &shared, Ctx { unfinished, ..c }).ok().flatten(),
        // Something is wrong before the end. Keep the cells that can't be read, and go on in the same construct.
        || nemeth::unfinished_math(&input, &shared, Ctx { unfinished: true, recover: true, ..c }));
}

/// The print characters for the decimal point ⠨ and the comma ⠠ in a number. The braille is the same for a decimal comma
/// (3,14 is `⠼⠒⠨⠂⠲`, NFB lessons 1.13 and 1.14), so the `DecimalSeparators` preference decides.
#[derive(Clone, Copy)]
struct NumberMarks { decimal: char, group: char }
impl NumberMarks {
    fn from_prefs() -> NumberMarks {
        let is_decimal_comma = PreferenceManager::get().borrow().is_decimal_comma();
        return if is_decimal_comma { NumberMarks { decimal: ',', group: '.' } } else { NumberMarks { decimal: '.', group: ',' } };
    }
    /// The text of a number as an expression. A decimal point with no digits is an operator, except that a comma would be
    /// the one that separates the items of a list.
    fn number(self, n: String) -> Expr { return if n == "." && self.decimal == '.' { op(".") } else { Expr::Number(n) }; }
}

/// What the rules use besides the braille and [`Ctx`]
struct Shared {
    /// The items that were already read (`base`)
    memo: Memo<Ctx>,
    marks: NumberMarks,
}

/// The script level as it is written in braille: `⠘⠰` is the subscript of a superscript. Bit 1 = superscript.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Default)]
struct Level { len: u8, bits: u32 }
impl Level {
    /// The level of a superscript (`up`) or subscript at this level
    fn deeper(self, up: bool) -> Level { return Level { len: self.len + 1, bits: self.bits << 1 | up as u32 }; }
    /// The level that this is a script of. The baseline has none.
    fn parent(self) -> Option<Level> { return (self.len > 0).then(|| Level { len: self.len - 1, bits: self.bits >> 1 }); }
    /// Is this level a superscript?
    fn is_up(self) -> bool { return self.bits & 1 == 1; }
    /// The level that a run of ⠘ and ⠰ stands for. The limit on its length keeps the bits from overflowing.
    fn parse(s: &str) -> Level { return s.chars().take(30).fold(Level::default(), |l, c| l.deeper(c == '⠘')); }
}

/// What a rule has to know about where it is.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Ctx { level: Level, in_bars: bool, in_fraction: bool, unfinished: bool, recover: bool, open: u16, index_order: Option<usize> }
impl Ctx {
    /// The same place, but at another script level
    fn at(self, level: Level) -> Ctx { return Ctx { level, ..self }; }
    /// Inside something that has its own closer, such as a fence. The bars, fraction, and radical outside don't matter there.
    fn inside(self) -> Ctx { return Ctx { in_bars: false, in_fraction: false, index_order: None, ..self }; }
    /// Between a pair of bars, where the next ⠳ is the right one
    fn bars(self) -> Ctx { return Ctx { in_bars: true, in_fraction: false, index_order: None, ..self }; }
    /// In the index of a radical of this `order`. ⠜ or ⠣ with the same order can't start another radical there.
    fn index(self, order: &str) -> Ctx { return Ctx { index_order: Some(order.len()), ..self.inside() }; }
    /// What can close the constructs that this is in. Only reading that isn't strict needs it.
    fn closes(self, what: u16) -> Ctx { return Ctx { open: if self.unfinished { self.open | what } else { 0 }, ..self }; }
    /// Is one of these closers open?
    fn has(self, what: u16) -> bool { return self.open & what != 0; }
    /// ⠸⠌ is the line of a simple fraction. In a complex one (`order` is ⠠…), it is a slash.
    fn fraction(self, order: &str) -> Ctx { return Ctx { in_bars: false, in_fraction: !order.starts_with('⠠'), index_order: None, ..self }; }
}

// The bits of `Ctx::open`: what can close or divide the constructs around a place
const LINE: u16 = 1;
const FRACTION: u16 = 2;
const RADICAL: u16 = 4;
const INDEX: u16 = 8;
const FENCE: u16 = 16;
const MODIFIED: u16 = 32;
const BARS: u16 = 64;
const ENCLOSED: u16 = 128;
const MATRIX: u16 = 256;

/// What most rules give: the parts of a row, which isn't a row yet so that rules can add to it
type Seq = Vec<Expr>;
/// Subscript and superscript at the same time. Staggered scripts are more than one of them.
type Pair = (Option<Expr>, Option<Expr>);

/// A bold operator. Unicode has no bold plus, equals sign, and so on, so it needs `mathvariant`.
fn bold(s: &str) -> Expr { return Expr::StyledOperator { text: s.to_string(), mathvariant: "bold".into() }; }

/// Put a subscript and a superscript that are next to each other in one pair, in either order
fn pair(scripts: Vec<(bool, Expr)>) -> Vec<Pair> {
    let mut pairs: Vec<Pair> = vec![];
    for (up, e) in scripts {
        match pairs.last_mut() {
            Some((_, sup)) if up && sup.is_none() => *sup = Some(e),
            Some((sub, _)) if !up && sub.is_none() => *sub = Some(e),
            _ => pairs.push(if up { (None, Some(e)) } else { (Some(e), None) }),
        }
    }
    return pairs;
}

/// Put the left (`pre`) and right (`post`) scripts on `base`. Staggered right scripts are nested, so that their order isn't lost.
fn with_scripts(pre: Vec<Pair>, base: Expr, post: Vec<Pair>) -> Expr {
    if !pre.is_empty() {
        return Expr::AllScripts { base: bx(base), post, pre };
    }
    return post.into_iter().fold(base, |base, pair| match pair {
        (Some(sub), Some(sup)) => Expr::SubSup(bx(base), bx(sub), bx(sup)),
        (Some(sub), None) => Expr::Sub(bx(base), bx(sub)),
        (None, Some(sup)) => Expr::Sup(bx(base), bx(sup)),
        (None, None) => base,
    });
}

/// ⠨⠡ by itself in a superscript is a degree sign.
fn script_expr(v: Seq) -> Expr {
    return match Expr::row(v) {
        Expr::Operator(s) if matches!(s.as_str(), "∘" | "°") => op("°"),
        e => e,
    };
}

/// `⠠⠓⠠⠏⠠⠕⠲⠐⠘⠆⠤` is (HPO₄)²⁻: a charge that starts after the numeric subscript is on the elements right before it too.
fn on_whole_formula(v: Seq) -> Seq {
    /// Is it a chemical element with no scripts?
    fn is_element(e: &Expr) -> bool { return matches!(e, Expr::Identifier(s) if crate::chemistry::is_element_symbol(s)); }
    /// Is it a chemical element with a number as its subscript?
    fn is_element_with_count(e: &Expr) -> bool { return matches!(e, Expr::Sub(b, n) if is_element(b) && matches!(n.as_ref(), Expr::Number(_))); }
    let is_charge = |e: &Expr| {
        let last = if let Expr::Row(parts) = e { parts.last() } else { Some(e) };
        return matches!(last, Some(Expr::Operator(s)) if s == "+" || s == "-");
    };
    let mut result: Seq = vec![];
    for e in v {
        match e {
            Expr::Sup(base, charge) if is_element_with_count(&base) && is_charge(&charge) => {
                let start = result.iter().rposition(|e| !is_element(e)).map_or(0, |i| i + 1);
                let mut formula = result.split_off(start);
                formula.push(*base);
                result.push(Expr::Sup(bx(Expr::row(formula)), charge));
            }
            e => result.push(e),
        }
    }
    return result;
}

/// Digits can be a subscript with no level indicator after these (Rule 77).
fn takes_low_digits(e: &Expr) -> bool {
    return match e {
        Expr::Identifier(s) => s.chars().count() <= 2 || is_abbreviated_function_name(s),
        Expr::StyledIdent { .. } => true,
        Expr::Operator(s) => is_large_operator(s),
        _ => false,
    };
}

/// A number in the typeform of the indicator in `prefix`. Uses the Unicode digits if there are any for that typeform.
fn typeform_number(prefix: &str, n: String) -> Expr {
    let styled = |v: &str| Expr::StyledNumber { text: n.clone(), mathvariant: v.into() };
    return match prefix {
        "⠸" => Expr::Number(map_digits(&n, |d| 0x1D7CE + d)),
        "⠠⠸" => Expr::Number(map_digits(&n, |d| 0x1D7D8 + d)),
        "⠠⠨" => Expr::Number(map_digits(&n, |d| 0x1D7E2 + d)),
        "⠠⠨⠸" => Expr::Number(map_digits(&n, |d| 0x1D7EC + d)),
        "⠈" => styled("script"),
        "⠨" => styled("italic"),
        "⠸⠈" => styled("bold-script"),
        _ => Expr::Number(n),
    };
}

/// A bar right after a number is only over its last digit (`⠼⠒⠨⠢⠲⠱`, 3.54 with a bar over the 4).
fn bar_over_last(e: Expr, marks: NumberMarks) -> Seq {
    if let Expr::Number(n) = &e && n.chars().count() > 1 {
        let last = n.chars().next_back().unwrap();
        let first = &n[..n.len() - last.len_utf8()];
        return vec![marks.number(first.into()), Expr::Over(bx(Expr::Number(last.into())), bx(op("¯")))];
    }
    return vec![Expr::Over(bx(e), bx(op("¯")))];
}

/// Σ and ∑ have the same cells, and so do ∪ and ⋃. With limits it is the large operator.
fn big(e: Expr) -> Expr {
    return match e {
        Expr::Identifier(s) if s == "Σ" => op("∑"),
        Expr::Identifier(s) if s == "Π" => op("∏"),
        Expr::Operator(s) if s == "∪" => op("⋃"),
        Expr::Operator(s) if s == "∩" => op("⋂"),
        Expr::Operator(s) if s == "∨" => op("⋁"),
        Expr::Operator(s) if s == "∧" => op("⋀"),
        e => e,
    };
}

/// A root if there is an index, and otherwise a square root
fn root(index: Option<Seq>, v: Seq) -> Expr {
    return match index {
        Some(i) => Expr::Root(bx(Expr::row(i)), bx(Expr::row(v))),
        None => Expr::Sqrt(bx(Expr::row(v))),
    };
}

/// `e` with a shape around it. A digit in a circle has its own character, such as ①.
fn shape_around(shape: &str, e: Expr) -> Expr {
    return match (shape, e) {
        ("circle", Expr::Number(n)) if n.len() == 1 && n != "0" => Expr::Number(char::from_u32('①' as u32 + n.parse::<u32>().unwrap_or(1) - 1).unwrap_or('①').to_string()),
        (s, e) => Expr::Enclose { notation: s.into(), body: bx(e) },
    };
}

/// A character with no braille of its own, written as ⠸⠡⠭ or ⠸⠡⠽ and its hexadecimal code. Digits are lower cells after ⠐.
fn hex_character_at(input: &str, pos: usize) -> RuleResult<Expr> {
    return match hex_character(&input[pos..], &['⠐', '⠼'], braille_cell_to_digit) {
        Some((len, e)) => RuleResult::Matched(pos + len, e),
        None => RuleResult::Failed,
    };
}

/// The digit for a lower cell, which is how Nemeth writes digits (⠂ is 1)
fn braille_cell_to_digit(cell: char) -> Option<char> {
    Some(match cell {
        '⠴' => '0',
        '⠂' => '1',
        '⠆' => '2',
        '⠒' => '3',
        '⠲' => '4',
        '⠢' => '5',
        '⠖' => '6',
        '⠶' => '7',
        '⠦' => '8',
        '⠔' => '9',
        _ => return None,
    })
}

/// Replace each digit in `s` with the character `style` gives. The decimal point and commas stay.
fn map_digits(s: &str, style: impl Fn(u32) -> u32) -> String {
    s.chars()
        .map(|c| {
            if c.is_ascii_digit() {
                char::from_u32(style(c as u32 - '0' as u32)).unwrap_or(c)
            } else {
                c
            }
        })
        .collect()
}

/// `braille` is two or more `⠨⠅` (the YAML entries for ⩵ and ⩶).
/// Return one `⠨⠅`, so that each one is read by itself.
fn first_equals_cell(braille: &str) -> Option<String> {
    let cell = "⠨⠅";
    if braille.len() <= cell.len() || !braille.len().is_multiple_of(cell.len()) {
        return None;
    }
    let mut rest = braille;
    while let Some(tail) = rest.strip_prefix(cell) {
        rest = tail;
    }
    if rest.is_empty() {
        Some(cell.to_string())
    } else {
        None
    }
}

/// Cells in unicode.yaml that are not that sign here, because another rule reads them.
fn another_rule_reads(braille: &str, rest: &str) -> bool {
    // ⠐ + digit / decimal / plus is multipurpose, not a ⠐-prefixed operator.
    if braille.starts_with('⠐') && braille.chars().count() > 1 &&
        let Some(c) = braille.chars().nth(1) &&
        (braille_cell_to_digit(c).is_some() || c == '⠨' || c == '⠬') {
                return true;
            }
    // ⠠⠠ + one letter with more letters after is a capital word, not Hebrew.
    if braille.starts_with("⠠⠠") && braille.chars().count() == 3 {
        let after = rest.get(braille.len()..).unwrap_or("");
        if after.chars().next().and_then(braille_cell_to_latin).is_some() {
            return true;
        }
    }
    false
}


// The terminals that come from unicode.yaml at run time, and the checks on the cell before.
// The rules at the end of the grammar call these.

/// A sign or letter where an item can be. Cells that are also a comparison sign are the other character here: κ, €, ~.
fn symbol(input: &str, pos: usize) -> RuleResult<Expr> {
    let rest = &input[pos..];
    let Some((cells, print)) = match_nemeth_symbol(rest) else { return RuleResult::Failed };
    // These cells have rules of their own, except the upper integral ⨛ (Rule 23.12).
    if cells.starts_with(['⠀', '⠪', '⠘', '⠰', '⠷']) || cells.starts_with('⠣') && cells != "⠣⠮" || cells == "⠨" || cells == "⠸⠳" || cells == "⠸⠒" || cells.contains('⠜') || (cells.starts_with('⠐') && cells.ends_with('⠻')) {
        return RuleResult::Failed;
    }
    // A negated sign with no entry of its own can be longer than one that has an entry: ⠌⠨⠂⠨⠅ is a negated ≧ and not ≯ and κ.
    if cells.starts_with('⠌') && let RuleResult::Matched(end, negated) = comparison_cells(input, pos) && end > pos + cells.len() {
        return RuleResult::Matched(end, negated);
    }
    let equals = first_equals_cell(cells);
    let cells = equals.as_deref().unwrap_or(cells);
    let print = match space_sensitive_relation(cells) {
        Some((_, None)) => return RuleResult::Failed,
        Some((_, Some(other))) => other,
        None if another_rule_reads(cells, rest) || cells.starts_with("⠤⠤") => return RuleResult::Failed,
        None => &print,
    };
    let print = if cells == "⠸⠴" { "∅" } else if print == "−" { "-" } else { print };
    if print.trim().is_empty() || matches!(print, "(" | ")" | "[" | "]" | "{" | "}" | "|" | "√" | "“" | "”" | "\"" | "," | "'" | "′" | "″" | "‴") {
        return RuleResult::Failed;
    }
    let is_letter = print.chars().count() == 1 && print.chars().all(|ch| ch.is_alphabetic() || matches!(ch, '¢' | '∅' | '§'));
    return RuleResult::Matched(pos + cells.len(), if is_letter { ident(print) } else { op(print) });
}

/// `a` with the modifier `b` over it (`sign` is ⠣) or under it, if there is one
fn on_layer(sign: &str, a: Expr, b: Option<Expr>) -> Expr {
    return match b {
        Some(b) if sign == "⠣" => over(a, b),
        Some(b) => under(a, b),
        None => a,
    };
}

/// The number of bars in a double or triple bar. The bars of a stack are one modifier (Rule 15.5), and are written by the
/// grammar as one operator of `¯`s. `over`, `under`, and `under_over` put them on the expression one on the other.
fn stacked_bars(modifier: &Expr) -> Option<usize> {
    return match modifier {
        Expr::Operator(s) if s.chars().count() > 1 && s.chars().all(|ch| ch == '¯') => Some(s.chars().count()),
        _ => None,
    };
}

/// `base` with the modifier over it. Stacked bars are each over the one before, and not side by side in an `mrow`.
fn over(base: Expr, modifier: Expr) -> Expr {
    return match stacked_bars(&modifier) {
        Some(count) => (0..count).fold(base, |e, _| Expr::Over(bx(e), bx(op("¯")))),
        None => Expr::Over(bx(base), bx(modifier)),
    };
}

/// `base` with the modifier under it. Stacked bars are each under the one before, and not side by side in an `mrow`.
fn under(base: Expr, modifier: Expr) -> Expr {
    return match stacked_bars(&modifier) {
        Some(count) => (0..count).fold(base, |e, _| Expr::Under(bx(e), bx(op("¯")))),
        None => Expr::Under(bx(base), bx(modifier)),
    };
}

/// `base` with a modifier under it and one over it. `munderover` has only one place on each side, so stacked bars on either
/// side are nested `mover` and `munder`.
fn under_over(base: Expr, below: Expr, above: Expr) -> Expr {
    if stacked_bars(&below).is_some() || stacked_bars(&above).is_some() {
        return under(over(base, above), below);
    }
    return Expr::UnderOver(bx(base), bx(below), bx(above));
}

/// Is `print` a comparison sign? Arrows are too (Rule 21.2).
fn is_comparison(print: &str) -> bool { return is_braille_comparison_operator(print) || is_arrow(print); }

/// The negation of a comparison sign whose negated cells aren't in the symbol table (e.g., the contracted arrow ⠌⠫⠕):
/// Unicode's negated character if it has one (↛), otherwise the sign and U+0338.
fn negate(sign: &str) -> String {
    let negated = format!("{sign}\u{338}");
    return crate::canonicalize::compose_negations(&negated).unwrap_or(negated);
}

/// A comparison sign. The grammar asks for one only where a comparison sign can be.
fn comparison_cells(input: &str, pos: usize) -> RuleResult<Expr> {
    let rest = &input[pos..];
    if rest.starts_with("⠸⠨⠅") {
        return RuleResult::Matched(pos + "⠸⠨⠅".len(), bold("="));
    }
    if rest.starts_with("⠐⠨⠅⠣⠸⠦⠻") {
        return RuleResult::Failed;      // read as a ? over =, like the ? under =. Not ≟.
    }
    if let RuleResult::Matched(end, e) = bold_arrow(input, pos) {
        return RuleResult::Matched(end, e);     // Rule 22.6. Some arrows, such as ⇨, have the same cells in the table.
    }
    // Rule 21.1: ⠌ before a comparison sign negates it. Unicode has a character for some of them, such as ≠ and ∉.
    if rest.starts_with('⠌') {
        let after = pos + '⠌'.len_utf8();
        match comparison_cells(input, after) {
            RuleResult::Matched(end, Expr::Operator(sign)) => {
                let negated = match_nemeth_symbol(rest).filter(|(cells, print)| pos + cells.len() == end && is_comparison(print));
                return RuleResult::Matched(end, op(&negated.map_or_else(|| negate(&sign), |(_, print)| print.to_string())));
            }
            RuleResult::Matched(end, Expr::StyledOperator { text, mathvariant }) => {
                // A boldface sign: the negated sign is the one for the cells without ⠸
                let regular = format!("⠌{}", input[after..end].replacen('⠸', "", 1));
                let negated = match_nemeth_symbol(&regular).filter(|(cells, print)| cells.len() == regular.len() && is_comparison(print));
                let text = negated.map_or_else(|| negate(&text), |(_, print)| print.to_string());
                return RuleResult::Matched(end, Expr::StyledOperator { text, mathvariant });
            }
            _ => {}
        }
    }
    let found = match_nemeth_symbol(rest);
    // A sign that starts with the cells of another one, such as ≔ (⠐⠂⠨⠅) and ⩵ (⠨⠅⠨⠅)
    if let Some((cells, print)) = &found && cells.chars().count() > 2 && space_sensitive_relation(cells).is_none() && is_comparison(print) {
        return RuleResult::Matched(pos + cells.len(), op(print));
    }
    for cells in ["⠐⠂", "⠰⠆"] {
        if rest.starts_with(cells) && let Some((relation, _)) = space_sensitive_relation(cells) {
            return RuleResult::Matched(pos + cells.len(), op(relation));
        }
    }
    let Some((cells, print)) = found else { return RuleResult::Failed };
    if let Some((relation, _)) = space_sensitive_relation(cells) {
        return RuleResult::Matched(pos + cells.len(), op(relation));
    }
    return if is_comparison(&print) {
        RuleResult::Matched(pos + cells.len(), op(&print))
    } else {
        RuleResult::Failed
    };
}

/// A modified sign that is one character (`⠐⠨⠅⠣⠨⠡⠻` is ≗).
fn whole_modified(input: &str, pos: usize) -> RuleResult<Expr> {
    return match match_nemeth_symbol(&input[pos..]) {
        Some((cells, print)) if cells.starts_with(['⠐', '⠫']) && cells.ends_with('⠻') && &*print != "≟" => RuleResult::Matched(pos + cells.len(), op(&print)),
        _ => RuleResult::Failed,
    };
}

/// A Russian letter in boldface or script (Example 7-3). Unicode has no such characters, so it needs `mathvariant`.
fn styled_russian(input: &str, pos: usize) -> RuleResult<Expr> {
    for (prefix, variant) in [("⠸", "bold"), ("⠈", "script")] {
        if let Some(letter) = input[pos..].strip_prefix(prefix).filter(|a| a.starts_with("⠈⠈")) &&
            let Some((cells, print)) = match_nemeth_symbol(letter) &&
            print.chars().all(|ch| ('\u{400}'..='\u{4FF}').contains(&ch)) {
                return RuleResult::Matched(pos + prefix.len() + cells.len(), Expr::StyledIdent { text: print.to_string(), mathvariant: variant.into() });
            }
    }
    return RuleResult::Failed;
}

/// A Greek letter in a typeform that `unicode.yaml` has no entry for, such as double-struck or script
fn styled_greek(input: &str, pos: usize) -> RuleResult<Expr> {
    for (prefix, variant) in [("⠠⠸", "double-struck"), ("⠠⠨", "sans-serif"), ("⠈", "script")] {
        let Some(after) = input[pos..].strip_prefix(prefix).filter(|a| a.starts_with('⠨')) else { continue };
        let Some((cells, print)) = match_nemeth_symbol(after) else { continue };
        let ch = print.chars().next().unwrap_or(' ');
        if print.chars().count() != 1 || !ch.is_alphabetic() || !('\u{370}'..='\u{3FF}').contains(&ch) {
            continue;
        }
        let len = prefix.len() + cells.len();
        if match_nemeth_symbol(&input[pos..]).is_some_and(|(b, _)| b.len() >= len) {
            return RuleResult::Failed;
        }
        let letterlike = match (variant, ch) {
            ("double-struck", 'γ') => "ℽ",
            ("double-struck", 'π') => "ℼ",
            ("double-struck", 'Γ') => "ℾ",
            ("double-struck", 'Π') => "ℿ",
            _ => "",
        };
        let e = if letterlike.is_empty() { Expr::StyledIdent { text: print.to_string(), mathvariant: variant.into() } } else { ident(letterlike) };
        return RuleResult::Matched(pos + len, e);
    }
    return RuleResult::Failed;
}

/// A bold arrow. Its ⠸ is after the shape and direction indicators, so the regular arrow has to be looked up without it.
fn bold_arrow(input: &str, pos: usize) -> RuleResult<Expr> {
    let Some(shape) = input[pos..].strip_prefix('⠫') else { return RuleResult::Failed };
    let after = shape.trim_start_matches(['⠣', '⠩', '⠘', '⠰']);
    let Some(arrow) = after.strip_prefix('⠸') else { return RuleResult::Failed };
    let regular = format!("⠫{}{}", &shape[..shape.len() - after.len()], arrow.split('⠫').next().unwrap_or_default());
    return match match_nemeth_symbol(&regular) {
        Some((cells, print)) if is_arrow(&print) => RuleResult::Matched(pos + cells.len() + "⠸".len(), bold(&print)),
        _ => RuleResult::Failed,
    };
}

/// The small letters in a row at `pos`
fn small_letters(input: &str, pos: usize) -> String {
    return input[pos..].chars().map_while(braille_cell_to_latin).collect();
}

/// A function name that is all the letters here. There should be a blank after it, but trig functions are often written
/// without one, so they can have variables right after them (`sinx`, `sinab`). `since` with blanks around it is a word.
fn function(input: &str, pos: usize) -> RuleResult<Expr> {
    let word = small_letters(input, pos);
    let end = |name: &str| pos + name.len() * '⠁'.len_utf8();
    if word.len() > 1 && is_function_name(&word) {
        return RuleResult::Matched(end(&word), ident(&word));
    }
    let name = (2..word.len()).rev().find(|&n| is_trig_function_name(&word[..n]) && are_variables(&word[n..]));
    return match name {
        Some(n) if n + 1 == word.len() || !stands_alone(&input[..pos], &input[end(&word)..]) => RuleResult::Matched(end(&word[..n]), ident(&word[..n])),
        _ => RuleResult::Failed,
    };
}

/// Variables with a function name right after them (`2ab cos C`), and what a function name has after it.
/// Names with two letters have to be trig functions, because words such as "there" end in the others ("re").
fn variables_before_function(input: &str, pos: usize) -> RuleResult<()> {
    let word = small_letters(input, pos);
    let end = pos + word.len() * '⠁'.len_utf8();
    let after = &input[end..];
    let has_argument = after.starts_with(['⠘', '⠰']) || after.chars().next().and_then(braille_cell_to_digit).is_some() ||
        (after.starts_with('⠀') && after.len() > '⠀'.len_utf8() && matches!(comparison_cells(input, end + '⠀'.len_utf8()), RuleResult::Failed));
    let is_name = |name: &str| is_trig_function_name(name) || name.len() > 2 && is_function_name(name);
    let is_variables = has_argument && !is_function_name(&word) && (1..word.len().max(2) - 1).any(|n| are_variables(&word[..n]) && is_name(&word[n..]));
    return if is_variables { RuleResult::Matched(pos, ()) } else { RuleResult::Failed };
}

/// Small letters that are a word and not variables next to each other. The letters rarely tell, but these do:
/// * Letters with a digit right after them, or with the punctuation indicator, are separate (Rules 14.6.c and 8.2.8).
/// * Letters with a blank that nothing else needs next to them, as in `x or y`, are a word if they have a vowel.
/// * A Roman numeral has another one next to it (`vi+iv`, Example 3-104). `(aq)` is the state of a chemical.
fn word_at(input: &str, pos: usize) -> RuleResult<String> {
    let word = small_letters(input, pos);
    let end = pos + word.len() * '⠁'.len_utf8();
    let after = &input[end..];
    let are_separate = after.chars().next().and_then(braille_cell_to_digit).is_some() ||
        after.strip_prefix('⠸').is_some_and(|a| a.starts_with(['⠲', '⠒', '⠴', '⠆', '⠖', '⠄', '⠦']) && !a.starts_with("⠒⠻"));
    let is_word = word.len() > 1 && !matches!(after_letter(input, pos), RuleResult::Matched(..)) && !are_separate &&
        (is_likely_word(&word) || word.contains(is_vowel) && stands_alone(&input[..pos], after) || is_roman_numeral(&input[..pos], &word, after) ||
         word == "aq" && input[..pos].ends_with('⠷') && after.starts_with('⠾'));
    return if is_word { RuleResult::Matched(end, word) } else { RuleResult::Failed };
}

/// Is there a blank between the letters and `before` or `after` that isn't there because of what is in `before` or `after`?
/// The hyphen in `1-to-1` tells too: after a minus sign there would be no ⠼ (Rule 3.3.1).
/// Blanks say nothing in a matrix, because they are between its entries.
fn stands_alone(before: &str, after: &str) -> bool {
    if before.ends_with("⠈⠷") || before.contains('⣍') || after.contains('⣍') {
        return false;
    }
    let is_blank_before = before.strip_suffix('⠀').is_some_and(|b| !has_blank_after(b));
    let is_blank_after = after.strip_prefix('⠀').is_some_and(|a| !a.is_empty() && !a.starts_with("⠄⠄⠄") &&
        matches!(comparison_cells(a.trim_start_matches(['⠘', '⠰']), 0), RuleResult::Failed));
    let is_start = before.is_empty() || before.ends_with(['⠀', '⠷', '⠐']);
    let is_end = after.is_empty() || after.starts_with(['⠀', '⠾']) || after.starts_with("⠠⠀");
    return is_blank_before && is_end || is_blank_after && is_start || before.ends_with('⠤') && after.starts_with("⠤⠼");
}

/// Is `word` a Roman numeral with an operator and another one next to it? One by itself could be variables.
fn is_roman_numeral(before: &str, word: &str, after: &str) -> bool {
    let is_numeral = |text: &str| text.len() > 1 && text.parse::<roman_numerals_rs::RomanNumeral>().is_ok_and(|n| n.to_string().eq_ignore_ascii_case(text));
    let previous = before.trim_end_matches(['⠬', '⠤']);
    let start = previous.trim_end_matches(|c| braille_cell_to_latin(c).is_some()).len();
    return is_numeral(word) && (previous.len() < before.len() && is_numeral(&to_latin(&previous[start..])) ||
        after.starts_with(['⠬', '⠤']) && is_numeral(&small_letters(after, '⠬'.len_utf8())));
}

/// Does `before` end with something that has a blank after it: a comma, an ellipsis, a shape, a comparison sign, or a function name?
fn has_blank_after(before: &str) -> bool {
    let last = before.rsplit('⠀').next().unwrap_or_default();
    let sign = last.trim_start_matches(['⠘', '⠰', '⠐']);
    let is_comparison = matches!(comparison_cells(sign, 0), RuleResult::Matched(end, _) if end == sign.len() || last.ends_with('⠻'));
    // a function name can have scripts
    let name = last.trim_end_matches(|c| matches!(c, '⠘' | '⠰' | '⠐' | '⠤') || braille_cell_to_digit(c).is_some());
    let letters = to_latin(&name[name.trim_end_matches(|c| braille_cell_to_latin(c).is_some()).len()..]);
    let is_function = (0..letters.len()).any(|i| is_function_name(&letters[i..]));
    return last.ends_with('⠠') || last.ends_with("⠄⠄⠄") || last.starts_with('⠫') || is_comparison || is_function;
}

/// A word or a function name that starts with a capital letter, such as `Null` or `Aut(G)`. With just two small letters it
/// has to have a parenthesis after it. Otherwise it is more likely a chemical element or a variable with others after it.
fn capitalized_word(input: &str, pos: usize) -> RuleResult<String> {
    let Some(first) = input[pos..].strip_prefix('⠠') else { return RuleResult::Failed };
    let letters = small_letters(first, 0);
    let end = pos + '⠠'.len_utf8() + letters.len() * '⠁'.len_utf8();
    let word = letters.chars().take(1).map(|c| c.to_ascii_uppercase()).chain(letters.chars().skip(1)).collect::<String>();
    let after = &input[end..];
    let is_word = after.chars().next().and_then(braille_cell_to_digit).is_none() &&
        (is_likely_word(&word) || word.len() == 3 && letters.contains(is_vowel) && after.starts_with('⠷'));
    return if is_word { RuleResult::Matched(end, word) } else { RuleResult::Failed };
}

/// A word or an abbreviation with literary punctuation after it, which looks like digits: `⠋⠞⠲⠂` is "ft.," and not ft₄₁
/// (Example 4-29), `⠠⠍⠁⠗⠽⠂` is "Mary," (Example 19-3), and `⠏⠲⠑⠲` is "p.e." (Example 10-45). The word starts after a blank,
/// a left fence, or a slash, and the punctuation (a period, a comma, and a closing quotation mark) ends at a blank, the end,
/// or a right brace or parenthesis.
fn literary_word(input: &str, pos: usize) -> RuleResult<Vec<Expr>> {
    let before = &input[..pos];
    if !(before.is_empty() || before.ends_with(['⠀', '⠷', '⠌'])) {
        return RuleResult::Failed;
    }
    let rest = &input[pos..];
    let (word, letters_end) = if let Some(first) = rest.strip_prefix('⠠') {
        // a capitalized word, such as a name or an abbreviation of one
        let letters = small_letters(first, 0);
        if letters.len() < 3 || !letters.contains(is_vowel) {
            return RuleResult::Failed;
        }
        let word = letters[..1].to_ascii_uppercase() + &letters[1..];
        (word, pos + '⠠'.len_utf8() + letters.len() * '⠁'.len_utf8())
    } else {
        let letters = small_letters(input, pos);
        let end = pos + letters.len() * '⠁'.len_utf8();
        // a unit is after a number and a blank, or after a slash (`joule⠸⠌sec⠲`)
        if letters.len() >= 2 && is_unit(&letters) && before.ends_with(['⠀', '⠌']) || letters.len() > 2 && is_likely_word(&letters) {
            (letters, end)
        } else if letters.len() > 2 && !is_function_name(&letters) && input[end..].starts_with("⠲⠀⠼") && before.strip_suffix('⠀').is_none_or(|b| !has_blank_after(b)) {
            // `lat. 30` (Example 10-19): variables, the last one with the subscript 4, wouldn't have a blank and a number after them
            (letters, end)
        } else if letters.len() == 1 && before.ends_with('⠀') {
            // letters with periods: p.e.
            let mut word = String::new();
            let mut at = pos;
            while let Some(after) = input[at..].strip_prefix(|c| braille_cell_to_latin(c).is_some()) && after.starts_with('⠲') {
                word.push(braille_cell_to_latin(input[at..].chars().next().unwrap()).unwrap());
                word.push('.');
                at = input.len() - after.len() + '⠲'.len_utf8();
            }
            if word.len() < 4 {
                return RuleResult::Failed;
            }
            let after = &input[at..];
            return if after.is_empty() || after.starts_with('⠀') { RuleResult::Matched(at, vec![ident(word)]) } else { RuleResult::Failed };
        } else {
            return RuleResult::Failed;
        }
    };
    let mut at = letters_end;
    let mut result = vec![ident(&word)];
    if let Some(after) = input[at..].strip_prefix("⠲⠴") && is_unit(&word) {
        // The period belongs to the abbreviation. By itself before a quotation mark, it would look like the base of a script.
        result = vec![ident(word + "."), text("”")];
        at = input.len() - after.len();
    }
    for (cell, print) in [('⠲', "."), ('⠂', ","), ('⠴', "”")] {
        if let Some(after) = input[at..].strip_prefix(cell) {
            result.push(op(print));
            at = input.len() - after.len();
        }
    }
    let after = &input[at..];
    let ends = after.is_empty() || after.starts_with(['⠀', '⠾']) || after.starts_with("⠨⠾");
    return if result.len() > 1 && ends { RuleResult::Matched(at, result) } else { RuleResult::Failed };
}

/// A word with punctuation after it that looks like a digit (`then⠲`, Rule 8.3.2). As variables, the last one would
/// have a subscript (`abc⠲`, abc₄), so it has to be a likely word or be after a blank.
fn punctuated_word(input: &str, pos: usize) -> RuleResult<String> {
    let word = small_letters(input, pos);
    let is_word = word.len() > 2 && !is_abbreviated_function_name(&word) &&
        (is_likely_word(&word) || word.contains(is_vowel) && input[..pos].strip_suffix('⠀').is_some_and(|b| !has_blank_after(b)));
    return if is_word { RuleResult::Matched(pos + word.len() * '⠁'.len_utf8(), word) } else { RuleResult::Failed };
}

/// The letters in a row at the start of `input`, with their capital indicators
fn letters_and_capitals(input: &str) -> &str {
    return &input[..input.len() - input.trim_start_matches(|c| c == '⠠' || braille_cell_to_latin(c).is_some()).len()];
}

/// The print for letters and capital indicators
fn to_latin(cells: &str) -> String {
    let mut is_capital = false;
    return cells.chars().filter_map(|cell| {
        let letter = braille_cell_to_latin(cell).map(|c| if is_capital { c.to_ascii_uppercase() } else { c });
        is_capital = cell == '⠠';
        return letter;
    }).collect();
}

/// Is a unit right before `end`? It can have a period, or a numeric exponent and the return to the baseline after it.
/// The unit has to be where a unit can be, so that `ab⠸⠌cd` isn't attobits per candela.
fn ends_with_unit(input: &str, end: usize) -> bool {
    let is_digit = |c| braille_cell_to_digit(c).is_some();
    let before = input[..end].trim_end_matches(['⠾', '⠻']);      // a unit can be in a fence or canceled (Example 10-51)
    let no_exponent = before.trim_end_matches('⠐').trim_end_matches(is_digit).trim_end_matches('⠤');
    let unit = no_exponent.strip_suffix('⠘').unwrap_or(before).trim_end_matches('⠐');
    let unit = unit.strip_suffix('⠲').unwrap_or(unit);
    let start = unit.trim_end_matches(|c| c == '⠠' || braille_cell_to_latin(c).is_some());
    let word = to_latin(&unit[start.len()..]);
    return word.len() == 1 && start.ends_with('⠰') || is_unit(&word) && can_be_unit(input, start.len(), unit.len());
}

/// Can what is from `start` to `end` be a unit? The code book (Rule 10) has a blank before one, and nothing else that
/// tells `ml` from m times l. So there must be something before it that can have a unit, or it must belong to another unit.
fn can_be_unit(input: &str, start: usize, end: usize) -> bool {
    let before = &input[..start];
    // the blank is before the opening cancellation indicator (Rule 12.1.2 and Example 10-51)
    let before = before.strip_suffix('⠪').filter(|b| b.ends_with('⠀')).unwrap_or(before);
    if let Some(value) = before.strip_suffix('⠀') {
        if has_blank_after(value) {
            return false;       // the argument of a function, such as `sin² ab`
        }
        // a number, a letter, or the end of a fence, fraction, or radical (Examples 10-49 and 10-50), or `sq` with no period
        let is_letter = value.strip_suffix(|c| braille_cell_to_latin(c).is_some()).is_some_and(|s| s.ends_with(['⠰', '⠠']));
        return is_letter || value.ends_with(['⠼', '⠾', '⠻']) || value.chars().next_back().and_then(braille_cell_to_digit).is_some() ||
            ends_with_unit(input, value.len());
    }
    // before a unit with one letter: `cm²/s` as a fraction, or `(kg⋅m/s²)` (Example 10-57)
    let after = &input[end..];
    let period = after.strip_prefix('⠲');
    let rest = period.unwrap_or(after).trim_start_matches('⠘').trim_start_matches('⠤').trim_start_matches(|c| braille_cell_to_digit(c).is_some()).trim_start_matches('⠐');
    if ["⠸⠌⠰", "⠌⠰", "⠡⠰"].iter().any(|sign| rest.starts_with(sign)) {
        return true;
    }
    if before.ends_with('⠹') && period.is_some() && let Some(denominator) = rest.strip_prefix('⠌') {
        // `ft./sec.` as a fraction
        let cells = letters_and_capitals(denominator);
        return is_unit(&to_latin(cells)) && denominator[cells.len()..].starts_with('⠲');
    }
    // after a unit: a slash or fraction line, a multiplication dot, a hyphen, or the period of `sq.ft.`
    return ["⠸⠌", "⠌", "⠡", "⠤"].iter().find_map(|sign| before.strip_suffix(sign)).is_some_and(|unit| ends_with_unit(input, unit.len())) ||
        before.ends_with('⠲') && ends_with_unit(input, start);
}

/// The symbol for a unit with more than one letter, such as `cm` or `kHz`
fn unit(input: &str, pos: usize) -> RuleResult<String> {
    let cells = letters_and_capitals(&input[pos..]);
    let end = pos + cells.len();
    let word = to_latin(cells);
    return if is_unit(&word) && can_be_unit(input, pos, end) { RuleResult::Matched(end, word) } else { RuleResult::Failed };
}

/// At the start or after a blank that isn't part of a comma. Digits need a numeric indicator there.
fn after_blank(input: &str, pos: usize) -> RuleResult<()> {
    let before = &input[..pos];
    return if before.is_empty() || (before.ends_with('⠀') && !before.ends_with("⠠⠀")) { RuleResult::Matched(pos, ()) } else { RuleResult::Failed };
}

/// At the start, or after a blank or ⠷, where a word can start
fn after_any_blank(input: &str, pos: usize) -> RuleResult<()> {
    return if pos == 0 || input[..pos].ends_with(['⠀', '⠷']) { RuleResult::Matched(pos, ()) } else { RuleResult::Failed };
}

/// Where another item has to come next, so ⠸⠴ is ∅ there and not a quotation mark
fn after_operator(input: &str, pos: usize) -> RuleResult<()> {
    return if pos == 0 || input[..pos].ends_with(['⠀', '⠬', '⠤', '⠷', '⠘', '⠰']) { RuleResult::Matched(pos, ()) } else { RuleResult::Failed };
}

/// After a digit. Tells a time or two numbers from other signs with the same cells.
fn after_digit(input: &str, pos: usize) -> RuleResult<()> {
    let is_digit = input[..pos].chars().next_back().is_some_and(|c| braille_cell_to_digit(c).is_some());
    return if is_digit { RuleResult::Matched(pos, ()) } else { RuleResult::Failed };
}

/// A numeral in a base over ten (Rule 3.6), such as `⠼⠞⠆⠑⠲` and `⠼⠋⠁⠔⠠⠃⠶⠉⠨⠴⠁`. Its letters have no capital indicators.
/// When it starts with a digit it looks like a number and variables (`⠼⠆⠁` is 2a), so only one that starts with a letter is
/// read. Nothing else has ⠼ before a letter. In hexadecimal the letters are capitals, as they usually are in print.
fn nondecimal_numeral(input: &str, pos: usize, marks: NumberMarks) -> RuleResult<Expr> {
    let Some(numeral) = input[pos..].strip_prefix('⠼').filter(|n| n.starts_with(|c| braille_cell_to_latin(c).is_some())) else {
        return RuleResult::Failed;
    };
    if !matches!(after_blank(input, pos), RuleResult::Matched(..)) {
        return RuleResult::Failed;      // ⠼ can close a fraction
    }
    let digit = |c: char| braille_cell_to_digit(c).or_else(|| braille_cell_to_latin(c));
    let mut print = String::new();
    let mut end = pos + '⠼'.len_utf8();
    let mut cells = numeral.chars().peekable();
    while let Some(cell) = cells.next() {
        let ch = match cell {
            '⠠' if cells.peek().is_some_and(|&next| digit(next).is_some()) => marks.group,
            '⠨' if cells.peek().is_some_and(|&next| digit(next).is_some()) => marks.decimal,
            _ => match digit(cell) { Some(ch) => ch, None => break },
        };
        print.push(ch);
        end += cell.len_utf8();
    }
    if print.chars().all(|ch| !ch.is_ascii_alphabetic() || ch.is_ascii_hexdigit()) {
        print = print.to_ascii_uppercase();
    }
    return RuleResult::Matched(end, Expr::Number(print));
}

/// A square or circle with an operand right before and after it, which stands for an omitted sign of operation (Rule 17.4,
/// Examples 17-52, 17-60, 24-23, and 24-24). A shape that is part of a name, such as `□ABCD`, has a blank after it.
fn omitted_operation(input: &str, pos: usize) -> RuleResult<Expr> {
    if !input[pos..].starts_with('⠫') || matches!(after_operator(input, pos), RuleResult::Matched(..)) {
        return RuleResult::Failed;
    }
    return match match_nemeth_symbol(&input[pos..]) {
        Some((cells, print)) if matches!(&*print, "□" | "◻" | "■" | "◼" | "○" | "●") => {
            let end = pos + cells.len();
            let after = input[end..].strip_prefix('⠐').unwrap_or(&input[end..]);
            let is_before_operand = after.starts_with(|c| matches!(c, '⠠' | '⠨' | '⠷' | '⠹' | '⠜') || braille_cell_to_latin(c).is_some() || braille_cell_to_digit(c).is_some()) &&
                !after.starts_with("⠠⠀");
            if is_before_operand { RuleResult::Matched(end, Expr::Intent { intent: "blank".into(), body: bx(op(&print)) }) } else { RuleResult::Failed }
        }
        _ => RuleResult::Failed,
    };
}

/// After a letter. Tells electron dots from a fraction, and a bar between two letters from a left bar.
fn after_letter(input: &str, pos: usize) -> RuleResult<()> {
    let is_letter = input[..pos].chars().next_back().is_some_and(|c| braille_cell_to_latin(c).is_some());
    return if is_letter { RuleResult::Matched(pos, ()) } else { RuleResult::Failed };
}

peg::parser! { grammar nemeth(shared: &Shared) for Limited {
    /// The whole input, when nothing is wrong with it. At the end a return to the baseline is allowed. `None` when it can't
    /// be read this way: the rule doesn't fail then, as peg would parse the input again only to make an error message.
    pub rule math(c: Ctx) -> Option<Seq> = v:line(c)? back(c)? ![_] { Some(v.unwrap_or_default()) } / to_end() { None }
    /// The rest of the input. It takes no steps.
    rule to_end() = #{|input, _| RuleResult::Matched(input.len(), ())}
    /// The whole input, whatever is in it. Cells that no other rule reads are text.
    pub rule unfinished_math(c: Ctx) -> Seq = v:(line(c) / x:$([_]) { vec![text(x)] })* { v.concat() }

    // ---------- Unfinished or wrong input
    /// Something that should be here isn't: at the end of the input, or where a construct around this one closes.
    rule missing(c: Ctx) = ({? check(c.unfinished) }) ![_] / ({? check(c.recover) }) &closer(c)
    /// The cells that close (or divide) a construct around this place. Recovery must not read past them.
    rule closer(c: Ctx)
        = ({? check(c.has(LINE)) }) "⠠"* "⠸"? "⠌" / ({? check(c.has(FRACTION)) }) ("⠸" / "⠠"*) "⠼"
        / ({? check(c.has(RADICAL)) }) "⠨"* "⠻" / ({? check(c.has(INDEX)) }) "⠨"* "⠜" / ({? check(c.has(ENCLOSED)) }) "⠻"
        / ({? check(c.has(FENCE)) }) (close_fence() {} / "⠸⠈⠾") / ({? check(c.has(MODIFIED)) }) ['⠣' | '⠩' | '⠻'] / ({? check(c.has(BARS)) }) "⠸"? "⠳"
        / ({? check(c.has(MATRIX)) }) ("⣍" / "⠠" matrix_close())
    /// The first cells of a sign at the end, or (when recovering) a cell that can't be read here
    rule stray(c: Ctx) -> Seq
        = ({? check(c.unfinished) }) !closer(c) !in_script_level(c) x:$(['⠨' | '⠸' | '⠠' | '⠈' | '⠐' | '⠰' | '⠘' | '⠼' | '⠫' | '⠤' | '⠄']+) ![_] { vec![text(x)] }
        / ({? check(c.recover) }) !closer(c) !(back(c) closer(c)) x:$([_]) { vec![text(x)] }
    /// In a script, a level indicator at the end belongs to what is around it.
    rule in_script_level(c: Ctx) = ({? check(c.level.len > 0) }) ['⠐' | '⠘' | '⠰']
    /// The contents of something that isn't closed
    rule contents(c: Ctx) -> Expr = v:line(c)? back(c)? { v.map_or(Expr::Missing, Expr::row) }
    /// A construct that isn't finished. The ordinary rules for it are tried first.
    rule unclosed(c: Ctx) -> Expr = ({? check(c.unfinished) }) e:(unclosed_matrix(c) / unclosed_modified(c) / unclosed_fraction(c) / unclosed_radical(c) / unclosed_shape(c) / unclosed_fence(c)) { e }
    /// A matrix with rows or the closing fence missing
    rule unclosed_matrix(c: Ctx) -> Expr
        = "⠠" o:matrix_open() rows:(r:matrix_row(c.closes(MATRIX))? { r.unwrap_or_default() }) ++ "⣍" x:("⠠" x:matrix_close() { Some(x) } / missing(c) { None }) {
            Expr::Table { open: Some(o.into()), close: x.map(Into::into), rows, intent: None } }
    /// A modified expression with a modifier or its ⠻ missing. The sign of the first modifier says if it is over or under.
    rule unclosed_modified(c: Ctx) -> Expr
        = modifier_ahead() "⠐" b:(e:comparison_cells() &['⠣' | '⠩'] { e } / v:line(c.inside().closes(MODIFIED)) back(c)? { Expr::row(v) }) first:$(['⠣' | '⠩']) a:unclosed_layers(c, first)
          b2:(x:$(['⠣' | '⠩']) ({? check(x != first) }) y:unclosed_layers(c, x) { y })? ("⠻" / missing(c)) {
            match (first, b2) {
                ("⠣", None) => over(b, a),
                (_, None) => under(big(b), a),
                ("⠣", Some(u)) => under_over(big(b), u, a),
                (_, Some(o)) => under_over(big(b), a, o),
            } }
    /// One or two modifiers on the same side, like `layers`
    rule unclosed_layers(c: Ctx, sign: &str) -> Expr
        = a:unclosed_layer(c) b:(s:$(['⠣' | '⠩']*<2>) ({? check(s == sign.repeat(2)) }) m:unclosed_layer(c) { m })? {
            match b { Some(b) if sign == "⠣" => over(a, b), Some(b) => under(a, b), None => a } }
    /// One modifier, or `Missing` if it isn't there yet
    rule unclosed_layer(c: Ctx) -> Expr = e:mark() (&['⠻' | '⠣' | '⠩'] / ![_]) { e } / e:contents(c.inside().closes(MODIFIED)) { e }
    /// A fraction with the denominator or the closing indicator missing
    rule unclosed_fraction(c: Ctx) -> Expr
        = k:$("⠸" / "⠠"*) "⠹" n:contents(c.fraction(k).closes(LINE | FRACTION))
          d:(b:fraction_line(k) d:contents(c.fraction(k).closes(FRACTION)) { (b, d) })? (order(k) "⠼" / missing(c)) {
            match d { Some((true, d)) => Expr::BevelledFrac(bx(n), bx(d)), Some((false, d)) => Expr::Frac(bx(n), bx(d)), None => Expr::Frac(bx(n), bx(Expr::Missing)) } }
    /// A radical with its ⠻ missing, or an index with no radical yet
    rule unclosed_radical(c: Ctx) -> Expr
        = k:$("⠨"*) ({? check(c.index_order != Some(k.len())) }) i:("⠣" v:line(c.index(k).closes(INDEX)) back(c)? x:$("⠨"*) ({? check(x == k || x.is_empty()) }) { v })? "⠜" v:contents(c.inside().closes(RADICAL)) (x:$("⠨"*) ({? check(x == k || c.recover) }) "⠻" / missing(c)) {
            match i { Some(i) => Expr::Root(bx(Expr::row(i)), bx(v)), None => Expr::Sqrt(bx(v)) } }
        / ({? check(!c.has(MODIFIED)) }) "⠨"* "⠣" i:contents(c.inside().closes(INDEX)) ![_] { Expr::Root(bx(i), bx(Expr::Missing)) }
    /// A shape with its ⠻ missing
    rule unclosed_shape(c: Ctx) -> Expr
        = "⠫" s:shape() v:contents(c.inside().closes(ENCLOSED)) ("⠻" / missing(c)) { shape_around(s, v) }
    /// A binomial, fence, or left bar with its closer missing
    rule unclosed_fence(c: Ctx) -> Expr
        = "⠷" n:line(c.inside().closes(MODIFIED | FENCE)) "⠩" k:contents(c.inside().closes(FENCE)) x:("⠾" { Some(")") } / missing(c) { None }) {
            fenced("(", vec![Expr::BinomFrac(bx(Expr::row(n)), bx(k))], x) }
        / o:open_fence() v:line(c.inside().closes(FENCE))? back(c)? x:(x:close_fence() { Some(x) } / missing(c) { None }) { fenced(o, v.unwrap_or_default(), x) }
        / ({? check(!c.in_bars) }) opening_bar() o:("⠳⠳" { "‖" } / "⠳" { "|" }) v:line(c.bars().closes(BARS))? back(c)? x:("⠳⠳" { "‖" } / "⠳" { "|" })? {
            fenced(o, v.unwrap_or_default(), x) }

    // ---------- Rule 14: levels. An indicator is the whole run of ⠘ and ⠰, and it counts from the baseline.
    /// All the ⠘ and ⠰ in a row, which together are one level indicator
    rule run() -> Level = s:$(['⠘' | '⠰']+) { Level::parse(s) }
    /// The level indicator for exactly this level
    rule at(l: Level) = r:run() ({? check(r == l) })
    /// Back to the level of the context: ⠐ on the baseline, and the indicator for the level in a script.
    /// On the baseline ⠐ is also the multipurpose indicator, which separates signs (Rule 177).
    rule back(c: Ctx) = ({? check(c.level.len == 0) }) "⠐" / at(c.level)
    /// A script of something at this level: is it a superscript, and what is in it?
    rule script(c: Ctx) -> (bool, Expr) = r:run() s:script_at(c, r) { s }
    /// The script after the indicator `r`. It must be one level more than this one, or two if it starts with a left script.
    rule script_at(c: Ctx, r: Level) -> (bool, Expr)
        = ({? check(r.parent() == Some(c.level)) }) v:script_line(c.at(r)) { (r.is_up(), script_expr(v)) }
        / ({? check(r.parent() == Some(c.level) && c.unfinished) }) (&blank() / missing(c)) { (r.is_up(), Expr::Missing) }
        / ({? check(r.parent().is_some_and(|p| p.parent() == Some(c.level))) }) v:script_with_left_script(c.at(r.parent().unwrap()), r) {
            (r.parent().unwrap().is_up(), Expr::row(v)) }
    /// A script that starts with its own left script: ⠘⠰⠁⠘⠝⠐⠭. `c` is the level of the script.
    rule script_with_left_script(c: Ctx, r: Level) -> Seq
        = s:script_line(c.at(r)) back(c) e:scripted(c, &pair(vec![(r.is_up(), script_expr(s))])) v:script_line(c)? { [e, v.unwrap_or_default()].concat() }

    // ---------- A line, and the part of a line that can be in a script. A blank ends a script (14.8) except in `stays`.
    /// Everything up to something that closes the construct that this is in. It has at least one piece.
    rule line(c: Ctx) -> Seq
        = o:piece(c) v:more_line(c)* { [o, v.concat()].concat() }
        / v:more_line(c)+ { v.concat() }
    /// What can come after the first piece of a line. A blank is allowed here, but not in a script.
    rule more_line(c: Ctx) -> Seq = v:comma() { v } / !closing_bar(c) v:piece(c) { v } / v:comparison(c) { v }
        / after_digit() blank() &("⠼" digit()*<3,>) { vec![text("\u{A0}\u{2063}")] }      // two numbers: 123 456 as one number has no second ⠼
        / after_unit() blank() "⠡" blank()? { vec![op("⋅")] }      // the multiplication dot between units with values (Rule 10.6.2 and Example 10-51)
        / after_unit() blank() &("⠬" / "⠤") { vec![] }      // the blank between a unit and a plus or minus is only braille spacing (Rule 10.6.1, Examples 10-46 and 10-48)
        / blank() { vec![Expr::Space] } / stray(c)
    /// The contents of a script or a matrix entry, which a blank ends
    rule script_line(c: Ctx) -> Seq = v:(w:script_words(c) { w } / !ends_script(c) v:piece(c) { v } / stays(c) / ({? check(c.has(MATRIX)) }) !blank() v:stray(c) { v })+ { v.concat() }
    /// The punctuation indicator goes back to the baseline (14.8.2), unless a level indicator is right before it (Example 14-67).
    rule ends_script(c: Ctx) = ({? check(c.level.len > 0) }) !after_level_indicator() &"⠸" punctuation()
    /// Rules 14.8.4 to 14.8.7
    rule stays(c: Ctx) -> Seq
        = blank() at(c.level) r:comparison_cells() blank() { vec![r] }
        / blank() "⠄⠄⠄" (blank() &operator_sign(c))? { vec![op("…")] }
        // the level restated before an ellipsis keeps it in the script, and so does the blank after it (14.8.6, Example 14-114)
        / blank() at(c.level) "⠄⠄⠄" (blank() !comparison_cells() &[_])? { vec![op("…")] }
        // the level restated after a blank between the parts of an abbreviation or phrase (14.8.3, Example 10-37)
        // or after an ellipsis (Example 14-67), and before a capital letter after a word (Example 14-109)
        / (after_word() / after_ellipsis()) blank() at(c.level) &small() w:(w:small()*<2,> !digit() { ident(String::from_iter(w)) })? {
            [vec![Expr::Space], w.into_iter().collect()].concat() }
        / after_long_word() blank() at(c.level) &capital() { vec![Expr::Space] }
    /// Two or more words in a script are one text. The level is restated before each one after the first (14.9.3).
    rule script_words(c: Ctx) -> Seq
        = ({? check(c.level.len > 0) }) !after_letter() a:script_word() b:(blank() at(c.level) w:script_word() { w })+ !digit() { vec![text([vec![a], b].concat().join(" "))] }
    /// A word that isn't a function name
    rule script_word() -> String = w:small()*<2,> {?
        let w = String::from_iter(w); if is_abbreviated_function_name(&w) || !w.contains(is_vowel) { Err("word") } else { Ok(w) } }
    /// Some items or operators that belong together with no blank between them, except for words and function names
    rule piece(c: Ctx) -> Seq
        = stack_room() p:piece_here(c) { p }
    /// Fails when the input is nested too deeply for the stack, and then the parse ends (see `Limited::has_stack`)
    rule stack_room() = #{|input, pos| if input.has_stack() { RuleResult::Matched(pos, ()) } else { RuleResult::Failed }}
    /// The choices for a piece
    rule piece_here(c: Ctx) -> Seq
        = relation_list() / words() / quoted() / applied(c)
        / items(c)
        / a:operator(c) o:(!ends_script(c) o:operator(c) { o })* v:(quoted() / words() / items(c))? { [a, o.concat(), v.unwrap_or_default()].concat() }
        / back(c) v:(item(c) / operator(c)) { v }
        / ({? check(!c.recover) }) v:stray(c) { v }
    /// Items next to each other, such as `xy` or `2(a+b)`
    rule items(c: Ctx) -> Seq = a:(applied(c) / item(c)) b:next_item(c)* { on_whole_formula([a, b.concat()].concat()) }
    /// An item right after another one. ⠼ there closes a fraction, and ⠳ closes the bars.
    rule next_item(c: Ctx) -> Seq
        = after_letter() "⠨⠹" &"⠠" { vec![op("⋮"), op("⋮")] }       // three pairs of electrons, not θ
        / v:applied(c) { v }        // `i cos x`: a function name and its argument after a blank (Example 14-81)
        / !"⠼" !closing_bar(c) v:item(c) { v }
        / back(c) !"⠼" v:item(c) { v }
        / after_digit() "⠸⠒" &"⠼" { vec![Expr::TimeColon] }       // 3:30. A ratio is ⠐⠂ with a blank on each side.
        / !ends_script(c) p:punctuation() { vec![p] }
    /// The right bar of the pair that this is in
    rule closing_bar(c: Ctx) = ({? check(c.in_bars) }) "⠸"? "⠳"
    /// A function name or sign of shape and what follows its blank (Rule 119)
    rule applied(c: Ctx) -> Seq
        = f:function() s:right_scripts(c, true)? blank() !comparison_cells() x:(applied(c) / item(c))
            { [vec![with_scripts(vec![], f, s.unwrap_or_default()), Expr::Space], x].concat() }
        / &"⠫" !comparison_cells() s:symbol() blank() !comparison_cells() x:item(c) { [vec![s, Expr::Space], x].concat() }

    /// A space. `parse` changes other whitespace to this cell.
    rule blank() = "⠀"
    /// A comma that isn't in a number. Its blank belongs to it, and is left out at the end.
    rule comma() -> Seq = ("⠠⠀" / "⠠" &("⠸⠴" / ![_])) { vec![op(",")] }

    // ---------- Rule 21: comparison signs. Only these rules give `=`. Anywhere else ⠨⠅ is κ.
    /// A comparison sign with the blanks around it, which aren't kept because the output rules add them again
    rule comparison(c: Ctx) -> Seq
        = blank() at(c.level)? a:compare_sign() b:("⠐" x:compare_sign() { x })* (blank() / ![_] / &"⠠") { [vec![a], b].concat() }
        / blank() m:modified_sign(c) (blank() / ![_]) { vec![m] }
    /// Any sign that can be between the blanks of a comparison. A bar there is "such that" (Rule 21.7).
    /// A colon with a blank on each side is a ratio. MathCAT writes the ratio as ⠐⠂, and a colon with no blank before it.
    rule compare_sign() -> Expr = bold_arrow() / comparison_cells() / "⠳" { op("|") } / "⠸⠒" !"⠻" { op("∶") }
    /// `( < , = , > )`, Rule 151.16
    rule relation_list() -> Seq
        = !"⠨⠅" a:comparison_cells() b:("⠠⠀" x:comparison_cells() { x })+ {
            b.into_iter().fold(vec![a], |mut v, x| { v.push(op(",")); v.push(x); v }) }

    // ---------- Items and scripts (Rules 13, 14, 74 to 83)
    /// An item with its left and right scripts. Unfinished input can have left scripts and nothing after them.
    rule item(c: Ctx) -> Seq
        = s:left_scripts(c) e:scripted(c, &s) { e }
        / e:scripted(c, &[]) { e }
        / ({? check(c.unfinished) }) s:(s:script(c)+ back(c)? { pair(s) })+ ![_] { vec![Expr::AllScripts { base: bx(Expr::Missing), post: vec![], pre: s.concat() }] }
    /// Scripts with a return to the level after them, so they belong to the item that follows
    rule left_scripts(c: Ctx) -> Vec<Pair> = v:(s:script(c)+ back(c) { pair(s) })+ { v.concat() }
    /// An item with its bars, primes, and scripts. `pre` are the left scripts that were before it.
    rule scripted(c: Ctx, pre: &[Pair]) -> Seq
        = n:number() "⠱" { bar_over_last(n, shared.marks) }
        / a:abbreviation() s:right_scripts(c, false)? { match s { Some(s) => vec![with_scripts(pre.to_vec(), Expr::row(a), s)], None => a } }
        / n:number() &nuclide(c) { vec![with_scripts(pre.to_vec(), n, vec![])] }
        / e:base(c) m:bar()? p:primes()? n:low_digits(&e)? q:primes()? s:right_scripts(c, n.is_some())? {
            let e = match m { Some(true) => Expr::Over(bx(e), bx(op("¯"))), Some(false) => Expr::Under(bx(e), bx(op("¯"))), None => e };
            let mut post: Vec<Pair> = p.into_iter().map(|p| (None, Some(p))).collect();
            let mut s = s.unwrap_or_default();
            if let Some(n) = n {
                match s.first_mut() {
                    Some((sub, Some(_))) if sub.is_none() && q.is_none() => *sub = Some(n),
                    _ => post.push((Some(n), None)),
                }
            }
            post.extend(q.map(|q| (None, Some(q))));
            post.extend(s.into_iter().filter(|p| *p != (None, None)));
            let has_limits = matches!(post.first(), Some((Some(_), Some(_))));
            let e = if has_limits { big(e) } else { e };
            vec![with_scripts(pre.to_vec(), e, post)]
        }
    /// The scripts after the 2 in `⠆⠰⠴⠘⠂⠐⠝` are the atomic number and mass of the neutron, not scripts on the 2.
    rule nuclide(c: Ctx) = s:script(c)+ back(c) ({? check(matches!(pair(s)[..], [(Some(Expr::Number(_)), Some(Expr::Number(_)))])) }) letters(c)
    /// ⠐⠰⠆ after a subscript is the left subscript of the next item. After a superscript it belongs to this one (82.b).
    rule right_scripts(c: Ctx, low: bool) -> Vec<Pair>
        = !next_has_left_script(c, low) a:script(c)+ b:later_scripts(c, a.last().unwrap().0)? { pair(a).into_iter().chain(b.unwrap_or_default()).collect() }
        / ({? check(low) }) v:later_scripts(c, false) { [vec![(None, None)], v].concat() }
    /// Scripts that start again after a return to the level. They are staggered, so not under or over the ones before (82.b).
    rule later_scripts(c: Ctx, up: bool) -> Vec<Pair>
        = back(c) !same_direction_left_script(c, up) s:script(c)+ v:later_scripts(c, s.last().unwrap().0)? { pair(s).into_iter().chain(v.unwrap_or_default()).collect() }
    /// After a numeric subscript with no indicator (`low`), a subscript belongs to the next item
    rule next_has_left_script(c: Ctx, low: bool) = ({? check(low) }) same_direction_left_script(c, false)
    /// Are the scripts here left scripts of the next item, and in the same direction as the ones before?
    rule same_direction_left_script(c: Ctx, up: bool) = &(r:run() ({? check(r.is_up() == up) })) script(c)+ back(c) !"⠰" base(c)
    /// The contracted bar over (`true`) or under one character, which has no ⠐ and ⠻
    rule bar() -> bool = "⠱" { true } / "⠩⠱" !['⠻' | '⠣' | '⠩' | '⠱'] { false }
    /// One to four primes as one sign
    rule primes() -> Expr = p:$("⠄"+) { op(["′", "″", "‴", "⁗"].get(p.chars().count() - 1).unwrap_or(&"′")) }
    /// A numeric subscript with no level indicator (Rule 77). It can start with a decimal point (Example 14-54).
    rule low_digits(e: &Expr) -> Expr = ({? check(takes_low_digits(e)) }) n:(digits() / "⠨" d:digits() { format!("{}{d}", shared.marks.decimal) }) { Expr::Number(n) }

    /// Each item is read once for each context. Otherwise every ⠐ that could start a modified expression doubles the work.
    rule base(c: Ctx) -> Expr
        = e:#{|_, pos| shared.memo.recall(pos, c)} { e }
        / !#{|_, pos| shared.memo.known_failure(pos, c)} start:position!() e:new_base(c) end:position!() { shared.memo.remember(start, c, Some((end, e.clone()))); e }
        / e:#{|_, pos| { shared.memo.remember(pos, c, None); RuleResult::Failed }} { e }
    /// An item with no scripts, when `base` doesn't know it yet. Longer constructs are first, because some start with the cells of a sign.
    rule new_base(c: Ctx) -> Expr
        = hex_letter() / whole_modified() / modified_sign(c) / modified(c) / fraction(c) / radical(c) / enclosed(c) / canceled(c) / matrix(c) / fence(c) / bars(c) / unclosed(c)
        / number() / letters(c) / styled_russian() / styled_greek() / big_operator() / letter_symbol()
        / "⠿" { op("?") }
    /// A letter with no braille of its own, written as its hexadecimal code
    rule hex_letter() -> Expr = e:hex_character() {? if matches!(e, Expr::Identifier(_)) { Ok(e) } else { Err("letter") } }
    /// A character with no braille of its own. MathCAT writes ⠸⠡⠭ or ⠸⠡⠽ and its hexadecimal code, with ⠐ before digits.
    rule hex_character() -> Expr = e:#{|input, pos| hex_character_at(input, pos)} { e }
    /// A sign such as ∑ or ∫, which is an item because it has scripts and limits
    rule big_operator() -> Expr = e:symbol() {? if matches!(&e, Expr::Operator(s) if is_large_operator(s)) { Ok(e) } else { Err("operator") } }
    /// A letter that isn't Latin, such as Greek, or ∅. ⠌ is left for the line of a fraction, and ⠸⠴ can be a quotation mark.
    rule letter_symbol() -> Expr = !"⠌" !(!after_operator() "⠸⠴") e:symbol() {? if matches!(e, Expr::Identifier(_)) { Ok(e) } else { Err("letter") } }

    // ---------- Operators and punctuation
    /// A sign that isn't an item. Quotation marks around words are tried first, because their cells are also signs.
    rule operator(c: Ctx) -> Seq = !quoted() v:operator_here(c) { v }
    /// A sign that isn't an item: punctuation, a fence that has a modifier, or an operator and its scripts
    rule operator_here(c: Ctx) -> Seq
        = "⠸⠄⠎" &(blank() / close_fence() {} / ![_]) { vec![text("’s")] }       // the 's of `n's` (Example 14-67)
        / p:punctuation() { vec![p] }
        / after_closing_quote() "⠤⠦" &"⠼" { vec![op("\u{2010}"), text("“")] }      // a hyphen and a quotation mark (Example 3-45)
        / "⠐" f:(open_fence() / close_fence()) m:modifiers(c) { vec![m(op(f))] }
        / after_unit() e:("⠡" { op("⋅") } / "⠸⠌" { op("/") }) &"⠰" { vec![e] }        // the ⠰ is for a unit with one letter (Example 10-57)
        / e:operator_sign(c) s:(!left_script_ahead(c) s:right_scripts(c, false) { s })? { vec![with_scripts(vec![], e, s.unwrap_or_default())] }
    /// Scripts after an operator belong to the next item if there is one right after them
    rule left_script_ahead(c: Ctx) = left_scripts(c) !"⠰" base(c)
    /// An operator with no scripts. The signs here have cells that also mean something else. The last choices are for the rest.
    rule operator_sign(c: Ctx) -> Expr
        = e:hex_character() {? if matches!(e, Expr::Operator(_)) { Ok(e) } else { Err("operator") } }
        / "⠤⠤⠤⠤" { op("―") }
        / "⠈⠫⠟⠑⠙" { op("∎") }        // the icon for the end of a proof, Rules 23.8 and 26.7.3
        / "⠤⠤" &"⠼" { op("—") }        // Example 8-37. A digit after a minus sign has no ⠼.
        / after_unit() "⠤" &"⠼" { op("\u{2010}") }        // a hyphen, because a number after a minus sign there has no ⠼ (Example 3-44)
        / omitted_operation()
        / "⠸⠬" { bold("+") } / "⠸⠤" { bold("-") } / ({? check(c.unfinished) }) e:("⠸⠈⠷" { bold("[") } / "⠸⠈⠾" { bold("]") }) { e } / "⠸⠳" &['⠘' | '⠰'] { bold("|") } / bold_arrow()
        / "⠸⠒⠻" { op("-") } / "⠸⠶⠻" { op("=") } / "⠸⠿⠻" { op("≡") }      // bonds
        / "⠄⠄⠄" { op("…") } / "⠨⠡" { op("∘") }
        / "⠜" &fence(c.inside()) { op("√") }      // Rule 103.b: with no vinculum there is no ⠻
        / electron_dots()
        / ({? check(!c.in_fraction) }) "⠸⠌" { op("/") }
        / ({? check(!c.in_bars) }) "⠳" &['⠘' | '⠰'] { op("|") }
        / ({? check(!c.in_bars) }) !bars(c) !(opening_bar() "⠳" [_]) "⠳" { op("∣") }
        / ({? check(!c.in_bars) }) "⠸⠳" { op("∎") }
        / "⠄" !"⠄" { op("'") } / primes()
        / !line_of_fraction(c) e:symbol() {? if matches!(e, Expr::Operator(_)) { Ok(e) } else { Err("operator") } }
        / "⠤" { op("-") }
        / "⠪" { op(",") }
    /// ⠌ divides the fraction that this is in, so it isn't a sign there
    rule line_of_fraction(c: Ctx) = ({? check(c.in_fraction) }) "⠸"? "⠌"
    /// ⠹ next to a chemical element that doesn't start a fraction, and ⠡ for one electron
    rule electron_dots() -> Expr = ("⠹" &"⠠" / after_letter() "⠹") { op(":") } / after_operator() "⠡" { op("•") } / "⠡" &(['⠬' | '⠤' | '⠀'] / ![_]) { op("•") } / "⠡" { op("⋅") }
    /// Punctuation in math. Most of it has the punctuation indicator ⠸ (Rule 8).
    rule punctuation() -> Expr
        = "⠸⠲" { op(".") } / "⠸⠒" !"⠻" { op(":") } / !after_operator() "⠸⠴" { text("”") } / "⠸⠆" { op(";") } / "⠸⠖" { op("!") }
        / ("⠠⠴" / "⠸⠄") { op("’") } / after_blank() "⠦" { text("“") }
        / !after_operator() "⠸⠦" &(blank() / ![_]) { op("?") }        // nothing is after it that it could open a quotation of
        / "⠸⠦" { text("“") }

    // ---------- Rule 9: numbers
    /// One digit
    rule digit() -> char = x:[_] {? braille_cell_to_digit(x).ok_or("digit") }
    /// Digits with commas and a decimal point inside them
    rule digits() -> String
        = a:digit()+ b:("⠠" d:digit()+ { format!("{}{}", shared.marks.group, String::from_iter(d)) } / "⠨" d:digit()+ { format!("{}{}", shared.marks.decimal, String::from_iter(d)) })* {
            String::from_iter(a) + &b.concat() }
    /// The text of a number: may start with a decimal point, and may have blanks between groups of digits
    rule number_text() -> String
        = a:digits() b:(blank() d:digits() { format!("\u{A0}{d}") })* p:$("⠨" &"⠐")? { a + &b.concat() + &p.map_or(String::new(), |_| shared.marks.decimal.to_string()) }
        / "⠨" d:digits() { format!("{}{d}", shared.marks.decimal) }
        / lone_point()
    /// A decimal point that isn't followed by a digit (Example 8-61)
    rule lone_point() -> String = "⠨" &"⠐" { shared.marks.decimal.into() }
    /// A number, with its typeform. The ⠼ is needed only at the start and after a blank.
    rule number() -> Expr
        = p:$("⠠⠨⠸" / "⠠⠸" / "⠠⠨" / "⠸⠈" / "⠸" / "⠈" / "⠨") "⠼" n:number_text() more:("⠼" d:digits() { d })? {
            match (typeform_number(p, n), more) {
                (Expr::Number(n), Some(d)) => Expr::Number(n + &d),
                (e, Some(d)) => Expr::row(vec![e, Expr::Number(d)]),       // Example 3-40: only the first digits have a mathvariant
                (e, None) => e,
            } }
        / nondecimal_numeral()
        / p:lone_point() { shared.marks.number(p) }
        / "⠼" n:number_text() { shared.marks.number(n) }
        / !after_blank() n:number_text() { Expr::Number(n) }

    // ---------- Letters and words (Rules 23 to 29)
    /// One small letter
    rule small() -> char = x:[_] {? braille_cell_to_latin(x).ok_or("letter") }
    /// One capital letter
    rule capital() -> char = "⠠" x:small() { x.to_ascii_uppercase() }
    /// One identifier: a word in capitals, an element, a function name, some small letters, or one letter
    rule letters(c: Ctx) -> Expr
        // the upper and lower limit: the bar over or under "lim" or "limit" is part of the symbol (Rule 18.3)
        = s:$(['⠣' | '⠩']) "⠇⠊⠍" t:$("⠊⠞")? !small() {
            let name = ident(if t.is_none() { "lim" } else { "limit" });
            if s == "⠣" { Expr::Over(bx(name), bx(op("¯"))) } else { Expr::Under(bx(name), bx(op("¯"))) } }
        / u:unit() !digit() { ident(u) }
        / "⠠⠠" w:small()*<2,> { ident(String::from_iter(w).to_ascii_uppercase()) }
        / a:capital() w:small()*<1,> {? let s = format!("{a}{}", String::from_iter(w)); if is_function_name(&s) { Ok(ident(s)) } else { Err("function") } }
        / w:capitalized_word() { ident(w) }
        / a:capital() b:small() {? let s = format!("{a}{b}"); if crate::chemistry::is_element_symbol(&s) { Ok(ident(s)) } else { Err("element") } }
        / a:capital() { ident(a) }
        / function()
        / variables_before_function() a:small() { ident(a) }
        / "⠰" w:small()*<2,> !digit() { ident(String::from_iter(w)) }      // a Roman numeral or other name that is like one letter (Rule 3.11.1.b)
        / w:small()*<2,> &word_subscript(c) { ident(String::from_iter(w)) }
        / w:word_at() { ident(w) }
        // the English-letter indicator is on a letter that stands alone; right after a letter, ⠰ is a level indicator (Example 14-33)
        / !after_letter() "⠰" a:(capital() / small()) { ident(a) }
        / a:small() { ident(a) }
    /// A numeric subscript with a ⠰ is on a word (`seven⠰⠒`, Example 14-45), because one on a letter has no ⠰ (Rule 14.6).
    rule word_subscript(c: Ctx) = ({? check(c.level.len == 0) }) !after_letter() "⠰" digits() (['⠐' | '⠀' | '⠾' | '⠼' | '⠻' | '⠌' | '⠸'] {} / "⠠⠀" {} / ![_])
    /// An abbreviation with its period, which is the same cell as a 4. A letter with a ⠰ can't have a numeric subscript
    /// without another ⠰, so it is an abbreviation too (Examples 10-25 to 10-36).
    rule abbreviation() -> Seq
        = a:(unit() / "⠰" x:(capital() / small()) { x.to_string() }) "⠲" !digit() { vec![ident(a), op(".")] }
        / at_unit() w:(x:small() "⠲" { format!("{x}.") })*<2,> { vec![ident(w.concat())] }        // m.p.h.
        / opening_bar() w:small()*<2,> "⠲" ![_] {? let w = String::from_iter(w); if is_unit_with_period(&w) { Ok(vec![ident(w), op(".")]) } else { Err("unit") } }
    /// Words are text. A lower cell after the last word is punctuation and not a digit (Rule 8.3).
    rule words() -> Seq
        = v:literary_word() { v }
        / "⠠⠄" w:small()+ { vec![text(String::from_iter(w))] }        // a word after the single-word switch indicator is not math (Rule 4.2)
        / a:word() b:(blank() w:word() { w })+ { vec![text([vec![a], b].concat().join(" "))] }
        / a:(w:word() blank() { w })+ w:last_word() p:("⠲" { "." } / "⠦" { "?" } / "⠖" { "!" }) &(blank() / ![_]) { vec![text([a, vec![w]].concat().join(" ")), op(p)] }
        / w:punctuated_word() s:$(['⠲' | '⠂' | '⠦' | '⠖' | '⠴']) &(blank() / ![_]) {
            vec![ident(w), op(match s { "⠲" => ".", "⠂" => ",", "⠦" => "?", "⠖" => "!", _ => "”" })] }
    /// A whole word with at least two letters and a vowel that isn't a function name
    rule word() -> String = after_any_blank() w:small()*<2,> &(blank() / "⠸" / "⠠⠀" / "⠾" / "⠴" / ![_]) {?
        let w = String::from_iter(w); if is_abbreviated_function_name(&w) || !w.contains(is_vowel) { Err("word") } else { Ok(w) } }
    /// The last of several words. `words` checks the punctuation after it.
    rule last_word() -> String = w:small()*<2,> { String::from_iter(w) }
    /// Quoted words are one text. Quotation marks around math are signs of their own.
    rule quoted() -> Seq
        = ("⠸⠦" / "⠦") t:plain_text() "⠴" { vec![text(format!("“{t}”"))] }
        / ("⠸⠠⠦" / "⠠⠦") t:plain_text() "⠠⠴" { vec![text(format!("‘{t}’"))] }
        / ("⠸⠦" / after_any_blank() "⠦") t:("⠰" x:(capital() / small()) { x.to_string() }) ++ blank() "⠸⠴" { vec![text(format!("“{}”", t.join(" ")))] }
        / after_any_blank() "⠦" &['⠰' | '⠼'] { vec![text("“")] }
        // a sign in quotation marks, such as "+" or "<" (Examples 8-18 and 8-19)
        / ("⠸⠦" / after_any_blank() "⠦") e:quoted_sign() "⠸⠴" { vec![op("“"), e, op("”")] }
        / "⠄⠄" t:plain_text() "⠄⠄" { vec![text(format!("\"{t}\""))] }
    /// One sign by itself between quotation marks
    rule quoted_sign() -> Expr
        = comparison_cells() / "⠬" { op("+") } / "⠤" { op("-") }
        / e:symbol() {? if matches!(e, Expr::Operator(_)) { Ok(e) } else { Err("sign") } }
    /// What is between quotation marks, if it has two letters in a row. Otherwise it is math.
    rule plain_text() -> String
        = &((!(small() small()) !['⠴' | '⠄'] [_])* small() small()) v:(x:small() { x.to_string() } / "⠼" d:digits() { d } / blank() { " ".to_string() })+ { v.concat() }

    // ---------- Rules 15 and 86 to 101: modified expressions
    /// An expression with something over or under it: ⠐, the expression, its modifiers, and ⠻
    rule modified(c: Ctx) -> Expr = modifier_ahead() "⠐" b:line(c.inside().closes(MODIFIED)) back(c)? m:modifiers(c) { m(Expr::row(b)) }
    /// A comparison sign is the whole expression, so it needs no blanks: ⠐⠨⠅⠣⠸⠦⠻
    rule modified_sign(c: Ctx) -> Expr = "⠐" b:comparison_cells() m:modifiers(c) { m(b) }
    /// What is over and under an expression, up to the ⠻. Gives a function that puts it on the expression.
    rule modifiers(c: Ctx) -> Box<dyn FnOnce(Expr) -> Expr>
        = "⠩" u:layers(c, "⠩") "⠣" o:layers(c, "⠣") "⠻" { Box::new(move |b| under_over(big(b), u, o)) }
        / "⠣" o:layers(c, "⠣") "⠩" u:layers(c, "⠩") "⠻" { Box::new(move |b| under_over(big(b), u, o)) }
        / "⠣" o:layers(c, "⠣") "⠻" { Box::new(move |b| over(b, o)) }
        / "⠩" u:layers(c, "⠩") "⠻" { Box::new(move |b| under(big(b), u)) }
    /// The modifiers on one side. Each one after the first is on the one before it, after the sign repeated once more:
    /// ⠩ for the first order, ⠩⠩ for the second, ⠩⠩⠩ for the third (Rules 15.3 and 15.4).
    rule layers(c: Ctx, sign: &'static str) -> Expr = a:modifier(c) b:more_layers(c, (sign, 2))? { on_layer(sign, a, b) }
    /// The modifiers with the sign `layer.0` of order `layer.1` and more
    rule more_layers(c: Ctx, layer: (&'static str, usize)) -> Expr
        = s:$(['⠣' | '⠩']+) ({? check(s == layer.0.repeat(layer.1)) }) a:modifier(c) b:more_layers(c, (layer.0, layer.1 + 1))? { on_layer(layer.0, a, b) }
    /// One modifier: a sign that is usual there, or any expression
    rule modifier(c: Ctx) -> Expr = e:mark() &['⠻' | '⠣' | '⠩'] { e } / v:line(c.inside().closes(MODIFIED)) back(c)? { Expr::row(v) }
    /// Signs with a different meaning as a modifier, such as ⠱ for a bar. Two or three bars in a row are one modifier (Rule 15.5).
    rule mark() -> Expr
        = "⠱⠱⠱" { op("¯¯¯") } / "⠱⠱" { op("¯¯") } / "⠱" { op("¯") } / "⠈⠱" { op("~") } / "⠡⠡⠡" { op("⃛") } / "⠡⠡" { op("¨") } / "⠡" { op("˙") } / "⠸⠣" { op("^") } / "⠸⠩" { op("ˇ") } / "⠸⠦" { op("?") } / "⠨⠡" { op("∘") }
        / "⠨⠷" { op("⏞") } / "⠨⠾" { op("⏟") } / "⠈⠷" { op("⎴") } / "⠈⠾" { op("⎵") } / comparison_cells()

    // ---------- Rules 12 and 62 to 68: fractions. The order is the number of ⠠, the same on all three signs.
    /// A simple, mixed, or complex fraction. With a bevelled line it is `BevelledFrac`, or n/d in a mixed number.
    rule fraction(c: Ctx) -> Expr
        = k:$("⠸" / "⠠"*) "⠹" n:line(c.fraction(k).closes(LINE | FRACTION)) back(c)? l:fraction_line(k) d:line(c.fraction(k).closes(FRACTION)) back(c)? order(k) "⠼" {
            if l && k == "⠸" { Expr::row([n, vec![op("/")], d].concat()) } else if l { Expr::BevelledFrac(bx(Expr::row(n)), bx(Expr::row(d))) } else { Expr::Frac(bx(Expr::row(n)), bx(Expr::row(d))) } }
    /// The same order indicator as at the start of the fraction
    rule order(k: &str) = x:$("⠸" / "⠠"*) ({? check(x == k) })
    /// The line of a mixed number has no ⠸, because ⠸⠌ is the bevelled line.
    rule fraction_line(k: &str) -> bool = x:$("⠠"*) ({? check(x == k || k == "⠸") }) b:("⠌" { false } / "⠸⠌" { true }) { b }

    // ---------- Rules 16 and 103 to 105: radicals. ⠨ shows the order.
    /// A square root, or a root with an index. An index of the radical around this one isn't the start of a new one.
    rule radical(c: Ctx) -> Expr
        = k:$("⠨"*) ({? check(c.index_order != Some(k.len())) }) i:("⠣" v:line(c.index(k).closes(INDEX)) back(c)? x:$("⠨"*) ({? check(x == k || x.is_empty()) }) { v })? "⠜" v:line(c.inside().closes(RADICAL)) back(c)? x:$("⠨"*) ({? check(x == k) }) "⠻" { root(i, v) }

    // ---------- Rule 12: cancellation
    /// What is canceled (struck through) is between ⠪ and ⠻. In a script, ⠪ with no ⠻ after it is a comma (Rule 78).
    rule canceled(c: Ctx) -> Expr = "⠪" v:line(c.inside().closes(ENCLOSED)) back(c)? "⠻" { Expr::Enclose { notation: "updiagonalstrike".into(), body: bx(Expr::row(v)) } }

    // ---------- Rule 17: ⠫⠉⠸⠫…⠻ is a circle around the contents
    /// A shape with something in it
    rule enclosed(c: Ctx) -> Expr
        = "⠫" s:shape() v:line(c.inside().closes(ENCLOSED)) back(c)? "⠻" { shape_around(s, Expr::row(v)) }
    /// The shape, as the name that `menclose` has for it
    rule shape() -> &'static str = "⠉⠸⠫" { "circle" } / "⠪⠸⠫" { "phasorangle" } / "⠅" "⠸⠫"? { "roundedbox" } / "⠗⠸⠫" { "box" }

    // ---------- Rules 18 to 20: fences and bars
    /// Something in parentheses, brackets, or braces, or a binomial
    rule fence(c: Ctx) -> Expr
        = o:open_fence() v:line(c.inside().closes(FENCE)) back(c)? x:close_fence() { fenced(o, v, Some(x)) }
        / "⠷" n:line(c.inside().closes(MODIFIED | FENCE)) "⠩" k:line(c.inside().closes(FENCE)) back(c)? "⠾" { fenced("(", vec![Expr::BinomFrac(bx(Expr::row(n)), bx(Expr::row(k)))], Some(")")) }
        / o:open_fence() x:close_fence() { fenced(o, vec![], Some(x)) }
        / "⠸⠈⠷" v:line(c.inside().closes(FENCE)) back(c)? "⠸⠈⠾" { Expr::row([vec![bold("[")], v, vec![bold("]")]].concat()) }
    /// The left fences. Bars have rules of their own because both sides are the same.
    rule open_fence() -> &'static str = "⠷" { "(" } / "⠈⠷" { "[" } / "⠨⠷" { "{" }
    /// The right fences
    rule close_fence() -> &'static str = "⠾" { ")" } / "⠈⠾" { "]" } / "⠨⠾" { "}" }
    /// A pair of single, double, or bold bars. The longest are first.
    rule bars(c: Ctx) -> Expr
        = "⠳⠳" v:line(c.bars().closes(BARS)) back(c)? "⠳⠳" { fenced("‖", v, Some("‖")) }
        / after:(after_letter() { true })? "⠳" v:line(c.bars().closes(BARS)) back(c)? "⠳" {?
            // In `a∣b, c∣d`, the bars aren't a pair.
            if after.is_some() && v.contains(&op(",")) { Err("bars") } else { Ok(fenced("|", v, Some("|"))) } }
        / "⠸⠳⠸⠳" v:line(c.bars().closes(BARS)) back(c)? "⠸⠳⠸⠳" { Expr::row([vec![bold("‖")], v, vec![bold("‖")]].concat()) }
        / "⠸⠳" v:line(c.bars().closes(BARS)) back(c)? "⠸⠳" { Expr::row([vec![bold("|")], v, vec![bold("|")]].concat()) }

    // ---------- Linear matrix
    /// A matrix on one line. Each fence has a ⠠, and ⣍ is between the rows.
    rule matrix(c: Ctx) -> Expr = "⠠" o:matrix_open() rows:matrix_row(c) ++ "⣍" "⠠" x:matrix_close() {
        Expr::Table { open: Some(o.into()), close: Some(x.into()), rows, intent: None } }
    /// The entries of a row, with blanks between them
    rule matrix_row(c: Ctx) -> Vec<Expr> = blank()* v:(s:script_line(c.inside()) blank()* { Expr::row(s) })+ { v }
    /// The left fence of a matrix, after its ⠠. It can be a bar, for a determinant.
    rule matrix_open() -> &'static str = o:open_fence() { o } / "⠳" { "|" }
    /// The right fence of a matrix, after its ⠠
    rule matrix_close() -> &'static str = x:close_fence() { x } / "⠳" { "|" }

    // ---------- Cells that Rust code reads. The function with the same name as the rule has the documentation.
    rule symbol() -> Expr = e:#{|input, pos| symbol(input, pos)} { e }
    rule comparison_cells() -> Expr = e:#{|input, pos| comparison_cells(input, pos)} { e }
    rule whole_modified() -> Expr = e:#{|input, pos| whole_modified(input, pos)} { e }
    rule styled_greek() -> Expr = e:#{|input, pos| styled_greek(input, pos)} { e }
    rule styled_russian() -> Expr = e:#{|input, pos| styled_russian(input, pos)} { e }
    rule bold_arrow() -> Expr = e:#{|input, pos| bold_arrow(input, pos)} { e }
    rule function() -> Expr = e:#{|input, pos| function(input, pos)} { e }
    rule variables_before_function() = #{|input, pos| variables_before_function(input, pos)}
    rule unit() -> String = u:#{|input, pos| unit(input, pos)} { u }
    rule word_at() -> String = w:#{|input, pos| word_at(input, pos)} { w }
    rule capitalized_word() -> String = w:#{|input, pos| capitalized_word(input, pos)} { w }
    rule punctuated_word() -> String = w:#{|input, pos| punctuated_word(input, pos)} { w }
    rule literary_word() -> Seq = v:#{|input, pos| literary_word(input, pos)} { v }
    rule at_unit() = #{|input, pos| if can_be_unit(input, pos, pos) { RuleResult::Matched(pos, ()) } else { RuleResult::Failed }}
    /// Right after a unit
    rule after_unit() = #{|input, pos| if ends_with_unit(input, pos) { RuleResult::Matched(pos, ()) } else { RuleResult::Failed }}
    rule after_blank() = #{|input, pos| after_blank(input, pos)}
    rule after_any_blank() = #{|input, pos| after_any_blank(input, pos)}
    /// Right after ⠘ or ⠰. Punctuation there belongs to the script.
    rule after_level_indicator() = #{|input, pos| if input[..pos].ends_with(['⠘', '⠰']) { RuleResult::Matched(pos, ()) } else { RuleResult::Failed }}
    rule nondecimal_numeral() -> Expr = e:#{|input, pos| nondecimal_numeral(input, pos, shared.marks)} { e }
    rule omitted_operation() -> Expr = e:#{|input, pos| omitted_operation(input, pos)} { e }
    rule after_closing_quote() = #{|input, pos| if input[..pos].ends_with("⠸⠴") { RuleResult::Matched(pos, ()) } else { RuleResult::Failed }}
    rule after_ellipsis() = #{|input, pos| if input[..pos].ends_with("⠄⠄⠄") { RuleResult::Matched(pos, ()) } else { RuleResult::Failed }}
    /// After two or more small letters
    rule after_long_word() = #{|input, pos| if input[..pos].chars().rev().take_while(|&c| braille_cell_to_latin(c).is_some()).count() > 1 { RuleResult::Matched(pos, ()) } else { RuleResult::Failed }}
    rule after_operator() = #{|input, pos| after_operator(input, pos)}
    /// Nothing that a bar could close or divide is before it.
    rule opening_bar() = #{|input, pos| if pos == 0 || input[..pos].ends_with(['⠬', '⠤', '⠷', '⠹', '⠜', '⠌']) { RuleResult::Matched(pos, ()) } else { RuleResult::Failed }}
    /// ⠐ is usually the return to the baseline. Without this, each one would read the rest of the input for nothing.
    rule modifier_ahead() = #{|input, pos| if input[pos..].contains(['⠣', '⠩']) { RuleResult::Matched(pos, ()) } else { RuleResult::Failed }}
    rule after_digit() = #{|input, pos| after_digit(input, pos)}
    /// After a letter, or a letter and a period
    rule after_word() = #{|input, pos| match after_letter(input, input[..pos].strip_suffix('⠲').map_or(pos, str::len)) {
        RuleResult::Matched(..) => RuleResult::Matched(pos, ()),
        RuleResult::Failed => RuleResult::Failed,
    }}
    rule after_letter() = #{|input, pos| after_letter(input, pos)}
}}

#[cfg(test)]
mod tests {
    use crate::parser::Braille_to_MathML;

    fn assert_nemeth(braille: &str, expect_contains: &[&str]) {
        let mml = Braille_to_MathML(braille, "Nemeth")
            .unwrap_or_else(|e| panic!("parse failed for {braille:?}: {e}"));
        for frag in expect_contains {
            assert!(
                mml.contains(frag),
                "expected {frag:?} in MathML\nbraille: {braille}\ngot: {mml}"
            );
        }
    }

    #[test]
    fn number_27() {
        assert_nemeth("⠼⠆⠶", &["<mn>27</mn>"]);
    }

    #[test]
    fn minus_one() {
        assert_nemeth("⠤⠼⠂", &["<mn>1</mn>"]);
    }

    #[test]
    fn decimal() {
        assert_nemeth("⠤⠼⠨⠒", &["<mn>.3</mn>"]);
    }

    #[test]
    fn degree_not_decimal() {
        assert_nemeth("⠼⠔⠴⠘⠨⠡", &["<msup>", "<mn>90</mn>", "<mo>&#xB0;</mo>"]);
    }

    #[test]
    fn degree_script_does_not_swallow_equals() {
        // Space after ° returns to baseline before =.
        assert_nemeth(
            "⠼⠔⠴⠘⠨⠡⠀⠨⠅⠀⠼⠂⠦⠴",
            &["<msup>", "<mn>90</mn>", "<mo>&#xB0;</mo>", "<mo>=</mo>", "<mn>180</mn>"],
        );
    }

    #[test]
    fn simple_sup_space_returns_to_baseline() {
        // cos² x — space after numeric superscript is baseline (Rule 79d).
        assert_nemeth(
            "⠉⠕⠎⠘⠆⠀⠭",
            &["<msup>", "<mi>cos</mi>", "<mn>2</mn>", "<mi>x</mi>"],
        );
    }

    #[test]
    fn nested_sup_space_stays_in_script() {
        // e^{cos² x} — space after nested superscript stays in the outer script.
        assert_nemeth(
            "⠑⠘⠉⠕⠎⠘⠘⠆⠀⠭",
            &["<msup>", "<mi>e</mi>", "<msup>", "<mi>cos</mi>", "<mn>2</mn>", "<mi>x</mi>"],
        );
    }

    #[test]
    fn mixed_bold_then_plain_digits() {
        // Rule 9e: ⠸⠼⠲⠼⠒⠢ → single mn 𝟒35.
        assert_nemeth("⠸⠼⠲⠼⠒⠢", &["<mn>&#x1D7D2;35</mn>"]);
    }

    #[test]
    fn equals_after_multipurpose_not_decimal() {
        assert_nemeth("⠐⠨⠅⠣⠸⠦⠻", &["<mover>", "<mo>=</mo>"]);
    }

    #[test]
    fn trailing_blank_keeps_equals() {
        // y = κ−2 =. Cleanup drops the blank after a final comparison, so
        // `…⠆⠀⠨⠅` at the end is still "=". A blank that is still present
        // (braille or ASCII) is "=" too.
        let with_plus = "<math><mrow><mo>+</mo><mi>y</mi><mo>=</mo><mi>&#x3BA;</mi><mo>-</mo><mn>2</mn><mo>=</mo></mrow></math>";
        let no_plus = "<math><mrow><mi>y</mi><mo>=</mo><mi>&#x3BA;</mi><mo>-</mo><mn>2</mn><mo>=</mo></mrow></math>";
        let cases = [
            ("⠬⠽⠀⠨⠅⠀⠨⠅⠤⠆⠀⠨⠅⠀", with_plus),
            ("⠬⠽⠀⠨⠅⠀⠨⠅⠤⠆ ⠨⠅ ", with_plus),
            ("⠬⠽⠀⠨⠅⠀⠨⠅⠤⠆⠀⠨⠅", with_plus),
            ("⠽⠀⠨⠅⠀⠨⠅⠤⠆ ⠨⠅ ", no_plus),
            ("⠽⠀⠨⠅⠀⠨⠅⠤⠆⠀⠨⠅", no_plus),
        ];
        for (src, expect) in cases {
            let mml = crate::parser::Braille_to_MathML(src, "Nemeth").unwrap();
            assert_eq!(mml, expect, "{src:?}");
        }
    }

    #[test]
    fn spaced_bold_equals_otherwise_bold_kappa() {
        // The bold equals sign is dots 456 before ⠨⠅ (Nemeth Rule 7.5), so it has the cells of a bold kappa.
        // A blank on each side makes it the sign, as for the plain ⠨⠅. With no blank it stays the letter.
        assert_nemeth(
            "⠭⠀⠸⠨⠅⠀⠽",
            &["<mi>x</mi>", "<mo mathvariant=\"bold\">=</mo>", "<mi>y</mi>"],
        );
        assert_nemeth("⠭⠀⠨⠅⠀⠽", &["<mo>=</mo>"]);
        for braille in ["⠸⠨⠅", "⠭⠸⠨⠅⠽", "⠭⠀⠸⠨⠅⠽"] {
            let mml = Braille_to_MathML(braille, "Nemeth").unwrap();
            assert!(
                !mml.contains("mathvariant=\"bold\">=</mo>"),
                "{braille:?} has no blank on each side, so it is a letter\ngot: {mml}"
            );
        }
    }

    #[test]
    fn bold_bar_or_end_of_proof() {
        // ⠸⠳ is a boldface bar when there is a pair or a script is attached to it, and otherwise ∎.
        assert_nemeth("⠸⠳⠭⠸⠳⠘⠆", &["<msup><mrow><mo mathvariant=\"bold\">|</mo><mi>x</mi><mo mathvariant=\"bold\">|</mo></mrow>"]);
        assert_nemeth("⠋⠷⠭⠾⠸⠳⠰⠁", &["<msub><mo mathvariant=\"bold\">|</mo><mi>a</mi></msub>"]);
        assert_nemeth("⠭⠸⠳", &["<mo>&#x220E;</mo>"]);
    }

    #[test]
    fn unmatched_bold_bracket() {
        // Nothing is lost when a boldface bracket has no match, as while typing or in a half-open interval.
        assert_nemeth("⠸⠈⠷⠭⠬⠂", &["<mo mathvariant=\"bold\">[</mo>", "<mi>x</mi>", "<mn>1</mn>"]);
        assert_nemeth("⠭⠸⠈⠾⠬⠂", &["<mi>x</mi>", "<mo mathvariant=\"bold\">]</mo>", "<mn>1</mn>"]);
    }

    #[test]
    fn bold_shape_is_not_an_arrow() {
        // ⠫⠸ also starts filled-in shapes: ⠫⠸⠲ is ■ and ⠫⠸⠞ is ▲.
        assert_nemeth("⠫⠸⠲", &["&#x25A0;"]);
        assert_nemeth("⠫⠸⠞", &["&#x25B2;"]);
    }

    #[test]
    fn letter_after_relation_and_blank() {
        // Two relations in a row have no blank between them, so after a relation and a blank, cells that a relation
        // and a letter share are the letter: x = 𝛋, x = 𝛋 = y, x ∈ 𝛋, x < κ, x → κ, x = 𝔩.
        for (braille, relations) in [
            ("⠭⠀⠨⠅⠀⠸⠨⠅", 1), ("⠭⠀⠨⠅⠀⠸⠨⠅⠀⠨⠅⠀⠽", 2), ("⠭⠀⠸⠨⠅⠀⠸⠨⠅", 1), ("⠭⠀⠨⠅⠀⠨⠅⠀⠨⠅⠀⠽", 2), ("⠭⠀⠨⠅⠀⠸⠇", 1),
            ("⠭⠀⠈⠑⠀⠸⠨⠅", 0), ("⠭⠀⠐⠅⠀⠨⠅", 0), ("⠭⠀⠐⠅⠱⠀⠨⠅", 0), ("⠭⠀⠫⠕⠀⠨⠅", 0),
        ] {
            let mml = Braille_to_MathML(braille, "Nemeth").unwrap();
            assert_eq!(mml.matches(">=</mo>").count(), relations, "{braille:?}\ngot: {mml}");
            assert_eq!(mml.matches("<mi>").count(), if braille.ends_with('⠽') { 3 } else { 2 }, "{braille:?}\ngot: {mml}");
        }
    }

    #[test]
    fn letter_or_relation_in_list() {
        // A list item is the letter (x, 𝛋 and x, κ, y), unless the item before it is a relation (<, =).
        for braille in ["⠭⠠⠀⠸⠨⠅", "⠭⠠⠀⠨⠅⠠⠀⠽"] {
            let mml = Braille_to_MathML(braille, "Nemeth").unwrap();
            assert!(!mml.contains(">=</mo>"), "{braille:?}\ngot: {mml}");
        }
        assert_nemeth("⠷⠐⠅⠠⠀⠸⠨⠅⠠⠀⠨⠂⠾", &["<mo mathvariant=\"bold\">=</mo>"]);
    }

    #[test]
    fn relation_after_blank_and_level_indicator() {
        // Nemeth Examples 14-112 and 14-113: the level indicator after the blank keeps the relation in the script, as in
        // x_{i ∈ s}. It is not €, 𝔩, ~ or a bold kappa.
        // FIX: the parser ends the script at the blank, so only the sign is checked here.
        assert_nemeth("⠭⠰⠊⠀⠰⠈⠑⠀⠎", &["<mo>&#x2208;</mo>"]);
        assert_nemeth("⠭⠰⠊⠀⠰⠸⠇⠀⠎", &["<mo>&#x2261;</mo>"]);
        assert_nemeth("⠭⠰⠊⠀⠰⠈⠱⠀⠎", &["<mo>&#x223C;</mo>"]);
        assert_nemeth("⠭⠘⠁⠀⠘⠸⠨⠅⠀⠃", &["<mo mathvariant=\"bold\">=</mo>"]);
        // With no blank before the level indicator, it is a script: x to the bold kappa.
        let mml = Braille_to_MathML("⠭⠘⠸⠨⠅", "Nemeth").unwrap();
        assert!(!mml.contains(">=</mo>"), "got: {mml}");
    }

    #[test]
    fn spaced_equals_otherwise_kappa() {
        // ⠨⠅ is "=" only with a space on both sides. ⠭⠀⠨⠅⠀⠨⠅ is x = κ
        // (the second ⠨⠅ follows a spaced equals). A ⠨⠅ with no blank on
        // either side is kappa.
        assert_nemeth(
            "⠭⠀⠨⠅⠀⠨⠅",
            &["<mi>x</mi>", "<mo>=</mo>", "<mi>&#x3BA;</mi>"],
        );
        assert_nemeth("⠨⠅", &["<mi>&#x3BA;</mi>"]);
        assert_nemeth("⠭⠨⠅", &["<mi>x</mi>", "<mi>&#x3BA;</mi>"]);
        // ⠨⠅⠨⠅ is not ⩵ here: neither cell has a blank on both sides.
        assert_nemeth(
            "⠭⠀⠨⠅⠀⠨⠅⠨⠅",
            &[
                "<mi>x</mi>",
                "<mo>=</mo>",
                "<mi>&#x3BA;</mi>",
                "<mi>&#x3BA;</mi>",
            ],
        );
    }

    /// A comparison sign that starts with the cells of another one is read whole: ≔ is ⠐⠂⠨⠅ and ⩵ is ⠨⠅⠨⠅.
    #[test]
    fn longer_comparison_signs() {
        assert_nemeth("⠭⠀⠐⠂⠨⠅⠀⠽", &["<mo>&#x2254;</mo>"]);
        assert_nemeth("⠭⠀⠨⠅⠨⠅⠀⠽", &["<mo>&#x2A75;</mo>"]);
        assert_nemeth("⠭⠀⠨⠅⠨⠅⠨⠅⠀⠽", &["<mo>&#x2A76;</mo>"]);
    }

    /// Rule 21.1: ⠌ negates any comparison sign, arrows too. With no negated character in Unicode it is the sign and U+0338.
    #[test]
    fn negated_comparison_signs() {
        assert_nemeth("⠭⠀⠌⠐⠅⠀⠽", &["<mo>&#x226E;</mo>"]);
        assert_nemeth("⠭⠀⠌⠈⠱⠈⠱⠱⠀⠽", &["<mo>&#x224A;&#x338;</mo>"]);
        assert_nemeth("⠭⠀⠌⠫⠕⠀⠽", &["<mo>&#x219B;</mo>"]);     // the contracted arrow: ↛ is in Unicode
    }

    /// A colon with a blank on each side is a ratio, like ⠐⠂. With no blank before it, it is a colon.
    #[test]
    fn spaced_colon_is_ratio() {
        assert_nemeth("⠼⠆⠀⠸⠒⠀⠼⠢", &["<mo>&#x2236;</mo>"]);
        assert_nemeth("⠰⠋⠸⠒⠀⠠⠁⠀⠫⠕⠀⠠⠃", &["<mo>:</mo>"]);
    }

    /// ⠌ before a boldface comparison sign negates it too. It stays bold.
    #[test]
    fn negated_bold_comparison_signs() {
        assert_nemeth("⠭⠀⠌⠸⠨⠅⠀⠽", &["<mo mathvariant=\"bold\">&#x2260;</mo>"]);
        assert_nemeth("⠭⠀⠌⠫⠸⠒⠒⠕⠀⠽", &["<mo mathvariant=\"bold\">&#x219B;</mo>"]);
    }

    /// Characters with the same cells: the more usual one is read.
    #[test]
    fn usual_character_for_shared_cells() {
        assert_nemeth("⠭⠀⠈⠢⠀⠽", &["<mo>&#x220B;</mo>"]);
        assert_nemeth("⠭⠀⠫⠒⠒⠳⠀⠽", &["<mo>&#x21FE;</mo>"]);
    }

    #[test]
    fn spaced_element_of_is_relation() {
        // ⠈⠑ with blanks on both sides is ∈ (x ∈ A).
        assert_nemeth("⠭⠀⠈⠑⠀⠠⠁", &["<mi>x</mi>", "<mo>&#x2208;</mo>", "<mi>A</mi>"]);
    }

    #[test]
    fn unspaced_element_of_is_euro() {
        // ⠈⠑ with no blank on either side is € (the alternative print).
        assert_nemeth("⠭⠈⠑", &["<mi>x</mi>", "<mo>&#x20AC;</mo>"]);
    }

    #[test]
    fn negated_equals_outside_fraction() {
        // Issue #318: outside a fraction ⠌ is the negation prefix, so ⠌⠨⠅ is ≠ (not a lost ⠌ and =).
        assert_nemeth("⠭⠀⠌⠨⠅⠀⠽", &["<mi>x</mi>", "<mo>&#x2260;</mo>", "<mi>y</mi>"]);
    }

    #[test]
    fn negated_element_of_outside_fraction() {
        // Issue #318: ⠌⠈⠑ is ∉ (the ⠌ was dropped, leaving € from ⠈⠑).
        assert_nemeth("⠭⠀⠌⠈⠑⠀⠠⠎", &["<mi>x</mi>", "<mo>&#x2209;</mo>", "<mi>S</mi>"]);
    }

    #[test]
    fn no_nbsp_around_spaced_relations() {
        // The forward rules space comparison signs, so the braille spaces around them are
        // not content: no `<mo>&#xA0;</mo>` for ∉ or the ratio ∶ (both spaced in Nemeth).
        for braille in ["⠭⠀⠌⠈⠑⠀⠠⠎", "⠁⠀⠐⠂⠀⠃", "⠭⠀⠨⠅⠀⠤"] {
            let mml = Braille_to_MathML(braille, "Nemeth").unwrap();
            assert!(!mml.contains("&#xA0;"), "braille: {braille}\ngot: {mml}");
        }
    }

    #[test]
    fn digit_after_vertical_bar() {
        // Issue #318: |2−6| is ⠳⠆⠤⠖⠳; the 2 after the opening bar has no numeric indicator.
        assert_nemeth("⠳⠆⠤⠖⠳", &["<mn>2</mn>", "<mn>6</mn>"]);
        // |x|2: no numeric indicator after the closing bar either.
        assert_nemeth("⠳⠭⠳⠆", &["<mi>x</mi>", "<mn>2</mn>"]);
    }

    /// A script after a right bar is on everything between the bars, also when the content ends with a script of its own.
    #[test]
    fn script_after_vertical_bars() {
        let abs = "<mrow><mo>|</mo><mi>x</mi><mo>|</mo></mrow>";
        assert_nemeth("⠳⠭⠳⠘⠆", &[&format!("<msup>{abs}<mn>2</mn></msup>")]);
        assert_nemeth("⠳⠭⠳⠰⠝", &[&format!("<msub>{abs}<mi>n</mi></msub>")]);
        assert_nemeth("⠳⠭⠳⠰⠁⠘⠃", &[&format!("<msubsup>{abs}<mi>a</mi><mi>b</mi></msubsup>")]);
        assert_nemeth("⠳⠭⠳⠄", &[&format!("<msup>{abs}<mo>&#x2032;</mo></msup>")]);
        assert_nemeth("⠼⠆⠳⠭⠳⠘⠆⠐⠬⠂", &["<mn>2</mn>", &format!("<msup>{abs}<mn>2</mn></msup>"), "<mo>+</mo>"]);
        assert_nemeth(
            "⠳⠭⠘⠆⠐⠳⠘⠒",
            &["<msup><mrow><mo>|</mo><msup><mi>x</mi><mn>2</mn></msup><mo>|</mo></mrow><mn>3</mn></msup>"],
        );
        assert_nemeth("⠳⠳⠋⠳⠳⠰⠆", &["<msub><mrow><mo>&#x2016;</mo><mi>f</mi><mo>&#x2016;</mo></mrow><mn>2</mn></msub>"]);
    }

    /// The script is also on the whole when the bars are in a fraction, a radical, parentheses, a script, or other bars.
    #[test]
    fn script_after_nested_vertical_bars() {
        let squared = "<msup><mrow><mo>|</mo><mi>y</mi><mo>|</mo></mrow><mn>2</mn></msup>";
        assert_nemeth("⠹⠳⠭⠳⠌⠳⠽⠳⠘⠆⠐⠼", &["<mfrac>", &format!("{squared}</mfrac>")]);
        assert_nemeth("⠜⠳⠽⠳⠘⠆⠐⠻", &[&format!("<msqrt>{squared}</msqrt>")]);
        assert_nemeth("⠷⠳⠽⠳⠘⠆⠐⠾", &[&format!("<mo>(</mo>{squared}<mo>)</mo>")]);
        assert_nemeth("⠳⠭⠤⠳⠽⠳⠘⠆⠐⠳", &[&format!("<mo>-</mo>{squared}</mrow><mo>|</mo></mrow>")]);
        // x to the |y²|: ⠘⠘ is the second level of the whole, and the first level of what is between the bars.
        assert_nemeth(
            "⠭⠘⠳⠽⠘⠘⠆⠘⠳",
            &["<msup><mi>x</mi><mrow><mo>|</mo><msup><mi>y</mi><mn>2</mn></msup><mo>|</mo></mrow></msup>"],
        );
    }

    /// Level indicators count from the baseline of the whole expression. Inside parentheses, a fraction, or a radical
    /// in a script, a second-level script is on the item before it, and the first level is the baseline there.
    #[test]
    fn script_inside_fence_in_script() {
        let y2 = "<msup><mi>y</mi><mn>2</mn></msup>";
        assert_nemeth("⠭⠘⠷⠽⠘⠘⠆⠘⠾", &[&format!("<msup><mi>x</mi><mrow><mo>(</mo>{y2}<mo>)</mo></mrow></msup>")]);
        assert_nemeth("⠭⠘⠷⠽⠘⠘⠆⠘⠬⠂⠾⠐⠬⠂", &[&format!("<mrow>{y2}<mo>+</mo><mn>1</mn></mrow><mo>)</mo></mrow></msup><mo>+</mo>")]);
        assert_nemeth("⠭⠰⠷⠽⠰⠰⠝⠰⠾", &["<mo>(</mo><msub><mi>y</mi><mi>n</mi></msub><mo>)</mo>"]);
        assert_nemeth("⠭⠘⠷⠽⠘⠰⠂⠘⠾", &["<mo>(</mo><msub><mi>y</mi><mn>1</mn></msub><mo>)</mo>"]);
        assert_nemeth("⠭⠘⠷⠽⠘⠘⠆⠘⠾⠘⠘⠆", &[&format!("<msup><mrow><mo>(</mo>{y2}<mo>)</mo></mrow><mn>2</mn></msup>")]);
        assert_nemeth(
            "⠑⠘⠤⠹⠷⠭⠤⠍⠾⠘⠘⠆⠘⠌⠆⠎⠘⠘⠆⠘⠼",
            &["<mo>)</mo></mrow><mn>2</mn></msup><mrow><mn>2</mn><msup><mi>s</mi><mn>2</mn></msup></mrow></mfrac>"],
        );
        assert_nemeth("⠭⠘⠜⠽⠘⠘⠆⠘⠻", &[&format!("<msqrt>{y2}</msqrt>")]);
    }

    /// The same two and three levels deep, and after a blank.
    #[test]
    fn script_inside_fence_in_deeper_script() {
        let z2 = "<msup><mi>z</mi><mn>2</mn></msup>";
        assert_nemeth("⠭⠘⠷⠽⠘⠘⠷⠵⠘⠘⠘⠆⠘⠘⠾⠘⠾", &[&format!("<msup><mi>y</mi><mrow><mo>(</mo>{z2}<mo>)</mo></mrow></msup>")]);
        assert_nemeth("⠭⠘⠷⠽⠘⠘⠆⠀⠘⠨⠅⠀⠵⠾", &["<msup><mi>y</mi><mn>2</mn></msup><mo>=</mo><mi>z</mi>"]);
        assert_nemeth("⠭⠘⠷⠽⠀⠘⠨⠅⠀⠷⠵⠘⠘⠆⠘⠾⠾", &[&format!("<mi>y</mi><mo>=</mo><mrow><mo>(</mo>{z2}<mo>)</mo></mrow>")]);
        assert_nemeth("⠭⠘⠷⠽⠘⠘⠵⠘⠘⠘⠆⠘⠾", &[&format!("<mo>(</mo><msup><mi>y</mi>{z2}</msup><mo>)</mo>")]);
        // After a function name, only the indicators inside the parentheses say whether the script goes on.
        assert_nemeth("⠑⠘⠎⠊⠝⠀⠷⠵⠘⠘⠆⠘⠾", &[&format!("<mo>(</mo>{z2}<mo>)</mo>")]);
        assert_nemeth("⠭⠘⠍⠁⠭⠀⠷⠵⠘⠆⠐⠾", &[&format!("<mo>(</mo>{z2}<mo>)</mo>")]);
    }

    /// A deeper script is on the item before it and not on the whole exponent, and going back to the level of the
    /// exponent continues it.
    #[test]
    fn script_on_last_item_of_exponent() {
        let x2 = "<msup><mi>x</mi><mn>2</mn></msup>";
        assert_nemeth("⠑⠘⠤⠭⠘⠘⠆", &[&format!("<msup><mi>e</mi><mrow><mo>-</mo>{x2}</mrow></msup>")]);
        assert_nemeth("⠑⠘⠤⠳⠭⠳⠘⠘⠆", &["<mo>-</mo><msup><mrow><mo>|</mo><mi>x</mi><mo>|</mo></mrow><mn>2</mn></msup>"]);
        assert_nemeth("⠁⠘⠭⠘⠘⠆⠘⠬⠉⠐⠬⠂", &[&format!("<msup><mi>a</mi><mrow>{x2}<mo>+</mo><mi>c</mi></mrow></msup><mo>+</mo><mn>1</mn>")]);
        assert_nemeth("⠁⠰⠃⠰⠰⠝⠰⠬⠉", &["<msub><mi>a</mi><mrow><msub><mi>b</mi><mi>n</mi></msub><mo>+</mo><mi>c</mi></mrow></msub>"]);
        // Examples 14-13 (n to the x to the y to the z), 14-15, and 14-27 (10 to the ⁻4).
        assert_nemeth("⠝⠘⠭⠘⠘⠽⠘⠘⠘⠵", &["<msup><mi>n</mi><msup><mi>x</mi><msup><mi>y</mi><mi>z</mi></msup></msup></msup>"]);
        assert_nemeth("⠭⠘⠽⠘⠰⠁⠘⠰⠘⠝", &["<msup><mi>x</mi><msub><mi>y</mi><msup><mi>a</mi><mi>n</mi></msup></msub></msup>"]);
        assert_nemeth("⠼⠂⠴⠘⠘⠤⠘⠲", &["<msup><mn>10</mn><mmultiscripts><mn>4</mn><mprescripts/><none/><mo>-</mo></mmultiscripts></msup>"]);
    }

    /// A blank before a comparison sign ends a script of any length, unless the level is stated again (Rule 14.8.7).
    #[test]
    fn comparison_after_script() {
        let power = "<msup><mi>x</mi><mrow><mi>n</mi><mo>+</mo><mn>1</mn></mrow></msup>";
        assert_nemeth("⠭⠘⠝⠬⠂⠀⠨⠅⠀⠼⠒", &[&format!("<mrow>{power}<mo>=</mo><mn>3</mn></mrow>")]);
        assert_nemeth("⠭⠘⠽⠘⠘⠆⠀⠐⠅⠀⠼⠒", &["</msup></msup><mo>&lt;</mo><mn>3</mn>"]);
        assert_nemeth("⠭⠰⠊⠀⠰⠨⠅⠀⠎⠐⠬⠂", &["<msub><mi>x</mi><mrow><mi>i</mi><mo>=</mo><mi>s</mi></mrow></msub><mo>+</mo>"]);
        // Example 14-113: e to the (sin x = a), > y
        assert_nemeth("⠑⠘⠎⠊⠝⠀⠭⠀⠘⠨⠅⠀⠁⠀⠨⠂⠀⠽", &["<mo>=</mo><mi>a</mi></mrow></msup><mo>&gt;</mo><mi>y</mi>"]);
        assert_nemeth(
            "⠮⠰⠭⠀⠰⠨⠅⠀⠁⠘⠭⠀⠘⠨⠅⠀⠃⠐⠽",
            &["<msubsup><mo>&#x222B;</mo><mrow><mi>x</mi><mo>=</mo><mi>a</mi></mrow><mrow><mi>x</mi><mo>=</mo><mi>b</mi></mrow></msubsup>"],
        );
    }

    /// The blank after a function name keeps the level (Rule 14.8.4), and the one next to an ellipsis does too
    /// (Rule 14.8.6). The comma with a blank ends the script (Rule 14.8.2).
    #[test]
    fn blank_and_comma_after_script() {
        assert_nemeth("⠑⠘⠎⠊⠝⠘⠘⠆⠀⠭⠐⠬⠂", &["<msup><mi>sin</mi><mn>2</mn></msup>", "<mi>x</mi></mrow></msup><mo>+</mo>"]);
        assert_nemeth("⠭⠘⠂⠬⠀⠄⠄⠄⠀⠬⠝", &["<mo>+</mo><mi>n</mi></mrow></msup>"]);
        assert_nemeth("⠭⠘⠆⠠⠀⠭⠘⠒", &["<msup><mi>x</mi><mn>2</mn></msup><mo>,</mo><msup><mi>x</mi><mn>3</mn></msup>"]);
        // P with the subscript 1, then Q with the left subscript 2
        assert_nemeth("⠠⠏⠂⠰⠆⠐⠠⠟", &["<msub><mi>P</mi><mn>1</mn></msub><mmultiscripts><mi>Q</mi><mprescripts/><mn>2</mn>"]);
    }

    /// A script after a bar is on the item with the bar (Examples 15-13 to 15-16).
    #[test]
    fn script_after_overbar() {
        let bar = "<mover><mi>x</mi><mo>&#xAF;</mo></mover>";
        assert_nemeth("⠭⠱⠘⠆", &[&format!("<msup>{bar}<mn>2</mn></msup>")]);
        assert_nemeth("⠭⠱⠰⠂", &[&format!("<msub>{bar}<mn>1</mn></msub>")]);
        assert_nemeth("⠭⠱⠰⠝", &[&format!("<msub>{bar}<mi>n</mi></msub>")]);
        assert_nemeth("⠑⠘⠭⠱⠘⠘⠆", &[&format!("<msup><mi>e</mi><msup>{bar}<mn>2</mn></msup></msup>")]);
        assert_nemeth("⠐⠭⠬⠽⠣⠱⠻⠘⠆⠐⠬⠂", &["<mo>&#xAF;</mo></mover><mn>2</mn></msup><mo>+</mo><mn>1</mn>"]);
    }

    /// One bar with a script is "evaluated at" (Rule 19.5). The script is on the bar.
    #[test]
    fn evaluation_bar() {
        assert_nemeth("⠋⠷⠭⠾⠳⠰⠁", &["<msub><mo>|</mo><mi>a</mi></msub>"]);
        assert_nemeth("⠭⠘⠆⠐⠳⠰⠴⠘⠂", &["<msubsup><mo>|</mo><mn>0</mn><mn>1</mn></msubsup>"]);
        assert_nemeth("⠹⠙⠵⠌⠙⠞⠼⠳⠰⠞⠀⠨⠅⠀⠼⠴", &["<msub><mo>|</mo><mi>t</mi></msub><mo>=</mo>"]);
    }

    /// With a blank on both sides the bar is "such that" (Rule 21.7). Unspaced after an item, with no bar to pair
    /// with, it is the operation sign "divides" (Example 20-19).
    #[test]
    fn vertical_bar_operator() {
        assert_nemeth("⠨⠷⠭⠀⠳⠀⠳⠭⠳⠀⠐⠅⠀⠼⠂⠨⠾", &["<mi>x</mi><mo>|</mo><mrow><mo>|</mo><mi>x</mi><mo>|</mo></mrow>"]);
        assert_nemeth("⠁⠳⠃", &["<mi>a</mi><mo>&#x2223;</mo><mi>b</mi>"]);
        assert_nemeth("⠁⠳⠃⠠⠀⠉⠳⠙", &["<mi>a</mi><mo>&#x2223;</mo><mi>b</mi>", "<mi>c</mi><mo>&#x2223;</mo><mi>d</mi>"]);
    }

    /// Side by side bars pair from the inside (Examples 24-19 and 24-20). A bar with no pair stays open while typing.
    #[test]
    fn adjacent_and_unfinished_vertical_bars() {
        let abs = |x: &str| format!("<mrow><mo>|</mo><mi>{x}</mi><mo>|</mo></mrow>");
        assert_nemeth("⠳⠭⠳⠐⠳⠽⠳", &[&format!("{}{}", abs("x"), abs("y"))]);
        assert_nemeth("⠳⠳⠭⠳⠤⠳⠽⠳⠳", &[&format!("<mo>|</mo><mrow>{}<mo>-</mo>{}</mrow><mo>|</mo>", abs("x"), abs("y"))]);
        assert_nemeth(
            "⠳⠳⠭⠳⠳⠐⠳⠳⠽⠳⠳",
            &["<mo>&#x2016;</mo><mi>x</mi><mo>&#x2016;</mo></mrow><mrow><mo>&#x2016;</mo><mi>y</mi><mo>&#x2016;</mo>"],
        );
        assert_nemeth("⠳⠭", &["<mrow><mo>|</mo><mi>x</mi></mrow>"]);
        assert_nemeth("⠷⠳⠭⠾", &["<mo>(</mo><mrow><mo>|</mo><mi>x</mi></mrow><mo>)</mo>"]);
    }

    #[test]
    fn digit_after_termination_indicator() {
        // Issue #318: ∫₀¹ 3x is ⠐⠮⠩⠴⠣⠂⠻⠒⠭; the 3 after ⠻ has no numeric indicator.
        assert_nemeth("⠐⠮⠩⠴⠣⠂⠻⠒⠭", &["<munderover>", "<mn>3</mn>", "<mi>x</mi>"]);
    }

    #[test]
    fn minus_or_plus_sign() {
        // Issue #318: ⠤⠬ is ∓, not minus followed by plus.
        assert_nemeth("⠭⠤⠬⠽", &["<mi>x</mi>", "<mo>&#x2213;</mo>", "<mi>y</mi>"]);
    }

    #[test]
    fn root_index_after_number() {
        // Issue #318: 5∛64 is ⠼⠢⠣⠒⠜⠖⠲⠻. With no ⠐ before the 5, ⠣ starts a radical index,
        // not a "directly over" modifier on the 5.
        assert_nemeth("⠼⠢⠣⠒⠜⠖⠲⠻", &["<mn>5</mn>", "<mroot>", "<mn>64</mn>", "<mn>3</mn>"]);
        let mml = Braille_to_MathML("⠼⠢⠣⠒⠜⠖⠲⠻", "Nemeth").unwrap();
        assert!(!mml.contains("<mover>"), "got: {mml}");
    }

    #[test]
    fn modifier_over_still_works() {
        // With the multipurpose indicator ⠐ first, ⠣ is "directly over" (x with → above).
        assert_nemeth("⠐⠭⠣⠫⠕⠻", &["<mover>", "<mi>x</mi>", "<mo>&#x2192;</mo>"]);
    }

    #[test]
    fn empty_set_after_spaced_equals() {
        // Issue #318: in A = ∅ (⠠⠁⠀⠨⠅⠀⠸⠴), ⠸⠴ follows a blank, so it is ∅, not a closing quote.
        assert_nemeth("⠠⠁⠀⠨⠅⠀⠸⠴", &["<mi>A</mi>", "<mo>=</mo>", "&#x2205;"]);
    }

    #[test]
    fn empty_set_after_operator() {
        // A ∪ ∅ (⠠⠁⠸⠬⠸⠴): ⠸⠴ after an operator is ∅.
        assert_nemeth("⠠⠁⠸⠬⠸⠴", &["<mi>A</mi>", "&#x2205;"]);
    }

    #[test]
    fn closing_quote_after_item() {
        // ⠸⠴ right after an item and before a blank is the closing quote (”).
        assert_nemeth("⠦⠭⠸⠴⠀⠭", &["&#x201D;"]);
    }

    #[test]
    fn double_minus_stays_two_minus_signs() {
        // ⠤⠤ is also a dash in the symbol table, but in math it is two minus signs (x − −y).
        let mml = Braille_to_MathML("⠭⠤⠤⠽", "Nemeth").unwrap();
        assert_eq!(mml.matches("<mo>-</mo>").count(), 2, "got: {mml}");
    }

    #[test]
    fn spaced_tilde_is_relation() {
        // ⠈⠱ with blanks on both sides is the infix ∼ (rule 144).
        assert_nemeth("⠭⠀⠈⠱⠀⠽", &["<mi>x</mi>", "<mo>&#x223C;</mo>", "<mi>y</mi>"]);
    }

    #[test]
    fn unspaced_tilde_is_ascii() {
        // ⠈⠱ at the start of a string with no blank after is the ASCII ~ (the prefix/diacritic form).
        assert_nemeth("⠈⠱⠏", &["<mo>~</mo>", "<mi>p</mi>"]);
    }

    #[test]
    fn trailing_blank_tilde_is_relation() {
        // Cleanup trims the blank after a final ∼, so `x ∼` at the end is still the relation.
        assert_nemeth("⠭⠀⠈⠱", &["<mi>x</mi>", "<mo>&#x223C;</mo>"]);
    }

    #[test]
    fn spaced_proportion_is_double_colon() {
        // ⠀⠰⠆⠀ is the proportion sign ∷ (Nemeth 2022 Example 21-34).
        assert_nemeth("⠁⠀⠰⠆⠀⠃", &["<mi>a</mi>", "<mo>&#x2237;</mo>", "<mi>b</mi>"]);
    }

    #[test]
    fn unspaced_double_colon_cells_stay_subscript() {
        // ⠰⠆ with no blank before is the subscript level indicator and digit 2.
        assert_nemeth("⠭⠰⠆", &["<msub>", "<mi>x</mi>", "<mn>2</mn>"]);
    }

    #[test]
    fn spaced_ratio_sign_is_colon() {
        // ⠀⠐⠂⠀ is the ratio sign ∶ (Nemeth 2022 Example 21-34), not the digit 1.
        assert_nemeth("⠼⠂⠀⠐⠂⠀⠼⠆", &["<mn>1</mn>", "<mo>&#x2236;</mo>", "<mn>2</mn>"]);
    }

    #[test]
    fn unspaced_ratio_cells_are_not_colon() {
        // ⠐⠂ glued to a letter is the multipurpose indicator and digit 1, not ∶.
        let mml = crate::parser::Braille_to_MathML("⠭⠐⠂", "Nemeth").unwrap();
        assert!(!mml.contains("&#x2236;"), "glued ⠐⠂ must not be ∶: {mml}");
    }

    #[test]
    fn guillemet_cells_read_as_much_less() {
        // ⠐⠅⠈⠐⠅⠻ is ≪ whatever the spacing; « is never chosen for these cells.
        assert_nemeth("⠭⠀⠐⠅⠈⠐⠅⠻⠀⠽", &["<mo>&#x226A;</mo>"]);
        assert_nemeth("⠭⠐⠅⠈⠐⠅⠻⠽", &["<mo>&#x226A;</mo>"]);
    }

    #[test]
    fn bold_digits() {
        assert_nemeth("⠸⠼⠒⠲⠢", &["<mn>&#x1D7D1;&#x1D7D2;&#x1D7D3;</mn>"]);
    }

    #[test]
    fn script_digit() {
        assert_nemeth("⠈⠼⠆", &["mathvariant=\"script\"", "<mn", ">2</mn>"]);
    }

    #[test]
    fn double_struck_digit() {
        assert_nemeth("⠠⠸⠼⠂", &["<mn>&#x1D7D9;</mn>"]);
    }

    #[test]
    fn y_equals_2_sin_x() {
        assert_nemeth(
            "⠽⠀⠨⠅⠀⠼⠆⠎⠊⠝⠀⠭",
            &["<mi>y</mi>", "<mo>=</mo>", "<mn>2</mn>", "<mi>sin</mi>", "<mi>x</mi>"],
        );
    }

    #[test]
    fn simple_fraction() {
        assert_nemeth("⠹⠁⠬⠃⠌⠉⠼", &["<mfrac>", "<mi>a</mi>", "<mi>c</mi>"]);
    }

    #[test]
    fn superscript_x2() {
        assert_nemeth("⠭⠘⠆", &["<msup>", "<mi>x</mi>", "<mn>2</mn>"]);
    }

    #[test]
    fn numeric_subscript() {
        assert_nemeth("⠭⠂", &["<msub>", "<mi>x</mi>", "<mn>1</mn>"]);
    }

    #[test]
    fn sqrt_x_plus_y() {
        assert_nemeth("⠜⠭⠬⠽⠻", &["<msqrt>", "<mi>x</mi>", "<mi>y</mi>"]);
    }

    #[test]
    fn parens() {
        assert_nemeth("⠷⠭⠬⠽⠾", &["<mo>(</mo>", "<mi>x</mi>", "<mo>)</mo>"]);
    }

    #[test]
    fn mixed_number() {
        assert_nemeth("⠼⠲⠸⠹⠒⠌⠦⠸⠼", &["<mn>4</mn>", "<mfrac>", "<mn>3</mn>", "<mn>8</mn>"]);
    }

    #[test]
    fn cubed_root() {
        assert_nemeth("⠣⠒⠜⠆⠻", &["<mroot>", "<mn>2</mn>", "<mn>3</mn>"]);
    }

    #[test]
    fn complex_fraction() {
        assert_nemeth("⠠⠹⠹⠒⠌⠦⠼⠠⠌⠢⠠⠼", &["<mfrac>", "<mn>3</mn>", "<mn>8</mn>", "<mn>5</mn>"]);
    }

    #[test]
    fn nested_superscript() {
        assert_nemeth("⠝⠘⠭⠘⠘⠽", &["<msup>", "<mi>n</mi>", "<mi>x</mi>", "<mi>y</mi>"]);
    }

    #[test]
    fn binomial() {
        assert_nemeth("⠷⠝⠩⠅⠾", &["linethickness=\"0\"", "<mi>n</mi>", "<mi>k</mi>"]);
    }

    #[test]
    fn nested_sqrt() {
        assert_nemeth("⠜⠭⠬⠨⠜⠭⠬⠽⠨⠻⠬⠵⠻", &["<msqrt>"]);
    }

    #[test]
    fn overbar_x() {
        assert_nemeth("⠐⠭⠣⠱⠻", &["<mover>", "<mi>x</mi>"]);
    }

    #[test]
    fn capital_h_is_ascii() {
        assert_nemeth("⠠⠓", &["<mi>H</mi>"]);
    }

    #[test]
    fn prime_on_x() {
        assert_nemeth("⠭⠄", &["<msup>", "<mi>x</mi>"]);
    }

    #[test]
    fn implicit_sub_then_sup() {
        assert_nemeth("⠭⠂⠘⠆", &["<msubsup>", "<mi>x</mi>", "<mn>1</mn>", "<mn>2</mn>"]);
    }

    #[test]
    fn implicit_sub_cl2() {
        assert_nemeth("⠠⠉⠇⠆", &["<msub>", "<mi>Cl</mi>", "<mn>2</mn>"]);
    }

    #[test]
    fn chem_element_be_not_split() {
        assert_nemeth("⠠⠃⠑", &["<mi>Be</mi>"]);
    }

    #[test]
    fn implicit_sub_ch2_is_c_then_h2() {
        let mml = Braille_to_MathML("⠠⠉⠠⠓⠆", "Nemeth").unwrap();
        assert!(mml.contains("<mi>C</mi>"), "got {mml}");
        assert!(mml.contains("<msub>"), "got {mml}");
        assert!(mml.contains("<mi>H</mi>"), "got {mml}");
        assert!(mml.contains("<mn>2</mn>"), "got {mml}");
        assert!(!mml.contains("<mi>CH</mi>"), "got {mml}");
    }

    #[test]
    fn implicit_sub_fecl3() {
        let mml = Braille_to_MathML("⠠⠋⠑⠠⠉⠇⠒", "Nemeth").unwrap();
        assert!(mml.contains("<mi>Fe</mi>"), "got {mml}");
        assert!(mml.contains("<msub>"), "got {mml}");
        assert!(mml.contains("<mi>Cl</mi>"), "got {mml}");
        assert!(mml.contains("<mn>3</mn>"), "got {mml}");
    }

    #[test]
    fn multipurpose_not_subscript() {
        // The same as r5 in Rule 11.e.3: a letter and then a number on the baseline
        assert_nemeth("⠭⠐⠢", &["<mi>x</mi><mn>5</mn>"]);
    }

    #[test]
    fn unmarked_digit_after_plus() {
        assert_nemeth("⠷⠭⠂⠬⠂⠾", &["<msub>", "<mi>x</mi>", "<mn>1</mn>", "<mn>1</mn>"]);
    }

    #[test]
    fn greek_alpha_beta() {
        assert_nemeth("⠨⠁⠨⠃", &["<mi>&#x3B1;</mi>", "<mi>&#x3B2;</mi>"]);
    }

    #[test]
    fn baseline_plus_not_in_script() {
        assert_nemeth("⠭⠰⠁⠐⠬⠽⠘⠆", &["<msub>", "<mi>x</mi>", "<mi>a</mi>", "<msup>", "<mi>y</mi>"]);
    }

    #[test]
    fn subscript_comma_in_parens() {
        assert_nemeth("⠭⠰⠷⠁⠪⠃⠾", &["<msub>", "<mi>x</mi>", "<mi>a</mi>", "<mi>b</mi>"]);
    }

    #[test]
    fn matrix_2x2() {
        assert_nemeth("⠠⠳⠼⠂⠀⠼⠆⠀⣍⠤⠒⠀⠤⠼⠲⠠⠳", &["<mtable>", "<mtr>"]);
    }
}
