//! UEB technical material → MathML parser (ICEB Guidelines for Technical Material, "GTM", and the Rules of UEB, "RUEB").
//!
//! # How it works
//!
//! The input is read in two steps.
//!
//! 1. [`BrailleCells::new`] finds the indicators for a word or a passage (`⠰⠰`, `⠠⠠⠠`, `⠘⠂`, …) and their terminators,
//!    takes them out, and remembers which modes (grade 1, capitals, typeforms) are in effect at each of the cells that
//!    are left. This can't be done by the grammar, because a passage indicator changes the meaning of cells far after it,
//!    across constructs that the grammar reads separately.
//! 2. What is left is read by a PEG (parsing expression grammar), built by the `peg` crate. A PEG has no separate lexer
//!    and no ambiguity: each rule lists its choices, they are tried in order, and the first one that matches is used.
//!    A later choice is tried only if the earlier ones fail. So the order of the choices is part of the meaning.
//!
//! # The rules, from the top down
//!
//! - `math` is a table (GTM 15) or a `line`. A `line` is `part`s.
//! - A `part` is, in this order: words, a binomial, an item, a sign, a marked table, a blank, or stray cells.
//! - An `item` is left scripts, a `base`, and its scripts and modifiers (GTM 7 and 12).
//! - A `base` is a construct with a start and an end, a number, letters, an omission, a sign, or a bar.
//! - A `construct` is, in this order: a fraction, a radical, a grouping, a matrix, a fence, bars, angle brackets,
//!   a character written as its hex code, or a shape.
//!
//! Indicators for one symbol are part of the grammar ([`Marks`]): the grade 1 indicator, a capital, a typeform.
//! [`Ctx`] is what a rule has to know about where it is: which construct is nearest (some cells close it), and, for
//! unfinished input, the bits of the constructs that are open around it. [`BrailleCells::mode`] gives the modes at a place.
//!
//! # What is hard
//!
//! - **Letters.** [`BrailleCells::names`] reads a run of letters in Rust. It decides whether they are variables, a function name,
//!   a unit, or a word, and it reads grade 2 contractions. Whether `⠷` is "of" or the start of a fraction, and whether
//!   `⠔` is "in" or a superscript, depends on grade 1 being in effect.
//! - **Grade 1.** Many signs need grade 1 to mean what they mean in math. The grammar asks [`BrailleCells::mode`] and looks for
//!   the `⠰` before them.
//! - **Exponential time.** `construct` and `script_group` remember what they found at each position and `Ctx`. Without
//!   that, each construct with something missing would double the time for each level it is in. The input is a
//!   [`Limited`]. It stops a parse that takes too many steps, in case a rule was missed.
//!
//! # Steps outside the grammar
//!
//! - `parse` first changes any whitespace to the blank cell, then makes the [`BrailleCells`].
//! - The input is read up to three times: as correct braille (`math`), as braille that someone is still typing
//!   (`c.unfinished`, where the end of the input can stand for anything that is missing), and as braille with something
//!   wrong in it (`c.recover` and `unfinished_math`, which keep the cells that can't be read as text). See
//!   "Unfinished or wrong input" in the grammar.
//! - The step limit is shared by the three readings. When it is reached, the input comes back as text.
//!
//! Signs come from [`crate::parser::ueb_symbols`]. See `architecture.md`.

#![allow(clippy::needless_return)]

use super::limit::{read_three_ways, Limited, Memo};
use super::symbols::{braille_cell_to_latin, hex_character};
use super::ueb_symbols::{assigned_shape, ensure_ueb_symbols_loaded, greek_letter, match_ueb_symbol, needs_grade1, style_letter, style_number, typeform_prefixes, Typeform};
use super::Expr;
use super::expr::{bx, check, fenced, ident, op, text};
use crate::definitions::{are_variables, is_arrow, is_function_name, is_large_operator, is_likely_word, is_trig_function_name, is_unit, is_vowel};
use crate::errors::Result;
use peg::RuleResult;
use std::rc::Rc;

/// Parse `braille`. Each reading accepts more than the one before, and the last one accepts anything.
pub(super) fn parse(braille: &str) -> Result<Expr> {
    ensure_ueb_symbols_loaded()?;
    super::symbols::ensure_definitions_loaded()?;
    let braille: String = braille.chars().map(|c| if c.is_whitespace() { '⠀' } else { c }).collect();
    let braille_cells = BrailleCells::new(&braille);
    let c = Ctx { near: Near::Line, unfinished: false, recover: false, open: 0 };
    let cells = Limited::new(braille_cells.cells.clone());
    return read_three_ways(&cells, &braille,
        // With `unfinished`, someone may still be typing: the end of the input can be in place of anything that is missing.
        |unfinished| ueb::math(&cells, &braille_cells, Ctx { unfinished, ..c }).ok().flatten(),
        // Something is wrong before the end. Keep the cells that can't be read, and go on in the same construct.
        || ueb::unfinished_math(&cells, &braille_cells, Ctx { unfinished: true, recover: true, ..c }));
}

// ---------- Where a rule is

/// The innermost construct around a place, if some cells have a different meaning in it
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Near {
    /// Any other place
    Line,
    /// Between a pair of bars, where the next `⠸⠳` is usually the right one
    Bars,
    /// In a radical, where `⠬` is the end of it and not an omission
    Radical,
    /// In angle brackets, where `⠈⠜` is the right one and not `>`
    Angle,
    /// In a matrix, where blanks are between the entries
    Matrix,
}

/// What a rule has to know about where it is.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Ctx { near: Near, unfinished: bool, recover: bool, open: u16 }
impl Ctx {
    /// Inside another construct. `what` are the bits for the cells that can close or divide it. Only reading that isn't strict needs them.
    fn inside(self, near: Near, what: u16) -> Ctx { return Ctx { near, open: if self.unfinished { self.open | what } else { 0 }, ..self }; }
    /// Is one of these closers open?
    fn has(self, what: u16) -> bool { return self.open & what != 0; }
}

// The bits of `Ctx::open`: what can close or divide the constructs around a place
const LINE: u16 = 1;
const FRACTION: u16 = 2;
const RADICAL: u16 = 4;
const GROUP: u16 = 8;
const BARS: u16 = 16;
const ANGLE: u16 = 32;
const MATRIX: u16 = 64;
const PAREN: u16 = 128;
const BRACKET: u16 = 256;
const BRACE: u16 = 512;

/// A pair of fences and its bit in `Ctx::open`
#[derive(PartialEq, Eq)]
struct Fence { open: &'static str, close: &'static str, bit: u16 }
static PARENS: Fence = Fence { open: "(", close: ")", bit: PAREN };
static BRACKETS: Fence = Fence { open: "[", close: "]", bit: BRACKET };
static BRACES: Fence = Fence { open: "{", close: "}", bit: BRACE };
static DETERMINANT: Fence = Fence { open: "|", close: "|", bit: BARS };

/// What most rules give: the parts of a row, which isn't a row yet so that rules can add to it
type Seq = Vec<Expr>;

/// Something after an item that belongs to it
#[derive(Clone)]
enum Script { Sup(Expr), Sub(Expr), Over(Expr), Under(Expr), Strike }


/// Put scripts and modifiers on `base` in the order they are written, because each one applies to the item before it.
/// A subscript with the superscript after it are one `msubsup` (GTM 7.7), and a modifier over and one under are one `munderover`.
fn with_scripts(base: Expr, scripts: Vec<Script>) -> Expr {
    return scripts.into_iter().fold(base, |base, script| match (base, script) {
        (Expr::Sub(b, sub), Script::Sup(sup)) => Expr::SubSup(b, sub, bx(sup)),
        // a script that is right after one in the same direction is on that script
        (Expr::Sup(b, sup), Script::Sup(e)) if *sup != op("′") => Expr::Sup(b, bx(Expr::Sup(sup, bx(e)))),
        (Expr::Sub(b, sub), Script::Sub(e)) => Expr::Sub(b, bx(Expr::Sub(sub, bx(e)))),
        (Expr::Over(b, over), Script::Under(under)) => Expr::UnderOver(b, bx(under), over),
        (Expr::Under(b, under), Script::Over(over)) => Expr::UnderOver(b, under, bx(over)),
        (b, Script::Sup(e)) => Expr::Sup(bx(b), bx(e)),
        (b, Script::Sub(e)) => Expr::Sub(bx(b), bx(e)),
        (b, Script::Over(e)) => Expr::Over(bx(big(b)), bx(e)),
        (b, Script::Under(e)) => Expr::Under(bx(big(b)), bx(e)),
        (b, Script::Strike) => Expr::Enclose { notation: "updiagonalstrike".into(), body: bx(b) },
    });
}

/// Put the scripts that are before `base` on it, together with the ones after it. There is a new pair for each script that
/// is in the same place as an earlier one.
fn with_left_scripts(scripts: Vec<Script>, base: Expr) -> Expr {
    let mut pre: Vec<(Option<Expr>, Option<Expr>)> = vec![];
    for script in scripts {
        match (script, pre.last_mut()) {
            (Script::Sup(e), Some((_, sup))) if sup.is_none() => *sup = Some(e),
            (Script::Sub(e), Some((sub, _))) if sub.is_none() => *sub = Some(e),
            (Script::Sub(e), _) => pre.push((Some(e), None)),
            (Script::Sup(e), _) => pre.push((None, Some(e))),
            _ => (),
        }
    }
    let (base, post) = match base {
        Expr::Sub(b, sub) => (b, vec![(Some(*sub), None)]),
        Expr::Sup(b, sup) => (b, vec![(None, Some(*sup))]),
        Expr::SubSup(b, sub, sup) => (b, vec![(Some(*sub), Some(*sup))]),
        base => (bx(base), vec![]),
    };
    return Expr::AllScripts { base, post, pre };
}

/// Π and ∏ have the same cells, and so do ∪ and ⋃. With limits it is the large operator.
fn big(e: Expr) -> Expr {
    return match e {
        Expr::Identifier(s) if s == "Π" => op("∏"),
        Expr::Operator(s) if s == "∪" => op("⋃"),
        Expr::Operator(s) if s == "∩" => op("⋂"),
        Expr::Operator(s) if s == "∨" => op("⋁"),
        Expr::Operator(s) if s == "∧" => op("⋀"),
        e => e,
    };
}

/// Is `s` a sign that stands for something, so that scripts after it are on it? After other signs they are left
/// scripts of the next item, such as the raised minus signs in ⁻2 + ⁻3 (GTM 7.8).
fn is_item_sign(s: &str) -> bool {
    return is_large_operator(s) || matches!(s, "∞" | "∅" | "|" | "∂" | "∇" | "\u{A0}" | "…" | "?");
}

/// The equals sign and what is after it are the second column of a row in a table without fences.
fn equation_columns(cells: Vec<Expr>) -> Vec<Expr> {
    if cells.len() < 3 || cells[1] != op("=") {
        return cells;
    }
    let mut cells = cells.into_iter();
    let left = cells.next().unwrap();
    return vec![left, Expr::row(cells.collect())];
}

/// A cell of a matrix. … and ⋯ are both ⠲⠲⠲, and the dots for omitted columns are centered in print (GTM 15.4).
fn matrix_cell(v: Seq) -> Expr {
    return match Expr::row(v) {
        Expr::Operator(s) if s == "…" => op("⋯"),
        e => e,
    };
}

/// The digit for a cell after ⠼
fn braille_cell_to_digit(cell: char) -> Option<char> {
    return "⠚⠁⠃⠉⠙⠑⠋⠛⠓⠊".chars().position(|c| c == cell).and_then(|i| char::from_digit(i as u32, 10));
}

/// A character with no braille of its own, written as ⠸⠡⠭ or ⠸⠡⠽ and its hexadecimal code. Digits are after ⠼, and ⠰ is before a letter after them.
fn hex_character_at(input: &str, pos: usize) -> RuleResult<Expr> {
    return match hex_character(&input[pos..], &['⠼'], braille_cell_to_digit) {
        Some((len, e)) => RuleResult::Matched(pos + len, e),
        None => RuleResult::Failed,
    };
}

// ---------- The modes (RUEB 5, 6, 8, and 9)

/// What an indicator applies to
#[derive(Clone, Copy, PartialEq, Eq)]
enum Extent { Symbol, Word, Passage, End }
/// What an indicator sets
#[derive(Clone, Copy, PartialEq, Eq)]
enum Setting { Grade1, Capitals, Typeform(Typeform) }

/// The modes in effect at a cell, not counting the indicators for one symbol
#[derive(Clone, Copy, Default)]
struct Mode {
    grade1: bool,
    capitals: bool,
    /// The capitals are a passage (`⠠⠠⠠`) and not a word
    is_capital_passage: bool,
    typeform: Typeform,
    /// A typeform indicator was taken out right before this cell
    after_typeform: bool,
}

