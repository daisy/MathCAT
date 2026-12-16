//! Reverse UEB braille → print character map, built lazily from
//! `Rules/Braille/UEB/unicode.yaml` and `unicode-full.yaml` the first time
//! UEB→MathML parsing needs symbols.
//!
//! Includes single-character entries and ranged `translate(...)` alphabets.
//! Flag letters in YAML templates are expanded the same way as UEB cleanup
//! (`UEB_INDICATOR_REPLACEMENTS` + prefs for `𝔹` / `S` / `D` / `V`).
//! ASCII a–z/A–Z/0–9 and bare Latin letter cells are omitted so the
//! mode-aware letter/number lexer keeps those. Homophones prefer canonical
//! Greek / plane-0 blackboard / punctuation over lookalike math alphanumerics.

#![allow(clippy::needless_return)]

use crate::errors::Result;
use crate::parser::symbols;
use crate::prefs::{PreferenceManager, NO_PREFERENCE};
use crate::shim_filesystem::read_to_string_shim;
use anyhow::Context;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

type SymbolTableLoad = std::result::Result<symbols::LongestFirst, String>;

thread_local! {
    /// Longest-first (braille cells, print character). `None` until first use.
    static UEB_SYMBOLS: RefCell<Option<SymbolTableLoad>> = const { RefCell::new(None) };
}

/// Ensure the UEB reverse symbol table is loaded (reads YAML on first call).
pub fn ensure_ueb_symbols_loaded() -> Result<()> {
    UEB_SYMBOLS.with(|cell| symbols::ensure(cell, load_ueb_symbols, "UEB symbol table"))
}

/// Longest-match lookup of a UEB symbol at the start of `input`.
/// Returns `(braille_prefix, print_char)`. Loads YAML on first use.
pub fn match_ueb_symbol(input: &str) -> Option<(&str, Rc<str>)> {
    let _ = ensure_ueb_symbols_loaded();
    UEB_SYMBOLS.with(|cell| symbols::with_ok(cell, |table| symbols::match_longest(table, input)).flatten())
}

/// Drop the cached table so the next parse reloads YAML (e.g. after prefs change).
pub fn clear_ueb_symbol_cache() {
    UEB_SYMBOLS.with(symbols::clear);
}

/// Number of symbols currently cached (0 if not loaded). Test/debug helper.
#[cfg(test)]
fn cached_symbol_count() -> usize {
    UEB_SYMBOLS.with(|cell| symbols::cached_len(cell, |table| table.len()))
}

fn load_ueb_symbols() -> Result<symbols::LongestFirst> {
    let rules_dir = symbols::rules_dir()?;
    let unicode_path = rules_dir.join("Braille/UEB/unicode.yaml");
    let full_path = rules_dir.join("Braille/UEB/unicode-full.yaml");

    let typeforms = TypeformPrefs::current();
    let unicode_text = read_to_string_shim(&unicode_path)
        .with_context(|| format!("cannot read '{}'", unicode_path.display()))?;
    let full_text = read_to_string_shim(&full_path)
        .with_context(|| format!("cannot read '{}'", full_path.display()))?;

    let full_pairs = collect_unicode_file(&full_text)?;
    let short_pairs = collect_unicode_file(&unicode_text)?;

    let mut braille_to_print: HashMap<String, String> = HashMap::new();

    // unicode-full first (weaker); unicode.yaml last-wins on braille collisions.
    insert_pairs(&mut braille_to_print, &full_pairs, &typeforms, false);
    insert_pairs(&mut braille_to_print, &short_pairs, &typeforms, true);

    // When G1 is already in effect, templates that bake in ⠰ / ⠰⠰ also match without it.
    let extras: Vec<(String, String)> = braille_to_print
        .iter()
        .filter_map(|(braille, ch)| {
            if braille.starts_with("⠰⠰") && braille.chars().count() > 2 {
                let stripped: String = braille.chars().skip(2).collect();
                Some((stripped, ch.clone()))
            } else if braille.starts_with('⠰') && braille.chars().count() > 1 {
                let stripped: String = braille.chars().skip(1).collect();
                Some((stripped, ch.clone()))
            } else {
                None
            }
        })
        .collect();
    for (braille, ch) in extras {
        // Don't let stripped forms steal bare letter cells or overwrite stronger entries
        if should_skip_mapping(&ch, &braille) {
            continue;
        }
        // Stripped G1 forms of ⠔… / ⠢… collide with grade-2 "in"/"en" (Sin30 vs S³…).
        if matches!(braille.chars().next(), Some('⠔' | '⠢')) {
            continue;
        }
        if let Some(prev) = braille_to_print.get(&braille) {
            if should_replace_print(prev, &ch) {
                braille_to_print.insert(braille, ch);
            }
        } else {
            braille_to_print.insert(braille, ch);
        }
    }

    Ok(symbols::into_longest_first(braille_to_print))
}

