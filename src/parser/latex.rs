//! LaTeX → MathML parser.
//!
//! It accepts the LaTeX MathCAT emits from `Rules/Braille/LaTeX` (commands, short names, `~` letters, `\begin`…`\end`
//! matrices), not all of TeX.
//!
//! # How it works
//!
//! The grammar is a PEG (parsing expression grammar), built by the `peg` crate. A PEG has no ambiguity: each rule lists
//! its choices, they are tried in order, and the first one that matches is used. A later choice is tried only if the
//! earlier ones fail, so the order of the choices is part of the meaning.
//!
//! Unlike the other parsers, this one never gives up a reading. Every input is read as something, and a closer that
//! wasn't typed is just the end of the input. Incomplete input is kept: a command argument that was not started is an
//! empty slot (`\frac` is an empty fraction), `2^` and `2^{` are a superscript with an empty exponent, and an opened
//! group keeps what was typed.
//!
//! # The rules, from the top down
//!
//! - `math` is a `list`. A `list` is `item`s up to what ends it: the end of the input, `}`, `]`, `\right`, or, in a
//!   matrix cell, `&`, `\\`, and `\end`. [`Ctx`] says which.
//! - An `item` is an `atom` and its scripts, primes, and `\limits` / `\nolimits`. Some atoms aren't items
//!   (`\displaystyle`, `\label{…}`, a line break outside a matrix), and they are dropped.
//! - An `atom` is tried in this order: a line break, `[\![`, an amscd arrow, a closer that the list didn't claim, a
//!   `{…}` group, a command, dots, a symbol from the tables, a number, a function name, `~`, and any other character.
//! - A command is an explicit space (`\,`), a symbol (unless it is a command such as `\vec` with an argument after it),
//!   or a command with arguments (`structural`). `structural` chooses by the command's name.
//!
//! # What is hard
//!
//! Some things in a list change what comes before them or after them, so the items of a list can't just be read in a
//! loop. The loop (`scoped`) stops at them, and `tail` handles them and then reads the rest of the list:
//! - `\over`, `\atop`, `\choose`, `\brace`, and `\brack` make a fraction of the items already read and the rest of the
//!   list (`Scoped::infix`).
//! - `\buildrel top \over base`: the top ends at `\over`, which `Ctx::until_over` says.
//! - A declaration such as `\bf` applies to the rest of the list (`Ctx::face`). TeX ends it at the same places.
//! - `_` or `^` with no item before it in the list has no base.
//!
//! So no choice reads an item and then gives it up, and the time is linear in the length of the input. A choice that
//! did that would double the time for each level of nesting. The input is a [`Limited`]. It stops a parse that takes
//! too many steps, in case that happens anyway, and the input then comes back as text.
//!
//! Other things that need Rust code: whether a `}` in a matrix closes a group around it (it does when no `\end` is
//! after it, which `last_end` tells), the amscd arrows (only in `\begin{CD}`, which `Ctx::in_cd` says), and the
//! symbol table, which is read from `unicode.yaml` at run time. See `architecture.md`.
//!
//! The commands of the siunitx package (`\qty`, `\unit`, `\num`, …) read their own arguments, in [`siunitx`], and so do
//! mhchem's `\ce` and `\pu`, in [`mhchem`].

#![allow(clippy::needless_return)]

mod mhchem;
mod siunitx;

use super::{symbols, Expr};
use super::expr::{bx, check};
use crate::errors::Result;
use crate::parser::limit::Limited;
use crate::parser::latex_symbols::{self, Out};
use peg::RuleResult;

/// Where a rule is
#[derive(Clone, Copy)]
struct Ctx {
    /// The face of the last declaration (`\bf`, `\rm`, …) in the lists this is in
    face: Option<Face>,
    /// In `\begin{CD}`, where `@>>>` and the other amscd marks are arrows
    in_cd: bool,
    /// What ends the list this is in
    stop: Stop,
    /// In the top of `\buildrel`, which `\over` also ends
    until_over: bool,
}

/// Not in anything
const TOP: Ctx = Ctx { face: None, in_cd: false, stop: Stop::Top, until_over: false };

/// What ends a list
#[derive(Clone, Copy)]
enum Stop {
    /// Only the end of the input
    Top,
    /// `}`
    Group,
    /// Matrix cell: `}`, `&`, `\\`, and `\end`.
    Cell,
    /// `]` of `\sqrt[index]`.
    Bracket,
    /// `\right` of `\left` … `\right`.
    Right,
}

/// A command that makes a fraction of what is before it and what is after it
#[derive(Clone, Copy)]
enum Infix {
    Over,
    Atop,
    Choose,
    Brace,
    Brack,
}

/// What can come after a base
enum Post {
    /// `\limits` (true) or `\nolimits`: the scripts are under and over the base, or not
    Limits(bool),
    /// `'`, `''`, …
    Primes(String),
    /// A subscript, a superscript, or both
    Scripts(Option<Expr>, Option<Expr>),
}

/// A list as it is read: its items, then an infix fraction command with its denominator.
/// `saw_over` is for the top of `\buildrel`: an `\over` ended it.
struct Scoped {
    items: Vec<Expr>,
    infix: Option<(Infix, Expr)>,
    saw_over: bool,
}

/// What ends the items of a list
enum Tail {
    /// The end of the input or the list's closer
    End,
    /// `\over`, which ends the top of `\buildrel`
    Over,
    /// `\buildrel`, with its top and, after an `\over`, its base
    Buildrel(Scoped, Option<Scoped>),
    /// An infix fraction command and its denominator
    Infix(Infix, Scoped),
    /// A declaration such as `\bf`, and the rest of the list, which it applies to
    Face(Scoped),
}

