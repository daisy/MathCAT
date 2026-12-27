//! Reverse Nemeth braille → print character map, built lazily from
//! `Rules/Braille/Nemeth/unicode.yaml` and `unicode-full.yaml`.
//!
//! Flag letters in YAML templates are expanded the same way as Nemeth cleanup
//! (`NEMETH_INDICATOR_REPLACEMENTS`). ASCII a–z/A–Z/0–9 and bare Latin letter
//! cells are omitted so the mode-aware letter/number lexer keeps those.

#![allow(clippy::needless_return)]

use crate::errors::Result;
use crate::parser::symbols;
use crate::shim_filesystem::read_to_string_shim;
use anyhow::Context;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

type SymbolTableLoad = std::result::Result<symbols::LongestFirst, String>;

/// Relations whose Nemeth cells are also used by a non-relation character.
/// Each entry is (cells, relation print, alternative print).
///
/// The relation is used only where the grammar in `parser/nemeth.rs` asks for a comparison sign
/// (the `comparison` rule). Anywhere else the alternative is used. `None` means there is no
/// alternative: the unspaced cells have other meanings (⠐⠂ is the multipurpose indicator and
/// digit 1; ⠰⠆ is a level indicator and digit 2).
pub const SPACE_SENSITIVE_RELATIONS: &[(&str, &str, Option<&str>)] = &[
    ("⠨⠅", "=", Some("κ")),
    ("⠈⠑", "∈", Some("€")),
    ("⠈⠱", "∼", Some("~")),
    // Nemeth 2022 Examples 21-34 and 21-35: `1 : 2 :: 3 : 6`.
    ("⠐⠂", "∶", None),
    ("⠰⠆", "∷", None),
    // ⠸⠇ is also the German (fraktur) l.
    ("⠸⠇", "≡", Some("𝔩")),
];

/// The relation and alternative for `cells` when `cells` is in
/// `SPACE_SENSITIVE_RELATIONS`.
pub fn space_sensitive_relation(cells: &str) -> Option<(&'static str, Option<&'static str>)> {
    return SPACE_SENSITIVE_RELATIONS
        .iter()
        .find(|(c, _, _)| *c == cells)
        .map(|&(_, relation, other)| (relation, other));
}

thread_local! {
    static NEMETH_SYMBOLS: RefCell<Option<SymbolTableLoad>> = const { RefCell::new(None) };
}

pub fn ensure_nemeth_symbols_loaded() -> Result<()> {
    NEMETH_SYMBOLS.with(|cell| symbols::ensure(cell, load_nemeth_symbols, "Nemeth symbol table"))
}

/// Longest-match lookup of a Nemeth symbol at the start of `input`.
pub fn match_nemeth_symbol(input: &str) -> Option<(&str, Rc<str>)> {
    let _ = ensure_nemeth_symbols_loaded();
    NEMETH_SYMBOLS.with(|cell| {
        symbols::with_ok(cell, |table| symbols::match_longest(table, input)).flatten()
    })
}

pub fn clear_nemeth_symbol_cache() {
    NEMETH_SYMBOLS.with(symbols::clear);
}

#[cfg(test)]
fn cached_symbol_count() -> usize {
    NEMETH_SYMBOLS.with(|cell| symbols::cached_len(cell, |table| table.len()))
}

