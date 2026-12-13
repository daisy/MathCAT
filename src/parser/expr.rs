//! Shared presentation AST for braille / ASCIIMath → MathML (UEB, Nemeth, ASCIIMath).

#![allow(clippy::needless_return)]
#![allow(non_snake_case)]
#![cfg_attr(not(feature = "from-braille"), allow(dead_code))]

// --- AST --------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expr {
    Number(String),
    /// `<mn mathvariant="…">` when no Unicode math-alphanumeric form exists (e.g. script digits).
    StyledNumber {
        text: String,
        mathvariant: String,
    },
    /// Identifier text (Latin or Greek letter(s), possibly multi-letter).
    Identifier(String),
    /// `<mi mathvariant="…">` when the letters stay in ASCII (upright `\mathrm`).
    StyledIdent {
        text: String,
        mathvariant: String,
    },
    /// Operator / punctuation character(s) for `<mo>`.
    Operator(String),
    /// `<mo mathvariant="…">` for an operator in a typeform, for example the Nemeth bold equals sign `⠸⠨⠅`.
    StyledOperator {
        text: String,
        mathvariant: String,
    },
    /// The `:` in a time (3:30). Canonicalization makes a plain `:` between numbers a ratio.
    TimeColon,
    /// Horizontal list (implicit `<mrow>` when length ≠ 1).
    Row(Vec<Expr>),
    /// Braille grouping `⠣…⠜` (not printed as fences). Scripts/accents bind to the
    /// whole group rather than peeling the last row child.
    Group(Box<Expr>),
    Sup(Box<Expr>, Box<Expr>),
    Sub(Box<Expr>, Box<Expr>),
    SubSup(Box<Expr>, Box<Expr>, Box<Expr>),
    Frac(Box<Expr>, Box<Expr>),
    /// Binomial / line-less fraction: `<mfrac linethickness="0">`
    BinomFrac(Box<Expr>, Box<Expr>),
    /// Skewed fraction: `<mfrac bevelled="true">` (`\ifrac`).
    BevelledFrac(Box<Expr>, Box<Expr>),
    Sqrt(Box<Expr>),
    Root(Box<Expr>, Box<Expr>), // index, base
    Fenced {
        open: String,
        /// `None` when the close fence was not typed yet → emit `<mtext>&#xFFFD;</mtext>`.
        close: Option<String>,
        body: Box<Expr>,
    },
    /// Linearized matrix/determinant or equation-line `mtable`.
    /// `open`/`close` are `Some` for GTM-15 fenced matrices; both `None` for bare `<mtable>`.
    Table {
        open: Option<String>,
        /// `None` when the close fence was not typed yet (fenced) or for bare tables.
        close: Option<String>,
        rows: Vec<Vec<Expr>>,
        /// MathML `intent` inferred from a LaTeX environment name.
        intent: Option<String>,
    },
    /// `<mover>` — accent / limit above
    Over(Box<Expr>, Box<Expr>),
    /// `<munder>` — accent / limit below
    Under(Box<Expr>, Box<Expr>),
    /// `<munderover>`
    UnderOver(Box<Expr>, Box<Expr>, Box<Expr>),
    /// Left-displaced scripts (approximate `<mmultiscripts>`)
    Prescripts {
        base: Box<Expr>,
        sub: Option<Box<Expr>>,
        sup: Option<Box<Expr>>,
    },
    /// Right and left scripts, each a (sub, sup) pair.
    AllScripts { base: Box<Expr>, post: Vec<(Option<Expr>, Option<Expr>)>, pre: Vec<(Option<Expr>, Option<Expr>)> },
    Space,
    Text(String),
    /// `<menclose notation="…">` (ASCIIMath `cancel`).
    Enclose {
        notation: String,
        body: Box<Expr>,
    },
    /// Required item/closer not yet typed — `<mtext>&#xFFFD;</mtext>`.
    Missing,
    /// `body` with an `intent` attribute, such as `:unit` on the units of a LaTeX `\qty`. The attribute is on the
    /// element `body` writes when that is one element, and otherwise on an `mrow` around it.
    Intent {
        intent: String,
        body: Box<Expr>,
    },
}