/// How long each mode lasts, while the braille is scanned
#[derive(Default)]
struct Modes {
    grade1_word: bool,
    grade1_passage: bool,
    /// Grade 1 that is set by ⠼ (GTM 1.2.2)
    grade1_number: bool,
    capital_word: bool,
    capital_passage: bool,
    typeform_word: Typeform,
    typeform_passage: Typeform,
    after_typeform: bool,
}
impl Modes {
    /// The modes at one cell
    fn now(&self) -> Mode {
        return Mode {
            grade1: self.grade1_word || self.grade1_passage || self.grade1_number,
            capitals: self.capital_word || self.capital_passage,
            is_capital_passage: self.capital_passage && !self.capital_word,
            typeform: self.typeform_word.with(self.typeform_passage),
            after_typeform: self.after_typeform,
        };
    }
    /// A blank ends everything except passages.
    fn end_word(&mut self) {
        *self = Modes { grade1_passage: self.grade1_passage, capital_passage: self.capital_passage, typeform_passage: self.typeform_passage, ..Modes::default() };
    }
    /// Turn a mode on or off
    fn set(&mut self, setting: Setting, extent: Extent) {
        match (setting, extent) {
            (Setting::Grade1, Extent::Word) => self.grade1_word = true,
            (Setting::Grade1, Extent::Passage) => self.grade1_passage = true,
            (Setting::Grade1, Extent::End) => (self.grade1_word, self.grade1_passage, self.grade1_number) = (false, false, false),
            (Setting::Capitals, Extent::Word) => self.capital_word = true,
            (Setting::Capitals, Extent::Passage) => self.capital_passage = true,
            (Setting::Capitals, Extent::End) => (self.capital_word, self.capital_passage) = (false, false),
            (Setting::Typeform(t), Extent::Word) => self.typeform_word = self.typeform_word.with(t),
            (Setting::Typeform(t), Extent::Passage) => self.typeform_passage = self.typeform_passage.with(t),
            (Setting::Typeform(t), Extent::End) => {
                self.typeform_word = self.typeform_word.without(t);
                self.typeform_passage = self.typeform_passage.without(t);
            }
            (_, Extent::Symbol) => (),
        }
        if let Setting::Typeform(_) = setting {
            self.after_typeform = true;
        }
    }
}

/// The indicators right before something, together with the modes that are in effect there
#[derive(Clone, Copy)]
struct Marks {
    grade1: bool,
    /// There is a ⠰ right before it, and it isn't just the mode
    has_grade1_indicator: bool,
    capital: bool,
    typeform: Typeform,
    /// There is a typeform indicator for one symbol right before it
    has_typeform_indicator: bool,
}

/// The braille without the indicators for words and passages, and the modes that they set
struct BrailleCells {
    /// The cells that are left
    cells: String,
    /// The mode at each byte of `cells`, and at the end
    modes: Vec<Mode>,
    /// The typeform indicators, longest first
    prefixes: Vec<(String, Typeform)>,
    /// What `construct` (or, with `true`, `script_group`) found at each position and place
    memo: Memo<(Ctx, bool)>,
}

impl BrailleCells {
    /// Find the indicators for words and passages. One that has nothing to apply to stays in the cells, and the grammar makes it text.
    /// Signs are skipped as a whole, because some of them contain the cells of an indicator.
    fn new(braille: &str) -> BrailleCells {
        let mut new = BrailleCells { cells: String::new(), modes: vec![], prefixes: typeform_prefixes(), memo: Memo::new() };
        let mut modes = Modes::default();
        let mut symbol_grade1 = false;      // a ⠰ is right before this
        let mut rest = braille;
        while !rest.is_empty() {
            let mode = modes.now();
            let grade1 = mode.grade1 || symbol_grade1;
            let mut len = rest.chars().next().unwrap().len_utf8();
            let indicator = new.indicator(rest, grade1);
            if let Some((indicator_len, setting, extent)) = indicator {
                len = indicator_len;
                let after = &rest[len..];
                let applies = match extent {
                    Extent::Symbol => false,
                    Extent::Word => !after.is_empty() && !after.starts_with('⠀') && (setting != Setting::Capitals || new.letter_ahead(after, grade1)),
                    Extent::Passage => !after.is_empty(),
                    Extent::End => true,
                };
                // Only letters continue a word in capitals (RUEB 8.4.2).
                if setting == Setting::Capitals && extent == Extent::Symbol ||
                    matches!(setting, Setting::Typeform(_)) && new.cells.ends_with(|ch| braille_cell_to_latin(ch).is_some()) {
                    modes.capital_word = false;
                }
                if applies {
                    modes.set(setting, extent);
                    rest = after;
                    continue;
                }
            } else if rest.starts_with('⠀') {
                modes.end_word();
            } else if rest.starts_with('⠼') && !starts_numeric_indicator_symbol(rest) {
                modes.grade1_number = true;
                modes.capital_word = false;
            } else if big_fence(rest).is_some() {
                len = "⠠⠐⠣".len();
                modes.grade1_number = false;        // it is the end of a line in a two-dimensional matrix
            } else if let Some((cells, print)) = match_ueb_symbol(rest) && cells != "⠼" {
                len = cells.find('⠀').unwrap_or(cells.len()).max(len);
                if matches!(cells, "⠤" | "⠠⠤" | "⠐⠠⠤") {
                    modes.grade1_number = false;    // a hyphen or a dash, but not a minus sign (GTM 1.2.2)
                }
                if !print.chars().all(char::is_alphabetic) && (grade1 || contraction_at(rest).is_none()) {
                    modes.capital_word = false;
                }
            }
            let mode = if rest.starts_with('⠼') { mode } else { modes.now() };
            new.cells.push_str(&rest[..len]);
            new.modes.resize(new.cells.len(), mode);
            symbol_grade1 = indicator.is_some_and(|(_, setting, _)| setting == Setting::Grade1) || symbol_grade1 && indicator.is_some();
            modes.after_typeform = false;
            rest = &rest[len..];
        }
        new.modes.push(modes.now());
        return new;
    }

    /// The modes at `pos`
    fn mode(&self, pos: usize) -> Mode { return self.modes[pos]; }

    /// The indicator at the start of `rest`: its length, what it sets, and its extent. ⠼ isn't one of these.
    fn indicator(&self, rest: &str, grade1: bool) -> Option<(usize, Setting, Extent)> {
        let found = |cells: &str, setting, extent| Some((cells.len(), setting, extent));
        if rest.starts_with("⠰⠄") {
            return found("⠰⠄", Setting::Grade1, Extent::End);
        }
        if rest.starts_with("⠠⠄") {
            return found("⠠⠄", Setting::Capitals, Extent::End);
        }
        if rest.starts_with(['⠰', '⠠']) {
            if rest.starts_with('⠠') && (["⠠⠱", "⠠⠘⠱", "⠠⠀"].iter().any(|s| rest.starts_with(s)) || big_fence(rest).is_some() || starts_dot_6_symbol(rest, grade1)) {
                return None;
            }
            let setting = if rest.starts_with('⠰') { Setting::Grade1 } else { Setting::Capitals };
            let cell = rest.chars().next().unwrap();
            let count = rest.chars().take(3).take_while(|&c| c == cell).count();
            return Some((count * cell.len_utf8(), setting, [Extent::Symbol, Extent::Word, Extent::Passage][count - 1]));
        }
        return self.prefixes.iter().find_map(|(prefix, typeform)| {
            let root = rest.strip_prefix(prefix.as_str())?.chars().next()?;
            let extent = match root { '⠆' => Extent::Symbol, '⠂' => Extent::Word, '⠶' => Extent::Passage, '⠄' => Extent::End, _ => return None };
            return Some((prefix.len() + root.len_utf8(), Setting::Typeform(*typeform), extent));
        });
    }

    /// Is the next thing in `rest` a letter, after any indicators? A capital indicator needs one.
    fn letter_ahead(&self, rest: &str, grade1: bool) -> bool {
        if let Some((len, setting, _)) = self.indicator(rest, grade1) {
            return setting != Setting::Capitals && self.letter_ahead(&rest[len..], grade1 || setting == Setting::Grade1);
        }
        let mut cells = rest.chars();
        let first = cells.next();
        return first.is_some_and(|c| braille_cell_to_latin(c).is_some()) || !grade1 && contraction_at(rest).is_some() ||
            first == Some('⠨') && cells.next().is_some_and(|c| greek_letter(c, false).is_some()) || rest.starts_with("⠘⠫⠁") ||
            match_ueb_symbol(rest).is_some_and(|(_, print)| print.chars().all(char::is_alphabetic));
    }

    /// The indicators for one symbol at `pos`, and where they end. ⠠ is one only if there is a letter after it.
    fn marks(&self, pos: usize) -> (usize, Marks) {
        let mut marks = Marks { grade1: false, has_grade1_indicator: false, capital: false, typeform: Typeform::default(), has_typeform_indicator: false };
        let mut end = pos;
        loop {
            let rest = &self.cells[end..];
            let grade1 = self.mode(end).grade1 || marks.has_grade1_indicator;
            match self.indicator(rest, grade1) {
                Some((len, Setting::Grade1, Extent::Symbol)) if !marks.has_grade1_indicator => {
                    marks.has_grade1_indicator = true;
                    end += len;
                }
                Some((len, Setting::Capitals, Extent::Symbol)) if !marks.capital && self.letter_ahead(&rest[len..], grade1) => {
                    marks.capital = true;
                    end += len;
                }
                Some((len, Setting::Typeform(typeform), Extent::Symbol)) => {
                    marks.typeform = marks.typeform.with(typeform);
                    marks.has_typeform_indicator = true;
                    end += len;
                }
                _ => break,
            }
        }
        let mode = self.mode(end);
        marks.grade1 = marks.has_grade1_indicator || mode.grade1;
        marks.typeform = marks.typeform.with(mode.typeform);
        return (end, marks);
    }
}

/// The fence of a matrix row (GTM 15): ⠠ and an ordinary fence. Is it a left one?
fn big_fence(rest: &str) -> Option<bool> {
    let fence = rest.strip_prefix('⠠')?;
    return if ["⠐⠣", "⠨⠣", "⠸⠣", "⠸⠳"].iter().any(|f| fence.starts_with(f)) {
        Some(true)
    } else if ["⠐⠜", "⠨⠜", "⠸⠜"].iter().any(|f| fence.starts_with(f)) {
        Some(false)
    } else {
        None
    };
}

/// Is the ⠠ at the start of `rest` the first cell of a sign or a letter with an accent (–, “, ∴, É, …), and not a capital indicator?
fn starts_dot_6_symbol(rest: &str, grade1: bool) -> bool {
    let Some((cells, print)) = match_ueb_symbol(rest) else { return false };
    let mut after = cells.chars().skip(1);
    let is_greek = cells.starts_with("⠠⠨") && after.clone().count() == 2;
    if !cells.starts_with('⠠') || is_greek && !after.any(|c| matches!(c, '⠻')) && &*print != "≜" {
        return false;
    }
    // In grade 2, ⠠⠡ is "Ch".
    let second = cells.chars().nth(1).unwrap_or(' ');
    return cells.chars().count() > 2 || braille_cell_to_latin(second).is_none() && (grade1 || contraction_at(&rest['⠠'.len_utf8()..]).is_none());
}

/// Does `rest` start with a sign such as ∞ (`⠼⠿`), whose first cell is the numeric indicator? Its second cell can't continue a number.
fn starts_numeric_indicator_symbol(rest: &str) -> bool {
    let Some(second) = rest.strip_prefix('⠼').and_then(|r| r.chars().next()) else { return false };
    return !matches!(second, '⠲' | '⠂') && braille_cell_to_digit(second).is_none() &&
        match_ueb_symbol(rest).is_some_and(|(cells, _)| cells.starts_with('⠼'));
}

/// The cells that end an arrow and give its direction: → ← ↑ ↓ ↗ ↘ ↖ ↙ (GTM 13.1)
const ARROW_DIRECTIONS: [char; 8] = ['⠕', '⠪', '⠬', '⠩', '⠎', '⠣', '⠱', '⠜'];

/// An arrow at the start of `rest` that has the medium shaft `⠒⠒` written out, when the table has it without a shaft.
/// An arrow with no shaft cells has a medium straight shaft (GTM 13.3), so `⠳⠒⠒⠕` is →.
/// It gives how many cells the arrow has here, its cells in the table, and its character.
fn medium_shaft_arrow(rest: &str) -> Option<(usize, String, Rc<str>)> {
    let after = rest.strip_prefix('⠳')?;
    let (i, direction) = after.char_indices().find(|(_, c)| ARROW_DIRECTIONS.contains(c))?;
    let tips = after[..i].replacen("⠒⠒", "", 1);
    // Only a medium shaft is the same as none: tips (⠗, ⠺, ⠽, ⠯, ⠳, and ⠈ or ⠠ for half of one) may be around it.
    if tips.len() == i || tips.contains(['⠒', '⠶', '⠂', '⠔', '⠢', '⠲', '⠴']) {
        return None;
    }
    let arrow = format!("⠳{tips}{}", &after[i..]);
    let (cells, print) = match_ueb_symbol(&arrow)?;
    if cells.len() < '⠳'.len_utf8() + tips.len() + direction.len_utf8() || !is_arrow(&print) {
        return None;
    }
    return Some((cells.len() + "⠒⠒".len(), cells.to_string(), print));
}

/// Is all of `cells` one sign, such as `⠐⠶` or `⠰⠳⠕`? Then the blanks around it are there because of the sign.
fn is_sign(cells: &str) -> bool {
    let sign = cells.trim_start_matches('⠰');
    return (!sign.starts_with('⠼') || starts_numeric_indicator_symbol(sign)) && match_ueb_symbol(sign).is_some_and(|(cells, print)| cells.len() == sign.len() && !print.chars().all(char::is_alphabetic));
}

// ---------- Letters and words

/// Where in a word a contraction can be
#[derive(Clone, Copy, PartialEq, Eq)]
enum Place {
    /// Anywhere
    Any,
    /// Only where a word starts
    Start,
    /// After a letter
    After,
    /// Between letters
    Between,
}

