//! The commands of the siunitx package: numbers (`\num{1.2e3}`), units (`\unit{\kilo\metre\per\second}`), and
//! quantities, which are both (`\qty{3}{\metre}`). The version 2 names (`\SI`, `\si`, `\SIrange`, `\SIlist`) are read
//! too.
//!
//! The LaTeX grammar reads the arguments of a command as text (balanced braces) and gives them to [`read`]. A
//! number or a unit is not LaTeX math, so it is read here, not by the grammar. What is math (an exponent such as
//! `^{1/2}`, or a number siunitx would not accept) goes back to the grammar.
//!
//! The units are an `mrow` (or one `mi`) with `intent=":unit"`, which is how speech knows to say "metres". The symbol
//! of each unit and prefix command is in `Rules/Braille/LaTeX/definitions.yaml`, which
//! `PythonScripts/siunitx_units.py` makes from the English unit names in the speech definitions.
//!
//! How `\per` is shown is the `LaTeX_PerMode` preference (`NegativeExponent`, `Slash`, or `Fraction`), unless the
//! command has a `per-mode` option. The other options are read and ignored.
//!
//! Digits are not grouped and the decimal marker is the one that was typed, which is not what siunitx prints.

#![allow(clippy::needless_return)]

use super::super::expr::bx;
use super::super::Expr;
use super::{bracket_at, group_at};
use crate::parser::latex_symbols;

/// A siunitx command
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Command {
    /// `\num` and `\tablenum`
    Num,
    /// `\numlist{1;2;3}`
    NumList,
    /// `\numrange{1}{2}`
    NumRange,
    /// `\numproduct{1 x 2}`
    NumProduct,
    /// `\unit` and `\si`
    Unit,
    /// `\qty` and `\complexqty`
    Qty,
    /// `\SI{number}[pre-unit]{unit}`, from version 2
    SI,
    /// `\qtylist` and `\SIlist`
    QtyList,
    /// `\qtyrange` and `\SIrange`
    QtyRange,
    /// `\qtyproduct{1 x 2}{\metre}`
    QtyProduct,
    /// `\ang{1;2;3}`: degrees, minutes, and seconds
    Ang,
}

impl Command {
    /// How many `{…}` arguments the command has
    fn arguments(self) -> usize {
        return match self {
            Command::Num | Command::NumList | Command::NumProduct | Command::Unit | Command::Ang => 1,
            Command::NumRange | Command::Qty | Command::SI | Command::QtyList | Command::QtyProduct => 2,
            Command::QtyRange => 3,
        };
    }
}

/// The siunitx command named `name`
pub(super) fn command(name: &str) -> Option<Command> {
    return Some(match name {
        "num" | "tablenum" | "complexnum" => Command::Num,
        "numlist" => Command::NumList,
        "numrange" => Command::NumRange,
        "numproduct" => Command::NumProduct,
        "unit" | "si" => Command::Unit,
        "qty" | "complexqty" => Command::Qty,
        "SI" => Command::SI,
        "qtylist" | "SIlist" => Command::QtyList,
        "qtyrange" | "SIrange" => Command::QtyRange,
        "qtyproduct" => Command::QtyProduct,
        "ang" => Command::Ang,
        _ => return None,
    });
}

/// How `\per` is shown
#[derive(Clone, Copy, PartialEq, Debug)]
enum PerMode {
    /// m s⁻¹
    NegativeExponent,
    /// m/s
    Slash,
    /// m over s
    Fraction,
}

/// The arguments of a command after its name, as text
struct Arguments {
    /// What is in `[…]` before the first argument
    options: String,
    /// What is in each `{…}`. Arguments that were not typed yet are not here.
    groups: Vec<String>,
    /// `\SI{10}[\$]{}`: what is in `[…]` before the unit
    pre_unit: Option<String>,
    /// The length of the text that was read
    len: usize,
}

/// Read the arguments of `command` at the start of `rest`. A group that is not closed goes to the end of `rest`.
fn arguments(rest: &str, command: Command) -> Arguments {
    let mut at = 0;
    let options = bracket_at(rest, &mut at).unwrap_or_default();
    let mut groups = Vec::new();
    let mut pre_unit = None;
    for i in 0..command.arguments() {
        if command == Command::SI && i == 1 {
            pre_unit = bracket_at(rest, &mut at);
        }
        match group_at(rest, &mut at) {
            Some(group) => groups.push(group),
            None => break,
        }
    }
    return Arguments { options, groups, pre_unit, len: at };
}

/// What the parser needs to read a siunitx command: the text after its name, and a way to read LaTeX math.
/// Gives back the math and the length of the text that was read.
pub(super) fn read(rest: &str, command: Command, math: &dyn Fn(&str) -> Expr) -> (Expr, usize) {
    let args = arguments(rest, command);
    let per = per_mode(&args.options);
    let reader = Reader { per, math };
    let arg = |i: usize| args.groups.get(i).map_or("", String::as_str);
    let expr = match command {
        Command::Num => reader.number(arg(0), false),
        Command::NumList => list(arg(0).split(';').map(|n| reader.number(n, false)).collect()),
        Command::NumRange => range(reader.number(arg(0), false), reader.number(arg(1), false)),
        Command::NumProduct => product(product_parts(arg(0)).iter().map(|n| reader.number(n, false)).collect()),
        Command::Unit => reader.unit(arg(0)),
        Command::Qty => reader.quantity(arg(0), arg(1)),
        Command::SI => {
            let quantity = reader.quantity(arg(0), arg(1));
            match args.pre_unit.as_deref().map(str::trim) {
                Some(pre) if !pre.is_empty() => Expr::Row(vec![math(pre), quantity]),
                _ => quantity,
            }
        }
        Command::QtyList => list(arg(0).split(';').map(|n| reader.quantity(n, arg(1))).collect()),
        Command::QtyRange => range(reader.quantity(arg(0), arg(2)), reader.quantity(arg(1), arg(2))),
        Command::QtyProduct => product(product_parts(arg(0)).iter().map(|n| reader.quantity(n, arg(1))).collect()),
        Command::Ang => reader.angle(arg(0)),
    };
    return (expr, args.len);
}