impl Expr {
    pub(crate) fn row(mut parts: Vec<Expr>) -> Expr {
        parts.retain(|e| !matches!(e, Expr::Row(v) if v.is_empty()));
        // Bare ° after a number is degree-as-superscript (ICEB BANA 5a), not a
        // free-standing operator that canonicalize would merge with C/F into ℃/℉.
        parts = fold_degree_superscripts(parts);
        parts = fold_double_tildes(parts);
        parts = flatten_juxtaposed_letter_rows(parts);
        match parts.len() {
            0 => Expr::Row(vec![]),
            1 => parts.pop().unwrap(),
            _ => Expr::Row(parts),
        }
    }

    pub(crate) fn is_empty_row(&self) -> bool {
        matches!(self, Expr::Row(v) if v.is_empty())
    }

    /// `self` with `leaf` applied to each leaf (a token, text, a space, or a missing item), and `fence` to the fences of
    /// each `Fenced`. The structure stays the same. The parsers use it to put what a font command applies to in that font.
    pub(crate) fn map_leaves(self, leaf: &impl Fn(Expr) -> Expr, fence: &impl Fn(String) -> String) -> Expr {
        let map = |e: Box<Expr>| bx(e.map_leaves(leaf, fence));
        let map_all = |v: Vec<Expr>| v.into_iter().map(|e| e.map_leaves(leaf, fence)).collect::<Vec<Expr>>();
        let map_pairs = |v: Vec<(Option<Expr>, Option<Expr>)>| {
            v.into_iter().map(|(sub, sup)| (sub.map(|e| e.map_leaves(leaf, fence)), sup.map(|e| e.map_leaves(leaf, fence)))).collect()
        };
        return match self {
            Expr::Row(v) => Expr::Row(map_all(v)),
            Expr::Group(e) => Expr::Group(map(e)),
            Expr::Sup(a, b) => Expr::Sup(map(a), map(b)),
            Expr::Sub(a, b) => Expr::Sub(map(a), map(b)),
            Expr::SubSup(a, b, c) => Expr::SubSup(map(a), map(b), map(c)),
            Expr::Frac(a, b) => Expr::Frac(map(a), map(b)),
            Expr::BinomFrac(a, b) => Expr::BinomFrac(map(a), map(b)),
            Expr::BevelledFrac(a, b) => Expr::BevelledFrac(map(a), map(b)),
            Expr::Sqrt(a) => Expr::Sqrt(map(a)),
            Expr::Root(a, b) => Expr::Root(map(a), map(b)),
            Expr::Fenced { open, close, body } => Expr::Fenced { open: fence(open), close: close.map(fence), body: map(body) },
            Expr::Table { open, close, rows, intent } => Expr::Table { open, close, rows: rows.into_iter().map(map_all).collect(), intent },
            Expr::Over(a, b) => Expr::Over(map(a), map(b)),
            Expr::Under(a, b) => Expr::Under(map(a), map(b)),
            Expr::UnderOver(a, b, c) => Expr::UnderOver(map(a), map(b), map(c)),
            Expr::Prescripts { base, sub, sup } => Expr::Prescripts { base: map(base), sub: sub.map(map), sup: sup.map(map) },
            Expr::AllScripts { base, post, pre } => Expr::AllScripts { base: map(base), post: map_pairs(post), pre: map_pairs(pre) },
            Expr::Enclose { notation, body } => Expr::Enclose { notation, body: map(body) },
            Expr::Intent { intent, body } => Expr::Intent { intent, body: map(body) },
            Expr::Number(_) | Expr::StyledNumber { .. } | Expr::Identifier(_) | Expr::StyledIdent { .. } | Expr::Operator(_) |
            Expr::StyledOperator { .. } | Expr::TimeColon | Expr::Space | Expr::Text(_) | Expr::Missing => leaf(self),
        };
    }
}