/// The contractions of grade 2 (RUEB 10) that aren't one letter for a whole word. Those and shortforms ("ab" for about) look
/// the same as variables, so letters are never read as them.
const CONTRACTIONS: &[(&str, &str, Place)] = &[
    // initial-letter contractions (RUEB 10.7). The ones for "where" and "whose" are also modifiers when they are after something.
    ("⠐⠙", "day", Place::Any), ("⠐⠑", "ever", Place::Any), ("⠐⠋", "father", Place::Any), ("⠐⠓", "here", Place::Any),
    ("⠐⠅", "know", Place::Any), ("⠐⠇", "lord", Place::Any), ("⠐⠍", "mother", Place::Any), ("⠐⠝", "name", Place::Any),
    ("⠐⠕", "one", Place::Any), ("⠐⠏", "part", Place::Any), ("⠐⠟", "question", Place::Any), ("⠐⠗", "right", Place::Any),
    ("⠐⠎", "some", Place::Any), ("⠐⠞", "time", Place::Any), ("⠐⠥", "under", Place::Any), ("⠐⠽", "young", Place::Any),
    ("⠐⠮", "there", Place::Any), ("⠐⠡", "character", Place::Any), ("⠐⠹", "through", Place::Any), ("⠐⠱", "where", Place::Start),
    ("⠐⠳", "ought", Place::Any), ("⠐⠺", "work", Place::Any), ("⠘⠥", "upon", Place::Any), ("⠘⠮", "these", Place::Any),
    ("⠘⠹", "those", Place::Any), ("⠘⠱", "whose", Place::Start), ("⠘⠺", "word", Place::Any), ("⠸⠉", "cannot", Place::Any),
    ("⠸⠓", "had", Place::Any), ("⠸⠍", "many", Place::Any), ("⠸⠎", "spirit", Place::Any), ("⠸⠮", "their", Place::Any),
    ("⠸⠺", "world", Place::Any),
    // final-letter groupsigns (RUEB 10.8)
    ("⠨⠙", "ound", Place::After), ("⠨⠑", "ance", Place::After), ("⠨⠝", "sion", Place::After), ("⠨⠎", "less", Place::After),
    ("⠨⠞", "ount", Place::After), ("⠰⠑", "ence", Place::After), ("⠰⠛", "ong", Place::After), ("⠰⠇", "ful", Place::After),
    ("⠰⠝", "tion", Place::After), ("⠰⠎", "ness", Place::After), ("⠰⠞", "ment", Place::After), ("⠰⠽", "ity", Place::After),
    // strong contractions and strong groupsigns (RUEB 10.3 and 10.4)
    ("⠯", "and", Place::Any), ("⠿", "for", Place::Any), ("⠷", "of", Place::Any), ("⠮", "the", Place::Any), ("⠾", "with", Place::Any),
    ("⠡", "ch", Place::Any), ("⠣", "gh", Place::Any), ("⠩", "sh", Place::Any), ("⠹", "th", Place::Any), ("⠱", "wh", Place::Any),
    ("⠫", "ed", Place::Any), ("⠻", "er", Place::Any), ("⠳", "ou", Place::Any), ("⠪", "ow", Place::Any), ("⠌", "st", Place::Any),
    ("⠬", "ing", Place::After), ("⠜", "ar", Place::Any),
    // lower groupsigns (RUEB 10.6). Most of these cells are also punctuation.
    ("⠂", "ea", Place::Between), ("⠆", "bb", Place::Between), ("⠒", "cc", Place::Between), ("⠖", "ff", Place::Between), ("⠶", "gg", Place::Between),
    ("⠆", "be", Place::Start), ("⠒", "con", Place::Start), ("⠲", "dis", Place::Start),
    ("⠢", "en", Place::Any), ("⠔", "in", Place::Any),
];

/// The contraction at the start of `rest` that can be at the start of a word and needs nothing after it
fn contraction_at(rest: &str) -> Option<&'static str> {
    return CONTRACTIONS.iter().find(|(cells, _, place)| *place == Place::Any && rest.starts_with(cells)).map(|(_, letters, _)| *letters);
}

/// One cell for a letter, or a contraction
struct Piece { letters: String, end: usize, capital: bool, is_contraction: bool }

/// What some letters are
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind { Function, Unit, Word, Letters }

impl BrailleCells {
    /// The contraction at `pos` in a word whose letters before it are `before`. `is_first` says that no letter of the word is
    /// before it. With `only_sure`, the contractions that have cells with another meaning in math aren't read.
    fn contraction(&self, pos: usize, before: &str, is_first: bool, only_sure: bool, c: Ctx) -> Option<(&'static str, &'static str)> {
        let rest = &self.cells[pos..];
        // These cells also close something, and the ⠰ that should be before them can be missing.
        let is_closer = rest.starts_with(['⠷', '⠾']) && c.has(FRACTION) || rest.starts_with('⠬') && c.has(RADICAL) || rest.starts_with('⠜') && c.has(GROUP);
        // ⠔ or ⠢ right before a number or a group is a level indicator without its ⠰, unless ⠔ ends a function name: ⠎⠔⠼⠉⠚ is
        // sin 30, and ⠭⠠⠎⠔⠼⠋⠚ is x Sin 60 (GTM 9.3.1 and 9.3.3).
        let before = before.to_lowercase();
        let ends_name = rest.starts_with('⠔') &&
                        before.char_indices().any(|(i, _)| is_function_name(&(before[i..].to_string() + "in")));
        let is_level = !ends_name && ["⠔⠼", "⠢⠼", "⠔⠣", "⠢⠣", "⠔⠐⠤"].iter().any(|s| rest.starts_with(s));
        if is_closer || is_level || only_sure && !rest.starts_with(['⠡', '⠩', '⠹', '⠱', '⠫', '⠻', '⠳', '⠪', '⠌']) {
            return None;
        }
        return CONTRACTIONS.iter().find(|(cells, _, place)| {
            let Some(after) = rest.strip_prefix(cells) else { return false };
            let has_letter_after = || after.chars().next().is_some_and(|c| braille_cell_to_latin(c).is_some()) || contraction_at(after).is_some() ||
                after.starts_with(['⠰', '⠨']) && CONTRACTIONS.iter().any(|(cells, _, place)| *place == Place::After && after.starts_with(cells));
            return match place {
                Place::Any => true,
                Place::After => !is_first,
                Place::Between => !is_first && has_letter_after(),
                Place::Start => is_first && is_word_start(&self.cells[..pos]) && (cells.len() > '⠆'.len_utf8() || has_letter_after()),
            };
        }).map(|(cells, letters, _)| (*cells, *letters));
    }

    /// The letters in a row at `pos`, which is after the indicators `m`
    fn pieces(&self, pos: usize, m: &Marks, only_sure: bool, c: Ctx) -> Vec<Piece> {
        let mut pieces: Vec<Piece> = vec![];
        let mut end = pos;
        loop {
            let mode = self.mode(end);
            let is_first = pieces.is_empty();
            let mut capital = mode.capitals || is_first && m.capital;
            let grade1 = mode.grade1 || is_first && m.grade1;
            if !is_first {
                if m.has_typeform_indicator || mode.typeform != m.typeform {
                    break;
                }
                let rest = &self.cells[end..];
                if rest.starts_with('⠠') && matches!(self.indicator(rest, grade1), Some((_, Setting::Capitals, Extent::Symbol))) {
                    capital = true;
                    end += '⠠'.len_utf8();
                }
            }
            let letter = self.cells[end..].chars().next().and_then(braille_cell_to_latin);
            // ⠠ before a contraction is only for its first letter.
            let in_case = |letters: &str| if mode.capitals { letters.to_uppercase() } else { letters.to_string() };
            if let Some(letter) = letter {
                end += '⠁'.len_utf8();
                pieces.push(Piece { letters: in_case(letter.encode_utf8(&mut [0; 4])), end, capital, is_contraction: false });
            } else if !grade1 &&
                      let Some((cells, letters)) = self.contraction(end, &pieces.iter().map(|p| p.letters.as_str()).collect::<String>(), is_first, only_sure, c) {
                end += cells.len();
                pieces.push(Piece { letters: in_case(letters), end, capital, is_contraction: true });
            } else {
                break;
            }
        }
        return pieces;
    }

    /// The letters in a row at `pos`, which is after the indicators `m`: each name or variable with what it is, and where they end.
    /// Nothing in `⠁⠃` shows if it is a times b, a name, or a word, so they are variables unless something shows that they aren't.
    fn names(&self, pos: usize, m: &Marks, c: Ctx) -> Option<(usize, Vec<(String, Kind)>)> {
        // Contractions that also have a meaning in math are read only if that gives a word or a name.
        let mut pieces = self.pieces(pos, m, false, c);
        if pieces.iter().any(|p| p.is_contraction) {
            let words = self.split_at_capitals(pos, &pieces);
            let are_names = words.iter().all(|word| {
                let letters = word.letters.to_lowercase();
                let is_ratio = letters.len() == 4 && letters.get(1..3) == Some("cc");       // `a:b`: no word is a letter, "cc", and a letter
                // `(a,b)`: a letter, "ea", and a letter that are all that is in a fence are a pair, even if they could be a word such as "mean"
                if letters.len() == 4 && letters.get(1..3) == Some("ea") && self.is_fenced(word.start, word.end) {
                    return false;
                }
                return !word.has_contraction || is_function_name(&word.letters) || is_likely_word(&letters) || self.is_unit_here(word, c) ||
                    !is_ratio && letters.contains(is_vowel) && (self.stands_alone(word.start, word.end, c) || letters.len() == 3);
            });
            if !are_names {
                pieces = self.pieces(pos, m, true, c);
            }
        }
        let end = pieces.last()?.end;
        let words = self.split_at_capitals(pos, &pieces);
        return Some((end, words.iter().flat_map(|word| self.split_word(word, m, c)).collect()));
    }

    /// Is what is from `start` to `end` all that is in parentheses, brackets, or braces?
    fn is_fenced(&self, start: usize, end: usize) -> bool {
        let before = self.cells[..start].trim_end_matches(['⠠', '⠰']);
        return ["⠐⠣", "⠨⠣", "⠸⠣"].iter().any(|s| before.ends_with(s)) && ["⠐⠜", "⠨⠜", "⠸⠜"].iter().any(|s| self.cells[end..].starts_with(s));
    }

    /// Divide letters before each capital letter. Letters that are all capitals are separate, except for a word with a contraction
    /// and a Roman numeral. In a capitals passage, most letters are variables, so nothing shows that one is a Roman numeral.
    fn split_at_capitals(&self, pos: usize, pieces: &[Piece]) -> Vec<Word> {
        let all = |pieces: &[Piece], is_capital: bool, start: usize| Word {
            letters: pieces.iter().enumerate().map(|(i, p)| {
                if is_capital { p.letters.to_uppercase() } else if i == 0 && p.capital { p.letters[..1].to_uppercase() + &p.letters[1..] } else { p.letters.clone() }
            }).collect(),
            start,
            end: pieces.last().map_or(start, |p| p.end),
            has_contraction: pieces.iter().any(|p| p.is_contraction),
            is_whole: is_capital,
        };
        if pieces.len() > 1 && pieces.iter().all(|p| p.capital) {
            let whole = all(pieces, true, pos);
            let is_roman_numeral = !self.mode(pos).is_capital_passage && whole.letters.chars().all(|c| "IVXLCDM".contains(c));
            if is_roman_numeral || whole.has_contraction && is_likely_word(&whole.letters.to_lowercase()) {
                return vec![whole];
            }
        }
        let mut words = vec![];
        let mut first = 0;
        let mut start = pos;
        for i in 1..=pieces.len() {
            if i == pieces.len() || pieces[i].capital {
                words.push(all(&pieces[first..i], false, start));
                (first, start) = (i, pieces[i - 1].end);
            }
        }
        return words;
    }