fn insert_pairs(
    map: &mut HashMap<String, String>,
    pairs: &[(String, String)],
    typeforms: &TypeformPrefs,
    overwrite: bool,
) {
    for (ch, raw) in pairs {
        if should_skip_print_char(ch) {
            continue;
        }
        let braille = expand_flags(raw, typeforms);
        if should_skip_mapping(ch, &braille) {
            continue;
        }
        symbols::insert_ranked(map, braille, ch.clone(), overwrite, preference_rank);
    }
}

/// When several print chars share a braille sequence, prefer the form that is
/// most useful for reverse math parsing (canonical Greek, plane-0 blackboard,
/// punctuation/operators over lookalike Mathematical Alphanumeric Symbols).
fn should_replace_print(existing: &str, new: &str) -> bool {
    preference_rank(new) >= preference_rank(existing)
}

fn preference_rank(s: &str) -> i32 {
    let Some(c) = s.chars().next() else {
        return -1;
    };
    let o = c as u32;
    // Unassigned double-struck slots in the math alphanumeric block
    if matches!(
        o,
        0x1D53A | 0x1D53F | 0x1D545 | 0x1D547 | 0x1D548 | 0x1D549
    ) {
        return -1;
    }
    if is_greek_variant_form(c) {
        return 0;
    }
    if c == 'ς' {
        return 1;
    }
    // Mathematical Alphanumeric Symbols — weak; collide with Greek / typeforms
    if (0x1D400..=0x1D7FF).contains(&o) {
        return 2;
    }
    if c.is_alphabetic() && !(0x0370..=0x03FF).contains(&o) {
        return 3;
    }
    // Punctuation / operators / symbols (e.g. §)
    if !c.is_alphabetic() {
        // Prefer BMP chemistry/equilibrium arrows over Supplemental lookalikes
        // (🣑 shares UEB with ⇌).
        if (0x1F800..=0x1F8FF).contains(&o) {
            return 3;
        }
        // Prefer WHITE SQUARE □ over WHITE MEDIUM SQUARE ◻ (same UEB shape).
        if c == '□' {
            return 5;
        }
        if matches!(c, '◻' | '▫' | '◽') {
            return 2;
        }
        // Prefer ASCII colon over ratio ∶ (time 5:30 vs proportion).
        if c == ':' {
            return 5;
        }
        if c == '∶' {
            return 2;
        }
        // Prefer ASCII '.' over dot-above ˙ (same bare ⠲ after G1 strip).
        if c == '.' {
            return 5;
        }
        if c == '˙' {
            return 2;
        }
        // Prefer … over ⋯ (both are ⠲⠲⠲). A matrix cell that is only dots is read as ⋯: see parse_matrix_row_cells.
        if c == '…' {
            return 5;
        }
        if c == '⋯' {
            return 2;
        }
        // Prefer n-ary ∑ over Greek Σ (same Cap+Greek s braille).
        if c == '∑' {
            return 6;
        }
        if c == 'Σ' {
            return 3;
        }
        // Prefer · over ⋅, ∗ over *, ⊢ over ⊦.
        if matches!(c, '·' | '∗' | '⊢') {
            return 5;
        }
        if matches!(c, '⋅' | '*' | '⊦') {
            return 2;
        }
        // GTM 3 (2018): the hollow dot is ∘ (not ◦), perpendicular is ⟂ (not ⊥), and of the three triple bars
        // that are "similar to" (⦀ ⫴ ⫼), ⫴ is the one that is a relation (⦀ is a fence, ⫼ a large operator).
        if matches!(c, '∘' | '⟂' | '⫴') {
            return 5;
        }
        if matches!(c, '◦' | '⊥' | '⦀' | '⫼') {
            return 2;
        }
        return 4;
    }
    // Canonical Greek letters
    if (0x0370..=0x03FF).contains(&o) {
        return 5;
    }
    // Plane-0 blackboard set letters
    if "ℂℍℕℙℚℝℤ𝕆".contains(c) {
        return 6;
    }
    3
}