peg::parser! {
grammar latex(last_end: Option<usize>) for Limited {
    /// The whole input
    pub rule math() -> Expr = v:list(TOP, Stop::Top) { list(v) }

    // ---------- Lists

    /// The items up to `stop`, with an infix fraction made
    rule list(c: Ctx, stop: Stop) -> Vec<Expr> = s:scoped(Ctx { stop, until_over: false, ..c }) { finish(s).0 }

    /// The items up to `c.stop`. With `c.until_over` (the top of `\buildrel`), `\over` also ends them.
    rule scoped(c: Ctx) -> Scoped = stack_room() items:item(c)* _ t:tail(c) { scoped(items, t) }

    /// What ends the items of a list
    rule tail(c: Ctx) -> Tail
        = &(![_] / at_stop(c.stop)) { Tail::End }
        / ({? check(c.until_over)}) cmd("over") { Tail::Over }
        / cmd("buildrel") top:scoped(Ctx { until_over: true, ..c }) base:(({? check(top.saw_over)}) b:scoped(c) { b })?
            { Tail::Buildrel(top, base) }
        / k:infix() d:scoped(c) { Tail::Infix(k, d) }
        / f:(_ f:decl() { f })+ r:scoped(Ctx { face: f.last().copied(), ..c }) { Tail::Face(r) }

    /// An item with its scripts. `None` for a command that is not an item, such as `\displaystyle`.
    /// Scripts with no base, at the start of the list or after something that isn't an item (as in `x{}^2`), are an
    /// item with an empty base: `^` and `_` are always scripts (`\hat{}` and `\_` write the characters).
    rule item(c: Ctx) -> Option<Expr>
        = _ !(![_] / at_stop(c.stop) / ({? check(c.until_over)}) cmd("over") / cmd("buildrel") / infix() / decl() / ['^' | '_'])
          a:atom(c) p:posts(c, a.is_empty_row())
        { return if a.is_empty_row() { None } else { Some(apply_posts(a, p, None)) }; }
        / l:leading(c) { Some(l) }

    /// Fails when the input is nested too deeply for the stack, and then the parse ends (see `Limited::has_stack`)
    rule stack_room() = #{|input, pos| if input.has_stack() { RuleResult::Matched(pos, ()) } else { RuleResult::Failed }}

    /// Is `stop` here?
    rule at_stop(stop: Stop) = #{|input, pos| if stop_here(&input[pos..], stop) { RuleResult::Matched(pos, ()) } else { RuleResult::Failed }}

    /// `\over` and the other infix fraction commands
    rule infix() -> Infix = "\\" n:$(['a'..='z' | 'A'..='Z']+) {? infix_kind(n).ok_or("infix") }

    /// `\bf` and the other font declarations, unless the name is a symbol
    rule decl() -> Face = #{|input, pos| decl_at(input, pos)}

    // ---------- Scripts

    /// The scripts after a base, unless there is no base
    rule posts(c: Ctx, none: bool) -> Vec<Post> = ({? check(!none)}) p:post(c)* { p } / { vec![] }

    /// One script or pair of scripts, primes, or `\limits` / `\nolimits`
    rule post(c: Ctx) -> Post
        = _ cmd("limits") { Post::Limits(true) }
        / _ cmd("nolimits") { Post::Limits(false) }
        / _ p:$("'"+) { Post::Primes(p.to_string()) }
        / _ "_" b:script(c) p:(_ "^" p:script(c) { p })? { Post::Scripts(Some(b), p) }
        / _ "^" p:script(c) b:(_ "_" b:script(c) { b })? { Post::Scripts(b, Some(p)) }

    /// Scripts with no base before them. The last subscript and the last superscript are used.
    rule leading(c: Ctx) -> Expr = s:(_ "_" b:script(c) { (true, b) } / _ "^" p:script(c) { (false, p) })+ { leading_scripts(s) }

    /// A script: a group or one atom. Nothing, or a closer, is an empty slot rather than a "missing char" placeholder.
    rule script(c: Ctx) -> Expr
        = _ s:(&(![_] / ['}' | '&' | ']'] / row_break()) { Expr::Row(vec![]) } / &"{" g:group(c) { g } / a:atom(c) { a }) { s }

    // ---------- Atoms

    /// One symbol, number, name, group, or command
    rule atom(c: Ctx) -> Expr
        = stack_room() _ a:(
            row_break() { Expr::Row(vec![]) }      // outside a matrix cell, a line break is dropped
          / ch:double_bracket() { oper(c, ch.to_string()) }
          / ({? check(c.in_cd)}) ch:cd_arrow() { Expr::Operator(ch.to_string()) }
          / ch:$(['}' | '&' | ']']) { oper(c, ch.to_string()) }       // a closer the list did not claim is kept
          / "{" b:braced(c) { b }
          / &"\\" b:backslash(c) { b }
          / d:$("."+) { Expr::Operator(d.to_string()) }
          / s:symbol() { emit(c, &s) }
          / n:$(['0'..='9']+ (['.' | ','] ['0'..='9']+)*) { styled(c, Expr::Number(n.to_string())) }      // `0,1` is one number; `1, 2` is a list
          / f:func_name() { func_leaf(c, f) }
          / "~" { Expr::Operator("\u{00A0}".into()) }      // `~p` is a short name and was taken as a symbol
          / ch:[_] { if ch.is_alphabetic() { ident(c, ch.to_string()) } else { oper(c, ch.to_string()) } }
        ) { a }

    /// The longest symbol here, from the unicode tables
    rule symbol() -> Out = #{|input, pos| match latex_symbols::match_prefix(&input[pos..]) {
        Some((out, n)) => RuleResult::Matched(pos + n, out),
        None => RuleResult::Failed,
    }}

    /// A function name such as `sin`, not followed by a letter
    rule func_name() -> &'static str = #{|input, pos| func_at(input, pos)}

    /// `[\![`, `]\!]`, `\lbrack\!\lbrack`, `\rbrack\!\rbrack` → U+27E6 / U+27E7.
    rule double_bracket() -> char
        = "\\lbrack\\!\\lbrack" { '\u{27E6}' } / "\\rbrack\\!\\rbrack" { '\u{27E7}' } / "[\\![" { '\u{27E6}' } / "]\\!]" { '\u{27E7}' }

    /// `@>>>` `@<<<` `@VVV` `@AAA`, with three or more marks
    rule cd_arrow() -> char = #{|input, pos| cd_arrow_at(input, pos)}

    /// `\\`, or `\cr`. `\\` is a row break even when the next cell starts right after it (`\\c`).
    rule row_break() = "\\\\" / cmd("cr")

    /// `\name` where the name is `name`
    rule cmd(name: &'static str) = "\\" n:$(['a'..='z' | 'A'..='Z']+) {? check(n == name) }

    /// The name of a command: letters, or one other character. `\` alone (or before `\`) has an empty name.
    rule cmd_name() -> String = "\\" n:$(['a'..='z' | 'A'..='Z']+ / [c if c != '\\'])? { n.unwrap_or("").to_string() }

    // ---------- Commands

    /// What starts with `\`
    rule backslash(c: Ctx) -> Expr
        = s:explicit_space() { Expr::Operator(s.to_string()) }
        / s:command_symbol() { emit(c, &s) }
        / n:cmd_name() e:command(c, &n) { e }

    /// `\!` `\,` `\:` `\;` and `\ ` (backslash space). A longer symbol that starts
    /// with the same characters keeps the symbol (`\,,` is still the low double quote).
    rule explicit_space() -> char = #{|input, pos| explicit_space_at(input, pos)}

    /// A symbol that starts with `\`, unless it is a command such as `\vec` with its argument after it
    rule command_symbol() -> Out = #{|input, pos| command_symbol_at(input, pos)}

    /// A command that is not a symbol
    rule command(c: Ctx, name: &str) -> Expr
        = ({? check(is_ignored_command(name))}) { Expr::Row(vec![]) }
        / ({? check(is_ignored_with_arg(name))}) _ "*"? (&"{" group(c))? { Expr::Row(vec![]) }
        // `\bigl(` is the fence character. The size grade is not representable.
        / ({? check(is_big_delim(name) || name == "limits" || name == "nolimits" || decl_face(name).is_some())}) { Expr::Row(vec![]) }
        / ({? check(name == "mkern" || name == "mskip")}) m:mu() { mu_to_space(m) }
        / e:structural(c, name) { e }
        / ({? check(name.is_empty())}) { Expr::Operator("\\".into()) }
        / { ident(c, name.to_string()) }

    /// A command with arguments
    rule structural(c: Ctx, name: &str) -> Expr = k:({? structural_kind(name).ok_or("structural") }) e:(
          ({? check(k == Structural::Frac)}) (({? check(name == "cfrac")}) skip_bracket())? n:group(c) d:group(c) { Expr::Frac(bx(n), bx(d)) }
        / ({? check(k == Structural::BevelledFrac)}) n:group(c) d:group(c) { Expr::BevelledFrac(bx(n), bx(d)) }
        / ({? check(k == Structural::Sqrt)}) _ "[" i:list(c, Stop::Bracket) "]"? b:group(c) { Expr::Root(bx(list(i)), bx(b)) }
        / ({? check(k == Structural::Sqrt)}) b:group(c) { Expr::Sqrt(bx(b)) }
        / ({? check(k == Structural::Binom)}) n:group(c) k:group(c)
            { Expr::Row(vec![Expr::Operator("(".into()), Expr::BinomFrac(bx(n), bx(k)), Expr::Operator(")".into())]) }
        / ({? check(k == Structural::Over)}) o:group(c) b:group(c) { Expr::Over(bx(b), bx(o)) }
        / ({? check(k == Structural::Under)}) u:group(c) b:group(c) { Expr::Under(bx(b), bx(u)) }
        / ({? check(k == Structural::Substack)}) s:substack(c) { s }
        / ({? check(k == Structural::OperatorName)}) t:group_text() { func_leaf(c, t.trim()) }
        / ({? check(k == Structural::Bmod)}) { ident(c, "mod".into()) }
        / ({? check(k == Structural::Pmod)}) g:group(c)
            { Expr::Row(vec![Expr::Operator("(".into()), ident(c, "mod".into()), Expr::Operator("\u{00A0}".into()), g, Expr::Operator(")".into())]) }
        / ({? check(k == Structural::Mod)}) g:group(c) { Expr::Row(vec![ident(c, "mod".into()), Expr::Operator("\u{00A0}".into()), g]) }
        / ({? check(k == Structural::Middle)}) f:fence() { Expr::Operator(f) }
        / ({? check(k == Structural::MathOp)}) b:group(c) p:post(c)* { apply_posts(b, p, Some(true)) }
        / ({? check(k == Structural::Text)}) t:group_text() { Expr::Text(t) }
        / ({? check(k == Structural::Overwrite)}) b:group(c) s:brace_command() { wrap_inner(b, &overwrite_notation(&s)) }
        / ({? check(k == Structural::Begin)}) m:matrix(c) { m }
        / ({? check(k == Structural::Left)}) l:left(c) { l }
        / ({? check(k == Structural::Hspace)}) s:hspace() { s }
        / a:({? k.arrow().ok_or("arrow")}) e:arrow_with_text(c, a) { e }
        / ({? check(k == Structural::Genfrac)}) g:genfrac(c) { g }
        / ({? check(k == Structural::Root)}) r:root_of(c) { r }
        / ({? check(k == Structural::Color)}) e:color(c) { e }
        / s:({? k.siunitx().ok_or("siunitx")}) e:siunitx(s) { e }
        / ({? check(k == Structural::Ce)}) e:ce() { e }
        / ({? check(k == Structural::Pu)}) e:pu() { e }
        // An explicit font command (`\mathbf`, `\mathrm`) ignores declaration faces such as `\it`, then applies its own face.
        / f:({? k.font().ok_or("font")}) b:group(Ctx { face: None, ..c }) { apply_face(b, f) }
        / w:({? k.wrap().ok_or("one argument")}) b:group(c) { wrap(w, b) }
        ) { e }

    /// `\begin{env}` … `\end{env}`. `\begin{array}{cc}` and `\begin{alignat}{2}` have a column spec, which is skipped.
    rule matrix(c: Ctx) -> Expr
        = env:brace_word() (({? check(takes_column_spec(&env))}) _ &"{" group(c))?
          rows:table_rows(if env == "CD" { Ctx { in_cd: true, ..c } } else { c }) (_ cmd("end") brace_word())?
        { matrix(&env, rows) }

    /// The rows of a matrix. A `}` with no `\end` after it closes a group the matrix is in, so the matrix ends there (#1204).
    /// `\\` at the end of what was typed starts the next row, still empty.
    rule table_rows(c: Ctx) -> Vec<Vec<Expr>>
        = rows:(_ !(![_] / cmd("end") / "}" !end_ahead()) r:table_row(c) { r }) ** (_ row_break())
          last:(_ row_break() last:(_ &(![_] / cmd("end")))? { last.is_some() })?
        { rows_and_empty(rows, last == Some(true)) }

    /// The cells of a matrix row
    rule table_row(c: Ctx) -> Vec<Expr> = first:cell(c) more:(_ "&" x:cell(c) { x })* { [vec![first], more].concat() }

    /// A matrix cell. A stray `}` before the `\end` is kept, as it is outside a table, and the cell goes on.
    rule cell(c: Ctx) -> Expr
        = v:list(c, Stop::Cell) more:(&"}" end_ahead() b:atom(c) p:post(c)* w:list(c, Stop::Cell) { [vec![apply_posts(b, p, None)], w].concat() })*
        { list([v, more.concat()].concat()) }

    /// Is there an `\end` at or after here?
    rule end_ahead() = #{|_input, pos| if last_end.is_some_and(|end| end >= pos) { RuleResult::Matched(pos, ()) } else { RuleResult::Failed }}

    /// `\substack{a \\ b}`: one column, rows split on `\\`
    rule substack(c: Ctx) -> Expr
        = _ rows:("{" r:substack_rows(c) _ "}"? { r })?
        { Expr::Table { open: None, close: None, rows: some_row(rows.unwrap_or_default()), intent: None } }

    /// The rows of `\substack`. A stray `\end` ends them.
    rule substack_rows(c: Ctx) -> Vec<Vec<Expr>>
        = rows:(_ !(![_] / "}" / cmd("end")) r:substack_row(c) { r }) ** (_ row_break())
          last:(_ row_break() last:(_ &(![_] / "}"))? { last.is_some() })?
        { rows_and_empty(rows, last == Some(true)) }

    /// The cells of a row of `\substack`
    rule substack_row(c: Ctx) -> Vec<Expr> = first:list(c, Stop::Cell) more:(_ "&" x:list(c, Stop::Cell) { list(x) })* { [vec![list(first)], more].concat() }

    /// `\left` … `\right`
    rule left(c: Ctx) -> Expr
        = _ open:fence() items:list(c, Stop::Right) close:(cmd("right") f:fence() { f })?
        { Expr::Fenced { open, close, body: bx(list(items)) } }

    /// The fence after `\left`, `\right`, or `\middle`
    rule fence() -> String
        = _ f:(ch:double_bracket() { ch.to_string() } / &"\\" s:symbol() { s.text } / n:cmd_name() { n } / ch:[_] { ch.to_string() } / { String::new() }) { f }

    /// `\root n \of expr`: the index runs up to `\of`, then one group or atom
    rule root_of(c: Ctx) -> Expr
        = items:root_item(c)* _ cmd("of")? b:script(c) { Expr::Root(bx(list(items.into_iter().flatten().collect())), bx(b)) }

    /// An item of the index of `\root`
    rule root_item(c: Ctx) -> Option<Expr>
        = _ !(![_] / cmd("of") / "}" / row_break() / "&") a:atom(c) p:posts(c, a.is_empty_row())
        { return if a.is_empty_row() { None } else { Some(apply_posts(a, p, None)) }; }

    /// `\hspace{1em}`
    rule hspace() -> Expr = _ "{" m:mu() _ [c if c != '}']* "}"? { mu_to_space(m) } / m:mu() { mu_to_space(m) }

    /// A sign, a decimal, and `mu` / `em` / `ex` / `pt`. Missing pieces are zero mu.
    rule mu() -> f64
        = _ s:$(['-' | '+'])? n:$(['0'..='9']* ("." ['0'..='9']*)?) _ u:$("mu" / "em" / "ex" / "pt")? { mu_of(s, n, u) }

    /// `\xrightarrow[below]{above}`
    rule arrow_with_text(c: Ctx, arrow: &'static str) -> Expr
        = _ below:("[" u:list(c, Stop::Bracket) "]"? { list(u) })? above:group(c) { arrow_with_text(arrow, below, above) }

    /// `\genfrac{left}{right}{thickness}{style}{num}{den}`
    rule genfrac(c: Ctx) -> Expr
        = l:group_text() r:group_text() t:group_text() group_text() n:group(c) d:group(c) {
            let frac = if thickness_is_zero(&t) { Expr::BinomFrac(bx(n), bx(d)) } else { Expr::Frac(bx(n), bx(d)) };
            fence_frac(frac, fence_spec(&l), fence_spec(&r))
        }

    /// A siunitx command, which reads its own arguments
    rule siunitx(command: siunitx::Command) -> Expr = #{|input, pos| {
        let (expr, len) = siunitx::read(&input[pos..], command, &|text| nested_math(input, text));
        RuleResult::Matched(pos + len, expr)
    }}

    /// mhchem's `\ce`, which reads its own argument
    rule ce() -> Expr = #{|input, pos| {
        let (expr, len) = mhchem::read(input, pos);
        RuleResult::Matched(pos + len, expr)
    }}

    /// mhchem's `\pu`, which reads its own argument
    rule pu() -> Expr = #{|input, pos| {
        let (expr, len) = mhchem::read_pu(input, pos);
        RuleResult::Matched(pos + len, expr)
    }}

    /// Color is dropped. A following group, when present, is the math.
    rule color(c: Ctx) -> Expr = skip_bracket()? _ (&"{" group_text())? _ g:(&"{" g:group(c) { g })? { g.unwrap_or(Expr::Row(vec![])) }

    // ---------- Groups

    /// A `{...}` argument. A missing `{` is an empty slot (a fraction template), not a failure.
    rule group(c: Ctx) -> Expr = _ "{" b:braced(c) { b } / { Expr::Row(vec![]) }

    /// The body after `{`. A group that never closes keeps what was typed.
    rule braced(c: Ctx) -> Expr = v:list(c, Stop::Group) "}"? { list(v) }

    /// The text in a `{...}` argument, with the braces in it
    rule group_text() -> String = _ "{" t:$(text_in_braces()) "}"? { t.to_string() } / { String::new() }

    /// Text with balanced braces
    rule text_in_braces() = ([^ '{' | '}'] / "{" stack_room() text_in_braces() "}"?)*

    /// The word in `{...}`, as in `\begin{matrix}`
    rule brace_word() -> String = _ "{" w:$([c if c != '}' && !c.is_whitespace()]*) _ "}"? { w.to_string() } / { String::new() }

    /// The command name in `{...}`, as in `\overwrite{x}{\hline}`
    rule brace_command() -> String = _ "{" _ n:cmd_name()? [c if c != '}']* "}"? { n.unwrap_or_default() } / { String::new() }

    /// `[l]` / `[r]` on `\cfrac`. The alignment is not stored.
    rule skip_bracket() = _ "[" [c if c != ']']* "]"?

    /// White space
    rule _ = quiet!{[c if c.is_whitespace()]*}
}
}

