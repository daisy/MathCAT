//! ASCIIMath → MathML parser.
//!
//! # How it works
//!
//! It follows the grammar published at <https://asciimath.org/> (the one ASCIIMathML.js reads):
//!
//! ```text
//! v ::= [A-Za-z] | Greek letters | numbers | other constant symbols
//! u ::= sqrt | text | bb | other unary symbols for font commands
//! b ::= frac | root | stackrel | other binary symbols
//! l ::= ( | [ | { | (: | {: | other left brackets
//! r ::= ) | ] | } | :) | :} | other right brackets
//! S ::= v | lEr | uS | bSS                  simple expression
//! I ::= S_S | S^S | S_S^S | S               intermediate expression
//! E ::= IE | I/I                            expression
//! ```
//!
//! That grammar is written as a PEG (parsing expression grammar), built by the `peg` crate. A PEG has no ambiguity:
//! each rule lists its choices, they are tried in order, and the first one that matches is used. A later choice is
//! tried only if the earlier ones fail, so the order of the choices is part of the meaning.
//!
//! # The rules, from the top down
//!
//! - `math` is an `expression`: `chunk`s up to the right bracket of the group or the end (E).
//! - A `chunk` is an `item` and, if `/` follows, its denominator (`I/I`), or a `/` with nothing before it.
//! - An `item` is a `simple` expression with its scripts, the argument of a function with scripts (`sin^2 x`), and
//!   primes (I).
//! - A `simple` expression (S) is tried in this order: a number, a character that isn't a symbol, a definition such
//!   as `dx`, a bar before a closer, a minus after an infix sign, a constant, prescripts, a stray infix sign, brackets,
//!   a stray right bracket, bars, text, a unary symbol and its argument, or a binary symbol and its two arguments.
//!
//! There is no separate lexer. [`Symbols::at`] finds the longest symbol at a place, including LaTeX command names from
//! the unicode tables (`\partial`, `\partialmeetcontraction`, …), and the rules look at its [`Kind`]. It remembers what
//! it found at each position, because several choices ask for the symbol at the same place.
//! [`Ctx`] says whether a right bracket or a bar closes the group that a rule is in.
//!
//! # What is hard
//!
//! - **Definitions.** A name such as `dx` stands for other ASCIIMath text. `definition_at` reads that text with the input
//!   after it, as a nested parse, so the item it starts can go on past it. The nested parse takes its steps from the
//!   same step limit.
//! - **Minus after an infix sign.** A `-` right after `^`, `_`, or `/` belongs to the item after it (`x^-1`, `a/-b`).
//!   The rules pass this down as `after_infix`.
//! - **Bars.** `|` opens or closes, depending on what is before and after it.
//! - **Functions with scripts.** `sin^2 x` takes `x` as its argument; `wants_argument` decides whether the next item is it.
//!
//! # Steps outside the grammar
//!
//! - The decimal mark comes from the preferences (a comma for some languages) and is part of [`Symbols`].
//! - Incomplete input is kept: a missing argument or closer becomes [`Expr::Missing`] or an unclosed fence instead of
//!   failing the parse. So, unlike the braille parsers, the input is read only once.
//! - The input is a [`Limited`]. It stops a parse that takes too many steps, and the input then comes back as text.
//!
//! See `architecture.md`.

#![allow(clippy::needless_return)]

use super::limit::Limited;
use super::Expr;
use super::expr::{bx, check};
use super::symbols;
use crate::parser::asciimath_symbols::{self, Kind, Sym};
use crate::errors::Result;
use crate::prefs::PreferenceManager;
use peg::RuleResult;
use std::cell::RefCell;
use std::rc::Rc;

/// An item and what the rules after it need to know about it
pub(crate) struct Parsed {
    expr: Expr,
    /// Base was `sum` / `lim` / `ubrace` / … so scripts are under/over.
    underover: bool,
    /// The item is a function name, such as `sin` or `f`.
    func: bool,
    /// Character length of the function name (`f` is 1).
    func_chars: usize,
}

/// Where a rule is
#[derive(Clone, Copy)]
pub(crate) struct Ctx {
    /// In a group, where a right bracket closes the group. At the top, a right bracket is an operator.
    nested: bool,
    /// Inside `|…|`, where a second `|` closes the group.
    stop_bar: bool,
}