fn is_greek_variant_form(c: char) -> bool {
    matches!(
        c,
        'ϑ' | 'ϵ' | 'ϰ' | 'ϕ' | 'ϱ' | 'ϖ' | 'Ϝ' | 'µ' | 'Ω' | '∆'
    )
}

fn should_skip_print_char(ch: &str) -> bool {
    let mut chars = ch.chars();
    let Some(c) = chars.next() else {
        return true;
    };
    if chars.next().is_some() {
        return true; // only single-codepoint print chars
    }
    // ASCII letters/digits are owned by the mode-aware letter/number lexer.
    if c.is_ascii_alphabetic() || c.is_ascii_digit() {
        return true;
    }
    // Prefer U+2212 (−) for ⠐⠤ over ASCII hyphen-minus.
    if c == '-' {
        return true;
    }
    false
}

fn should_skip_mapping(ch: &str, braille: &str) -> bool {
    if braille.is_empty() || !braille.chars().any(symbols::is_braille) {
        return true;
    }
    // Bare Latin letter cells (no typeform / numeric / Greek indicators) would steal
    // a–z from the letter lexer (e.g. ⅆ → ⠙).
    if symbols::is_only_latin_letter_cells(braille) {
        return true;
    }
    // A typeform prefix with nothing after it is not a symbol (`𝞩` is only the bold
    // prefix ⠘ in unicode-full.yaml, so every unmatched ⠘ would read as 𝞩).
    if matches!(braille, "⠘" | "⠈" | "⠸" | "⠨") {
        return true;
    }
    let _ = ch;
    false
}


/// Typeform prefixes that the transcriber can choose (`UEB_DoubleStruck`, …).
pub(super) struct TypeformPrefs {
    pub(super) double_struck: String,
    pub(super) sans_serif: String,
    pub(super) fraktur: String,
    greek_variant: String,
}

impl TypeformPrefs {
    pub(super) fn current() -> Self {
        let defaults = Self {
            double_struck: "⠈".to_string(),
            sans_serif: "⠈⠼".to_string(),
            fraktur: "⠈".to_string(),
            greek_variant: "⠨".to_string(),
        };
        let pm = PreferenceManager::get();
        let pm = pm.borrow();
        if pm.get_rules_dir().as_os_str().is_empty() {
            return defaults;
        }
        let pick = |key: &str, fallback: &str| {
            let v = pm.pref_to_string(key);
            if v.is_empty() || v == NO_PREFERENCE {
                fallback.to_string()
            } else {
                v
            }
        };
        Self {
            double_struck: pick("UEB_DoubleStruck", &defaults.double_struck),
            sans_serif: pick("UEB_SansSerif", &defaults.sans_serif),
            fraktur: pick("UEB_Fraktur", &defaults.fraktur),
            greek_variant: pick("UEB_GreekVariant", &defaults.greek_variant),
        }
    }
}


/// Expand YAML flag letters to braille cells (UEB defaults + typeform prefs).
fn expand_flags(raw: &str, tf: &TypeformPrefs) -> String {
    let mut out = String::new();
    for ch in raw.chars() {
        let piece: &str = match ch {
            'S' => tf.sans_serif.as_str(),
            'B' => "⠘",
            '𝔹' => tf.double_struck.as_str(),
            'T' => "⠈",
            'I' => "⠨",
            'R' => "",
            '1' => "⠰",
            '𝟙' => "⠰⠰",
            'L' | 'A' | 'o' | 'c' | 'b' | '#' => "",
            'D' => tf.fraktur.as_str(),
            'G' => "⠨",
            'V' => tf.greek_variant.as_str(),
            'C' | '𝐶' | '𝑐' => "⠠",
            'N' => "⠼",
            't' => "⠱",
            'W' | '𝐖' => "⠀",
            's' => "⠆",
            'w' => "⠂",
            'e' => "⠄",
            ',' => "⠂",
            '.' => "⠲",
            '-' => "⠤",
            '—' => "⠠⠤",
            '―' => "⠐⠠⠤",
            c if symbols::is_braille(c) => {
                out.push(c);
                continue;
            }
            c if (c as u32) < 128 => continue, // other ASCII meta
            _ => continue,
        };
        out.push_str(piece);
    }
    out
}