    /// Divide a word into names and variables. It has no capital letters except the first one.
    fn split_word(&self, word: &Word, m: &Marks, c: Ctx) -> Vec<(String, Kind)> {
        let letters = word.letters.as_str();
        let lower = letters.to_ascii_lowercase();
        let one = |kind| vec![(letters.to_string(), kind)];
        let variables = |s: &str| s.chars().map(|ch| (ch.to_string(), Kind::Letters)).collect::<Vec<(String, Kind)>>();
        let after = &self.cells[word.end..];
        if word.is_whole || letters.len() == 1 {
            return one(Kind::Letters);
        }
        if is_function_name(letters) {
            return one(Kind::Function);
        }
        if self.is_unit_here(word, c) {
            // `ms` with a negative exponent is meters per second, and not one over milliseconds (GTM 1.7).
            let length = letters.strip_suffix('s').filter(|l| *l == "m" || is_unit(l));
            return match length {
                Some(length) if ["⠔⠣⠐⠤", "⠔⠐⠤"].iter().any(|s| after.trim_start_matches('⠰').starts_with(s)) => vec![(length.to_string(), Kind::Unit), ("s".to_string(), Kind::Unit)],
                _ => one(Kind::Unit),
            };
        }
        // Roman numerals in lowercase
        if lower == letters && letters.chars().all(|ch| "ivx".contains(ch)) && self.stands_alone(word.start, word.end, c) {
            return one(Kind::Letters);
        }
        // Grouping indicators around a label of at least three letters, such as a subscript
        let is_label = self.cells[..word.start].ends_with('⠣') && !["⠐⠣", "⠨⠣", "⠸⠣", "⠈⠣"].iter().any(|s| self.cells[..word.start].ends_with(s)) &&
            after.starts_with('⠜') && letters.contains(is_vowel) && !are_variables(letters);
        if is_label {
            return one(Kind::Word);
        }
        // ⠰ before letters that stand alone shows that they aren't a word or a shortform (RUEB 5.7.2).
        let stands_alone = lower.contains(is_vowel) && !m.has_grade1_indicator && self.stands_alone(word.start, word.end, c);
        if word.has_contraction {
            return if stands_alone || letters.len() > 2 && lower.contains(is_vowel) { one(Kind::Word) } else { variables(letters) };
        }
        // `sinx` and `sinab`: there should be a blank after the name, but it is often missing.
        let prefix = (2..lower.len()).rev().find(|&n| is_trig_function_name(&lower[..n]) && are_variables(&lower[n..]));
        if let Some(n) = prefix && (n + 1 == lower.len() || !stands_alone) {
            return [vec![(letters[..n].to_string(), Kind::Function)], variables(&letters[n..])].concat();
        }
        if letters != lower {
            let is_element = crate::chemistry::is_element_symbol(&letters[..2]);
            return if letters.len() == 2 && is_element {
                one(Kind::Letters)
            } else if is_likely_word(letters) || stands_alone && letters.len() > 2 {
                one(Kind::Word)
            } else if is_element {
                [vec![(letters[..2].to_string(), Kind::Letters)], variables(&letters[2..])].concat()
            } else {
                variables(letters)
            };
        }
        // `2ab cos C`: variables with a name after them
        let is_name = |name: &str| is_trig_function_name(name) || name.len() > 2 && is_function_name(name);
        if self.has_argument(word.end) && let Some(n) = (1..lower.len() - 1).find(|&n| are_variables(&lower[..n]) && is_name(&lower[n..])) {
            return [variables(&letters[..n]), vec![(letters[n..].to_string(), Kind::Function)]].concat();
        }
        return if is_likely_word(letters) || stands_alone { one(Kind::Word) } else { variables(letters) };
    }

    /// Is there something at `pos` that a function can apply to?
    fn has_argument(&self, pos: usize) -> bool {
        let after = self.cells[pos..].trim_start_matches(['⠰', '⠠']);
        let chunk = after.strip_prefix('⠀').map(|a| a.split('⠀').next().unwrap_or_default());
        return after.starts_with(['⠼', '⠔', '⠢']) || ["⠐⠣", "⠨"].iter().any(|s| after.starts_with(s)) ||
            chunk.is_some_and(|chunk| !chunk.is_empty() && !is_sign(chunk));
    }

    /// Is there a blank between what is from `start` to `end` and what is before or after it that isn't there because of a sign,
    /// a comma, or a function name? Blanks say nothing in a matrix, because they are between its entries.
    fn stands_alone(&self, start: usize, end: usize, c: Ctx) -> bool {
        let before = self.cells[..start].trim_end_matches(['⠠', '⠰']);
        let after = &self.cells[end..];
        if c.near == Near::Matrix {
            return false;
        }
        let is_blank_before = before.strip_suffix('⠀').is_some_and(|b| !has_blank_after(b));
        let is_blank_after = after.strip_prefix('⠀').is_some_and(|a| !a.is_empty() && !is_sign(a.split('⠀').next().unwrap_or_default()));
        let is_end = after.is_empty() || ["⠀", "⠂⠀", "⠰⠾", "⠾", "⠐⠜", "⠨⠜", "⠸⠜", "⠨⠌"].iter().any(|s| after.starts_with(s));
        return is_blank_before && is_end || is_blank_after && is_word_start(before);
    }

    /// Is `word` a unit with more than one letter, and can there be a unit here? UEB has nothing that tells `ml` from m times l,
    /// so there must be a blank and something that can have a unit before it, or another unit that it is multiplied or divided by.
    fn is_unit_here(&self, word: &Word, c: Ctx) -> bool {
        return is_unit(&word.letters) && c.near != Near::Matrix && can_be_unit(self.cells[..word.start].trim_end_matches(['⠠', '⠰']));
    }
}

/// Letters that can be one word
struct Word { letters: String, start: usize, end: usize, has_contraction: bool,
    /// Capital letters that are one name
    is_whole: bool }

/// The letters and capital indicators at the end of `cells`
fn letters_at_end(cells: &str) -> &str {
    return &cells[cells.trim_end_matches(|c| c == '⠠' || braille_cell_to_latin(c).is_some()).len()..];
}

/// Can a word start after `before`? See the list in RUEB 2.6.2.
fn is_word_start(before: &str) -> bool {
    return before.is_empty() || before.ends_with(['⠀', '⠤', '⠣', '⠷']);
}

/// Does `before` end with something that has a blank after it: a sign, a comma, or a function name?
fn has_blank_after(before: &str) -> bool {
    let last = before.rsplit('⠀').next().unwrap_or_default();
    // a function name can have scripts
    let name = last.trim_end_matches(|c| braille_cell_to_digit(c).is_some()).strip_suffix('⠼').map_or(last, |l| l.trim_end_matches(['⠔', '⠢', '⠰']));
    let letters: String = letters_at_end(name).chars().filter_map(braille_cell_to_latin).collect();
    return last.ends_with(['⠂', '⠆']) || is_sign(last) || (0..letters.len().max(1) - 1).any(|i| is_function_name(&letters[i..]));
}

/// Does `before` end with a blank or sign that can be before a unit?
fn can_be_unit(before: &str) -> bool {
    if let Some(value) = before.strip_suffix('⠀') {
        if has_blank_after(value) {
            return false;
        }
        let is_number = value.trim_end_matches(|c| matches!(c, '⠲' | '⠂' | '⠌' | '⠐') || braille_cell_to_digit(c).is_some()).ends_with('⠼');
        return is_number || value.ends_with(['⠜', '⠾', '⠬']) || letters_at_end(value).trim_start_matches('⠠').chars().count() == 1 || ends_with_unit(value);
    }
    return ["⠸⠌", "⠐⠲", "⠐⠦", "⠌"].iter().any(|sign| before.strip_suffix(sign).is_some_and(ends_with_unit));
}

/// Does `cells` end with a unit that is where a unit can be?
fn ends_with_unit(cells: &str) -> bool {
    let cells = cells.trim_end_matches(|c| c == '⠜' || braille_cell_to_digit(c).is_some()).strip_suffix('⠼').map_or(cells, |c| c.trim_end_matches(['⠤', '⠐', '⠣', '⠔', '⠰']));
    let unit = letters_at_end(cells);
    let mut is_capital = false;
    let print: String = unit.chars().filter_map(|cell| {
        let letter = braille_cell_to_latin(cell).map(|c| if is_capital { c.to_ascii_uppercase() } else { c });
        is_capital = cell == '⠠';
        return letter;
    }).collect();
    return (print.len() == 1 || is_unit(&print)) && can_be_unit(cells[..cells.len() - unit.len()].trim_end_matches('⠰'));
}

// ---------- Signs, and what the letters and digits are in print

/// A letter in a typeform
fn letter(ch: char, typeform: Typeform) -> Expr {
    let (ch, mathvariant) = style_letter(ch, typeform);
    return match mathvariant {
        Some(mathvariant) => Expr::StyledIdent { text: ch.to_string(), mathvariant: mathvariant.to_string() },
        None => ident(ch),
    };
}

/// A variable, name, or word in a typeform
fn name(letters: &str, typeform: Typeform) -> Expr {
    let mut chars = letters.chars();
    return match (chars.next(), chars.next(), typeform.mathvariant()) {
        (Some(ch), None, _) => letter(ch, typeform),
        (_, _, Some(mathvariant)) => Expr::StyledIdent { text: letters.to_string(), mathvariant: mathvariant.to_string() },
        _ => ident(letters),
    };
}

/// A number in a typeform
fn number(digits: &str, typeform: Typeform) -> Expr {
    let (text, mathvariant) = style_number(digits, typeform);
    return match mathvariant {
        Some(mathvariant) => Expr::StyledNumber { text, mathvariant: mathvariant.to_string() },
        None => Expr::Number(text),
    };
}

/// The digits after one ⠼ with the indicators `m`. A typeform indicator for one symbol is only for the first digit (GTM 2.7).
fn styled_digits(digits: String, m: Marks, lasting: Typeform) -> Seq {
    if !m.has_typeform_indicator || !digits.starts_with(|c: char| c.is_ascii_digit()) {
        return vec![number(&digits, m.typeform)];
    }
    let first = number(&digits[..1], m.typeform);
    return if digits.len() == 1 { vec![first] } else { join_digits(vec![first], vec![number(&digits[1..], lasting)], true) };
}

/// Add more digits to a number. They are one number if a typeform indicator is for only one digit of it, or if nothing in
/// print is different about them. For example, underlining has no MathML equivalent.
fn join_digits(mut number: Seq, mut more: Seq, is_one_number: bool) -> Seq {
    if let (Some(Expr::Number(a)), Some(Expr::Number(b))) = (number.last_mut(), more.first()) && (is_one_number || a.is_ascii() && b.is_ascii()) {
        a.push_str(b);
        more.remove(0);
    }
    number.append(&mut more);
    return number;
}

/// `n` primes as one sign
fn primes(n: usize) -> Expr { return op(["′", "″", "‴", "⁗"].get(n - 1).unwrap_or(&"′")); }

/// What is over an item. A group has no meaning of its own there, and two dots are a diaeresis.
fn overscript(e: Expr) -> Expr {
    return match e {
        Expr::Group(e) => overscript(*e),
        Expr::Operator(s) if s == "‥" => op("¨"),
        Expr::Row(v) if v.len() == 2 && v.iter().all(|e| *e == op(".") || *e == op("˙")) => op("¨"),
        e => e,
    };
}

/// The cells that have rules of their own in the grammar, because they are in pairs or depend on what is around them
const NOT_SIGNS: [&str; 12] = ["⠀", "⠐⠣", "⠐⠜", "⠨⠣", "⠨⠜", "⠸⠣", "⠸⠜", "⠸⠳", "⠸⠳⠸⠳", "⠈⠣", "⠈⠜", "⠬"];

impl BrailleCells {
    /// The sign or Greek letter at `pos` with its indicators. A sign that needs grade 1 can be without it only if the input isn't
    /// read strictly, or if it is punctuation, which has no other meaning after something that isn't a letter.
    fn symbol(&self, pos: usize, c: Ctx) -> RuleResult<Expr> {
        let (start, m) = self.marks(pos);
        let rest = &self.cells[start..];
        let found = match_ueb_symbol(rest).filter(|(cells, _)| !cells.starts_with(['⠔', '⠢']) && big_fence(rest).is_none());
        let medium_arrow = medium_shaft_arrow(rest).filter(|(len, _, _)| found.as_ref().is_none_or(|(cells, _)| cells.len() < *len));
        // Greek letters. Some other signs also start with ⠨, and they are longer.
        if let Some(greek) = rest.strip_prefix('⠨') && found.as_ref().is_none_or(|(cells, _)| cells.chars().count() <= 2 || m.capital) {
            let (greek, has_capital_indicator) = greek.strip_prefix('⠠').map_or((greek, false), |g| (g, true));
            let capital = has_capital_indicator || m.capital || self.mode(start).capitals;
            if let Some(cell) = greek.chars().next() && let Some(ch) = greek_letter(cell, capital) {
                let end = self.cells.len() - greek.len() + cell.len_utf8();
                let variant = found.filter(|(cells, print)| !capital && start + cells.len() == end && print.chars().count() == 1);
                let ch = variant.and_then(|(_, print)| print.chars().next()).unwrap_or(ch);
                // Capital sigma is almost always a sum.
                return RuleResult::Matched(end, if ch == 'Σ' && m.typeform.mathvariant().is_none() { op("∑") } else { letter(ch, m.typeform) });
            }
        }
        // RUEB 7.6: the one-cell quotation marks. ⠦ is "“" at the start of a word before a letter, a number, or an indicator
        // (elsewhere it is a question mark), and ⠴ by itself is "”".
        if start == pos && let Some(after) = rest.strip_prefix('⠦') && is_word_start(&self.cells[..start]) &&
           (after.starts_with(['⠰', '⠠', '⠼']) || after.chars().next().is_some_and(|c| braille_cell_to_latin(c).is_some())) {
            return RuleResult::Matched(start + '⠦'.len_utf8(), op("“"));
        }
        if rest.starts_with('⠴') && found.as_ref().is_none_or(|(cells, _)| cells.len() <= '⠴'.len_utf8()) {
            return RuleResult::Matched(start + '⠴'.len_utf8(), op("”"));
        }
        // A comma takes the blank after it.
        if rest.starts_with('⠂') {
            return RuleResult::Matched(start + '⠂'.len_utf8() + if rest.starts_with("⠂⠀") { '⠀'.len_utf8() } else { 0 }, op(","));
        }
        // `cells` are the ones in the table, and `len` is how many there are here.
        let (cells, print, len) = match (&medium_arrow, found) {
            (Some((len, cells, print)), _) => (cells.as_str(), Rc::clone(print), *len),
            (None, Some((cells, print))) => (cells, print, cells.len()),
            (None, None) => return RuleResult::Failed,
        };
        let is_punctuation = cells.chars().all(|c| matches!(c, '⠂' | '⠆' | '⠒' | '⠲' | '⠖' | '⠦' | '⠴' | '⠤' | '⠶' | '⠄' | '⠀'));
        if NOT_SIGNS.contains(&cells) || cells.starts_with('⠼') && !starts_numeric_indicator_symbol(rest) ||
            !m.grade1 && !is_punctuation && needs_grade1(cells) && !self.is_spaced_arrow(start) && (!c.unfinished || self.indicator(rest, false).is_some()) {
            return RuleResult::Failed;
        }
        // ⠘⠚⠠⠉ is also ℃, but a degree sign and a letter is more usual.
        if cells.starts_with("⠘⠚") {
            return RuleResult::Matched(start + "⠘⠚".len(), op("°"));
        }
        let mut chars = print.chars();
        let is_letter = chars.next().is_some_and(char::is_alphabetic) && chars.next().is_none();
        let sign = match &*print {
            // ∇ and ∂ are the only operators that Unicode has in bold.
            "∇" if m.typeform.mathvariant() == Some("bold") => op("𝛁"),
            "∂" if m.typeform.mathvariant() == Some("bold") => op("𝛛"),
            "_" => ident("_"),
            _ if is_letter && !is_large_operator(&print) => letter(print.chars().next().unwrap(), m.typeform),
            _ => op(&print),
        };
        return RuleResult::Matched(start + len, sign);
    }

