//! The input of the grammars. It counts the steps of a parse: each time a rule looks at the input is one. When a parse
//! reaches its step limit, nothing matches any more, so the parse fails quickly.
//!
//! A PEG rule that reads a construct, fails at its end, and leaves the next choice to read it again, takes twice as
//! long for each level of nesting. The grammars are written so that doesn't happen, and they remember what some rules
//! found (a [`Memo`]). But a case that was missed would make the braille display of someone typing hang. The limit cuts
//! that off: the parser then gives back the input as text.
//!
//! The Nemeth and UEB parsers read their input up to three times, all within one limit ([`read_three_ways`]).

#![allow(clippy::needless_return)]

use super::Expr;
use peg::str::LineCol;
use peg::{Parse, ParseElem, ParseLiteral, ParseSlice, RuleResult};
use std::cell::Cell;
use std::ops::Deref;
#[cfg(any(feature = "from-braille-nemeth", feature = "from-braille-ueb"))]
use std::{cell::RefCell, collections::HashMap, hash::Hash};

/// Steps that a parse may take for each character of its input. For the input in `from_braille_recovery.rs`
/// (every beginning of the tests' input, and every version with one mistake), the most was 4,640, and 333,511 in all.
/// A parse that takes 20,000 for each character of a long line takes less than a second.
const STEPS_PER_CHAR: usize = 20_000;
/// Steps that a parse of even a very short input may take
const STEPS_AT_LEAST: usize = 200_000;

/// The text to parse and how many more steps the parse may take
pub(crate) struct Limited {
    text: String,
    left: Cell<usize>,
}

impl Limited {
    /// `text`, with a step limit that grows with its length
    pub(crate) fn new(text: String) -> Limited {
        let steps = STEPS_AT_LEAST.saturating_add(STEPS_PER_CHAR.saturating_mul(text.chars().count()));
        return Limited::with_steps(text, steps);
    }

    /// `text`, with a limit of `steps`
    pub(crate) fn with_steps(text: String, steps: usize) -> Limited {
        return Limited { text, left: Cell::new(steps) };
    }

    /// Has the parse reached its step limit? Then what it found can't be trusted, as nothing matched at the end.
    pub(crate) fn hit_limit(&self) -> bool {
        return self.left.get() == 0;
    }

    /// `text`, to be read in the middle of a parse, with the steps left to this parse
    #[cfg(feature = "from-braille-asciimath")]
    pub(crate) fn nested(&self, text: String) -> Limited {
        return Limited::with_steps(text, self.left.get());
    }

    /// Take the steps that `nested` took from this parse
    #[cfg(feature = "from-braille-asciimath")]
    pub(crate) fn take_back(&self, nested: &Limited) {
        self.left.set(nested.left.get());
    }

    /// Take one step. False when there are none left.
    fn spend(&self) -> bool {
        let left = self.left.get();
        if left == 0 {
            return false;
        }
        self.left.set(left - 1);
        return true;
    }
}

impl Deref for Limited {
    type Target = str;
    fn deref(&self) -> &str {
        return &self.text;
    }
}

impl Parse for Limited {
    type PositionRepr = LineCol;
    fn start(&self) -> usize {
        return 0;
    }
    fn is_eof(&self, pos: usize) -> bool {
        return pos >= self.text.len();
    }
    fn position_repr(&self, pos: usize) -> LineCol {
        return self.text.as_str().position_repr(pos);
    }
}

impl<'input> ParseElem<'input> for Limited {
    type Element = char;
    fn parse_elem(&'input self, pos: usize) -> RuleResult<char> {
        if !self.spend() {
            return RuleResult::Failed;
        }
        return self.text.as_str().parse_elem(pos);
    }
}

impl ParseLiteral for Limited {
    fn parse_string_literal(&self, pos: usize, literal: &str) -> RuleResult<()> {
        if !self.spend() {
            return RuleResult::Failed;
        }
        return self.text.as_str().parse_string_literal(pos, literal);
    }
}

impl<'input> ParseSlice<'input> for Limited {
    type Slice = &'input str;
    fn parse_slice(&'input self, p1: usize, p2: usize) -> &'input str {
        return &self.text[p1..p2];
    }
}

/// What a parser gives back for input that hit its step limit: the input as text
pub(crate) fn as_text(input: &str) -> Expr {
    log::warn!("The braille input took too long to read, so it is kept as text: {input}");
    return Expr::Text(input.to_string());
}

/// Read `input` in up to three ways, each one accepting more than the one before. `read(false)` reads it as correct
/// braille, and `read(true)` as braille that someone may still be typing: they give `None` if they can't read it.
/// `recover` reads anything, and keeps what it can't read as text. When the step limit is reached, the result is
/// `braille` as text.
#[cfg(any(feature = "from-braille-nemeth", feature = "from-braille-ueb"))]
pub(crate) fn read_three_ways<E: std::fmt::Display>(
    input: &Limited,
    braille: &str,
    read: impl Fn(bool) -> Option<Vec<Expr>>,
    recover: impl FnOnce() -> Result<Vec<Expr>, E>,
) -> crate::errors::Result<Expr> {
    for unfinished in [false, true] {
        if let Some(v) = read(unfinished) && !input.hit_limit() {
            return Ok(Expr::row(v));
        }
    }
    let result = recover();
    if input.hit_limit() {
        return Ok(as_text(braille));
    }
    return result.map(Expr::row).map_err(|e| anyhow::anyhow!("{e}"));
}

/// What a rule found at each position, so that it isn't read again for each choice that needs it: where it ended and
/// what it was, or `None` if it failed. `K` is the rest of what the result depends on, such as the rule's context.
#[cfg(any(feature = "from-braille-nemeth", feature = "from-braille-ueb"))]
pub(crate) struct Memo<K>(RefCell<HashMap<(usize, K), Found>>);

/// Where a rule ended and what it found, or `None` if it failed
#[cfg(any(feature = "from-braille-nemeth", feature = "from-braille-ueb"))]
type Found = Option<(usize, Expr)>;

#[cfg(any(feature = "from-braille-nemeth", feature = "from-braille-ueb"))]
impl<K: Hash + Eq> Memo<K> {
    /// Nothing found yet
    pub(crate) fn new() -> Memo<K> {
        return Memo(RefCell::default());
    }

    /// The result of an earlier try at `pos`. Fails if there is none, or if that try failed.
    pub(crate) fn recall(&self, pos: usize, key: K) -> RuleResult<Expr> {
        return match self.0.borrow().get(&(pos, key)) {
            Some(Some((end, e))) => RuleResult::Matched(*end, e.clone()),
            _ => RuleResult::Failed,
        };
    }

    /// Matches if an earlier try at `pos` failed, so that it isn't tried again
    pub(crate) fn known_failure(&self, pos: usize, key: K) -> RuleResult<()> {
        return if matches!(self.0.borrow().get(&(pos, key)), Some(None)) { RuleResult::Matched(pos, ()) } else { RuleResult::Failed };
    }

    /// Store what was found at `pos`: where it ends and what it is, or `None` if it failed
    pub(crate) fn remember(&self, pos: usize, key: K, found: Found) {
        self.0.borrow_mut().insert((pos, key), found);
    }
}