/// `text`, read as math in the middle of reading `outer`, with the steps that are left to it
fn nested_math(outer: &Limited, text: &str) -> Expr {
    let nested = outer.nested(text.to_string());
    let result = latex::math(&nested, text.rfind("\\end"));
    outer.take_back(&nested);
    return result.unwrap_or(Expr::Row(vec![]));
}

/// The text of `{…}` at `*at`, after white space, and `*at` moved past it
fn group_at(text: &str, at: &mut usize) -> Option<String> {
    let start = *at + (text[*at..].len() - text[*at..].trim_start().len());
    if !text[start..].starts_with('{') {
        return None;
    }
    let mut depth = 0;
    let mut escaped = false;
    for (i, ch) in text[start..].char_indices() {
        match ch {
            _ if escaped => escaped = false,
            '\\' => escaped = true,
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    *at = start + i + 1;
                    return Some(text[start + 1..start + i].to_string());
                }
            }
            _ => {}
        }
    }
    *at = text.len();
    return Some(text[start + 1..].to_string());
}

/// The text of `[…]` at `*at`, after white space, and `*at` moved past it
fn bracket_at(text: &str, at: &mut usize) -> Option<String> {
    let start = *at + (text[*at..].len() - text[*at..].trim_start().len());
    let body = text[start..].strip_prefix('[')?;
    let len = body.find(']').unwrap_or(body.len());
    *at = (start + 1 + len + 1).min(text.len());
    return Some(body[..len].to_string());
}

/// Does `stop` end a list at the start of `rest`?
fn stop_here(rest: &str, stop: Stop) -> bool {
    return match stop {
        Stop::Top => false,
        Stop::Group => rest.starts_with('}'),
        Stop::Bracket => rest.starts_with(']'),
        Stop::Right => at_cmd(rest, "right"),
        Stop::Cell => rest.starts_with(['}', '&']) || rest.starts_with("\\\\") || at_cmd(rest, "cr") || at_cmd(rest, "end"),
    };
}

/// Is `rest` the command `\name`?
fn at_cmd(rest: &str, name: &str) -> bool {
    return rest.strip_prefix('\\').and_then(|r| r.strip_prefix(name)).is_some_and(|after| !after.starts_with(|c: char| c.is_ascii_alphabetic()));
}

/// The infix fraction command named `name`
fn infix_kind(name: &str) -> Option<Infix> {
    return match name {
        "over" => Some(Infix::Over),
        "atop" => Some(Infix::Atop),
        "choose" => Some(Infix::Choose),
        "brace" => Some(Infix::Brace),
        "brack" => Some(Infix::Brack),
        _ => None,
    };
}

/// A font declaration (`\bf`, `\rm`, …) at `pos`, unless a symbol starts there
fn decl_at(input: &str, pos: usize) -> RuleResult<Face> {
    let rest = &input[pos..];
    let Some(name) = rest.strip_prefix('\\') else { return RuleResult::Failed };
    let len = name.bytes().take_while(u8::is_ascii_alphabetic).count();
    return match decl_face(&name[..len]) {
        Some(face) if latex_symbols::match_prefix(rest).is_none() => RuleResult::Matched(pos + 1 + len, face),
        _ => RuleResult::Failed,
    };
}

/// A function name at `pos` that is not followed by a letter
fn func_at(input: &str, pos: usize) -> RuleResult<&'static str> {
    let rest = &input[pos..];
    return match latex_symbols::FUNC_NAMES.iter().find(|name| rest.starts_with(**name) && !rest[name.len()..].starts_with(|c: char| c.is_ascii_alphabetic())) {
        Some(name) => RuleResult::Matched(pos + name.len(), name),
        None => RuleResult::Failed,
    };
}

/// `@>>>` and the other amscd arrows at `pos`: three or more of the same mark after `@`
fn cd_arrow_at(input: &str, pos: usize) -> RuleResult<char> {
    let Some(marks) = input[pos..].strip_prefix('@') else { return RuleResult::Failed };
    let Some(kind) = marks.chars().next().filter(|c| matches!(c, '>' | '<' | 'V' | 'A')) else { return RuleResult::Failed };
    let count = marks.chars().take_while(|c| *c == kind).count();
    if count < 3 {
        return RuleResult::Failed;
    }
    let arrow = match kind {
        '>' => '\u{2192}',
        '<' => '\u{2190}',
        'V' => '\u{2193}',
        _ => '\u{2191}',
    };
    return RuleResult::Matched(pos + 1 + count, arrow);
}

/// `\!` `\,` `\:` `\;` and `\ ` at `pos`, unless a longer symbol starts there
fn explicit_space_at(input: &str, pos: usize) -> RuleResult<char> {
    let rest = &input[pos..];
    let space = match rest.strip_prefix('\\').and_then(|r| r.chars().next()) {
        Some('!') => '\u{200B}',
        Some(',') => '\u{2009}',
        Some(':') => '\u{205F}',
        Some(';') => '\u{2004}',
        Some(' ') => ' ',
        _ => return RuleResult::Failed,
    };
    if latex_symbols::match_prefix(rest).is_some_and(|(_, len)| len > 2) {
        return RuleResult::Failed;
    }
    return RuleResult::Matched(pos + 2, space);
}

/// A symbol at `pos`, unless its name is a command with arguments and an argument is after it
fn command_symbol_at(input: &str, pos: usize) -> RuleResult<Out> {
    let rest = &input[pos..];
    return match latex_symbols::match_prefix(rest) {
        Some((out, n)) if !(structural_kind(&cmd_name_of(&rest[..n])).is_some() && rest[n..].starts_with(['{', '['])) => RuleResult::Matched(pos + n, out),
        _ => RuleResult::Failed,
    };
}

/// `expr` in the face of the last declaration
fn styled(c: Ctx, expr: Expr) -> Expr {
    return match c.face {
        Some(face) => apply_face(expr, face),
        None => expr,
    };
}

/// An identifier in the face of the last declaration
fn ident(c: Ctx, text: String) -> Expr {
    return styled(c, Expr::Identifier(text));
}

/// An operator in the face of the last declaration
fn oper(c: Ctx, text: String) -> Expr {
    return styled(c, Expr::Operator(text));
}

/// A symbol from the tables
fn emit(c: Ctx, out: &Out) -> Expr {
    return if out.ident { ident(c, out.text.clone()) } else { oper(c, out.text.clone()) };
}

/// A function name. Limit names stay plain operators so `_` / `^` become under/over.
fn func_leaf(c: Ctx, name: &str) -> Expr {
    return if latex_symbols::is_limit_name(name) { Expr::Operator(name.to_string()) } else { ident(c, name.to_string()) };
}

/// `base` with the scripts after it. `forced` is from `\mathop`; `\limits` / `\nolimits` change it.
fn apply_posts(mut base: Expr, posts: Vec<Post>, mut forced: Option<bool>) -> Expr {
    for post in posts {
        match post {
            Post::Limits(limits) => forced = Some(limits),
            Post::Primes(primes) => base = Expr::Sup(bx(base), bx(Expr::Operator(primes))),
            Post::Scripts(sub, sup) => {
                let large = forced.unwrap_or_else(|| is_large(&base));
                base = scripted(base, sub, sup, large);
            }
        }
    }
    return base;
}

/// Scripts with no base. `true` marks a subscript.
fn leading_scripts(scripts: Vec<(bool, Expr)>) -> Expr {
    let mut sub = None;
    let mut sup = None;
    for (is_sub, script) in scripts {
        if is_sub {
            sub = Some(script);
        } else {
            sup = Some(script);
        }
    }
    return scripted(Expr::Row(vec![]), sub, sup, false);
}

/// A list from its items and what ended them
fn scoped(items: Vec<Option<Expr>>, tail: Tail) -> Scoped {
    let mut items: Vec<Expr> = items.into_iter().flatten().collect();
    return match tail {
        Tail::End => Scoped { items, infix: None, saw_over: false },
        Tail::Over => Scoped { items, infix: None, saw_over: true },
        Tail::Buildrel(top, base) => {
            let (top, _) = finish(top);
            match base {
                None => {
                    items.push(Expr::Over(bx(Expr::Row(vec![])), bx(list(top))));
                    Scoped { items, infix: None, saw_over: false }
                }
                Some(base) => {
                    let (base, saw_over) = finish(base);
                    items.push(Expr::Over(bx(list(base)), bx(list(top))));
                    Scoped { items, infix: None, saw_over }
                }
            }
        }
        Tail::Infix(kind, den) => {
            let (den, saw_over) = finish(den);
            Scoped { items, infix: Some((kind, list(den))), saw_over }
        }
        Tail::Face(rest) => {
            items.extend(rest.items);
            Scoped { items, infix: rest.infix, saw_over: rest.saw_over }
        }
    };
}

/// The items of a list, with an infix fraction made of them, and whether `\over` ended the top of `\buildrel`
fn finish(scoped: Scoped) -> (Vec<Expr>, bool) {
    return match scoped.infix {
        Some((kind, den)) => (vec![infix_frac(kind, list(scoped.items), den)], scoped.saw_over),
        None => (scoped.items, scoped.saw_over),
    };
}

/// Rows, and an empty row after them when `\\` ended what was typed
fn rows_and_empty(mut rows: Vec<Vec<Expr>>, empty_after: bool) -> Vec<Vec<Expr>> {
    if empty_after {
        rows.push(vec![Expr::Row(vec![])]);
    }
    return rows;
}

/// `rows`, or one empty row when there are none
fn some_row(rows: Vec<Vec<Expr>>) -> Vec<Vec<Expr>> {
    return if rows.is_empty() { vec![vec![Expr::Row(vec![])]] } else { rows };
}

/// The table of the environment `env`
fn matrix(env: &str, rows: Vec<Vec<Expr>>) -> Expr {
    let (open, close) = matrix_fences(env);
    let table = Expr::Table { open, close, rows: some_row(rows), intent: table_intent(env).map(str::to_string) };
    return if env == "equation" || env == "equation*" { unwrap_equation(table) } else { table };
}

/// The mu of a sign, a number, and a unit
fn mu_of(sign: Option<&str>, num: &str, unit: Option<&str>) -> f64 {
    let mag: f64 = num.parse().unwrap_or(0.0);
    let scale = match unit {
        Some("em") => 18.0,
        Some("ex") => 9.0,
        Some("pt") => 1.8,
        _ => 1.0,
    };
    return if sign == Some("-") { -mag * scale } else { mag * scale };
}

/// `\xrightarrow` / `\xleftarrow` with the text below and above it
fn arrow_with_text(arrow: &str, below: Option<Expr>, above: Expr) -> Expr {
    let base = Expr::Operator(arrow.into());
    return match below {
        Some(under) if !under.is_empty_row() => {
            if above.is_empty_row() { Expr::Under(bx(base), bx(under)) } else { Expr::UnderOver(bx(base), bx(under), bx(above)) }
        }
        _ => if above.is_empty_row() { base } else { Expr::Over(bx(base), bx(above)) },
    };
}

/// The face of a font command with an argument, such as `\mathbf{x}`
fn font_command(name: &str) -> Option<Face> {
    return match name {
        "mathrm" | "textrm" | "textnormal" => Some(Face::Upright),
        "mathbf" | "textbf" => Some(Face::Alpha(symbols::alphabet("bold"))),
        "mathit" | "textit" | "emph" => Some(Face::Alpha(symbols::alphabet("italic"))),
        "mathsf" | "textsf" => Some(Face::Alpha(symbols::alphabet("sans-serif"))),
        "mathtt" | "texttt" => Some(Face::Alpha(symbols::alphabet("monospace"))),
        "mathbb" | "Bbb" => Some(Face::Alpha(symbols::alphabet("double-struck"))),
        "mathcal" | "mathscr" => Some(Face::Alpha(symbols::alphabet("script"))),
        "mathfrak" => Some(Face::Alpha(symbols::alphabet("fraktur"))),
        "boldsymbol" | "bm" => Some(Face::Alpha(symbols::alphabet_with_digits("bold-italic", "bold"))),
        _ => None,
    };
}