    /// An arrow with no Unicode character, as braille: ⠳, the cells for its tips and shaft, and its direction (GTM 13).
    /// The direction can be missing at the end of the input.
    fn unknown_arrow(&self, pos: usize, c: Ctx) -> RuleResult<Expr> {
        let (start, m) = self.marks(pos);
        let rest = &self.cells[start..];
        let Some(after) = rest.strip_prefix('⠳') else { return RuleResult::Failed };
        let direction = after.char_indices().find(|(_, c)| ARROW_DIRECTIONS.contains(c) || *c == '⠀');
        return match direction {
            Some((i, ch)) if m.grade1 && ch != '⠀' => RuleResult::Matched(start + '⠳'.len_utf8() + i + ch.len_utf8(), text(&self.cells[pos..start + '⠳'.len_utf8() + i + ch.len_utf8()])),
            None if m.grade1 && c.unfinished => RuleResult::Matched(self.cells.len(), text(&self.cells[pos..])),
            _ => RuleResult::Failed,
        };
    }

    /// The letters at `pos` with their indicators
    fn letters(&self, pos: usize, c: Ctx) -> RuleResult<Vec<(Expr, Kind)>> {
        let (start, m) = self.marks(pos);
        if self.is_spaced_arrow(start) {
            return RuleResult::Failed;
        }
        let Some((end, names)) = self.names(start, &m, c) else { return RuleResult::Failed };
        return RuleResult::Matched(end, names.into_iter().map(|(letters, kind)| (name(&letters, m.typeform), kind)).collect());
    }

    /// Is there a blank before and after the sign from `start` to `end`? The ends of the input count as blanks.
    fn is_spaced(&self, start: usize, end: usize) -> bool {
        return (start == 0 || self.cells[..start].ends_with('⠀')) && (end == self.cells.len() || self.cells[end..].starts_with('⠀'));
    }

    /// Is an arrow at `pos` with blanks around it? Without its ⠰ it is also "ouo", "ouow", and so on, but those aren't words.
    fn is_spaced_arrow(&self, pos: usize) -> bool {
        let rest = &self.cells[pos..];
        if !rest.starts_with('⠳') {
            return false;
        }
        let in_table = match_ueb_symbol(rest).filter(|(_, print)| is_arrow(print)).map(|(cells, _)| cells.len());
        let len = medium_shaft_arrow(rest).map(|(len, _, _)| len).filter(|len| in_table.is_none_or(|n| n < *len)).or(in_table);
        return len.is_some_and(|len| self.is_spaced(pos, pos + len));
    }

    /// Between bars, is the bar at `pos` a left one? There must be an operator, a left fence, or a blank before it.
    fn is_left_bar(&self, pos: usize) -> bool {
        let before = self.cells[..pos].trim_end_matches('⠰');
        return ["⠀", "⠐⠖", "⠐⠤", "⠐⠦", "⠐⠲", "⠸⠌", "⠣", "⠷", "⠨⠌", "⠸⠳"].iter().any(|s| before.ends_with(s));
    }
}