/// Not in a group
const TOP: Ctx = Ctx { nested: false, stop_bar: false };
/// In brackets
const BRACKETS: Ctx = Ctx { nested: true, stop_bar: false };
/// Between bars
const BARS: Ctx = Ctx { nested: true, stop_bar: true };


/// The longest symbol at the start of `rest`, and its length. A backslash before a name of more than one character is
/// optional, and the longer of the two matches wins, so `\cancel` beats a shorter LaTeX command `\c`.
fn lookup(rest: &str) -> Option<(Sym, usize)> {
    if rest.is_empty() {
        return None;
    }
    let direct = asciimath_symbols::match_prefix(rest);
    let indirect = rest.strip_prefix('\\').and_then(|stripped| {
        if !stripped.chars().next().is_some_and(|c| c.is_ascii_alphabetic()) {
            return None;
        }
        let (sym, n) = asciimath_symbols::match_prefix(stripped)?;
        return if sym.name.chars().count() > 1 { Some((sym, 1 + n)) } else { None };
    });
    return match (direct, indirect) {
        (Some((sym, n)), Some((sym2, n2))) => if n2 > n { Some((sym2, n2)) } else { Some((sym, n)) },
        (Some(hit), None) | (None, Some(hit)) => Some(hit),
        (None, None) => None,
    };
}

/// A symbol that was found and its length, or `None` if no symbol starts at that place
type Found = Option<(Rc<Sym>, usize)>;

/// The symbols in the input, each looked up only once, because the rules ask for the symbol at a place many times.
/// It also has the decimal mark, so that the grammar has only one argument.
pub(crate) struct Symbols {
    /// For each place that has been looked up: the symbol there and its length, if there is one
    found: RefCell<Vec<Option<Found>>>,
    /// The decimal mark, `.` or `,`
    decimal: char,
}

impl Symbols {
    /// Nothing looked up yet in an input of this length
    fn new(len: usize, decimal: char) -> Symbols {
        return Symbols { found: RefCell::new(vec![None; len + 1]), decimal };
    }

    /// The symbol at `pos`, for the rule `symbol`
    fn at(&self, input: &str, pos: usize) -> RuleResult<Rc<Sym>> {
        let found = self.found.borrow_mut()[pos].get_or_insert_with(|| lookup(&input[pos..]).map(|(sym, n)| (Rc::new(sym), n))).clone();
        return match found {
            Some((sym, n)) => RuleResult::Matched(pos + n, sym),
            None => RuleResult::Failed,
        };
    }
}

/// A definition, such as `dx`, is read as the text it stands for. `pos` is right after its name. That text is read with
/// the input after it, as if it had been in place of the name, so the item it starts can go on past it.
/// The steps that this takes count toward the step limit of `input`.
fn definition_at(input: &Limited, pos: usize, sym: &Sym, c: Ctx, after_infix: bool, decimal: char) -> RuleResult<Parsed> {
    let expanded = input.nested(sym.output.clone() + &input[pos..]);
    let result = asciimath::expanded(&expanded, &Symbols::new(expanded.len(), decimal), c, after_infix);
    input.take_back(&expanded);
    return match result {
        Ok((parsed, end)) if !input.hit_limit() => RuleResult::Matched(pos + end.saturating_sub(sym.output.len()), parsed),
        _ => RuleResult::Failed,
    };
}

/// Does a function with scripts take what comes after it as its argument (`sin^2 x`)? Not if it is a script, a closer,
/// or the end. `f` and `g` take only something in parentheses.
fn wants_argument(rest: &str, c: Ctx, func_chars: usize) -> bool {
    let Some((sym, _)) = lookup(rest) else {
        return !rest.is_empty() && func_chars != 1;     // a letter or a number
    };
    if is_closer(&sym, c) || sym.kind == Kind::Infix || sym.kind == Kind::Right {
        return false;
    }
    return func_chars != 1 || sym.kind == Kind::Left;
}

/// Does `sym` close the group that `c` is in?
fn is_closer(sym: &Sym, c: Ctx) -> bool {
    return c.nested && (sym.kind == Kind::Right || (c.stop_bar && sym.kind == Kind::LeftRight));
}

/// The item for a symbol that is a constant
fn constant(sym: &Sym) -> Parsed {
    let mut parsed = leaf(emit_const(sym));
    parsed.underover = sym.kind == Kind::UnderOver;
    return parsed;
}

