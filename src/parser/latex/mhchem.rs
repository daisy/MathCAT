//! The commands of the mhchem package: `\ce`, for chemical formulas and equations such as `\ce{2H2 + O2 -> 2H2O}`, and
//! `\pu`, for physical units such as `\pu{1.2e3 kJ/mol}`.
//!
//! The reading is a port of the parse stage of mhchemParser 4.2.2 (<https://github.com/mhchem/mhchemParser>), so that
//! `\ce` and `\pu` are read the way MathJax and KaTeX read them. mhchemParser is Copyright 2015-2023 Martin Hensel, and is licensed
//! under the Apache License, Version 2.0 (<http://www.apache.org/licenses/LICENSE-2.0>). The state machines, their
//! transitions, and the patterns are mhchem's, in the same order, with mhchem's names in the comments.
//!
//! How mhchem works: a state machine reads the text. In each state, the first transition whose pattern matches at the
//! start of what is left is taken. Its actions add to a buffer or write out nodes, and it says what the next state is.
//! A formula such as `^{14}_{6}C^{2+}` is held in the buffer as five parts (mhchem's "chemfive"): an amount `a`, the
//! scripts before the element (`b` above, `p` below), the element `o`, and the scripts after it (`d` above, `q`
//! below). Each part is then read by its own state machine.
//!
//! mhchem turns the nodes into TeX, with phantoms and kerns for the look. Here the nodes become math directly: elements
//! are upright `mi`s, one for each element (`NaCl` is Na and Cl), scripts are in `mmultiscripts` (as MathCAT makes
//! from MathJax's MathML, so that speech is the same), and arrows are `mo`s with the text above and below them in
//! `mover`/`munder`. Bits of TeX (a `$…$`, or a command such as `\alpha`) go back to the LaTeX grammar. The whole is
//! an `mrow` with `intent=":chemical-equation"`.
//!
//! In `\pu`, the number comes first and the units after it. mhchem doesn't know the units: they are the letters, as
//! they were typed (`kJ`, `mol-1`). Each is one upright `mi` with its power (`mol^{-1}`), and all the units are an
//! `mrow` (or one element) with `intent=":unit"`, as siunitx's are, which speech reads as units. A `/` stays as it
//! was typed, and `//` is a fraction. Digits are not grouped.
//!
//! What is left out: colors (the colored text is kept), the look of bonds such as `~=` (they are `∼`), and spacing.
//!
//! mhchem reports some errors (an unknown bond, a `}` with no `{`). Here nothing is an error: a pattern that would
//! report one doesn't match, and what can't be read at all is TeX.

#![allow(clippy::needless_return)]

use super::super::expr::bx;
use super::super::Expr;
use super::{group_at, nested_math};
use crate::parser::limit::Limited;
use lazy_regex::regex;
use std::cell::{Cell, RefCell};

/// The `intent` of what `\ce` reads
const INTENT: &str = ":chemical-equation";

/// Read the argument of `\ce` at `pos` of `input`. Gives back the math and the length that was read.
pub(super) fn read(input: &Limited, pos: usize) -> (Expr, usize) {
    let mut at = 0;
    let Some(argument) = group_at(&input[pos..], &mut at) else {
        return (Expr::Row(vec![]), 0);
    };
    let reader = Reader { limit: input, in_units: Cell::new(false), ends: RefCell::new(vec![]) };
    let nodes = reader.go(&argument, Machine::Ce);
    let items = reader.build(&nodes);
    if items.is_empty() {
        return (Expr::Row(vec![]), at);
    }
    return (Expr::Intent { intent: INTENT.into(), body: bx(row(items)) }, at);
}

/// Read the argument of `\pu` at `pos` of `input`. Gives back the math and the length that was read.
pub(super) fn read_pu(input: &Limited, pos: usize) -> (Expr, usize) {
    let mut at = 0;
    let Some(argument) = group_at(&input[pos..], &mut at) else {
        return (Expr::Row(vec![]), 0);
    };
    let reader = Reader { limit: input, in_units: Cell::new(false), ends: RefCell::new(vec![]) };
    let nodes = reader.go(&argument, Machine::Pu);
    return (row(reader.build(&nodes)), at);
}

/// mhchem's state machines
#[derive(Clone, Copy, PartialEq, Debug)]
enum Machine {
    /// "ce": the whole `\ce`
    Ce,
    /// "a": an amount
    A,
    /// "o": an element
    O,
    /// "text": text in braces
    Text,
    /// "pq": a subscript
    Pq,
    /// "bd": a superscript
    Bd,
    /// "oxidation": an oxidation state, such as `II`
    Oxidation,
    /// "tex-math": TeX
    TexMath,
    /// "tex-math tight": TeX in an amount, where `+` and `-` are not operators
    TexMathTight,
    /// "9,9": a number, where `,` is the decimal marker
    NineNine,
    /// "pu": the whole `\pu`
    Pu,
    /// "pu-2": units
    Pu2,
    /// "pu-9,9": a number in `\pu`
    PuNineNine,
}

/// What mhchem read
#[derive(Clone, Debug, PartialEq)]
enum Node {
    /// TeX: "copy", which writes a string
    Tex(String),
    /// "tex-math"
    TexMath(String),
    /// "chemfive": an amount, scripts before (`b` above, `p` below), an element, and scripts after (`d` above, `q`
    /// below). `d_type` is "kv" (`d` and `q` are one pair of scripts), "oxidation", or "".
    Chemfive { a: Vec<Node>, b: Vec<Node>, p: Vec<Node>, o: Vec<Node>, q: Vec<Node>, d: Vec<Node>, d_type: &'static str },
    /// "rm": upright letters
    Rm(String),
    /// "text"
    Text(String),
    /// "roman numeral": an oxidation state
    Roman(String),
    /// "state of aggregation" and "state of aggregation subscript": `(aq)`
    StateOfAggregation(Vec<Node>),
    /// "bond", by its kind: `-`, `=`, `#`, …
    Bond(String),
    /// "frac": a fraction in an amount, such as `1/2`
    Frac(String, String),
    /// "frac-ce": `\frac`
    FracCe(Vec<Node>, Vec<Node>),
    /// `\overset{over}{base}`
    Overset(Vec<Node>, Vec<Node>),
    /// `\underset{under}{base}`
    Underset(Vec<Node>, Vec<Node>),
    /// `\underbrace{base}_{under}`
    Underbrace(Vec<Node>, Vec<Node>),
    /// "color", by what is colored
    Color(Vec<Node>),
    /// "arrow", with the text above (`rd`) and below (`rq`) it
    Arrow { r: String, rd: Vec<Node>, rq: Vec<Node> },
    /// "operator", by its kind: `+`, `-`, `\pm`, …
    Operator(String),
    /// A node of only a type: "hyphen", "ellipsis", "addition compound", "electron dot", "KV x", "prime", "circa",
    /// "tinySkip", "entitySkip", "commaDecimal"
    Insert(&'static str),
    /// "1st-level escape": `&`, `\\`, and `\hline`
    Escape,
    /// "comma enumeration": `,` or `;`
    Comma(String),
    /// Units in `\pu`: what the "output" of the pu machine writes
    Units(Vec<Node>),
    /// A unit in `\pu`, as typed, with its powers: "rm" in the pu-2 machine
    Unit(String),
}

/// mhchem's patterns, by its names. The order is not important here.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Pat {
    /// 'empty'
    Empty,
    /// 'else'
    Else,
    /// 'else2'
    Else2,
    /// 'space'
    Space,
    /// 'space A'
    SpaceA,
    /// 'a-z'
    LowerAz,
    /// 'x'
    X,
    /// 'x$'
    XEnd,
    /// 'i$'
    IEnd,
    /// 'letters'
    Letters,
    /// '\\greek'
    Greek,
    /// 'digits'
    Digits,
    /// '-9.,9'
    Number,
    /// '-9.,9 no missing 0'
    NumberNoMissing0,
    /// 'state of aggregation $'
    StateOfAggregation,
    /// '_{(state of aggregation)}$'
    SubStateOfAggregation,
    /// '{[('
    Open,
    /// ')]}'
    Close,
    /// ', '
    CommaSpace,
    /// ','
    Comma,
    /// '.'
    Dot,
    /// '. __* '
    AdditionDot,
    /// '...'
    Ellipsis,
    /// '^{(...)}'
    SupGroup,
    /// '^($...$)'
    SupDollars,
    /// '^a'
    SupA,
    /// '^\\x{}{}'
    SupCommand2,
    /// '^\\x{}'
    SupCommand1,
    /// '^\\x'
    SupCommand,
    /// '\''
    Prime,
    /// '_{(...)}'
    SubGroup,
    /// '_($...$)'
    SubDollars,
    /// '_9'
    Sub9,
    /// '_\\x{}{}'
    SubCommand2,
    /// '_\\x{}'
    SubCommand1,
    /// '_\\x'
    SubCommand,
    /// '^_'
    EmptyScript,
    /// '{}^'
    EmptyGroupSup,
    /// '{}'
    EmptyGroup,
    /// '{...}'
    Braces,
    /// '{(...)}'
    InBraces,
    /// '$...$'
    Dollars,
    /// '${(...)}$__$(...)$'
    InDollars,
    /// '=<>'
    BondChar,
    /// '#'
    Hash,
    /// '+'
    Plus,
    /// '-$'
    MinusEnd,
    /// '-9'
    MinusDigit,
    /// '- orbital overlap'
    MinusOrbital,
    /// '-'
    Minus,
    /// 'pm-operator'
    PmOperator,
    /// 'operator'
    Operator,
    /// 'arrowUpDown'
    ArrowUpDown,
    /// '\\bond{(...)}'
    BondCommand,
    /// '->'
    Arrow,
    /// 'CMT'
    Cmt,
    /// '[(...)]'
    Brackets,
    /// '1st-level escape'
    Escape,
    /// '\\,'
    Space2,
    /// '\\x{}{}'
    Command2,
    /// '\\x{}'
    Command1,
    /// '\\ca'
    Ca,
    /// '\\x'
    Command,
    /// 'orbital'
    Orbital,
    /// 'others'
    Others,
    /// '\\frac{(...)}'
    FracCommand,
    /// '\\overset{(...)}'
    OversetCommand,
    /// '\\underset{(...)}'
    UndersetCommand,
    /// '\\underbrace{(...)}'
    UnderbraceCommand,
    /// '\\color{(...)}'
    ColorCommand,
    /// '\\color{(...)}{(...)}'
    ColorCommand2,
    /// '\\ce{(...)}'
    CeCommand,
    /// '\\pu{(...)}'
    PuCommand,
    /// 'oxidation$'
    Oxidation,
    /// 'd-oxidation$'
    DOxidation,
    /// '1/2$'
    Half,
    /// 'amount' and 'amount2'
    Amount,
    /// '(KV letters),'
    KvLetters,
    /// 'formula$'
    Formula,
    /// 'uprightEntities'
    UprightEntities,
    /// 'space$'
    SpaceEnd,
    /// '(-)(9)^(-9)'
    NumberPower,
    /// '(-)(9.,9)(e)(99)'
    ENumber,
    /// '//'
    DoubleSlash,
    /// '/'
    Slash,
    /// '*' (in pu-2)
    StarDot,
    /// '^(-1)'
    SupNumber,
}

/// What a pattern matched: one string, two for a command with two arguments, or the groups of a number in `\pu` (an
/// empty string for a group that didn't match)
#[derive(Debug)]
enum M {
    One(String),
    Two(String, String),
    Groups(Vec<String>),
}

impl M {
    /// The string matched, or the first of two
    fn s(&self) -> &str {
        return match self {
            M::One(s) | M::Two(s, _) => s,
            M::Groups(groups) => groups.first().map_or("", String::as_str),
        };
    }