peg::parser! { grammar ueb(t: &BrailleCells) for Limited {
    /// The whole input, when nothing is wrong with it. `None` when it can't be read this way: the rule doesn't fail then,
    /// as peg would parse the input again only to make an error message.
    pub rule math(c: Ctx) -> Option<Seq> = v:(e:table(c) ![_] { vec![e] } / line(c))? ![_] { Some(v.unwrap_or_default()) } / to_end() { None }
    /// The rest of the input. It takes no steps.
    rule to_end() = #{|input, _| RuleResult::Matched(input.len(), ())}
    /// The whole input, whatever is in it. Cells that no other rule reads are text.
    pub rule unfinished_math(c: Ctx) -> Seq = e:table(c) ![_] { vec![e] } / v:(line(c) / x:$([_]) { vec![text(x)] })* { v.concat() }

    // ---------- Unfinished or wrong input
    /// Something that should be here isn't: at the end of the input, or where a construct around this one closes.
    rule missing(c: Ctx) = ({? check(c.unfinished) }) ![_] / ({? check(c.recover) }) &closer(c)
    /// The cells that close (or divide) a construct around this place. Recovery must not read past them.
    rule closer(c: Ctx)
        = ({? check(c.has(LINE)) }) fraction_line() / ({? check(c.has(FRACTION)) }) "⠰"? "⠾"
        / ({? check(c.has(RADICAL)) }) "⠰"? "⠬" / ({? check(c.has(GROUP)) }) "⠰"? "⠜"
        / ({? check(c.has(BARS)) }) "⠸⠳" / ({? check(c.has(ANGLE)) }) "⠈⠜"
        / ({? check(c.has(MATRIX)) }) ("⠠" (close_fence() {} / "⠸⠳") / "⠸⠀")
        / f:close_fence() ({? check(c.has(f.bit)) })
    /// Indicators or the first cells of a sign that nothing follows, a fence that closes nothing, or (when recovering) a cell that can't be read here
    rule stray(c: Ctx) -> Seq
        = ({? check(c.unfinished) }) !closer(c) x:unused_indicators() { vec![text(x)] }
        / ({? check(c.recover) }) !closer(c) "⠠"? f:close_fence() { vec![op(f.close)] }
        / ({? check(c.recover) }) !closer(c) x:$("⠠"*<2,> / "⠰"*<2,>) { vec![text(x)] }
        / ({? check(c.recover) }) !closer(c) x:$([_]) { vec![text(x)] }
    /// Indicators at the end or before a blank. `⠨⠠` isn't the start of anything, so each one is separate.
    rule unused_indicators() -> &'input str
        = x:$("⠨" &"⠠") { x } / x:$(['⠰' | '⠠' | '⠼' | '⠈' | '⠘' | '⠸' | '⠨' | '⠐' | '⠆' | '⠂' | '⠶' | '⠫']+) (![_] / &"⠀") ({? check(x.starts_with(['⠰', '⠠', '⠼', '⠈', '⠘', '⠸', '⠨', '⠐', '⠫'])) }) { x }

    // ---------- A line
    /// Everything up to something that closes the construct that this is in. It has at least one part.
    rule line(c: Ctx) -> Seq = stack_room() v:part(c)+ { v.concat() }
    /// Fails when the input is nested too deeply for the stack, and then the parse ends (see `Limited::has_stack`)
    rule stack_room() = #{|input, pos| if input.has_stack() { RuleResult::Matched(pos, ()) } else { RuleResult::Failed }}
    /// The parts of a line. In a matrix, a blank is the end of an entry.
    rule part(c: Ctx) -> Seq
        = after_digit() "⠀" &("⠼" digit()*<3,>) ({? check(c.near != Near::Matrix) }) { vec![text("\u{A0}\u{2063}")] }     // two numbers: one number is ⠼⠁⠃⠉⠐⠙⠑⠋
        / words(c) / binomial(c) / item(c) / sign(c) / e:marked_table(c) { vec![e] }
        / ({? check(c.near != Near::Matrix) }) "⠀" { vec![Expr::Space] }
        / stray(c)
    /// Two or more words are text.
    rule words(c: Ctx) -> Seq = v:word(c) **<2,> "⠀" { vec![text(v.join("\u{A0}"))] }
    /// One word, with the punctuation after it
    rule word(c: Ctx) -> String = v:letters(c) {? match &v[..] { [(Expr::Identifier(s), Kind::Word)] => Ok(s.clone()), _ => Err("word") } }
    /// `⠻` between two items is a fraction with no line, such as a binomial coefficient (GTM 14.3.3).
    rule binomial(c: Ctx) -> Seq = a:item(c) grade1() "⠻" b:(item(c) / missing(c) { vec![Expr::Missing] }) {
        let (mut a, mut b) = (a, b.into_iter());
        let fraction = Expr::BinomFrac(bx(a.pop().unwrap()), bx(b.next().unwrap()));
        a.into_iter().chain([fraction]).chain(b).collect() }

    // ---------- GTM 7: an item and its scripts
    /// Something with the scripts before and after it. The letters `xy` are more than one item, so the last one has the scripts.
    rule item(c: Ctx) -> Seq
        = pre:left_script(c)* v:base(c) post:script(c)* {
            let mut v = v;
            let last = v.pop().unwrap_or(Expr::Missing);
            v.push(with_scripts(last, post));
            if !pre.is_empty() {
                let first = v.remove(0);
                v.insert(0, with_left_scripts(pre, first));
            }
            v }
        / ({? check(c.unfinished) }) pre:left_script(c)+ { vec![with_left_scripts(pre, Expr::Missing)] }
    /// GTM 7.8: a superscript or subscript before its item
    rule left_script(c: Ctx) -> Script = grade1() up:level_indicator() e:script_item(c) { if up { Script::Sup(e) } else { Script::Sub(e) } }
    /// An item with no scripts
    rule base(c: Ctx) -> Seq
        = e:construct(c) { vec![e] }
        / number()
        / v:letters(c) { v.into_iter().map(|(e, _)| e).collect() }
        / omission(c)
        / e:symbol(c) {? if matches!(&e, Expr::Operator(s) if !is_item_sign(s)) { Err("item") } else { Ok(vec![e]) } }
        / bar(c)
    /// A level indicator with its script, a modifier, or primes
    rule script(c: Ctx) -> Script
        = up:level(c) e:script_item(c) { if up { Script::Sup(e) } else { Script::Sub(e) } }
        / "⠰"? "⠨⠔" e:script_item(c) { Script::Over(overscript(e)) }
        / "⠰"? "⠨⠢" e:script_item(c) { Script::Under(e) }
        / "⠰"? s:modifier() { s }
        / grade1() s:grade1_modifier() { s }
        / p:("⠰"? "⠶")+ { Script::Sup(primes(p.len())) }
    /// Is the level indicator for a superscript? It needs grade 1, because ⠔ and ⠢ are also "in" and "en".
    rule level(c: Ctx) -> bool = (grade1() / ({? check(c.recover) })) up:level_indicator() { up }
    /// ⠔ is up (`true`) and ⠢ is down.
    rule level_indicator() -> bool = "⠔" { true } / "⠢" { false }
    /// GTM 7.1: an item in a script is a number, something with its own indicators around it, or else one letter or sign.
    rule script_item(c: Ctx) -> Expr
        = construct(c) / script_group(c) / v:simple_number() { Expr::row(v) } / one_letter() / v:omission(c) { Expr::row(v) } / symbol(c) / fenceless_bar()
        / missing(c) { Expr::Missing }
        / ({? check(c.unfinished) }) x:unused_indicators() { text(x) }
        / ({? check(c.recover) }) { Expr::Missing }
    /// GTM 12: a modifier is right after the item that it is on. These are also read without grade 1, because they can't be anything else there.
    rule modifier() -> Script
        = "⠠⠘⠱" { Script::Under(op("→")) } / "⠠⠘⠲" { Script::Under(op("˙")) } / "⠠⠸⠱" { Script::Under(op("~")) } / "⠠⠐⠱" { Script::Under(op("^")) }
        / "⠠⠱" { Script::Under(op("_")) } / "⠘⠱" { Script::Over(op("→")) } / "⠘⠲" { Script::Over(op("˙")) } / "⠸⠱" { Script::Over(op("~")) }
        / "⠐⠱" { Script::Over(op("^")) } / "⠨⠸⠱" { Script::Over(op("⌒")) } / "⠈⠱" { Script::Strike }
    /// The bar over an item. ⠱ is also "wh".
    rule grade1_modifier() -> Script = "⠱" { Script::Over(op("_")) }

    // ---------- Constructs with a start and an end
    /// Each construct is read once for each context. Otherwise every one with something missing doubles the work.
    rule construct(c: Ctx) -> Expr
        = e:#{|_, pos| t.memo.recall(pos, (c, false))} { e }
        / !#{|_, pos| t.memo.known_failure(pos, (c, false))} start:position!() e:new_construct(c) end:position!() {
            t.memo.remember(start, (c, false), Some((end, e.clone())));
            e }
        / e:#{|_, pos| { t.memo.remember(pos, (c, false), None); RuleResult::Failed }} { e }
    /// A construct that `construct` doesn't know yet
    rule new_construct(c: Ctx) -> Expr = fraction(c) / radical(c) / group(c) / matrix(c) / fence(c) / bars(c) / angle(c) / hex_character() / shape()
    /// GTM 6.4: ⠷ numerator ⠨⠌ denominator ⠾
    rule fraction(c: Ctx) -> Expr
        = !grade1() "⠷" n:line(c.inside(Near::Line, LINE | FRACTION)) fraction_line() d:line(c.inside(Near::Line, FRACTION)) "⠰"? "⠾" {
            Expr::Frac(bx(Expr::row(n)), bx(Expr::row(d))) }       // with no grade 1 indicator, ⠷ is "of", so the fraction must have its line and close
        / grade1() "⠷" n:line(c.inside(Near::Line, LINE | FRACTION))? d:(fraction_line() d:line(c.inside(Near::Line, FRACTION))? { d.unwrap_or_default() })? ("⠰"? "⠾" / missing(c)) {
            let n = if n.is_none() && d.is_none() { Expr::Missing } else { Expr::row(n.unwrap_or_default()) };
            Expr::Frac(bx(n), bx(Expr::row(d.unwrap_or_default()))) }
    /// The line of a fraction
    rule fraction_line() = "⠰"? "⠨⠌"
    /// GTM 8: ⠩ contents ⠬, with the index after ⠩⠔. An empty one has ⠬ for the omission.
    rule radical(c: Ctx) -> Expr
        = grade1() "⠩" i:(grade1() "⠔" e:script_item(c) { e })? v:("⠬" &"⠬" { vec![] } / line(c.inside(Near::Radical, RADICAL)))? ("⠰"? "⠬" / missing(c)) {
            let v = Expr::row(v.unwrap_or_default());
            match i { Some(i) => Expr::Root(bx(i), bx(v)), None => Expr::Sqrt(bx(v)) } }
    /// Braille grouping indicators, which aren't in print
    rule group(c: Ctx) -> Expr = grade1() "⠣" v:line(c.inside(Near::Line, GROUP))? ("⠰"? "⠜" / missing(c)) { Expr::Group(bx(Expr::row(v.unwrap_or_default()))) }
    /// A group in a script with no grade 1 indicator before it. That is a mistake, but after a level indicator ⠣ can't be "gh".
    /// It is remembered like `construct`, so that a group with no ⠜ isn't read again for each level it is in.
    rule script_group(c: Ctx) -> Expr
        = e:#{|_, pos| t.memo.recall(pos, (c, true))} { e }
        / !#{|_, pos| t.memo.known_failure(pos, (c, true))} start:position!() e:new_script_group(c) end:position!() {
            t.memo.remember(start, (c, true), Some((end, e.clone())));
            e }
        / e:#{|_, pos| { t.memo.remember(pos, (c, true), None); RuleResult::Failed }} { e }
    /// A script group that `script_group` doesn't know yet
    rule new_script_group(c: Ctx) -> Expr = "⠣" v:line(c.inside(Near::Line, GROUP)) "⠰"? "⠜" { Expr::Group(bx(Expr::row(v))) }
    /// Something in parentheses, brackets, or braces. The right one can be different, as in [0, 1).
    rule fence(c: Ctx) -> Expr
        = ({? check(c.recover) }) o:open_fence() v:line(c.inside(Near::Line, o.bit))? x:right_fence(c) ({? check(x == o) }) { fenced(o.open, v.unwrap_or_default(), Some(x.close)) }
        / o:open_fence() v:line(c.inside(Near::Line, PAREN | BRACKET | BRACE))? x:(x:right_fence(c) { Some(x.close) } / missing(c) { None }) { fenced(o.open, v.unwrap_or_default(), x) }
    /// A left fence, except for bars and angle brackets
    rule open_fence() -> &'static Fence = "⠐⠣" { &PARENS } / "⠨⠣" { &BRACKETS } / "⠸⠣" { &BRACES }
    /// A right fence, except for bars and angle brackets
    rule close_fence() -> &'static Fence = "⠐⠜" { &PARENS } / "⠨⠜" { &BRACKETS } / "⠸⠜" { &BRACES }
    /// The right fence for an ordinary left one. It can be an enlarged one, except in a matrix.
    rule right_fence(c: Ctx) -> &'static Fence = (({? check(!c.has(MATRIX)) }) "⠠")? f:close_fence() { f }
    /// A pair of single or double bars
    rule bars(c: Ctx) -> Expr
        = left_bar(c) "⠸⠳⠸⠳" v:line(c.inside(Near::Bars, BARS)) "⠸⠳⠸⠳" { fenced("‖", v, Some("‖")) }
        / left_bar(c) "⠸⠳" v:line(c.inside(Near::Bars, BARS)) "⠸⠳" { fenced("|", v, Some("|")) }
    /// Can a bar here be a left one?
    rule left_bar(c: Ctx) = p:position!() ({? check(!t.is_spaced(p, (p + "⠸⠳".len()).min(t.cells.len())) && (c.near != Near::Bars || t.is_left_bar(p))) })
    /// A bar with no partner, as in "evaluated at" and "such that"
    rule bar(c: Ctx) -> Seq = p:position!() ({? check(c.near != Near::Bars || t.is_spaced(p, (p + "⠸⠳".len()).min(t.cells.len()))) }) "⠸⠳" { vec![op("|")] }
    /// A bar as a script
    rule fenceless_bar() -> Expr = "⠸⠳" { op("|") }
    /// Angle brackets. ⠈⠣ and ⠈⠜ are also < and >, which have blanks around them.
    rule angle(c: Ctx) -> Expr = !spaced(<"⠈⠣">) "⠈⠣" v:line(c.inside(Near::Angle, ANGLE)) "⠈⠜" { fenced("⟨", v, Some("⟩")) }
    /// `r` is here with blanks around it.
    rule spaced(r: rule<()>) = &(a:position!() r() b:position!() ({? check(t.is_spaced(a, b)) }))
    /// GTM 11.2 and RUEB 3: a character with no braille of its own, as ⠸⠡⠭ or ⠸⠡⠽ and its hexadecimal code
    rule hex_character() -> Expr = e:#{|input, pos| hex_character_at(input, pos)} { e }
    /// GTM 14: ⠫ with the number of sides or ⠿, and ⠱ at the end. Filled shapes have ⠸ and shaded ones ⠨ before it. A shape with no character is text.
    rule shape() -> Expr
        = start:position!() m:marks() p:$(['⠸' | '⠨' | '⠘' | '⠈']?) "⠫" k:shape_kind()? ({? check(m.grade1 || !p.is_empty() || matches!(k.as_deref(), Some("●" | "3"))) }) end:position!() "⠱"? last:position!() {
            match k.as_deref().and_then(|k| assigned_shape(p, k)) {
                Some("■") if last == t.cells.len() && t.cells[..start].ends_with('⠀') => op("∎"),       // at the end of a proof
                Some(s) => op(s),
                None => text(&t.cells[start..if k.is_some() { last } else { end }]),
            } }
    /// The name that `assigned_shape` has for the cells after ⠫
    rule shape_kind() -> String = "⠿" { "●".to_string() } / p:$("⠈"?) "⠼" v:digit()+ { p.to_string() + &String::from_iter(v) }

    // ---------- GTM 15: matrices and tables. ⠸⠀ is the end of a line.
    /// A matrix, with enlarged fences around each row
    rule matrix(c: Ctx) -> Expr = first:matrix_row(c, None) more:("⠸⠀" r:(matrix_row(c, Some(first.0)) / unfinished_fence(c, first.0)) { r })* ("⠸⠀"? missing(c))? {
        let close = more.last().map_or(first.1, |r| r.1);
        Expr::Table { open: Some(first.0.open.into()), close: close.then(|| first.0.close.into()), rows: [first].into_iter().chain(more).map(|r| r.2).collect(), intent: None } }
    /// The fence of a row, if its right one is there, and the entries. All rows of a matrix have the same fence.
    rule matrix_row(c: Ctx, fence: Option<&'static Fence>) -> (&'static Fence, bool, Vec<Expr>)
        = "⠠" o:(open_fence() / "⠸⠳" { &DETERMINANT }) ({? check(fence.is_none_or(|f| f == o) && (o != &DETERMINANT || c.near != Near::Matrix)) }) v:entries(c)
          x:("⠠" x:(close_fence() / "⠸⠳" { &DETERMINANT }) ({? check(x == o) }) { true } / missing(c) { false } / ({? check(c.recover) }) (&"⠸⠀" / ![_]) { false }) { (o, x, v) }
    /// The first cells of the fence of a new row, at the end of the input
    rule unfinished_fence(c: Ctx, fence: &'static Fence) -> (&'static Fence, bool, Vec<Expr>)
        = ({? check(c.unfinished) }) x:$("⠠" ['⠐' | '⠨' | '⠸']?) ![_] { (fence, false, vec![text(x)]) }
    /// The entries of a row, with blanks between them
    rule entries(c: Ctx) -> Vec<Expr> = "⠀"* v:(v:line(c.inside(Near::Matrix, MATRIX)) "⠀"* { matrix_cell(v) })* { if v.is_empty() { vec![Expr::Row(vec![])] } else { v } }
    /// A table with no fences is the whole input. Its first row has no indicator to show that it is one.
    rule table(c: Ctx) -> Expr
        = ({? check(t.cells.contains("⠸⠀") && !t.cells.contains("⠠⠀")) }) first:table_row(c) more:("⠸⠀" r:table_row(c) { r })+ "⠸⠀"? {
            Expr::Table { open: None, close: None, rows: [vec![first], more].concat(), intent: None } }
    /// The entries of a row of a table
    rule table_row(c: Ctx) -> Vec<Expr> = !("⠠" open_fence()) "⠀"* v:(v:line(c.inside(Near::Matrix, MATRIX)) "⠀"* { Expr::row(v) })+ { equation_columns(v) }
    /// A table with no fences next to something else. MathCAT writes ⠠⠀ before and after each row of one.
    rule marked_table(c: Ctx) -> Expr = rows:("⠠⠀" r:table_row(c) ("⠠⠀" / missing(c)) { r }) ++ "⠸⠀" { Expr::Table { open: None, close: None, rows, intent: None } }

    // ---------- Signs
    /// An operator or punctuation, with what is over or under it. A raised item after it belongs to what is next (GTM 7.8).
    rule sign(c: Ctx) -> Seq
        = e:(symbol(c) / comparison(c)) s:(s:script(c) {? if matches!(s, Script::Over(_) | Script::Under(_) | Script::Strike) { Ok(s) } else { Err("limit") } })* { vec![with_scripts(e, s)] }
    /// < and >, if they aren't angle brackets
    rule comparison(c: Ctx) -> Expr = "⠈⠣" { op("<") } / (spaced(<"⠈⠜">) / ({? check(c.near != Near::Angle) })) "⠈⠜" { op(">") }
    /// GTM 3.6: ⠬ is a blank to fill in. In a radical it is the end.
    rule omission(c: Ctx) -> Seq = ({? check(c.near != Near::Radical) }) !closer(c) "⠰"? "⠬" { vec![op("\u{A0}"), op("\u{A0}")] }

    // ---------- GTM 2: numbers
    /// A number. Indicators for a typeform can be in the middle of it.
    rule number() -> Seq = a:simple_number() b:(s:after_typeform() v:simple_number() { (v, s) })* { b.into_iter().fold(a, |a, (v, is_one_number)| join_digits(a, v, is_one_number)) }
    /// ⠼ and everything up to the next indicator. ⠌ makes it a simple fraction.
    rule simple_number() -> Seq = m:marks() p:position!() "⠼" n:digits() d:("⠌" d:digits()? { d })? {
        match d {
            Some(d) => vec![Expr::Frac(bx(number(&n, m.typeform)), bx(d.map_or(Expr::Missing, |d| number(&d, m.typeform))))],
            None => styled_digits(n, m, t.mode(p).typeform),
        } }
    /// Digits with decimal points, commas, and spaces. A point or comma that no digit follows is punctuation.
    rule digits() -> String = v:(digit() / "⠲" &(digit() / "⠣") { '.' } / "⠂" &digit() { ',' } / "⠐" &digit() { ' ' })+ { String::from_iter(v) }
    /// The cells for 0 to 9, which are the same as the letters a to j
    rule digit() -> char = x:[_] {? braille_cell_to_digit(x).ok_or("digit") }

    // ---------- Cells that Rust code reads
    /// The typeform and capital indicators before a symbol (`BrailleCells::marks`). There may be none.
    rule marks() -> Marks = m:#{|_, pos| { let (end, m) = t.marks(pos); RuleResult::Matched(end, m) }} { m }
    /// A sign from the symbol table (`BrailleCells::symbol`), or an arrow that isn't in it (`BrailleCells::unknown_arrow`)
    rule symbol(c: Ctx) -> Expr = e:#{|_, pos| t.symbol(pos, c)} { e } / e:#{|_, pos| t.unknown_arrow(pos, c)} { e }
    /// Letters and contractions in a row, divided into names and variables (`BrailleCells::letters`)
    rule letters(c: Ctx) -> Vec<(Expr, Kind)> = v:#{|_, pos| t.letters(pos, c)} { v }
    /// One letter, which is all that a script can have without grouping indicators
    rule one_letter() -> Expr = m:marks() p:position!() x:[_] {? braille_cell_to_latin(x).map(|x| letter(if m.capital || t.mode(p).capitals { x.to_ascii_uppercase() } else { x }, m.typeform)).ok_or("letter") }
    /// The next cell has its grade 1 meaning. A ⠰ is only for that cell.
    rule grade1() = "⠰" / p:position!() ({? check(t.mode(p).grade1) })
    /// A typeform for a word or passage starts or ends here (`false`), or there is one for the next symbol (`true`).
    rule after_typeform() -> bool = p:position!() {? let is_symbol = t.marks(p).1.has_typeform_indicator; check(t.mode(p).after_typeform || is_symbol).map(|_| is_symbol) }
    /// Right after a number that isn't part of a fraction
    rule after_digit() = p:position!() ({? check(t.cells[..p].trim_end_matches(|c| braille_cell_to_digit(c).is_some()).ends_with('⠼') && !t.cells[..p].ends_with('⠼')) })
}}