/// The item for a function name. `expr` is the name, with its argument if it has one.
fn function(expr: Expr, sym: &Sym) -> Parsed {
    return Parsed { expr, underover: false, func: true, func_chars: sym.name.chars().count() };
}

/// Brackets around `items`. Rows of brackets with commas between them are a matrix. `{:` and `:}` are an invisible group.
fn bracketed(open: &Sym, items: Vec<Expr>, close: Option<Rc<Sym>>) -> Expr {
    if let Some(rows) = detect_matrix(&items) {
        let visible = |s: &Sym| if open.invisible { None } else { Some(s.output.clone()) };
        return Expr::Table { open: visible(open), close: close.as_deref().and_then(visible), rows, intent: None };
    }
    let body = Expr::row(items);
    if open.invisible {
        // Keep a real `<mrow>` even around one child, so `{:a/b:}^2` is (a/b)^2, not a/(b^2).
        return invisible_mrow(body);
    }
    return Expr::Fenced { open: open.output.clone(), close: close.map(|c| c.output.clone()), body: bx(body) };
}

/// Bars around `items`. With no closing bar, a bar with nothing after it is a mid (∣), not an empty absolute value.
fn barred(bar: &Sym, items: Vec<Expr>, closed: bool) -> Expr {
    let body = Expr::row(items);
    if !closed && body.is_empty_row() {
        return Expr::Operator("∣".into());
    }
    return Expr::Fenced { open: bar.output.clone(), close: closed.then(|| bar.output.clone()), body: bx(body) };
}

/// A unary symbol and its argument
fn unary(sym: &Sym, arg: Expr) -> Parsed {
    if sym.name == "cancel" {
        return leaf(Expr::Enclose { notation: "updiagonalstrike".into(), body: bx(arg) });
    }
    if let Some((open, close)) = sym.fences {
        return leaf(Expr::Fenced { open: open.into(), close: Some(close.into()), body: bx(arg) });
    }
    if let Some(variant) = sym.variant {
        return leaf(apply_variant(arg, variant));
    }
    if sym.name == "sqrt" {
        return leaf(Expr::Sqrt(bx(arg)));
    }
    let accent = Expr::Operator(sym.output.clone());
    let expr = if matches!(sym.name.as_str(), "ul" | "ubrace") { Expr::Under(bx(arg), bx(accent)) } else { Expr::Over(bx(arg), bx(accent)) };
    return Parsed { expr, underover: sym.kind == Kind::UnaryUnderOver, func: false, func_chars: 0 };
}

/// A binary symbol and its arguments. With one missing, it is the name and what is there.
fn binary(sym: &Sym, first: Option<Expr>, second: Option<Expr>) -> Expr {
    let name = Expr::Identifier(sym.name.clone());
    let (Some(a), Some(b)) = (first.clone(), second) else {
        return match first { Some(a) => Expr::row(vec![name, a]), None => name };
    };
    let (a, b) = (unwrap_fence(a), unwrap_fence(b));
    return match sym.name.as_str() {
        "root" => Expr::Root(bx(a), bx(b)),
        "frac" => Expr::Frac(bx(a), bx(b)),
        "underset" => Expr::Under(bx(b), bx(a)),
        _ => Expr::Over(bx(b), bx(a)),
    };
}