    /// The two strings matched
    fn two(&self) -> (&str, &str) {
        return match self {
            M::One(s) => (s, ""),
            M::Two(a, b) => (a, b),
            M::Groups(_) => (self.s(), ""),
        };
    }
}

/// mhchem's actions, by its names
#[derive(Clone, Copy, PartialEq, Debug)]
enum Act {
    /// 'a=' and the others: add what matched to a part of the buffer
    AEq,
    BEq,
    PEq,
    OEq,
    QEq,
    DEq,
    /// 'text='
    TextEq,
    /// 'o=+p1': add this to `o`
    OEqPlus(&'static str),
    /// 'insert': write a node of this type
    Insert(&'static str),
    /// 'insert+p1': write a node of this type with what matched
    InsertP1(&'static str),
    /// 'copy': write what matched, as TeX
    Copy,
    /// 'rm'
    Rm,
    /// 'text': read what matched as text
    Text,
    /// 'tex-math'
    TexMath,
    /// 'tex-math tight'
    TexMathTight,
    /// 'bond', of this kind or of what matched
    Bond(Option<&'static str>),
    /// 'color0-output': a color for what follows, which is dropped
    Color0Output,
    /// 'ce': read what matched with the ce machine
    Ce,
    /// 'pu'
    Pu,
    /// '1/2'
    Half,
    /// '9,9'
    NineNine,
    /// 'o after d'
    OAfterD,
    /// 'd= kv'
    DEqKv,
    /// 'charge or bond'
    ChargeOrBond,
    /// '- after o/d', and whether it is after `d`
    MinusAfterOD(bool),
    /// 'a to o'
    AToO,
    /// 'sb=true' and 'sb=false'
    Sb(bool),
    /// 'beginsWithBond=true' and 'beginsWithBond=false'
    BeginsWithBond(bool),
    /// 'parenthesisLevel++' and 'parenthesisLevel--'
    Parenthesis(i32),
    /// 'state of aggregation'
    StateOfAggregation,
    /// 'comma'
    Comma,
    /// 'output', with mhchem's option: 0 (none), 1, or 2
    Output(u8),
    /// 'oxidation-output'
    OxidationOutput,
    /// 'frac-output'
    FracOutput,
    /// 'overset-output'
    OversetOutput,
    /// 'underset-output'
    UndersetOutput,
    /// 'underbrace-output'
    UnderbraceOutput,
    /// 'color-output'
    ColorOutput,
    /// 'r=', 'rdt=', 'rd=', 'rqt=', 'rq=': the arrow and its text
    REq,
    RdtEq,
    RdEq,
    RqtEq,
    RqEq,
    /// 'operator', of this kind or of what matched
    Operator(Option<&'static str>),
    /// 'tight operator'
    TightOperator,
    /// 'roman-numeral'
    RomanNumeral,
    /// 'rm=' (in pu-2)
    RmEq,
    /// '^(-1)': add a power to the unit
    PowerOfUnit,
    /// 'enumber': a number in `\pu`, with its uncertainty and exponent
    ENumber,
    /// 'number^': a number in `\pu` with a power, such as `10^-3`
    NumberPower,
}

/// What a transition does: its actions, the next state ("" stays), whether the input is read again (`revisit`), and
/// whether the next transitions are tried too (`cont`, mhchem's toContinue)
struct Task {
    acts: &'static [Act],
    next: &'static str,
    revisit: bool,
    cont: bool,
}

/// A transition
const fn t(acts: &'static [Act], next: &'static str) -> Task {
    return Task { acts, next, revisit: false, cont: false };
}

/// A transition that reads the input again in the next state
const fn again(acts: &'static [Act], next: &'static str) -> Task {
    return Task { acts, next, revisit: true, cont: false };
}

/// Patterns, and for which states ("0|1|2", or "*" for all) they do what
type Row = (&'static [Pat], &'static [(&'static str, Task)]);

use Act::*;

/// mhchem's 'ce' machine
static CE: &[Row] = &[
    (&[Pat::Empty], &[("*", t(&[Output(0)], ""))]),
    (&[Pat::Else], &[("0|1|2", Task { acts: &[BeginsWithBond(false)], next: "", revisit: true, cont: true })]),
    (&[Pat::Oxidation], &[("0", t(&[OxidationOutput], ""))]),
    (&[Pat::Cmt], &[("r", t(&[RdtEq], "rt")), ("rd", t(&[RqtEq], "rdt"))]),
    (&[Pat::ArrowUpDown], &[("0|1|2|as", t(&[Sb(false), Output(0), Operator(None)], "1"))]),
    (&[Pat::UprightEntities], &[("0|1|2", t(&[OEq, Output(0)], "1"))]),
    (&[Pat::Orbital], &[("0|1|2|3", t(&[OEq], "o"))]),
    (&[Pat::Arrow], &[("0|1|2|3", t(&[REq], "r")), ("a|as", t(&[Output(0), REq], "r")), ("*", t(&[Output(0), REq], "r"))]),
    (&[Pat::Plus], &[
        ("o", t(&[DEqKv], "d")),
        ("d|D", t(&[DEq], "d")),
        ("q", t(&[DEq], "qd")),
        ("qd|qD", t(&[DEq], "qd")),
        ("dq", t(&[Output(0), DEq], "d")),
        ("3", t(&[Sb(false), Output(0), Operator(None)], "0")),
    ]),
    (&[Pat::Amount], &[("0|2", t(&[AEq], "a"))]),
    (&[Pat::PmOperator], &[("0|1|2|a|as", t(&[Sb(false), Output(0), Operator(Some("\\pm"))], "0"))]),
    (&[Pat::Operator], &[("0|1|2|a|as", t(&[Sb(false), Output(0), Operator(None)], "0"))]),
    (&[Pat::MinusEnd], &[
        ("o|q", t(&[ChargeOrBond, Output(0)], "qd")),
        ("d", t(&[DEq], "d")),
        ("D", t(&[Output(0), Bond(Some("-"))], "3")),
        ("q", t(&[DEq], "qd")),
        ("qd", t(&[DEq], "qd")),
        ("qD|dq", t(&[Output(0), Bond(Some("-"))], "3")),
    ]),
    (&[Pat::MinusDigit], &[("3|o", t(&[Output(0), Insert("hyphen")], "3"))]),
    (&[Pat::MinusOrbital], &[("o", t(&[Output(0), Insert("hyphen")], "2")), ("d", t(&[Output(0), Insert("hyphen")], "2"))]),
    (&[Pat::Minus], &[
        ("0|1|2", t(&[Output(1), BeginsWithBond(true), Bond(Some("-"))], "3")),
        ("3", t(&[Bond(Some("-"))], "")),
        ("a", t(&[Output(0), Insert("hyphen")], "2")),
        ("as", t(&[Output(2), Bond(Some("-"))], "3")),
        ("b", t(&[BEq], "")),
        ("o", t(&[MinusAfterOD(false)], "2")),
        ("q", t(&[MinusAfterOD(false)], "2")),
        ("d|qd|dq", t(&[MinusAfterOD(true)], "2")),
        ("D|qD|p", t(&[Output(0), Bond(Some("-"))], "3")),
    ]),
    (&[Pat::Amount], &[("1|3", t(&[AEq], "a"))]),
    (&[Pat::Letters], &[
        ("0|1|2|3|a|as|b|p|bp|o", t(&[OEq], "o")),
        ("q|dq", t(&[Output(0), OEq], "o")),
        ("d|D|qd|qD", t(&[OAfterD], "o")),
    ]),
    (&[Pat::Digits], &[("o", t(&[QEq], "q")), ("d|D", t(&[QEq], "dq")), ("q", t(&[Output(0), OEq], "o")), ("a", t(&[OEq], "o"))]),
    (&[Pat::SpaceA], &[("b|p|bp", t(&[], ""))]),
    (&[Pat::Space], &[
        ("a", t(&[], "as")),
        ("0", t(&[Sb(false)], "")),
        ("1|2", t(&[Sb(true)], "")),
        ("r|rt|rd|rdt|rdq", t(&[Output(0)], "0")),
        ("*", t(&[Output(0), Sb(true)], "1")),
    ]),
    (&[Pat::Escape], &[
        ("1|2", t(&[Output(0), InsertP1("1st-level escape")], "")),
        ("*", t(&[Output(0), InsertP1("1st-level escape")], "0")),
    ]),
    (&[Pat::Brackets], &[("r|rt", t(&[RdEq], "rd")), ("rd|rdt", t(&[RqEq], "rdq"))]),
    (&[Pat::Ellipsis], &[
        ("o|d|D|dq|qd|qD", t(&[Output(0), Bond(Some("..."))], "3")),
        ("*", t(&[Output(1), Insert("ellipsis")], "1")),
    ]),
    (&[Pat::AdditionDot], &[("*", t(&[Output(0), Insert("addition compound")], "1"))]),
    (&[Pat::StateOfAggregation], &[("*", t(&[Output(0), StateOfAggregation], "1"))]),
    (&[Pat::Open], &[
        ("a|as|o", t(&[OEq, Output(0), Parenthesis(1)], "2")),
        ("0|1|2|3", t(&[OEq, Output(0), Parenthesis(1)], "2")),
        ("*", t(&[Output(0), OEq, Output(0), Parenthesis(1)], "2")),
    ]),
    (&[Pat::Close], &[
        ("0|1|2|3|b|p|bp|o", t(&[OEq, Parenthesis(-1)], "o")),
        ("a|as|d|D|q|qd|qD|dq", t(&[Output(0), OEq, Parenthesis(-1)], "o")),
    ]),
    (&[Pat::CommaSpace], &[("*", t(&[Output(0), Comma], "0"))]),
    (&[Pat::EmptyScript], &[("*", t(&[], ""))]),
    (&[Pat::SupGroup, Pat::SupDollars], &[
        ("0|1|2|as", t(&[BEq], "b")),
        ("p", t(&[BEq], "bp")),
        ("3|o", t(&[DEqKv], "D")),
        ("q", t(&[DEq], "qD")),
        ("d|D|qd|qD|dq", t(&[Output(0), DEq], "D")),
    ]),
    (&[Pat::SupA, Pat::SupCommand2, Pat::SupCommand1, Pat::SupCommand, Pat::Prime], &[
        ("0|1|2|as", t(&[BEq], "b")),
        ("p", t(&[BEq], "bp")),
        ("3|o", t(&[DEqKv], "d")),
        ("q", t(&[DEq], "qd")),
        ("d|qd|D|qD", t(&[DEq], "")),
        ("dq", t(&[Output(0), DEq], "d")),
    ]),
    (&[Pat::SubStateOfAggregation], &[("d|D|q|qd|qD|dq", t(&[Output(0), QEq], "q"))]),
    (&[Pat::SubGroup, Pat::SubDollars, Pat::Sub9, Pat::SubCommand2, Pat::SubCommand1, Pat::SubCommand], &[
        ("0|1|2|as", t(&[PEq], "p")),
        ("b", t(&[PEq], "bp")),
        ("3|o", t(&[QEq], "q")),
        ("d|D", t(&[QEq], "dq")),
        ("q|qd|qD|dq", t(&[Output(0), QEq], "q")),
    ]),
    (&[Pat::BondChar], &[("0|1|2|3|a|as|o|q|d|D|qd|qD|dq", t(&[Output(2), Bond(None)], "3"))]),
    (&[Pat::Hash], &[("0|1|2|3|a|as|o", t(&[Output(2), Bond(Some("#"))], "3"))]),
    (&[Pat::EmptyGroupSup], &[("*", t(&[Output(1), Insert("tinySkip")], "1"))]),
    (&[Pat::EmptyGroup], &[("*", t(&[Output(1)], "1"))]),
    (&[Pat::Braces], &[("0|1|2|3|a|as|b|p|bp", t(&[OEq], "o")), ("o|d|D|q|qd|qD|dq", t(&[Output(0), OEq], "o"))]),
    (&[Pat::Dollars], &[
        ("a", t(&[AEq], "")),
        ("0|1|2|3|as|b|p|bp|o", t(&[OEq], "o")),
        ("as|o", t(&[OEq], "")),
        ("q|d|D|qd|qD|dq", t(&[Output(0), OEq], "o")),
    ]),
    (&[Pat::BondCommand], &[("*", t(&[Output(2), Bond(None)], "3"))]),
    (&[Pat::FracCommand], &[("*", t(&[Output(1), FracOutput], "3"))]),
    (&[Pat::OversetCommand], &[("*", t(&[Output(2), OversetOutput], "3"))]),
    (&[Pat::UndersetCommand], &[("*", t(&[Output(2), UndersetOutput], "3"))]),
    (&[Pat::UnderbraceCommand], &[("*", t(&[Output(2), UnderbraceOutput], "3"))]),
    (&[Pat::ColorCommand2], &[("*", t(&[Output(2), ColorOutput], "3"))]),
    (&[Pat::ColorCommand], &[("*", t(&[Output(2), Color0Output], ""))]),
    (&[Pat::CeCommand], &[("*", t(&[Output(2), Ce], "3"))]),
    (&[Pat::Space2], &[("*", t(&[Output(1), Copy], "1"))]),
    (&[Pat::PuCommand], &[("*", t(&[Output(0), Pu], "3"))]),
    (&[Pat::Command2, Pat::Command1, Pat::Command], &[
        ("0|1|2|3|a|as|b|p|bp|o|c0", t(&[OEq, Output(0)], "3")),
        ("*", t(&[Output(0), OEq, Output(0)], "3")),
    ]),
    (&[Pat::Others], &[("*", t(&[Output(1), Copy], "3"))]),
    (&[Pat::Else2], &[
        ("a", again(&[AToO], "o")),
        ("as", again(&[Output(0), Sb(true)], "1")),
        ("r|rt|rd|rdt|rdq", again(&[Output(0)], "0")),
        ("*", t(&[Output(0), Copy], "3")),
    ]),
];

/// mhchem's 'a' machine
static A: &[Row] = &[
    (&[Pat::Empty], &[("*", t(&[], ""))]),
    (&[Pat::Half], &[("0", t(&[Half], ""))]),
    (&[Pat::Else], &[("0", again(&[], "1"))]),
    (&[Pat::InDollars], &[("*", t(&[TexMathTight], "1"))]),
    (&[Pat::Comma], &[("*", t(&[Insert("commaDecimal")], ""))]),
    (&[Pat::Else2], &[("*", t(&[Copy], ""))]),
];

/// mhchem's 'o' machine
static O: &[Row] = &[
    (&[Pat::Empty], &[("*", t(&[], ""))]),
    (&[Pat::Half], &[("0", t(&[Half], ""))]),
    (&[Pat::Else], &[("0", again(&[], "1"))]),
    (&[Pat::Letters], &[("*", t(&[Rm], ""))]),
    (&[Pat::Ca], &[("*", t(&[Insert("circa")], ""))]),
    (&[Pat::PuCommand], &[("*", t(&[Pu], ""))]),
    (&[Pat::Command2, Pat::Command1, Pat::Command], &[("*", t(&[Copy], ""))]),
    (&[Pat::InDollars], &[("*", t(&[TexMath], ""))]),
    (&[Pat::InBraces], &[("*", t(&[Text], ""))]),
    (&[Pat::Else2], &[("*", t(&[Copy], ""))]),
];

/// mhchem's 'text' machine
static TEXT: &[Row] = &[
    (&[Pat::Empty], &[("*", t(&[Output(0)], ""))]),
    (&[Pat::Braces], &[("*", t(&[TextEq], ""))]),
    (&[Pat::InDollars], &[("*", t(&[TexMath], ""))]),
    (&[Pat::Greek], &[("*", t(&[Output(0), Rm], ""))]),
    (&[Pat::PuCommand], &[("*", t(&[Output(0), Pu], ""))]),
    (&[Pat::Space2, Pat::Command2, Pat::Command1, Pat::Command], &[("*", t(&[Output(0), Copy], ""))]),
    (&[Pat::Else], &[("*", t(&[TextEq], ""))]),
];

/// mhchem's 'pq' machine
static PQ: &[Row] = &[
    (&[Pat::Empty], &[("*", t(&[], ""))]),
    (&[Pat::StateOfAggregation], &[("*", t(&[StateOfAggregation], ""))]),
    (&[Pat::IEnd], &[("0", again(&[], "!f"))]),
    (&[Pat::KvLetters], &[("0", t(&[Rm], "0"))]),
    (&[Pat::Formula], &[("0", again(&[], "f"))]),
    (&[Pat::Half], &[("0", t(&[Half], ""))]),
    (&[Pat::Else], &[("0", again(&[], "!f"))]),
    (&[Pat::InDollars], &[("*", t(&[TexMath], ""))]),
    (&[Pat::InBraces], &[("*", t(&[Text], ""))]),
    (&[Pat::LowerAz], &[("f", t(&[TexMath], ""))]),
    (&[Pat::Letters], &[("*", t(&[Rm], ""))]),
    (&[Pat::Number], &[("*", t(&[NineNine], ""))]),
    (&[Pat::Comma], &[("*", t(&[InsertP1("comma enumeration S")], ""))]),
    (&[Pat::ColorCommand2], &[("*", t(&[ColorOutput], ""))]),
    (&[Pat::ColorCommand], &[("*", t(&[Color0Output], ""))]),
    (&[Pat::CeCommand], &[("*", t(&[Ce], ""))]),
    (&[Pat::PuCommand], &[("*", t(&[Pu], ""))]),
    (&[Pat::Space2, Pat::Command2, Pat::Command1, Pat::Command], &[("*", t(&[Copy], ""))]),
    (&[Pat::Else2], &[("*", t(&[Copy], ""))]),
];

/// mhchem's 'bd' machine
static BD: &[Row] = &[
    (&[Pat::Empty], &[("*", t(&[], ""))]),
    (&[Pat::XEnd], &[("0", again(&[], "!f"))]),
    (&[Pat::Formula], &[("0", again(&[], "f"))]),
    (&[Pat::Else], &[("0", again(&[], "!f"))]),
    (&[Pat::NumberNoMissing0], &[("*", t(&[NineNine], ""))]),
    (&[Pat::Dot], &[("*", t(&[Insert("electron dot")], ""))]),
    (&[Pat::LowerAz], &[("f", t(&[TexMath], ""))]),
    (&[Pat::X], &[("*", t(&[Insert("KV x")], ""))]),
    (&[Pat::Letters], &[("*", t(&[Rm], ""))]),
    (&[Pat::Prime], &[("*", t(&[Insert("prime")], ""))]),
    (&[Pat::InDollars], &[("*", t(&[TexMath], ""))]),
    (&[Pat::InBraces], &[("*", t(&[Text], ""))]),
    (&[Pat::ColorCommand2], &[("*", t(&[ColorOutput], ""))]),
    (&[Pat::ColorCommand], &[("*", t(&[Color0Output], ""))]),
    (&[Pat::CeCommand], &[("*", t(&[Ce], ""))]),
    (&[Pat::PuCommand], &[("*", t(&[Pu], ""))]),
    (&[Pat::Space2, Pat::Command2, Pat::Command1, Pat::Command], &[("*", t(&[Copy], ""))]),
    (&[Pat::Else2], &[("*", t(&[Copy], ""))]),
];

/// mhchem's 'oxidation' machine
static OXIDATION: &[Row] = &[
    (&[Pat::Empty], &[("*", t(&[RomanNumeral], ""))]),
    (&[Pat::PmOperator], &[("*", t(&[OEqPlus("\\pm")], ""))]),
    (&[Pat::Else], &[("*", t(&[OEq], ""))]),
];

/// mhchem's 'tex-math' machine
static TEX_MATH: &[Row] = &[
    (&[Pat::Empty], &[("*", t(&[Output(0)], ""))]),
    (&[Pat::CeCommand], &[("*", t(&[Output(0), Ce], ""))]),
    (&[Pat::PuCommand], &[("*", t(&[Output(0), Pu], ""))]),
    (&[Pat::Braces, Pat::Space2, Pat::Command2, Pat::Command1, Pat::Command], &[("*", t(&[OEq], ""))]),
    (&[Pat::Else], &[("*", t(&[OEq], ""))]),
];

/// mhchem's 'tex-math tight' machine
static TEX_MATH_TIGHT: &[Row] = &[
    (&[Pat::Empty], &[("*", t(&[Output(0)], ""))]),
    (&[Pat::CeCommand], &[("*", t(&[Output(0), Ce], ""))]),
    (&[Pat::PuCommand], &[("*", t(&[Output(0), Pu], ""))]),
    (&[Pat::Braces, Pat::Space2, Pat::Command2, Pat::Command1, Pat::Command], &[("*", t(&[OEq], ""))]),
    (&[Pat::Minus, Pat::Plus], &[("*", t(&[TightOperator], ""))]),
    (&[Pat::Else], &[("*", t(&[OEq], ""))]),
];

/// mhchem's '9,9' machine
static NINE_NINE: &[Row] = &[
    (&[Pat::Empty], &[("*", t(&[], ""))]),
    (&[Pat::Comma], &[("*", t(&[Insert("commaDecimal")], ""))]),
    (&[Pat::Else], &[("*", t(&[Copy], ""))]),
];

/// mhchem's 'pu' machine
static PU: &[Row] = &[
    (&[Pat::Empty], &[("*", t(&[Output(0)], ""))]),
    (&[Pat::SpaceEnd], &[("*", t(&[Output(0), Insert("pu-space-1")], ""))]),
    (&[Pat::Open, Pat::Close], &[("0|a", t(&[Copy], ""))]),
    (&[Pat::NumberPower], &[("0", t(&[NumberPower], "a"))]),
    (&[Pat::ENumber], &[("0", t(&[ENumber], "a"))]),
    (&[Pat::Space], &[("0|a", t(&[], ""))]),
    (&[Pat::PmOperator], &[("0|a", t(&[Operator(Some("\\pm"))], "0"))]),
    (&[Pat::Operator], &[("0|a", t(&[Copy], "0"))]),
    (&[Pat::DoubleSlash], &[("d", t(&[OEq], "/"))]),
    (&[Pat::Slash], &[("d", t(&[OEq], "/"))]),
    (&[Pat::Braces, Pat::Else], &[
        ("0|d", t(&[DEq], "d")),
        ("a", t(&[Insert("pu-space-1"), DEq], "d")),
        ("/|q", t(&[QEq], "q")),
    ]),
];

/// mhchem's 'pu-2' machine
static PU2: &[Row] = &[
    (&[Pat::Empty], &[("*", t(&[Output(0)], ""))]),
    (&[Pat::StarDot], &[("*", t(&[Output(0), Insert("tight cdot")], "0"))]),
    (&[Pat::Command], &[("*", t(&[RmEq], ""))]),
    (&[Pat::Space], &[("*", t(&[Output(0), Insert("pu-space-2")], "0"))]),
    (&[Pat::SupGroup, Pat::SupNumber], &[("1", t(&[PowerOfUnit], ""))]),
    (&[Pat::Number], &[("0", t(&[RmEq], "0")), ("1", t(&[PowerOfUnit], "0"))]),
    (&[Pat::Braces, Pat::Else], &[("*", t(&[RmEq], "1"))]),
];

/// mhchem's 'pu-9,9' machine. mhchem groups the digits by three; here they are not.
static PU_NINE_NINE: &[Row] = &[
    (&[Pat::Empty], &[("0|o", t(&[Output(0)], ""))]),
    (&[Pat::Comma], &[("0", t(&[Output(0), Insert("commaDecimal")], "o"))]),
    (&[Pat::Dot], &[("0", t(&[Output(0), Copy], "o"))]),
    (&[Pat::Else], &[("*", t(&[TextEq], ""))]),
];

/// The transitions of `machine`
fn table(machine: Machine) -> &'static [Row] {
    return match machine {
        Machine::Ce => CE,
        Machine::A => A,
        Machine::O => O,
        Machine::Text => TEXT,
        Machine::Pq => PQ,
        Machine::Bd => BD,
        Machine::Oxidation => OXIDATION,
        Machine::TexMath => TEX_MATH,
        Machine::TexMathTight => TEX_MATH_TIGHT,
        Machine::NineNine => NINE_NINE,
        Machine::Pu => PU,
        Machine::Pu2 => PU2,
        Machine::PuNineNine => PU_NINE_NINE,
    };
}

/// Is `state` one of the states of `states` ("0|1|2", or "*" for all)?
fn in_states(states: &str, state: &str) -> bool {
    return states == "*" || states.split('|').any(|s| s == state);
}

/// What a state machine holds while it reads. An empty string is mhchem's `undefined`.
#[derive(Default)]
struct Buffer {
    a: String,
    b: String,
    p: String,
    o: String,
    q: String,
    d: String,
    /// "kv", "oxidation", or ""
    d_type: &'static str,
    text: String,
    rm: String,
    r: String,
    rd: String,
    rdt: String,
    rq: String,
    rqt: String,
    sb: bool,
    begins_with_bond: bool,
    parenthesis_level: i32,
}

impl Buffer {
    /// Empty it, except for what mhchem keeps
    fn clear(&mut self) {
        *self = Buffer { begins_with_bond: self.begins_with_bond, parenthesis_level: self.parenthesis_level, ..Buffer::default() };
    }
}

/// What reads a `\ce` or a `\pu`. Its work takes steps from the parse of the LaTeX it is in.
struct Reader<'a> {
    limit: &'a Limited,
    /// While the math of units is made, units in them are not units again
    in_units: Cell<bool>,
    /// For each `go` that is reading: where its text ends, and where the last of each end mark that [`Reader::groups`]
    /// looked for is (`None` for none). A group whose end mark is not after it is not scanned for to the end, so text
    /// whose groups are not closed yet takes linear time, not quadratic.
    ends: RefCell<Vec<EndMarks>>,
}

/// Where the text that a `go` reads ends, and where the last of each end mark is in it
type EndMarks = (usize, Vec<(&'static str, Option<usize>)>);

impl Reader<'_> {
    /// Read `input` with `machine` (mhchem's `go`)
    fn go(&self, input: &str, machine: Machine) -> Vec<Node> {
        if input.is_empty() || !self.limit.has_stack() || !self.limit.spend_steps(input.len()) {
            return vec![];
        }
        let input = input.replace('\n', " ").replace(['\u{2212}', '\u{2013}', '\u{2014}', '\u{2010}'], "-").replace('\u{2026}', "...");
        self.ends.borrow_mut().push((input.as_ptr() as usize + input.len(), vec![]));
        let output = self.read_with(&input, machine);
        self.ends.borrow_mut().pop();
        return output;
    }

    /// The loop of [`Reader::go`], on `input` with its characters changed
    fn read_with(&self, input: &str, machine: Machine) -> Vec<Node> {
        let mut output = Vec::new();
        let mut state: &'static str = "0";
        let mut buffer = Buffer::default();
        let mut pos = 0;
        let mut last_pos = usize::MAX;
        let mut watchdog = 10;
        loop {
            if last_pos != pos {
                watchdog = 10;
                last_pos = pos;
            } else {
                watchdog -= 1;
            }
            let current = state;
            'transitions: for (patterns, tasks) in table(machine) {
                for (states, task) in tasks.iter() {
                    if !in_states(states, current) {
                        continue;
                    }
                    for &pattern in patterns.iter() {
                        if !self.limit.spend_steps(1) {
                            return output;
                        }
                        let Some((matched, len)) = self.find(pattern, &input[pos..]) else {
                            continue;
                        };
                        for &act in task.acts {
                            output.extend(self.act(machine, &mut buffer, act, &matched));
                        }
                        if !task.next.is_empty() {
                            state = task.next;
                        }
                        if pos >= input.len() {
                            return output;
                        }
                        if !task.revisit {
                            pos += len;
                        }
                        if !task.cont {
                            break 'transitions;
                        }
                    }
                }
            }
            if watchdog <= 0 {
                // mhchem reports a bug here. What is left is TeX.
                output.push(Node::Tex(input[pos..].to_string()));
                return output;
            }
        }
    }

    /// Do `act`, in `machine`, with what matched. Gives back the nodes it writes.
    fn act(&self, machine: Machine, buffer: &mut Buffer, act: Act, matched: &M) -> Vec<Node> {
        let m = matched.s();
        match act {
            AEq => buffer.a.push_str(m),
            BEq => buffer.b.push_str(m),
            PEq => buffer.p.push_str(m),
            OEq => buffer.o.push_str(m),
            QEq => buffer.q.push_str(m),
            DEq => buffer.d.push_str(m),
            TextEq => buffer.text.push_str(m),
            OEqPlus(text) => buffer.o.push_str(text),
            Insert(kind) => return vec![Node::Insert(kind)],
            InsertP1(kind) => return vec![if kind == "1st-level escape" { Node::Escape } else { Node::Comma(m.to_string()) }],
            Copy => return vec![Node::Tex(m.to_string())],
            Rm => return vec![Node::Rm(m.to_string())],
            Text => return self.go(m, Machine::Text),
            TexMath => {
                // mhchem writes the text before this after it. Here it is written first.
                let mut nodes = if machine == Machine::Text { self.act(machine, buffer, Output(0), matched) } else { vec![] };
                nodes.extend(self.go(m, Machine::TexMath));
                return nodes;
            }
            TexMathTight => return self.go(m, Machine::TexMathTight),
            Bond(kind) => return vec![Node::Bond(kind.unwrap_or(m).to_string())],
            Color0Output => {}
            Ce => return self.go(m, Machine::Ce),
            Pu => return self.go(m, Machine::Pu),
            Half => return half(m),
            NineNine => return self.go(m, Machine::NineNine),
            OAfterD => {
                let nodes = if regex!(r"^[1-9][0-9]*$").is_match(&buffer.d) {
                    // a number after a charge is a superscript before the next element
                    let d = std::mem::take(&mut buffer.d);
                    let mut written = self.output(buffer, 0);
                    written.push(Node::Insert("tinySkip"));
                    buffer.b = d;
                    written
                } else {
                    self.output(buffer, 0)
                };
                buffer.o.push_str(m);
                return nodes;
            }
            DEqKv => {
                buffer.d = m.to_string();
                buffer.d_type = "kv";
            }
            ChargeOrBond => {
                if buffer.begins_with_bond {
                    let mut nodes = self.output(buffer, 0);
                    nodes.push(Node::Bond("-".into()));
                    return nodes;
                }
                buffer.d = m.to_string();
            }
            MinusAfterOD(is_after_d) => return self.minus_after_o_or_d(buffer, m, is_after_d),
            AToO => buffer.o = std::mem::take(&mut buffer.a),
            Sb(value) => buffer.sb = value,
            BeginsWithBond(value) => buffer.begins_with_bond = value,
            Parenthesis(change) => buffer.parenthesis_level += change,
            StateOfAggregation => return vec![Node::StateOfAggregation(self.go(m, Machine::O))],
            Comma => return vec![Node::Comma(m.trim_end().to_string())],
            Output(entity_follows) => {
                return match machine {
                    Machine::Ce => self.output(buffer, entity_follows),
                    Machine::Text if !buffer.text.is_empty() => {
                        let text = std::mem::take(&mut buffer.text);
                        *buffer = Buffer::default();
                        vec![Node::Text(text)]
                    }
                    Machine::TexMath | Machine::TexMathTight if !buffer.o.is_empty() => {
                        let tex = std::mem::take(&mut buffer.o);
                        *buffer = Buffer::default();
                        vec![Node::TexMath(tex)]
                    }
                    Machine::Pu => self.pu_output(buffer),
                    Machine::Pu2 => {
                        let unit = std::mem::take(&mut buffer.rm);
                        *buffer = Buffer::default();
                        match self.find(Pat::InBraces, &unit) {
                            Some((inside, len)) if len == unit.len() => self.go(inside.s(), Machine::Pu),
                            _ if unit.is_empty() => vec![],
                            _ => vec![Node::Unit(unit)],
                        }
                    }
                    Machine::PuNineNine => {
                        let digits = std::mem::take(&mut buffer.text);
                        if digits.is_empty() { vec![] } else { vec![Node::Tex(digits)] }
                    }
                    _ => vec![],
                };
            }
            OxidationOutput => return self.go(m, Machine::Oxidation),
            FracOutput | OversetOutput | UndersetOutput | UnderbraceOutput => {
                let (first, second) = matched.two();
                let (first, second) = (self.go(first, Machine::Ce), self.go(second, Machine::Ce));
                return vec![match act {
                    FracOutput => Node::FracCe(first, second),
                    OversetOutput => Node::Overset(first, second),
                    UndersetOutput => Node::Underset(first, second),
                    _ => Node::Underbrace(first, second),
                }];
            }
            ColorOutput => {
                let colored = match machine {
                    Machine::Pq | Machine::Bd => machine,
                    _ => Machine::Ce,
                };
                return vec![Node::Color(self.go(matched.two().1, colored))];
            }
            REq => buffer.r = m.to_string(),
            RdtEq => buffer.rdt = m.to_string(),
            RdEq => buffer.rd = m.to_string(),
            RqtEq => buffer.rqt = m.to_string(),
            RqEq => buffer.rq = m.to_string(),
            Operator(kind) => return vec![Node::Operator(kind.unwrap_or(m).to_string())],
            TightOperator => {
                buffer.o.push('{');
                buffer.o.push_str(m);
                buffer.o.push('}');
            }
            RomanNumeral => return vec![Node::Roman(buffer.o.clone())],
            RmEq => buffer.rm.push_str(m),
            PowerOfUnit => {
                buffer.rm.push_str("^{");
                buffer.rm.push_str(m);
                buffer.rm.push('}');
            }
            ENumber => return self.e_number(matched),
            NumberPower => {
                let group = |i: usize| match matched {
                    M::Groups(groups) => groups.get(i).map_or("", String::as_str),
                    _ => "",
                };
                let mut nodes = vec![Node::Tex(sign(group(0)).to_string())];
                nodes.extend(self.go(group(1), Machine::PuNineNine));
                nodes.push(Node::Tex(format!("^{{{}}}", group(2))));
                return nodes;
            }
        }
        return vec![];
    }

    /// The ce machine's 'output': write what the buffer holds, a formula or an arrow, and empty it.
    /// `entity_follows` is mhchem's option: 2 when what follows can have an amount, so `a` stays an amount.
    fn output(&self, buffer: &mut Buffer, entity_follows: u8) -> Vec<Node> {
        let mut nodes = Vec::new();
        if buffer.r.is_empty() {
            let b = buffer;
            let empty = b.a.is_empty() && b.b.is_empty() && b.p.is_empty() && b.o.is_empty() && b.q.is_empty() && b.d.is_empty();
            if !empty || entity_follows != 0 {
                if b.sb {
                    nodes.push(Node::Insert("entitySkip"));
                }
                if b.o.is_empty() && b.q.is_empty() && b.d.is_empty() && b.b.is_empty() && b.p.is_empty() && entity_follows != 2 {
                    b.o = std::mem::take(&mut b.a);
                } else if b.o.is_empty() && b.q.is_empty() && b.d.is_empty() && !(b.b.is_empty() && b.p.is_empty()) {
                    b.o = std::mem::take(&mut b.a);
                    b.d = std::mem::take(&mut b.b);
                    b.q = std::mem::take(&mut b.p);
                } else if !b.o.is_empty() && b.d_type == "kv" && self.find(Pat::DOxidation, &b.d).is_some() {
                    b.d_type = "oxidation";
                } else if !b.o.is_empty() && b.d_type == "kv" && b.q.is_empty() {
                    b.d_type = "";
                }
                let d_machine = if b.d_type == "oxidation" { Machine::Oxidation } else { Machine::Bd };
                nodes.push(Node::Chemfive {
                    a: self.go(&b.a, Machine::A),
                    b: self.go(&b.b, Machine::Bd),
                    p: self.go(&b.p, Machine::Pq),
                    o: self.go(&b.o, Machine::O),
                    q: self.go(&b.q, Machine::Pq),
                    d: self.go(&b.d, d_machine),
                    d_type: b.d_type,
                });
            }
            b.clear();
        } else {
            let text = |kind: &str, text: &str| match kind {
                "M" => self.go(text, Machine::TexMath),
                "T" => vec![Node::Text(text.to_string())],
                _ => self.go(text, Machine::Ce),
            };
            let rd = text(&buffer.rdt, &buffer.rd);
            let rq = text(&buffer.rqt, &buffer.rq);
            nodes.push(Node::Arrow { r: buffer.r.clone(), rd, rq });
            buffer.clear();
        }
        return nodes;
    }

    /// The pu machine's 'output': the units in the buffer (`d`), or a fraction of them (`d` and `q`, after `/` or `//`)
    fn pu_output(&self, buffer: &mut Buffer) -> Vec<Node> {
        let braced = |text: &str| match self.find(Pat::InBraces, text) {
            Some((inside, len)) if len == text.len() => inside.s().to_string(),
            _ => text.to_string(),
        };
        // mhchem writes °C as a degree superscript before C. Here it is the unit °C, as in siunitx.
        let degrees = |text: String| text.replace("^{o}C", "°C").replace("^oC", "°C").replace("^{o}F", "°F").replace("^oF", "°F");
        let d = degrees(braced(&buffer.d));
        let q = degrees(braced(&buffer.q));
        let over = std::mem::take(&mut buffer.o);
        *buffer = Buffer::default();
        let units = if q.is_empty() {
            self.go(&d, Machine::Pu2)
        } else {
            // mhchem reads `q` with the pu machine, which reads what is after its own `/` the same way, and so on: as
            // deep as there are slashes, and reading the rest again each time. The same is done here from the right,
            // one part at a time.
            let mut parts = vec![("", d.as_str())];
            parts.extend(split_at_slashes(if over == "//" { "//" } else { "/" }, &q));
            // What is on the right so far, as pieces in reverse order (so that nothing is copied for each part)
            let (mut slash, last) = parts.pop().unwrap_or(("", ""));
            let mut right = vec![self.go(last, Machine::Pu)];
            while let Some((before, part)) = parts.pop() {
                let left = self.go(part, Machine::Pu);
                if slash == "//" {
                    let denominator = right.into_iter().rev().flatten().collect();
                    right = vec![vec![Node::FracCe(left, denominator)]];
                } else {
                    right.push(vec![Node::Tex("/".into())]);
                    right.push(left);
                }
                slash = before;
            }
            right.into_iter().rev().flatten().collect()
        };
        return if units.is_empty() { units } else { vec![Node::Units(units)] };
    }

    /// The pu machine's 'enumber': a number with a sign, an uncertainty in parentheses, and an exponent (`1.2e3` is
    /// 1.2⋅10³ and `1.2x10^3` is 1.2×10³)
    fn e_number(&self, matched: &M) -> Vec<Node> {
        let group = |i: usize| match matched {
            M::Groups(groups) => groups.get(i).map_or("", String::as_str),
            _ => "",
        };
        let mut nodes = vec![Node::Tex(sign(group(0)).to_string())];
        if !group(1).is_empty() {
            nodes.extend(self.go(group(1), Machine::PuNineNine));
            nodes.push(Node::Tex(group(2).to_string()));
            if group(3) == "e" || group(4) == "*" {
                nodes.push(Node::Insert("cdot"));
            } else if !group(3).is_empty() || !group(4).is_empty() {
                nodes.push(Node::Insert("times"));
            }
        }
        if !group(5).is_empty() {
            nodes.push(Node::Tex(format!("10^{{{}}}", group(5))));
        }
        return nodes;
    }

    /// The ce machine's '- after o/d': a `-` after an element or a superscript is a hyphen (`\ce{sp-hybrid}`), a minus
    /// in the charge (`\ce{CO3^2-}`), or a bond
    fn minus_after_o_or_d(&self, buffer: &mut Buffer, m: &str, is_after_d: bool) -> Vec<Node> {
        let o = buffer.o.as_str();
        let orbital = orbital_len(o);
        let one_latin = one_lowercase_latin_letter(o);
        let hyphen_follows = m == "-" &&
            (orbital == Some(o.len()) || one_lowercase_greek_letter(o) || one_latin || dollar_lowercase_latin_letter(o));
        if hyphen_follows && buffer.a.is_empty() && buffer.b.is_empty() && buffer.p.is_empty() && buffer.d.is_empty() &&
            buffer.q.is_empty() && orbital.is_none() && one_latin {
            buffer.o = format!("${}$", buffer.o);
        }
        let mut nodes;
        if hyphen_follows {
            nodes = self.output(buffer, 0);
            nodes.push(Node::Insert("hyphen"));
        } else if is_after_d && !buffer.d.is_empty() && buffer.d.bytes().all(|b| b.is_ascii_digit()) {
            buffer.d.push_str(m);
            nodes = self.output(buffer, 0);
        } else {
            nodes = self.output(buffer, 0);
            nodes.push(Node::Bond("-".into()));
        }
        return nodes;
    }

    /// What `pattern` matches at the start of `s`, and its length
    fn find(&self, pattern: Pat, s: &str) -> Option<(M, usize)> {
        use Mark::{BeforeBrace, CommandBrace, Lit, LowercaseInParens};
        let first = s.chars().next();
        let after_first = first.map_or("", |c| &s[c.len_utf8()..]);
        return match pattern {
            Pat::Empty => if s.is_empty() { whole("") } else { None },
            Pat::Else | Pat::Else2 => first.map(|c| (M::One(c.to_string()), c.len_utf8())),
            Pat::Space => first.filter(|c| c.is_whitespace()).map(|c| (M::One(c.to_string()), c.len_utf8())),
            Pat::SpaceA => {
                let next = after_first.chars().next();
                if first.is_some_and(char::is_whitespace) && next.is_some_and(|n| n.is_ascii_uppercase() || n == '\\' || n == '$') {
                    whole(&s[..s.len() - after_first.len()])
                } else {
                    None
                }
            }
            Pat::LowerAz => if first.is_some_and(|c| c.is_ascii_lowercase()) { whole(&s[..1]) } else { None },
            Pat::X => if s.starts_with('x') { whole("x") } else { None },
            Pat::XEnd => if s == "x" { whole(s) } else { None },
            Pat::IEnd => if s == "i" { whole(s) } else { None },
            Pat::Letters => match letters_len(s) {
                0 => None,
                n => whole(&s[..n]),
            },
            Pat::Greek => greek_command_len(s).and_then(|n| whole(&s[..n])),
            Pat::Digits => first_match(regex!(r"^[0-9]+"), s),
            Pat::Number => first_match(regex!(r"^[+\-]?(?:[0-9]+(?:[,.][0-9]+)?|[0-9]*(?:\.[0-9]+))"), s),
            Pat::NumberNoMissing0 => first_match(regex!(r"^[+\-]?[0-9]+(?:[.,][0-9]+)?"), s),
            Pat::StateOfAggregation => {
                // (aq), (aq,$\infty$), (aq, sat), at the end of a phrase; or a crystal system, ($o$) (\ca$c$)
                let found = self.groups(s, Lit(""), LowercaseInParens, Some(Lit(")")), None, None, false);
                match found {
                    Some((m, len)) if s[len..].chars().next().is_none_or(|c| c.is_whitespace() || ",;)]}".contains(c)) => Some((m, len)),
                    _ => first_match(regex!(r"^(?:\((?:\\ca\s?)?\$[amothc]\$\))"), s),
                }
            }
            Pat::SubStateOfAggregation => group_match(regex!(r"^_\{(\([a-z]{1,3}\))\}"), s),
            Pat::Open => first_match(regex!(r"^(?:\\\{|\[|\()"), s),
            Pat::Close => first_match(regex!(r"^(?:\)|\]|\\\})"), s),
            Pat::CommaSpace => first_match(regex!(r"^[,;]\s*"), s),
            Pat::Comma => first_match(regex!(r"^[,;]"), s),
            Pat::Dot => if s.starts_with('.') { whole(".") } else { None },
            Pat::AdditionDot => group_match(regex!(r"^([.⋅·•*])\s*"), s),
            Pat::Ellipsis => if s.starts_with("...") && !s[3..].starts_with('.') { whole("...") } else { None },
            Pat::SupGroup => self.groups(s, Lit("^{"), Lit(""), None, Some(Lit("}")), None, false),
            Pat::SupDollars => self.groups(s, Lit("^"), Lit("$"), Some(Lit("$")), None, None, false),
            Pat::SupA => group_match(regex!(r"^\^([0-9]+|[^\\_])"), s),
            Pat::SupCommand2 => self.groups(s, Lit("^"), CommandBrace, Some(Lit("}")), None, Some((Lit(""), Lit("{"), Some(Lit("}")), None)), true),
            Pat::SupCommand1 => self.groups(s, Lit("^"), CommandBrace, Some(Lit("}")), None, None, false),
            Pat::SupCommand => group_match(regex!(r"^\^(\\[a-zA-Z]+)\s*"), s),
            Pat::Prime => if s.starts_with('\'') { whole("'") } else { None },
            Pat::SubGroup => self.groups(s, Lit("_{"), Lit(""), None, Some(Lit("}")), None, false),
            Pat::SubDollars => self.groups(s, Lit("_"), Lit("$"), Some(Lit("$")), None, None, false),
            Pat::Sub9 => group_match(regex!(r"^_([+\-]?[0-9]+|[^\\])"), s),
            Pat::SubCommand2 => self.groups(s, Lit("_"), CommandBrace, Some(Lit("}")), None, Some((Lit(""), Lit("{"), Some(Lit("}")), None)), true),
            Pat::SubCommand1 => self.groups(s, Lit("_"), CommandBrace, Some(Lit("}")), None, None, false),
            Pat::SubCommand => group_match(regex!(r"^_(\\[a-zA-Z]+)\s*"), s),
            Pat::EmptyScript => {
                if s.starts_with("^_") || s.starts_with("_^") {
                    whole(&s[..1])
                } else if s == "^" || s == "_" {
                    whole(s)
                } else {
                    None
                }
            }
            Pat::EmptyGroupSup => if s.starts_with("{}^") { whole("{}") } else { None },
            Pat::EmptyGroup => if s.starts_with("{}") { whole("{}") } else { None },
            Pat::Braces => self.groups(s, Lit(""), Lit("{"), Some(Lit("}")), None, None, false),
            Pat::InBraces => self.groups(s, Lit("{"), Lit(""), None, Some(Lit("}")), None, false),
            Pat::Dollars => self.groups(s, Lit(""), Lit("$"), Some(Lit("$")), None, None, false),
            Pat::InDollars => self
                .groups(s, Lit("${"), Lit(""), None, Some(Lit("}$")), None, false)
                .or_else(|| self.groups(s, Lit("$"), Lit(""), None, Some(Lit("$")), None, false)),
            Pat::BondChar => first_match(regex!(r"^[=<>]"), s),
            Pat::Hash => first_match(regex!(r"^[#≡]"), s),
            Pat::Plus => if s.starts_with('+') { whole("+") } else { None },
            Pat::MinusEnd => {
                // -space -, -; -] -/ -$ -state-of-aggregation
                if s.starts_with('-') &&
                    (after_first.chars().next().is_none_or(|c| c.is_whitespace() || "_},;]/".contains(c)) ||
                        regex!(r"^\([a-z]+\)").is_match(after_first)) {
                    whole("-")
                } else {
                    None
                }
            }
            Pat::MinusDigit => if s.starts_with('-') && after_first.starts_with(|c: char| c.is_ascii_digit()) { whole("-") } else { None },
            Pat::MinusOrbital => {
                let ends = |rest: &str| rest.chars().next().is_none_or(|c| c.is_whitespace() || ",;)]}".contains(c));
                if s.starts_with('-') &&
                    ((after_first.starts_with(['s', 'p', 'd']) && ends(&after_first[1..])) ||
                        (after_first.starts_with("sp") && ends(&after_first[2..]))) {
                    whole("-")
                } else {
                    None
                }
            }
            Pat::Minus => if s.starts_with('-') { whole("-") } else { None },
            Pat::PmOperator => first_match(regex!(r"^(?:\\pm|\$\\pm\$|\+-|\+/-)"), s),
            Pat::Operator => {
                if s.starts_with('+') {
                    return whole("+");
                }
                // before a space, the end, or a number
                let follows = |rest: &str| {
                    rest.is_empty() || rest.starts_with(char::is_whitespace) ||
                        rest.strip_prefix('-').unwrap_or(rest).starts_with(|c: char| c.is_ascii_digit())
                };
                ["-", "=", "<", ">", "<<", ">>", "\\approx", "$\\approx$"]
                    .iter()
                    .find(|op| s.starts_with(**op) && follows(&s[op.len()..]))
                    .and_then(|op| whole(op))
            }
            Pat::ArrowUpDown => {
                let ends = |rest: &str| rest.chars().next().is_none_or(|c| c.is_whitespace() || ",;)]}".contains(c));
                ["v", "(v)", "^", "(^)"].iter().find(|a| s.starts_with(**a) && ends(&s[a.len()..])).and_then(|a| whole(a))
            }
            Pat::BondCommand => self.groups(s, Lit("\\bond{"), Lit(""), None, Some(Lit("}")), None, false),
            Pat::Arrow => first_match(regex!(r"^(?:<->|<-->|->|<-|<=>>|<<=>|<=>|[→⟶⇌])"), s),
            Pat::Cmt => if s.starts_with(['C', 'M', 'T']) && after_first.starts_with('[') { whole(&s[..1]) } else { None },
            Pat::Brackets => self.groups(s, Lit("["), Lit(""), None, Some(Lit("]")), None, false),
            Pat::Escape => group_match(regex!(r"^(&|\\\\|\\hline)\s*"), s),
            Pat::Space2 => first_match(regex!(r"^(?:\\[, ;:])"), s),
            Pat::Command2 => self.groups(s, Lit(""), CommandBrace, Some(Lit("}")), None, Some((Lit(""), Lit("{"), Some(Lit("}")), None)), true),
            Pat::Command1 => self.groups(s, Lit(""), CommandBrace, Some(Lit("}")), None, None, false),
            Pat::Ca => {
                let rest = s.strip_prefix("\\ca")?;
                let space = rest.len() - rest.trim_start().len();
                if space > 0 {
                    whole(&s[..3 + space])
                } else if rest.starts_with(|c: char| c.is_ascii_alphabetic()) {
                    None
                } else {
                    whole("\\ca")
                }
            }
            Pat::Command => first_match(regex!(r"^(?:\\[a-zA-Z]+\s*|\\[_&{}%])"), s),
            Pat::Orbital => orbital_len(s).and_then(|n| whole(&s[..n])),
            Pat::Others => first_match(regex!(r"^[/~|]"), s),
            Pat::FracCommand => self.command_with_two(s, "\\frac{", "}"),
            Pat::OversetCommand => self.command_with_two(s, "\\overset{", "}"),
            Pat::UndersetCommand => self.command_with_two(s, "\\underset{", "}"),
            Pat::UnderbraceCommand => self.command_with_two(s, "\\underbrace{", "}_"),
            Pat::ColorCommand => self.groups(s, Lit("\\color{"), Lit(""), None, Some(Lit("}")), None, false),
            Pat::ColorCommand2 => self.command_with_two(s, "\\color{", "}").or_else(|| {
                self.groups(s, Lit("\\color"), Lit("\\"), None, Some(BeforeBrace), Some((Lit("{"), Lit(""), None, Some(Lit("}")))), false)
            }),
            Pat::CeCommand => self.groups(s, Lit("\\ce{"), Lit(""), None, Some(Lit("}")), None, false),
            Pat::PuCommand => self.groups(s, Lit("\\pu{"), Lit(""), None, Some(Lit("}")), None, false),
            Pat::Oxidation => first_match(regex!(r"^(?:[+-][IVX]+|(?:\\pm|\$\\pm\$|\+-|\+/-)\s*0)$"), s),
            Pat::DOxidation => first_match(regex!(r"^(?:[+-]?[IVX]+|(?:\\pm|\$\\pm\$|\+-|\+/-)\s*0)$"), s),
            Pat::Half => first_match(regex!(r"^[+\-]?(?:[0-9]+|\$[a-z]\$|[a-z])/[0-9]+(?:\$[a-z]\$|[a-z])?$"), s),
            Pat::Amount => self.amount(s),
            Pat::KvLetters => {
                if first.is_some_and(|c| c.is_ascii_uppercase()) {
                    let lower = after_first.bytes().take(2).take_while(u8::is_ascii_lowercase).count();
                    if s[1 + lower..].starts_with(',') {
                        return whole(&s[..1 + lower]);
                    }
                }
                if s.starts_with("i,") { whole("i") } else { None }
            }
            Pat::Formula => {
                if regex!(r"^\([a-z]+\)$").is_match(s) {
                    return None; // a state of aggregation is not a formula
                }
                first_match(regex!(r"^(?:[a-z]|(?:[0-9 +\-,.()]+[a-z])+[0-9 +\-,.()]*|(?:[a-z][0-9 +\-,.()]+)+[a-z]?)$"), s)
            }
            Pat::SpaceEnd => if s.chars().count() == 1 && first.is_some_and(char::is_whitespace) { whole(s) } else { None },
            Pat::NumberPower => groups_match(
                regex!(r"^(\+\-|\+/\-|\+|\-|\\pm\s?)?([0-9]+(?:[,.][0-9]+)?|[0-9]*(?:\.[0-9]+)?)\^([+\-]?[0-9]+|\{[+\-]?[0-9]+\})"),
                s,
            ),
            Pat::ENumber => groups_match(
                regex!(r"^(\+\-|\+/\-|\+|\-|\\pm\s?)?([0-9]+(?:[,.][0-9]+)?|[0-9]*(?:\.[0-9]+))?(\((?:[0-9]+(?:[,.][0-9]+)?|[0-9]*(?:\.[0-9]+))\))?(?:(?:([eE])|\s*(\*|x|\\times|×)\s*10\^)([+\-]?[0-9]+|\{[+\-]?[0-9]+\}))?"),
                s,
            ),
            Pat::DoubleSlash => group_match(regex!(r"^\s*(//)\s*"), s),
            Pat::Slash => group_match(regex!(r"^\s*(/)\s*"), s),
            Pat::StarDot => first_match(regex!(r"^\s*[*.]\s*"), s),
            Pat::SupNumber => group_match(regex!(r"^\^(-?\d+)"), s),
            Pat::UprightEntities => ["pH", "pOH", "pC", "pK", "iPr", "iBu"]
                .iter()
                .find(|e| s.starts_with(**e) && !s[e.len()..].starts_with(|c: char| c.is_ascii_alphabetic()))
                .and_then(|e| whole(e)),
        };
    }

    /// `\frac{…}{…}` and the other commands with two arguments. `end` ends the first.
    fn command_with_two(&self, s: &str, start: &'static str, end: &'static str) -> Option<(M, usize)> {
        use Mark::Lit;
        return self.groups(s, Lit(start), Lit(""), None, Some(Lit(end)), Some((Lit("{"), Lit(""), None, Some(Lit("}")))), false);
    }

    /// The pattern 'amount': 2, 0.5, 1/2, -2, n/2, +, and `$…$` that looks like one
    fn amount(&self, s: &str) -> Option<(M, usize)> {
        let upper_follows = |rest: &str| rest.trim_start().starts_with(|c: char| c.is_ascii_uppercase());
        let number = regex!(r"^(?:\([+\-]?[0-9]+/[0-9]+\)|[+\-]?(?:[0-9]+|\$[a-z]\$|[a-z])/[0-9]+|[+\-]?[0-9]+[.,][0-9]+|[+\-]?\.[0-9]+|[+\-]?[0-9]+)");
        if let Some(found) = number.find(s) {
            let mut len = found.end();
            let rest = &s[len..];
            if rest.starts_with(|c: char| c.is_ascii_lowercase()) && upper_follows(&rest[1..]) {
                len += 1;
            }
            return whole(&s[..len]);
        }
        let sign = usize::from(s.starts_with(['+', '-']));
        if s[sign..].starts_with(|c: char| c.is_ascii_lowercase()) && upper_follows(&s[sign + 1..]) {
            return whole(&s[..sign + 1]);
        }
        if s.starts_with('+') && !s[1..].starts_with(char::is_whitespace) {
            return whole("+");
        }
        let (dollars, _) = self.groups(s, Mark::Lit(""), Mark::Lit("$"), Some(Mark::Lit("$")), None, None, false)?;
        let dollars = dollars.s();
        if regex!(r"^\$(?:\(?[+\-]?(?:[0-9]*[a-z]?[+\-])?[0-9]*[a-z](?:[+\-][0-9]*[a-z]?)?\)?|\+|-)\$$").is_match(dollars) {
            return whole(dollars);
        }
        return None;
    }

    /// mhchem's findObserveGroups: what is between a start and an end, with balanced braces. `begin_excluded` and
    /// `begin_included` are the start, and `end_included` or `end_excluded` the end; the "included" ones are in what is
    /// given back. `second` is a second group like it, right after; with `combine` the two are one string.
    #[allow(clippy::too_many_arguments)]
    fn groups(
        &self,
        s: &str,
        begin_excluded: Mark,
        begin_included: Mark,
        end_included: Option<Mark>,
        end_excluded: Option<Mark>,
        second: Option<(Mark, Mark, Option<Mark>, Option<Mark>)>,
        combine: bool,
    ) -> Option<(M, usize)> {
        let skipped = begin_excluded.starts(s)?;
        let s = &s[skipped..];
        let start = begin_included.starts(s)?;
        let end = end_included.or(end_excluded)?;
        let (end_begin, end_end) = self.find_end(s, start, end)?;
        let first = &s[..if end_included.is_some() { end_end } else { end_begin }];
        let Some((begin_excluded, begin_included, end_included, end_excluded)) = second else {
            return Some((M::One(first.to_string()), skipped + end_end));
        };
        let (two, len) = self.groups(&s[end_end..], begin_excluded, begin_included, end_included, end_excluded, None, false)?;
        let matched = if combine { M::One(format!("{first}{}", two.s())) } else { M::Two(first.to_string(), two.s().to_string()) };
        return Some((matched, skipped + end_end + len));
    }

    /// Where `end` is in `s`, from `at`, outside braces: its start and its end
    fn find_end(&self, s: &str, mut at: usize, end: Mark) -> Option<(usize, usize)> {
        if let Mark::Lit(mark) = end &&
           let Some(last) = self.last_end_mark(s, mark) &&
           last.is_none_or(|last| s.as_ptr() as usize + at > last) {
            return None;
        }
        let mut braces = 0;
        while let Some(ch) = s[at..].chars().next() {
            if !self.limit.spend_steps(1) {
                return None;
            }
            if braces == 0 && let Some(len) = end.starts(&s[at..]) {
                return Some((at, at + len));
            }
            if ch == '{' {
                braces += 1;
            } else if ch == '}' {
                if braces == 0 {
                    return None; // mhchem: "Extra close brace or missing open brace"
                }
                braces -= 1;
            }
            at += ch.len_utf8();
        }
        return None;
    }

    /// Where the last `mark` is in the text that `go` is reading, when `s` is the end of that text. The places that are
    /// asked about only move forward, so the answer for the first one holds for those after it.
    fn last_end_mark(&self, s: &str, mark: &'static str) -> Option<Option<usize>> {
        let mut ends = self.ends.borrow_mut();
        let (end, marks) = ends.last_mut()?;
        if mark.is_empty() || *end != s.as_ptr() as usize + s.len() {
            return None;
        }
        if let Some((_, last)) = marks.iter().find(|(m, _)| *m == mark) {
            return Some(*last);
        }
        let last = s.rfind(mark).map(|i| s.as_ptr() as usize + i);
        marks.push((mark, last));
        return Some(last);
    }

    // ---------- Math from the nodes

    /// The math of `nodes`, as the items of a row
    fn build(&self, nodes: &[Node]) -> Vec<Expr> {
        let mut items = Vec::new();
        let mut tex = String::new();
        for node in nodes {
            match node {
                Node::Tex(text) => tex.push_str(text),
                Node::TexMath(text) => {
                    tex.push_str(text);
                    tex.push(' ');
                }
                Node::Insert("commaDecimal") => tex.push(','), // `0,5` is one number
                Node::Insert("tinySkip" | "entitySkip" | "pu-space-1" | "pu-space-2") | Node::Escape => {}
                _ => {
                    self.flush(&mut tex, &mut items);
                    self.build_node(node, &mut items);
                }
            }
        }
        self.flush(&mut tex, &mut items);
        return items;
    }

    /// The math of `nodes`, as one item, or `None` for nothing
    fn build_one(&self, nodes: &[Node]) -> Option<Expr> {
        let items = self.build(nodes);
        return if items.is_empty() { None } else { Some(row(items)) };
    }

    /// Read the TeX in `tex`, then empty it
    fn flush(&self, tex: &mut String, items: &mut Vec<Expr>) {
        if !tex.trim().is_empty() {
            push_items(items, self.tex(tex));
        }
        tex.clear();
    }

    /// TeX, read by the LaTeX grammar
    fn tex(&self, tex: &str) -> Expr {
        return nested_math(self.limit, tex);
    }

    /// Add the math of `node` to `items`
    fn build_node(&self, node: &Node, items: &mut Vec<Expr>) {
        match node {
            Node::Chemfive { a, b, p, o, q, d, d_type } => {
                items.extend(self.build(a));
                let (q, d) = (self.build_one(q), self.build_one(d));
                // mhchem puts the scripts after an element on one phantom for "kv", and otherwise each on its own
                let post = match *d_type {
                    "kv" => vec![(q, d)],
                    "oxidation" => vec![(None, d), (q, None)],
                    _ => vec![(q, None), (None, d)],
                };
                let post = post.into_iter().filter(|(sub, sup)| sub.is_some() || sup.is_some()).collect();
                self.formula(self.build(o), (self.build_one(p), self.build_one(b)), post, items);
            }
            Node::Rm(text) => items.extend(self.upright(text)),
            Node::Text(text) => {
                if text.contains(['^', '_']) {
                    // mhchem: simple math in text is upright math
                    push_items(items, self.tex(&format!("\\mathrm{{{}}}", text.replace(' ', "~"))));
                } else if !text.is_empty() {
                    items.push(Expr::Text(text.clone()));
                }
            }
            Node::Roman(text) if !text.contains('\\') => items.push(Expr::Identifier(text.clone())), // multi-letter, so upright
            Node::Roman(text) => push_items(items, self.tex(&format!("\\mathrm{{{text}}}"))),
            Node::StateOfAggregation(nodes) | Node::Color(nodes) => items.extend(self.build(nodes)),
            Node::Bond(kind) => {
                let tex = match kind.as_str() {
                    "-" | "1" => "-",
                    "=" | "2" => "=",
                    "#" | "3" => "\\equiv",
                    "~" | "~-" | "~=" | "~--" | "-~-" => "\\sim",
                    "..." | "...." => "\\cdots",
                    "->" => "\\rightarrow",
                    "<-" => "\\leftarrow",
                    other => other,
                };
                push_items(items, self.tex(tex));
            }
            Node::Frac(numerator, denominator) => items.push(Expr::Frac(bx(self.tex(numerator)), bx(self.tex(denominator)))),
            Node::FracCe(numerator, denominator) => items.push(Expr::Frac(bx(self.group(numerator)), bx(self.group(denominator)))),
            Node::Overset(over, base) => items.push(Expr::Over(bx(self.group(base)), bx(self.group(over)))),
            Node::Underset(under, base) => items.push(Expr::Under(bx(self.group(base)), bx(self.group(under)))),
            Node::Underbrace(base, under) => {
                let braced = Expr::Under(bx(self.group(base)), bx(Expr::Operator("\u{23DF}".into())));
                items.push(Expr::Under(bx(braced), bx(self.group(under))));
            }
            Node::Arrow { r, rd, rq } => {
                let arrow = Expr::Operator(arrow(r).into());
                items.push(match (self.build_one(rd), self.build_one(rq)) {
                    (None, None) => arrow,
                    (Some(over), None) => Expr::Over(bx(arrow), bx(over)),
                    (None, Some(under)) => Expr::Under(bx(arrow), bx(under)),
                    (Some(over), Some(under)) => Expr::UnderOver(bx(arrow), bx(under), bx(over)),
                });
            }
            Node::Operator(kind) => {
                let tex = match kind.as_str() {
                    "<<" => "\\ll",
                    ">>" => "\\gg",
                    "$\\approx$" => "\\approx",
                    "v" | "(v)" => "\\downarrow",
                    "^" | "(^)" => "\\uparrow",
                    other => other,
                };
                push_items(items, self.tex(tex));
            }
            Node::Insert(kind) => {
                let tex = match *kind {
                    "hyphen" => {
                        items.push(Expr::Text("-".into()));
                        return;
                    }
                    "ellipsis" => "\\ldots",
                    "addition compound" => "\\cdot",
                    "electron dot" => "\\bullet",
                    "KV x" => "\\times",
                    "prime" => "\\prime",
                    "circa" => "\\sim",
                    "cdot" | "tight cdot" => "\\cdot",
                    "times" => "\\times",
                    _ => return,
                };
                push_items(items, self.tex(tex));
            }
            Node::Comma(text) => items.push(Expr::Operator(text.clone())),
            Node::Units(nodes) => {
                if self.in_units.get() {
                    items.extend(self.build(nodes));
                } else {
                    self.in_units.set(true);
                    let units = self.build(nodes);
                    self.in_units.set(false);
                    match units.as_slice() {
                        [] => {}
                        [Expr::Operator(percent)] if percent == "%" => items.extend(units), // not a unit, as in siunitx
                        _ => items.push(Expr::Intent { intent: ":unit".into(), body: bx(row(units)) }),
                    }
                }
            }
            Node::Unit(text) => self.unit(text, items),
            Node::Tex(_) | Node::TexMath(_) | Node::Escape => {}
        }
    }

    /// The math of `nodes`, as one item; an empty row for nothing
    fn group(&self, nodes: &[Node]) -> Expr {
        return self.build_one(nodes).unwrap_or(Expr::Row(vec![]));
    }

    /// Add a formula to `items`: the elements, with the scripts before them (`pre`, below and above) on the first and
    /// those after them (`post`, pairs of below and above) on the last. The scripts are in an `mmultiscripts`, in
    /// mhchem's pairs, which is what MathCAT makes from MathJax's MathML for mhchem. Its chemistry speech is made for
    /// that: it reads an `msubsup` as a power, and `[…]^{2+}` with an `msup` as a concentration.
    fn formula(&self, mut base: Vec<Expr>, pre: (Option<Expr>, Option<Expr>), post: Vec<(Option<Expr>, Option<Expr>)>, items: &mut Vec<Expr>) {
        let pre = if pre.0.is_some() || pre.1.is_some() { vec![pre] } else { vec![] };
        if pre.is_empty() && post.is_empty() {
            items.extend(base);
            return;
        }
        if base.is_empty() {
            base.push(Expr::Row(vec![]));
        }
        if base.len() == 1 {
            let only = base.pop().unwrap_or(Expr::Row(vec![]));
            items.push(Expr::AllScripts { base: bx(only), post, pre });
            return;
        }
        let last = base.pop().unwrap_or(Expr::Row(vec![]));
        let first = base.remove(0);
        items.push(if pre.is_empty() { first } else { Expr::AllScripts { base: bx(first), post: vec![], pre } });
        items.extend(base);
        items.push(if post.is_empty() { last } else { Expr::AllScripts { base: bx(last), post, pre: vec![] } });
    }

    /// Add a unit of `\pu` to `items`: an upright `mi` (`kJ`), with a power when it has one (`mol^{-1}`). A unit can
    /// be more than one of those (`m^{2}s`). `\mu` is µ and `\Omega` is Ω, as in siunitx's units.
    fn unit(&self, text: &str, items: &mut Vec<Expr>) {
        let text = regex!(r"\\mu\s*").replace_all(text, "µ");
        let text = regex!(r"\\(?:Omega|ohm)\s*").replace_all(&text, "Ω");
        let text = text.replace(['{', '}'], "").replace("\\%", "%");
        if text == "%" {
            items.push(Expr::Operator(text));
            return;
        }
        for parts in regex!(r"([^^]+)(?:\^(-?[0-9]+|\{[^}]*\}))?").captures_iter(&text) {
            let symbol = parts[1].trim();
            if symbol.is_empty() {
                continue;
            }
            let base = if symbol.contains('\\') {
                self.tex(&format!("\\mathrm{{{symbol}}}"))
            } else {
                Expr::StyledIdent { text: symbol.to_string(), mathvariant: "normal".into() }
            };
            items.push(match parts.get(2) {
                Some(power) => Expr::Sup(bx(base), bx(self.tex(power.as_str()))),
                None => base,
            });
        }
    }

    /// Upright letters: element symbols, one `mi` for each (`NaCl` is Na and Cl), or other letters in one `mi`
    fn upright(&self, text: &str) -> Vec<Expr> {
        let upright = |text: &str| Expr::StyledIdent { text: text.to_string(), mathvariant: "normal".into() };
        if regex!(r"^(?:[A-Z][a-z]*)+$").is_match(text) {
            let mut symbols = Vec::new();
            let mut start = 0;
            for (i, ch) in text.char_indices().skip(1) {
                if ch.is_ascii_uppercase() {
                    symbols.push(upright(&text[start..i]));
                    start = i;
                }
            }
            symbols.push(upright(&text[start..]));
            return symbols;
        }
        if text.contains('\\') {
            let mut items = Vec::new();
            push_items(&mut items, self.tex(&format!("\\mathrm{{{text}}}")));
            return items;
        }
        return vec![upright(text)];
    }
}

/// A start or an end for [`Reader::groups`]
#[derive(Clone, Copy)]
enum Mark {
    /// This text
    Lit(&'static str),
    /// A command and `{`: `\\[a-zA-Z]+\{`
    CommandBrace,
    /// `(` and one to three lowercase letters, before `)` or `,`
    LowercaseInParens,
    /// Nothing, before `{`
    BeforeBrace,
}

impl Mark {
    /// The length of what this matches at the start of `s`
    fn starts(self, s: &str) -> Option<usize> {
        return match self {
            Mark::Lit(text) => if s.starts_with(text) { Some(text.len()) } else { None },
            Mark::CommandBrace => {
                let name = s.strip_prefix('\\')?.bytes().take_while(u8::is_ascii_alphabetic).count();
                if name > 0 && s[1 + name..].starts_with('{') { Some(name + 2) } else { None }
            }
            Mark::LowercaseInParens => {
                let letters = s.strip_prefix('(')?.bytes().take_while(u8::is_ascii_lowercase).count();
                if (1..=3).contains(&letters) && s[1 + letters..].starts_with([')', ',']) { Some(1 + letters) } else { None }
            }
            Mark::BeforeBrace => if s.starts_with('{') { Some(0) } else { None },
        };
    }
}

/// A match of all of `text`
fn whole(text: &str) -> Option<(M, usize)> {
    return Some((M::One(text.to_string()), text.len()));
}

/// What `re` (which starts with `^`) matches
fn first_match(re: &regex::Regex, s: &str) -> Option<(M, usize)> {
    return re.find(s).and_then(|found| whole(found.as_str()));
}

/// What the group of `re` (which starts with `^`) matches, or all of the match when that is empty. The length is that
/// of the match.
fn group_match(re: &regex::Regex, s: &str) -> Option<(M, usize)> {
    let captures = re.captures(s)?;
    let all = captures.get(0)?.as_str();
    let group = captures.get(1).map_or("", |g| g.as_str());
    return Some((M::One(if group.is_empty() { all } else { group }.to_string()), all.len()));
}

/// The groups of what `re` (which starts with `^`) matches, if it matches something
fn groups_match(re: &regex::Regex, s: &str) -> Option<(M, usize)> {
    let captures = re.captures(s)?;
    let all = captures.get(0)?.as_str();
    if all.is_empty() {
        return None;
    }
    let groups = captures.iter().skip(1).map(|g| g.map_or("", |g| g.as_str()).to_string()).collect();
    return Some((M::Groups(groups), all.len()));
}

/// The units of `\pu` after the first slash (`q`, after `first`), split at the next ones: each part with the slash
/// (`/` or `//`) before it. Slashes in braces don't count.
fn split_at_slashes<'a>(first: &'static str, q: &'a str) -> Vec<(&'static str, &'a str)> {
    let mut parts = Vec::new();
    let mut slash = first;
    let mut start = 0;
    let mut depth = 0;
    let mut at = 0;
    while let Some(ch) = q[at..].chars().next() {
        match ch {
            '{' => depth += 1,
            '}' => depth -= 1,
            '/' if depth == 0 => {
                parts.push((slash, &q[start..at]));
                slash = if q[at + 1..].starts_with('/') { "//" } else { "/" };
                at += slash.len();
                start = at;
                continue;
            }
            _ => {}
        }
        at += ch.len_utf8();
    }
    parts.push((slash, &q[start..]));
    return parts;
}

/// The TeX of the sign of a number in `\pu`
fn sign(sign: &str) -> &str {
    return match sign {
        "+-" | "+/-" => "\\pm ",
        other => other,
    };
}

/// The Greek letter names that mhchem knows
const GREEK: [&str; 35] = [
    "alpha", "beta", "gamma", "delta", "epsilon", "zeta", "eta", "theta", "iota", "kappa", "lambda", "mu", "nu", "xi",
    "omicron", "pi", "rho", "sigma", "tau", "upsilon", "phi", "chi", "psi", "omega", "Gamma", "Delta", "Theta", "Lambda",
    "Xi", "Pi", "Sigma", "Upsilon", "Phi", "Psi", "Omega",
];

/// The length of a Greek letter command (`\alpha`) at the start of `s`, with the spaces or `{}` after it
fn greek_command_len(s: &str) -> Option<usize> {
    let name = s.strip_prefix('\\')?.bytes().take_while(u8::is_ascii_alphabetic).count();
    if !GREEK.contains(&&s[1..1 + name]) {
        return None;
    }
    let after = &s[1 + name..];
    let space = after.len() - after.trim_start().len();
    if space > 0 {
        return Some(1 + name + space);
    }
    return Some(1 + name + if after.starts_with("{}") { 2 } else { 0 });
}

/// The length of the pattern 'letters' at the start of `s`: Latin and Greek letters, `?`, `@`, and Greek letter
/// commands
fn letters_len(s: &str) -> usize {
    let mut len = 0;
    while let Some(ch) = s[len..].chars().next() {
        if ch.is_ascii_alphabetic() || ('\u{03B1}'..='\u{03C9}').contains(&ch) || ('\u{0391}'..='\u{03A9}').contains(&ch) || ch == '?' || ch == '@' {
            len += ch.len_utf8();
        } else if let Some(n) = greek_command_len(&s[len..]) {
            len += n;
        } else {
            break;
        }
    }
    return len;
}

/// The length of the pattern 'orbital' at the start of `s`: `2p`, `sp`, `3sp`, not before a letter
fn orbital_len(s: &str) -> Option<usize> {
    let digits = s.bytes().take_while(u8::is_ascii_digit).count();
    let rest = &s[digits..];
    let ends = |at: usize| !s[at..].starts_with(|c: char| c.is_ascii_alphabetic());
    if (1..=2).contains(&digits) && rest.starts_with(['s', 'p', 'd', 'f', 'g', 'h']) && ends(digits + 1) {
        return Some(digits + 1);
    }
    if digits <= 2 && rest.starts_with("sp") && ends(digits + 2) {
        return Some(digits + 2);
    }
    return None;
}

/// The pattern 'one lowercase latin letter $': a lowercase letter, maybe with one character after it that is not a
/// letter
fn one_lowercase_latin_letter(s: &str) -> bool {
    let mut chars = s.chars();
    return chars.next().is_some_and(|c| c.is_ascii_lowercase()) &&
        match (chars.next(), chars.next()) {
            (None, _) => true,
            (Some(c), None) => !c.is_ascii_alphabetic(),
            _ => false,
        };
}

/// The pattern '$one lowercase latin letter$ $'
fn dollar_lowercase_latin_letter(s: &str) -> bool {
    let chars: Vec<char> = s.chars().collect();
    return chars.len() == 4 && chars[0] == '$' && chars[1].is_ascii_lowercase() && !chars[2].is_ascii_alphabetic() && chars[3] == '$';
}

/// The pattern 'one lowercase greek letter $': one lowercase Greek letter, maybe in `$…$`
fn one_lowercase_greek_letter(s: &str) -> bool {
    let s = s.strip_prefix('$').unwrap_or(s);
    let rest = if let Some(ch) = s.chars().next().filter(|c| ('\u{03B1}'..='\u{03C9}').contains(c)) {
        &s[ch.len_utf8()..]
    } else {
        let Some(name) = s.strip_prefix('\\') else {
            return false;
        };
        let len = name.bytes().take_while(u8::is_ascii_alphabetic).count();
        if !GREEK[..24].contains(&&name[..len]) {
            return false;
        }
        name[len..].trim_start()
    };
    let rest = rest.strip_prefix('$').unwrap_or(rest);
    return rest.is_empty() || rest.trim().is_empty() || rest == "{}";
}

/// The '1/2' action: a fraction in an amount, with its sign before it and a letter after it
fn half(m: &str) -> Vec<Node> {
    let mut nodes = Vec::new();
    let mut m = m;
    if m.starts_with(['+', '-']) {
        nodes.push(Node::Tex(m[..1].to_string()));
        m = &m[1..];
    }
    if let Some(parts) = regex!(r"^([0-9]+|\$[a-z]\$|[a-z])/([0-9]+)(\$[a-z]\$|[a-z])?$").captures(m) {
        nodes.push(Node::Frac(parts[1].replace('$', ""), parts[2].to_string()));
        if let Some(letter) = parts.get(3) {
            nodes.push(Node::TexMath(letter.as_str().replace('$', "")));
        }
    }
    return nodes;
}

/// The character of an arrow
fn arrow(r: &str) -> &'static str {
    return match r {
        "<-" => "←",
        "<->" => "↔",
        "<-->" => "⇄",
        "<=>" | "⇌" => "⇌",
        "<=>>" => "\u{1F8D2}", // equilibrium biased to the right
        "<<=>" => "\u{1F8D3}", // equilibrium biased to the left
        _ => "→",
    };
}

/// Add `expr` to `items`, or its items if it is a row
fn push_items(items: &mut Vec<Expr>, expr: Expr) {
    match expr {
        Expr::Row(more) => items.extend(more),
        other => items.push(other),
    }
}

/// `items` as one item
fn row(mut items: Vec<Expr>) -> Expr {
    return if items.len() == 1 { items.pop().unwrap_or(Expr::Row(vec![])) } else { Expr::Row(items) };
}

#[cfg(test)]
mod tests {
    use super::super::super::Braille_to_MathML;

    fn mml(src: &str) -> String {
        crate::set_rules_dir(crate::abs_rules_dir_path()).unwrap();
        return Braille_to_MathML(src, "LaTeX").unwrap_or_else(|e| panic!("parse failed for {src:?}: {e}"));
    }

    /// The MathML of `\ce{ce}`, without the `math` and the `mrow` with the intent
    fn ce(ce: &str) -> String {
        let mathml = mml(&format!("\\ce{{{ce}}}"));
        let inner = mathml.strip_prefix("<math>").and_then(|m| m.strip_suffix("</math>")).unwrap_or(&mathml);
        return match inner.strip_prefix(r#"<mrow intent=":chemical-equation">"#).and_then(|m| m.strip_suffix("</mrow>")) {
            Some(body) => body.to_string(),
            None => inner.to_string(),
        };
    }

    /// An element is an upright `mi`, one for each element. Scripts after it are in an `mmultiscripts`, in mhchem's
    /// pairs: a subscript and a charge are two.
    #[test]
    fn formulas() {
        let h = r#"<mi mathvariant="normal">H</mi>"#;
        let o = r#"<mi mathvariant="normal">O</mi>"#;
        assert_eq!(ce("H2O"), format!("<mmultiscripts>{h}<mn>2</mn><none/></mmultiscripts>{o}"));
        assert_eq!(ce("NaCl"), r#"<mi mathvariant="normal">Na</mi><mi mathvariant="normal">Cl</mi>"#);
        assert_eq!(
            ce("SO4^2-"),
            format!(r#"<mi mathvariant="normal">S</mi><mmultiscripts>{o}<mn>4</mn><none/><none/><mrow><mn>2</mn><mo>-</mo></mrow></mmultiscripts>"#)
        );
        assert_eq!(ce("NO3^-"), ce("NO3-"));
        assert_eq!(
            ce("(NH4)2"),
            format!(r#"<mo>(</mo><mi mathvariant="normal">N</mi><mmultiscripts>{h}<mn>4</mn><none/></mmultiscripts><mmultiscripts><mo>)</mo><mn>2</mn><none/></mmultiscripts>"#)
        );
    }

    /// The whole is chemistry for speech. A single element has the intent on it.
    #[test]
    fn intent() {
        assert_eq!(
            mml(r"\ce{H2O}"),
            r#"<math><mrow intent=":chemical-equation"><mmultiscripts><mi mathvariant="normal">H</mi><mn>2</mn><none/></mmultiscripts><mi mathvariant="normal">O</mi></mrow></math>"#
        );
        assert_eq!(mml(r"\ce{Na}"), r#"<math><mi intent=":chemical-equation" mathvariant="normal">Na</mi></math>"#);
        assert_eq!(
            mml(r"x+\ce{O2}"),
            r#"<math><mrow><mi>x</mi><mo>+</mo><mmultiscripts intent=":chemical-equation"><mi mathvariant="normal">O</mi><mn>2</mn><none/></mmultiscripts></mrow></math>"#
        );
    }

    /// An amount is a number or a fraction; `0,5` is one number
    #[test]
    fn amounts() {
        let water = r#"<mmultiscripts><mi mathvariant="normal">H</mi><mn>2</mn><none/></mmultiscripts><mi mathvariant="normal">O</mi>"#;
        assert_eq!(ce("2H2O"), format!("<mn>2</mn>{water}"));
        assert_eq!(ce("2 H2O"), format!("<mn>2</mn>{water}"));
        assert_eq!(ce("1/2H2O"), format!("<mfrac><mn>1</mn><mn>2</mn></mfrac>{water}"));
        assert_eq!(ce("0,5H2O"), format!("<mn>0,5</mn>{water}"));
    }

    /// Scripts before an element (isotopes), and before and after
    #[test]
    fn isotopes() {
        assert_eq!(ce("^{14}_{6}C"), r#"<mmultiscripts intent=":chemical-equation"><mi mathvariant="normal">C</mi><mprescripts/><mn>6</mn><mn>14</mn></mmultiscripts>"#);
        assert_eq!(ce("^{14}_{6}C"), ce("^14_6C"));
        assert_eq!(
            ce("^{227}_{90}Th+"),
            r#"<mmultiscripts intent=":chemical-equation"><mi mathvariant="normal">Th</mi><none/><mo>+</mo><mprescripts/><mn>90</mn><mn>227</mn></mmultiscripts>"#
        );
    }

    /// An oxidation state is a Roman numeral
    #[test]
    fn oxidation_states() {
        assert_eq!(ce("Fe^{II}"), r#"<mmultiscripts intent=":chemical-equation"><mi mathvariant="normal">Fe</mi><none/><mi>II</mi></mmultiscripts>"#);
    }

    /// Each arrow is a character, with its text over and under it
    #[test]
    fn arrows() {
        let (a, b) = (r#"<mi mathvariant="normal">A</mi>"#, r#"<mi mathvariant="normal">B</mi>"#);
        assert_eq!(ce("A -> B"), format!("{a}<mo>&#x2192;</mo>{b}"));
        assert_eq!(ce("A <- B"), format!("{a}<mo>&#x2190;</mo>{b}"));
        assert_eq!(ce("A <-> B"), format!("{a}<mo>&#x2194;</mo>{b}"));
        assert_eq!(ce("A <--> B"), format!("{a}<mo>&#x21C4;</mo>{b}"));
        assert_eq!(ce("A <=> B"), format!("{a}<mo>&#x21CC;</mo>{b}"));
        assert_eq!(ce("A <=>> B"), format!("{a}<mo>&#x1F8D2;</mo>{b}"));
        assert_eq!(ce("A <<=> B"), format!("{a}<mo>&#x1F8D3;</mo>{b}"));
        assert_eq!(ce("A ->[x] B"), format!(r#"{a}<mover><mo>&#x2192;</mo><mi mathvariant="normal">x</mi></mover>{b}"#));
        assert_eq!(
            ce("A ->[\\text{heat}][-H2O] B"),
            format!(
                r#"{a}<munderover><mo>&#x2192;</mo><mrow><mo>-</mo><mmultiscripts><mi mathvariant="normal">H</mi><mn>2</mn><none/></mmultiscripts><mi mathvariant="normal">O</mi></mrow><mtext>heat</mtext></munderover>{b}"#
            )
        );
    }

    /// Operators, bonds, states of aggregation, and the dot of an addition compound
    #[test]
    fn operators_and_bonds() {
        assert_eq!(ce("A + B"), r#"<mi mathvariant="normal">A</mi><mo>+</mo><mi mathvariant="normal">B</mi>"#);
        assert_eq!(ce("C=C"), r#"<mi mathvariant="normal">C</mi><mo>=</mo><mi mathvariant="normal">C</mi>"#);
        assert_eq!(ce("C#C"), r#"<mi mathvariant="normal">C</mi><mo>&#x2261;</mo><mi mathvariant="normal">C</mi>"#);
        assert_eq!(ce("C-C"), r#"<mi mathvariant="normal">C</mi><mo>-</mo><mi mathvariant="normal">C</mi>"#);
        assert_eq!(
            ce("NaCl(aq)"),
            r#"<mi mathvariant="normal">Na</mi><mi mathvariant="normal">Cl</mi><mo>(</mo><mi mathvariant="normal">aq</mi><mo>)</mo>"#
        );
        assert_eq!(
            ce("CuSO4*5H2O"),
            ce("CuSO4.5H2O"),
        );
        assert!(ce("CuSO4*5H2O").contains("<mo>&#x22C5;</mo><mn>5</mn>"));
        assert_eq!(ce("CO2 ^"), r#"<mi mathvariant="normal">C</mi><mmultiscripts><mi mathvariant="normal">O</mi><mn>2</mn><none/></mmultiscripts><mo>&#x2191;</mo>"#);
    }

    /// TeX in `$…$`, Greek letters, and text in braces
    #[test]
    fn tex() {
        assert_eq!(ce("$x$ Na"), r#"<mi>x</mi><mi mathvariant="normal">Na</mi>"#);
        assert_eq!(ce(r"\alpha-Glc"), r#"<mi mathvariant="normal">&#x3B1;</mi><mtext>-</mtext><mi mathvariant="normal">Glc</mi>"#);
        assert_eq!(ce("{text}"), r#"<mtext intent=":chemical-equation">text</mtext>"#);
    }

    /// `\pu`: a number, then the units as they were typed, each an upright `mi`, all with `intent=":unit"`
    #[test]
    fn physical_units() {
        let kj = r#"<mi mathvariant="normal">kJ</mi>"#;
        let mol = r#"<mi mathvariant="normal">mol</mi>"#;
        assert_eq!(mml(r"\pu{123 kJ}"), r#"<math><mrow><mn>123</mn><mi intent=":unit" mathvariant="normal">kJ</mi></mrow></math>"#);
        assert_eq!(mml(r"\pu{123 kJ/mol}"), format!(r#"<math><mrow><mn>123</mn><mrow intent=":unit">{kj}<mo>/</mo>{mol}</mrow></mrow></math>"#));
        assert_eq!(mml(r"\pu{123 kJ//mol}"), format!(r#"<math><mrow><mn>123</mn><mfrac intent=":unit">{kj}{mol}</mfrac></mrow></math>"#));
        assert_eq!(
            mml(r"\pu{kJ mol-1}"),
            format!(r#"<math><mrow intent=":unit">{kj}<msup>{mol}<mrow><mo>-</mo><mn>1</mn></mrow></msup></mrow></math>"#)
        );
        assert_eq!(mml(r"\pu{m2}"), mml(r"\pu{m^2}"));
        assert_eq!(mml(r"\pu{m2}"), mml(r"\pu{m^{2}}"));
        assert_eq!(mml(r"\pu{J*s}"), r#"<math><mrow intent=":unit"><mi mathvariant="normal">J</mi><mo>&#x22C5;</mo><mi mathvariant="normal">s</mi></mrow></math>"#);
    }

    /// Numbers in `\pu`: signs, decimal commas, and exponents (`e` is ⋅10, as mhchem has it)
    #[test]
    fn physical_unit_numbers() {
        let m = r#"<mi intent=":unit" mathvariant="normal">m</mi>"#;
        assert_eq!(mml(r"\pu{-5 m}"), format!("<math><mrow><mo>-</mo><mn>5</mn>{m}</mrow></math>"));
        assert_eq!(mml(r"\pu{+-5 m}"), format!("<math><mrow><mo>&#xB1;</mo><mn>5</mn>{m}</mrow></math>"));
        assert_eq!(mml(r"\pu{1,5 m}"), format!("<math><mrow><mn>1,5</mn>{m}</mrow></math>"));
        assert_eq!(mml(r"\pu{12345.678 m}"), format!("<math><mrow><mn>12345.678</mn>{m}</mrow></math>"));
        assert_eq!(mml(r"\pu{1.2e3 m}"), format!("<math><mrow><mn>1.2</mn><mo>&#x22C5;</mo><msup><mn>10</mn><mn>3</mn></msup>{m}</mrow></math>"));
        assert_eq!(mml(r"\pu{1.2x10^3 m}"), format!("<math><mrow><mn>1.2</mn><mo>&#xD7;</mo><msup><mn>10</mn><mn>3</mn></msup>{m}</mrow></math>"));
        assert_eq!(mml(r"\pu{10^-3 m}"), format!("<math><mrow><msup><mn>10</mn><mrow><mo>-</mo><mn>3</mn></mrow></msup>{m}</mrow></math>"));
    }

    /// Symbols: °C (also typed `^oC`), µ for `\mu`, Ω for `\Omega`, and % (not a unit, as in siunitx)
    #[test]
    fn physical_unit_symbols() {
        assert_eq!(mml(r"\pu{25 °C}"), r#"<math><mrow><mn>25</mn><mi intent=":unit" mathvariant="normal">&#xB0;C</mi></mrow></math>"#);
        assert_eq!(mml(r"\pu{25 ^oC}"), mml(r"\pu{25 °C}"));
        assert_eq!(mml(r"\pu{2 \mu m}"), r#"<math><mrow><mn>2</mn><mi intent=":unit" mathvariant="normal">&#xB5;m</mi></mrow></math>"#);
        assert_eq!(mml(r"\pu{1 \Omega}"), r#"<math><mrow><mn>1</mn><mi intent=":unit" mathvariant="normal">&#x3A9;</mi></mrow></math>"#);
        assert_eq!(mml(r"\pu{5 %}"), "<math><mrow><mn>5</mn><mo>%</mo></mrow></math>");
    }

    /// `\pu` in a `\ce` is units too
    #[test]
    fn physical_units_in_ce() {
        assert_eq!(
            ce(r"A (\pu{25 °C})"),
            r#"<mi mathvariant="normal">A</mi><mo>(</mo><mn>25</mn><mi intent=":unit" mathvariant="normal">&#xB0;C</mi><mo>)</mo>"#
        );
    }

    /// What is not finished is read as far as it goes
    #[test]
    fn unfinished() {
        assert_eq!(mml(r"\ce{H2"), mml(r"\ce{H2}"));
        assert_eq!(mml(r"\ce{"), "<math><mrow></mrow></math>");
        assert_eq!(mml(r"\ce"), "<math><mrow></mrow></math>");
        assert!(mml(r"\ce{A ->[}").contains("<mo>&#x2192;</mo>"));
        assert_eq!(ce("A ->"), r#"<mi mathvariant="normal">A</mi><mo>&#x2192;</mo>"#);
        assert_eq!(ce("SO4^"), ce("SO4"));
        assert_eq!(mml(r"\pu{12 kJ"), mml(r"\pu{12 kJ}"));
        assert_eq!(mml(r"\pu"), "<math><mrow></mrow></math>");
        assert_eq!(mml(r"\pu{12 kJ/"), mml(r"\pu{12 kJ}"));
    }
}