#[cfg(test)]
mod tests {
    use crate::parser::Braille_to_MathML;

    fn strip_mrow_math(s: &str) -> String {
        s.replace("<mrow>", "")
            .replace("</mrow>", "")
            .replace("<math>", "")
            .replace("</math>", "")
    }

    /// Loose check: canonicalized-ish — ignore outer mrow wrapping differences.
    fn assert_ueb(braille: &str, expect_contains: &[&str]) {
        let mml = Braille_to_MathML(braille, "UEB").unwrap_or_else(|e| panic!("parse failed for {braille:?}: {e}"));
        for frag in expect_contains {
            assert!(
                mml.contains(frag),
                "expected {:?} in MathML\nbraille: {braille}\ngot: {mml}",
                frag
            );
        }
    }

    #[test]
    fn bana_5_1_simple_equation() {
        // x + y = 6
        let mml = Braille_to_MathML("⠭⠐⠖⠽⠀⠐⠶⠀⠼⠋", "UEB").unwrap();
        assert!(mml.contains("<mi>x</mi>"));
        assert!(mml.contains("<mo>+</mo>") || mml.contains("<mo>&#x2B;</mo>"));
        assert!(mml.contains("<mi>y</mi>"));
        assert!(mml.contains("<mo>=</mo>") || mml.contains("&#x3D;"));
        assert!(mml.contains("<mn>6</mn>"));
    }

    #[test]
    fn expr_3_1_1() {
        // 3 + 5 = 8
        assert_ueb("⠼⠉⠐⠖⠼⠑⠀⠐⠶⠀⠼⠓", &["<mn>3</mn>", "<mn>5</mn>", "<mn>8</mn>"]);
    }

    #[test]
    fn expr_3_1_2() {
        assert_ueb("⠼⠓⠐⠤⠼⠑⠀⠐⠶⠀⠼⠉", &["<mn>8</mn>", "<mn>5</mn>", "<mn>3</mn>"]);
    }

    #[test]
    fn expr_3_1_3_times() {
        assert_ueb(
            "⠼⠉⠐⠦⠼⠑⠀⠐⠶⠀⠼⠑⠐⠦⠼⠉⠀⠐⠶⠀⠼⠁⠑",
            &["<mn>3</mn>", "<mn>15</mn>"],
        );
    }

    #[test]
    fn simple_numeric_fraction() {
        // 5/8
        let mml = Braille_to_MathML("⠼⠑⠌⠓", "UEB").unwrap();
        assert!(mml.contains("<mfrac>"), "{mml}");
        assert!(mml.contains("<mn>5</mn>"), "{mml}");
        assert!(mml.contains("<mn>8</mn>"), "{mml}");
    }

    #[test]
    fn mixed_number() {
        // 2½
        let mml = Braille_to_MathML("⠼⠃⠼⠁⠌⠃", "UEB").unwrap();
        assert!(mml.contains("<mn>2</mn>"), "{mml}");
        assert!(mml.contains("<mfrac>"), "{mml}");
    }

    #[test]
    fn general_fraction_a_over_b() {
        // ⠰⠰⠷⠁⠨⠌⠃⠾
        let mml = Braille_to_MathML("⠰⠰⠷⠁⠨⠌⠃⠾", "UEB").unwrap();
        assert!(mml.contains("<mfrac>"), "{mml}");
        assert!(mml.contains("<mi>a</mi>"), "{mml}");
        assert!(mml.contains("<mi>b</mi>"), "{mml}");
    }

    #[test]
    fn bana_5_3_two_fractions() {
        let mml = Braille_to_MathML("⠰⠰⠷⠁⠨⠌⠃⠾⠐⠖⠷⠉⠨⠌⠙⠾", "UEB").unwrap();
        assert_eq!(mml.matches("<mfrac>").count(), 2);
        assert!(mml.contains("<mi>a</mi>") && mml.contains("<mi>d</mi>"));
    }

    #[test]
    fn superscript_x2() {
        // x² — ⠭⠰⠔⠼⠃
        let mml = Braille_to_MathML("⠭⠰⠔⠼⠃", "UEB").unwrap();
        assert!(mml.contains("<msup>"), "{mml}");
        assert!(mml.contains("<mi>x</mi>"), "{mml}");
        assert!(mml.contains("<mn>2</mn>"), "{mml}");
    }

    #[test]
    fn spaced_greater_than() {
        // Issue #318: 3 > 2 (⠼⠉⠀⠈⠜⠀⠼⠃). Spaced ⠈⠜ is the comparison, not ⟩.
        assert_ueb("⠼⠉⠀⠈⠜⠀⠼⠃", &["<mn>3</mn>", "<mo>&gt;</mo>", "<mn>2</mn>"]);
    }

    #[test]
    fn spaced_less_than() {
        // Issue #318: x < y (⠭⠀⠈⠣⠀⠽). Spaced ⠈⠣ is the comparison, not ⟨.
        assert_ueb("⠭⠀⠈⠣⠀⠽", &["<mi>x</mi>", "<mo>&lt;</mo>", "<mi>y</mi>"]);
    }

    #[test]
    fn no_nbsp_around_spaced_relations() {
        // UEB spaces comparison signs (here ∥ and ⊥), so those braille spaces are not content.
        for braille in ["⠠⠁⠀⠼⠇⠀⠠⠃", "⠠⠁⠀⠼⠤⠀⠠⠃"] {
            let mml = Braille_to_MathML(braille, "UEB").unwrap();
            assert!(!mml.contains("&#xA0;"), "braille: {braille}\ngot: {mml}");
        }
    }

    #[test]
    fn unspaced_less_than_without_closer() {
        // Unspaced ⠈⠣ with no ⠈⠜ after it to close a bracket is still <.
        assert_ueb("⠭⠈⠣⠽", &["<mo>&lt;</mo>"]);
    }

    #[test]
    fn angle_brackets() {
        // A matched unspaced pair ⠈⠣ … ⠈⠜ is the angle brackets ⟨x⟩.
        assert_ueb("⠈⠣⠭⠈⠜", &["<mo>&#x27E8;</mo>", "<mi>x</mi>", "<mo>&#x27E9;</mo>"]);
    }

    #[test]
    fn harpoon_over_letter() {
        // Issue #318: x with a harpoon (⇀, GTM 13.3 barb "upper half, in line" ⠈⠗) above.
        // In a grade 1 word, and in MathCAT's own form with the grade 1 indicator before the arrow.
        assert_ueb("⠰⠰⠭⠨⠔⠳⠈⠗⠕", &["<mover>", "<mi>x</mi>", "<mo>&#x21C0;</mo>"]);
        assert_ueb("⠭⠨⠔⠰⠳⠈⠗⠕", &["<mover>", "<mi>x</mi>", "<mo>&#x21C0;</mo>"]);
    }

    #[test]
    fn blackboard_n_and_partial() {
        // ℕ (DoubleStruck default ⠈) and ∂
        let n = Braille_to_MathML("⠈⠠⠝", "UEB").unwrap();
        assert!(n.contains("ℕ") || n.contains("&#x2115;"), "{n}");
        let p = Braille_to_MathML("⠈⠙", "UEB").unwrap();
        assert!(p.contains("∂") || p.contains("&#x2202;"), "{p}");
    }

    #[test]
    fn bana_5_2_x2_plus_y2() {
        let mml = Braille_to_MathML("⠭⠰⠔⠼⠃⠐⠖⠽⠔⠼⠃⠀⠐⠶⠀⠰⠠⠉", "UEB").unwrap();
        assert!(mml.contains("<msup>"), "{mml}");
        assert!(mml.contains("<mi>C</mi>") || mml.contains("<mi>c</mi>"), "{mml}");
    }

    #[test]
    fn grade1_passage_with_scripts() {
        // ⠰⠰⠰⠁⠔⠝⠐⠦⠁⠔⠍⠀⠐⠶⠀⠁⠔⠣⠝⠐⠖⠍⠜⠰⠄
        let mml = Braille_to_MathML("⠰⠰⠰⠁⠔⠝⠐⠦⠁⠔⠍⠀⠐⠶⠀⠁⠔⠣⠝⠐⠖⠍⠜⠰⠄", "UEB").unwrap();
        assert!(mml.contains("<msup>"), "{mml}");
        assert!(mml.contains("<mi>a</mi>"), "{mml}");
        assert!(mml.contains("<mi>n</mi>"), "{mml}");
    }

    #[test]
    fn sqrt_simple() {
        // ⠰⠰⠩⠐⠣⠽⠐⠤⠭⠔⠼⠃⠐⠜⠬
        let mml = Braille_to_MathML("⠰⠰⠩⠐⠣⠽⠐⠤⠭⠔⠼⠃⠐⠜⠬", "UEB").unwrap();
        assert!(mml.contains("<msqrt>"), "{mml}");
        assert!(mml.contains("<mi>y</mi>"), "{mml}");
    }

    #[test]
    fn capitals_word() {
        let mml = Braille_to_MathML("⠠⠠⠁⠃⠉⠙", "UEB").unwrap();
        assert!(
            mml.contains("<mi>ABCD</mi>") || (mml.contains("A") && mml.contains("D")),
            "{mml}"
        );
    }

    #[test]
    fn greek_theta_pi() {
        // 0 ≤ θ ≤ 2π
        let mml = Braille_to_MathML("⠼⠚⠀⠸⠈⠣⠀⠨⠹⠀⠸⠈⠣⠀⠼⠃⠨⠏", "UEB").unwrap();
        assert!(mml.contains("θ") || mml.contains("&#x3B8;"), "{mml}");
        assert!(mml.contains("π") || mml.contains("&#x3C0;"), "{mml}");
    }

    #[test]
    fn parentheses() {
        let mml = Braille_to_MathML("⠐⠣⠼⠁⠐⠖⠼⠃⠐⠜", "UEB").unwrap();
        assert!(mml.contains("<mo>(</mo>") || mml.contains("("), "{mml}");
        assert!(mml.contains("<mn>1</mn>") && mml.contains("<mn>2</mn>"), "{mml}");
    }

    #[test]
    fn trailing_incomplete_prefix_as_mtext() {
        // a+b⠐  — lone dots-5 after an expression (prefix of + etc.)
        let mml = Braille_to_MathML("⠁⠐⠖⠃⠐", "UEB").unwrap();
        let flat = strip_mrow_math(&mml);
        assert!(flat.contains("<mi>a</mi>"), "{mml}");
        assert!(flat.contains("<mo>+</mo>") || flat.contains("+"), "{mml}");
        assert!(flat.contains("<mi>b</mi>"), "{mml}");
        assert!(
            flat.contains("<mtext>&#x2810;</mtext>") || flat.contains("<mtext>⠐</mtext>"),
            "{mml}"
        );
    }

    #[test]
    fn bare_open_paren() {
        let mml = Braille_to_MathML("⠐⠣", "UEB").unwrap();
        assert_eq!(mml, "<math><mo>(</mo></math>");
    }

    #[test]
    fn stray_close_paren_after_expr() {
        // 2a+b)
        let mml = Braille_to_MathML("⠼⠃⠰⠁⠐⠖⠃⠐⠜", "UEB").unwrap();
        let flat = strip_mrow_math(&mml);
        assert!(flat.contains("<mn>2</mn>"), "{mml}");
        assert!(flat.contains("<mi>a</mi>"), "{mml}");
        assert!(flat.contains("<mo>+</mo>") || flat.contains("+"), "{mml}");
        assert!(flat.contains("<mi>b</mi>"), "{mml}");
        assert!(flat.ends_with("<mo>)</mo>") || flat.contains("<mo>)</mo>"), "{mml}");
        assert!(!mml.contains("<mtext>"), "{mml}");
    }

    #[test]
    fn vert_bar_unclosed_and_trailing() {
        // bare |
        assert_eq!(Braille_to_MathML("⠸⠳", "UEB").unwrap(), "<math><mo>|</mo></math>");
        // |x  (open, no close)
        let mml = Braille_to_MathML("⠸⠳⠭", "UEB").unwrap();
        assert!(mml.contains("<mo>|</mo>") && mml.contains("<mi>x</mi>"), "{mml}");
        assert!(!mml.contains("FFFD"), "{mml}");
        // 2a+b|  (trailing bar — same cell as open/close)
        let mml = Braille_to_MathML("⠼⠃⠰⠁⠐⠖⠃⠸⠳", "UEB").unwrap();
        let flat = strip_mrow_math(&mml);
        assert!(flat.contains("<mn>2</mn>") && flat.contains("<mi>a</mi>"), "{mml}");
        assert!(flat.contains("<mi>b</mi>") && flat.contains("<mo>|</mo>"), "{mml}");
        assert!(!mml.contains("FFFD") && !mml.contains("<mtext>"), "{mml}");
    }