// --- Helpers for the grammars ------------------------------------------------

/// An operator, for the `mo` element
pub(crate) fn op(s: &str) -> Expr { return Expr::Operator(s.to_string()); }
/// An identifier, for the `mi` element
pub(crate) fn ident(s: impl Into<String>) -> Expr { return Expr::Identifier(s.into()); }
/// Text, for the `mtext` element. Cells that can't be read are text too.
pub(crate) fn text(s: impl Into<String>) -> Expr { return Expr::Text(s.into()); }
/// Shorter than `Box::new`, because the grammars need it so often
pub(crate) fn bx(e: Expr) -> Box<Expr> { return Box::new(e); }
/// A fence around `body`. `c` is `None` if the closer isn't there yet.
pub(crate) fn fenced(o: &str, body: Vec<Expr>, c: Option<&str>) -> Expr {
    return Expr::Fenced { open: o.into(), close: c.map(str::to_string), body: bx(Expr::row(body)) };
}
/// Make a condition part of a rule: `({? check(…) })` matches nothing, and fails if the condition is false.
pub(crate) fn check(ok: bool) -> std::result::Result<(), &'static str> { return if ok { Ok(()) } else { Err("") }; }

thread_local! {
    /// The notation being parsed (`"UEB"`, `"Nemeth"`, …); set by `Braille_to_MathML`.
    static PARSE_CODE: std::cell::Cell<&'static str> = const { std::cell::Cell::new("") };
    /// `NemethComparisonOperators` from `Rules/Braille/definitions.yaml`.
    static COMPARISON_OPERATORS: crate::parser::symbols::Cached<std::collections::HashSet<String>> =
        const { std::cell::RefCell::new(None) };
}

pub(crate) fn set_parse_code(code: &'static str) {
    PARSE_CODE.with(|c| c.set(code));
}

pub(crate) fn clear_comparison_operator_cache() {
    COMPARISON_OPERATORS.with(crate::parser::symbols::clear);
}

/// What decides which spaces in braille the forward rules would have added. It is read once for each `to_mathml`.
#[derive(Clone, Copy)]
struct Spacing {
    /// The notation being parsed
    code: &'static str,
    /// The `UseSpacesAroundAllOperators` preference
    all_operators: bool,
}

impl Spacing {
    /// The spacing for the notation and preferences now
    fn now() -> Spacing {
        use crate::prefs::PreferenceManager;
        let all_operators = PreferenceManager::get().borrow().pref_to_string("UseSpacesAroundAllOperators") == "true";
        return Spacing { code: PARSE_CODE.with(|c| c.get()), all_operators };
    }

    /// The forward rules space these operators, so the spaces around them in braille are not
    /// content. Both Nemeth and UEB use `NemethComparisonOperators`. UEB leaves the ratio `∶`
    /// unspaced and also spaces `∴`, `∵` and `∎` (UEB_Rules.yaml `mo` rule). Nemeth also spaces
    /// the "such that" bar (the `|` in `Rules/Braille/Nemeth/unicode.yaml`).
    fn operator_gets_auto_spaces(self, op: &str) -> bool {
        let is_ueb = self.code == "UEB";
        if is_ueb && op == "∶" {
            return false;
        }
        if self.all_operators {
            return true;
        }
        if is_ueb && matches!(op, "∴" | "∵" | "∎") {
            return true;
        }
        if self.code == "Nemeth" && op == "|" {
            return true;
        }
        return is_braille_comparison_operator(op);
    }