/// Build a YAML-style template for one glyph from a `translate` alphabet range.
fn raw_template_for_translated_glyph(glyph: char, letter: char, yaml_prefix: &str) -> String {
    let o = glyph as u32;
    // Mathematical Double-Struck ranges are labeled `D`/`DC` in unicode-full.yaml (same as
    // Fraktur) but must use the blackboard flag so they remain distinct when prefs map
    // Fraktur and DoubleStruck to the same cells.
    let use_blackboard = (0x1D538..=0x1D56B).contains(&o) || (0x1D7D8..=0x1D7E1).contains(&o);

    if letter.is_ascii_digit() {
        let cell = symbols::ueb_digit_cell(letter);
        if use_blackboard {
            return format!("𝔹N{cell}");
        }
        return format!("{yaml_prefix}N{cell}");
    }

    let cell = symbols::letter_cell(letter.to_ascii_lowercase());
    if cell.is_empty() {
        return String::new();
    }
    let is_cap = letter.is_ascii_uppercase()
        || (0x1D400..=0x1D419).contains(&o) // bold A-Z
        || (0x1D434..=0x1D44D).contains(&o) // italic A-Z
        || (0x1D468..=0x1D481).contains(&o) // bold italic A-Z
        || (0x1D49C..=0x1D4B5).contains(&o) // script A-Z
        || (0x1D4D0..=0x1D4E9).contains(&o) // bold script A-Z
        || (0x1D504..=0x1D51D).contains(&o) // fraktur A-Z
        || (0x1D538..=0x1D551).contains(&o) // double-struck A-Z
        || (0x1D56C..=0x1D585).contains(&o) // bold fraktur A-Z
        || (0x1D5D4..=0x1D5ED).contains(&o) // sans bold A-Z
        || (0x1D608..=0x1D621).contains(&o) // sans italic A-Z
        || (0x1D63C..=0x1D655).contains(&o) // sans bold italic A-Z
        || (0x1D670..=0x1D689).contains(&o); // monospace A-Z

    if use_blackboard {
        if is_cap {
            return format!("𝔹CL{cell}");
        }
        return format!("𝔹L{cell}");
    }

    // Prefix from YAML already includes typeforms + optional C; append L + cell.
    // If the prefix omitted C for an uppercase glyph, add it.
    let mut prefix = yaml_prefix.to_string();
    if is_cap && !prefix.contains('C') && !prefix.contains('𝐶') {
        prefix.push('C');
    }
    format!("{prefix}L{cell}")
}

/// Collect (print_char, raw_template) from a UEB unicode YAML file.
/// Includes single-character entries and ranged `translate(...)` alphabets.
fn collect_unicode_file(text: &str) -> Result<Vec<(String, String)>> {
    symbols::collect_templates(text, Some("[a-zA-Z0-9]+"), raw_template_for_translated_glyph)
}

/// The typeforms in effect (RUEB 9). An indicator is a prefix that names the typeform and a
/// root that gives its extent: ⠆ symbol, ⠂ word, ⠶ passage, ⠄ terminator. By default the
/// script prefix ⠈ is also used for fraktur and double-struck, so one prefix can set several.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Typeform {
    bold: bool,
    italic: bool,
    script: bool,
    fraktur: bool,
    double_struck: bool,
    sans_serif: bool,
}

impl Typeform {
    /// Both typeforms together
    pub(super) fn with(self, other: Typeform) -> Typeform {
        return Typeform {
            bold: self.bold || other.bold,
            italic: self.italic || other.italic,
            script: self.script || other.script,
            fraktur: self.fraktur || other.fraktur,
            double_struck: self.double_struck || other.double_struck,
            sans_serif: self.sans_serif || other.sans_serif,
        };
    }

    /// This typeform after `other` ends
    pub(super) fn without(self, other: Typeform) -> Typeform {
        return Typeform {
            bold: self.bold && !other.bold,
            italic: self.italic && !other.italic,
            script: self.script && !other.script,
            fraktur: self.fraktur && !other.fraktur,
            double_struck: self.double_struck && !other.double_struck,
            sans_serif: self.sans_serif && !other.sans_serif,
        };
    }