    #[test]
    fn bare_unclosed_fences() {
        assert_eq!(Braille_to_MathML("⠨⠣", "UEB").unwrap(), "<math><mo>[</mo></math>");
        assert_eq!(Braille_to_MathML("⠸⠣", "UEB").unwrap(), "<math><mo>{</mo></math>");
        assert_eq!(Braille_to_MathML("⠸⠳", "UEB").unwrap(), "<math><mo>|</mo></math>");
        for br in ["⠐⠣⠭", "⠨⠣⠭", "⠸⠣⠭", "⠸⠳⠭"] {
            let mml = Braille_to_MathML(br, "UEB").unwrap();
            assert!(!mml.contains("FFFD"), "{br} -> {mml}");
            assert!(!mml.contains("<mo>)</mo>") && !mml.contains("<mo>]</mo>") &&
                !mml.contains("<mo>}</mo>"), "{br} -> {mml}");
        }
        // Enlarged open: table without closer — no �
        let mml = Braille_to_MathML("⠠⠐⠣", "UEB").unwrap();
        assert!(!mml.contains("FFFD"), "{mml}");
        assert!(mml.contains("<mo>(</mo>"), "{mml}");
        // G1 grouping open alone (not a MathML fence): empty body, no �
        let mml = Braille_to_MathML("⠰⠣", "UEB").unwrap();
        assert!(!mml.contains("FFFD"), "{mml}");
    }

    #[test]
    fn decimal() {
        let mml = Braille_to_MathML("⠼⠉⠲⠊", "UEB").unwrap();
        assert!(mml.contains("<mn>3.9</mn>"), "{mml}");
    }

    #[test]
    fn not_equal() {
        let mml = Braille_to_MathML("⠼⠑⠐⠤⠼⠉⠀⠐⠶⠈⠱⠀⠼⠉⠐⠤⠼⠑", "UEB").unwrap();
        assert!(mml.contains("≠") || mml.contains("&#x2260;"), "{mml}");
    }

    #[test]
    fn alg_y_eq_x_plus_4() {
        let mml = Braille_to_MathML("⠰⠽⠀⠐⠶⠀⠭⠐⠖⠼⠙", "UEB").unwrap();
        let flat = strip_mrow_math(&mml);
        assert!(flat.contains("<mi>y</mi>"));
        assert!(flat.contains("<mi>x</mi>"));
        assert!(flat.contains("<mn>4</mn>"));
    }

    #[test]
    fn fraction_y_eq_x_over_2() {
        let mml = Braille_to_MathML("⠰⠰⠰⠽⠀⠐⠶⠀⠷⠭⠨⠌⠼⠃⠾⠰⠄", "UEB").unwrap();
        assert!(mml.contains("<mfrac>"), "{mml}");
        assert!(mml.contains("<mi>x</mi>") && mml.contains("<mn>2</mn>"), "{mml}");
    }

    #[test]
    fn fraction_symbol_g1_x_plus_y_over_2() {
        // ⠰ covers only the opening ⠷. The line and closer must still bound the
        // denominator when no number (and therefore no numeric grade 1) precedes them.
        let mml = Braille_to_MathML("⠰⠷⠭⠐⠖⠽⠨⠌⠼⠃⠾", "UEB").unwrap();
        let frac = mml
            .split_once("<mfrac>")
            .and_then(|(_, rest)| rest.split_once("</mfrac>"))
            .map(|(inner, _)| inner)
            .unwrap_or("");
        let (num, den) = frac.split_once("<mn>").unwrap_or(("", ""));
        assert!(
            num.contains("<mi>x</mi>") && num.contains("<mi>y</mi>"),
            "numerator should be x+y\n{mml}"
        );
        assert!(
            den.starts_with("2</mn>"),
            "denominator should be 2\n{mml}"
        );
    }

    #[test]
    fn subscript_log() {
        // ⠰⠰⠇⠕⠛⠢⠭⠽  → log_x y
        let mml = Braille_to_MathML("⠰⠰⠇⠕⠛⠢⠭⠽", "UEB").unwrap();
        assert!(mml.contains("<msub>") || mml.contains("log"), "{mml}");
    }

    #[test]
    fn bar_over_x() {
        let mml = Braille_to_MathML("⠰⠰⠭⠱", "UEB").unwrap();
        assert!(mml.contains("<mover>"), "{mml}");
        assert!(mml.contains("<mi>x</mi>"), "{mml}");
    }

    #[test]
    fn arrow_over_x() {
        let mml = Braille_to_MathML("⠭⠰⠘⠱", "UEB").unwrap();
        assert!(mml.contains("<mover>"), "{mml}");
        assert!(mml.contains("→") || mml.contains("&#x2192;"), "{mml}");
    }

    #[test]
    fn arrow_under_x() {
        let mml = Braille_to_MathML("⠭⠰⠠⠘⠱", "UEB").unwrap();
        assert!(mml.contains("<munder>"), "{mml}");
    }

    #[test]
    fn bar_under_grouped() {
        let mml = Braille_to_MathML("⠰⠰⠣⠭⠐⠖⠽⠜⠠⠱", "UEB").unwrap();
        assert!(mml.contains("<munder>"), "{mml}");
        // Grouping must keep the bar under x+y, not only y.
        assert!(
            mml.contains("<munder><mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow>") ||
                mml.contains("<munder><mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow><mo"),
            "expected under on whole group, got {mml}"
        );
    }

    #[test]
    fn chem_h_plus() {
        let mml = Braille_to_MathML("⠠⠓⠰⠔⠐⠖", "UEB").unwrap();
        assert!(
            mml.contains("<mmultiscripts>") || mml.contains("<msup>"),
            "{mml}"
        );
        assert!(mml.contains("<mi>H</mi>"), "{mml}");
        assert!(mml.contains("<mo>+</mo>"), "{mml}");
    }

    #[test]
    fn chem_ca_oh_2() {
        let mml = Braille_to_MathML("⠰⠰⠠⠉⠁⠐⠣⠠⠕⠠⠓⠐⠜⠢⠼⠃", "UEB").unwrap();
        assert!(mml.contains("<msub>"), "{mml}");
        assert!(mml.contains("Ca") || mml.contains("<mi>C</mi>"), "{mml}");
    }

    #[test]
    fn lim_with_arrow_under() {
        let mml = Braille_to_MathML("⠰⠰⠇⠊⠍⠨⠢⠣⠭⠳⠕⠁⠜⠋⠐⠣⠭⠐⠜⠀⠐⠶⠀⠼⠁", "UEB").unwrap();
        assert!(mml.contains("<munder>") || mml.contains("lim"), "{mml}");
        assert!(mml.contains("→") || mml.contains("&#x2192;"), "{mml}");
    }

    #[test]
    fn questioned_equals_in_equation() {
        // 4 + 5 ≟ 12
        let mml = Braille_to_MathML("⠼⠙⠐⠖⠼⠑⠀⠰⠰⠦⠻⠐⠶⠀⠼⠁⠃", "UEB").unwrap();
        assert!(
            mml.contains("≟") || mml.contains("&#x225F;"),
            "expected ≟ in {mml}"
        );
    }

    #[test]
    fn standalone_arrow() {
        let mml = Braille_to_MathML("⠰⠳⠕", "UEB").unwrap();
        assert!(mml.contains("→") || mml.contains("&#x2192;"), "{mml}");
    }

    #[test]
    fn matrix_2x2_enlarged_parens() {
        // Current UEB_Rules: enlarged open + enlarged close, `⠸⠀` between rows.
        let mml = Braille_to_MathML(
            "⠠⠐⠣⠼⠁⠀⠼⠚⠠⠐⠜⠸⠀⠠⠐⠣⠼⠚⠀⠼⠁⠠⠐⠜",
            "UEB",
        )
        .unwrap();
        assert!(mml.contains("<mtable>"), "{mml}");
        assert!(mml.contains("<mtr>"), "{mml}");
        assert!(mml.contains("<mtd>"), "{mml}");
        assert!(mml.matches("<mtr>").count() == 2, "{mml}");
        assert!(mml.contains("<mo>(</mo>"), "{mml}");
    }

    /// … and ⋯ have the same braille: it is ⋯ as a whole matrix cell, and … everywhere else.
    #[test]
    fn ellipsis_in_matrix_cell() {
        let mml = Braille_to_MathML("⠠⠸⠳⠁⠀⠲⠲⠲⠀⠃⠠⠸⠳⠸⠀⠠⠸⠳⠉⠀⠲⠲⠲⠀⠙⠠⠸⠳", "UEB").unwrap();
        assert_eq!(mml.matches("⋯").count() + mml.matches("&#x22EF;").count(), 2, "{mml}");
        let mml = Braille_to_MathML("⠼⠁⠂⠀⠲⠲⠲⠂⠀⠼⠊", "UEB").unwrap();
        assert!(mml.contains('…') || mml.contains("&#x2026;"), "{mml}");
    }

    #[test]
    fn matrix_1x3_spaced_parens() {
        // Single-row matrix also uses enlarged fences under current rules.
        let mml = Braille_to_MathML("⠠⠐⠣⠼⠁⠀⠼⠃⠀⠼⠉⠠⠐⠜", "UEB").unwrap();
        assert!(mml.contains("<mtable>"), "{mml}");
        assert!(mml.matches("<mtd>").count() == 3, "{mml}");
    }

    #[test]
    fn determinant_2x2_enlarged() {
        let mml = Braille_to_MathML(
            "⠠⠸⠳⠁⠀⠃⠠⠸⠳⠸⠀⠠⠸⠳⠉⠀⠙⠠⠸⠳",
            "UEB",
        )
        .unwrap();
        assert!(mml.contains("<mtable>"), "{mml}");
        assert!(mml.contains("<mo>|</mo>"), "{mml}");
    }

    #[test]
    fn unbracketed_mtable_multiple_lines() {
        let mml = Braille_to_MathML(
            "⠰⠭⠀⠐⠶⠀⠋⠐⠣⠞⠐⠜⠸⠀⠰⠽⠀⠐⠶⠀⠛⠐⠣⠞⠐⠜",
            "UEB",
        )
        .unwrap();
        assert!(mml.contains("<mtable>"), "{mml}");
        assert!(!mml.contains("<mrow><mo>(</mo><mtable>"), "{mml}");
        assert_eq!(mml.matches("<mtr>").count(), 2, "{mml}");
        assert!(mml.contains("<mi>x</mi>"), "{mml}");
        assert!(mml.contains("<mi>y</mi>"), "{mml}");
    }

    #[test]
    fn matrix_multiplication_two_tables() {
        // GTM 15.2 second example (linearized): two adjacent bracketed matrices.
        let mml = Braille_to_MathML(
            "⠠⠨⠣⠼⠁⠀⠼⠃⠀⠼⠉⠠⠨⠜⠸⠀⠠⠨⠣⠼⠙⠀⠼⠑⠀⠼⠋⠠⠨⠜⠠⠨⠣⠼⠁⠀⠼⠃⠠⠨⠜⠸⠀⠠⠨⠣⠐⠤⠼⠉⠀⠼⠙⠠⠨⠜⠸⠀⠠⠨⠣⠼⠑⠀⠐⠤⠼⠋⠠⠨⠜",
            "UEB",
        )
        .unwrap();
        assert_eq!(mml.matches("<mtable>").count(), 2, "{mml}");
        assert!(mml.contains("<mo>[</mo>"), "{mml}");
    }

    /// Symbols that begin with the numeric indicator cell are symbols, not numbers
    /// (infinity ⠼⠿, parallel ⠼⠇, not parallel ⠼⠇⠈⠱, perpendicular ⠼⠤).
    #[test]
    fn symbols_starting_with_numeric_indicator() {
        assert_ueb("⠼⠿", &["&#x221E;"]);
        assert_ueb("⠠⠁⠀⠼⠇⠀⠠⠃", &["&#x2225;", "<mi>B</mi>"]);
        assert_ueb("⠠⠁⠀⠼⠇⠈⠱⠀⠠⠃", &["&#x2226;", "<mi>B</mi>"]);
        // ⊥ and ⟂ share these cells
        let mml = Braille_to_MathML("⠠⠁⠀⠼⠤⠀⠠⠃", "UEB").unwrap();
        assert!(mml.contains("&#x22A5;") || mml.contains("&#x27C2;"), "{mml}");
        // a number right after the symbol is still read as a number
        assert_ueb("⠼⠿⠐⠖⠼⠃", &["&#x221E;", "<mn>2</mn>"]);
    }

    /// An arrow with no shaft cells has a medium shaft (GTM 13.3), so the arrow with `⠒⠒` written out is the same one.
    /// That is true with tips and a stroke too, but a long or short shaft is a different arrow.
    #[test]
    fn medium_shaft_is_the_default() {
        assert_ueb("⠭⠀⠰⠳⠒⠒⠕⠀⠽", &["<mo>&#x2192;</mo>"]);
        assert_ueb("⠭⠀⠰⠳⠺⠒⠒⠗⠕⠀⠽", &["<mo>&#x2194;</mo>"]);
        assert_ueb("⠭⠀⠰⠳⠒⠒⠕⠈⠱⠀⠽", &["<mo>&#x219B;</mo>"]);
        assert_ueb("⠭⠀⠳⠒⠒⠕⠀⠽", &["<mo>&#x2192;</mo>"]);
        assert_ueb("⠭⠀⠰⠳⠒⠒⠒⠕⠀⠽", &["<mo>&#x27F6;</mo>"]);
        assert_ueb("⠭⠀⠰⠳⠒⠕⠀⠽", &["<mtext>"]);
    }

    /// GTM 16: the equilibrium arrows. ⠸⠶ alone is the start of an underlined passage.
    #[test]
    fn equilibrium_arrows() {
        assert_ueb("⠰⠐⠸⠶", &["<mo>&#x2942;</mo>"]);
        assert_ueb("⠰⠈⠸⠶", &["<mo>&#x2944;</mo>"]);
        assert_ueb("⠰⠘⠸⠶", &["<mo>&#x21CC;</mo>"]);
    }
}