peg::parser! { grammar asciimath(table: &Symbols) for Limited {
    /// The whole input. A right bracket with nothing open is an operator, so everything is read.
    pub rule math() -> Vec<Expr> = v:expression(TOP) _ { v }
    /// An item at the start of the text of a definition, and where it ends
    pub rule expanded(c: Ctx, after_infix: bool) -> (Parsed, usize) = p:simple(c, after_infix) end:position!() [_]* { (p, end) }

    // ---------- E ::= IE | I/I
    /// Items up to the right bracket of the group this is in, or the end
    rule expression(c: Ctx) -> Vec<Expr> = v:chunk(c)* { v.concat() }
    /// An item, or `/` that isn't a fraction and the item after it. A minus right after an infix sign belongs to the item after it (`/-b`).
    rule chunk(c: Ctx) -> Vec<Expr>
        = s:stray_slash(c)+ e:fraction(c, true)? { [s, e.unwrap_or_default()].concat() }
        / fraction(c, false)
    /// `/` with no item before it, and no script, prime, or fraction after it
    rule stray_slash(c: Ctx) -> Expr = _ !closer(c) s:infix("/") !(_ (any_infix() / primes())) { Expr::Operator(s.output.clone()) }
    /// An item, and its denominator if `/` comes after it. With nothing after the `/`, the denominator is missing.
    rule fraction(c: Ctx, after_infix: bool) -> Vec<Expr>
        = n:item(c, after_infix) d:(_ infix("/") d:item(c, true)? { d })? {
            match d {
                Some(d) => vec![Expr::Frac(bx(unwrap_fence(n.expr)), bx(d.map_or(Expr::Missing, |d| unwrap_fence(d.expr))))],
                None => vec![n.expr],
            }
        }

    // ---------- I ::= S_S | S^S | S_S^S | S
    /// An item with its scripts and primes. A function with scripts takes the item after it as its argument (`sin^2 x`).
    rule item(c: Ctx, after_infix: bool) -> Parsed
        = p:simple(c, after_infix) s:(_ s:scripts(c) { s })? a:argument(c, (p.func && s.is_some()).then_some(p.func_chars))? q:(_ q:primes() { q })? {
            let mut p = p;
            if let Some((sub, sup)) = s {
                p.expr = script_expr(p.expr, sub, sup, p.underover);
            }
            if let Some(a) = a {
                p.expr = Expr::row(vec![p.expr, a.expr]);
            }
            if let Some(q) = q {
                p.expr = Expr::Sup(bx(p.expr), bx(Expr::Operator(q)));
            }
            p
        }
    /// `_` with a subscript and maybe `^` and a superscript, or `^` and a superscript. `x^a_b` is x^a and then a left subscript.
    rule scripts(c: Ctx) -> (Option<Expr>, Option<Expr>)
        = infix("_") b:argument_of(c, true) t:(_ infix("^") t:argument_of(c, true) { t })? { (Some(b), t) }
        / infix("^") t:argument_of(c, true) { (None, Some(t)) }
    /// The argument of a function with scripts, if it wants one here. `func_chars` is the length of its name, and `None` if there is no such function.
    rule argument(c: Ctx, func_chars: Option<usize>) -> Parsed
        = _ #{|input, pos| if func_chars.is_some_and(|n| wants_argument(&input[pos..], c, n)) { RuleResult::Matched(pos, ()) } else { RuleResult::Failed }} a:item(c, false) { a }
    /// Primes, if `'` isn't the start of a symbol
    rule primes() -> String = v:(!symbol() "'")+ { "'".repeat(v.len()) }

    // ---------- S ::= v | lEr | uS | bSS
    /// One simple expression, not at a right bracket of the group or at the end. Each level of nesting goes through here.
    rule simple(c: Ctx, after_infix: bool) -> Parsed = stack_room() _ !closer(c) &[_] p:simple_here(c, after_infix) { p }
    /// Fails when the input is nested too deeply for the stack, and then the parse ends (see `Limited::has_stack`)
    rule stack_room() = #{|input, pos| if input.has_stack() { RuleResult::Matched(pos, ()) } else { RuleResult::Failed }}
    /// The choices for a simple expression. Each one but a number and a character starts with a symbol of its own kind.
    rule simple_here(c: Ctx, after_infix: bool) -> Parsed
        = n:number() { leaf(Expr::Number(n)) }
        / !symbol() ch:[_] { leaf(fallback_char(ch)) }
        / s:kind(Kind::Definition) p:#{|input, pos| definition_at(input, pos, &s, c, after_infix, table.decimal)} { p }
        / s:kind(Kind::LeftRight) &(_ [',' | ']' | ')' | '}']) { leaf(Expr::Operator(s.output.clone())) }        // a bar before a comma or closer
        / ({? check(after_infix) }) s:symbol() ({? check(s.name == "-" && matches!(s.kind, Kind::Const | Kind::UnderOver | Kind::Space)) }) a:simple(c, false)? {
            let minus = Expr::Operator(s.output.clone());
            leaf(match a { Some(a) => Expr::row(vec![minus, a.expr]), None => minus })
        }
        / s:symbol() ({? check(matches!(s.kind, Kind::Const | Kind::UnderOver | Kind::Space)) }) { constant(&s) }
        / prescripts(c)
        / s:kind(Kind::Infix) { leaf(Expr::Operator(s.output.clone())) }        // `/` with nothing before it
        / brackets(c)
        / s:kind(Kind::Right) { leaf(Expr::Operator(s.output.clone())) }        // only at the top, where nothing is open
        / bars(c)
        / text()
        / s:symbol() ({? check(matches!(s.kind, Kind::Unary | Kind::UnaryUnderOver)) }) p:unary_rest(c, &s) { p }
        / s:kind(Kind::Binary) p:binary_rest(c, &s) { p }
    /// Digits with an optional decimal mark and more digits, if no symbol starts here
    rule number() -> String = !symbol() n:$(['0'..='9']+ ([ch if ch == table.decimal] ['0'..='9']+)?) { n.to_string() }
    /// Scripts with no item before them. The item after them is the base (`{::}_92^235"U"`); with none, it is empty.
    rule prescripts(c: Ctx) -> Parsed
        = infix("_") b:argument_of(c, true) t:(_ infix("^") t:argument_of(c, true) { t })? base:prescript_base(c) {
            leaf(Expr::Prescripts { base: bx(base), sub: Some(bx(b)), sup: t.map(bx) })
        }
        / infix("^") t:argument_of(c, true) base:prescript_base(c) { leaf(Expr::Prescripts { base: bx(base), sub: None, sup: Some(bx(t)) }) }
    /// The base after prescripts
    rule prescript_base(c: Ctx) -> Expr = p:simple(c, false) { p.expr } / { Expr::Row(vec![]) }
    /// A left bracket, what is in it, and the right bracket if it is there. A list of rows in brackets is a matrix.
    rule brackets(c: Ctx) -> Parsed = s:kind(Kind::Left) v:expression(BRACKETS) r:(_ r:closer(BRACKETS) { r })? { leaf(bracketed(&s, v, r)) }
    /// `|…|`. A right bracket of a group outside them ends them too, and isn't read here.
    rule bars(c: Ctx) -> Parsed = s:kind(Kind::LeftRight) v:expression(BARS) r:(_ kind(Kind::LeftRight))? { leaf(barred(&s, v, r.is_some())) }
    /// `"text"`, or `text(…)` and `mbox(…)` with any of `(`, `[`, or `{`. With no closer, the text goes to the end.
    /// With no bracket, the name is kept as an identifier, as for a unary symbol that isn't known.
    rule text() -> Parsed
        = s:kind(Kind::Text) ({? check(s.name == "\"") }) t:$([^'"']*) "\""? { leaf(text_with_edge_spaces(t)) }
        / kind(Kind::Text) _ t:("{" t:$([^'}']*) "}"? { t } / "(" t:$([^')']*) ")"? { t } / "[" t:$([^']']*) "]"? { t }) { leaf(text_with_edge_spaces(t)) }
        / s:kind(Kind::Text) { leaf(Expr::Identifier(s.name.clone())) }
    /// What comes after a unary symbol. A function name has no argument before a script, a closer, `/`, `|`, or `,`,
    /// and `f` and `g` take only something in parentheses. Any other unary symbol with no argument has a missing one.
    rule unary_rest(c: Ctx, s: &Sym) -> Parsed
        = ({? check(s.func) }) _ &(![_] / closer(c) / ['^' | '_' | '/' | '|' | ','] / ({? check(s.name.chars().count() == 1) }) !"(") { function(emit_const(s), s) }
        / ({? check(s.func) }) a:simple(c, false)? { function(a.map_or_else(|| emit_const(s), |a| Expr::row(vec![emit_const(s), a.expr])), s) }
        / ({? check(s.name == "cancel" || s.fences.is_some()) }) a:argument_of(c, false) { unary(s, a) }
        / ({? check(s.variant.is_some()) }) a:simple(c, false)? { unary(s, a.map_or(Expr::Missing, |a| a.expr)) }        // the parentheses stay
        / ({? check(s.name == "sqrt" || s.accent) }) a:argument_of(c, false) { unary(s, a) }
        / a:simple(c, false)? {        // an unknown one: the name, and the item after it
            let name = Expr::Identifier(s.name.clone());
            leaf(match a { Some(a) => Expr::row(vec![name, a.expr]), None => name })
        }
    /// What comes after a binary symbol. `color`, `class`, and `id` have a label that isn't kept.
    rule binary_rest(c: Ctx, s: &Sym) -> Parsed
        = ({? check(matches!(s.name.as_str(), "color" | "class" | "id")) }) simple(c, false)? b:simple(c, false)? { leaf(b.map_or(Expr::Missing, |b| b.expr)) }
        / a:simple(c, false)? b:simple(c, false)? { leaf(binary(s, a.map(|a| a.expr), b.map(|b| b.expr))) }
    /// The argument of a unary symbol or a script, without parentheses around it. With nothing there, it is missing.
    rule argument_of(c: Ctx, after_infix: bool) -> Expr = p:simple(c, after_infix) { unwrap_fence(p.expr) } / { Expr::Missing }

    // ---------- Symbols
    /// The longest symbol here
    rule symbol() -> Rc<Sym> = s:#{|input, pos| table.at(input, pos)} { s }
    /// A symbol of this kind
    rule kind(k: Kind) -> Rc<Sym> = s:symbol() {? if s.kind == k { Ok(s) } else { Err("kind") } }
    /// The infix symbol with this name: `/`, `_`, or `^`
    rule infix(name: &str) -> Rc<Sym> = s:kind(Kind::Infix) {? if s.name == name { Ok(s) } else { Err("infix") } }
    /// An infix symbol that is a script or a fraction after an item
    rule any_infix() = kind(Kind::Infix)
    /// A right bracket that closes the group that `c` is in
    rule closer(c: Ctx) -> Rc<Sym> = s:symbol() {? if is_closer(&s, c) { Ok(s) } else { Err("closer") } }
    /// Blanks, which only separate symbols
    rule _() = quiet!{[ch if ch.is_whitespace()]*}
}}

