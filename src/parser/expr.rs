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
    /// Post-scripts as `<mmultiscripts>` (chemistry ions / oxidation states).
    MultiScripts {
        base: Box<Expr>,
        sub: Option<Box<Expr>>,
        sup: Option<Box<Expr>>,
    },
    Space,
    Text(String),
    /// `<menclose notation="…">` (ASCIIMath `cancel`).
    Enclose {
        notation: String,
        body: Box<Expr>,
    },
    /// Required item/closer not yet typed — `<mtext>&#xFFFD;</mtext>`.
    Missing,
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
}

/// Emit row children as MathML, turning braille spaces into `<mo>&#xA0;</mo>` unless they
/// match UEB `default`/`mo` `AddSpaces` (spaces auto-inserted around comparison operators,
/// or around all operators when `UseSpacesAroundAllOperators` is true).
fn row_parts_to_mathml(parts: &[Expr]) -> String {
    let mut s = String::new();
    for (i, p) in parts.iter().enumerate() {
        if matches!(p, Expr::Space) {
            if space_is_auto_added_by_mo_rule(parts, i) {
                continue;
            }
            s.push_str("<mo>&#xA0;</mo>");
        } else {
            s.push_str(&p.to_mathml());
        }
    }
    s
}

/// True when this braille space would have been inserted by the forward `mo` rules
/// (also under/over/underover whose base is a comparison operator), so it is not
/// emitted as `<mo>&#xA0;</mo>`.
fn space_is_auto_added_by_mo_rule(parts: &[Expr], space_idx: usize) -> bool {
    let neighbor_is_auto = |e: Option<&Expr>| match e {
        Some(Expr::Operator(op)) => operator_gets_auto_spaces(op),
        Some(Expr::StyledOperator { text, .. }) => operator_gets_auto_spaces(text),
        Some(Expr::Under(base, _) | Expr::Over(base, _) | Expr::UnderOver(base, _, _)) => {
            match base.as_ref() {
                Expr::Operator(op) | Expr::StyledOperator { text: op, .. } => operator_gets_auto_spaces(op),
                _ => false,
            }
        }
        _ => false,
    };
    neighbor_is_auto(space_idx.checked_sub(1).and_then(|j| parts.get(j))) ||
        neighbor_is_auto(parts.get(space_idx + 1))
}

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

/// The forward rules space these operators, so the spaces around them in braille are not
/// content. Both Nemeth and UEB use `NemethComparisonOperators`. UEB leaves the ratio `∶`
/// unspaced and also spaces `∴`, `∵` and `∎` (UEB_Rules.yaml `mo` rule). Nemeth also spaces
/// the "such that" bar (the `|` in `Rules/Braille/Nemeth/unicode.yaml`).
fn operator_gets_auto_spaces(op: &str) -> bool {
    let code = PARSE_CODE.with(|c| c.get());
    let is_ueb = code == "UEB";
    if is_ueb && op == "∶" {
        return false;
    }
    if use_spaces_around_all_operators() {
        return true;
    }
    if is_ueb && matches!(op, "∴" | "∵" | "∎") {
        return true;
    }
    if code == "Nemeth" && op == "|" {
        return true;
    }
    return is_braille_comparison_operator(op);
}