fn load_nemeth_symbols() -> Result<symbols::LongestFirst> {
    let rules_dir = symbols::rules_dir()?;
    let unicode_path = rules_dir.join("Braille/Nemeth/unicode.yaml");
    let full_path = rules_dir.join("Braille/Nemeth/unicode-full.yaml");

    let unicode_text = read_to_string_shim(&unicode_path)
        .with_context(|| format!("cannot read '{}'", unicode_path.display()))?;
    let full_text = read_to_string_shim(&full_path)
        .with_context(|| format!("cannot read '{}'", full_path.display()))?;

    // Ranges of styled Greek letters (`𝛂-𝛒`) spell each letter with its plain Greek
    // template (`α` → `GL⠁`), so those templates are read first.
    let mut letter_templates: HashMap<char, String> = HashMap::new();
    for text in [&unicode_text, &full_text] {
        for (ch, raw) in collect_unicode_file(text, &HashMap::new())? {
            let mut chars = ch.chars();
            if let (Some(c), None) = (chars.next(), chars.next()) &&
                !c.is_ascii() &&
                c.is_alphabetic() {
                letter_templates.entry(c).or_insert(raw);
            }
        }
    }
    let full_pairs = collect_unicode_file(&full_text, &letter_templates)?;
    let short_pairs = collect_unicode_file(&unicode_text, &letter_templates)?;

    let mut braille_to_print: HashMap<String, String> = HashMap::new();
    insert_pairs(&mut braille_to_print, &full_pairs, false);
    insert_pairs(&mut braille_to_print, &short_pairs, true);

    Ok(symbols::into_longest_first(braille_to_print))
}

fn insert_pairs(map: &mut HashMap<String, String>, pairs: &[(String, String)], overwrite: bool) {
    for (ch, raw) in pairs {
        if should_skip_print_char(ch) {
            continue;
        }
        // Some long arrows have their blanks in the YAML file. The grammar reads the blanks.
        let braille = expand_flags(raw);
        let braille = match braille.trim_matches('⠀') {
            "" => braille,
            trimmed => trimmed.to_string(),
        };
        if should_skip_mapping(&braille) {
            continue;
        }
        symbols::insert_ranked(map, braille, ch.clone(), overwrite, preference_rank);
    }
}

fn preference_rank(s: &str) -> i32 {
    let Some(c) = s.chars().next() else {
        return -1;
    };
    let o = c as u32;
    // The table keeps the relation print for these cells (`=`, `∈`, `∼`, `∷`,
    // and `≪` over `«`). The grammar decides; see `SPACE_SENSITIVE_RELATIONS`.
    if c == '≪' || SPACE_SENSITIVE_RELATIONS.iter().any(|(_, relation, _)| *relation == s) {
        return 8;
    }
    // ª is ⠸⠰⠁ in `unicode-full.yaml`, the same cells as a bold a. The bold letter wins.
    if c == 'ª' {
        return 1;
    }
    // The styled Greek alphabets have a second form of some letters, such as 𝛜, 𝛝, and 𝚹. The ordinary letter wins.
    if matches!(c, 'ϵ' | 'ϴ' | '𝚹' | '𝛳' | '𝜭' | '𝝧' | '𝞡' | '𝛜'..='𝛡' | '𝜖'..='𝜛' | '𝝐'..='𝝕' | '𝞊'..='𝞏' | '𝟄'..='𝟉') {
        return 1;
    }
    // ⠸⠨⠫ is a bold nabla (𝛁, and the bold italic 𝜵) and also ▼. The bold nabla wins.
    if c == '𝛁' {
        return 5;
    }
    // These have the same cells as a rarer character, such as ⋁ (the big operator), ⟂, the fullwidth ￠, or ϱ.
    // ∋, ⊊, ⊋, ⇽, and ⇾ also have the cells of ∍, ⫋, ⫌, ⟝, and ⟞. An arrow with a slash has the cells of the one with
    // a vertical stroke (Rule 21.1), and ↛ those of the chemistry arrows 🣖 and 🣗 too. ■ has the cells of ◼, □ of ◻, ○ of ◯,
    // ∤ of ⫮, and Å (U+00C5) of the angstrom sign U+212B, which Unicode says to write as U+00C5.
    if matches!(c, '∧' | '∨' | '∩' | '∪' | '⊥' | '¢' | '£' | '⇌' | 'ρ' | '∋' | '⊊' | '⊋' | '⇽' | '⇾' | '↚' | '↛' | '↮' | '⇍' | '⇎' | '⇏' | '■' | '□' | '○' | '∤' | '\u{C5}') {
        return 6;
    }
    if (0x1D400..=0x1D7FF).contains(&o) {
        return 2;
    }
    if c.is_alphabetic() && !(0x0370..=0x03FF).contains(&o) {
        return 3;
    }
    if !c.is_alphabetic() {
        if c == '+' || c == '×' || c == '−' || c == '±' {
            return 6;
        }
        return 4;
    }
    if (0x0370..=0x03FF).contains(&o) {
        return 5;
    }
    3
}