/// An item that isn't a function or a large operator
fn leaf(expr: Expr) -> Parsed {
    return Parsed { expr, underover: false, func: false, func_chars: 0 };
}

/// The `mi`, `mo`, or text for a constant symbol
fn emit_const(sym: &Sym) -> Expr {
    if sym.kind == Kind::Space {
        return Expr::Text(sym.output.clone());
    }
    return if sym.ident { Expr::Identifier(sym.output.clone()) } else { Expr::Operator(sym.output.clone()) };
}

/// A character that isn't a symbol: a letter (in any alphabet) is an identifier, and anything else an operator
fn fallback_char(ch: char) -> Expr {
    return if ch.is_alphabetic() {
        Expr::Identifier(ch.to_string())
    } else if ch.is_ascii_digit() {
        Expr::Number(ch.to_string())
    } else {
        Expr::Operator(ch.to_string())
    };
}

/// `base` with its scripts. They are under and over a large operator or `lim` (`underover`).
fn script_expr(base: Expr, sub: Option<Expr>, sup: Option<Expr>, underover: bool) -> Expr {
    let base = Box::new(base);
    if underover {
        return match (sub, sup) {
            (Some(s), Some(p)) => Expr::UnderOver(base, Box::new(s), Box::new(p)),
            (Some(s), None) => Expr::Under(base, Box::new(s)),
            (None, Some(p)) => Expr::Over(base, Box::new(p)),
            (None, None) => *base,
        };
    }
    return match (sub, sup) {
        (Some(s), Some(p)) => Expr::SubSup(base, Box::new(s), Box::new(p)),
        (Some(s), None) => Expr::Sub(base, Box::new(s)),
        (None, Some(p)) => Expr::Sup(base, Box::new(p)),
        (None, None) => *base,
    };
}