fn use_spaces_around_all_operators() -> bool {
    use crate::prefs::PreferenceManager;
    return PreferenceManager::get()
        .borrow()
        .pref_to_string("UseSpacesAroundAllOperators")
        == "true";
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
    pub fn to_mathml(&self) -> String {
        match self {
            Expr::Number(n) => format!("<mn>{}</mn>", xml_escape(n)),
            Expr::StyledNumber { text, mathvariant } => format!(
                "<mn mathvariant=\"{}\">{}</mn>",
                xml_escape(mathvariant),
                xml_escape(text)
            ),
            Expr::Identifier(s) => format!("<mi>{}</mi>", xml_escape(s)),
            Expr::StyledIdent { text, mathvariant } => format!(
                "<mi mathvariant=\"{}\">{}</mi>",
                xml_escape(mathvariant),
                xml_escape(text)
            ),
            Expr::Operator(s) => format!("<mo>{}</mo>", xml_escape(s)),
            Expr::StyledOperator { text, mathvariant } => format!(
                "<mo mathvariant=\"{}\">{}</mo>",
                xml_escape(mathvariant),
                xml_escape(text)
            ),
            Expr::Text(s) => format!("<mtext>{}</mtext>", xml_escape(s)),
            Expr::Enclose { notation, body } => format!(
                "<menclose notation=\"{}\">{}</menclose>",
                xml_escape(notation),
                body.to_mathml()
            ),
            Expr::Missing => "<mtext>&#xFFFD;</mtext>".to_string(),
            // Non-automatic braille spaces → explicit nbsp (see `row_parts_to_mathml`).
            Expr::Space => "<mo>&#xA0;</mo>".to_string(),
            Expr::Row(parts) => {
                format!("<mrow>{}</mrow>", row_parts_to_mathml(parts))
            }
            // Grouping indicators are not MathML fences — just emit the body.
            Expr::Group(body) => body.to_mathml(),
            Expr::Sup(base, exp) => {
                format!("<msup>{}{}</msup>", base.to_mathml(), exp.to_mathml())
            }
            Expr::Sub(base, sub) => {
                format!("<msub>{}{}</msub>", base.to_mathml(), sub.to_mathml())
            }
            Expr::SubSup(base, sub, sup) => {
                format!(
                    "<msubsup>{}{}{}</msubsup>",
                    base.to_mathml(),
                    sub.to_mathml(),
                    sup.to_mathml()
                )
            }
            Expr::Frac(num, den) => {
                format!("<mfrac>{}{}</mfrac>", num.to_mathml(), den.to_mathml())
            }
            Expr::BinomFrac(num, den) => {
                format!(
                    "<mfrac linethickness=\"0\">{}{}</mfrac>",
                    num.to_mathml(),
                    den.to_mathml()
                )
            }
            Expr::BevelledFrac(num, den) => {
                format!(
                    "<mfrac bevelled=\"true\">{}{}</mfrac>",
                    num.to_mathml(),
                    den.to_mathml()
                )
            }
            Expr::Sqrt(body) => format!("<msqrt>{}</msqrt>", body.to_mathml()),
            Expr::Root(index, base) => {
                format!("<mroot>{}{}</mroot>", base.to_mathml(), index.to_mathml())
            }
            Expr::Fenced { open, close, body } => {
                let open_xml = format!("<mo>{}</mo>", xml_escape(open));
                let body_xml = body.to_mathml();
                match close {
                    Some(c) => format!(
                        "<mrow>{open_xml}{body_xml}<mo>{}</mo></mrow>",
                        xml_escape(c)
                    ),
                    // Incomplete fence (e.g. mid-typing): open (+ body) only — no � placeholder.
                    None if body.is_empty_row() || body_xml.is_empty() => open_xml,
                    None => format!("<mrow>{open_xml}{body_xml}</mrow>"),
                }
            }
            Expr::Table { open, close, rows, intent } => {
                let mut s = String::new();
                // `cases` has only an opener. `rcases` has only a closer.
                let fenced = open.is_some() || close.is_some();
                if fenced {
                    s.push_str("<mrow>");
                    if let Some(o) = open {
                        s.push_str(&format!("<mo>{}</mo>", xml_escape(o)));
                    }
                }
                match intent {
                    Some(intent) => {
                        s.push_str(&format!("<mtable intent=\"{}\">", xml_escape(intent)))
                    }
                    None => s.push_str("<mtable>"),
                }
                for row in rows {
                    s.push_str("<mtr>");
                    for cell in row {
                        s.push_str("<mtd>");
                        s.push_str(&cell.to_mathml());
                        s.push_str("</mtd>");
                    }
                    s.push_str("</mtr>");
                }
                s.push_str("</mtable>");
                if fenced {
                    if let Some(c) = close {
                        s.push_str(&format!("<mo>{}</mo>", xml_escape(c)));
                    }
                    s.push_str("</mrow>");
                }
                s
            }
            Expr::Over(base, over) => {
                format!("<mover>{}{}</mover>", base.to_mathml(), over.to_mathml())
            }
            Expr::Under(base, under) => {
                format!("<munder>{}{}</munder>", base.to_mathml(), under.to_mathml())
            }
            Expr::UnderOver(base, under, over) => {
                format!(
                    "<munderover>{}{}{}</munderover>",
                    base.to_mathml(),
                    under.to_mathml(),
                    over.to_mathml()
                )
            }
            Expr::Prescripts { base, sub, sup } => {
                let mut s = format!("<mmultiscripts>{}", base.to_mathml());
                s.push_str("<mprescripts/>");
                s.push_str(&sub.as_ref().map(|e| e.to_mathml()).unwrap_or_else(|| "<none/>".into()));
                s.push_str(&sup.as_ref().map(|e| e.to_mathml()).unwrap_or_else(|| "<none/>".into()));
                s.push_str("</mmultiscripts>");
                s
            }
            Expr::MultiScripts { base, sub, sup } => {
                let mut s = format!("<mmultiscripts>{}", base.to_mathml());
                s.push_str(&sub.as_ref().map(|e| e.to_mathml()).unwrap_or_else(|| "<none/>".into()));
                s.push_str(&sup.as_ref().map(|e| e.to_mathml()).unwrap_or_else(|| "<none/>".into()));
                s.push_str("</mmultiscripts>");
                s
            }
        }
    }
}

fn xml_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            // Prefer numeric character references for non-ASCII ops so tests are stable.
            c if c as u32 > 127 => out.push_str(&format!("&#x{:X};", c as u32)),
            c => out.push(c),
        }
    }
    out
}


fn fold_degree_superscripts(parts: Vec<Expr>) -> Vec<Expr> {
    let mut out = Vec::with_capacity(parts.len());
    let mut iter = parts.into_iter().peekable();
    while let Some(part) = iter.next() {
        if matches!(part, Expr::Number(_)) &&
            matches!(iter.peek(), Some(Expr::Operator(s)) if s == "°")
        {
            let deg = iter.next().unwrap();
            out.push(Expr::Sup(Box::new(part), Box::new(deg)));
        } else {
            out.push(part);
        }
    }
    out
}

/// `~` `~` → single `~~` (MathJax double-tilde encoding; UEB repeats ⠈⠔).
fn fold_double_tildes(parts: Vec<Expr>) -> Vec<Expr> {
    let mut out = Vec::with_capacity(parts.len());
    let mut iter = parts.into_iter().peekable();
    while let Some(part) = iter.next() {
        let is_tilde =
            |e: &Expr| matches!(e, Expr::Operator(s) if s == "~" || s == "∼" || s == "˜");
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