    /// The `mathvariant` for a name or word in this typeform. Italic letters are the same as ones with no typeform.
    pub(super) fn mathvariant(self) -> Option<&'static str> {
        return self.alphabet('a').filter(|alphabet| *alphabet != Alphabet::Italic).map(Alphabet::mathvariant);
    }

    /// The alphabet to use for `ch`, a letter or digit.
    ///
    /// When ⠈ can mean script, fraktur or double-struck, the letters ℂ ℍ ℕ ℙ ℚ ℝ ℤ that name
    /// sets of numbers (GTM 11.6) and digits are double-struck, and other letters are script.
    fn alphabet(self, ch: char) -> Option<Alphabet> {
        let shared = self.script || self.fraktur;
        let names_set = !self.bold && matches!(ch, 'C' | 'H' | 'N' | 'P' | 'Q' | 'R' | 'Z' | '0'..='9');
        return match self {
            Typeform { double_struck: true, .. } if !shared || names_set => Some(Alphabet::DoubleStruck),
            Typeform { script: true, bold: true, .. } => Some(Alphabet::BoldScript),
            Typeform { script: true, .. } => Some(Alphabet::Script),
            Typeform { fraktur: true, bold: true, .. } => Some(Alphabet::BoldFraktur),
            Typeform { fraktur: true, .. } => Some(Alphabet::Fraktur),
            Typeform { sans_serif: true, bold: true, italic: true, .. } => Some(Alphabet::SansSerifBoldItalic),
            Typeform { sans_serif: true, bold: true, .. } => Some(Alphabet::SansSerifBold),
            Typeform { sans_serif: true, italic: true, .. } => Some(Alphabet::SansSerifItalic),
            Typeform { sans_serif: true, .. } => Some(Alphabet::SansSerif),
            Typeform { bold: true, italic: true, .. } => Some(Alphabet::BoldItalic),
            Typeform { bold: true, .. } => Some(Alphabet::Bold),
            Typeform { italic: true, .. } => Some(Alphabet::Italic),
            _ => None,
        };
    }
}

/// The alphabets that MathML has a `mathvariant` for
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Alphabet {
    Italic,
    Bold,
    BoldItalic,
    Script,
    BoldScript,
    Fraktur,
    BoldFraktur,
    DoubleStruck,
    SansSerif,
    SansSerifItalic,
    SansSerifBold,
    SansSerifBoldItalic,
}

impl Alphabet {
    /// The name for the `mathvariant` attribute
    fn mathvariant(self) -> &'static str {
        return match self {
            Alphabet::Italic => "italic",
            Alphabet::Bold => "bold",
            Alphabet::BoldItalic => "bold-italic",
            Alphabet::Script => "script",
            Alphabet::BoldScript => "bold-script",
            Alphabet::Fraktur => "fraktur",
            Alphabet::BoldFraktur => "bold-fraktur",
            Alphabet::DoubleStruck => "double-struck",
            Alphabet::SansSerif => "sans-serif",
            Alphabet::SansSerifItalic => "sans-serif-italic",
            Alphabet::SansSerifBold => "bold-sans-serif",
            Alphabet::SansSerifBoldItalic => "sans-serif-bold-italic",
        };
    }

    /// Code points of this alphabet's `A`, `0` and `Α`, or 0 when Unicode has none.
    fn code_points(self) -> (u32, u32, u32) {
        return match self {
            // A letter is italic anyway.
            Alphabet::Italic => (0, 0, 0),
            // A one-letter variable is italic in print and UEB does not say so (GTM 1.5), so
            // a bold letter is bold italic. Its digits are bold. The Nemeth parser does the same.
            Alphabet::Bold => symbols::alphabet_with_digits("bold-italic", "bold"),
            _ => symbols::alphabet(self.mathvariant()),
        };
    }
}