    /// True when the braille space at `space_idx` would have been inserted by the forward `mo` rules
    /// (also under/over/underover whose base is a comparison operator), so it is not written as `<mo>&#xA0;</mo>`.
    fn is_auto_added(self, parts: &[Expr], space_idx: usize) -> bool {
        let neighbor_is_auto = |e: Option<&Expr>| match e {
            Some(Expr::Operator(op) | Expr::StyledOperator { text: op, .. }) => self.operator_gets_auto_spaces(op),
            Some(Expr::Under(base, _) | Expr::Over(base, _) | Expr::UnderOver(base, _, _)) => match base.as_ref() {
                Expr::Operator(op) | Expr::StyledOperator { text: op, .. } => self.operator_gets_auto_spaces(op),
                _ => false,
            },
            _ => false,
        };
        return neighbor_is_auto(space_idx.checked_sub(1).and_then(|j| parts.get(j))) || neighbor_is_auto(parts.get(space_idx + 1));
    }
}

/// Read `NemethComparisonOperators` straight from `Rules/Braille/definitions.yaml`, so the
/// answer does not depend on which braille code's definitions happen to be loaded.
fn load_comparison_operators() -> crate::errors::Result<std::collections::HashSet<String>> {
    use anyhow::Context;
    let path = crate::parser::symbols::rules_dir()?.join("Braille/definitions.yaml");
    let text = crate::shim_filesystem::read_to_string_shim(&path)
        .with_context(|| format!("cannot read '{}'", path.display()))?;
    let docs = yaml_rust::YamlLoader::load_from_str(&text)
        .with_context(|| format!("cannot parse '{}'", path.display()))?;
    let mut set = std::collections::HashSet::new();
    for entry in docs.iter().filter_map(|d| d.as_vec()).flatten() {
        let Some(hash) = entry.as_hash() else { continue };
        for (key, value) in hash {
            if key.as_str() == Some("NemethComparisonOperators") &&
                let Some(members) = value.as_hash()
            {
                set.extend(members.keys().filter_map(|k| k.as_str()).map(str::to_string));
            }
        }
    }
    if set.is_empty() {
        anyhow::bail!("no NemethComparisonOperators in '{}'", path.display());
    }
    return Ok(set);
}

pub(crate) fn is_braille_comparison_operator(op: &str) -> bool {
    let loaded = COMPARISON_OPERATORS.with(|cell| {
        let _ = crate::parser::symbols::ensure(cell, load_comparison_operators, "Comparison operators");
        crate::parser::symbols::with_ok(cell, |set| set.contains(op))
    });
    if let Some(found) = loaded {
        return found;
    }
    // Rules unavailable (isolated unit tests) — cover common equals/relations.
    return matches!(
        op,
        "=" | "≠" | "≈" | "<" | ">" | "≤" | "≥" | "∈" | "∉" | "∋" | "→" | "←" | "↔" | "≡" | "≢" |
            "≦" | "≧" | "≲" | "≳"
    );
}

impl Expr {
    /// The MathML for this expression
    pub fn to_mathml(&self) -> String {
        let mut out = String::new();
        self.write_mathml(&mut out, Spacing::now());
        return out;
    }