fn should_skip_print_char(ch: &str) -> bool {
    let mut chars = ch.chars();
    let Some(c) = chars.next() else {
        return true;
    };
    if chars.next().is_some() {
        return true;
    }
    if c.is_ascii_alphabetic() || c.is_ascii_digit() {
        return true;
    }
    if c == '-' {
        return true;
    }
    // Fullwidth Latin/digits (FF01–FF5E) steal ⠠+letter / digit cells from the lexer.
    let o = c as u32;
    return (0xFF01..=0xFF5E).contains(&o);
}

fn should_skip_mapping(braille: &str) -> bool {
    if braille.is_empty() || !braille.chars().any(symbols::is_braille) {
        return true;
    }
    if symbols::is_only_latin_letter_cells(braille) {
        return true;
    }
    // Dropped digit cells are owned by the numeric lexer (and numeric subscripts).
    let mut chars = braille.chars();
    if let (Some(c), None) = (chars.next(), chars.next())
        && matches!(
            c,
            '⠴' | '⠂' | '⠆' | '⠒' | '⠲' | '⠢' | '⠖' | '⠶' | '⠦' | '⠔'
                | '⠠' | '⠰' | '⠘' | '⠐' | '⠼' | '⠹' | '⠌' | '⠜' | '⠻' | '⠣'
                | '⠩' | '⠷' | '⠾' | '⠳'       // ⠳ is a bar; the grammar reads it (it is also ℔ in the table)
        ) {
            return true;
        }
    // Capital Latin is ⠠ + letter cell; typeforms always add another prefix.
    let mut chars = braille.chars();
    if chars.next() == Some('⠠')
        && let (Some(c), None) = (chars.next(), chars.next())
            && symbols::is_latin_letter_cell(c) {
                return true;
            }
    // ELI + Latin letter is owned by the letter lexer (not math-italic YAML).
    let mut chars = braille.chars();
    if chars.next() == Some('⠰') {
        let mut n = chars.next();
        if n == Some('⠠') {
            n = chars.next();
        }
        if n.is_some_and(symbols::is_latin_letter_cell) && chars.next().is_none() {
            return true;
        }
    }
    false
}

fn expand_flags(raw: &str) -> String {
    let mut out = String::new();
    for ch in raw.chars() {
        let piece: &str = match ch {
            'S' => "⠠⠨",
            'B' => "⠸",
            '𝔹' => "⠠⠸",
            'T' => "⠈",
            'I' => "⠨",
            'R' => "",
            'E' => "⠰",
            'D' => "⠸",
            'G' => "⠨",
            'V' => "⠨⠈",
            'H' => "⠠⠠",
            'U' => "⠈⠈",
            'C' => "⠠",
            'P' | '𝐏' => "⠸",
            'L' | 'l' | 'M' | 'N' | '𝑁' => "",
            'm' | 'b' => "⠐",
            'n' => "⠼",
            'W' | 'w' => "⠀",
            ',' => "⠠⠀",
            '↑' => "⠘",
            '↓' => "⠰",
            c if symbols::is_braille(c) => {
                out.push(c);
                continue;
            }
            c if (c as u32) < 128 => continue,
            _ => continue,
        };
        out.push_str(piece);
    }
    out
}

/// `letter_templates` holds the raw template of each non-ASCII letter (`α` → `GL⠁`),
/// used for ranges that spell a styled letter with its plain one.
fn collect_unicode_file(text: &str, letter_templates: &HashMap<char, String>) -> Result<Vec<(String, String)>> {
    symbols::collect_templates(text, Some("[^']+"), |glyph, letter, yaml_prefix| {
        raw_template_for_translated_glyph(glyph, letter, yaml_prefix, letter_templates)
    })
}