/// The face of a font declaration such as `\bf`, which applies to the rest of its list
fn decl_face(name: &str) -> Option<Face> {
    return if matches!(name, "rm" | "bf" | "it" | "cal" | "frak" | "sf" | "tt") { font_command(&format!("math{name}")) } else { None };
}

/// The accent over the argument of `name`
fn over_accent(name: &str) -> Option<&'static str> {
    return match name {
        "vec" | "overrightarrow" => Some("→"),
        "hat" | "widehat" => Some("^"),
        "dot" => Some("."),
        "ddot" => Some(".."),
        "tilde" | "widetilde" => Some("~"),
        "overbrace" => Some("⏞"),
        "check" => Some("\u{02C7}"),
        "acute" => Some("\u{00B4}"),
        "grave" => Some("`"),
        "breve" => Some("\u{02D8}"),
        "bar" => Some("\u{00AF}"),
        "mathring" => Some("\u{02DA}"),
        "dddot" => Some("..."),
        "ddddot" => Some("...."),
        "overleftarrow" => Some("\u{2190}"),
        "overleftrightarrow" => Some("\u{2194}"),
        _ => None,
    };
}

/// The accent under the argument of `name`
fn under_accent(name: &str) -> Option<&'static str> {
    return match name {
        "underbrace" => Some("⏟"),
        "underrightarrow" => Some("\u{2192}"),
        "underleftarrow" => Some("\u{2190}"),
        "underleftrightarrow" => Some("\u{2194}"),
        _ => None,
    };
}

