//! Braille technical material and ASCIIMath → MathML parser.
//!
//! UEB, Nemeth, ASCIIMath, and LaTeX share the [`Expr`] AST. Each notation has its own
//! grammar: the languages do not share productions. All four use the `peg` parser
//! generator, with [`limit::Limited`] as the input, so that a parse that takes too
//! many steps ends. What they share is the symbol-table loader and the Mathematical
//! Alphanumeric alphabets in [`symbols`]; the step limit, the memo, and the three readings
//! of Nemeth and UEB in `limit`; the small constructors for the grammars and the leaf
//! walk for fonts in `expr`; and the registry below.
//!
//! Adding a notation:
//! 1. Add `parser/<code>.rs` with `parse`, turning input into [`Expr`].
//!    Incomplete input should stay in the tree (a missing piece, an unclosed
//!    fence) instead of failing the parse.
//! 2. Add a symbol table that reads `Rules/Braille/<Code>/unicode.yaml` through
//!    [`symbols::collect_templates`]. Flag letters and collision policy belong
//!    to that code.
//! 3. Append one [`Notation`] here. [`clear_symbol_caches`] follows the list.

#![allow(clippy::needless_return)]
#![allow(non_snake_case)]

use crate::errors::{bail, Result};

#[cfg(feature = "from-braille-asciimath")]
mod asciimath;
mod limit;
mod expr;
#[cfg(feature = "from-braille-latex")]
mod latex;
#[cfg(feature = "from-braille-nemeth")]
mod nemeth;
pub(crate) mod symbols;
#[cfg(feature = "from-braille-asciimath")]
pub(crate) mod asciimath_symbols;
#[cfg(feature = "from-braille-latex")]
pub(crate) mod latex_symbols;
#[cfg(feature = "from-braille-nemeth")]
pub(crate) mod nemeth_symbols;
#[cfg(feature = "from-braille-ueb")]
pub(crate) mod ueb_symbols;
#[cfg(feature = "from-braille-ueb")]
mod ueb;

pub use expr::Expr;

struct Notation {
    code: &'static str,
    /// Reads the input of this notation, which is braille or print
    parse: fn(&str) -> Result<Expr>,
    clear_symbols: fn(),
}

const NOTATIONS: &[Notation] = &[
    #[cfg(feature = "from-braille-ueb")]
    Notation {
        code: "UEB",
        parse: ueb::parse,
        clear_symbols: crate::parser::ueb_symbols::clear_ueb_symbol_cache,
    },
    #[cfg(feature = "from-braille-nemeth")]
    Notation {
        code: "Nemeth",
        parse: nemeth::parse,
        clear_symbols: crate::parser::nemeth_symbols::clear_nemeth_symbol_cache,
    },
    #[cfg(feature = "from-braille-asciimath")]
    Notation {
        code: "ASCIIMath",
        parse: asciimath::parse,
        clear_symbols: crate::parser::asciimath_symbols::clear_asciimath_symbol_cache,
    },
    #[cfg(feature = "from-braille-latex")]
    Notation {
        code: "LaTeX",
        parse: latex::parse,
        clear_symbols: crate::parser::latex_symbols::clear_latex_symbol_cache,
    },
];

/// Parse Unicode braille (UEB or Nemeth), ASCIIMath, or LaTeX into a MathML fragment wrapped in `<math>`.
///
/// `braille_code` selects the notation (`"UEB"`, `"Nemeth"`, `"ASCIIMath"`, or `"LaTeX"`).
pub fn Braille_to_MathML(braille: &str, braille_code: &str) -> Result<String> {
    let expr = Braille_to_Expr(braille, braille_code)?;
    Ok(format!("<math>{}</math>", expr.to_mathml()))
}

/// Parse Unicode braille (UEB or Nemeth), ASCIIMath, or LaTeX into an expression AST (useful for tests / tooling).
///
/// `braille_code` selects the notation (`"UEB"`, `"Nemeth"`, `"ASCIIMath"`, or `"LaTeX"`).
pub fn Braille_to_Expr(braille: &str, braille_code: &str) -> Result<Expr> {
    match NOTATIONS.iter().find(|n| n.code == braille_code) {
        Some(n) => {
            // Which spaces are auto-added by the forward rules depends on the notation, and so does what `~ ~` is.
            expr::set_parse_code(n.code);
            return (n.parse)(braille);
        }
        None => bail!("Braille_to_Expr: unsupported braille code '{braille_code}'"),
    }
}

/// Drop every notation's cached symbol table (rules directory or code changed).
pub(crate) fn clear_symbol_caches() {
    for n in NOTATIONS {
        (n.clear_symbols)();
    }
    expr::clear_comparison_operator_cache();
}