    /// Write the MathML for this expression at the end of `out`
    fn write_mathml(&self, out: &mut String, spacing: Spacing) {
        match self {
            Expr::Number(n) => leaf(out, "mn", None, n),
            Expr::StyledNumber { text, mathvariant } => leaf(out, "mn", Some(mathvariant), text),
            Expr::Identifier(s) => leaf(out, "mi", None, s),
            Expr::StyledIdent { text, mathvariant } => leaf(out, "mi", Some(mathvariant), text),
            // An ellipsis takes the place of numbers or variables, so it is not an operator (canonicalization does the same)
            Expr::Operator(s) if s == "…" || s == "⋯" => leaf(out, "mi", None, s),
            Expr::Operator(s) => leaf(out, "mo", None, s),
            Expr::StyledOperator { text, mathvariant } => leaf(out, "mo", Some(mathvariant), text),
            Expr::TimeColon => out.push_str("<mo intent=\"time\">:</mo>"),
            Expr::Text(s) => leaf(out, "mtext", None, s),
            Expr::Enclose { notation, body } => {
                out.push_str("<menclose notation=\"");
                push_escaped(out, notation);
                out.push_str("\">");
                body.write_mathml(out, spacing);
                out.push_str("</menclose>");
            }
            Expr::Missing => out.push_str("<mtext>&#xFFFD;</mtext>"),
            Expr::Intent { intent, body } => {
                let start = out.len();
                body.write_mathml(out, spacing);
                if is_one_element(&out[start..]) {
                    // After the element name: `<mi` becomes `<mi intent="…"`.
                    let name_end = start + out[start..].find(['>', ' ', '/']).unwrap_or(out.len() - start);
                    let mut attribute = String::from(" intent=\"");
                    push_escaped(&mut attribute, intent);
                    attribute.push('"');
                    out.insert_str(name_end, &attribute);
                } else {
                    let mut open = String::from("<mrow intent=\"");
                    push_escaped(&mut open, intent);
                    open.push_str("\">");
                    out.insert_str(start, &open);
                    out.push_str("</mrow>");
                }
            }
            // Non-automatic braille spaces → explicit nbsp (see the `Row` case).
            Expr::Space => out.push_str("<mo>&#xA0;</mo>"),
            // A braille space is written as `<mo>&#xA0;</mo>`, unless it matches UEB `default`/`mo` `AddSpaces`
            // (spaces added around comparison operators, or around all operators when `UseSpacesAroundAllOperators` is true).
            Expr::Row(parts) => {
                out.push_str("<mrow>");
                for (i, p) in parts.iter().enumerate() {
                    if !(matches!(p, Expr::Space) && spacing.is_auto_added(parts, i)) {
                        p.write_mathml(out, spacing);
                    }
                }
                out.push_str("</mrow>");
            }
            // Grouping indicators are not MathML fences — just emit the body.
            Expr::Group(body) => body.write_mathml(out, spacing),
            Expr::Sup(base, exp) => element(out, "msup", &[base, exp], spacing),
            Expr::Sub(base, sub) => element(out, "msub", &[base, sub], spacing),
            Expr::SubSup(base, sub, sup) => element(out, "msubsup", &[base, sub, sup], spacing),
            Expr::Frac(num, den) => element(out, "mfrac", &[num, den], spacing),
            Expr::BinomFrac(num, den) => element(out, "mfrac linethickness=\"0\"", &[num, den], spacing),
            Expr::BevelledFrac(num, den) => element(out, "mfrac bevelled=\"true\"", &[num, den], spacing),
            Expr::Sqrt(body) => element(out, "msqrt", &[body], spacing),
            Expr::Root(index, base) => element(out, "mroot", &[base, index], spacing),
            Expr::Fenced { open, close, body } => {
                let start = out.len();
                out.push_str("<mrow>");
                leaf(out, "mo", None, open);
                let body_start = out.len();
                body.write_mathml(out, spacing);
                match close {
                    Some(c) => {
                        leaf(out, "mo", None, c);
                        out.push_str("</mrow>");
                    }
                    // Incomplete fence (e.g. mid-typing): open (+ body) only — no � placeholder.
                    None if body.is_empty_row() || out.len() == body_start => {
                        out.truncate(body_start);
                        out.replace_range(start..start + "<mrow>".len(), "");
                    }
                    None => out.push_str("</mrow>"),
                }
            }
            Expr::Table { open, close, rows, intent } => {
                // `cases` has only an opener. `rcases` has only a closer.
                let fenced = open.is_some() || close.is_some();
                if fenced {
                    out.push_str("<mrow>");
                    if let Some(o) = open {
                        leaf(out, "mo", None, o);
                    }
                }
                match intent {
                    Some(intent) => {
                        out.push_str("<mtable intent=\"");
                        push_escaped(out, intent);
                        out.push_str("\">");
                    }
                    None => out.push_str("<mtable>"),
                }
                for row in rows {
                    out.push_str("<mtr>");
                    for cell in row {
                        out.push_str("<mtd>");
                        cell.write_mathml(out, spacing);
                        out.push_str("</mtd>");
                    }
                    out.push_str("</mtr>");
                }
                out.push_str("</mtable>");
                if fenced {
                    if let Some(c) = close {
                        leaf(out, "mo", None, c);
                    }
                    out.push_str("</mrow>");
                }
            }
            Expr::Over(base, over) => element(out, "mover", &[base, over], spacing),
            Expr::Under(base, under) => element(out, "munder", &[base, under], spacing),
            Expr::UnderOver(base, under, over) => element(out, "munderover", &[base, under, over], spacing),
            Expr::Prescripts { base, sub, sup } => {
                out.push_str("<mmultiscripts>");
                base.write_mathml(out, spacing);
                out.push_str("<mprescripts/>");
                for script in [sub, sup] {
                    match script {
                        Some(e) => e.write_mathml(out, spacing),
                        None => out.push_str("<none/>"),
                    }
                }
                out.push_str("</mmultiscripts>");
            }
            Expr::AllScripts { base, post, pre } => {
                out.push_str("<mmultiscripts>");
                base.write_mathml(out, spacing);
                for (i, pairs) in [post, pre].into_iter().enumerate() {
                    if i == 1 && !pairs.is_empty() {
                        out.push_str("<mprescripts/>");
                    }
                    for e in pairs.iter().flat_map(|(a, b)| [a, b]) {
                        match e {
                            Some(e) => e.write_mathml(out, spacing),
                            None => out.push_str("<none/>"),
                        }
                    }
                }
                out.push_str("</mmultiscripts>");
            }
        }
    }
}