/// What a command with one argument, other than a font command, does with it
#[derive(Clone, Copy, PartialEq)]
enum Wrap {
    /// Puts an accent over it
    Over(&'static str),
    /// Puts an accent under it
    Under(&'static str),
    /// Encloses it, with this `notation`: a strike or a phantom
    Enclose(&'static str),
    /// Encloses it, with this `notation` outside its scripts: a box or a circle
    Outer(&'static str),
    /// Nothing: `\mathrel`
    Same,
    /// `\bra`: ⟨ before it and ∣ after
    Bra,
    /// `\ket`: ∣ before it and ⟩ after
    Ket,
}

/// What the command `name` does with its one argument: an accent, a box, a strike, a phantom, …
fn wrap_kind(name: &str) -> Option<Wrap> {
    if let Some(op) = over_accent(name) {
        return Some(Wrap::Over(op));
    }
    if let Some(op) = under_accent(name) {
        return Some(Wrap::Under(op));
    }
    return Some(match name {
        "overline" | "ol" => Wrap::Over("\u{2015}"),
        "underline" => Wrap::Under("\u{2015}"),
        "phantom" => Wrap::Enclose("phantom"),
        "hphantom" => Wrap::Enclose("hphantom"),
        "vphantom" => Wrap::Enclose("vphantom"),
        "cancel" => Wrap::Enclose("updiagonalstrike"),
        "bcancel" => Wrap::Enclose("downdiagonalstrike"),
        "xcancel" => Wrap::Enclose("updiagonalstrike downdiagonalstrike"),
        "fbox" | "framebox" | "boxed" => Wrap::Outer("box"),
        "circle" => Wrap::Outer("circle"),
        "mathrel" => Wrap::Same,
        "bra" => Wrap::Bra,
        "ket" => Wrap::Ket,
        _ => return None,
    });
}

/// `body` with what `w` does to it
fn wrap(w: Wrap, body: Expr) -> Expr {
    return match w {
        Wrap::Over(op) => Expr::Over(bx(body), bx(Expr::Operator(op.into()))),
        Wrap::Under(op) => Expr::Under(bx(body), bx(Expr::Operator(op.into()))),
        Wrap::Enclose(notation) => enclose(notation, body),
        Wrap::Outer(notation) => wrap_outer(notation, body),
        Wrap::Same => body,
        Wrap::Bra => Expr::Fenced { open: "⟨".into(), close: Some("∣".into()), body: bx(body) },
        Wrap::Ket => Expr::Fenced { open: "∣".into(), close: Some("⟩".into()), body: bx(body) },
    };
}

/// A command with arguments, by what it does with them
#[derive(Clone, Copy, PartialEq)]
enum Structural {
    /// `\frac` and its other sizes. `\cfrac` can have its alignment in brackets first.
    Frac,
    /// `\ifrac`
    BevelledFrac,
    /// `\sqrt`, with or without an index in brackets
    Sqrt,
    /// `\binom` and its other sizes
    Binom,
    /// `\overset` and `\stackrel`: the first argument over the second
    Over,
    /// `\underset`: the first argument under the second
    Under,
    /// `\substack` and `\eqalign`
    Substack,
    OperatorName,
    Bmod,
    Pmod,
    Mod,
    /// `\middle` and a fence
    Middle,
    /// `\mathop`, which makes its argument a large operator
    MathOp,
    /// `\text`, `\mbox`, and `\hbox`
    Text,
    Overwrite,
    /// `\begin`, and an environment
    Begin,
    /// `\left`, up to `\right`
    Left,
    Hspace,
    /// `\xrightarrow` and `\xleftarrow`, with this arrow
    Arrow(&'static str),
    Genfrac,
    /// `\root … \of`
    Root,
    /// `\color` and `\textcolor`
    Color,
    /// A command of the siunitx package, such as `\qty`
    Siunitx(siunitx::Command),
    /// mhchem's `\ce`
    Ce,
    /// mhchem's `\pu`
    Pu,
    /// A font command, such as `\mathbf`
    Font(Face),
    /// Another command with one argument, such as an accent
    OneArgument(Wrap),
}

impl Structural {
    /// The arrow of `\xrightarrow` or `\xleftarrow`
    fn arrow(self) -> Option<&'static str> { return if let Structural::Arrow(a) = self { Some(a) } else { None }; }
    /// The face of a font command
    fn font(self) -> Option<Face> { return if let Structural::Font(f) = self { Some(f) } else { None }; }
    /// The siunitx command
    fn siunitx(self) -> Option<siunitx::Command> { return if let Structural::Siunitx(s) = self { Some(s) } else { None }; }
    /// What another command with one argument does with it
    fn wrap(self) -> Option<Wrap> { return if let Structural::OneArgument(w) = self { Some(w) } else { None }; }
}

/// What the command `name` does with its arguments, or `None` if it has none
fn structural_kind(name: &str) -> Option<Structural> {
    return Some(match name {
        "frac" | "f" | "dfrac" | "tfrac" | "cfrac" => Structural::Frac,
        "ifrac" => Structural::BevelledFrac,
        "sqrt" | "s" => Structural::Sqrt,
        "binom" | "dbinom" | "tbinom" => Structural::Binom,
        "stackrel" | "overset" => Structural::Over,
        "underset" => Structural::Under,
        "substack" | "eqalign" => Structural::Substack,
        "operatorname" => Structural::OperatorName,
        "bmod" => Structural::Bmod,
        "pmod" => Structural::Pmod,
        "mod" => Structural::Mod,
        "middle" => Structural::Middle,
        "mathop" => Structural::MathOp,
        "mbox" | "hbox" | "text" => Structural::Text,
        "overwrite" => Structural::Overwrite,
        "begin" => Structural::Begin,
        "left" => Structural::Left,
        "hspace" => Structural::Hspace,
        "xrightarrow" => Structural::Arrow("→"),
        "xleftarrow" => Structural::Arrow("←"),
        "genfrac" => Structural::Genfrac,
        "root" => Structural::Root,
        "color" | "textcolor" => Structural::Color,
        "ce" => Structural::Ce,
        "pu" => Structural::Pu,
        _ => return font_command(name).map(Structural::Font)
            .or_else(|| wrap_kind(name).map(Structural::OneArgument))
            .or_else(|| siunitx::command(name).map(Structural::Siunitx)),
    });
}

fn list(items: Vec<Expr>) -> Expr {
    match items.len() {
        0 => Expr::Row(vec![]),
        1 => items.into_iter().next().unwrap(),
        _ => Expr::Row(items),
    }
}

fn infix_frac(kind: Infix, num: Expr, den: Expr) -> Expr {
    let barless = matches!(kind, Infix::Atop | Infix::Choose | Infix::Brace | Infix::Brack);
    let frac = if barless {
        Expr::BinomFrac(Box::new(num), Box::new(den))
    } else {
        Expr::Frac(Box::new(num), Box::new(den))
    };
    let (open, close) = match kind {
        Infix::Choose => ("(", ")"),
        Infix::Brace => ("{", "}"),
        Infix::Brack => ("[", "]"),
        Infix::Over | Infix::Atop => return frac,
    };
    Expr::Row(vec![
        Expr::Operator(open.into()),
        frac,
        Expr::Operator(close.into()),
    ])
}

fn scripted(base: Expr, sub: Option<Expr>, sup: Option<Expr>, large: bool) -> Expr {
    match (sub, sup, large) {
        (Some(sub), Some(sup), true) => Expr::UnderOver(Box::new(base), Box::new(sub), Box::new(sup)),
        (Some(sub), None, true) => Expr::Under(Box::new(base), Box::new(sub)),
        (None, Some(sup), true) => Expr::Over(Box::new(base), Box::new(sup)),
        (Some(sub), Some(sup), false) => Expr::SubSup(Box::new(base), Box::new(sub), Box::new(sup)),
        (Some(sub), None, false) => Expr::Sub(Box::new(base), Box::new(sub)),
        (None, Some(sup), false) => Expr::Sup(Box::new(base), Box::new(sup)),
        (None, None, _) => base,
    }
}




fn enclose(notation: &str, body: Expr) -> Expr {
    Expr::Enclose {
        notation: notation.to_string(),
        body: Box::new(body),
    }
}

/// A font from a command or declaration
#[derive(Clone, Copy, PartialEq)]
enum Face {
    /// Identifiers are upright (`mathvariant="normal"`), and nothing else changes
    Upright,
    /// Letters, digits, and Greek letters are in this [`symbols::alphabet`]
    Alpha((u32, u32, u32)),
}



/// `expr` in `face`
fn apply_face(expr: Expr, face: Face) -> Expr {
    let Face::Alpha(alphabet) = face else {
        return expr.map_leaves(&|e| match e {
            Expr::Identifier(text) | Expr::StyledIdent { text, .. } => Expr::StyledIdent { text, mathvariant: "normal".into() },
            other => other,
        }, &|s| s);
    };
    let map = |s: &str| symbols::in_alphabet(s, alphabet);
    return expr.map_leaves(&|e| match e {
        Expr::Identifier(text) | Expr::StyledIdent { text, .. } => Expr::Identifier(map(&text)),
        Expr::Number(text) => Expr::Number(map(&text)),
        Expr::StyledNumber { text, mathvariant } => Expr::StyledNumber { text: map(&text), mathvariant },
        Expr::Operator(text) => Expr::Operator(map(&text)),
        Expr::Text(text) => Expr::Text(map(&text)),
        other => other,
    }, &|s| map(&s));
}

fn space_for_mu(mu: f64) -> char {
    if mu >= 14.0 {
        '\u{2003}'
    } else if mu >= 9.0 {
        '\u{2002}'
    } else if mu >= 4.5 {
        '\u{2004}'
    } else if mu >= 3.5 {
        '\u{205F}'
    } else if mu >= 2.0 {
        '\u{2009}'
    } else {
        '\u{200B}'
    }
}

fn mu_to_space(mu: f64) -> Expr {
    if mu < 2.0 {
        return Expr::Operator("\u{200B}".into());
    }
    let mu = mu.min(2160.0);
    if mu < 18.0 {
        return Expr::Operator(space_for_mu(mu).to_string());
    }
    let ems = (mu / 18.0).floor() as usize;
    let rem = mu - (ems as f64) * 18.0;
    let mut s = "\u{2003}".repeat(ems);
    if rem >= 2.0 {
        s.push(space_for_mu(rem));
    }
    Expr::Operator(s)
}

fn fence_spec(spec: &str) -> Option<String> {
    let t = spec.trim();
    if t.is_empty() || t == "." {
        return None;
    }
    Some(match t {
        "(" | ")" | "[" | "]" | "{" | "}" | "|" => t.to_string(),
        "\\{" | "\\lbrace" => "{".into(),
        "\\}" | "\\rbrace" => "}".into(),
        "\\lbrack" => "[".into(),
        "\\rbrack" => "]".into(),
        "\\vert" | "\\lvert" | "\\rvert" => "|".into(),
        "\\|" | "\\Vert" | "\\lVert" | "\\rVert" => "‖".into(),
        "\\langle" => "⟨".into(),
        "\\rangle" => "⟩".into(),
        other => other.trim_start_matches('\\').to_string(),
    })
}

fn thickness_is_zero(spec: &str) -> bool {
    let t = spec.trim();
    if t.is_empty() {
        return false;
    }
    let bytes = t.as_bytes();
    let mut i = 0;
    if bytes.first() == Some(&b'+') || bytes.first() == Some(&b'-') {
        i = 1;
    }
    let start = i;
    let mut saw_digit = false;
    let mut saw_dot = false;
    while i < bytes.len() && (bytes[i].is_ascii_digit() || (bytes[i] == b'.' && !saw_dot)) {
        if bytes[i].is_ascii_digit() {
            saw_digit = true;
        }
        if bytes[i] == b'.' {
            saw_dot = true;
        }
        i += 1;
    }
    saw_digit && t[start..i].parse::<f64>().unwrap_or(1.0) == 0.0
}

fn fence_frac(frac: Expr, left: Option<String>, right: Option<String>) -> Expr {
    match (left, right) {
        (None, None) => frac,
        (Some(open), close) => Expr::Fenced {
            open,
            close,
            body: Box::new(frac),
        },
        (None, Some(close)) => Expr::Row(vec![frac, Expr::Operator(close)]),
    }
}

fn takes_column_spec(env: &str) -> bool {
    matches!(
        env,
        "array" | "array*" | "subarray"
            | "alignat" | "alignat*" | "alignedat"
            | "xalignat" | "xalignat*" | "xxalignat" | "xxalignat*"
    )
}

/// Intent inferred from the environment name. A trailing `*` is the same environment.
fn table_intent(env: &str) -> Option<&'static str> {
    let name = env.strip_suffix('*').unwrap_or(env);
    match name {
        "array" | "pmatrix" | "bmatrix" | "matrix" | "smallmatrix" | "bpm" | "bbm" => {
            Some(":matrix")
        }
        "cases" => Some(":piecewise"),
        "align" | "alignat" | "flalign" | "xalignat" | "xxalignat" => {
            Some(":system-of-equations")
        }
        "eqnarray" => Some(":system-of-equations"),
        "gather" => Some(":lines"),
        _ => None,
    }
}

fn unwrap_equation(expr: Expr) -> Expr {
    match expr {
        Expr::Table {
            open: None,
            close: None,
            intent: _,
            mut rows,
        } if rows.len() == 1 && rows[0].len() == 1 => rows.pop().unwrap().pop().unwrap(),
        other => other,
    }
}

fn is_large(expr: &Expr) -> bool {
    match expr {
        Expr::Operator(s) if latex_symbols::is_limit_name(s) => true,
        Expr::Operator(s) => {
            s.chars().count() == 1 &&
                matches!(
                    s.chars().next().unwrap(),
                    '∑' | '∏' | '∐' | '∫' | '∬' | '∭' | '∮' | '∯' | '∰' | '⋀' | '⋁' | '⋂' | '⋃'
                        | '⨁' | '⨂' | '⨀'
                )
        }
        _ => false,
    }
}


fn is_ignored_command(name: &str) -> bool {
    matches!(
        name,
        "displaystyle" | "textstyle" | "scriptstyle" | "scriptscriptstyle"
            | "tiny" | "scriptsize" | "footnotesize" | "small" | "normalsize"
            | "large" | "Large" | "LARGE" | "huge" | "Huge"
            | "notag" | "nonumber"
    )
}

fn is_ignored_with_arg(name: &str) -> bool {
    matches!(name, "tag" | "label" | "ref" | "eqref" | "sisetup")
}

fn is_big_delim(name: &str) -> bool {
    matches!(
        name,
        "big" | "Big" | "bigg" | "Bigg"
            | "bigl" | "bigr" | "bigm"
            | "Bigl" | "Bigr" | "Bigm"
            | "biggl" | "biggr" | "biggm"
            | "Biggl" | "Biggr" | "Biggm"
    )
}

fn cmd_name_of(token: &str) -> String {
    let rest = token.strip_prefix('\\').unwrap_or(token);
    rest.chars().take_while(|c| c.is_ascii_alphabetic()).collect()
}

fn wrap_outer(outer: &str, body: Expr) -> Expr {
    match body {
        Expr::Enclose { notation, body } => Expr::Enclose {
            notation: format!("{outer} {notation}"),
            body,
        },
        other => Expr::Enclose {
            notation: outer.to_string(),
            body: Box::new(other),
        },
    }
}

fn wrap_inner(body: Expr, piece: &str) -> Expr {
    match body {
        Expr::Enclose { notation, body } => Expr::Enclose {
            notation: format!("{notation} {piece}"),
            body,
        },
        other => Expr::Enclose {
            notation: piece.to_string(),
            body: Box::new(other),
        },
    }
}

fn overwrite_notation(cmd: &str) -> String {
    match cmd {
        "senwline" => "updiagonalstrike",
        "neswline" => "downdiagonalstrike",
        "vline" => "verticalstrike",
        "hline" => "horizontalstrike",
        "nearrow" => "northeastarrow",
        "searrow" => "southeastarrow",
        "swarrow" => "southwestarrow",
        "nwarrow" => "northwestarrow",
        "uparrow" => "uparrow",
        "downarrow" => "downarrow",
        "longleftarrow" => "leftarrow",
        "longrightarrow" => "rightarrow",
        "updownarrow" => "updownarrow",
        "longleftrightarrow" => "leftrightarrow",
        "neswarrow" => "northeastsouthwestarrow",
        "nwsearrow" => "northwestsoutheastarrow",
        other => other,
    }
    .to_string()
}

fn matrix_fences(env: &str) -> (Option<String>, Option<String>) {
    match env {
        "pmatrix" | "bpm" => (Some("(".into()), Some(")".into())),
        "bmatrix" | "bbm" => (Some("[".into()), Some("]".into())),
        "vmatrix" | "bvm" => (Some("|".into()), Some("|".into())),
        "Vmatrix" | "bVm" => (Some("‖".into()), Some("‖".into())),
        "Bmatrix" | "bBm" => (Some("{".into()), Some("}".into())),
        "cases" => (Some("{".into()), None),
        "rcases" => (None, Some("}".into())),
        // `matrix`, `array`, `smallmatrix`, `split`, `align`, and `equation` are bare.
        _ => (None, None),
    }
}

/// Read LaTeX
pub(super) fn parse(input: &str) -> Result<Expr> {
    latex_symbols::ensure_latex_symbols_loaded()?;
    let text = Limited::new(input.to_string());
    let result = latex::math(&text, input.rfind("\\end"));
    if text.hit_limit() {
        return Ok(super::limit::as_text(input));
    }
    return result.map_err(|e| anyhow::anyhow!("{e}"));
}

#[cfg(test)]
mod tests {
    use super::super::Braille_to_MathML;

    /// A parse that reaches its step limit fails, and says so, instead of going on. It doesn't read this short input in three steps.
    #[test]
    fn step_limit_stops_the_parse() {
        let text = super::Limited::with_steps(r"\frac{a+b}{c}".to_string(), 3);
        let result = super::latex::math(&text, None);
        assert!(text.hit_limit());
        assert!(result.is_err());
        // With enough steps, the same input is read.
        let text = super::Limited::new(r"\frac{a+b}{c}".to_string());
        assert!(super::latex::math(&text, None).is_ok() && !text.hit_limit());
    }

    /// What the parser gives back for input that reached its step limit is the input as text
    #[test]
    fn input_past_the_limit_is_text() {
        assert_eq!(super::super::limit::as_text(r"\frac{a}").to_mathml(), r"<mtext>\frac{a}</mtext>");
    }

    fn mml(src: &str) -> String {
        Braille_to_MathML(src, "LaTeX").unwrap_or_else(|e| panic!("parse failed for {src:?}: {e}"))
    }

    /// `^` and `_` are always scripts. After something that isn't an item, such as `{}`, they have an empty base, and the
    /// atom after them follows (prescripts in the middle of an expression).
    #[test]
    fn scripts_after_empty_group() {
        assert_eq!(mml(r"x{}^2"), "<math><mrow><mi>x</mi><msup><mrow></mrow><mn>2</mn></msup></mrow></math>");
        assert_eq!(
            mml(r"y \to {}_7^{14}N"),
            "<math><mrow><mi>y</mi><mo>&#x2192;</mo><msubsup><mrow></mrow><mn>7</mn><mn>14</mn></msubsup><mi>N</mi></mrow></math>"
        );
        // `\_` and `\hat{}` are the characters
        assert!(!mml(r"a\_b").contains("<msub>"), "{}", mml(r"a\_b"));
    }

    #[test]
    fn longest_command_not_prefix() {
        // `\infty` is one symbol, not `\in` followed by `fty`.
        let out = mml(r"\infty");
        assert!(out.contains("&#x221E;") || out.contains("∞"), "{out}");
        assert!(!out.contains(">fty<"), "{out}");
    }

    #[test]
    fn not_equals_is_one_symbol() {
        let out = mml(r"\not=");
        assert!(out.contains("&#x2260;") || out.contains("≠"), "{out}");
    }

    #[test]
    fn unclosed_frac_does_not_fail() {
        // `\frac` is an empty fraction template, not two "missing char" slots.
        assert_eq!(
            mml(r"\frac"),
            "<math><mfrac><mrow></mrow><mrow></mrow></mfrac></math>"
        );
        // Numerator was typed; the open denominator is empty.
        assert_eq!(
            mml(r"\frac{x}{"),
            "<math><mfrac><mi>x</mi><mrow></mrow></mfrac></math>"
        );
        assert_eq!(
            mml(r"\frac{1"),
            "<math><mfrac><mn>1</mn><mrow></mrow></mfrac></math>"
        );
        // `2^` and `2^{` are a superscript with an empty exponent.
        assert_eq!(
            mml("2^"),
            "<math><msup><mn>2</mn><mrow></mrow></msup></math>"
        );
        assert_eq!(
            mml("2^{"),
            "<math><msup><mn>2</mn><mrow></mrow></msup></math>"
        );
        assert_eq!(
            mml("2_{"),
            "<math><msub><mn>2</mn><mrow></mrow></msub></math>"
        );
        assert_eq!(
            mml("2^{x"),
            "<math><msup><mn>2</mn><mi>x</mi></msup></math>"
        );
        crate::set_rules_dir(crate::abs_rules_dir_path()).unwrap();
        for src in [r"\frac", r"\frac{x}{"] {
            crate::set_mathml(mml(src)).unwrap_or_else(|e| panic!("{src}: {e}"));
            let speech = crate::get_spoken_text().unwrap();
            assert!(
                !speech.to_lowercase().contains("missing"),
                "{src} speech={speech}"
            );
        }
    }

    #[test]
    fn incomplete_scripts_roots_and_arrays_stay_open() {
        // An unstarted script, root, binomial, accent, fence, or array is an
        // empty slot. Nothing here is a "missing char" placeholder.
        let cases = [
            ("2_", "<math><msub><mn>2</mn><mrow></mrow></msub></math>"),
            (r"\sqrt", "<math><msqrt><mrow></mrow></msqrt></math>"),
            (r"\sqrt{", "<math><msqrt><mrow></mrow></msqrt></math>"),
            (r"\sqrt{x", "<math><msqrt><mi>x</mi></msqrt></math>"),
            (
                r"\sqrt[",
                "<math><mroot><mrow></mrow><mrow></mrow></mroot></math>",
            ),
            (
                r"\sqrt[3",
                "<math><mroot><mrow></mrow><mn>3</mn></mroot></math>",
            ),
            (
                r"\sqrt[3]{",
                "<math><mroot><mrow></mrow><mn>3</mn></mroot></math>",
            ),
            (
                r"\sqrt[3]{x",
                "<math><mroot><mi>x</mi><mn>3</mn></mroot></math>",
            ),
            (
                r"\binom",
                "<math><mrow><mo>(</mo><mfrac linethickness=\"0\"><mrow></mrow><mrow></mrow></mfrac><mo>)</mo></mrow></math>",
            ),
            (
                r"\binom{n}{",
                "<math><mrow><mo>(</mo><mfrac linethickness=\"0\"><mi>n</mi><mrow></mrow></mfrac><mo>)</mo></mrow></math>",
            ),
            (
                r"\hat",
                "<math><mover><mrow></mrow><mo>^</mo></mover></math>",
            ),
            (r"\left(", "<math><mo>(</mo></math>"),
            (r"\left(x", "<math><mrow><mo>(</mo><mi>x</mi></mrow></math>"),
            (
                r"\begin{pmatrix}",
                "<math><mrow><mo>(</mo><mtable intent=\":matrix\"><mtr><mtd><mrow></mrow></mtd></mtr></mtable><mo>)</mo></mrow></math>",
            ),
            (
                r"\begin{pmatrix} a &",
                "<math><mrow><mo>(</mo><mtable intent=\":matrix\"><mtr><mtd><mi>a</mi></mtd><mtd><mrow></mrow></mtd></mtr></mtable><mo>)</mo></mrow></math>",
            ),
            (
                r"\begin{pmatrix} a \\",
                "<math><mrow><mo>(</mo><mtable intent=\":matrix\"><mtr><mtd><mi>a</mi></mtd></mtr><mtr><mtd><mrow></mrow></mtd></mtr></mtable><mo>)</mo></mrow></math>",
            ),
            (
                r"\begin{array}{cc} a &",
                "<math><mtable intent=\":matrix\"><mtr><mtd><mi>a</mi></mtd><mtd><mrow></mrow></mtd></mtr></mtable></math>",
            ),
        ];
        for (src, expect) in cases {
            let out = mml(src);
            assert_eq!(out, expect, "{src}");
            assert!(!out.contains("FFFD"), "{src} -> {out}");
        }
    }

    #[test]
    fn office_symbol_aliases_reuse_existing_characters() {
        // Names from the Microsoft 365 list that spell a character MathCAT already emits
        // under another command. `\jmath` is the one new character (U+0237).
        let cases = [
            (r"\neq", "&#x2260;"),
            (r"\ne", "&#x2260;"),
            (r"\emptyset", "&#x2205;"),
            (r"\neg", "&#xAC;"),
            (r"\bot", "&#x22A5;"),
            (r"\prime", "&#x2032;"),
            (r"\omicron", "&#x3BF;"),
            (r"\varGamma", "&#x393;"),
            (r"\varOmega", "&#x3A9;"),
            (r"\diamond", "&#x22C4;"),
            (r"\Diamond", "&#x25C7;"),
            (r"\lozenge", "&#x25CA;"),
            (r"\blacklozenge", "&#x29EB;"),
            (r"\bigcirc", "&#x25EF;"),
            (r"\dagger", "&#x2020;"),
            (r"\ddagger", "&#x2021;"),
            (r"\hbar", "&#x210F;"),
            (r"\circlearrowleft", "&#x21BA;"),
            (r"\dashrightarrow", "&#x21E2;"),
            (r"\rightarrow", "&#x2192;"),
            (r"\rarr", "&#x2192;"),
            (r"\iddots", "&#x22F0;"),
            (r"\pvint", "&#x2A0D;"),
            (r"\dots", "&#x2026;"),
            (r"\dotsb", "&#x22EF;"),
            (r"\dotsc", "&#x2026;"),
            (r"\nleq", "&#x2270;"),
            (r"\ntriangleleft", "&#x22EA;"),
            (r"\doteqdot", "&#x2251;"),
            (r"\quad", "&#x2003;"),
            (r"\enspace", "&#x2002;"),
            (r"\medspace", "&#x205F;"),
            (r"\jmath", "&#x237;"),
            (r"\lbrace", "{"),
            (r"\lvert", "|"),
            (r"\lVert", "&#x2016;"),
        ];
        for (src, needle) in cases {
            let out = mml(src);
            assert!(out.contains(needle), "{src} -> {out}");
        }
        // `\neq` must not swallow the letters of a longer name, and `\not=` stays ≠.
        assert_eq!(mml(r"\neq"), mml(r"\not="));
        assert!(mml(r"\infty").contains("&#x221E;"), "{}", mml(r"\infty"));
        // `\rightarrow` is the same arrow as `\to`, and does not swallow `\rightarrowtail`.
        assert_eq!(mml(r"a \rightarrow b"), mml(r"a \to b"));
        assert!(mml(r"\rightarrowtail").contains("&#x21A3;"), "{}", mml(r"\rightarrowtail"));
        // `\Longrightarrow` is the same arrow as `\implies`. The lowercase long arrow stays separate.
        assert_eq!(mml(r"a \Longrightarrow b"), mml(r"a \implies b"));
        assert!(mml(r"\longrightarrow").contains("&#x27F6;"), "{}", mml(r"\longrightarrow"));
        assert!(mml(r"\Longleftarrow").contains("&#x27F8;"), "{}", mml(r"\Longleftarrow"));
    }

    #[test]
    fn commented_spellings_match_the_active_command() {
        // The forward template is unchanged. The commented name is the same character.
        let pairs = [
            (r"\leq", r"\le"),
            (r"\geq", r"\ge"),
            (r"\land", r"\wedge"),
            (r"\lor", r"\vee"),
            (r"\owns", r"\ni"),
            (r"\Box", r"\square"),
            (r"\verymuchless", r"\lll"),
            (r"\verymuchgreater", r"\ggg"),
            (r"\i", r"\imath"),
        ];
        for (alias, active) in pairs {
            assert_eq!(mml(alias), mml(active), "{alias}");
        }
        // Both characters use `\setminus` in the rules. The later one wins, so
        // `\smallsetminus` is what still reaches U+2216.
        assert_eq!(mml(r"\smallsetminus"), "<math><mo>&#x2216;</mo></math>");
        assert_eq!(mml(r"\setminus"), "<math><mo>&#x29F5;</mo></math>");
        // A one-letter alias must not swallow a longer command.
        let fenced = mml(r"\left(x\right)");
        assert!(
            fenced.contains("<mo>(</mo>") &&
                fenced.contains("<mi>x</mi>") &&
                fenced.contains("<mo>)</mo>"),
            "{fenced}"
        );
        assert!(mml(r"\infty").contains("&#x221E;"), "{}", mml(r"\infty"));
        assert!(mml(r"\vee").contains("&#x2228;"), "{}", mml(r"\vee"));
        assert!(mml(r"\geqq").contains("&#x2267;"), "{}", mml(r"\geqq"));
        assert_eq!(mml(r"{\rm x}"), "<math><mi mathvariant=\"normal\">x</mi></math>");
    }

    #[test]
    fn spacing_commands_and_short_names() {
        // `\,` is a thin space here. The forward template for U+201A stays `\,`.
        let thin = mml(r"a\,b");
        assert!(thin.contains("&#x2009;"), "{thin}");
        assert!(mml(r"a\!b").contains("&#x200B;"));
        assert!(mml(r"a\:b").contains("&#x205F;"));
        assert!(mml(r"a\;b").contains("&#x2004;"));
        assert!(mml("~").contains("&#xA0;"));
        // `~p` is still the short name for pi, not a space plus p.
        assert_eq!(mml("~p"), mml(r"\pi"));
        assert!(mml(r"\qquad").contains("&#x2003;&#x2003;"));
        assert!(mml(r"\arg").contains("<mi>arg</mi>"));
        let lim = mml(r"\varinjlim_n");
        assert!(lim.contains("<munder>"), "{lim}");
        assert!(lim.contains("varinjlim"), "{lim}");
    }

    #[test]
    fn ignored_commands_leave_the_math() {
        // Style, size, tags, and delimiter grades are accepted and dropped.
        assert_eq!(mml(r"\displaystyle x"), mml("x"));
        assert_eq!(mml(r"\Large x"), mml("x"));
        assert_eq!(mml(r"\tag{1}x"), mml("x"));
        assert_eq!(mml(r"\label{eq}x"), mml("x"));
        assert_eq!(mml(r"\notag x"), mml("x"));
        assert_eq!(mml(r"\bigl("), mml("("));
        assert_eq!(mml(r"\Biggr)"), mml(")"));
    }

    #[test]
    fn fraction_accent_and_font_commands() {
        assert_eq!(mml(r"\dfrac{1}{2}"), mml(r"\frac{1}{2}"));
        assert_eq!(mml(r"\cfrac[l]{1}{2}"), mml(r"\frac{1}{2}"));
        assert_eq!(mml(r"\tbinom{n}{k}"), mml(r"\binom{n}{k}"));
        let skewed = mml(r"\ifrac{1}{2}");
        assert!(skewed.contains("bevelled=\"true\""), "{skewed}");
        assert!(skewed.contains("<mn>1</mn>"), "{skewed}");
        let hat = mml(r"\widehat{x}");
        assert!(hat.contains("<mover>"), "{hat}");
        assert!(hat.contains("<mo>^</mo>"), "{hat}");
        assert_eq!(mml(r"\stackrel{a}{b}"), mml(r"\overset{a}{b}"));
        let under = mml(r"\underrightarrow{x}");
        assert!(under.contains("<munder>"), "{under}");
        // Bold x is U+1D431. Upright x keeps ASCII and mathvariant.
        assert!(mml(r"\mathbf{x}").contains("&#x1D431;"));
        assert!(mml(r"\mathrm{x}").contains("mathvariant=\"normal\">x</mi>"));
        // Script B is the BMP hole U+212C, not the unassigned slot.
        assert!(mml(r"\mathcal{B}").contains("&#x212C;"));
        assert!(mml(r"\mathbb{R}").contains("&#x211D;"));
        assert!(mml(r"\mathfrak{g}").contains("&#x1D524;"));
        assert!(mml(r"\mathbf{\alpha}").contains("&#x1D6C2;"));
        assert!(mml(r"\mbox{hi}").contains("<mtext>hi</mtext>"));
    }

    #[test]
    fn enclose_limits_mod_and_substack() {
        assert!(mml(r"\cancel{x}").contains("notation=\"updiagonalstrike\""));
        assert!(mml(r"\bcancel{x}").contains("notation=\"downdiagonalstrike\""));
        let cross = mml(r"\xcancel{x}");
        assert!(
            cross.contains("notation=\"updiagonalstrike downdiagonalstrike\""),
            "{cross}"
        );
        assert!(mml(r"\phantom{x}").contains("notation=\"phantom\""));
        assert!(mml(r"\fbox{x}").contains("notation=\"box\""));
        let nolimits = mml(r"\sum\nolimits_i");
        assert!(nolimits.contains("<msub>"), "{nolimits}");
        assert!(!nolimits.contains("<munder>"), "{nolimits}");
        let forced = mml(r"x\limits_i");
        assert!(forced.contains("<munder>"), "{forced}");
        let op = mml(r"\mathop{x}_i^n");
        assert!(op.contains("<munderover>"), "{op}");
        assert_eq!(mml(r"\mathrel{=}"), mml("="));
        assert!(mml(r"\operatorname{sin}").contains("<mi>sin</mi>"));
        let lim = mml(r"\operatorname{lim}_n");
        assert!(lim.contains("<munder>"), "{lim}");
        let pmod = mml(r"\pmod{2}");
        assert!(pmod.contains("<mo>(</mo>"), "{pmod}");
        assert!(pmod.contains(">mod</mi>"), "{pmod}");
        assert!(pmod.contains("<mn>2</mn>"), "{pmod}");
        assert!(mml(r"a \bmod b").contains(">mod</mi>"));
        let stack = mml(r"\substack{a \\ b}");
        assert!(stack.contains("<mtable>"), "{stack}");
        assert_eq!(stack.matches("<mtr>").count(), 2, "{stack}");
        let sub = mml(r"\begin{subarray}{c} a \\ b \end{subarray}");
        assert_eq!(sub.matches("<mtr>").count(), 2, "{sub}");
        let mid = mml(r"\left( a \middle| b \right)");
        assert!(mid.contains("<mo>(</mo>"), "{mid}");
        assert!(mid.contains("<mo>|</mo>"), "{mid}");
        assert!(mid.contains("<mo>)</mo>"), "{mid}");
    }

    #[test]
    fn ms_alias_does_not_eat_a_longer_command() {
        // A shorter alias must stop at a letter boundary. `\ne` is ≠, `\neg` is ¬,
        // and `\nleq` is not the existing `\nless`.
        assert_eq!(mml(r"\neg"), "<math><mo>&#xAC;</mo></math>");
        assert_eq!(mml(r"\nleq"), "<math><mo>&#x2270;</mo></math>");
        assert_eq!(mml(r"\ngeq"), "<math><mo>&#x2271;</mo></math>");
        assert_eq!(mml(r"\nsim"), "<math><mo>&#x2241;</mo></math>");
        assert_eq!(mml(r"\ncong"), "<math><mo>&#x2247;</mo></math>");
        assert_eq!(mml(r"\dots"), "<math><mi>&#x2026;</mi></math>");
        assert_eq!(mml(r"\dotsb"), "<math><mi>&#x22EF;</mi></math>");
        assert_eq!(mml(r"\dotsm"), "<math><mi>&#x22EF;</mi></math>");
        assert_eq!(mml(r"\dotso"), "<math><mi>&#x2026;</mi></math>");
        assert_eq!(mml(r"\quad"), "<math><mo>&#x2003;</mo></math>");
        assert_eq!(
            mml(r"\qquad"),
            "<math><mo>&#x2003;&#x2003;</mo></math>"
        );
        assert_eq!(mml(r"\thickspace"), "<math><mo>&#x2004;</mo></math>");
        assert_eq!(mml(r"\jmath"), "<math><mi>&#x237;</mi></math>");
    }

    #[test]
    fn ms_fences_and_greek_aliases() {
        // Fence names are the same glyphs as the ASCII fences, including inside `\left`.
        assert_eq!(
            mml(r"\left\lbrace x \right\rbrace"),
            "<math><mrow><mo>{</mo><mi>x</mi><mo>}</mo></mrow></math>"
        );
        assert_eq!(
            mml(r"\left\lvert x \right\rvert"),
            "<math><mrow><mo>|</mo><mi>x</mi><mo>|</mo></mrow></math>"
        );
        assert_eq!(
            mml(r"\left\lVert x \right\|"),
            "<math><mrow><mo>&#x2016;</mo><mi>x</mi><mo>&#x2016;</mo></mrow></math>"
        );
        assert_eq!(mml(r"\lbrack"), "<math><mo>[</mo></math>");
        assert_eq!(mml(r"\rbrack"), "<math><mo>]</mo></math>");
        assert_eq!(mml(r"\varDelta"), "<math><mi>&#x394;</mi></math>");
        assert_eq!(mml(r"\varPhi"), "<math><mi>&#x3A6;</mi></math>");
        assert_eq!(mml(r"\circlearrowright"), "<math><mo>&#x21BB;</mo></math>");
        assert_eq!(mml(r"\dashleftarrow"), "<math><mo>&#x21E0;</mo></math>");
        assert_eq!(mml(r"\ntriangleright"), "<math><mo>&#x22EB;</mo></math>");
        assert_eq!(mml(r"\ntrianglelefteq"), "<math><mo>&#x22EC;</mo></math>");
        assert_eq!(mml(r"\ntrianglerighteq"), "<math><mo>&#x22ED;</mo></math>");
    }

    #[test]
    fn ms_spacing_and_dropped_commands() {
        // Punctuation spaces and the commands Office parses and then discards.
        assert_eq!(
            mml(r"a\ b"),
            "<math><mrow><mi>a</mi><mo> </mo><mi>b</mi></mrow></math>"
        );
        assert_eq!(mml(r"a\space b"), mml(r"a\ b"));
        assert_eq!(mml(r"\textstyle x"), "<math><mi>x</mi></math>");
        assert_eq!(mml(r"\scriptstyle x"), "<math><mi>x</mi></math>");
        assert_eq!(mml(r"\scriptsize x"), "<math><mi>x</mi></math>");
        assert_eq!(mml(r"\Huge x"), "<math><mi>x</mi></math>");
        assert_eq!(mml(r"\eqref{1}x"), "<math><mi>x</mi></math>");
        assert_eq!(mml(r"\ref{1}x"), "<math><mi>x</mi></math>");
        assert_eq!(mml(r"\nonumber x"), "<math><mi>x</mi></math>");
        assert_eq!(mml(r"\bigm|"), "<math><mo>|</mo></math>");
        assert_eq!(mml(r"\Bigl("), "<math><mo>(</mo></math>");
    }

    #[test]
    fn ms_fraction_aliases_match_frac_and_binom() {
        // Size and alignment on these names are not stored. `\ifrac` is bevelled.
        let frac = "<math><mfrac><mn>1</mn><mn>2</mn></mfrac></math>";
        assert_eq!(mml(r"\tfrac{1}{2}"), frac);
        assert_eq!(mml(r"\cfrac[r]{1}{2}"), frac);
        assert_eq!(
            mml(r"\dfrac"),
            "<math><mfrac><mrow></mrow><mrow></mrow></mfrac></math>"
        );
        assert_eq!(mml(r"\dbinom{n}{k}"), mml(r"\binom{n}{k}"));
        assert_eq!(
            mml(r"\ifrac{1}{2}"),
            "<math><mfrac bevelled=\"true\"><mn>1</mn><mn>2</mn></mfrac></math>"
        );
    }

    #[test]
    fn ms_accents_are_over_or_under() {
        // One argument, same shape as `\hat` and `\overline`.
        assert_eq!(
            mml(r"\widetilde{x}"),
            "<math><mover><mi>x</mi><mo>~</mo></mover></math>"
        );
        assert_eq!(
            mml(r"\check{x}"),
            "<math><mover><mi>x</mi><mo>&#x2C7;</mo></mover></math>"
        );
        assert_eq!(
            mml(r"\acute{x}"),
            "<math><mover><mi>x</mi><mo>&#xB4;</mo></mover></math>"
        );
        assert_eq!(
            mml(r"\grave{x}"),
            "<math><mover><mi>x</mi><mo>`</mo></mover></math>"
        );
        assert_eq!(
            mml(r"\breve{x}"),
            "<math><mover><mi>x</mi><mo>&#x2D8;</mo></mover></math>"
        );
        assert_eq!(
            mml(r"\bar{x}"),
            "<math><mover><mi>x</mi><mo>&#xAF;</mo></mover></math>"
        );
        assert_eq!(
            mml(r"\mathring{x}"),
            "<math><mover><mi>x</mi><mo>&#x2DA;</mo></mover></math>"
        );
        assert_eq!(
            mml(r"\dddot{x}"),
            "<math><mover><mi>x</mi><mo>...</mo></mover></math>"
        );
        assert_eq!(
            mml(r"\ddddot{x}"),
            "<math><mover><mi>x</mi><mo>....</mo></mover></math>"
        );
        assert_eq!(
            mml(r"\overrightarrow{x}"),
            "<math><mover><mi>x</mi><mo>&#x2192;</mo></mover></math>"
        );
        assert_eq!(
            mml(r"\overleftarrow{x}"),
            "<math><mover><mi>x</mi><mo>&#x2190;</mo></mover></math>"
        );
        assert_eq!(
            mml(r"\overleftrightarrow{x}"),
            "<math><mover><mi>x</mi><mo>&#x2194;</mo></mover></math>"
        );
        assert_eq!(
            mml(r"\underleftarrow{x}"),
            "<math><munder><mi>x</mi><mo>&#x2190;</mo></munder></math>"
        );
        assert_eq!(
            mml(r"\underleftrightarrow{x}"),
            "<math><munder><mi>x</mi><mo>&#x2194;</mo></munder></math>"
        );
    }

    #[test]
    fn ms_font_commands_map_letters() {
        // Letters move into the math alphanumeric block. Upright roman stays ASCII.
        // Script B and double-struck Z use the BMP holes.
        assert_eq!(mml(r"\mathit{x}"), "<math><mi>&#x1D465;</mi></math>");
        assert_eq!(mml(r"\mathsf{A}"), "<math><mi>&#x1D5A0;</mi></math>");
        assert_eq!(mml(r"\mathtt{A}"), "<math><mi>&#x1D670;</mi></math>");
        assert_eq!(mml(r"\Bbb{Z}"), "<math><mi>&#x2124;</mi></math>");
        assert_eq!(mml(r"\mathscr{B}"), "<math><mi>&#x212C;</mi></math>");
        assert_eq!(mml(r"\boldsymbol{x}"), "<math><mi>&#x1D499;</mi></math>");
        assert_eq!(mml(r"\bm{x}"), mml(r"\boldsymbol{x}"));
        assert_eq!(
            mml(r"\mathrm{sin}"),
            "<math><mi mathvariant=\"normal\">sin</mi></math>"
        );
        assert_eq!(mml(r"\textrm{x}"), mml(r"\mathrm{x}"));
        assert_eq!(mml(r"\textnormal{x}"), mml(r"\mathrm{x}"));
        assert_eq!(mml(r"\textbf{x}"), mml(r"\mathbf{x}"));
        assert_eq!(mml(r"\textit{x}"), mml(r"\mathit{x}"));
        assert_eq!(mml(r"\emph{x}"), mml(r"\mathit{x}"));
        assert_eq!(mml(r"\textsf{A}"), mml(r"\mathsf{A}"));
        assert_eq!(mml(r"\texttt{A}"), mml(r"\mathtt{A}"));
        assert_eq!(mml(r"\hbox{hi}"), "<math><mtext>hi</mtext></math>");
    }

    #[test]
    fn ms_operators_limits_and_enclose() {
        // New operator names. Limit names take the script below the name.
        assert_eq!(
            mml(r"\injlim_n"),
            "<math><munder><mo>injlim</mo><mi>n</mi></munder></math>"
        );
        assert_eq!(
            mml(r"\projlim_n"),
            "<math><munder><mo>projlim</mo><mi>n</mi></munder></math>"
        );
        assert_eq!(
            mml(r"\varprojlim_n"),
            "<math><munder><mo>varprojlim</mo><mi>n</mi></munder></math>"
        );
        assert_eq!(
            mml(r"\varliminf_n"),
            "<math><munder><mo>varliminf</mo><mi>n</mi></munder></math>"
        );
        assert_eq!(
            mml(r"\varlimsup_n"),
            "<math><munder><mo>varlimsup</mo><mi>n</mi></munder></math>"
        );
        assert_eq!(
            mml(r"\mod{2}"),
            "<math><mrow><mi>mod</mi><mo>&#xA0;</mo><mn>2</mn></mrow></math>"
        );
        assert_eq!(
            mml(r"\hphantom{x}"),
            "<math><menclose notation=\"hphantom\"><mi>x</mi></menclose></math>"
        );
        assert_eq!(
            mml(r"\vphantom{x}"),
            "<math><menclose notation=\"vphantom\"><mi>x</mi></menclose></math>"
        );
        assert_eq!(mml(r"\framebox{x}"), mml(r"\boxed{x}"));
        assert_eq!(
            mml(r"\mathop{\sum}_i"),
            "<math><munder><mo>&#x2211;</mo><mi>i</mi></munder></math>"
        );
    }

    #[test]
    fn group1_lengths_map_to_unicode_spaces() {
        // 1 em = 18 mu. Whole ems are U+2003; the remainder uses the same spaces as `\,`.
        assert_eq!(mml(r"\mkern18mu"), "<math><mo>&#x2003;</mo></math>");
        assert_eq!(mml(r"\mskip 20mu"), "<math><mo>&#x2003;&#x2009;</mo></math>");
        assert_eq!(mml(r"\hspace{0.5em}"), "<math><mo>&#x2002;</mo></math>");
        assert_eq!(mml(r"\mkern5mu"), "<math><mo>&#x2004;</mo></math>");
        assert_eq!(mml(r"\mkern4mu"), "<math><mo>&#x205F;</mo></math>");
        assert_eq!(mml(r"\mkern3mu"), "<math><mo>&#x2009;</mo></math>");
        assert_eq!(mml(r"\mkern0mu"), "<math><mo>&#x200B;</mo></math>");
        assert_eq!(mml(r"\mkern-2mu"), "<math><mo>&#x200B;</mo></math>");
        assert_eq!(
            mml(r"a\mkern18mu b"),
            "<math><mrow><mi>a</mi><mo>&#x2003;</mo><mi>b</mi></mrow></math>"
        );
    }

    #[test]
    fn group1_declaration_fonts_last_until_the_group_ends() {
        // `\bf` / `\it` apply to later letters. An explicit `\mathbf` ignores the outer face.
        assert_eq!(mml(r"{\bf x}"), "<math><mi>&#x1D431;</mi></math>");
        assert_eq!(mml(r"{\rm x}"), "<math><mi mathvariant=\"normal\">x</mi></math>");
        assert_eq!(mml(r"\cal B"), "<math><mi>&#x212C;</mi></math>");
        assert_eq!(mml(r"\frak A"), "<math><mi>&#x1D504;</mi></math>");
        assert_eq!(mml(r"\sf A"), "<math><mi>&#x1D5A0;</mi></math>");
        assert_eq!(mml(r"\tt A"), "<math><mi>&#x1D670;</mi></math>");
        assert_eq!(mml(r"{\bf 2}"), "<math><mn>&#x1D7D0;</mn></math>");
        assert_eq!(
            mml(r"{\bf x\it y}"),
            "<math><mrow><mi>&#x1D431;</mi><mi>&#x1D466;</mi></mrow></math>"
        );
        assert_eq!(
            mml(r"{{\bf x}y}"),
            "<math><mrow><mi>&#x1D431;</mi><mi>y</mi></mrow></math>"
        );
        assert_eq!(mml(r"{\it \mathbf{x}}"), "<math><mi>&#x1D431;</mi></math>");
        assert_eq!(
            mml(r"{\bf \mathrm{x}}"),
            "<math><mi mathvariant=\"normal\">x</mi></math>"
        );
    }

    #[test]
    fn stray_close_brace_in_table() {
        // A stray `}` in a table used to add empty rows forever (#1204). With an `\end` still to come,
        // it is kept as an operator in its cell, as it would be outside a table.
        assert_eq!(
            mml(r"\begin{matrix} a} \end{matrix}"),
            "<math><mtable intent=\":matrix\"><mtr><mtd><mrow><mi>a</mi><mo>}</mo></mrow></mtd></mtr></mtable></math>"
        );
        assert_eq!(
            mml(r"\begin{aligned} a} b} c} \end{aligned}"),
            "<math><mtable><mtr><mtd><mrow><mi>a</mi><mo>}</mo><mi>b</mi><mo>}</mo><mi>c</mi><mo>}</mo></mrow></mtd></mtr></mtable></math>"
        );
        assert_eq!(
            mml(r"\begin{cases} a & b} \\ c \end{cases}"),
            "<math><mrow><mo>{</mo><mtable intent=\":piecewise\"><mtr><mtd><mi>a</mi></mtd><mtd><mrow><mi>b</mi><mo>}</mo></mrow></mtd></mtr><mtr><mtd><mi>c</mi></mtd></mtr></mtable></mrow></math>"
        );
        // ... including one that starts a row.
        assert_eq!(
            mml(r"\begin{matrix} a \\ } \end{matrix}"),
            "<math><mtable intent=\":matrix\"><mtr><mtd><mi>a</mi></mtd></mtr><mtr><mtd><mo>}</mo></mtd></mtr></mtable></math>"
        );
        // With no `\end` to come, the `}` closes a group the table is in, so the table ends there.
        assert_eq!(
            mml(r"\frac{\begin{matrix} a }{b}"),
            "<math><mfrac><mtable intent=\":matrix\"><mtr><mtd><mi>a</mi></mtd></mtr></mtable><mi>b</mi></mfrac></math>"
        );
    }

    #[test]
    fn group1_fences_tables_arrows_and_roots() {
        // Bra/ket, double brackets, case fences, equation as a single cell, and `\root`.
        assert_eq!(
            mml(r"\bra{x}"),
            "<math><mrow><mo>&#x27E8;</mo><mi>x</mi><mo>&#x2223;</mo></mrow></math>"
        );
        assert_eq!(
            mml(r"\ket{x}"),
            "<math><mrow><mo>&#x2223;</mo><mi>x</mi><mo>&#x27E9;</mo></mrow></math>"
        );
        assert_eq!(mml(r"[\!["), "<math><mo>&#x27E6;</mo></math>");
        assert_eq!(mml(r"]\!]"), "<math><mo>&#x27E7;</mo></math>");
        assert_eq!(mml(r"\lbrack\!\lbrack"), mml(r"[\!["));
        assert_eq!(
            mml(r"\left[\![ x \right]\!]"),
            "<math><mrow><mo>&#x27E6;</mo><mi>x</mi><mo>&#x27E7;</mo></mrow></math>"
        );
        assert_eq!(
            mml(r"\begin{matrix} a \cr b \end{matrix}"),
            "<math><mtable intent=\":matrix\"><mtr><mtd><mi>a</mi></mtd></mtr><mtr><mtd><mi>b</mi></mtd></mtr></mtable></math>"
        );
        // `\\` before a letter is still a row break, not a stray backslash.
        assert_eq!(
            mml(r"\begin{array}{cc}a&b\\c&d\end{array}"),
            "<math><mtable intent=\":matrix\"><mtr><mtd><mi>a</mi></mtd><mtd><mi>b</mi></mtd></mtr><mtr><mtd><mi>c</mi></mtd><mtd><mi>d</mi></mtd></mtr></mtable></math>"
        );
        assert_eq!(
            mml(r"\begin{cases} a & b \end{cases}"),
            "<math><mrow><mo>{</mo><mtable intent=\":piecewise\"><mtr><mtd><mi>a</mi></mtd><mtd><mi>b</mi></mtd></mtr></mtable></mrow></math>"
        );
        assert_eq!(
            mml(r"\begin{rcases} a \end{rcases}"),
            "<math><mrow><mtable><mtr><mtd><mi>a</mi></mtd></mtr></mtable><mo>}</mo></mrow></math>"
        );
        assert_eq!(mml(r"\begin{equation} x \end{equation}"), "<math><mi>x</mi></math>");
        assert_eq!(mml(r"\begin{equation*} x \end{equation*}"), mml("x"));
        assert_eq!(
            mml(r"\begin{alignat}{2} a & b \end{alignat}"),
            "<math><mtable intent=\":system-of-equations\"><mtr><mtd><mi>a</mi></mtd><mtd><mi>b</mi></mtd></mtr></mtable></math>"
        );
        assert_eq!(
            mml(r"\begin{smallmatrix} a \end{smallmatrix}"),
            "<math><mtable intent=\":matrix\"><mtr><mtd><mi>a</mi></mtd></mtr></mtable></math>"
        );
        assert_eq!(
            mml(r"\eqalign{a & b \cr c}"),
            "<math><mtable><mtr><mtd><mi>a</mi></mtd><mtd><mi>b</mi></mtd></mtr><mtr><mtd><mi>c</mi></mtd></mtr></mtable></math>"
        );
        assert_eq!(
            mml(r"\xrightarrow{n}"),
            "<math><mover><mo>&#x2192;</mo><mi>n</mi></mover></math>"
        );
        assert_eq!(
            mml(r"\xrightarrow[a]{b}"),
            "<math><munderover><mo>&#x2192;</mo><mi>a</mi><mi>b</mi></munderover></math>"
        );
        assert_eq!(
            mml(r"\xleftarrow[a]{}"),
            "<math><munder><mo>&#x2190;</mo><mi>a</mi></munder></math>"
        );
        assert_eq!(
            mml(r"\genfrac{(}{)}{0pt}{}{n}{k}"),
            "<math><mrow><mo>(</mo><mfrac linethickness=\"0\"><mi>n</mi><mi>k</mi></mfrac><mo>)</mo></mrow></math>"
        );
        assert_eq!(
            mml(r"\genfrac{}{}{}{}{1}{2}"),
            "<math><mfrac><mn>1</mn><mn>2</mn></mfrac></math>"
        );
        assert_eq!(
            mml(r"\root 3 \of {x}"),
            "<math><mroot><mi>x</mi><mn>3</mn></mroot></math>"
        );
        assert_eq!(mml(r"\color{red}{x}"), mml("x"));
        assert_eq!(mml(r"\textcolor{#FF0000}{x+1}"), mml("x+1"));
        assert_eq!(mml(r"\color{blue}x"), mml("x"));
    }

    #[test]
    fn infix_fractions_are_scoped_to_the_group() {
        // The keyword splits the group. A second keyword splits the denominator.
        assert_eq!(
            mml(r"{a \over b}"),
            "<math><mfrac><mi>a</mi><mi>b</mi></mfrac></math>"
        );
        assert_eq!(
            mml(r"a \over b"),
            "<math><mfrac><mi>a</mi><mi>b</mi></mfrac></math>"
        );
        assert_eq!(mml(r"{a \choose b}"), mml(r"\binom{a}{b}"));
        assert_eq!(
            mml(r"{a \choose b}c"),
            "<math><mrow><mrow><mo>(</mo><mfrac linethickness=\"0\"><mi>a</mi><mi>b</mi></mfrac><mo>)</mo></mrow><mi>c</mi></mrow></math>"
        );
        assert_eq!(
            mml(r"{a \choose bc}"),
            "<math><mrow><mo>(</mo><mfrac linethickness=\"0\"><mi>a</mi><mrow><mi>b</mi><mi>c</mi></mrow></mfrac><mo>)</mo></mrow></math>"
        );
        assert_eq!(
            mml(r"{a \atop b}"),
            "<math><mfrac linethickness=\"0\"><mi>a</mi><mi>b</mi></mfrac></math>"
        );
        assert_eq!(
            mml(r"{n \brace k}"),
            "<math><mrow><mo>{</mo><mfrac linethickness=\"0\"><mi>n</mi><mi>k</mi></mfrac><mo>}</mo></mrow></math>"
        );
        assert_eq!(
            mml(r"{n \brack k}"),
            "<math><mrow><mo>[</mo><mfrac linethickness=\"0\"><mi>n</mi><mi>k</mi></mfrac><mo>]</mo></mrow></math>"
        );
        assert_eq!(mml(r"{a \over b \over c}"), mml(r"{a \over {b \over c}}"));
        assert_eq!(
            mml(r"\buildrel a \over x"),
            "<math><mover><mi>x</mi><mi>a</mi></mover></math>"
        );
        assert_eq!(
            mml(r"{\buildrel a \over x}c"),
            "<math><mrow><mover><mi>x</mi><mi>a</mi></mover><mi>c</mi></mrow></math>"
        );
        // `\overline` is still one accent, not `\over` plus `line`.
        assert_eq!(
            mml(r"\overline{x}"),
            "<math><mover><mi>x</mi><mo>&#x2015;</mo></mover></math>"
        );
    }

    #[test]
    fn cd_arrows_are_only_inside_the_environment() {
        // `@>>>` is an arrow in `CD`. The same text in a matrix is ordinary characters.
        assert_eq!(
            mml(r"\begin{CD} A @>>> B \end{CD}"),
            "<math><mtable><mtr><mtd><mrow><mi>A</mi><mo>&#x2192;</mo><mi>B</mi></mrow></mtd></mtr></mtable></math>"
        );
        assert_eq!(
            mml(r"\begin{CD} A & @>>> & B \\ @VVV & @AAA & @<<< \end{CD}"),
            "<math><mtable><mtr><mtd><mi>A</mi></mtd><mtd><mo>&#x2192;</mo></mtd><mtd><mi>B</mi></mtd></mtr><mtr><mtd><mo>&#x2193;</mo></mtd><mtd><mo>&#x2191;</mo></mtd><mtd><mo>&#x2190;</mo></mtd></mtr></mtable></math>"
        );
        assert_eq!(
            mml(r"\begin{CD} @>>>> \end{CD}"),
            "<math><mtable><mtr><mtd><mo>&#x2192;</mo></mtd></mtr></mtable></math>"
        );
        assert!(!mml(r"@>>>").contains("&#x2192;"), "{}", mml(r"@>>>"));
        assert!(!mml(r"\begin{matrix} @>>> \end{matrix}").contains("&#x2192;"));
    }

    #[test]
    fn environment_tables_carry_intent() {
        // The environment name sets `intent`. A trailing `*` is the same environment.
        let cases = [
            (r"\begin{bmatrix} a \end{bmatrix}", ":matrix"),
            (r"\begin{align*} a \end{align*}", ":system-of-equations"),
            (r"\begin{flalign} a \end{flalign}", ":system-of-equations"),
            (r"\begin{xalignat}{1} a \end{xalignat}", ":system-of-equations"),
            (r"\begin{xxalignat}{1} a \end{xxalignat}", ":system-of-equations"),
            (r"\begin{eqnarray} a \end{eqnarray}", ":system-of-equations"),
            (r"\begin{eqnarray*} a \end{eqnarray*}", ":system-of-equations"),
            (r"\begin{gather} a \\ b \end{gather}", ":lines"),
            (r"\begin{gather*} a \end{gather*}", ":lines"),
        ];
        for (src, intent) in cases {
            let out = mml(src);
            assert!(
                out.contains(&format!("<mtable intent=\"{intent}\">")),
                "{src} -> {out}"
            );
            assert!(!out.contains("<mn>1</mn>"), "{src} -> {out}");
        }
    }
}
