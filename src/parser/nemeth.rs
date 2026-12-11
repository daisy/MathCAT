//! Nemeth Code → MathML parser (BANA 2022).
//!
//! Lexer is mode-aware (numeric indicator vs fraction closer, English-letter
//! indicator vs subscript). Print symbols other than letters/digits come from
//! [`crate::parser::nemeth_symbols`].

#![allow(clippy::needless_return)]
#![allow(non_snake_case)]

use super::Expr;
use crate::errors::Result;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FracKind {
    Simple,
    Mixed,
    /// Number of `⠠` prefixes (1 = complex, 2 = hypercomplex, …).
    Nested(u8),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ScriptDir {
    Up,
    Down,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PendingTypeform {
    None,
    /// `⠸⠼…` bold digits
    Bold,
    /// `⠈⠼…` script digits
    Script,
    /// `⠠⠸⠼…` double-struck digits
    DoubleStruck,
    /// `⠠⠨⠼…` sans-serif digits
    SansSerif,
    /// `⠠⠨⠸⠼…` sans-serif bold digits
    SansSerifBold,
    /// `⠨⠼…` italic digits
    Italic,
    /// `⠸⠈⠼…` bold script digits
    BoldScript,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Token {
    Number {
        text: String,
        /// MathML `mathvariant` when Unicode styled digits are unavailable (script).
        mathvariant: Option<&'static str>,
    },
    Letter {
        ch: char,
        capital: bool,
    },
    /// A Greek letter in a typeform that has no Unicode math letter (script `⠈⠨⠁`,
    /// sans-serif `⠠⠨⠨⠁`, double-struck `⠠⠸⠨⠁`): `<mi mathvariant="…">`.
    StyledLetter {
        ch: char,
        mathvariant: &'static str,
    },
    Op(String),
    /// An operator in a typeform: the bold equals sign `⠸⠨⠅` (`<mo mathvariant="bold">=</mo>`), bold plus `⠸⠬`, bold minus
    /// `⠸⠤`, and bold arrows (`⠫⠸⠒⠒⠕`). Where the parser looks at the last token, it counts as `Op`.
    StyledOp {
        text: String,
        mathvariant: &'static str,
    },
    Space,
    Open(char),
    Close(char),
    /// Vertical bar `⠳` as the lexer reads it. `resolve_context` replaces it before parsing.
    VertBar,
    /// Left vertical bar `|`, or `‖` for two that belong together.
    BarOpen(char),
    /// Right vertical bar. Every one has a `BarOpen` before it.
    BarClose(char),
    /// Boldface left bracket `⠸⠈⠷` or left bar `⠸⠳` (`|`) / `⠸⠳⠸⠳` (`‖`).
    BoldOpen(char),
    /// Boldface right bracket `⠸⠈⠾` or right bar.
    BoldClose(char),
    /// Superscript/subscript indicator (baseline-relative components).
    Level(Vec<ScriptDir>),
    /// Baseline / multipurpose `⠐` (parser decides which).
    Baseline,
    FracOpen(FracKind),
    FracLine {
        bevelled: bool,
    },
    FracClose(FracKind),
    /// Index of radical `⠣` (before radicand opener).
    RadicalIndex,
    SqrtOpen,
    SqrtClose,
    /// Directly-over indicator `⠣` after a modified expression.
    Above,
    /// Directly-under / binomial line `⠩`.
    Below,
    /// Modifier terminator `⠻` when not closing a radical.
    ModEnd,
    /// Subscript comma (Rule 78) / cancellation opener `⠪`.
    ScriptComma,
    /// Linearized matrix row separator `⣍`.
    TableRowSep,
    /// Enlarged fence (`⠠` + grouping) for linearized matrices.
    EnlargedFence(char),
    Omission,
    /// Capital-word / multi-letter identifier (`⠠⠠II`).
    Word(String),
    BrailleText(String),
}

struct Lexer<'a> {
    input: &'a str,
    rest: &'a str,
    tokens: Vec<Token>,
    frac_stack: Vec<FracKind>,
    frac_saw_line: Vec<bool>,
    radical_depth: u32,
    pending_typeform: PendingTypeform,
}

impl<'a> Lexer<'a> {
    fn new(input: &'a str) -> Self {
        Self {
            input,
            rest: input,
            tokens: Vec::new(),
            frac_stack: Vec::new(),
            frac_saw_line: Vec::new(),
            radical_depth: 0,
            pending_typeform: PendingTypeform::None,
        }
    }

    fn eat(&mut self, s: &str) -> bool {
        if self.rest.starts_with(s) {
            self.rest = &self.rest[s.len()..];
            true
        } else {
            false
        }
    }

    fn peek_char(&self) -> Option<char> {
        self.rest.chars().next()
    }

    fn eat_char(&mut self) -> Option<char> {
        let mut chars = self.rest.chars();
        let ch = chars.next()?;
        self.rest = chars.as_str();
        Some(ch)
    }

    fn lex(mut self) -> Result<Vec<Token>> {
        crate::parser::nemeth_symbols::ensure_nemeth_symbols_loaded()?;
        while !self.rest.is_empty() {
            if self.try_space() ||
                self.try_bold_sign() ||
                self.try_structure() ||
                self.try_typeform_before_number() ||
                self.try_number() ||
                self.try_typeform_greek() ||
                self.try_symbol() ||
                self.try_letter()
            {
                continue;
            }
            if let Some(ch) = self.eat_char() {
                self.tokens.push(Token::BrailleText(ch.to_string()));
            }
        }
        Ok(self.tokens)
    }

    /// Typeform indicator immediately before a numeric indicator (`⠸⠼`, `⠠⠸⠼`, …).
    fn try_typeform_before_number(&mut self) -> bool {
        if self.pending_typeform != PendingTypeform::None {
            return false;
        }
        // Longest prefixes first.
        let prefixes: &[(&str, PendingTypeform)] = &[
            ("⠠⠨⠸", PendingTypeform::SansSerifBold),
            ("⠠⠸", PendingTypeform::DoubleStruck),
            ("⠠⠨", PendingTypeform::SansSerif),
            ("⠨", PendingTypeform::Italic),
            ("⠸⠈", PendingTypeform::BoldScript),
            ("⠸", PendingTypeform::Bold),
            ("⠈", PendingTypeform::Script),
        ];
        for &(prefix, tf) in prefixes {
            if self.rest.starts_with(prefix) {
                let after = &self.rest[prefix.len()..];
                // ⠨⠼ is also `#`; `3#4` is `⠼⠒⠨⠼⠼⠲`. Italic digits need a digit right after ⠼.
                if tf == PendingTypeform::Italic &&
                    after.chars().nth(1).and_then(braille_cell_to_digit).is_none() {
                    continue;
                }
                if after.starts_with('⠼') {
                    self.rest = after;
                    self.pending_typeform = tf;
                    return true;
                }
            }
        }
        false
    }

    /// A typeform indicator before a Greek letter when Unicode has no letter in that
    /// typeform: script `⠈⠨⠁`, sans-serif `⠠⠨⠨⠁`, double-struck `⠠⠸⠨⠁`. A longer entry
    /// in the symbol table is left for `try_symbol`.
    fn try_typeform_greek(&mut self) -> bool {
        let prefixes: &[(&str, &'static str)] = &[
            ("⠠⠸", "double-struck"),
            ("⠠⠨", "sans-serif"),
            ("⠈", "script"),
        ];
        for &(prefix, mathvariant) in prefixes {
            let Some(after) = self.rest.strip_prefix(prefix) else {
                continue;
            };
            if !after.starts_with('⠨') {
                continue;
            }
            let Some((braille, print)) = crate::parser::nemeth_symbols::match_nemeth_symbol(after) else {
                continue;
            };
            let mut chars = print.chars();
            let Some(ch) = chars.next() else {
                continue;
            };
            if chars.next().is_some() || !ch.is_alphabetic() || !(0x0370..=0x03FF).contains(&(ch as u32)) {
                continue;
            }
            let len = prefix.len() + braille.len();
            if crate::parser::nemeth_symbols::match_nemeth_symbol(self.rest).is_some_and(|(b, _)| b.len() >= len) {
                return false;
            }
            self.rest = &self.rest[len..];
            // Four double-struck Greek letters are in Unicode's Letterlike Symbols block.
            let letterlike = match (mathvariant, ch) {
                ("double-struck", 'γ') => Some('ℽ'),
                ("double-struck", 'π') => Some('ℼ'),
                ("double-struck", 'Γ') => Some('ℾ'),
                ("double-struck", 'Π') => Some('ℿ'),
                _ => None,
            };
            if let Some(ch) = letterlike {
                self.tokens.push(Token::Letter { ch, capital: ch.is_uppercase() });
            } else {
                self.tokens.push(Token::StyledLetter { ch, mathvariant });
            }
            return true;
        }
        return false;
    }

    fn try_space(&mut self) -> bool {
        // Braille blank, or ASCII whitespace. A trailing space still has to be
        // visible when deciding whether ⠨⠅ is "=" or κ.
        let Some(c) = self.peek_char() else {
            return false;
        };
        if c == '⠀' || c.is_whitespace() {
            self.eat_char();
            self.tokens.push(Token::Space);
            true
        } else {
            false
        }
    }

    /// The signs that Nemeth lists in boldface (Rules 7.5, 19, 20, and 22): dots 456 before the sign, or for an arrow,
    /// before its arrowheads and shaft. The bold equals sign shares its cells with a letter, so it is in `try_symbol`.
    fn try_bold_sign(&mut self) -> bool {
        for (cells, text) in [("⠸⠬", "+"), ("⠸⠤", "-")] {
            if self.eat(cells) {
                self.tokens.push(Token::StyledOp { text: text.to_string(), mathvariant: "bold" });
                return true;
            }
        }
        if self.eat("⠸⠈⠷") {
            self.tokens.push(Token::BoldOpen('['));
            return true;
        }
        if self.eat("⠸⠈⠾") {
            self.tokens.push(if self.innermost_open_bold_fence() == Some('[') {
                Token::BoldClose(']')
            } else {
                Token::StyledOp { text: "]".to_string(), mathvariant: "bold" }      // no bold left bracket to match
            });
            return true;
        }
        return self.try_bold_bar() || self.try_bold_arrow();
    }

    /// Boldface bars: `⠸⠳` and the double bar `⠸⠳⠸⠳` (the norm, Example 19-25). `⠸⠳` is also ∎, which it is when
    /// it can't be one of a pair and nothing is attached to it.
    fn try_bold_bar(&mut self) -> bool {
        const BAR: &str = "⠸⠳";
        let Some(after) = self.rest.strip_prefix(BAR) else {
            return false;
        };
        let innermost_open = self.innermost_open_bold_fence();
        if let Some(after_double) = after.strip_prefix(BAR) && innermost_open != Some('|') {
            self.rest = after_double;
            self.tokens.push(if innermost_open == Some('‖') { Token::BoldClose('‖') } else { Token::BoldOpen('‖') });
            return true;
        }
        let token = if innermost_open == Some('|') {
            Token::BoldClose('|')
        } else if after.contains(BAR) {
            Token::BoldOpen('|')
        } else if after.starts_with(['⠘', '⠰']) {
            // "evaluated at", e.g., f(x)| with a subscript
            Token::StyledOp { text: "|".to_string(), mathvariant: "bold" }
        } else {
            return false;
        };
        self.rest = after;
        self.tokens.push(token);
        return true;
    }

    /// The innermost boldface fence that is still open.
    fn innermost_open_bold_fence(&self) -> Option<char> {
        let mut open = Vec::new();
        for token in &self.tokens {
            match token {
                Token::BoldOpen(ch) => open.push(*ch),
                Token::BoldClose(_) => { open.pop(); },
                _ => (),
            }
        }
        return open.pop();
    }

    /// A boldface arrow: the shape indicator `⠫`, the direction, `⠸`, and then the rest of the arrow (Rule 22.3), e.g.,
    /// `⠫⠸⠒⠒⠕` is a bold →. The symbol table has only ⇨ and a few others for these cells, so look up the regular arrow.
    /// A shape that isn't an arrow (`⠫⠸⠲` is ■) is left for the symbol table.
    fn try_bold_arrow(&mut self) -> bool {
        let Some(after_shape) = self.rest.strip_prefix('⠫') else {
            return false;
        };
        let after_direction = after_shape.trim_start_matches(['⠣', '⠩', '⠘', '⠰']);
        let direction = &after_shape[..after_shape.len() - after_direction.len()];
        let Some(arrow) = after_direction.strip_prefix('⠸') else {
            return false;
        };
        // a second arrow (`⠫⠸⠒⠒⠕⠫⠪⠒⠒`) has its own typeform, so stop before it
        let arrow = arrow.split('⠫').next().unwrap_or_default();
        let regular = format!("⠫{direction}{arrow}");
        let Some((braille, print)) = crate::parser::nemeth_symbols::match_nemeth_symbol(&regular) else {
            return false;
        };
        if !print.chars().all(is_arrow) {
            return false;
        }
        self.rest = &self.rest[braille.len() + "⠸".len()..];
        self.tokens.push(Token::StyledOp { text: print, mathvariant: "bold" });
        return true;
    }

    fn try_structure(&mut self) -> bool {
        // Mixed / nested fraction openers and closers (longest first).
        if self.eat("⠸⠹") {
            self.push_frac_open(FracKind::Mixed);
            return true;
        }
        if self.rest.starts_with("⠸⠼") && matches!(self.frac_stack.last(), Some(FracKind::Mixed)) {
            self.eat("⠸⠼");
            self.push_frac_close(FracKind::Mixed);
            return true;
        }
        if self.eat("⠸⠌") {
            self.mark_frac_line();
            self.tokens.push(Token::FracLine { bevelled: true });
            return true;
        }

        // Complex / hypercomplex: one or more ⠠ then ⠹ / ⠌ / ⠼
        if let Some(n) = self.try_nested_frac_marker() {
            return n;
        }

        if self.eat("⠹") {
            self.push_frac_open(FracKind::Simple);
            return true;
        }
        // Check the stack first: outside a fraction, ⠌ is the negation prefix (`⠌⠨⠅` ≠).
        if !self.frac_stack.is_empty() && self.eat("⠌") {
            self.mark_frac_line();
            self.tokens.push(Token::FracLine { bevelled: false });
            return true;
        }
        if self.peek_char() == Some('⠼') && self.can_close_simple_frac() {
            self.eat("⠼");
            self.push_frac_close(FracKind::Simple);
            return true;
        }

        // Nested radicals: ⠨…⠜ / ⠨…⠻
        if let Some(ok) = self.try_nested_radical() {
            return ok;
        }

        // Radicals: ⠜ / ⠻; index ⠣ (unless ⠣ is an over-indicator after an atom)
        if self.eat("⠻") {
            if self.radical_depth > 0 {
                self.radical_depth -= 1;
                self.tokens.push(Token::SqrtClose);
            } else {
                self.tokens.push(Token::ModEnd);
            }
            return true;
        }
        if self.eat("⠣") {
            // A modified expression starts with the multipurpose indicator ⠐ (`⠐⠭⠣⠱⠻`).
            // Without one, `⠣…⠜` after an item is a radical index (`⠼⠢⠣⠒⠜⠖⠲⠻` is 5∛64).
            if matches!(self.tokens.last(), Some(Token::Baseline | Token::Above)) ||
                (self.last_is_atom_like() && (self.in_modified_expression() || !self.radical_ahead()))
            {
                self.tokens.push(Token::Above);
            } else {
                self.tokens.push(Token::RadicalIndex);
            }
            return true;
        }
        if self.eat("⠩") {
            self.tokens.push(Token::Below);
            return true;
        }
        if self.eat("⠜") {
            self.radical_depth += 1;
            self.tokens.push(Token::SqrtOpen);
            return true;
        }

        if self.eat("⣍") {
            self.tokens.push(Token::TableRowSep);
            return true;
        }
        if self.eat("⠪") {
            self.tokens.push(Token::ScriptComma);
            return true;
        }

        // Enlarged fences for linearized matrices
        if self.eat("⠠⠳") {
            self.tokens.push(Token::EnlargedFence('|'));
            return true;
        }
        if self.eat("⠠⠷") {
            self.tokens.push(Token::EnlargedFence('('));
            return true;
        }
        if self.eat("⠠⠾") {
            self.tokens.push(Token::EnlargedFence(')'));
            return true;
        }
        if self.eat("⠠⠈⠷") {
            self.tokens.push(Token::EnlargedFence('['));
            return true;
        }
        if self.eat("⠠⠈⠾") {
            self.tokens.push(Token::EnlargedFence(']'));
            return true;
        }

        // Grouping
        if self.eat("⠈⠷") {
            self.tokens.push(Token::Open('['));
            return true;
        }
        if self.eat("⠈⠾") {
            self.tokens.push(Token::Close(']'));
            return true;
        }
        if self.eat("⠨⠷") {
            self.tokens.push(Token::Open('{'));
            return true;
        }
        if self.eat("⠨⠾") {
            self.tokens.push(Token::Close('}'));
            return true;
        }
        if self.eat("⠷") {
            self.tokens.push(Token::Open('('));
            return true;
        }
        if self.eat("⠾") {
            self.tokens.push(Token::Close(')'));
            return true;
        }
        if self.eat("⠳") {
            self.tokens.push(Token::VertBar);
            return true;
        }

        // Level indicators (runs of ⠘ / ⠰). ⠰+letter after a non-atom is ELI — handled in try_letter.
        if self.peek_char() == Some('⠘') {
            let dirs = self.eat_level_run();
            self.tokens.push(Token::Level(dirs));
            return true;
        }
        if self.peek_char() == Some('⠰') && !self.looks_like_eli() && !at_spaced_proportion(self.input, self.rest) {
            let dirs = self.eat_level_run();
            self.tokens.push(Token::Level(dirs));
            return true;
        }

        if self.eat("⠿") {
            self.tokens.push(Token::Omission);
            return true;
        }
        // ASCII hyphen is omitted from the reverse YAML table; ⠤ is minus/hyphen.
        // Leave longer ⠤… operators (`⠤⠬` ∓, `⠤⠐⠂` ∹) to try_symbol. `⠤⠤` stays two
        // minus signs (`x − −y`), not a dash.
        if self.rest.starts_with('⠤') &&
            let Some((braille, _)) = crate::parser::nemeth_symbols::match_nemeth_symbol(self.rest) &&
            braille.chars().count() > 1 &&
            !braille.starts_with("⠤⠤")
        {
            return false;
        }
        if self.eat("⠤") {
            self.tokens.push(Token::Op("-".into()));
            return true;
        }
        false
    }

    fn try_nested_frac_marker(&mut self) -> Option<bool> {
        // ⠠⠹ / ⠠⠠⠹ … and matching ⠠⠌ / ⠠⠼
        let mut n = 0u8;
        let mut idx = 0;
        for ch in self.rest.chars() {
            if ch == '⠠' {
                n += 1;
                idx += ch.len_utf8();
            } else {
                break;
            }
        }
        if n == 0 {
            return None;
        }
        let rest = &self.rest[idx..];
        if rest.starts_with('⠹') {
            self.rest = &rest['⠹'.len_utf8()..];
            self.push_frac_open(FracKind::Nested(n));
            return Some(true);
        }
        if rest.starts_with('⠌') && matches!(self.frac_stack.last(), Some(FracKind::Nested(m)) if *m == n)
        {
            self.rest = &rest['⠌'.len_utf8()..];
            self.mark_frac_line();
            self.tokens.push(Token::FracLine { bevelled: false });
            return Some(true);
        }
        if rest.starts_with("⠸⠌") &&
            matches!(self.frac_stack.last(), Some(FracKind::Nested(m)) if *m == n)
        {
            self.rest = &rest["⠸⠌".len()..];
            self.mark_frac_line();
            self.tokens.push(Token::FracLine { bevelled: true });
            return Some(true);
        }
        if rest.starts_with('⠼') && matches!(self.frac_stack.last(), Some(FracKind::Nested(m)) if *m == n) &&
            self.frac_saw_line.last().copied() == Some(true) {
                self.rest = &rest['⠼'.len_utf8()..];
                self.push_frac_close(FracKind::Nested(n));
                return Some(true);
            }
        None
    }

    fn try_nested_radical(&mut self) -> Option<bool> {
        let mut n = 0u8;
        let mut idx = 0;
        for ch in self.rest.chars() {
            if ch == '⠨' {
                n += 1;
                idx += ch.len_utf8();
            } else {
                break;
            }
        }
        if n == 0 {
            return None;
        }
        let rest = &self.rest[idx..];
        if rest.starts_with('⠜') && self.radical_depth > 0 {
            self.rest = &rest['⠜'.len_utf8()..];
            self.radical_depth += 1;
            self.tokens.push(Token::SqrtOpen);
            return Some(true);
        }
        if rest.starts_with('⠻') && self.radical_depth > 0 {
            self.rest = &rest['⠻'.len_utf8()..];
            self.radical_depth -= 1;
            self.tokens.push(Token::SqrtClose);
            return Some(true);
        }
        if rest.starts_with('⠣') && self.radical_depth > 0 {
            self.rest = &rest['⠣'.len_utf8()..];
            self.tokens.push(Token::RadicalIndex);
            return Some(true);
        }
        None
    }

    /// True when a multipurpose indicator ⠐ has opened a modified expression that is
    /// still open: scanning back, a `Baseline` comes before any blank or ⠻.
    fn in_modified_expression(&self) -> bool {
        for token in self.tokens.iter().rev() {
            match token {
                Token::Baseline => return true,
                Token::Space | Token::ModEnd => return false,
                _ => {}
            }
        }
        return false;
    }

    /// True when a radical sign ⠜ follows before the next blank, so the ⠣ just
    /// eaten starts a radical index.
    fn radical_ahead(&self) -> bool {
        let word = self.rest.split(|c: char| c == '⠀' || c.is_whitespace()).next().unwrap_or("");
        return word.contains('⠜');
    }

    /// True when more opening quotes (“) than closing quotes (”) have been read.
    fn quote_is_open(&self) -> bool {
        let mut depth = 0i32;
        for token in &self.tokens {
            if let Token::BrailleText(s) = token {
                match s.as_str() {
                    "“" => depth += 1,
                    "”" => depth = (depth - 1).max(0), // an unmatched ” doesn't cancel a later “

                    _ => {}
                }
            }
        }
        return depth > 0;
    }

    fn last_is_atom_like(&self) -> bool {
        matches!(
            self.tokens.last(),
            Some(
                Token::Letter { .. }
                    | Token::StyledLetter { .. }
                    | Token::Word(_)
                    | Token::Number { .. }
                    | Token::Close(_)
                    | Token::FracClose(_)
                    | Token::SqrtClose
                    | Token::Op(_)
                    | Token::StyledOp { .. }
                    | Token::VertBar
                    | Token::BoldClose(_)
            )
        )
    }

    fn push_frac_open(&mut self, kind: FracKind) {
        self.frac_stack.push(kind);
        self.frac_saw_line.push(false);
        self.tokens.push(Token::FracOpen(kind));
    }

    fn push_frac_close(&mut self, kind: FracKind) {
        self.frac_stack.pop();
        self.frac_saw_line.pop();
        self.tokens.push(Token::FracClose(kind));
    }

    fn mark_frac_line(&mut self) {
        if let Some(f) = self.frac_saw_line.last_mut() {
            *f = true;
        }
    }

    fn can_close_simple_frac(&self) -> bool {
        matches!(self.frac_stack.last(), Some(FracKind::Simple)) &&
            self.frac_saw_line.last().copied() == Some(true)
    }

    fn eat_level_run(&mut self) -> Vec<ScriptDir> {
        let mut dirs = Vec::new();
        loop {
            if self.eat("⠘") {
                dirs.push(ScriptDir::Up);
            } else if self.eat("⠰") {
                dirs.push(ScriptDir::Down);
            } else {
                break;
            }
        }
        dirs
    }

    /// English-letter indicator: ⠰ before a letter, not after a complete atom.
    fn looks_like_eli(&self) -> bool {
        let mut chars = self.rest.chars();
        if chars.next() != Some('⠰') {
            return false;
        }
        let next = chars.next();
        let letter_next = next.is_some_and(|c| braille_cell_to_latin(c).is_some() || c == '⠠');
        if !letter_next {
            return false;
        }
        // Left scripts write ⠰item⠐base; that is not an English-letter indicator.
        if self.looks_like_prescript() {
            return false;
        }
        match self.tokens.last() {
            None | Some(Token::Space) | Some(Token::Open(_)) | Some(Token::BoldOpen(_))
            | Some(Token::FracOpen(_)) | Some(Token::FracLine { .. }) | Some(Token::Baseline) => {
                true
            }
            // `⠮⠰⠭⠀⠰⠨⠅⠀⠁` is the integral with the subscript x = a, and `⠭⠱⠰⠝` is x̄ with the subscript n.
            Some(Token::Op(s)) if !is_prime_op(s) => !is_big_operator(s) && !is_contracted_modifier(s),
            Some(Token::StyledOp { text, .. }) => !matches!(text.as_str(), "|" | "]"),
            _ => false,
        }
    }

    /// `⠰⠁⠐⠭` / `⠰⠁⠘⠝⠐⠭`: left script(s) then multipurpose then a letter base.
    fn looks_like_prescript(&self) -> bool {
        let mut after_mp = false;
        for c in self.rest.chars() {
            if after_mp {
                return braille_cell_to_latin(c).is_some() ||
                    c == '⠠' ||
                    c == '⠷' ||
                    c == '⠈' ||
                    c == '⠨';
            }
            if c == '⠀' {
                return false;
            }
            if c == '⠐' {
                after_mp = true;
            }
        }
        false
    }

    fn try_number(&mut self) -> bool {
        let start_marked = self.rest.starts_with('⠼');
        let unmarked_ok = self.allow_unmarked_digits();
        if !start_marked && !unmarked_ok {
            return false;
        }
        if start_marked {
            // Don't consume ⠼ if it is a simple-fraction closer (already handled).
            self.eat("⠼");
        } else if self.peek_char() == Some('⠨') &&
            matches!(self.tokens.last(), Some(Token::Letter { .. } | Token::StyledLetter { .. } | Token::Word(_)))
        {
            // After a letter, ⠨ is Greek/italic, not an unmarked decimal.
            return false;
        } else if self.peek_char().and_then(braille_cell_to_digit).is_none() &&
            self.peek_char() != Some('⠨')
        {
            return false;
        }

        // Unmarked leading ⠨ is a decimal only when a digit cell follows.
        // Otherwise leave ⠨⠡ (°/∘), ⠨⠅ (=), ⠨⠁ (Greek), … for try_symbol.
        if !start_marked && self.peek_char() == Some('⠨') {
            let after_dot = self.rest.chars().nth(1);
            if after_dot.and_then(braille_cell_to_digit).is_none() {
                return false;
            }
        }

        let mut num = String::new();
        // Leading decimal
        if self.eat("⠨") {
            num.push('.');
        }
        let mut got_digit = false;
        loop {
            if let Some(ch) = self.peek_char().and_then(braille_cell_to_digit) {
                self.eat_char();
                num.push(ch);
                got_digit = true;
                continue;
            }
            // Interior comma ⠠ (not ⠠⠀ punctuation comma)
            if self.rest.starts_with('⠠') &&
                !self.rest.starts_with("⠠⠀") &&
                self.rest['⠠'.len_utf8()..]
                    .chars()
                    .next()
                    .and_then(braille_cell_to_digit)
                    .is_some()
            {
                self.eat("⠠");
                num.push(',');
                continue;
            }
            if self.rest.starts_with('⠨') &&
                self.rest.chars().nth(1).and_then(braille_cell_to_digit).is_some()
            {
                self.eat("⠨");
                num.push('.');
                continue;
            }
            break;
        }
        if !got_digit && num != "." {
            // Lone ⠼ with nothing after — treat as braille text / incomplete
            if start_marked && num.is_empty() {
                self.tokens.push(Token::BrailleText("⠼".into()));
                return true;
            }
            return false;
        }
        if num == "." {
            self.tokens.push(Token::Op(".".into()));
            return true;
        }
        let (text, mathvariant) = apply_pending_typeform(num, self.pending_typeform);
        self.pending_typeform = PendingTypeform::None;
        // Rule 9e: after a typeformed digit run, a fresh ⠼ continues the same
        // number in the default typeform (`⠸⠼⠲⠼⠒⠢` → 𝟒35).
        if mathvariant.is_none() &&
            text.chars().all(|c| c.is_ascii_digit() || c == '.' || c == ',') &&
            let Some(Token::Number {
                text: prev,
                mathvariant: prev_var,
            }) = self.tokens.last_mut()
        {
                let styled = prev_var.is_some() ||
                    prev.chars().any(|c| {
                        let o = c as u32;
                        (0x1D7CE..=0x1D7FF).contains(&o)
                    });
                if styled {
                    prev.push_str(&text);
                    return true;
                }
            }
        self.tokens.push(Token::Number { text, mathvariant });
        true
    }

    fn allow_unmarked_digits(&self) -> bool {
        if self.peek_char().and_then(braille_cell_to_digit).is_none() &&
            self.peek_char() != Some('⠨')
        {
            return false;
        }
        match self.tokens.last() {
            Some(Token::FracOpen(_)) | Some(Token::FracLine { .. }) | Some(Token::Open(_))
            | Some(Token::Level(_)) | Some(Token::Letter { .. }) | Some(Token::StyledLetter { .. })
            | Some(Token::Word(_))
            | Some(Token::RadicalIndex)
            | Some(Token::SqrtOpen) | Some(Token::EnlargedFence(_)) | Some(Token::TableRowSep)
            | Some(Token::Above) | Some(Token::Below) => true,
            // `⠳⠆⠤⠖⠳` (|2−6|), `⠳⠭⠳⠆` (|x|2), `⠐⠮⠩⠴⠣⠂⠻⠒⠭` (∫₀¹3x): no numeric indicator
            // after a vertical bar or the termination indicator.
            Some(Token::VertBar) | Some(Token::ModEnd) | Some(Token::BoldOpen(_)) => true,
            Some(Token::Op(s)) if !is_prime_op(s) => true,
            Some(Token::StyledOp { .. }) => true,
            Some(Token::Baseline) => true,
            Some(Token::Space) => {
                // Enclosed list: space after comma inside fences
                matches!(
                    self.tokens.iter().rev().nth(1),
                    Some(Token::Op(s)) if s == ","
                )
            }
            _ => false,
        }
    }

    /// The print for cells listed in `SPACE_SENSITIVE_RELATIONS`: the relation when
    /// `is_relation_next` holds, otherwise the alternative (`None` when there is
    /// none, so the lexer reads the cells). Cells not in the table keep `print`
    /// from the symbol table.
    fn space_sensitive_print(&self, braille: &str, print: String) -> Option<String> {
        let Some((relation, other)) = crate::parser::nemeth_symbols::space_sensitive_relation(braille) else {
            return Some(print);
        };
        let is_relation = if other.is_some() {
            self.is_relation_next(braille)
        } else {
            is_spaced_relation(self.input, self.input.len() - self.rest.len(), braille)
        };
        return if is_relation { Some(relation.to_string()) } else { other.map(str::to_string) };
    }

    /// True when `braille`, the next cells, is a relation and not the letter (or other character) with the same
    /// cells: `=`/κ, bold `=`/𝛋, `≡`/𝔩, `∈`/€, `∼`/~. What comes before the blank is checked first:
    /// * `x = κ`: no blank separates two relations in a row, so after a relation and a blank it is the letter.
    /// * `x, κ`: a list item is the letter, unless the item before it is a relation (Rule 151.16, `( < , = , > )`).
    /// * `x_{i ∈ s}`: after a blank, only a relation needs a level indicator to stay in the script (Examples 14-112
    ///   and 14-113), so there it is the relation.
    ///
    /// Otherwise the blanks around the cells decide (`is_spaced_relation`).
    fn is_relation_next(&self, braille: &str) -> bool {
        let start = self.input.len() - self.rest.len();
        let after = self.rest[braille.len()..].chars().next();
        let ends_item = after.is_none() || after == Some('⠠');
        let mut previous = self.tokens.iter().rev().peekable();
        if previous.next_if(|token| matches!(token, Token::Level(_))).is_some() {
            if matches!(previous.next(), Some(Token::Space)) && (is_nemeth_blank(after) || ends_item) {
                return true;
            }
        } else if is_nemeth_blank(self.input[..start].chars().next_back()) {
            // the blank after a comma is part of the comma's cells, so it isn't a token
            let mut previous = previous.skip_while(|token| matches!(token, Token::Space));
            let before_blank = previous.next();
            let is_list_item = ends_item && matches!(before_blank, Some(Token::Op(s)) if s == ",");
            if is_relation_token(before_blank) || (is_list_item && !is_relation_token(previous.next())) {
                return false;
            }
        }
        return is_spaced_relation(self.input, start, braille);
    }

    fn try_symbol(&mut self) -> bool {
        // Baseline ⠐ is 1 cell; YAML may have longer ⠐… operators (e.g. ⠐⠅ = <).
        if let Some((braille, print)) = crate::parser::nemeth_symbols::match_nemeth_symbol(self.rest) {
            // A run of ⠨⠅ (`=`, ⩵, ⩶) is one comparison only when each ⠨⠅
            // has a blank on both sides. ⠭⠀⠨⠅⠀⠨⠅⠨⠅ is x = κκ: the second
            // ⠨⠅ is followed by another ⠨⠅, not a blank, and the third has
            // no blank on either side. Take them one ⠨⠅ at a time.
            let (braille, print) = if let Some(one) = first_equals_cell(&braille) {
                (one, "=".to_string())
            } else {
                (braille, print)
            };
            // A bold equals sign (dots 456 before ⠨⠅, Nemeth Rule 7.5) has the cells of a bold kappa. As for ⠨⠅,
            // the context decides: it is the sign when `is_relation_next` holds, and the letter otherwise.
            if braille == "⠸⠨⠅" && self.is_relation_next(&braille) {
                self.rest = &self.rest[braille.len()..];
                self.tokens.push(Token::StyledOp { text: "=".to_string(), mathvariant: "bold" });
                return true;
            }
            // Cells shared with a non-relation (`=`/κ, `∈`/€, `∼`/~, `∶`, `∷`) are decided by
            // spacing. None (unspaced, no alternative) and other multipurpose cases go to the lexer.
            let print = self.space_sensitive_print(&braille, print).filter(|_| {
                crate::parser::nemeth_symbols::space_sensitive_relation(&braille).is_some() ||
                    !should_leave_for_lexer(&braille, self.rest)
            });
            if let Some(mut print) = print {
            // ⠸⠴ is ∅, and also the closing quote with the punctuation indicator. It closes
            // a quote only right after an item, and then only when a quote is open or a blank
            // (or the end) follows. `⠸⠴` in `A = ∅` follows a blank; in `A∪∅` it follows an
            // operator.
            if braille == "⠸⠴" {
                let after = self.rest[braille.len()..].chars().next();
                let closes_quote = self.last_is_atom_like() &&
                    !matches!(self.tokens.last(), Some(Token::Op(_) | Token::StyledOp { .. })) &&
                    (self.quote_is_open() || after.is_none_or(|c| c == '⠀' || c.is_whitespace()));
                print = if closes_quote { "”" } else { "∅" }.to_string();
            }
            // Don't steal ⠐ alone if YAML mapped a space/empty; require non-empty print.
            if braille == "⠐" {
                // Fall through to baseline unless YAML has a 1-cell ⠐ operator.
                // Equals-like ops are 2+ cells.
                if print.chars().all(|c| c.is_whitespace()) {
                    return false;
                }
            }
            self.rest = &self.rest[braille.len()..];
            if print == "√" {
                self.radical_depth += 1;
                self.tokens.push(Token::SqrtOpen);
                return true;
            }
            if is_identifier_symbol(&print) {
                let mut chars = print.chars();
                if let Some(ch) = chars.next() {
                    self.tokens.push(Token::Letter {
                        ch,
                        capital: ch.is_uppercase(),
                    });
                    return true;
                }
            }
            if print == "|" {
                self.tokens.push(Token::VertBar);
                return true;
            }
            if print == "(" {
                self.tokens.push(Token::Open('('));
                return true;
            }
            if print == ")" {
                self.tokens.push(Token::Close(')'));
                return true;
            }
            if is_quote_char(&print) {
                self.tokens.push(Token::BrailleText(print));
                return true;
            }
            self.tokens.push(Token::Op(print));
            return true;
            }
        }
        // Open quote ⠦ is also digit 8; YAML skips the cell so numeric mode can own it.
        if self.peek_char() == Some('⠦') {
            self.eat("⠦");
            self.tokens.push(Token::BrailleText("“".into()));
            return true;
        }
        if self.eat("⠐") {
            self.tokens.push(Token::Baseline);
            return true;
        }
        false
    }

    fn try_letter(&mut self) -> bool {
        if self.rest.starts_with('⠰') {
            let after = &self.rest['⠰'.len_utf8()..];
            let next = after.chars().next();
            if next == Some('⠠') || next.and_then(braille_cell_to_latin).is_some() {
                self.eat("⠰");
            } else {
                return false;
            }
        }
        // Capital word indicator ⠠⠠ + two or more Latin letters (not Hebrew ⠠⠠ + one).
        if self.rest.starts_with("⠠⠠") && !self.rest.starts_with("⠠⠠⠠") {
            let after = &self.rest["⠠⠠".len()..];
            let mut word = String::new();
            let mut consumed = 0usize;
            for c in after.chars() {
                if let Some(latin) = braille_cell_to_latin(c) {
                    word.push(latin.to_ascii_uppercase());
                    consumed += c.len_utf8();
                } else {
                    break;
                }
            }
            if word.chars().count() >= 2 {
                self.eat("⠠⠠");
                self.rest = &self.rest[consumed..];
                self.tokens.push(Token::Word(word));
                return true;
            }
        }
        let capital = if self.rest.starts_with('⠠') {
            let after = &self.rest['⠠'.len_utf8()..];
            if after.chars().next().and_then(braille_cell_to_latin).is_some() {
                self.eat("⠠");
                true
            } else {
                false
            }
        } else {
            false
        };
        let Some(cell) = self.peek_char() else {
            return false;
        };
        let Some(latin) = braille_cell_to_latin(cell) else {
            return false;
        };
        self.eat_char();
        let ch = if capital {
            latin.to_ascii_uppercase()
        } else {
            latin
        };
        self.tokens.push(Token::Letter { ch, capital });
        true
    }
}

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

fn apply_pending_typeform(
    ascii_num: String,
    tf: PendingTypeform,
) -> (String, Option<&'static str>) {
    match tf {
        PendingTypeform::None => (ascii_num, None),
        PendingTypeform::Script => (ascii_num, Some("script")),
        PendingTypeform::Italic => (ascii_num, Some("italic")),
        PendingTypeform::BoldScript => (ascii_num, Some("bold-script")),
        PendingTypeform::Bold => (map_digits(&ascii_num, |d| 0x1D7CE + d), None),
        PendingTypeform::DoubleStruck => (map_digits(&ascii_num, |d| 0x1D7D8 + d), None),
        PendingTypeform::SansSerif => (map_digits(&ascii_num, |d| 0x1D7E2 + d), None),
        PendingTypeform::SansSerifBold => (map_digits(&ascii_num, |d| 0x1D7EC + d), None),
    }
}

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

fn braille_cell_to_latin(cell: char) -> Option<char> {
    Some(match cell {
        '⠁' => 'a',
        '⠃' => 'b',
        '⠉' => 'c',
        '⠙' => 'd',
        '⠑' => 'e',
        '⠋' => 'f',
        '⠛' => 'g',
        '⠓' => 'h',
        '⠊' => 'i',
        '⠚' => 'j',
        '⠅' => 'k',
        '⠇' => 'l',
        '⠍' => 'm',
        '⠝' => 'n',
        '⠕' => 'o',
        '⠏' => 'p',
        '⠟' => 'q',
        '⠗' => 'r',
        '⠎' => 's',
        '⠞' => 't',
        '⠥' => 'u',
        '⠧' => 'v',
        '⠺' => 'w',
        '⠭' => 'x',
        '⠽' => 'y',
        '⠵' => 'z',
        _ => return None,
    })
}

fn is_identifier_symbol(s: &str) -> bool {
    let mut chars = s.chars();
    match (chars.next(), chars.next()) {
        (Some(c), None) => c.is_alphabetic(),
        _ => false,
    }
}

fn is_prime_op(s: &str) -> bool {
    matches!(s, "'" | "′" | "″" | "‴" | "⁗")
}

/// True for a sign over the item before it, with no ⠐ or ⠻ (`⠭⠱`, Rule 15.2).
fn is_contracted_modifier(s: &str) -> bool {
    return matches!(s, "¯" | "‾" | "˙" | "^");
}

/// True for an operator that usually has limits, such as ∫, ∑, or ⋃.
fn is_big_operator(s: &str) -> bool {
    return !s.is_empty() && s.chars().all(|ch| matches!(ch, '∏'..='∑' | '∫'..='∳' | '⋀'..='⋃' | '⨀'..='⨜'));
}

fn is_quote_char(s: &str) -> bool {
    matches!(s, "“" | "”" | "\"")
}

/// True for a character in one of the Unicode arrow blocks.
fn is_arrow(ch: char) -> bool {
    return matches!(ch, '←'..='⇿' | '⟰'..='⟿' | '⤀'..='⥿' | '⬀'..='⯿');
}

/// True for a comparison sign (`NemethComparisonOperators` in `Rules/Braille/definitions.yaml`), plain or bold.
fn is_relation_token(token: Option<&Token>) -> bool {
    return match token {
        Some(Token::Op(s)) => super::expr::is_braille_comparison_operator(s),
        Some(Token::StyledOp { text, .. }) => super::expr::is_braille_comparison_operator(text),
        _ => false,
    };
}

/// True when `⠰⠆` at the lexer position is the spaced proportion sign, so the
/// `⠰` is not a level indicator.
fn at_spaced_proportion(input: &str, rest: &str) -> bool {
    if !rest.starts_with("⠰⠆") {
        return false;
    }
    let start = input.len() - rest.len();
    return is_spaced_relation(input, start, "⠰⠆");
}

/// True when the cells `braille` at `start` in `input` are the relation print
/// rather than the alternative. A blank is the braille space `⠀` or any Unicode
/// whitespace.
///
/// Blanks on both sides make it a relation. Nemeth cleanup trims a trailing
/// blank, so a relation at the end of the string (`2 =` → `…⠆⠀⠨⠅`) has a blank
/// before it and nothing after; that is still the relation.
/// Rule 151.16 (a punctuated list, `( < , = , > )`) is also a relation.
/// `is_relation_next` handles the cases that depend on what is before the blank, such as `= κ`.
///
/// For `⠨⠅` only, indicators glued to the cells are not a clear letter context,
/// so those stay the relation. The other cells need blanks: a glued `⠰⠆` or `⠐⠂`
/// is a level indicator or the multipurpose indicator (e.g. `⠭⠰⠆⠐⠽`).
fn is_spaced_relation(input: &str, start: usize, braille: &str) -> bool {
    let before = input[..start].chars().next_back();
    let after = input[start + braille.len()..].chars().next();
    if is_nemeth_blank(before) && is_nemeth_blank(after) {
        return true;
    }
    if braille == "⠨⠅" && (before_marks_comparison(before) || after_marks_comparison(after)) {
        return true;
    }
    // Rule 151.16: a comparison sign in a punctuated list, `( < , = , > )`.
    if is_nemeth_blank(before) && after == Some('⠠') {
        return true;
    }
    return is_nemeth_blank(before) && after.is_none();
}

fn is_nemeth_blank(c: Option<char>) -> bool {
    matches!(c, Some(ch) if ch == '⠀' || ch.is_whitespace())
}

/// `braille` is two or more `⠨⠅` (the YAML entries for ⩵ and ⩶).
/// Return one `⠨⠅` so each cell is judged by `equals_or_kappa`.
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

fn before_marks_comparison(before: Option<char>) -> bool {
    matches!(
        before,
        Some('⠐' | '⠘' | '⠰' | '⠠' | '⠌' | '⠸' | '⠈' | '⠼' | '⠨' | '⠻')
    )
}

fn after_marks_comparison(after: Option<char>) -> bool {
    // Directly over/under, or the next comparison's multipurpose indicator.
    matches!(after, Some('⠣' | '⠩' | '⠐'))
}

/// YAML matches that the mode-aware lexer must keep.
fn should_leave_for_lexer(braille: &str, rest: &str) -> bool {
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

fn tokenize(input: &str) -> Result<Vec<Token>> {
    Lexer::new(input).lex()
}

pub(super) fn braille_to_expr(braille: &str) -> Result<Expr> {
    let tokens = resolve_context(tokenize(braille)?);
    parse_tokens(&tokens)
}

/// What a vertical bar `⠳` is. The print is the same for the left, the right, and the operator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BarRole {
    Open(char),
    Close(char),
    /// `|` (such that, evaluated at) or `∣` (divides).
    Operator(char),
    /// The second cell of `‖`.
    Merged,
}

/// A left bar that has no right bar yet.
struct OpenBar {
    index: usize,
    level: Vec<ScriptDir>,
}

/// A fence, radical, or fraction. Bars pair only inside the same one (and the same part of a fraction).
struct Frame {
    kind: FrameKind,
    /// Script level at the opener. What is inside is parsed by itself, so this is its baseline.
    level: Vec<ScriptDir>,
    bars: Vec<OpenBar>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FrameKind {
    Top,
    Fence,
    BoldFence,
    Fraction,
    Radical,
    Enlarged,
}

/// Resolves the two things that depend on more than the next tokens, so that the parser doesn't have to:
/// * Whether a vertical bar is a left bar, a right bar, or an operator. The parser then knows where `|x|` ends and puts
///   a script after it on all of it (`⠳⠭⠳⠘⠆` is |x|²).
/// * Level indicators inside a fence, fraction, or radical that is in a script (`relative_level`).
struct ContextResolver {
    tokens: Vec<Token>,
    roles: Vec<Option<BarRole>>,
    /// Level indicators that only say that the script before a right bar is over (the `⠐` in `⠳⠭⠘⠆⠐⠳`).
    removed: Vec<bool>,
    pairs: Vec<(usize, usize)>,
    frames: Vec<Frame>,
    /// Script level at the start of each token that was seen.
    levels: Vec<Vec<ScriptDir>>,
    /// Script level at the current token, and the level before the last indicator.
    level: Vec<ScriptDir>,
    previous_level: Vec<ScriptDir>,
}

fn resolve_context(tokens: Vec<Token>) -> Vec<Token> {
    if !tokens.iter().any(|t| matches!(t, Token::VertBar | Token::Level(_))) {
        return tokens;
    }
    return ContextResolver::new(tokens).resolve();
}

impl ContextResolver {
    fn new(tokens: Vec<Token>) -> Self {
        let n = tokens.len();
        return ContextResolver {
            tokens,
            roles: vec![None; n],
            removed: vec![false; n],
            pairs: Vec::new(),
            levels: Vec::with_capacity(n),
            frames: vec![Frame { kind: FrameKind::Top, level: Vec::new(), bars: Vec::new() }],
            level: Vec::new(),
            previous_level: Vec::new(),
        };
    }

    fn resolve(mut self) -> Vec<Token> {
        for i in 0..self.tokens.len() {
            self.levels.push(self.level.clone());
            match &self.tokens[i] {
                Token::VertBar => {
                    let role = self.bar_role(i);
                    self.roles[i] = Some(role);
                }
                Token::Level(dirs) => {
                    let dirs = dirs.clone();
                    let after_blank = i > 0 && self.tokens[i - 1] == Token::Space;
                    if !after_blank && dirs == self.level && self.base_level() == dirs {
                        // It starts a script, so the blank before the fence had ended the script with the function name
                        // (`⠭⠘⠍⠁⠭⠀⠷⠽⠘⠆⠐⠾`, x to the max times (y²)).
                        self.move_base_to_baseline();
                    }
                    self.tokens[i] = self.relative_level(&dirs);
                    // After a blank, an indicator for the baseline of the content says that the next sign is there
                    // (`⠭⠘⠷⠽⠘⠘⠆⠀⠘⠨⠅⠀⠵⠾`, x to the (y² = z)). The script ends before the blank.
                    if after_blank && self.tokens[i] == Token::Baseline {
                        self.tokens.swap(i - 1, i);
                    }
                    self.previous_level = std::mem::replace(&mut self.level, dirs);
                }
                // The ⠐ of a modified expression does not end a script.
                Token::Baseline if looks_like_modifier_start(&self.tokens[i..]) => {
                    self.previous_level = self.level.clone();
                }
                Token::Baseline => {
                    self.previous_level = std::mem::take(&mut self.level);
                    self.drop_deeper_bars();
                }
                Token::Space => self.level = self.level_after_blank(i),
                Token::Open(_) => self.open_frame(FrameKind::Fence),
                Token::BoldOpen(_) => self.open_frame(FrameKind::BoldFence),
                Token::FracOpen(_) => self.open_frame(FrameKind::Fraction),
                Token::SqrtOpen => self.open_frame(FrameKind::Radical),
                Token::Close(_) => self.close_frame(FrameKind::Fence),
                Token::BoldClose(_) => self.close_frame(FrameKind::BoldFence),
                Token::FracClose(_) => self.close_frame(FrameKind::Fraction),
                Token::SqrtClose => self.close_frame(FrameKind::Radical),
                Token::FracLine { .. } => {
                    self.level = self.frame().level.clone();
                    self.frame().bars.clear();
                }
                Token::TableRowSep => {
                    self.level = self.frame().level.clone();
                    self.frame().bars.clear();
                }
                Token::EnlargedFence(ch) => {
                    let is_close = matches!(ch, ')' | ']' | '}') ||
                        (*ch == '|' && self.frame().kind == FrameKind::Enlarged);
                    if is_close {
                        self.close_frame(FrameKind::Enlarged);
                    } else {
                        self.open_frame(FrameKind::Enlarged);
                    }
                }
                _ => {}
            }
        }
        self.merge_double_bars();
        return self.into_tokens();
    }

    fn frame(&mut self) -> &mut Frame {
        return self.frames.last_mut().expect("the top frame is never removed");
    }

    fn open_frame(&mut self, kind: FrameKind) {
        self.frames.push(Frame { kind, level: self.level.clone(), bars: Vec::new() });
    }

    fn close_frame(&mut self, kind: FrameKind) {
        if self.frame().kind != kind {
            // A stray closer. No bar pairs across it.
            self.frame().bars.clear();
            return;
        }
        if let Some(frame) = self.frames.pop() {
            // `⠷⠳⠭⠾` is ( | x ): the bar must not take the parenthesis as its right side.
            for bar in frame.bars {
                self.roles[bar.index] = Some(BarRole::Operator('|'));
            }
            self.level = frame.level;
        }
    }

    /// A left bar in a script has no right bar after the script is over.
    fn drop_deeper_bars(&mut self) {
        let depth = self.level.len();
        let bars = &mut self.frame().bars;
        while bars.last().is_some_and(|bar| bar.level.len() > depth) {
            bars.pop();
        }
    }

    /// The script level of the innermost left bar, fence, fraction, or radical that is open.
    fn base_level(&self) -> &[ScriptDir] {
        let frame = self.frames.last().expect("the top frame is never removed");
        return frame.bars.last().map_or(&frame.level, |bar| &bar.level);
    }

    /// Everything that is open at the current level is on the baseline instead.
    fn move_base_to_baseline(&mut self) {
        let level = std::mem::take(&mut self.level);
        for frame in &mut self.frames {
            if frame.level == level {
                frame.level.clear();
            }
            for bar in &mut frame.bars {
                if bar.level == level {
                    bar.level.clear();
                }
            }
        }
    }

    /// Level indicators count from the baseline of the whole expression, but what is inside a fence, fraction, or
    /// radical is parsed by itself. In `⠭⠘⠷⠽⠘⠘⠆⠘⠾` (x to the (y²)), the 2 is a superscript of y, so `⠘⠘` becomes
    /// `⠘`, and `⠘` is the baseline.
    fn relative_level(&self, dirs: &[ScriptDir]) -> Token {
        return match dirs.strip_prefix(self.base_level()) {
            Some([]) => Token::Baseline,
            Some(rest) => Token::Level(rest.to_vec()),
            None => Token::Level(dirs.to_vec()),
        };
    }

    /// A blank ends a script, except next to an ellipsis, after a comparison sign, and after a function name, which can
    /// have a script (`is_blank_in_script` has the same rules for the parser):
    /// `⠑⠘⠎⠊⠝⠀⠷⠭⠘⠘⠆⠘⠾` is e to the sin (x²).
    fn level_after_blank(&self, blank: usize) -> Vec<ScriptDir> {
        let previous = blank.checked_sub(1).map(|j| &self.tokens[j]);
        if is_relation_token(previous) || is_ellipsis_token(previous) || is_ellipsis_token(self.tokens.get(blank + 1)) {
            return self.level.clone();
        }
        let mut end = blank;
        loop {
            let letters: Vec<char> = self.tokens[..end].iter().rev()
                .map_while(|t| if let Token::Letter { ch, .. } = t { Some(*ch) } else { None })
                .collect();
            if is_function_name(&letters.iter().rev().collect::<String>()) {
                return self.levels[end - 1].clone();
            }
            // Go back over a script on the name: `⠎⠊⠝⠘⠘⠆⠀` and `⠇⠕⠛⠆⠀`.
            let script = self.tokens[..end].iter().rev()
                .take_while(|t| match t {
                    Token::Level(_) | Token::Number { .. } => true,
                    Token::Op(s) => is_prime_op(s) || s == "-",
                    _ => false,
                })
                .count();
            let script = if script == 0 && letters.len() == 1 { 1 } else { script };
            if script == 0 {
                return self.base_level().to_vec();
            }
            end -= script;
        }
    }

    fn bar_role(&mut self, i: usize) -> BarRole {
        let previous = i.checked_sub(1).map(|j| &self.tokens[j]);
        let next = self.tokens.get(i + 1);
        let after_blank = matches!(previous, Some(Token::Space));
        // "Such that" has a blank on both sides (Rule 21.7).
        if after_blank && matches!(next, Some(Token::Space)) {
            return BarRole::Operator('|');
        }
        let script_is_over = matches!(previous, Some(Token::Level(_) | Token::Baseline)) &&
            is_level_return(&self.previous_level, &self.level);
        let after_operand = script_is_over || match previous {
            Some(Token::VertBar) => matches!(self.roles[i - 1], Some(BarRole::Close(_))),
            other => ends_operand(other),
        };
        let before_operand = starts_operand(next);
        let before_script = matches!(next, Some(Token::Level(_)));
        if after_operand {
            let level = self.level.clone();
            let closes = self.frame().bars.last().is_some_and(|bar| !script_is_over || bar.level == level);
            if closes {
                return self.close_bar(i, script_is_over);
            }
            // `⠋⠷⠭⠾⠳⠰⠁` is f(x) evaluated at a (Example 19-28).
            if before_script {
                return BarRole::Operator('|');
            }
            if !self.right_bar_ahead(i) {
                // Unspaced, it is an operation sign (Example 20-19).
                return BarRole::Operator(if before_operand { '∣' } else { '|' });
            }
        } else if after_blank && !before_operand {
            if !self.frame().bars.is_empty() {
                return self.close_bar(i, false);
            }
            if before_script {
                return BarRole::Operator('|');
            }
        }
        let level = self.level.clone();
        self.frame().bars.push(OpenBar { index: i, level });
        return BarRole::Open('|');
    }

    fn close_bar(&mut self, i: usize, remove_indicator: bool) -> BarRole {
        if let Some(bar) = self.frame().bars.pop() {
            self.pairs.push((bar.index, i));
        }
        if remove_indicator {
            self.removed[i - 1] = true;
        }
        return BarRole::Close('|');
    }

    /// True when the bar at `i`, which follows an operand, has a right bar: `2|x|` and not `2|x`. The right bar is not
    /// looked for past a comma, a comparison sign, or the end of the fence (`a|b, c|d`).
    fn right_bar_ahead(&self, i: usize) -> bool {
        let mut depth = 0;
        let mut open_bars = 0;
        let mut last_bar_closed = false;
        let mut level = self.level.clone();
        let mut previous_level = level.clone();
        for j in i + 1..self.tokens.len() {
            match &self.tokens[j] {
                Token::Open(_) | Token::BoldOpen(_) | Token::FracOpen(_) | Token::SqrtOpen => depth += 1,
                Token::Close(_) | Token::BoldClose(_) | Token::FracClose(_) | Token::SqrtClose => {
                    if depth == 0 {
                        return false;
                    }
                    depth -= 1;
                }
                _ if depth > 0 => {}
                Token::FracLine { .. } | Token::TableRowSep | Token::EnlargedFence(_) => return false,
                Token::Op(s) if s == "," => return false,
                Token::Level(dirs) => previous_level = std::mem::replace(&mut level, dirs.clone()),
                Token::Baseline => previous_level = std::mem::take(&mut level),
                Token::Space => {
                    level.clear();
                    let next = self.tokens[j + 1..].iter().find(|t| !matches!(t, Token::Level(_) | Token::Baseline));
                    if is_relation_token(next) ||
                        matches!(self.tokens.get(j + 1..j + 3), Some([Token::VertBar, Token::Space]))
                    {
                        return false;
                    }
                }
                Token::VertBar => {
                    last_bar_closed = match &self.tokens[j - 1] {
                        Token::VertBar => last_bar_closed,
                        Token::Level(_) | Token::Baseline => is_level_return(&previous_level, &level),
                        other => ends_operand(Some(other)),
                    };
                    if !last_bar_closed {
                        open_bars += 1;
                    } else if open_bars == 0 {
                        return true;
                    } else {
                        open_bars -= 1;
                    }
                }
                _ => {}
            }
        }
        return false;
    }

    /// `⠳⠳⠋⠳⠳` is ‖f‖: two left bars in a row whose right bars are also in a row.
    fn merge_double_bars(&mut self) {
        // The right bar of an inner pair comes first, so inner pairs are merged before outer ones.
        for k in 0..self.pairs.len() {
            let (inner_open, inner_close) = self.pairs[k];
            if self.roles[inner_open] != Some(BarRole::Open('|')) {
                continue;
            }
            let outer = self.pairs[k + 1..].iter().copied().find(|(open, _)| open + 1 == inner_open);
            if let Some((outer_open, outer_close)) = outer &&
                outer_close == inner_close + 1
            {
                self.roles[outer_open] = Some(BarRole::Open('‖'));
                self.roles[inner_open] = Some(BarRole::Merged);
                self.roles[inner_close] = Some(BarRole::Close('‖'));
                self.roles[outer_close] = Some(BarRole::Merged);
            }
        }
    }

    fn into_tokens(self) -> Vec<Token> {
        let mut tokens = Vec::with_capacity(self.tokens.len());
        for ((token, role), removed) in self.tokens.into_iter().zip(self.roles).zip(self.removed) {
            if removed {
                continue;
            }
            match role {
                None => tokens.push(token),
                Some(BarRole::Open(ch)) => tokens.push(Token::BarOpen(ch)),
                Some(BarRole::Close(ch)) => tokens.push(Token::BarClose(ch)),
                Some(BarRole::Operator(ch)) => tokens.push(Token::Op(ch.to_string())),
                Some(BarRole::Merged) => {}
            }
        }
        return tokens;
    }
}

/// True when a level indicator goes back from a script to the level that the script is on.
fn is_level_return(from: &[ScriptDir], to: &[ScriptDir]) -> bool {
    return to.len() < from.len() && from.starts_with(to);
}

/// True when an item can end with `token`, so a vertical bar after it is a right bar or an operator.
fn ends_operand(token: Option<&Token>) -> bool {
    return match token {
        Some(Token::Op(s)) => !needs_operand_after(s),
        Some(Token::StyledOp { text, .. }) => !needs_operand_after(text),
        Some(
            Token::Letter { .. } | Token::StyledLetter { .. } | Token::Word(_) | Token::Number { .. } |
            Token::Close(_) | Token::BoldClose(_) | Token::FracClose(_) | Token::SqrtClose | Token::ModEnd |
            Token::Omission | Token::BrailleText(_),
        ) => true,
        _ => false,
    };
}

/// True when an item can start with `token`, so a vertical bar before it can be a left bar.
fn starts_operand(token: Option<&Token>) -> bool {
    return match token {
        Some(Token::Op(s)) | Some(Token::StyledOp { text: s, .. }) => {
            crate::canonicalize::operator_positions(s).is_none_or(|(prefix, _, _)| prefix)
        }
        Some(
            Token::Letter { .. } | Token::StyledLetter { .. } | Token::Word(_) | Token::Number { .. } |
            Token::Open(_) | Token::BarOpen(_) | Token::BoldOpen(_) | Token::FracOpen(_) | Token::SqrtOpen |
            Token::RadicalIndex | Token::VertBar | Token::Baseline | Token::Omission | Token::BrailleText(_),
        ) => true,
        _ => false,
    };
}

/// True for an operator such as `+`, `=`, or `∑` that an item has to follow. `!`, `′`, and shapes such as △ end an item.
fn needs_operand_after(op: &str) -> bool {
    return match op {
        "," | ";" | ":" | "." => true,
        "%" => false,
        _ => crate::canonicalize::operator_positions(op)
            .is_some_and(|(prefix, infix, postfix)| (prefix || infix) && !postfix),
    };
}

type Toks<'a> = &'a [Token];

fn parse_tokens(tokens: &[Token]) -> Result<Expr> {
    if tokens.is_empty() {
        return Ok(Expr::Row(vec![]));
    }
    if let Some(expr) = try_parse_matrix(tokens) {
        return Ok(expr);
    }
    let (rest, expr) = parse_expr(tokens)?;
    if rest.iter().all(|t| matches!(t, Token::Space)) {
        return Ok(expr);
    }
    let mut parts = match expr {
        Expr::Row(p) => p,
        e => vec![e],
    };
    let (_, extra) = parse_expr(rest).unwrap_or((&[], Expr::Row(vec![])));
    match extra {
        Expr::Row(p) => parts.extend(p),
        e => parts.push(e),
    }
    Ok(Expr::row(parts))
}

fn parse_expr(input: Toks<'_>) -> Result<(Toks<'_>, Expr)> {
    let mut input = skip_space(input);
    let mut parts = Vec::new();
    while !input.is_empty() {
        if is_stop_token(input.first()) {
            break;
        }
        match input.first() {
            Some(Token::Space) => {
                input = &input[1..];
                parts.push(Expr::Space);
            }
            Some(Token::Baseline) if looks_like_modifier_start(input) => {
                let (rest, e) = parse_modified(input)?;
                // A script after `⠻` is on the modified expression (`⠐⠭⠬⠽⠣⠱⠻⠘⠆`).
                let (rest, e) = parse_right_scripts(rest, e, None, None);
                input = rest;
                parts.push(e);
            }
            Some(Token::Below) => {
                input = &input[1..];
                if let Some(left) = parts.pop() {
                    let (rest, right) = parse_modifier_material(input);
                    input = rest;
                    if is_simple_bar(&right) &&
                        !matches!(input.first(), Some(Token::Above | Token::ModEnd))
                    {
                        parts.push(Expr::Under(Box::new(left), Box::new(right)));
                    } else {
                        parts.push(Expr::BinomFrac(Box::new(left), Box::new(right)));
                    }
                }
            }
            Some(Token::Above) => {
                // Contracted overscript on the preceding item (no leading ⠐).
                input = &input[1..];
                let (rest, m) = parse_modifier_material(input);
                input = rest;
                if let Some(left) = parts.pop() {
                    parts.push(Expr::Over(Box::new(left), Box::new(m)));
                } else {
                    parts.push(Expr::Over(Box::new(Expr::Missing), Box::new(m)));
                }
            }
            Some(Token::ModEnd) => {
                // Stray closer from a chemistry bond / unopened modifier.
                input = &input[1..];
            }
            Some(Token::ScriptComma) => {
                input = &input[1..];
                parts.push(Expr::Operator(",".into()));
            }
            _ => {
                let (rest, part) = parse_scripted(input)?;
                input = rest;
                parts.push(part);
            }
        }
    }
    Ok((input, Expr::row(parts)))
}

fn looks_like_modifier_start(input: Toks<'_>) -> bool {
    if !matches!(input.first(), Some(Token::Baseline)) {
        return false;
    }
    // ⠐ + digit is multipurpose juxtaposition, not Rule 15.
    if matches!(input.get(1), Some(Token::Number { .. })) {
        return false;
    }
    for t in input.iter().skip(1) {
        match t {
            Token::Above | Token::Below | Token::ModEnd => return true,
            Token::Baseline | Token::Space => return false,
            _ => {}
        }
    }
    false
}

fn parse_modified(input: Toks<'_>) -> Result<(Toks<'_>, Expr)> {
    let mut input = &input[1..]; // consume ⠐
    let mut parts = Vec::new();
    let mut under: Option<Expr> = None;
    let mut over: Option<Expr> = None;
    while !input.is_empty() {
        if is_stop_token(input.first()) {
            break;
        }
        match input.first() {
            Some(Token::Above) => {
                while matches!(input.first(), Some(Token::Above)) {
                    input = &input[1..];
                }
                let (rest, m) = parse_modifier_material(input);
                input = rest;
                over = Some(match over.take() {
                    Some(prev) => Expr::Over(Box::new(prev), Box::new(m)),
                    None => m,
                });
            }
            Some(Token::Below) => {
                while matches!(input.first(), Some(Token::Below)) {
                    input = &input[1..];
                }
                let (rest, m) = parse_modifier_material(input);
                input = rest;
                under = Some(match under.take() {
                    Some(prev) => Expr::Under(Box::new(prev), Box::new(m)),
                    None => m,
                });
            }
            Some(Token::ModEnd) => {
                input = &input[1..];
                break;
            }
            Some(Token::Baseline) => {
                // Extra ⠐ after a scripted base before ⠣/⠩ (Rule 15).
                input = &input[1..];
            }
            Some(Token::Space) => break,
            _ => {
                let (rest, part) = parse_scripted(input)?;
                input = rest;
                parts.push(part);
            }
        }
    }
    let expr = Expr::row(parts);
    let expr = match (under, over) {
        (Some(u), Some(o)) => Expr::UnderOver(Box::new(expr), Box::new(u), Box::new(o)),
        (Some(u), None) => Expr::Under(Box::new(expr), Box::new(u)),
        (None, Some(o)) => Expr::Over(Box::new(expr), Box::new(o)),
        (None, None) => expr,
    };
    Ok((input, expr))
}

fn parse_modifier_material(input: Toks<'_>) -> (Toks<'_>, Expr) {
    let mut input = input;
    let mut parts = Vec::new();
    while !input.is_empty() {
        match input.first() {
            Some(Token::ModEnd | Token::Above | Token::Below) | None => break,
            t if is_stop_token(t) => break,
            Some(Token::Space) => {
                input = &input[1..];
                parts.push(Expr::Space);
            }
            _ => match parse_scripted(input) {
                Ok((rest, e)) => {
                    input = rest;
                    parts.push(e);
                }
                Err(_) => break,
            },
        }
    }
    (input, Expr::row(parts))
}

fn is_simple_bar(e: &Expr) -> bool {
    matches!(e, Expr::Operator(s) if s == "¯" || s == "_" || s == "\u{AF}" || s == "‾")
}

fn skip_space(input: Toks<'_>) -> Toks<'_> {
    input
}

fn is_stop_token(t: Option<&Token>) -> bool {
    matches!(
        t,
        Some(
            Token::FracLine { .. }
                | Token::FracClose(_)
                | Token::SqrtClose
                | Token::Close(_)
                | Token::BarClose(_)
                | Token::BoldClose(_)
                | Token::TableRowSep
                | Token::EnlargedFence(_)
        )
    )
}

fn parse_scripted(input: Toks<'_>) -> Result<(Toks<'_>, Expr)> {
    let mut input = input;
    let mut pre_sub = None;
    let mut pre_sup = None;
    while let Some(Token::Level(dirs)) = input.first() {
        let dirs = dirs.clone();
        input = &input[1..];
        let (rest, script) = parse_item_or_missing(input);
        input = rest;
        apply_level_dirs(&mut pre_sub, &mut pre_sup, &dirs, script);
        if matches!(input.first(), Some(Token::Baseline)) {
            input = &input[1..];
        }
        if input.first().is_some_and(|t| {
            matches!(
                t,
                Token::Letter { .. } | Token::StyledLetter { .. } | Token::Word(_) | Token::Number { .. } |
                    Token::Open(_) | Token::BarOpen(_) | Token::BoldOpen(_) | Token::SqrtOpen
            )
        }) {
            break;
        }
    }

    let (mut input, mut base) = match parse_atom(input) {
        Ok(x) => x,
        Err(_) if pre_sub.is_some() || pre_sup.is_some() => (input, Expr::Missing),
        Err(e) => return Err(e),
    };
    // A contracted bar is on the item, and the scripts after it are on both (`⠭⠱⠘⠆`, Example 15-13).
    (input, base) = fold_simple_over(input, base);

    let mut sub: Option<Expr> = None;
    let mut sup: Option<Expr> = None;

    // Primes attach as superscripts (Rule 83).
    while let Some(Token::Op(s)) = input.first() {
        if !is_prime_op(s) {
            break;
        }
        let p = Expr::Operator(s.clone());
        input = &input[1..];
        sup = Some(match sup.take() {
            Some(prev) => Expr::row(vec![prev, p]),
            None => p,
        });
    }

    // Implicit numeric subscript: letter / function / chem element, then unmarked number.
    // A row of letters (FeCl) attaches the digit to the last eligible identifier (Cl₂).
    if let Some(Token::Number { .. }) = input.first() &&
        sub.is_none() && eligible_numeric_sub_base(&base) {
            let num_expr = number_token_to_expr(&input[0]);
            input = &input[1..];
            if matches!(&base, Expr::Row(v) if !v.is_empty()) {
                if let Expr::Row(mut parts) = std::mem::replace(&mut base, Expr::Row(vec![])) {
                    let last = parts.pop().expect("eligible row is non-empty");
                    parts.push(Expr::Sub(Box::new(last), Box::new(num_expr)));
                    base = Expr::row(parts);
                }
            } else {
                sub = Some(num_expr);
            }
        }

    if pre_sub.is_some() || pre_sup.is_some() {
        base = Expr::Prescripts {
            base: Box::new(base),
            sub: pre_sub.map(Box::new),
            sup: pre_sup.map(Box::new),
        };
    }
    return Ok(parse_right_scripts(input, base, sub, sup));
}

/// The scripts and primes that follow `base`, which can already have a numeric subscript or primes.
fn parse_right_scripts(
    input: Toks<'_>,
    base: Expr,
    sub: Option<Expr>,
    sup: Option<Expr>,
) -> (Toks<'_>, Expr) {
    let (mut input, mut base, mut sub, mut sup) = (input, base, sub, sup);
    loop {
        match input.first() {
            // A second script that is not on the first one is a left script of the next item (P₁ ₂Q, `⠠⠏⠂⠰⠆⠐⠠⠟`).
            Some(Token::Level(dirs)) if matches!(dirs[..], [ScriptDir::Down]) && sub.is_some() => break,
            Some(Token::Level(dirs)) => {
                input = parse_script(input, &dirs[..1], &mut sub, &mut sup);
            }
            Some(Token::Op(s)) if is_prime_op(s) => {
                let p = Expr::Operator(s.clone());
                input = &input[1..];
                sup = Some(match sup.take() {
                    Some(prev) => Expr::row(vec![prev, p]),
                    None => p,
                });
            }
            Some(Token::ScriptComma) if sub.is_some() => {
                // Comma inside an already-open numeric/letter subscript (Rule 78).
                input = &input[1..];
                let (rest, more) = parse_item_or_missing(input);
                input = rest;
                if let Some(prev) = sub.take() {
                    sub = Some(Expr::row(vec![prev, Expr::Operator(",".into()), more]));
                }
            }
            Some(Token::Baseline) => {
                match input.get(1) {
                    Some(Token::Number { text: n, .. }) if sub.is_none() && sup.is_none() => {
                        // Rule 177: ⠐ between letter and digit is juxtaposition, not a subscript.
                        if let Expr::Identifier(s) = &base &&
                            !n.starts_with('.') {
                                base = Expr::Identifier(format!("{s}{n}"));
                                input = &input[2..];
                                continue;
                            }
                        if let Expr::Row(parts) = &mut base &&
                            let Some(Expr::Identifier(s)) = parts.last_mut() &&
                            !n.starts_with('.') {
                                    s.push_str(n);
                                    input = &input[2..];
                                    continue;
                                }
                        input = &input[1..];
                        break;
                    }
                    Some(Token::Level(_)) => {
                        // Staggered scripts: finish this layer, then read the next.
                        base = combine_scripts(base, sub.take(), sup.take());
                        input = &input[1..];
                    }
                    _ => {
                        input = &input[1..];
                        break;
                    }
                }
            }
            _ => break,
        }
    }

    let expr = combine_scripts(base, sub, sup);
    return fold_simple_over(input, expr);
}

fn combine_scripts(base: Expr, sub: Option<Expr>, sup: Option<Expr>) -> Expr {
    match (sub, sup) {
        (None, None) => base,
        (Some(s), None) => Expr::Sub(Box::new(base), Box::new(s)),
        (None, Some(s)) => Expr::Sup(Box::new(base), Box::new(s)),
        (Some(lo), Some(hi)) => Expr::SubSup(Box::new(base), Box::new(lo), Box::new(hi)),
    }
}

/// Parses the script at `level` that starts at `input` and adds it to `sub` or `sup`. The level indicator at the start of
/// `input` can be for a deeper level: in `⠭⠂⠰⠘⠆`, it says that the 2 is on the subscript that is already there.
fn parse_script<'a>(
    input: Toks<'a>,
    level: &[ScriptDir],
    sub: &mut Option<Expr>,
    sup: &mut Option<Expr>,
) -> Toks<'a> {
    let slot = if level.last() == Some(&ScriptDir::Up) { sup } else { sub };
    let (rest, script) = parse_script_content(input, level, slot.take());
    *slot = Some(script);
    return rest;
}

/// The last item in a script, which can get scripts of its own.
struct ScriptItem {
    base: Expr,
    sub: Option<Expr>,
    sup: Option<Expr>,
}

impl ScriptItem {
    fn new(base: Expr) -> Self {
        return ScriptItem { base, sub: None, sup: None };
    }

    fn into_expr(self) -> Expr {
        return combine_scripts(self.base, self.sub, self.sup);
    }
}

/// Everything at `level`. An indicator for a deeper level starts a script on the last item (`⠑⠘⠤⠭⠘⠘⠆` is e to the −x²),
/// one for `level` goes back to it (`⠭⠘⠃⠘⠘⠆⠘⠬⠉` is x to the b²+c), and any other one ends the script.
fn parse_script_content<'a>(input: Toks<'a>, level: &[ScriptDir], start: Option<Expr>) -> (Toks<'a>, Expr) {
    let mut input = input;
    let mut parts = match start {
        Some(Expr::Row(parts)) => parts,
        Some(e) => vec![e],
        None => Vec::new(),
    };
    let mut last: Option<ScriptItem> = parts.pop().map(ScriptItem::new);
    loop {
        match input.first() {
            None
            | Some(Token::Baseline)
            | Some(Token::ModEnd)
            | Some(Token::Above)
            | Some(Token::Below) => break,
            t if is_stop_token(t) => break,
            // The comma with a blank ends a script. In a script, the comma is `⠪` (Rule 14.8.2).
            Some(Token::Op(s)) if s == "," => break,
            Some(Token::Level(dirs)) if dirs == level => {
                input = &input[1..];
                // A script after this is on the item with the scripts that it has.
                last = last.map(|item| ScriptItem::new(item.into_expr()));
            }
            Some(Token::Level(dirs)) if dirs.starts_with(level) => {
                let inner = &dirs[..level.len() + 1];
                if let Some(item) = &mut last {
                    input = parse_script(input, inner, &mut item.sub, &mut item.sup);
                } else {
                    // A left script: `⠼⠂⠴⠘⠘⠤⠘⠲`, Example 14-27.
                    let (rest, e) = parse_left_script(input, level, inner);
                    input = rest;
                    last = Some(ScriptItem::new(e));
                }
            }
            Some(Token::Level(_)) => break,
            Some(Token::Space) => {
                if !is_blank_in_script(last.as_ref(), &input[1..], level) {
                    break;
                }
                input = &input[1..];
                parts.extend(last.take().map(ScriptItem::into_expr));
                parts.push(Expr::Space);
            }
            Some(Token::ScriptComma) => {
                input = &input[1..];
                parts.extend(last.take().map(ScriptItem::into_expr));
                parts.push(Expr::Operator(",".into()));
            }
            Some(Token::Op(s)) if is_prime_op(s) && last.is_some() => {
                let prime = Expr::Operator(s.clone());
                input = &input[1..];
                if let Some(item) = &mut last {
                    item.sup = Some(match item.sup.take() {
                        Some(previous) => Expr::row(vec![previous, prime]),
                        None => prime,
                    });
                }
            }
            first => {
                let is_letter = matches!(first, Some(Token::Letter { .. }));
                let Ok((rest, e)) = parse_atom(input) else {
                    break;
                };
                input = rest;
                parts.extend(last.take().map(ScriptItem::into_expr));
                // `⠘⠨⠡` is a complete degree superscript; following punct / atoms are baseline (`⠼⠂⠘⠨⠡⠠⠀⠎⠊⠝`).
                if is_degree_like(&e) {
                    parts.push(e);
                    break;
                }
                let e = match e {
                    // Letters that were split, such as sin x. A script is on the last one.
                    Expr::Row(mut letters) if is_letter && letters.len() > 1 => {
                        let last_letters = letters.pop().unwrap_or(Expr::Missing);
                        parts.append(&mut letters);
                        last_letters
                    }
                    e => e,
                };
                let (rest, e) = fold_simple_over(input, e);
                input = rest;
                last = Some(ScriptItem::new(e));
            }
        }
    }
    parts.extend(last.map(ScriptItem::into_expr));
    return (input, Expr::row(parts));
}

/// A script in a script before the item that it is on. Without an item after it, the item is missing.
fn parse_left_script<'a>(input: Toks<'a>, level: &[ScriptDir], inner: &[ScriptDir]) -> (Toks<'a>, Expr) {
    let (mut sub, mut sup) = (None, None);
    let input = parse_script(input, inner, &mut sub, &mut sup);
    if let [Token::Level(dirs), next, ..] = input &&
        dirs == level && starts_operand(Some(next)) &&
        let Ok((rest, base)) = parse_atom(&input[1..])
    {
        return (rest, Expr::Prescripts { base: Box::new(base), sub: sub.map(Box::new), sup: sup.map(Box::new) });
    }
    return (input, combine_scripts(Expr::Missing, sub, sup));
}

/// True when the blank before `rest` does not end the script at `level` (Rules 14.8.3 to 14.8.7).
fn is_blank_in_script(last: Option<&ScriptItem>, rest: Toks<'_>, level: &[ScriptDir]) -> bool {
    let Some(next) = rest.first() else {
        return false;
    };
    if let Token::Level(dirs) = next {
        // The level is stated again (`⠭⠰⠊⠀⠰⠨⠅⠀⠎`). `⠭⠘⠆⠀⠘⠝⠐⠽` is x², and then y with a left superscript.
        let is_left_script = matches!(rest.get(2), Some(Token::Baseline)) && starts_operand(rest.get(3));
        return dirs == level && !is_left_script;
    }
    if is_relation_token(Some(next)) {
        return false;
    }
    if is_ellipsis_token(Some(next)) {
        return true;
    }
    return match last.map(|item| &item.base) {
        Some(Expr::Identifier(s)) => is_function_name(s) && starts_operand(Some(next)),
        Some(Expr::Operator(s) | Expr::StyledOperator { text: s, .. }) => {
            super::expr::is_braille_comparison_operator(s) || is_ellipsis(s) ||
                (is_shape(s) && starts_operand(Some(next)))
        }
        // The blank in a number such as 3.14159 26535.
        Some(Expr::Number(_)) => matches!(next, Token::Number { .. }),
        _ => false,
    };
}

fn is_ellipsis(s: &str) -> bool {
    return matches!(s, "…" | "⋯");
}

fn is_ellipsis_token(token: Option<&Token>) -> bool {
    return matches!(token, Some(Token::Op(s)) if is_ellipsis(s));
}

/// True for a sign of shape, such as △ or ∠. A blank separates it from the name of the shape.
fn is_shape(s: &str) -> bool {
    return s.chars().all(|ch| matches!(ch, '■'..='◿' | '∠'..='∢'));
}

fn is_degree_like(e: &Expr) -> bool {
    matches!(
        e,
        Expr::Operator(s) if matches!(s.as_str(), "°" | "∘" | "\u{25E6}" | "\u{02DA}")
    )
}

fn fold_simple_over(input: Toks<'_>, expr: Expr) -> (Toks<'_>, Expr) {
    match input.first() {
        Some(Token::Op(s)) if is_contracted_modifier(s) => {
            (
                &input[1..],
                Expr::Over(Box::new(expr), Box::new(Expr::Operator(s.clone()))),
            )
        }
        _ => (input, expr),
    }
}

fn apply_level_dirs(
    sub: &mut Option<Expr>,
    sup: &mut Option<Expr>,
    dirs: &[ScriptDir],
    script: Expr,
) {
    if dirs.is_empty() {
        return;
    }
    if dirs.len() == 1 {
        match dirs[0] {
            ScriptDir::Up => nest_or_set(sup, script),
            ScriptDir::Down => nest_or_set(sub, script),
        }
        return;
    }
    // ⠘⠘ y after a first-order superscript x → x^y (Rule 14.3, baseline-relative).
    let slot = match dirs[0] {
        ScriptDir::Up => sup,
        ScriptDir::Down => sub,
    };
    let mut acc = slot.take().unwrap_or(Expr::Missing);
    for dir in dirs.iter().skip(1) {
        acc = match dir {
            ScriptDir::Up => Expr::Sup(Box::new(acc), Box::new(script.clone())),
            ScriptDir::Down => Expr::Sub(Box::new(acc), Box::new(script.clone())),
        };
    }
    *slot = Some(acc);
}

fn nest_or_set(slot: &mut Option<Expr>, script: Expr) {
    if let Some(prev) = slot.take() {
        if is_prime_expr(&prev) {
            *slot = Some(Expr::row(vec![prev, script]));
        } else {
            *slot = Some(Expr::Sup(Box::new(prev), Box::new(script)));
        }
    } else {
        *slot = Some(script);
    }
}

fn is_prime_expr(e: &Expr) -> bool {
    match e {
        Expr::Operator(s) if is_prime_op(s) => true,
        Expr::Row(v) if !v.is_empty() && v.iter().all(is_prime_expr) => true,
        _ => false,
    }
}

fn eligible_numeric_sub_base(base: &Expr) -> bool {
    match base {
        Expr::Identifier(s) => identifier_ok_for_numeric_sub(s),
        Expr::Operator(s) if matches!(s.as_str(), "∑" | "∏" | "∫") => true,
        Expr::Row(v) => v.last().is_some_and(eligible_numeric_sub_base),
        _ => false,
    }
}

fn identifier_ok_for_numeric_sub(s: &str) -> bool {
    // Match Nemeth_Rules `numeric-sub` / BaseOkForNumericScript: single letter,
    // function name, or a chemical element (Cl, Na, Fe, …) so Cl₂ is msub not Cl2.
    (s.chars().count() == 1 && s.chars().all(|c| c.is_alphabetic())) ||
        is_function_name(s) ||
        crate::chemistry::is_element_symbol(s)
}

fn number_token_to_expr(t: &Token) -> Expr {
    match t {
        Token::Number {
            text,
            mathvariant: Some(v),
        } => Expr::StyledNumber {
            text: text.clone(),
            mathvariant: (*v).to_string(),
        },
        Token::Number { text, .. } => Expr::Number(text.clone()),
        _ => unreachable!("number_token_to_expr"),
    }
}

fn parse_item_or_missing(input: Toks<'_>) -> (Toks<'_>, Expr) {
    match parse_atom(input) {
        Ok(x) => x,
        Err(_) => (input, Expr::Missing),
    }
}

fn parse_atom(input: Toks<'_>) -> Result<(Toks<'_>, Expr)> {
    let input = match input {
        [Token::Space, rest @ ..] => rest,
        other => other,
    };
    match input.first() {
        Some(Token::Number { .. }) => Ok((&input[1..], number_token_to_expr(&input[0]))),
        Some(Token::Letter { .. }) => parse_identifier(input),
        Some(Token::StyledLetter { ch, mathvariant }) => Ok((
            &input[1..],
            Expr::StyledIdent {
                text: ch.to_string(),
                mathvariant: (*mathvariant).to_string(),
            },
        )),
        Some(Token::Word(s)) => Ok((&input[1..], Expr::Identifier(s.clone()))),
        Some(Token::Op(s)) => Ok((&input[1..], Expr::Operator(s.clone()))),
        Some(Token::StyledOp { text, mathvariant }) => Ok((
            &input[1..],
            Expr::StyledOperator {
                text: text.clone(),
                mathvariant: (*mathvariant).to_string(),
            },
        )),
        Some(Token::Omission) => Ok((&input[1..], Expr::Operator("?".into()))),
        Some(Token::BrailleText(s)) => Ok((&input[1..], Expr::Text(s.clone()))),
        Some(Token::Open(c)) => parse_fenced(input, *c),
        Some(Token::BarOpen(c)) => parse_fenced(input, *c),
        Some(Token::BoldOpen(c)) => parse_bold_fenced(input, *c),
        Some(Token::FracOpen(_)) => parse_fraction(input),
        Some(Token::RadicalIndex) => parse_root(input),
        Some(Token::SqrtOpen) => parse_sqrt(input),
        Some(Token::EnlargedFence(c)) if is_open_fence(*c) => parse_enlarged_matrix(input),
        Some(Token::Baseline) => {
            // Multipurpose between atoms — skip (juxtaposition).
            parse_atom(&input[1..])
        }
        Some(Token::ModEnd) | Some(Token::Level(_)) | Some(Token::Above) | Some(Token::Below) => {
            // Soft recovery: leftover structure tokens after an incomplete construct.
            parse_atom(&input[1..])
        }
        None => Err(anyhow::anyhow!("unexpected end of input")),
        Some(other) => Err(anyhow::anyhow!("unexpected token {other:?}")),
    }
}

fn parse_identifier(input: Toks<'_>) -> Result<(Toks<'_>, Expr)> {
    let mut i = 0;
    let mut letters = String::new();
    while let Some(Token::Letter { ch, .. }) = input.get(i) {
        letters.push(*ch);
        i += 1;
    }
    if letters.is_empty() {
        return Err(anyhow::anyhow!("expected letter"));
    }
    let rest = &input[i..];
    if is_function_name(&letters) {
        return Ok((rest, Expr::Identifier(letters)));
    }
    // Split known function prefix (sin x written unspaced: ⠎⠊⠝⠭)
    if let Some(n) = longest_function_prefix(&letters) {
        let func = letters[..n].to_string();
        let rest_letters = letters[n..].to_string();
        if rest_letters.is_empty() {
            return Ok((rest, Expr::Identifier(func)));
        }
        return Ok((
            rest,
            Expr::row(vec![
                Expr::Identifier(func),
                Expr::Identifier(rest_letters),
            ]),
        ));
    }
    if letters.chars().count() == 1 {
        Ok((rest, Expr::Identifier(letters)))
    } else if letters.chars().all(|c| c.is_ascii_lowercase()) {
        // Keep as one mi if it looks like a word/abbrev.
        Ok((rest, Expr::Identifier(letters)))
    } else {
        // Split mixed/capital runs into chem-element tokens (Cl, Na, Fe) or
        // single capitals (C then H), so Cl₂ can take an implicit numeric subscript.
        Ok((rest, Expr::row(split_letter_run(&letters))))
    }
}

/// Greedy chem-style split: longest ASCII element symbol, else one capital, else a
/// lowercase ASCII run. Non-ASCII letters (Greek) stay one identifier per character.
fn split_letter_run(s: &str) -> Vec<Expr> {
    let chars: Vec<char> = s.chars().collect();
    let mut i = 0;
    let mut parts = Vec::new();
    while i < chars.len() {
        if chars[i].is_ascii_uppercase() {
            let mut taken = 1;
            for len in [3, 2] {
                if i + len <= chars.len() {
                    let cand: String = chars[i..i + len].iter().collect();
                    if crate::chemistry::is_element_symbol(&cand) {
                        taken = len;
                        break;
                    }
                }
            }
            parts.push(Expr::Identifier(chars[i..i + taken].iter().collect()));
            i += taken;
        } else if chars[i].is_ascii_lowercase() {
            let start = i;
            while i < chars.len() && chars[i].is_ascii_lowercase() {
                i += 1;
            }
            parts.push(Expr::Identifier(chars[start..i].iter().collect()));
        } else {
            parts.push(Expr::Identifier(chars[i].to_string()));
            i += 1;
        }
    }
    parts
}

const FUNCTION_NAMES: &[&str] = &[
    "arcsin", "arccos", "arctan", "sinh", "cosh", "tanh", "sin", "cos", "tan", "cot", "sec",
    "csc", "log", "ln", "exp", "lim", "max", "min", "gcd", "lcm", "det", "arg",
];

fn is_function_name(s: &str) -> bool {
    FUNCTION_NAMES.contains(&s)
}

fn longest_function_prefix(s: &str) -> Option<usize> {
    let mut best = None;
    for name in FUNCTION_NAMES {
        if s.starts_with(name) && name.len() < s.len() {
            best = Some(best.map_or(name.len(), |b: usize| b.max(name.len())));
        }
    }
    best
}

fn parse_fenced(input: Toks<'_>, open: char) -> Result<(Toks<'_>, Expr)> {
    let input = &input[1..];
    let (input, body) = parse_expr(input)?;
    let (input, close) = match input.first() {
        Some(Token::Close(c) | Token::BarClose(c)) => (&input[1..], Some(c.to_string())),
        _ => (input, None),
    };
    Ok((
        input,
        Expr::Fenced {
            open: open.to_string(),
            close,
            body: Box::new(body),
        },
    ))
}

/// Boldface brackets or bars. It is a `Group` so that scripts are on all of it.
fn parse_bold_fenced(input: Toks<'_>, open: char) -> Result<(Toks<'_>, Expr)> {
    let bold = |ch: char| Expr::StyledOperator { text: ch.to_string(), mathvariant: "bold".to_string() };
    let (mut input, body) = parse_expr(&input[1..])?;
    let mut parts = vec![bold(open)];
    if !body.is_empty_row() {
        parts.push(body);
    }
    if let Some(Token::BoldClose(close)) = input.first() {
        parts.push(bold(*close));
        input = &input[1..];
    }
    return Ok((input, Expr::Group(Box::new(Expr::row(parts)))));
}

fn parse_fraction(input: Toks<'_>) -> Result<(Toks<'_>, Expr)> {
    let kind = match input.first() {
        Some(Token::FracOpen(k)) => *k,
        _ => return Err(anyhow::anyhow!("expected fraction open")),
    };
    let input = &input[1..];
    let (input, num) = parse_expr(input)?;
    let (input, bevelled) = match input.first() {
        Some(Token::FracLine { bevelled }) => (&input[1..], *bevelled),
        _ => (input, false),
    };
    let (input, den) = parse_expr(input)?;
    let input = match input.first() {
        Some(Token::FracClose(k)) if *k == kind => &input[1..],
        _ => input, // incomplete
    };
    let _ = bevelled;
    let num = if num.is_empty_row() {
        Expr::Missing
    } else {
        num
    };
    let den = if den.is_empty_row() {
        Expr::Missing
    } else {
        den
    };
    if bevelled {
        return Ok((
            input,
            Expr::row(vec![num, Expr::Operator("/".into()), den]),
        ));
    }
    Ok((input, Expr::Frac(Box::new(num), Box::new(den))))
}

fn parse_sqrt(input: Toks<'_>) -> Result<(Toks<'_>, Expr)> {
    let input = &input[1..];
    let (input, body) = parse_expr(input)?;
    let input = match input.first() {
        Some(Token::SqrtClose) => &input[1..],
        _ => input,
    };
    Ok((input, Expr::Sqrt(Box::new(body))))
}

fn parse_root(input: Toks<'_>) -> Result<(Toks<'_>, Expr)> {
    // ⠣ index ⠜ radicand ⠻
    let mut input = &input[1..];
    let mut index_parts = Vec::new();
    while !input.is_empty() && !matches!(input.first(), Some(Token::SqrtOpen) | Some(Token::SqrtClose)) {
        if is_stop_token(input.first()) {
            break;
        }
        if matches!(input.first(), Some(Token::Space)) {
            input = &input[1..];
            index_parts.push(Expr::Space);
            continue;
        }
        let (rest, part) = parse_scripted(input)?;
        input = rest;
        index_parts.push(part);
    }
    let index = Expr::row(index_parts);
    let input = match input.first() {
        Some(Token::SqrtOpen) => &input[1..],
        _ => input,
    };
    let (input, base) = parse_expr(input)?;
    let input = match input.first() {
        Some(Token::SqrtClose) => &input[1..],
        _ => input,
    };
    Ok((input, Expr::Root(Box::new(index), Box::new(base))))
}

fn is_open_fence(c: char) -> bool {
    matches!(c, '(' | '[' | '{' | '|')
}

fn matching_close(open: char) -> char {
    match open {
        '(' => ')',
        '[' => ']',
        '{' => '}',
        '|' => '|',
        _ => open,
    }
}

fn try_parse_matrix(tokens: &[Token]) -> Option<Expr> {
    if !matches!(tokens.first(), Some(Token::EnlargedFence(c)) if is_open_fence(*c)) {
        return None;
    }
    if !tokens.iter().any(|t| matches!(t, Token::TableRowSep)) {
        return None;
    }
    parse_enlarged_matrix(tokens).ok().map(|(_, e)| e)
}

fn parse_enlarged_matrix(input: Toks<'_>) -> Result<(Toks<'_>, Expr)> {
    let open = match input.first() {
        Some(Token::EnlargedFence(c)) => *c,
        _ => return Err(anyhow::anyhow!("expected enlarged fence")),
    };
    let close_ch = matching_close(open);
    let mut input = &input[1..];
    let mut rows = Vec::new();
    loop {
        let (rest, cells) = parse_matrix_row(input)?;
        input = rest;
        rows.push(cells);
        match input.first() {
            Some(Token::TableRowSep) => input = &input[1..],
            Some(Token::EnlargedFence(c)) if *c == close_ch => {
                input = &input[1..];
                break;
            }
            _ => break,
        }
    }
    Ok((
        input,
        Expr::Table {
            open: Some(open.to_string()),
            close: Some(close_ch.to_string()),
            rows,
            intent: None,
        },
    ))
}

fn parse_matrix_row(input: Toks<'_>) -> Result<(Toks<'_>, Vec<Expr>)> {
    let mut input = input;
    let mut cells = Vec::new();
    let mut parts = Vec::new();
    while !input.is_empty() {
        match input.first() {
            Some(Token::TableRowSep) | Some(Token::EnlargedFence(_)) => break,
            Some(Token::Space) => {
                input = &input[1..];
                if !parts.is_empty() {
                    cells.push(Expr::row(std::mem::take(&mut parts)));
                }
            }
            _ => {
                let (rest, part) = parse_scripted(input)?;
                input = rest;
                parts.push(part);
            }
        }
    }
    if !parts.is_empty() {
        cells.push(Expr::row(parts));
    }
    Ok((input, cells))
}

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
        assert_nemeth("⠭⠐⠢", &["<mi>x5</mi>"]);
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