/// An invisible group is always an `<mrow>`, including a single child or an empty body.
fn invisible_mrow(body: Expr) -> Expr {
    return match body {
        Expr::Row(_) => body,
        other => Expr::Row(vec![other]),
    };
}

/// An argument without the parentheses, brackets, or braces around it, which only group it (`sqrt(x)`)
fn unwrap_fence(expr: Expr) -> Expr {
    return match expr {
        Expr::Fenced {
            open,
            close: Some(close),
            body,
        } if matches!(open.as_str(), "(" | "[" | "{") &&
            matches!(close.as_str(), ")" | "]" | "}") &&
            !matches!(body.as_ref(), Expr::Table { .. }) =>
        {
            *body
        }
        other => other,
    };
}

/// Text, with a space before or after it if it starts or ends with one
fn text_with_edge_spaces(content: &str) -> Expr {
    let mut parts = Vec::new();
    let core = content.trim();
    if content.starts_with(char::is_whitespace) {
        parts.push(Expr::Operator("\u{00A0}".into()));
    }
    parts.push(Expr::Text(core.to_string()));
    if content.ends_with(char::is_whitespace) {
        parts.push(Expr::Operator("\u{00A0}".into()));
    }
    return Expr::row(parts);
}

/// Is `expr` a comma?
fn is_comma(expr: &Expr) -> bool {
    return matches!(expr, Expr::Operator(s) if s == ",");
}