/// `ch` in `typeform`: its math alphanumeric character, or `ch` and a `mathvariant` when
/// Unicode has no such character.
pub(super) fn style_letter(ch: char, typeform: Typeform) -> (char, Option<&'static str>) {
    let Some(alphabet) = typeform.alphabet(ch) else {
        return (ch, None);
    };
    let is_greek = ch.is_alphabetic() && (0x0370..=0x03FF).contains(&(ch as u32));
    if alphabet == Alphabet::Italic || !(ch.is_ascii_alphabetic() || is_greek) {
        return (ch, None);
    }
    // Script and fraktur have no Greek letters, and their indicator can be the same as the one for double-struck.
    if typeform.double_struck && !typeform.bold &&
        let Some(letterlike) = match ch {
            'γ' => Some('ℽ'),
            'π' => Some('ℼ'),
            'Γ' => Some('ℾ'),
            'Π' => Some('ℿ'),
            _ => None,
        }
    {
        return (letterlike, None);
    }
    let (letters, digits, greek) = alphabet.code_points();
    let styled = symbols::math_alphanumeric(ch, letters, digits, greek);
    return (styled, if styled == ch { Some(alphabet.mathvariant()) } else { None });
}

/// Like [`style_letter`], for a number. Styled digits are used only when the whole number is
/// digits: `12.5` keeps its digits and gets a `mathvariant`, which also covers the `.`.
pub(super) fn style_number(number: &str, typeform: Typeform) -> (String, Option<&'static str>) {
    let Some(alphabet) = typeform.alphabet('0') else {
        return (number.to_string(), None);
    };
    let (_, digits, _) = alphabet.code_points();
    if digits == 0 || !number.chars().all(|c| c.is_ascii_digit()) {
        return (number.to_string(), Some(alphabet.mathvariant()));
    }
    return (number.chars().map(|c| symbols::math_alphanumeric(c, 0, digits, 0)).collect(), None);
}

/// Typeform prefixes (RUEB 9), longest first. Underlining (⠸) and transcriber-defined
/// typeforms that no preference assigns have no MathML equivalent, so they set nothing.
pub(super) fn typeform_prefixes() -> Vec<(String, Typeform)> {
    let prefs = TypeformPrefs::current();
    let mut prefixes: Vec<String> = ["⠈⠼", "⠘⠼", "⠸⠼", "⠐⠼", "⠨⠼", "⠨", "⠘", "⠸", "⠈"].map(String::from).to_vec();
    for prefix in [&prefs.double_struck, &prefs.fraktur, &prefs.sans_serif] {
        if !prefixes.contains(prefix) {
            prefixes.push(prefix.clone());
        }
    }
    prefixes.sort_by_key(|prefix| std::cmp::Reverse(prefix.len()));
    return prefixes
        .into_iter()
        .map(|prefix| {
            let typeform = Typeform {
                bold: prefix == "⠘",
                italic: prefix == "⠨",
                script: prefix == "⠈",
                fraktur: prefix == prefs.fraktur,
                double_struck: prefix == prefs.double_struck,
                sans_serif: prefix == prefs.sans_serif,
            };
            return (prefix, typeform);
        })
        .collect();
}

/// The Greek letter for the cell after ⠨ (GTM 11.7)
pub(super) fn greek_letter(cell: char, capital: bool) -> Option<char> {
    let i = "⠁⠃⠛⠙⠑⠵⠱⠹⠊⠅⠇⠍⠝⠭⠕⠏⠗⠎⠞⠥⠋⠯⠽⠺".chars().position(|c| c == cell)?;
    return if capital { "ΑΒΓΔΕΖΗΘΙΚΛΜΝΞΟΠΡΣΤΥΦΧΨΩ" } else { "αβγδεζηθικλμνξοπρστυφχψω" }.chars().nth(i);
}

/// Does the sign `cells` need a grade 1 indicator? The table has a sign that does both with and without the ⠰.
pub(super) fn needs_grade1(cells: &str) -> bool {
    let with_indicator = format!("⠰{cells}");
    return match_ueb_symbol(&with_indicator).is_some_and(|(found, _)| found == with_indicator);
}