/// A token element `<name>`, with a `mathvariant` if there is one
fn leaf(out: &mut String, name: &str, mathvariant: Option<&str>, text: &str) {
    out.push('<');
    out.push_str(name);
    if let Some(variant) = mathvariant {
        out.push_str(" mathvariant=\"");
        push_escaped(out, variant);
        out.push('"');
    }
    out.push('>');
    push_escaped(out, text);
    out.push_str("</");
    out.push_str(name);
    out.push('>');
}

/// Is `mathml` one element, with nothing before or after it? An element that already has an `intent` is not, so that
/// a second one goes on an `mrow` around it.
fn is_one_element(mathml: &str) -> bool {
    if !mathml.starts_with('<') || mathml.starts_with("</") || !mathml.ends_with('>') {
        return false;
    }
    let first_tag_end = mathml.find('>').unwrap_or(0);
    if mathml[..first_tag_end].contains(" intent=") {
        return false;
    }
    // Count the depth of the elements: the first one must close at the very end.
    let mut depth = 0i32;
    let mut rest = mathml;
    while let Some(lt) = rest.find('<') {
        let tag_end = rest[lt..].find('>').map_or(rest.len(), |gt| lt + gt + 1);
        let tag = &rest[lt..tag_end];
        if tag.starts_with("</") {
            depth -= 1;
        } else if !tag.ends_with("/>") {
            depth += 1;
        }
        rest = &rest[tag_end..];
        if depth == 0 {
            return rest.is_empty();
        }
    }
    return false;
}

/// The element `start` (a name, maybe with attributes) with `children` in it
fn element(out: &mut String, start: &str, children: &[&Expr], spacing: Spacing) {
    out.push('<');
    out.push_str(start);
    out.push('>');
    for child in children {
        child.write_mathml(out, spacing);
    }
    out.push_str("</");
    out.push_str(start.split(' ').next().unwrap_or(start));
    out.push('>');
}