/// The `per-mode` option, or else the `LaTeX_PerMode` preference
fn per_mode(options: &str) -> PerMode {
    for option in options.split(',') {
        if let Some((key, value)) = option.split_once('=') &&
           key.trim() == "per-mode" {
            return match value.trim() {
                "fraction" | "symbol-or-fraction" => PerMode::Fraction,
                "symbol" | "repeated-symbol" | "single-symbol" => PerMode::Slash,
                _ => PerMode::NegativeExponent,
            };
        }
    }
    let preference = crate::prefs::PreferenceManager::get().borrow().pref_to_string("LaTeX_PerMode");
    return match preference.as_str() {
        "Slash" => PerMode::Slash,
        "Fraction" => PerMode::Fraction,
        _ => PerMode::NegativeExponent,
    };
}

/// The numbers of `\numproduct`, which `x` or `\times` separate
fn product_parts(text: &str) -> Vec<String> {
    return text.replace("\\times", "×").split(['x', '×']).map(str::to_string).collect();
}

/// `1, 2 and 3`
fn list(items: Vec<Expr>) -> Expr {
    let count = items.len();
    let mut row = Vec::new();
    for (i, item) in items.into_iter().enumerate() {
        if i > 0 {
            row.push(if i + 1 == count { Expr::Text("and".into()) } else { Expr::Operator(",".into()) });
        }
        row.push(item);
    }
    return one_or_row(row);
}

/// `1 to 2`
fn range(from: Expr, to: Expr) -> Expr {
    return Expr::Row(vec![from, Expr::Text("to".into()), to]);
}

/// `1 × 2 × 3`
fn product(items: Vec<Expr>) -> Expr {
    let mut row = Vec::new();
    for (i, item) in items.into_iter().enumerate() {
        if i > 0 {
            row.push(Expr::Operator("×".into()));
        }
        row.push(item);
    }
    return one_or_row(row);
}

/// The one item of `row`, or a row
fn one_or_row(mut row: Vec<Expr>) -> Expr {
    return if row.len() == 1 { row.pop().unwrap() } else { Expr::Row(row) };
}

/// Reads numbers and units, which differs only in how `\per` is shown and how math is read
struct Reader<'a> {
    per: PerMode,
    math: &'a dyn Fn(&str) -> Expr,
}

impl Reader<'_> {
    /// A number. With `with_unit`, an uncertainty or a complex number is in parentheses, so the unit is of all of it.
    /// Text that is not a siunitx number is read as math.
    fn number(&self, text: &str, with_unit: bool) -> Expr {
        let cleaned = clean_number(text);
        if cleaned.is_empty() {
            return Expr::Row(vec![]);
        }
        return match read_number(&cleaned) {
            Some(number) => number.to_expr(with_unit),
            None => (self.math)(text.trim()),
        };
    }

    /// A number and a unit. A percent sign is not a unit; it follows the number.
    fn quantity(&self, number: &str, unit: &str) -> Expr {
        let units = read_units(unit, self.math);
        let number = self.number(number, !units.is_empty());
        if units.is_empty() {
            return number;
        }
        if let [Item::Factor(factor)] = units.as_slice() &&
           factor.symbol == "%" && factor.power.is_none() && factor.qualifier.is_none() && !factor.per {
            return Expr::Row(vec![number, Expr::Operator("%".into())]);
        }
        return Expr::Row(vec![number, self.layout(units)]);
    }

    /// A unit on its own
    fn unit(&self, text: &str) -> Expr {
        let units = read_units(text, self.math);
        return if units.is_empty() { Expr::Row(vec![]) } else { self.layout(units) };
    }

    /// `\ang{1;2;3}`: 1°2′3″. The marks are units, so speech says "1 degree 2 minutes 3 seconds". A part that is
    /// empty is left out.
    fn angle(&self, text: &str) -> Expr {
        let mut row = Vec::new();
        for (part, mark) in text.split(';').zip(["°", "′", "″"]) {
            if !part.trim().is_empty() {
                row.push(self.number(part, false));
                row.push(unit_mark(mark));
            }
        }
        return one_or_row(row);
    }

    /// The units, with `\per` shown as `self.per` says, as an `mrow` with `intent=":unit"`
    fn layout(&self, items: Vec<Item>) -> Expr {
        let has_per = items.iter().any(|item| matches!(item, Item::Factor(f) if f.per));
        let body = if !has_per || self.per == PerMode::NegativeExponent {
            one_or_row(items.into_iter().map(|item| item.into_expr(self.math, true)).collect())
        } else {
            let (over, under): (Vec<Item>, Vec<Item>) = items.into_iter().partition(|item| !matches!(item, Item::Factor(f) if f.per));
            let under_count = under.len();
            let over = if over.is_empty() {
                Expr::Number("1".into())
            } else {
                one_or_row(over.into_iter().map(|item| item.into_expr(self.math, false)).collect())
            };
            let under = one_or_row(under.into_iter().map(|item| item.into_expr(self.math, false)).collect());
            match self.per {
                PerMode::Fraction => Expr::Frac(bx(over), bx(under)),
                _ if under_count > 1 => Expr::Row(vec![over, Expr::Operator("/".into()), Expr::Fenced { open: "(".into(), close: Some(")".into()), body: bx(under) }]),
                _ => Expr::Row(vec![over, Expr::Operator("/".into()), under]),
            }
        };
        return Expr::Intent { intent: ":unit".into(), body: bx(body) };
    }
}