/// Print character for an assigned UEB shape that `unicode.yaml` already defines.
/// `code` is a side count (`"3"`, `"10"`), `"⠈4"` (parallelogram), or `"●"` (circle).
pub(super) fn assigned_shape(prefix: &str, code: &str) -> Option<&'static str> {
    return match (prefix, code) {
        ("", "3") => Some("\u{25B3}"), // triangle
        ("", "4") => Some("\u{25A1}"), // square
        ("", "5") => Some("\u{2B20}"), // white pentagon
        ("", "6") => Some("\u{2B21}"), // white hexagon
        ("", "8") => Some("\u{2BC4}"), // white octagon
        ("", "\u{25CF}") => Some("\u{25CB}"), // white circle (bullet stands for ⠿)
        ("⠸", "\u{25CF}") => Some("\u{25CF}"), // black circle
        ("", "⠈4") => Some("\u{25B1}"), // parallelogram
        ("⠸", "3") => Some("\u{25B2}"), // filled triangle
        ("⠸", "4") => Some("\u{25A0}"), // filled square
        ("⠸", "5") => Some("\u{2B1F}"), // black pentagon
        ("⠸", "6") => Some("\u{2B22}"), // black hexagon
        ("⠸", "⠈6") => Some("\u{2B23}"), // horizontal black hexagon
        ("⠸", "8") => Some("\u{2BC3}"), // black octagon
        ("⠨", "3") => Some("\u{25B3}"), // shaded triangle
        ("⠨", "4") => Some("\u{25A7}"), // shaded square
        ("⠨", "\u{25CF}") => Some("\u{25CD}"), // shaded circle
        _ => None,
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_questioned_equals() {
        clear_ueb_symbol_cache();
        ensure_ueb_symbols_loaded().unwrap();
        let m = match_ueb_symbol("⠦⠻⠐⠶⠀⠼⠁");
        assert!(
            m.is_some(),
            "expected ⠦⠻⠐⠶ in symbol table (from ≟ / 𝟙⠦⠻⠐⠶)"
        );
        let (b, p) = m.unwrap();
        assert_eq!(b, "⠦⠻⠐⠶");
        assert_eq!(&*p, "≟");
    }

    #[test]
    fn loads_equals() {
        clear_ueb_symbol_cache();
        ensure_ueb_symbols_loaded().unwrap();
        let m = match_ueb_symbol("⠐⠶");
        assert_eq!(m.as_ref().map(|x| &*x.1), Some("="));
    }

    #[test]
    fn loads_both_unicode_files_with_many_symbols() {
        clear_ueb_symbol_cache();
        ensure_ueb_symbols_loaded().unwrap();
        let n = cached_symbol_count();
        // Short file alone is ~370 entries; full alphabets plus G1-stripped aliases
        // dedupe to ~694 unique braille keys (collision resolution drops some YAML rows, such
        // as script letters, which have the same cells as fraktur and double-struck ones).
        assert!(
            n > 650,
            "expected full unicode.yaml + unicode-full.yaml coverage, got {n}"
        );
    }

    #[test]
    fn loads_vulgar_fraction_and_section() {
        clear_ueb_symbol_cache();
        ensure_ueb_symbols_loaded().unwrap();
        // ½ → #N⠁N⠌N⠃ → ⠼⠁⠼⠌⠼⠃ (after flag expand)
        let half = match_ueb_symbol("⠼⠁⠼⠌⠼⠃");
        assert!(
            half.as_ref().is_some_and(|(_, p)| &**p == "½"),
            "expected ½ mapping, got {half:?}"
        );
        let section = match_ueb_symbol("⠘⠎");
        assert!(
            section.as_ref().is_some_and(|(_, p)| &**p == "§"),
            "expected § mapping, got {section:?}"
        );
    }

    #[test]
    fn loads_blackboard_n() {
        clear_ueb_symbol_cache();
        ensure_ueb_symbols_loaded().unwrap();
        // 𝔹CL⠝ with DoubleStruck=⠈ → ⠈⠠⠝
        let m = match_ueb_symbol("⠈⠠⠝");
        assert!(
            m.as_ref().is_some_and(|(_, p)| &**p == "ℕ"),
            "expected ℕ, got {m:?}"
        );
    }

    #[test]
    fn does_not_steal_bare_letter_d() {
        clear_ueb_symbol_cache();
        ensure_ueb_symbols_loaded().unwrap();
        // ⅆ is tc: "⠙" in unicode-full — must not claim bare ⠙
        let m = match_ueb_symbol("⠙");
        assert!(
            m.is_none() || m.as_ref().is_some_and(|(b, _)| *b != "⠙"),
            "bare ⠙ must remain for the letter lexer, got {m:?}"
        );
    }
}