/// The cells of a matrix row: what is between its commas. An empty cell is missing.
fn split_top_commas(expr: &Expr) -> Vec<Expr> {
    let parts: Vec<Expr> = match expr {
        Expr::Row(v) => v.clone(),
        other => vec![other.clone()],
    };
    if parts.is_empty() {
        return vec![Expr::Missing];
    }
    let mut cells = Vec::new();
    let mut cur = Vec::new();
    for part in parts {
        if is_comma(&part) {
            cells.push(if cur.is_empty() {
                Expr::Missing
            } else {
                Expr::row(std::mem::take(&mut cur))
            });
        } else if matches!(&part, Expr::Operator(s) if s == "|" || s == "∣") && cur.is_empty() {
            // Augmented-matrix column marker. Drop it; the column break is the comma.
            continue;
        } else {
            cur.push(part);
        }
    }
    cells.push(if cur.is_empty() {
        Expr::Missing
    } else {
        Expr::row(cur)
    });
    return cells;
}

/// `[[a,b],[c,d]]` / `((a),(b))` → table rows. A single parenthesized group is not a matrix.
fn detect_matrix(items: &[Expr]) -> Option<Vec<Vec<Expr>>> {
    if items.is_empty() {
        return None;
    }
    let mut groups = Vec::new();
    let mut cur = Vec::new();
    for item in items {
        if is_comma(item) {
            if cur.len() != 1 {
                return None;
            }
            groups.push(cur.pop().unwrap());
        } else {
            cur.push(item.clone());
        }
    }
    if cur.len() != 1 {
        return None;
    }
    groups.push(cur.pop().unwrap());

    let mut rows = Vec::new();
    let mut open_ch: Option<&str> = None;
    for group in &groups {
        let Expr::Fenced {
            open,
            close: Some(close),
            body,
        } = group
        else {
            return None;
        };
        let ok = matches!((open.as_str(), close.as_str()), ("(", ")") | ("[", "]"));
        if !ok {
            return None;
        }
        if let Some(prev) = open_ch {
            if prev != open.as_str() {
                return None;
            }
        } else {
            open_ch = Some(open.as_str());
        }
        let cells = split_top_commas(body);
        if cells.len() == 1 && (matches!(cells[0], Expr::Table { .. }) || groups.len() == 1) {
            return None;
        }
        rows.push(cells);
    }
    if rows.len() >= 2 {
        let width = rows[0].len();
        if rows.iter().any(|r| r.len() != width) {
            return None;
        }
    }
    return Some(rows);
}

/// The decimal mark: `,` if the preference has it and not `.`
fn decimal_sep() -> char {
    let pm = PreferenceManager::get();
    let pm = pm.borrow();
    let s = pm.pref_to_string("DecimalSeparators");
    return if s.contains(',') && !s.contains('.') { ',' } else { '.' };
}

/// `expr` in a font such as `bb`, with its letters and digits in the Mathematical Alphanumeric Symbols block. Greek
/// letters stay as they are. A letter is italic anyway, and the digits of a bold italic font are bold.
fn apply_variant(expr: Expr, variant: &str) -> Expr {
    let (letters, digits, _) = match variant {
        "italic" => (0, 0, 0),
        "bold-italic" => symbols::alphabet_with_digits(variant, "bold"),
        "sans-serif-bold-italic" => symbols::alphabet_with_digits(variant, "bold-sans-serif"),
        _ => symbols::alphabet(variant),
    };
    let map = |s: &str| symbols::in_alphabet(s, (letters, digits, 0));
    return expr.map_leaves(&|e| match e {
        Expr::Identifier(s) => Expr::Identifier(map(&s)),
        Expr::Number(s) => Expr::Number(map(&s)),
        Expr::Operator(s) => Expr::Operator(map(&s)),
        Expr::Text(s) => Expr::Text(map(&s)),
        Expr::StyledNumber { text, mathvariant } => Expr::StyledNumber { text: map(&text), mathvariant },
        other => other,
    }, &|s| map(&s));
}