fn raw_template_for_translated_glyph(
    _glyph: char,
    letter: char,
    yaml_prefix: &str,
    letter_templates: &HashMap<char, String>,
) -> String {
    // A range spelled with braille cells (`а-я` → `⠁⠃⠺…`) takes the cell as it is.
    if symbols::is_braille(letter) {
        return format!("{yaml_prefix}{letter}");
    }
    if !letter.is_ascii() {
        return match letter_templates.get(&letter) {
            Some(template) => format!("{yaml_prefix}{template}"),
            None => String::new(),
        };
    }
    if letter.is_ascii_digit() {
        let cell = symbols::nemeth_digit_cell(letter);
        return format!("{yaml_prefix}N{cell}");
    }
    let cell = symbols::letter_cell(letter.to_ascii_lowercase());
    if cell.is_empty() {
        return String::new();
    }
    let is_cap = letter.is_ascii_uppercase();
    let mut prefix = yaml_prefix.to_string();
    if prefix == "I" {
        // The YAML file leaves the English-letter indicator out for italic letters because `braille.rs` adds it
        // (Nemeth 6.3.4). Without it, an italic a would look like α.
        prefix.push('E');
    }
    if is_cap && !prefix.contains('C') {
        prefix.push('C');
    }
    format!("{prefix}L{cell}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_equals() {
        clear_nemeth_symbol_cache();
        ensure_nemeth_symbols_loaded().unwrap();
        let m = match_nemeth_symbol("⠨⠅");
        assert_eq!(m.as_ref().map(|x| &*x.1), Some("="));
    }

    #[test]
    fn loads_plus() {
        clear_nemeth_symbol_cache();
        ensure_nemeth_symbols_loaded().unwrap();
        let m = match_nemeth_symbol("⠬");
        assert_eq!(m.as_ref().map(|x| &*x.1), Some("+"));
    }

    #[test]
    fn loads_both_unicode_files() {
        clear_nemeth_symbol_cache();
        ensure_nemeth_symbols_loaded().unwrap();
        let n = cached_symbol_count();
        assert!(n > 200, "expected Nemeth unicode.yaml coverage, got {n}");
    }

    #[test]
    fn greek_alpha() {
        clear_nemeth_symbol_cache();
        ensure_nemeth_symbols_loaded().unwrap();
        let m = match_nemeth_symbol("⠨⠁");
        assert!(
            m.as_ref().is_some_and(|(_, p)| &**p == "α"),
            "expected α, got {m:?}"
        );
    }

    #[test]
    fn space_sensitive_cells_map_to_relation() {
        // The table keeps the relation print for each shared cell string,
        // so spacing (decided in the parser) is the only thing that changes it.
        clear_nemeth_symbol_cache();
        ensure_nemeth_symbols_loaded().unwrap();
        for (cells, relation) in [
            ("⠨⠅", "="),
            ("⠈⠑", "∈"),
            ("⠈⠱", "∼"),
            ("⠐⠂", "∶"),
            ("⠰⠆", "∷"),
            ("⠐⠅⠈⠐⠅⠻", "≪"),
        ] {
            let m = match_nemeth_symbol(cells);
            assert_eq!(
                m.as_ref().map(|x| &*x.1),
                Some(relation),
                "{cells} should map to {relation}, got {m:?}"
            );
        }
    }

    #[test]
    fn does_not_steal_bare_letter() {
        clear_nemeth_symbol_cache();
        ensure_nemeth_symbols_loaded().unwrap();
        let m = match_nemeth_symbol("⠭");
        assert!(
            m.is_none() || m.as_ref().is_some_and(|(b, _)| *b != "⠭"),
            "bare ⠭ must remain for the letter lexer, got {m:?}"
        );
    }

    #[test]
    fn does_not_steal_capital_latin() {
        clear_nemeth_symbol_cache();
        ensure_nemeth_symbols_loaded().unwrap();
        let m = match_nemeth_symbol("⠠⠓");
        assert!(
            m.is_none() || m.as_ref().is_some_and(|(b, _)| *b != "⠠⠓"),
            "⠠⠓ must remain for the capital-letter lexer, got {m:?}"
        );
    }
}