/// `s`, escaped for XML. Non-ASCII characters are numeric character references, so that tests are stable.
fn push_escaped(out: &mut String, s: &str) {
    use std::fmt::Write;
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            c if c as u32 > 127 => { let _ = write!(out, "&#x{:X};", c as u32); }
            c => out.push(c),
        }
    }
}

/// A number and a degree sign after it are a superscript
fn fold_degree_superscripts(parts: Vec<Expr>) -> Vec<Expr> {
    let is_degree = |e: &Expr| matches!(e, Expr::Operator(s) if s == "°");
    if !parts.windows(2).any(|w| matches!(w[0], Expr::Number(_)) && is_degree(&w[1])) {
        return parts;
    }
    let mut out = Vec::with_capacity(parts.len());
    let mut iter = parts.into_iter().peekable();
    while let Some(part) = iter.next() {
        if matches!(part, Expr::Number(_)) && iter.peek().is_some_and(is_degree) {
            let deg = iter.next().unwrap();
            out.push(Expr::Sup(Box::new(part), Box::new(deg)));
        } else {
            out.push(part);
        }
    }
    out
}

/// `~` `~` → single `~~` (MathJax double-tilde encoding; UEB repeats ⠈⠔).
/// In Nemeth, two tildes are two signs of negation (Rule 137).
fn fold_double_tildes(parts: Vec<Expr>) -> Vec<Expr> {
    let is_tilde = |e: &Expr| matches!(e, Expr::Operator(s) if s == "~" || s == "∼" || s == "˜");
    if PARSE_CODE.with(|c| c.get()) == "Nemeth" || !parts.windows(2).any(|w| is_tilde(&w[0]) && is_tilde(&w[1])) {
        return parts;
    }
    let mut out = Vec::with_capacity(parts.len());
    let mut iter = parts.into_iter().peekable();
    while let Some(part) = iter.next() {
        if is_tilde(&part) && iter.peek().is_some_and(is_tilde) {
            let _ = iter.next();
            out.push(Expr::Operator("~~".into()));
        } else {
            out.push(part);
        }
    }
    out
}

/// Flatten nested rows of letters / scripted letters so `A` `B̂` `C` stays one mrow.
fn flatten_juxtaposed_letter_rows(parts: Vec<Expr>) -> Vec<Expr> {
    let is_letter_row = |e: &Expr| matches!(e, Expr::Row(inner) if !inner.is_empty() && inner.iter().all(is_letterish_factor));
    if !parts.iter().any(is_letter_row) {
        return parts;
    }
    let mut out = Vec::with_capacity(parts.len());
    for part in parts {
        match part {
            Expr::Row(inner) if !inner.is_empty() && inner.iter().all(is_letterish_factor) => {
                out.extend(inner);
            }
            other => out.push(other),
        }
    }
    out
}

fn is_letterish_factor(e: &Expr) -> bool {
    match e {
        Expr::Identifier(_) | Expr::StyledIdent { .. } => true,
        Expr::Over(b, _) | Expr::Under(b, _) | Expr::Sup(b, _) | Expr::Sub(b, _) => {
            matches!(b.as_ref(), Expr::Identifier(_) | Expr::StyledIdent { .. })
        }
        Expr::SubSup(b, _, _) | Expr::UnderOver(b, _, _) => {
            matches!(b.as_ref(), Expr::Identifier(_) | Expr::StyledIdent { .. })
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::Expr;

    /// An ellipsis stands for numbers or variables, so it is written as an mi, not an mo. Other operators are still an mo.
    #[test]
    fn ellipsis_is_mi() {
        assert_eq!(Expr::Operator("…".to_string()).to_mathml(), "<mi>&#x2026;</mi>");
        assert_eq!(Expr::Operator("⋯".to_string()).to_mathml(), "<mi>&#x22EF;</mi>");
        assert_eq!(Expr::Operator("+".to_string()).to_mathml(), "<mo>+</mo>");
    }
}