/// Parse ASCIIMath `input`
pub(super) fn parse(input: &str) -> Result<Expr> {
    asciimath_symbols::ensure_asciimath_symbols_loaded()?;
    let text = Limited::new(input.to_string());
    let result = asciimath::math(&text, &Symbols::new(input.len(), decimal_sep()));
    if text.hit_limit() {
        return Ok(super::limit::as_text(input));
    }
    return result.map(Expr::row).map_err(|e| anyhow::anyhow!("{e}"));
}

#[cfg(test)]
mod tests {
    use crate::parser::Braille_to_MathML;

    /// The MathML for ASCIIMath `src`
    fn parse(src: &str) -> String {
        return Braille_to_MathML(src, "ASCIIMath").unwrap_or_else(|e| panic!("parse failed for {src:?}: {e}"));
    }

    #[test]
    fn invisible_group_keeps_mrow() {
        // `{:` `:}` is grouping, not a printed fence. The mrow must survive a single child.
        let grouped = parse("{:a/b:}^2");
        assert!(
            grouped.contains("<msup><mrow><mfrac><mi>a</mi><mi>b</mi></mfrac></mrow><mn>2</mn></msup>"),
            "{grouped}"
        );
        // An empty group is the base of the following scripts (`{::}_92^235"U"`).
        let prescript = parse(r#"{::}_92^235"U""#);
        assert!(
            prescript.contains("<msubsup><mrow></mrow><mn>92</mn><mn>235</mn></msubsup>"),
            "{prescript}"
        );
        // A font keeps the mrow too: it changes the letters, not the structure.
        let bold = parse("bb(x/{:y:})");
        assert!(bold.contains("<mfrac><mi>&#x1D431;</mi><mrow><mi>&#x1D432;</mi></mrow></mfrac>"), "{bold}");
    }

    /// A definition is read as the text it stands for: `dx` is d and x in an invisible group, and `divide` is ÷.
    #[test]
    fn definitions_are_their_text() {
        let dx = parse("dx");
        assert!(dx.contains("<mrow><mi>d</mi><mi>x</mi></mrow>"), "{dx}");
        let divide = parse("divide");
        assert!(divide.contains("<mo>&#xF7;</mo>"), "{divide}");
    }

    /// A minus right after `^`, `_`, or `/` belongs to the item after it, so `x^-1` has −1 as its exponent.
    #[test]
    fn minus_after_infix_sign() {
        let power = parse("x^-1");
        assert!(power.contains("<msup><mi>x</mi><mrow><mo>&#x2212;</mo><mn>1</mn></mrow></msup>"), "{power}");
        let slash = parse("/-b");
        assert!(slash.contains("<mrow><mo>&#x2212;</mo><mi>b</mi></mrow>"), "{slash}");
    }

    #[test]
    fn longest_match_succeq_not_succ() {
        let mml = parse("succeq");
        assert!(
            mml.contains("&#x2AB0;"),
            "succeq should be one relation, got {mml}"
        );
        assert!(
            !mml.contains("&#x227B;"),
            "succeq must not split into succ, got {mml}"
        );
    }

    #[test]
    fn latex_partial_and_longer_command() {
        let partial = parse(r"\partial");
        assert!(partial.contains("&#x2202;"), "{partial}");
        let longer = parse(r"\partialmeetcontraction");
        assert!(
            longer.contains("&#x2AA3;"),
            "longest LaTeX name, got {longer}"
        );
        assert!(!longer.contains("&#x2202;"), "{longer}");
        let then_letter = parse(r"\partial W");
        assert!(then_letter.contains("&#x2202;"), "{then_letter}");
        assert!(then_letter.contains("<mi>W</mi>"), "{then_letter}");
    }

    #[test]
    fn unclosed_and_missing_do_not_fail() {
        let mml = parse("(x+1");
        assert!(mml.contains("<mo>(</mo>"), "{mml}");
        assert!(mml.contains("<mi>x</mi>"), "{mml}");
        let sqrt = parse("sqrt");
        assert!(sqrt.contains("&#xFFFD;") || sqrt.contains("<msqrt>"), "{sqrt}");
        let junk = parse("((((@");
        assert!(junk.contains("@") || junk.contains("&#x2218;"), "{junk}");
    }
}