/// A unit that is one symbol, such as `°`
fn unit_mark(symbol: &str) -> Expr {
    return Expr::Intent { intent: ":unit".into(), body: bx(Expr::StyledIdent { text: symbol.into(), mathvariant: "normal".into() }) };
}

// ---------- Numbers

/// A number as siunitx reads it
#[derive(Debug, Default, PartialEq)]
struct Number {
    /// `<`, `\approx`, …
    comparator: Option<&'static str>,
    /// The sign before the number
    sign: Option<&'static str>,
    /// The real part, if there is one
    real: Option<String>,
    /// The uncertainty of the real part
    uncertainty: Option<Uncertainty>,
    /// The imaginary part: its sign (when there is a real part), its digits, and `i` or `j`
    imaginary: Option<(Option<&'static str>, String, char)>,
    /// The power of ten: its sign and its digits
    exponent: Option<(Option<&'static str>, String)>,
}

/// The uncertainty of a number
#[derive(Debug, PartialEq)]
enum Uncertainty {
    /// `1.23(4)`: the digits in parentheses are the last places of the number. It is shown as ± 0.04, as siunitx does with
    /// `uncertainty-mode = separate`, so that it isn't read as 1.23 times 4.
    Compact(String),
    /// `1.23 \pm 0.04`
    Separate(String),
}

const COMPARATORS: &[(&str, &str)] = &[
    ("<=", "≤"), (">=", "≥"), ("\\approx", "≈"), ("\\leq", "≤"), ("\\le", "≤"), ("\\geq", "≥"), ("\\ge", "≥"),
    ("\\sim", "∼"), ("\\ll", "≪"), ("\\gg", "≫"), ("\\neq", "≠"), ("\\ne", "≠"), ("<", "<"), (">", ">"),
];

const SIGNS: &[(&str, &str)] = &[("+-", "±"), ("-+", "∓"), ("\\pm", "±"), ("\\mp", "∓"), ("+", "+"), ("-", "-")];

/// The number without what doesn't change it: white space, braces, and spaces such as `\,`
fn clean_number(text: &str) -> String {
    let mut cleaned = text.to_string();
    for space in ["\\,", "\\;", "\\:", "\\!", "\\ ", "~", "{", "}"] {
        cleaned = cleaned.replace(space, "");
    }
    cleaned.retain(|c| !c.is_whitespace());
    return cleaned;
}

/// Read a number that has been through [`clean_number`]. `None` if it isn't one.
fn read_number(text: &str) -> Option<Number> {
    let mut rest = text;
    let mut number = Number { comparator: take_one_of(&mut rest, COMPARATORS), ..Number::default() };
    let sign = take_one_of(&mut rest, SIGNS);
    let digits = take_decimal(&mut rest);
    let root = take_root(&mut rest);
    if let Some(root) = root {
        // Only an imaginary part: `2i`, `i2`, or `i`
        let digits = if digits.is_empty() { take_decimal(&mut rest) } else { digits };
        number.sign = sign;
        number.imaginary = Some((None, digits, root));
    } else {
        number.sign = sign;
        if !digits.is_empty() {
            number.real = Some(digits.clone());
            number.uncertainty = take_uncertainty(&mut rest);
            // The imaginary part after the real part has a sign: `1+2i`
            let before = rest;
            if let Some(sign) = take_one_of(&mut rest, &SIGNS[4..]) {
                let mut imaginary = take_decimal(&mut rest);
                match take_root(&mut rest) {
                    Some(root) => {
                        if imaginary.is_empty() {
                            imaginary = take_decimal(&mut rest);
                        }
                        number.imaginary = Some((Some(sign), imaginary, root));
                    }
                    None => rest = before,
                }
            }
        }
    }
    if let Some(marker) = rest.chars().next().filter(|c| matches!(c, 'e' | 'E' | 'd' | 'D')) {
        rest = &rest[marker.len_utf8()..];
        let sign = take_one_of(&mut rest, &SIGNS[4..]);
        let digits = rest.chars().take_while(char::is_ascii_digit).count();
        if digits == 0 {
            return None;
        }
        number.exponent = Some((sign, rest[..digits].to_string()));
        rest = &rest[digits..];
    }
    if !rest.is_empty() || (number.real.is_none() && number.imaginary.is_none() && number.exponent.is_none()) {
        return None;
    }
    return Some(number);
}

/// The first of `choices` that `rest` starts with, and `rest` moved past it. A command must not go on with a letter.
fn take_one_of(rest: &mut &str, choices: &[(&str, &'static str)]) -> Option<&'static str> {
    for (text, out) in choices {
        if let Some(after) = rest.strip_prefix(text) &&
           !(text.starts_with('\\') && after.starts_with(|c: char| c.is_ascii_alphabetic())) {
            *rest = after;
            return Some(out);
        }
    }
    return None;
}

/// Digits with a decimal marker (`.` or `,`) in them or before them
fn take_decimal(rest: &mut &str) -> String {
    let integer = rest.chars().take_while(char::is_ascii_digit).count();
    let mut len = integer;
    if rest[len..].starts_with(['.', ',']) {
        let fraction = rest[len + 1..].chars().take_while(char::is_ascii_digit).count();
        if fraction > 0 || integer > 0 {
            len += 1 + fraction;
        }
    }
    let digits = rest[..len].to_string();
    *rest = &rest[len..];
    return digits;
}

/// `i` or `j`, the imaginary root
fn take_root(rest: &mut &str) -> Option<char> {
    let root = rest.chars().next().filter(|c| matches!(c, 'i' | 'j'))?;
    *rest = &rest[1..];
    return Some(root);
}

/// An uncertainty: `(4)`, which is in the last places of the number, or `\pm 0.04`
fn take_uncertainty(rest: &mut &str) -> Option<Uncertainty> {
    if let Some(after) = rest.strip_prefix('(') {
        let len = after.find(')')?;
        let uncertainty = &after[..len];
        if uncertainty.is_empty() || !uncertainty.chars().all(|c| c.is_ascii_digit() || c == '.' || c == ',') {
            return None;
        }
        *rest = &after[len + 1..];
        return Some(Uncertainty::Compact(uncertainty.to_string()));
    }
    let before = *rest;
    if matches!(take_one_of(rest, &SIGNS[..4]), Some("±")) {
        let uncertainty = take_decimal(rest);
        if !uncertainty.is_empty() {
            return Some(Uncertainty::Separate(uncertainty));
        }
    }
    *rest = before;
    return None;
}

/// The value of the compact uncertainty `digits` of `number`: they are its last places, so `1.23(4)` is ± 0.04,
/// `1.2(15)` is ± 1.5, and `123(4)` is ± 4. Digits with a decimal marker are already the value.
fn compact_uncertainty(number: &str, digits: &str) -> String {
    let Some(marker_at) = number.find(['.', ',']) else { return digits.to_string() };
    if digits.contains(['.', ',']) {
        return digits.to_string();
    }
    let marker = &number[marker_at..marker_at + 1];
    let places = number.len() - marker_at - 1;
    if digits.len() > places {
        let whole = digits.len() - places;
        return format!("{}{marker}{}", &digits[..whole], &digits[whole..]);
    }
    return format!("0{marker}{}{digits}", "0".repeat(places - digits.len()));
}

impl Number {
    /// The math for the number
    fn to_expr(&self, with_unit: bool) -> Expr {
        let mut value = Vec::new();
        if let Some(sign) = self.sign {
            value.push(Expr::Operator(sign.into()));
        }
        if let Some(real) = &self.real {
            value.push(Expr::Number(real.clone()));
            match &self.uncertainty {
                Some(Uncertainty::Compact(digits)) => {
                    value.push(Expr::Operator("±".into()));
                    value.push(Expr::Number(compact_uncertainty(real, digits)));
                }
                Some(Uncertainty::Separate(uncertainty)) => {
                    value.push(Expr::Operator("±".into()));
                    value.push(Expr::Number(uncertainty.clone()));
                }
                None => {}
            }
        }
        if let Some((sign, digits, root)) = &self.imaginary {
            if let Some(sign) = sign {
                value.push(Expr::Operator((*sign).into()));
            }
            if !digits.is_empty() {
                value.push(Expr::Number(digits.clone()));
            }
            value.push(Expr::Identifier(root.to_string()));
        }
        let has_parts = self.uncertainty.is_some() || (self.real.is_some() && self.imaginary.is_some());
        let mut value = if has_parts && (with_unit || self.exponent.is_some()) {
            vec![Expr::Fenced { open: "(".into(), close: Some(")".into()), body: bx(one_or_row(value)) }]
        } else {
            value
        };
        if let Some((sign, digits)) = &self.exponent {
            let power = match sign {
                Some(sign) if *sign != "+" => Expr::Row(vec![Expr::Operator((*sign).into()), Expr::Number(digits.clone())]),
                _ => Expr::Number(digits.clone()),
            };
            let ten = Expr::Sup(bx(Expr::Number("10".into())), bx(power));
            if value.is_empty() {
                value.push(ten);
            } else {
                value.push(Expr::Operator("×".into()));
                value.push(ten);
            }
        }
        if let Some(comparator) = self.comparator {
            value.insert(0, Expr::Operator(comparator.into()));
        }
        return one_or_row(value);
    }
}

// ---------- Units

/// A unit, with its prefix and power
#[derive(Debug, Default, PartialEq)]
struct Factor {
    /// The prefix and the unit, such as `km`
    symbol: String,
    /// The power, as LaTeX (`2`, `-1`, `1/2`)
    power: Option<String>,
    /// After `\per`
    per: bool,
    /// What `\of{…}` or `_` put under it
    qualifier: Option<String>,
}

/// A piece of a unit
#[derive(Debug, PartialEq)]
enum Item {
    Factor(Factor),
    /// An operator that was typed, such as `/` in `m/s`
    Operator(String),
}

impl Item {
    /// The math for this piece. With `negate_per`, a unit after `\per` has a negative power.
    fn into_expr(self, math: &dyn Fn(&str) -> Expr, negate_per: bool) -> Expr {
        let factor = match self {
            Item::Operator(op) => return Expr::Operator(op),
            Item::Factor(factor) => factor,
        };
        let mut base = Expr::StyledIdent { text: factor.symbol, mathvariant: "normal".into() };
        if let Some(qualifier) = &factor.qualifier {
            // A qualifier is upright text, such as `max`. It is not the function `max`.
            let qualifier = qualifier.trim();
            let qualifier = if !qualifier.is_empty() && qualifier.chars().all(char::is_alphabetic) {
                Expr::StyledIdent { text: qualifier.to_string(), mathvariant: "normal".into() }
            } else {
                math(qualifier)
            };
            base = Expr::Sub(bx(base), bx(qualifier));
        }
        let power = factor.power.as_deref().map(|power| script(power, math));
        let power = if factor.per && negate_per {
            Some(match power {
                None => Expr::Row(vec![Expr::Operator("-".into()), Expr::Number("1".into())]),
                Some(Expr::Row(mut v)) if v.len() == 2 && v[0] == Expr::Operator("-".into()) => v.pop().unwrap(),
                Some(other) => Expr::Row(vec![Expr::Operator("-".into()), other]),
            })
        } else {
            power
        };
        return match power {
            Some(power) => Expr::Sup(bx(base), bx(power)),
            None => base,
        };
    }
}

/// A power or a qualifier: a number (maybe negative), or math
fn script(text: &str, math: &dyn Fn(&str) -> Expr) -> Expr {
    let trimmed = text.trim();
    let (sign, digits) = match trimmed.strip_prefix('-') {
        Some(digits) => (true, digits),
        None => (false, trimmed),
    };
    if !digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit()) {
        let number = Expr::Number(digits.to_string());
        return if sign { Expr::Row(vec![Expr::Operator("-".into()), number]) } else { number };
    }
    return math(trimmed);
}

/// What is waiting for the next unit
#[derive(Default)]
struct Pending {
    prefix: String,
    per: bool,
    power: Option<String>,
}

/// Read the units in `text`: commands such as `\kilo\metre\per\second`, or units as they print, such as `km/s^2`
fn read_units(text: &str, math: &dyn Fn(&str) -> Expr) -> Vec<Item> {
    let mut items = Vec::new();
    let mut pending = Pending::default();
    let mut word = String::new();
    read_units_into(text, math, &mut items, &mut pending, &mut word);
    end_word(&mut items, &mut pending, &mut word);
    return items;
}

/// Read the units in `text` and add them to `items`. `word` is a unit that is being typed out letter by letter.
fn read_units_into(text: &str, math: &dyn Fn(&str) -> Expr, items: &mut Vec<Item>, pending: &mut Pending, word: &mut String) {
    let mut at = 0;
    while let Some(ch) = text[at..].chars().next() {
        at += ch.len_utf8();
        match ch {
            '\\' => {
                let name_len = text[at..].chars().take_while(char::is_ascii_alphabetic).count();
                if name_len == 0 {
                    // `\%`, `\,`, …
                    let Some(next) = text[at..].chars().next() else { break };
                    at += next.len_utf8();
                    if next == '%' {
                        end_word(items, pending, word);
                        word.push('%');
                        end_word(items, pending, word);
                    } else if !matches!(next, ',' | ';' | ':' | '!' | ' ') {
                        word.push(next);
                    }
                    continue;
                }
                let name = &text[at..at + name_len];
                at += name_len;
                // As in TeX, a space after a command name only ends the name: `\mu m` is µm
                at = text.len() - text[at..].trim_start().len();
                read_command(name, text, &mut at, math, items, pending, word);
            }
            '.' | '~' | '{' | '}' => end_word(items, pending, word),
            c if c.is_whitespace() => end_word(items, pending, word),
            '/' | '(' | ')' | '*' | '·' | '⋅' => {
                end_word(items, pending, word);
                let op = if matches!(ch, '*' | '·') { '⋅' } else { ch };
                items.push(Item::Operator(op.to_string()));
            }
            '^' | '_' => {
                end_word(items, pending, word);
                let script = script_at(text, &mut at);
                if let Some(Item::Factor(factor)) = items.last_mut() {
                    if ch == '^' {
                        factor.power = Some(script);
                    } else {
                        factor.qualifier = Some(script);
                    }
                }
            }
            _ => word.push(ch),
        }
    }
}

/// Act on the command `name`, which is in a unit. `*at` is after its name and moves past its arguments.
fn read_command(name: &str, text: &str, at: &mut usize, math: &dyn Fn(&str) -> Expr, items: &mut Vec<Item>, pending: &mut Pending, word: &mut String) {
    let found = latex_symbols::with_siunitx(|tables| {
        if let Some(symbol) = tables.prefixes.get(name) {
            return Some(Found::Prefix(symbol.clone()));
        }
        if let Some(symbol) = tables.units.get(name) {
            return Some(Found::Unit(symbol.clone()));
        }
        return tables.abbreviations.get(name).map(|commands| Found::Abbreviation(commands.clone()));
    }).flatten();
    match found {
        Some(Found::Prefix(symbol)) => {
            end_word(items, pending, word);
            pending.prefix.push_str(&symbol);
        }
        Some(Found::Unit(symbol)) => {
            end_word(items, pending, word);
            word.push_str(&symbol);
            end_word(items, pending, word);
        }
        Some(Found::Abbreviation(commands)) => read_units_into(&commands, math, items, pending, word),
        None => {
            match name {
                "per" => {
                    end_word(items, pending, word);
                    pending.per = true;
                }
                "square" | "cubic" => {
                    end_word(items, pending, word);
                    pending.power = Some(if name == "square" { "2" } else { "3" }.into());
                }
                "raiseto" => {
                    end_word(items, pending, word);
                    pending.power = Some(group_at(text, at).unwrap_or_default());
                }
                "squared" | "cubed" | "tothe" | "of" => {
                    end_word(items, pending, word);
                    let value = match name {
                        "squared" => "2".to_string(),
                        "cubed" => "3".to_string(),
                        _ => group_at(text, at).unwrap_or_default(),
                    };
                    if let Some(Item::Factor(factor)) = items.last_mut() {
                        if name == "of" {
                            factor.qualifier = Some(value);
                        } else {
                            factor.power = Some(value);
                        }
                    }
                }
                // `\highlight{red}` and `\cancel` change how the next unit looks, which is not kept
                "highlight" => {
                    let _ = group_at(text, at);
                }
                "cancel" => {}
                // An upright unit typed in a math font command, such as `\mathrm{\mu}m` (how MathCAT's LaTeX writes µm)
                "mathrm" | "text" | "mathup" | "textup" => {
                    if let Some(group) = group_at(text, at) {
                        read_units_into(&group, math, items, pending, word);
                    }
                }
                "times" | "cdot" => {
                    end_word(items, pending, word);
                    items.push(Item::Operator(if name == "times" { "×" } else { "⋅" }.into()));
                }
                // A symbol such as `\Omega` or `\mu` is part of a unit that is typed out
                _ => match latex_symbols::match_prefix(&format!("\\{name}")) {
                    Some((out, len)) if len == name.len() + 1 => word.push_str(&out.text),
                    _ => word.push_str(name),
                },
            }
        }
    }
}

/// What a command in a unit is
enum Found {
    Prefix(String),
    Unit(String),
    Abbreviation(String),
}

/// The script after `^` or `_`: a group, or a number (maybe negative), or one character
fn script_at(text: &str, at: &mut usize) -> String {
    if let Some(group) = group_at(text, at) {
        return group;
    }
    let rest = text[*at..].trim_start();
    *at = text.len() - rest.len();
    let sign = usize::from(rest.starts_with('-'));
    let digits = rest[sign..].chars().take_while(char::is_ascii_digit).count();
    let len = if digits > 0 { sign + digits } else { rest.chars().next().map_or(0, char::len_utf8) };
    *at += len;
    return rest[..len].to_string();
}

/// The unit `word` is complete: add it, with the prefix and `\per` that are waiting for it
fn end_word(items: &mut Vec<Item>, pending: &mut Pending, word: &mut String) {
    if word.is_empty() {
        return;
    }
    let pending = std::mem::take(pending);
    items.push(Item::Factor(Factor {
        symbol: siunitx_symbol(&(pending.prefix + word)),
        power: pending.power,
        per: pending.per,
        qualifier: None,
    }));
    word.clear();
}

/// A unit symbol with the characters siunitx prints: µ (U+00B5), not μ; Ω (U+03A9), not the ohm sign; °C, not ℃;
/// and K and Å, not the kelvin and angstrom signs. Then a unit typed with either reads the same.
fn siunitx_symbol(symbol: &str) -> String {
    return symbol.replace('\u{03BC}', "\u{00B5}")
        .replace('\u{2126}', "\u{03A9}")
        .replace('\u{2103}', "°C")
        .replace('\u{212A}', "K")
        .replace('\u{212B}', "\u{00C5}");
}

#[cfg(test)]
mod tests {
    use super::super::super::Braille_to_MathML;

    fn mml(src: &str) -> String {
        crate::set_rules_dir(crate::abs_rules_dir_path()).unwrap();
        return Braille_to_MathML(src, "LaTeX").unwrap_or_else(|e| panic!("parse failed for {src:?}: {e}"));
    }

    /// `\num` keeps the digits as one `mn`, and makes `e3` a power of ten
    #[test]
    fn numbers() {
        assert_eq!(mml(r"\num{12345}"), "<math><mn>12345</mn></math>");
        assert_eq!(mml(r"\num{1 234.5}"), "<math><mn>1234.5</mn></math>");
        assert_eq!(mml(r"\num{-1.5}"), "<math><mrow><mo>-</mo><mn>1.5</mn></mrow></math>");
        assert_eq!(mml(r"\num{1.2e3}"), "<math><mrow><mn>1.2</mn><mo>&#xD7;</mo><msup><mn>10</mn><mn>3</mn></msup></mrow></math>");
        assert_eq!(mml(r"\num{e-3}"), "<math><msup><mn>10</mn><mrow><mo>-</mo><mn>3</mn></mrow></msup></math>");
        assert_eq!(mml(r"\num{\approx 5}"), "<math><mrow><mo>&#x2248;</mo><mn>5</mn></mrow></math>");
    }

    /// An uncertainty in parentheses is the last places of the number, and is shown after ±. One after ± is in parentheses
    /// with the number when a unit or a power of ten is after them.
    #[test]
    fn uncertainties() {
        let separate = "<mn>1.23</mn><mo>&#xB1;</mo><mn>0.04</mn>";
        assert_eq!(mml(r"\num{1.23(4)}"), format!("<math><mrow>{separate}</mrow></math>"));
        assert_eq!(
            mml(r"\qty{1.23(4)}{\metre}"),
            format!(r#"<math><mrow><mrow><mo>(</mo><mrow>{separate}</mrow><mo>)</mo></mrow><mi intent=":unit" mathvariant="normal">m</mi></mrow></math>"#)
        );
        assert_eq!(mml(r"\num{1.2(15)}"), "<math><mrow><mn>1.2</mn><mo>&#xB1;</mo><mn>1.5</mn></mrow></math>");
        assert_eq!(mml(r"\num{123(4)}"), "<math><mrow><mn>123</mn><mo>&#xB1;</mo><mn>4</mn></mrow></math>");
        assert_eq!(mml(r"\num{1,23(4)}"), "<math><mrow><mn>1,23</mn><mo>&#xB1;</mo><mn>0,04</mn></mrow></math>");
        assert_eq!(mml(r"\num{1.23 \pm 0.04}"), "<math><mrow><mn>1.23</mn><mo>&#xB1;</mo><mn>0.04</mn></mrow></math>");
        assert_eq!(
            mml(r"\num{1.2 +- 0.3 e4}"),
            "<math><mrow><mrow><mo>(</mo><mrow><mn>1.2</mn><mo>&#xB1;</mo><mn>0.3</mn></mrow><mo>)</mo></mrow><mo>&#xD7;</mo><msup><mn>10</mn><mn>4</mn></msup></mrow></math>"
        );
    }

    /// Complex numbers have `i` or `j` before or after the digits
    #[test]
    fn complex_numbers() {
        assert_eq!(mml(r"\num{1+2i}"), "<math><mrow><mn>1</mn><mo>+</mo><mn>2</mn><mi>i</mi></mrow></math>");
        assert_eq!(mml(r"\complexnum{3-j4}"), "<math><mrow><mn>3</mn><mo>-</mo><mn>4</mn><mi>j</mi></mrow></math>");
        assert_eq!(mml(r"\num{2i}"), "<math><mrow><mn>2</mn><mi>i</mi></mrow></math>");
    }

    /// What is not a siunitx number is read as math
    #[test]
    fn not_a_number_is_math() {
        assert_eq!(mml(r"\num{x}"), "<math><mi>x</mi></math>");
    }

    /// Unit commands are the symbols they print, in an mrow with intent=":unit"
    #[test]
    fn unit_commands() {
        assert_eq!(mml(r"\unit{\metre}"), r#"<math><mi intent=":unit" mathvariant="normal">m</mi></math>"#);
        assert_eq!(mml(r"\unit{\kilo\gram}"), r#"<math><mi intent=":unit" mathvariant="normal">kg</mi></math>"#);
        assert_eq!(mml(r"\si{\kg}"), r#"<math><mi intent=":unit" mathvariant="normal">kg</mi></math>"#);
        assert_eq!(
            mml(r"\unit{\newton\metre}"),
            r#"<math><mrow intent=":unit"><mi mathvariant="normal">N</mi><mi mathvariant="normal">m</mi></mrow></math>"#
        );
        assert_eq!(
            mml(r"\unit{\square\metre}"),
            r#"<math><msup intent=":unit"><mi mathvariant="normal">m</mi><mn>2</mn></msup></math>"#
        );
        assert_eq!(
            mml(r"\unit{\metre\cubed}"),
            r#"<math><msup intent=":unit"><mi mathvariant="normal">m</mi><mn>3</mn></msup></math>"#
        );
        // A qualifier is a subscript in upright letters
        assert_eq!(
            mml(r"\unit{\ohm\of{max}}"),
            r#"<math><msub intent=":unit"><mi mathvariant="normal">&#x3A9;</mi><mi mathvariant="normal">max</mi></msub></math>"#
        );
        assert_eq!(
            mml(r"\unit{\micro\metre}"),
            r#"<math><mi intent=":unit" mathvariant="normal">&#xB5;m</mi></math>"#
        );
    }

    /// `\per` is a negative power by default, and the `per-mode` option can make it a slash or a fraction
    #[test]
    fn per() {
        let s = r#"<mi mathvariant="normal">s</mi>"#;
        let m = r#"<mi mathvariant="normal">m</mi>"#;
        assert_eq!(
            mml(r"\unit{\metre\per\second}"),
            format!(r#"<math><mrow intent=":unit">{m}<msup>{s}<mrow><mo>-</mo><mn>1</mn></mrow></msup></mrow></math>"#)
        );
        assert_eq!(
            mml(r"\unit{\metre\per\second\squared}"),
            format!(r#"<math><mrow intent=":unit">{m}<msup>{s}<mrow><mo>-</mo><mn>2</mn></mrow></msup></mrow></math>"#)
        );
        assert_eq!(
            mml(r"\unit[per-mode=symbol]{\metre\per\second}"),
            format!(r#"<math><mrow intent=":unit">{m}<mo>/</mo>{s}</mrow></math>"#)
        );
        assert_eq!(
            mml(r"\unit[per-mode = fraction]{\metre\per\second}"),
            format!(r#"<math><mfrac intent=":unit">{m}{s}</mfrac></math>"#)
        );
        // More than one unit under the slash are in parentheses
        assert_eq!(
            mml(r"\unit[per-mode=symbol]{\joule\per\mole\per\kelvin}"),
            r#"<math><mrow intent=":unit"><mi mathvariant="normal">J</mi><mo>/</mo><mrow><mo>(</mo><mrow><mi mathvariant="normal">mol</mi><mi mathvariant="normal">K</mi></mrow><mo>)</mo></mrow></mrow></math>"#
        );
        // Nothing over the slash is a 1
        assert_eq!(
            mml(r"\unit[per-mode=symbol]{\per\second}"),
            format!(r#"<math><mrow intent=":unit"><mn>1</mn><mo>/</mo>{s}</mrow></math>"#)
        );
    }

    /// The `LaTeX_PerMode` preference says how `\per` is shown when the command has no `per-mode` option
    #[test]
    fn per_mode_preference() {
        crate::set_rules_dir(crate::abs_rules_dir_path()).unwrap();
        crate::set_preference("LaTeX_PerMode", "Fraction").unwrap();
        let fraction = mml(r"\unit{\metre\per\second}");
        crate::set_preference("LaTeX_PerMode", "Slash").unwrap();
        let slash = mml(r"\unit{\metre\per\second}");
        let option = mml(r"\unit[per-mode=power]{\metre\per\second}");
        crate::set_preference("LaTeX_PerMode", "NegativeExponent").unwrap();
        assert!(fraction.contains("<mfrac"), "{fraction}");
        assert!(slash.contains("<mo>/</mo>"), "{slash}");
        assert!(option.contains("<msup>"), "{option}");
    }

    /// Units typed as they print: `.` and `~` separate them, and `/` and `^` stay as typed
    #[test]
    fn literal_units() {
        assert_eq!(
            mml(r"\si{kg.m/s^2}"),
            r#"<math><mrow intent=":unit"><mi mathvariant="normal">kg</mi><mi mathvariant="normal">m</mi><mo>/</mo><msup><mi mathvariant="normal">s</mi><mn>2</mn></msup></mrow></math>"#
        );
        // the micro sign is the one siunitx prints (U+00B5), however µ is typed; `\mathrm{\mu}` is how MathCAT's LaTeX writes it
        assert_eq!(mml(r"\unit{\mu m}"), r#"<math><mi intent=":unit" mathvariant="normal">&#xB5;m</mi></math>"#);
        assert_eq!(mml(r"\unit{\mathrm{\mu}m}"), mml(r"\unit{\mu m}"));
        assert_eq!(mml(r"\unit{\Omega}"), mml(r"\unit{\ohm}"));
    }

    /// A quantity is a number and its unit
    #[test]
    fn quantities() {
        assert_eq!(
            mml(r"\qty{3}{\metre}"),
            r#"<math><mrow><mn>3</mn><mi intent=":unit" mathvariant="normal">m</mi></mrow></math>"#
        );
        assert_eq!(
            mml(r"\SI{3}{\metre}"),
            r#"<math><mrow><mn>3</mn><mi intent=":unit" mathvariant="normal">m</mi></mrow></math>"#
        );
        // An uncertainty is in parentheses, so the unit is of both
        assert_eq!(
            mml(r"\qty{1.2 \pm 0.1}{\metre}"),
            r#"<math><mrow><mrow><mo>(</mo><mrow><mn>1.2</mn><mo>&#xB1;</mo><mn>0.1</mn></mrow><mo>)</mo></mrow><mi intent=":unit" mathvariant="normal">m</mi></mrow></math>"#
        );
        // A degree sign is a unit, and a percent sign follows the number
        assert_eq!(
            mml(r"\qty{30}{\degree}"),
            r#"<math><mrow><mn>30</mn><mi intent=":unit" mathvariant="normal">&#xB0;</mi></mrow></math>"#
        );
        assert_eq!(mml(r"\qty{5}{\percent}"), "<math><mrow><mn>5</mn><mo>%</mo></mrow></math>");
        assert_eq!(
            mml(r"\SI{10}[\$]{}"),
            "<math><mrow><mo>$</mo><mn>10</mn></mrow></math>"
        );
    }

    /// Lists, ranges, and products repeat the unit
    #[test]
    fn lists_ranges_and_products() {
        assert_eq!(mml(r"\numlist{1;2;3}"), "<math><mrow><mn>1</mn><mo>,</mo><mn>2</mn><mtext>and</mtext><mn>3</mn></mrow></math>");
        assert_eq!(mml(r"\numrange{1}{2}"), "<math><mrow><mn>1</mn><mtext>to</mtext><mn>2</mn></mrow></math>");
        assert_eq!(mml(r"\numproduct{1 x 2}"), "<math><mrow><mn>1</mn><mo>&#xD7;</mo><mn>2</mn></mrow></math>");
        let m = r#"<mi intent=":unit" mathvariant="normal">m</mi>"#;
        assert_eq!(
            mml(r"\qtyrange{1}{2}{\metre}"),
            format!("<math><mrow><mrow><mn>1</mn>{m}</mrow><mtext>to</mtext><mrow><mn>2</mn>{m}</mrow></mrow></math>")
        );
        assert_eq!(
            mml(r"\SIlist{1;2}{\metre}"),
            format!("<math><mrow><mrow><mn>1</mn>{m}</mrow><mtext>and</mtext><mrow><mn>2</mn>{m}</mrow></mrow></math>")
        );
    }

    /// `\ang` is degrees, minutes, and seconds
    #[test]
    fn angles() {
        let mark = |symbol: &str| format!(r#"<mi intent=":unit" mathvariant="normal">{symbol}</mi>"#);
        assert_eq!(mml(r"\ang{12.5}"), format!("<math><mrow><mn>12.5</mn>{}</mrow></math>", mark("&#xB0;")));
        assert_eq!(
            mml(r"\ang{1;2;3}"),
            format!("<math><mrow><mn>1</mn>{}<mn>2</mn>{}<mn>3</mn>{}</mrow></math>", mark("&#xB0;"), mark("&#x2032;"), mark("&#x2033;"))
        );
        assert_eq!(mml(r"\ang{;;3}"), format!("<math><mrow><mn>3</mn>{}</mrow></math>", mark("&#x2033;")));
    }

    /// Input that is still being typed gives what there is so far
    #[test]
    fn unfinished() {
        assert_eq!(mml(r"\qty"), "<math><mrow></mrow></math>");
        assert_eq!(mml(r"\qty{3"), "<math><mn>3</mn></math>");
        assert_eq!(mml(r"\qty{3}{\kilo"), "<math><mn>3</mn></math>");
        assert_eq!(
            mml(r"\qty{3}{\kilo\me"),
            r#"<math><mrow><mn>3</mn><mi intent=":unit" mathvariant="normal">kme</mi></mrow></math>"#
        );
        assert_eq!(mml(r"\unit{"), "<math><mrow></mrow></math>");
    }

    /// Every symbol in the siunitx lists (`Rules/Braille/LaTeX/definitions.yaml`) is a unit that English speech knows,
    /// so that `\qty` is spoken with the unit's name, and every abbreviation stands for units and prefixes in the lists.
    /// `%` is not a unit.
    #[test]
    fn siunitx_lists_agree_with_speech() {
        crate::set_rules_dir(crate::abs_rules_dir_path()).unwrap();
        crate::set_preference("Language", "en").unwrap();
        crate::speech::SPEECH_RULES.with(|rules| rules.borrow_mut().read_files()).unwrap();
        let (units, prefixes, abbreviations) = crate::parser::latex_symbols::with_siunitx(|tables| {
            return (tables.units.clone(), tables.prefixes.clone(), tables.abbreviations.clone());
        }).unwrap();
        for (command, symbol) in &units {
            assert!(symbol == "%" || crate::definitions::is_known_unit(symbol), "\\{command}: speech doesn't know '{symbol}'");
        }
        for (command, symbol) in &prefixes {
            assert!(crate::definitions::is_known_unit(&format!("{symbol}m")), "\\{command}: speech doesn't know '{symbol}m'");
        }
        for (name, commands) in &abbreviations {
            for command in commands.split('\\').filter(|c| !c.is_empty()) {
                assert!(units.contains_key(command) || prefixes.contains_key(command), "\\{name}: '\\{command}' is not in the lists");
            }
        }
    }

    /// What follows the command is read as usual
    #[test]
    fn in_an_expression() {
        assert_eq!(
            mml(r"v = \qty{3}{\metre\per\second} + x"),
            r#"<math><mrow><mi>v</mi><mo>=</mo><mrow><mn>3</mn><mrow intent=":unit"><mi mathvariant="normal">m</mi><msup><mi mathvariant="normal">s</mi><mrow><mo>-</mo><mn>1</mn></mrow></msup></mrow></mrow><mo>+</mo><mi>x</mi></mrow></math>"#
        );
    }
}
