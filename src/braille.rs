#![allow(clippy::needless_return)]
use strum::Display;
use sxd_document_no_unsafe::dom::{Element, ChildOfElement};
use sxd_document_no_unsafe::Package;
use sxd_document_no_unsafe::as_str;
use crate::definitions::SPEECH_DEFINITIONS;
use crate::errors::*;
use crate::pretty_print::mml_to_string;
use crate::prefs::PreferenceManager;
use std::cell::Ref;
use lazy_regex::{lazy_regex, Lazy};
use regex::{Captures, Regex, RegexSet, Replacer};
use phf::{phf_map, phf_set};
use crate::speech::{BRAILLE_RULES, POSTFIX_CONCAT_INDICATOR, SpeechRulesWithContext, braille_replace_chars, make_quoted_string};
use crate::canonicalize::get_parent;
use std::borrow::Cow;
use std::fmt;
use std::ops::Range;
use std::sync::LazyLock;
#[allow(unused_imports)]
use log::{debug, error};

fn is_ueb_prefix(ch: char) -> bool {
    matches!(ch, '⠼' | '⠈' | '⠘' | '⠸' | '⠐' | '⠨' | '⠰' | '⠠')
}

/// Returns the braille *char* at the given position in the braille string.
fn braille_at(braille: &str, index: usize) -> char {
    // braille is always 3 bytes per char
    return braille[index..index+3].chars().next().unwrap();

}

/// Rules write this for the row separator "⣍" (see `braille_mathml`). It is unchanged by adding dots 7 & 8 (0xC0).
const ROW_SEPARATOR_MARKER: char = '⏎';

/// Highlighting and finding a position work with bytes and assume that every character is a braille cell (3 bytes).
/// This isn't true for LaTeX and ASCIIMath, or if a preference such as "UEB_SansSerif" isn't braille.
fn has_only_braille_cells(braille: &str) -> bool {
    return braille.chars().all(|ch| ('\u{2800}'..='\u{28FF}').contains(&ch) || ch == ROW_SEPARATOR_MARKER);
}

/// braille the MathML
/// If 'nav_node_id' is not an empty string, then the element with that id will have dots 7 & 8 turned on as per the pref
/// Returns the braille string (highlighted) along with the *character* start/end of the highlight (whole string if no highlight)
pub fn braille_mathml(mathml: Element, nav_node_id: &str) -> Result<(String, usize, usize)> {
    return BRAILLE_RULES.with(|rules| {
        rules.borrow_mut().read_files()?;
        let rules = rules.borrow();
        let new_package = Package::new();
        let mut rules_with_context = SpeechRulesWithContext::new(&rules, new_package.as_document(), nav_node_id, 0);
        let braille_string = rules_with_context.match_pattern::<String>(mathml)
                        .context("Pattern match/replacement failure!")?;
        // debug!("braille_mathml: braille string: {}", &braille_string);
        // braille from 'tc:' in an 'mo' still has the concat indicator (leaf text does not)
        let braille_string = braille_string.replace(' ', "").replace(POSTFIX_CONCAT_INDICATOR, "");
        let pref_manager = rules_with_context.get_rules().pref_manager.borrow();
        let highlight_style = pref_manager.pref_to_string("BrailleNavHighlight");
        let braille_code = pref_manager.pref_to_string("BrailleCode");
        let braille = match get_braille_code(&braille_code) {
            Some(code) => code.cleanup(pref_manager, braille_string),
            // probably needs cleanup if someone has another code, but this will have to get added by hand
            None => braille_string.trim_matches('⠀').to_string(),
        };

        let (braille, start, end) = if highlight_style != "Off" && has_only_braille_cells(&braille) {
            highlight_braille_chars(braille, &braille_code, highlight_style == "All")
        } else {
            let end = braille.chars().count();
            (braille, 0, end)
        };
        // The row separator "⣍" has dots 7 & 8, so it would be taken as part of the navigation highlight.
        // The rules write ROW_SEPARATOR_MARKER instead; it is 3 bytes like a braille char, so the positions don't change.
        return Ok( (braille.replace(ROW_SEPARATOR_MARKER, "⣍"), start, end) );
    });
    
    /// highlight with dots 7 & 8 based on the highlight style
    /// both the start and stop points will be extended to deal with indicators such as capitalization
    /// if 'fill_range' is true, the interior will be highlighted
    /// Returns the braille string (highlighted) along with the [start, end) *character* of the highlight (whole string if no highlight)
    fn highlight_braille_chars(braille: String, braille_code: &str, fill_range: bool) -> (String, usize, usize) {
        let mut braille = braille;
        // some special (non-braille) chars weren't converted to having dots 7 & 8 to indicate navigation position
        // they need to be added to the start

        // find start and end (byte) indexes of the highlighted region (braille chars have length=3 bytes)
        let start = braille.find(is_highlighted);
        let end = braille.rfind(is_highlighted);
        if start.is_none() {
            assert!(end.is_none());
            let end = braille.len();
            return (braille, 0, end/3);
        };

        let start = start.unwrap();
        let mut end = end.unwrap() + 3;         // always exists if start exists ('end' is exclusive)
        // debug!("braille highlight: start/end={}/{}; braille={}", start/3, end/3, braille);
        let mut start = highlight_first_indicator(&mut braille, braille_code, start, end);
        if let Some(new_range) = expand_highlight(&mut braille, braille_code, start, end) {
            (start, end) = new_range
        }

        if start == end {
            return (braille, start/3, end/3);
        }

        if !fill_range {
            return (braille, start/3, end/3);
        }

        let mut result = String::with_capacity(braille.len());
        result.push_str(&braille[..start]);
        let highlight_region =&mut braille[start..end];
        for ch in highlight_region.chars() {
            result.push( highlight(ch) );
        };
        result.push_str(&braille[end..]);
        return (result, start/3, end/3);

        /// Return the byte index of the first place to highlight
        fn highlight_first_indicator(braille: &mut String, braille_code: &str, start_index: usize, end_index: usize) -> usize {
            // chars in the braille block range use 3 bytes -- we can use that to optimize the code some
            let first_ch = unhighlight(braille_at(braille, start_index));

            // need to highlight (optional) capital/number, language, and style (max 2 chars) also in that (rev) order
            let mut prefix_ch_index = std::cmp::max(0, start_index as isize - 5*3) as usize;
            if prefix_ch_index == 0 {
                // don't count the word or passage mode as part of a indicator (UEB); other codes return 0
                prefix_ch_index = get_braille_code(braille_code).map_or(0, |code| code.highlight_word_passage_prefix(braille));
            }
            let indicators = &braille[prefix_ch_index..start_index];   // chars to be examined
            // treat unknown codes like UEB because they probably have similar number and letter prefixes
            let n_indicator_chars = get_braille_code(braille_code)
                .map_or_else(|| i_start_ueb(indicators), |code| code.highlight_first_indicator_len(indicators, first_ch));
            let i_byte_start = start_index - 3 * n_indicator_chars;
            if i_byte_start < start_index {
                // remove old highlight as long as we don't wipe out the end highlight
                if start_index < end_index {
                    let old_first_char_bytes = start_index..start_index+3;
                    let replacement_str = unhighlight(braille_at(braille, start_index)).to_string();
                    braille.replace_range(old_first_char_bytes, &replacement_str);
                }

                // add new highlight
                let new_first_char_bytes = i_byte_start..i_byte_start+3;
                let replacement_str = highlight(braille_at(braille, i_byte_start)).to_string();
                braille.replace_range(new_first_char_bytes, &replacement_str);
            }

            return i_byte_start;
        }

        /// Return the byte indexes of the first and last place to highlight
        /// Currently, this only does something for CMU braille (see `Cmu::expand_highlight`)
        fn expand_highlight(braille: &mut String, braille_code: &str, start_index: usize, end_index: usize) -> Option<(usize, usize)> {
            if start_index == 0 || end_index == braille.len() {
                return None;
            }
            return get_braille_code(braille_code)?.expand_highlight(braille, start_index, end_index);
        }
    }
}

/// Returns the number of chars at the end of `braille_prefix` that are indicators for `first_ch` (e.g., 1 for a capital letter).
/// `braille_prefix` is the Nemeth braille before `first_ch`. Every char that is counted is in it, so the count is never too large.
fn i_start_nemeth(braille_prefix: &str, first_ch: char) -> usize {
    let mut n_chars = 0;
    let prefix = &mut braille_prefix.chars().rev().peekable();
    let nearest = prefix.peek().copied();
    if nearest == Some('⠠') {  // cap indicator
        n_chars += 1;
        prefix.next();
        if prefix.next_if_eq(&'⠠').is_some() {      // word in caps or Hebrew
            n_chars += 1;
        }
    } else if (nearest == Some('⠼') && is_nemeth_number(first_ch)) ||  // number indicator
              matches!(nearest, Some('⠸' | '⠈' | '⠨')) {         // bold, script/blackboard, italic indicator
        n_chars += 1;
        prefix.next();
    }

    if prefix.next_if(|ch| matches!(ch, '⠰' | '⠸' | '⠨')).is_some() {   // English, German, Greek
        n_chars += 1;
    } else if prefix.next_if_eq(&'⠈').is_some() {
        n_chars += 1;
        // Russian/Greek Variant, or a typeform before script or Russian (e.g., "⠸⠈⠼⠶" is a bold script 7)
        if prefix.next_if(|ch| matches!(ch, '⠈' | '⠨' | '⠸')).is_some() {
            n_chars += 1;
        }
    }
    return n_chars;

    fn is_nemeth_number(ch: char) -> bool {
        matches!(ch, '⠂' | '⠆' | '⠒' | '⠲' | '⠢' | '⠖' | '⠶' | '⠦' | '⠔' | '⠴' | '⠨')
    }
}

/// Given a position in a UEB string, what is the position character that starts it (e.g, the prev char for capital letter)
fn i_start_ueb(braille_prefix: &str) -> usize {
    let prefix = &mut braille_prefix.chars().rev().peekable();
    let mut n_chars = 0;
    while let Some(ch) = prefix.next() {
        if is_ueb_prefix(ch) {
            n_chars += 1;
        } else if ch == '⠆' {
            let n_typeform_chars = check_for_typeform(prefix);
            if n_typeform_chars > 0 {
                n_chars += n_typeform_chars;
            } else {
                break;
            }
        } else {
            break;
        }
    }
    return n_chars;
}


fn check_for_typeform(prefix: &mut dyn std::iter::Iterator<Item=char>) -> usize {
    if let Some(typeform_indicator) = prefix.next() {
        if is_ueb_typeform_prefix(typeform_indicator) {
            return 2;
        } else if typeform_indicator == '⠼' &&
                  let Some(user_defined_typeform_indicator) = prefix.next() &&
                  (is_ueb_typeform_prefix(user_defined_typeform_indicator) || user_defined_typeform_indicator == '⠐') {
                    return 3;
                }
    }
    return 0;

    fn is_ueb_typeform_prefix(ch: char) -> bool {
        matches!(ch, '⠈' | '⠘' | '⠸' | '⠨')
    }
}

/// A braille code (Nemeth, UEB, ...).
///
/// Each code encapsulates its per-code post-processing ("cleanup"), leaf-char generation,
/// grouping decision, and navigation-highlight knobs. To add a new code: create a unit struct,
/// implement this trait, and register it in `braille_code()`. The four dispatch sites
/// (cleanup in `braille_mathml`, `BrailleChars::get_braille_chars`, `NeedsToBeGrouped`,
/// and `highlight_braille_chars`) all go through the registry, so no other code needs to change.
trait BrailleCode: Sync {
    /// Name of the code, as used by the `BrailleCode` preference and in rule files.
    fn name(&self) -> &'static str;

    /// Post-process the raw (rule-generated) braille into the final braille string.
    fn cleanup(&self, pref_manager: Ref<PreferenceManager>, raw_braille: String) -> String;

    /// Braille chars for a *leaf* node (mn/mi/mo/mtext/ms). Default: the code has no leaf handling.
    fn get_braille_chars(&self, _node: Element, _text_range: Option<Range<usize>>) -> Result<String> {
        bail!("get_braille_chars: braille code '{}' does not implement leaf char generation", self.name());
    }

    /// Whether `mathml` needs grouping indicators around it. Default: the code doesn't use grouping.
    fn needs_grouping(&self, _mathml: Element, _is_base: bool) -> StdResult<bool, XPathError> {
        return Err(XPathError::Other { what: format!(
            "NeedsToBeGrouped: braille code arg '{}' is not a known code ('UEB', 'CMU', or 'Swedish')", self.name()) });
    }

    // --- navigation-highlight knobs (UEB-like defaults; override per code as needed) ---

    /// Number of prefix braille cells (before the first highlighted char) that belong to that char.
    fn highlight_first_indicator_len(&self, indicators: &str, _first_ch: char) -> usize {
        return i_start_ueb(indicators);
    }
    /// Number of leading cells that are a word/passage indicator and should not be counted as an
    /// indicator run (only relevant when the highlight starts at the very beginning). UEB only.
    fn highlight_word_passage_prefix(&self, _braille: &str) -> usize { return 0; }
    /// Expand the highlight to include grouping indicators around the selection. CMU only.
    fn expand_highlight(&self, _braille: &mut String, _start_index: usize, _end_index: usize) -> Option<(usize, usize)> {
        return None;
    }
}

/// The braille codes that have Rust code of their own (e.g., to clean up the indicators that the rules write).
/// A code doesn't have to be here: with only a directory in Rules/Braille, the braille is what its rules write.
static BRAILLE_CODES: [&dyn BrailleCode; 12] = [
    &Nemeth, &Ueb, &Vietnam, &Cmu, &Finnish, &Russian, &Swedish, &Polish, &French, &Japanese, &LaTeX, &AsciiMath,
];

/// Look up the implementation for a braille code name. Returns `None` for unknown codes.
fn get_braille_code(code: &str) -> Option<&'static dyn BrailleCode> {
    return BRAILLE_CODES.iter().copied().find(|braille_code| braille_code.name() == code);
}

/// The name of a braille code as it is spelled in `BRAILLE_CODES` (e.g., "Nemeth" for "nemeth"). Returns `None` if it isn't there.
pub(crate) fn braille_code_name(code: &str) -> Option<&'static str> {
    return BRAILLE_CODES.iter().map(|braille_code| braille_code.name()).find(|name| name.eq_ignore_ascii_case(code));
}

struct Nemeth;
struct Ueb;
struct Vietnam;
struct Cmu;
struct Finnish;
struct Russian;
struct Swedish;
struct Polish;
struct French;
struct Japanese;
#[allow(non_camel_case_types)]
struct LaTeX;
struct AsciiMath;

impl BrailleCode for Nemeth {
    fn name(&self) -> &'static str { "Nemeth" }
    fn cleanup(&self, pref_manager: Ref<PreferenceManager>, raw_braille: String) -> String { nemeth_cleanup(pref_manager, raw_braille) }
    fn get_braille_chars(&self, node: Element, text_range: Option<Range<usize>>) -> Result<String> { BrailleChars::get_braille_nemeth_chars(node, text_range) }
    fn highlight_first_indicator_len(&self, indicators: &str, first_ch: char) -> usize { i_start_nemeth(indicators, first_ch) }
}

impl BrailleCode for Ueb {
    fn name(&self) -> &'static str { "UEB" }
    fn cleanup(&self, pref_manager: Ref<PreferenceManager>, raw_braille: String) -> String { ueb_cleanup(pref_manager, raw_braille) }
    fn get_braille_chars(&self, node: Element, text_range: Option<Range<usize>>) -> Result<String> { BrailleChars::get_braille_ueb_chars(node, text_range) }
    fn needs_grouping(&self, mathml: Element, is_base: bool) -> StdResult<bool, XPathError> { Ok(NeedsToBeGrouped::needs_grouping_for_ueb(mathml, is_base)) }
    fn highlight_word_passage_prefix(&self, braille: &str) -> usize {
        // don't count the word or passage mode as part of an indicator
        if braille.starts_with("⠰⠰⠰") { return 9; } else if braille.starts_with("⠰⠰") { return 6; } else { return 0; }
    }
}

impl BrailleCode for Vietnam {
    fn name(&self) -> &'static str { "Vietnam" }
    fn cleanup(&self, pref_manager: Ref<PreferenceManager>, raw_braille: String) -> String { vietnam_cleanup(pref_manager, raw_braille) }
    fn get_braille_chars(&self, node: Element, text_range: Option<Range<usize>>) -> Result<String> { BrailleChars::get_braille_vietnam_chars(node, text_range) }
}

impl BrailleCode for Cmu {
    fn name(&self) -> &'static str { "CMU" }
    fn cleanup(&self, pref_manager: Ref<PreferenceManager>, raw_braille: String) -> String { cmu_cleanup(pref_manager, raw_braille) }
    fn get_braille_chars(&self, node: Element, text_range: Option<Range<usize>>) -> Result<String> { BrailleChars::get_braille_cmu_chars(node, text_range) }
    fn needs_grouping(&self, mathml: Element, is_base: bool) -> StdResult<bool, XPathError> { Ok(NeedsToBeGrouped::needs_grouping_for_cmu(mathml, is_base)) }
    fn expand_highlight(&self, braille: &mut String, start_index: usize, end_index: usize) -> Option<(usize, usize)> {
        // For CMU, we want to expand mrows to include the opening and closing grouping indicators if they exist
        let first_ch = unhighlight(braille_at(braille, start_index));
        let last_ch = unhighlight(braille_at(braille, end_index-3));
        // We need to be careful not to expand the selection if we are already on a grouping indicator
        if first_ch == '⠢' && last_ch == '⠔'{
            return None;
        }
        let preceding_ch = braille_at(braille, start_index-3);
        if preceding_ch != '⠢' {
            return None;
        }

        let following_ch = braille_at(braille, end_index);
        if following_ch != '⠔' {
            return None;
        }

        let preceding_ch = highlight(preceding_ch);
        braille.replace_range(start_index-3..start_index+3, format!("{preceding_ch}{first_ch}").as_str());
        let following_ch = highlight(following_ch);
        braille.replace_range(end_index-3..end_index+3, format!("{last_ch}{following_ch}").as_str());
        return Some( (start_index-3, end_index + 3) );
    }
}

impl BrailleCode for Finnish {
    fn name(&self) -> &'static str { "Finnish" }
    fn cleanup(&self, pref_manager: Ref<PreferenceManager>, raw_braille: String) -> String { finnish_cleanup(pref_manager, raw_braille) }
    fn get_braille_chars(&self, node: Element, text_range: Option<Range<usize>>) -> Result<String> { BrailleChars::get_braille_finnish_chars(node, text_range) }
}

impl BrailleCode for Russian {
    fn name(&self) -> &'static str { "Russian" }
    fn cleanup(&self, pref_manager: Ref<PreferenceManager>, raw_braille: String) -> String { russian_cleanup(pref_manager, raw_braille) }
    fn get_braille_chars(&self, node: Element, text_range: Option<Range<usize>>) -> Result<String> { BrailleChars::get_braille_russian_chars(node, text_range) }    // FIX: need to figure out what to implement
}

impl BrailleCode for Swedish {
    fn name(&self) -> &'static str { "Swedish" }
    fn cleanup(&self, pref_manager: Ref<PreferenceManager>, raw_braille: String) -> String { swedish_cleanup(pref_manager, raw_braille) }
    fn get_braille_chars(&self, node: Element, text_range: Option<Range<usize>>) -> Result<String> { BrailleChars::get_braille_ueb_chars(node, text_range) }    // FIX: need to figure out what to implement
    fn needs_grouping(&self, mathml: Element, is_base: bool) -> StdResult<bool, XPathError> { Ok(NeedsToBeGrouped::needs_grouping_for_swedish(mathml, is_base)) }
}

impl BrailleCode for Polish {
    fn name(&self) -> &'static str { "Polish" }
    fn cleanup(&self, pref_manager: Ref<PreferenceManager>, raw_braille: String) -> String { polish_cleanup(pref_manager, raw_braille) }
    fn get_braille_chars(&self, node: Element, text_range: Option<Range<usize>>) -> Result<String> {
        // The typefaces are in unicode-full.yaml: canonicalization changes the letters based on 'mathvariant'
        let text = BrailleChars::substring(as_str!(as_text(node)), &text_range);
        return braille_replace_chars(&text, node);
    }
}

impl BrailleCode for French {
    fn name(&self) -> &'static str { "French" }
    fn cleanup(&self, pref_manager: Ref<PreferenceManager>, raw_braille: String) -> String { french_cleanup(pref_manager, raw_braille) }
    fn get_braille_chars(&self, node: Element, text_range: Option<Range<usize>>) -> Result<String> { BrailleChars::get_braille_ueb_chars(node, text_range) }
    fn needs_grouping(&self, mathml: Element, is_base: bool) -> StdResult<bool, XPathError> { Ok(NeedsToBeGrouped::needs_grouping_for_french(mathml, is_base)) }
}

impl BrailleCode for Japanese {
    fn name(&self) -> &'static str { "Japanese" }
    fn cleanup(&self, pref_manager: Ref<PreferenceManager>, raw_braille: String) -> String { japanese_cleanup(pref_manager, raw_braille) }
    fn get_braille_chars(&self, node: Element, text_range: Option<Range<usize>>) -> Result<String> {
        let text = BrailleChars::substring(as_str!(as_text(node)), &text_range);
        return japanese_braille_chars(&text, node);
    }
    fn needs_grouping(&self, mathml: Element, is_base: bool) -> StdResult<bool, XPathError> { Ok(NeedsToBeGrouped::needs_grouping_for_japanese(mathml, is_base)) }
}

impl BrailleCode for LaTeX {
    fn name(&self) -> &'static str { "LaTeX" }
    fn cleanup(&self, pref_manager: Ref<PreferenceManager>, raw_braille: String) -> String { LaTeX_cleanup(pref_manager, raw_braille) }
}

impl BrailleCode for AsciiMath {
    fn name(&self) -> &'static str { "ASCIIMath" }
    fn cleanup(&self, pref_manager: Ref<PreferenceManager>, raw_braille: String) -> String { ASCIIMath_cleanup(pref_manager, raw_braille) }
}

// FIX: if 8-dot braille is needed, perhaps the highlights can be shifted to a "highlighted" 256 char block in private space 
//   they would need to be unshifted for the external world
fn is_highlighted(ch: char) -> bool {
    // Nemeth's marker '𝑏' (a highlighted baseline indicator) isn't included: other codes can have it as a letter (e.g., ASCIIMath)
    return ('\u{28C0}'..='\u{28FF}').contains(&ch);           // 0x28C0..0x28FF all have dots 7 & 8 on
}

fn highlight(ch: char) -> char {
    // safe because we have checked the range
    return unsafe{char::from_u32_unchecked(ch as u32 | 0xC0)};    // 0x28C0..0x28FF all have dots 7 & 8 on
}

fn unhighlight(ch: char) -> char {
    let ch_as_u32 = ch as u32;
    if (0x28C0..=0x28FF).contains(&ch_as_u32) {              // 0x28C0..0x28FF all have dots 7 & 8 on
        return unsafe{char::from_u32_unchecked(ch_as_u32 & 0x283F)};  // safe because we have checked the range
    } else {
        return ch;
    }
}

use std::cell::RefCell;
thread_local!{
    /// Count number of probes -- get a sense of how well algorithm is working (for debugging)
    static N_PROBES: RefCell<usize> = const { RefCell::new(0) };
}


/// Given a 0-based braille position, return the id of the smallest MathML node enclosing it.
/// This node might be a leaf with an offset.
pub fn get_navigation_node_from_braille_position(mathml: Element, position: usize) -> Result<(String, usize)> {
    // This works via a "smart" binary search (the trees aren't binary or balanced, we estimate the child to look in):
    //   braille the mathml with a nav node and see where 'position' is in relation to the start/end of the nav node
    // Each call to find_navigation_node() returns a search state that tell us where to look next if not found
    #[derive(Debug, Display)]
    enum SearchStatus {
        LookInParent,       // look up a level for exact match
        LookLeft,           // went too far, backup
        LookRight,          // continue searching right
        NotInBraille,       // nothing is highlighted (e.g., invisible times), so this doesn't tell where to look
        Found,
    }

    struct SearchState<'e> {
        status: SearchStatus,
        node: Element<'e>,
        highlight_start: usize,     // if status is Found, then this is the offset within a leaf node
        highlight_end: usize,       // if status is Found, this is ignored
    }

    // save the current highlight state, set the state to be the end points so we can find the braille, then restore the state
    // FIX: this can fail if there is 8-dot braille
    use crate::interface::{get_preference, set_preference};
    let saved_highlight_style = get_preference("BrailleNavHighlight")?;
    set_preference("BrailleNavHighlight", "EndPoints")?;

    N_PROBES.with(|n| {*n.borrow_mut() = 0});
    // dive into the child of the <math> element (should only be one)
    let Some(child) = mathml.children().first().copied() else {
        set_preference("BrailleNavHighlight", saved_highlight_style.as_str())?;
        bail!("No MathML has been set: call SetMathML() first (or it failed)");
    };
    let search_state = find_navigation_node(mathml, as_element(child), position);
    set_preference("BrailleNavHighlight", saved_highlight_style.as_str())?;   // restore it, even if the search failed
    let search_state = search_state?;

    // we know the attr value exists because it was found internally
    // FIX: what should be done if we never did the search?
    match search_state.status {
        SearchStatus::Found | SearchStatus::LookInParent | SearchStatus::NotInBraille => {
            return Ok( (search_state.node.attribute_value("id").unwrap().to_string(), search_state.highlight_start) )
        },
        _ => {
            // weird state -- return the entire expr
            match mathml.attribute_value("id") {
                None => bail!("'id' is not present on mathml: {}", mml_to_string(mathml)),
                Some(id) => return Ok( (id.to_string(), 0) ),
            }
        }
    } 

    /// find the navigation node that most tightly encapsulates the target position (0-based)
    /// 'node' is the current node we are on inside of 'mathml'
    fn find_navigation_node<'e>(mathml: Element<'e>, node: Element<'e>, target_position: usize) -> Result<SearchState<'e>> {
        let raw_node_id = node.attribute_value("id");
        let node_id = match raw_node_id.as_deref() {
            Some(id) => id,
            None => bail!("'id' is not present on mathml: {}", mml_to_string(node)),
        };
        N_PROBES.with(|n| {*n.borrow_mut() += 1});
        let (braille, char_start, char_end) = braille_mathml(mathml, node_id)?;
        // without a highlight, the range is all of the braille
        let has_only_braille_cells = has_only_braille_cells(&braille);
        let is_in_braille = has_only_braille_cells &&
                    (braille.starts_with(is_highlighted) || char_start > 0 || char_end < braille.len()/3);
        let mut status = None;
        // debug!("find_navigation_node ({}, id={}): highlight=[{}, {});  target={}", name(node), node_id, char_start, char_end, target_position);
        if is_leaf(node) {
            if !is_in_braille {
                // debug!("  return due invisible char (?)' ");
                status = Some(SearchStatus::NotInBraille);
            } else if char_start <= target_position && target_position < char_end {
                // FIX: need to handle multi-char leaves and set the offset (char_start) appropriately
                // debug!("  return due to target_position inside leaf: {} <= {} < {}", char_start, target_position, char_end);
                return Ok( SearchState {
                    status: SearchStatus::Found,
                    node,
                    highlight_start: target_position - char_start,
                    highlight_end: 0,
                });
            } else if name(node) == "mo" {
                // if there is whitespace before or after the operator, consider the operator to be a match
                if (char_start > 0 && target_position == char_start - 1 && 
                    braille_at(&braille, 3*(char_start - 1)) == '⠀' && is_operator_that_adds_whitespace(node)) ||
                   (3*char_end < braille.len() && target_position == char_end &&
                    braille_at(&braille, 3*char_end) == '⠀' && is_operator_that_adds_whitespace(node)) {
                    return Ok( SearchState {
                        status: SearchStatus::Found,
                        node,
                        highlight_start: 0,
                        highlight_end: 0,
                    } );
                }
            }
        }
        if status.is_none() {
            if target_position < char_start {
                // debug!("  return due to target_position {} < start {}", target_position, char_start);
                status = Some(SearchStatus::LookLeft);
            } else if target_position >= char_end {
                // debug!("  return due to target_position {} >= end {}", target_position, char_end);
                status = Some(SearchStatus::LookRight);
            }
        }
        if let Some(status) = status {
            return Ok( SearchState {
                status,
                node,
                highlight_start: char_start,
                highlight_end: char_end,
            } );
        }

        if !has_only_braille_cells {
            // nothing is highlighted, so there is no way to tell which child it is
            return Ok( SearchState {
                status: SearchStatus::NotInBraille,
                node,
                highlight_start: 0,
                highlight_end: 0,
            } );
        }

        let children = node.children();
        let mut i_left_child = 0;                         // inclusive
        let mut i_right_child = children.len();           // exclusive
        let mut call_start = char_start;
        let mut guess_fn: Box<dyn Fn(usize, usize, usize, usize) -> usize> = Box::new(|i_left, i_right, start, target: usize| guess_child_node_ltr(&children, i_left, i_right, start, target));
        let mut n_guesses = 0;
        while i_left_child < i_right_child {
            // The estimates can be far off (e.g., "=" is 4 cells in Nemeth, not 2), and then the guesses can go back and forth
            //   between the two ends, which eliminates only one child each time. Trying the middle every other time avoids that.
            n_guesses += 1;
            let i_guess_child = if n_guesses > 2 && n_guesses % 2 == 1 {
                (i_left_child + i_right_child) / 2
            } else {
                guess_fn(i_left_child, i_right_child, call_start, target_position)
            };
            // if the child isn't in the braille, use the next one that is
            let mut i_visible_child = i_guess_child;
            let mut status = find_navigation_node(mathml, as_element(children[i_visible_child]), target_position)?;
            while matches!(status.status, SearchStatus::NotInBraille) && i_visible_child + 1 < i_right_child {
                i_visible_child += 1;
                status = find_navigation_node(mathml, as_element(children[i_visible_child]), target_position)?;
            }
            // debug!("  in {} loop: status: {}, child: left/guess/right {}/({},{})/{}; highlight=[{}, {})", 
            //         name(node), status.status,
            //         i_left_child, i_guess_child, name(as_element(children[i_guess_child])),i_right_child,
            //         status.highlight_start, status.highlight_end);
            match status.status {
                SearchStatus::Found => {
                    return Ok(status);
                },
                SearchStatus::LookInParent => {
                    let (_, start, end) = braille_mathml(mathml, node_id)?;
                    // debug!("  parent ({}) braille: start/end={}/{};  target_position={}", name(node), start, end, target_position);
                    if start <= target_position && target_position < end {
                        // debug!("  ..found: id={}", node_id);
                        return Ok( SearchState{
                            status: SearchStatus::Found,
                            node,
                            highlight_start: 0,
                            highlight_end: 0,
                        } );      // done or look up another level
                    }
                    return Ok(status);  // look up a level
                },
                SearchStatus::NotInBraille => {
                    i_right_child = i_guess_child;
                },
                SearchStatus::LookLeft => {
                    i_right_child = if i_guess_child == 0 {0} else {i_guess_child};         // exclusive
                    call_start = status.highlight_start-1;
                    guess_fn = Box::new(|i_left, i_right, start, target| guess_child_node_rtl(&children, i_left, i_right, start, target));
                },
                SearchStatus::LookRight => {
                    i_left_child = i_visible_child+1;
                    call_start = status.highlight_end+1;
                    guess_fn = Box::new(|i_left, i_right, start, target| guess_child_node_ltr(&children, i_left, i_right, start, target));
                },
            }
        }
        // debug!("Didn't child in node {}: left/right={}/{};  target_position={}", name(node), i_left_child, i_right_child, target_position);

        // if we get here, we didn't find it in the children
        // debug!("..end of loop: look in parent of {} has start/end={}/{}", name(node), char_start, char_end);
        return Ok( SearchState{
            status: if !is_in_braille {SearchStatus::NotInBraille}
                    else if char_start <= target_position && target_position <= char_end {SearchStatus::Found}
                    else {SearchStatus::LookInParent},
            node,
            highlight_start: 0,
            highlight_end: 0,
        } );
    }

    /// True if the spaces around the operator `node` are part of its braille.
    /// The rules that add the spaces use the same list. A code that doesn't have the list (e.g., CMU) doesn't add spaces to
    /// comparison operators: a space next to one is from something else (e.g., the end of a fraction).
    fn is_operator_that_adds_whitespace(node: Element) -> bool {
        use crate::definitions::BRAILLE_DEFINITIONS;
        if PreferenceManager::get().borrow().pref_to_string("UseSpacesAroundAllOperators") == "true" {
            return true;
        } 

        return BRAILLE_DEFINITIONS.with(|definitions| {
            let definitions = definitions.borrow();
            return definitions.get_hashset("NemethComparisonOperators")
                        .is_some_and(|comparison_operators| comparison_operators.contains(as_str!(as_text(node))));
        });        
    }

    /// look in children[i_left..i_right] for a count that exceeds target
    fn guess_child_node_ltr(children: &[ChildOfElement], i_left: usize, i_right: usize, start: usize, target: usize) -> usize {
        let mut estimated_position = start;
        // number of chars to add for number indicators
        let n_number_indicator = if PreferenceManager::get().borrow().pref_to_string("BrailleCode") == "Nemeth" {0} else {1};   // Nemeth doesn't typically need number or letter indicators
        #[allow(clippy::needless_range_loop)]  // I don't like enumerate/take/skip here
        for i in i_left..i_right {
            estimated_position += estimate_braille_chars(children[i], n_number_indicator);
            if estimated_position >= target {
                return i;
            }
        }
        return i_right-1;       // estimate was too large, return the last child as a guess
    }

    /// look in children[i_left..i_right].rev for a count that is less than target
    fn guess_child_node_rtl(children: &[ChildOfElement], i_left: usize, i_right: usize, start: usize, target: usize) -> usize {
        let mut estimated_position = start;
        let n_number_indicator = if PreferenceManager::get().borrow().pref_to_string("BrailleCode") == "Nemeth" {0} else {1};   // Nemeth doesn't typically need number or letter indicators
        for i in (i_left..i_right).rev() {
            estimated_position = estimated_position.saturating_sub(estimate_braille_chars(children[i], n_number_indicator));
            if estimated_position <= target {
                return i;
            }
        }
        return i_left;       // estimate was too small, return the first child as a guess
    }

    fn estimate_braille_chars(child: ChildOfElement, n_number_indicator: usize) -> usize {
        let node = as_element(child);
        let leaf_name = as_str!(name(node));
        if is_leaf(node) {
            let text = as_text(node);
            // len() is close since mn's probably have ASCII digits and lower case vars are common (count as) and other chars need extra braille chars
            // don't want to count invisible chars since they don't display and would give a length = 3
            if text == "\u{2061}" || text == "\u{2062}"  {       // invisible function apply/times (most common by far)
                return 0;
            }
            // We can't know what encoding the user is using for LaTeX and ASCIIMath -- assume 8-dot braille
            let braille_code = PreferenceManager::get().borrow().pref_to_string("BrailleCode");
            if braille_code == "LaTeX" || braille_code == "ASCIIMath" {
                return text.len();
            } else {    
                return match leaf_name {
                    "mn" => n_number_indicator + text.len(),
                    "mo" => 2,  // could do better by actually brailling char, but that is more expensive
                    _ => text.len(),
                }
            }
        }
        let mut estimate = if leaf_name == "mrow" {0} else {node.children().len() + 1};     // guess extra chars need for mfrac, msub, etc (start+intermediate+end).
        if leaf_name == "msup" || leaf_name == "msub" || leaf_name == "msubsup" {
            estimate -= 1;   // opening superscript/subscript indicator not needed
        }
        for child in node.children() {
            estimate += estimate_braille_chars(child, n_number_indicator);
        }
        // debug!("estimate_braille_chars for {}: {}", crate::canonicalize::element_summary(as_element(child)), estimate);
        return estimate;
    }
}

fn nemeth_cleanup(_pref_manager: Ref<PreferenceManager>, raw_braille: String) -> String {
    // Typeface: S: sans-serif, B: bold, T: script/blackboard, I: italic, R: Roman
    // Language: E: English, D: German, G: Greek, V: Greek variants, H: Hebrew, U: Russian
    // Indicators: C: capital, N: number, P: punctuation, M: multipurpose
    // Others:
    //      W -- whitespace that should be kept (e.g, in a numeral)
    //      𝑁 -- hack for special case of a lone decimal pt -- not considered a number but follows rules mostly 
    // SRE doesn't have H: Hebrew or U: Russian, so not encoded (yet)
    // Note: some "positive" patterns find cases to keep the char and transform them to the lower case version
    static NEMETH_INDICATOR_REPLACEMENTS: phf::Map<&str, &str> = phf_map! {
        "S" => "⠠⠨",    // sans-serif
        "B" => "⠸",     // bold
        "𝔹" => "⠠⠸",     // blackboard
        "T" => "⠈",     // script
        "I" => "⠨",     // italic -- used for digits (not math letters)
        "R" => "",      // roman
        "E" => "⠰",     // English
        "D" => "⠸",     // German (Deutsche)
        "G" => "⠨",     // Greek
        "V" => "⠨⠈",    // Greek Variants
        "H" => "⠠⠠",    // Hebrew
        "U" => "⠈⠈",    // Russian
        "C" => "⠠",     // capital
        "P" => "⠸",     // punctuation
        "𝐏" => "⠸",     // hack for punctuation after a roman numeral -- never removed
        "L" => "",      // letter
        "A" => "",      // end of a word or abbreviation (no punctuation indicator after it)
        "l" => "",      // letter inside enclosed list
        "M" => "",      // multipurpose indicator
        "m" => "⠐",     // required multipurpose indicator
        "N" => "",      // potential number indicator before digit
        "n" => "⠼",     // required number indicator before digit
        "𝑁" => "",      // hack for special case of a lone decimal pt -- not considered a number but follows rules mostly
        "W" => "⠀",     // whitespace
        "w" => "⠀",     // whitespace from comparison operator
        "," => "⠠⠀",    // comma
        "b" => "⠐",     // baseline
        "𝑏" => "⣐",     // highlight baseline (it's a hack)
        "↑" => "⠘",     // superscript
        "↓" => "⠰",     // subscript
    };

    // 7.3.5: the parts of an expression between the opening and closing boldface indicators ("⠠⠄⠸⠀" and "⠀⠸⠠⠄") don't have
    //   their own indicators. The first and last cells aren't part of the pattern because they might be highlighted.
    static BOLD_EXPRESSION: Lazy<Regex> = lazy_regex!(r"⠄BW(?P<expression>.*?)WB⠠");

    // Add an English Letter indicator. This involves finding "single letters".
    // The green book has a complicated set of cases, but the Nemeth UEB Rule book (May 2020), 4.10 has a much shorter explanation:
    //   punctuation or whitespace on the left and right ignoring open/close chars
    //   https://nfb.org/sites/www.nfb.org/files/files-pdf/braille-certification/lesson-4--provisional-5-9-20.pdf
    static ADD_ENGLISH_LETTER_INDICATOR: Lazy<Regex> = lazy_regex!(r"(?P<start>^|W|P.[\u2800-\u28FF]?|,)(?P<open>[\u2800-\u28FF]?⠷)?(?P<letter>C?L.)(?P<close>[\u2800-\u28FF]?⠾)?(?P<end>W|P|,|$)");
        
    // The ellipsis and the long dash are spaced (8.8), but not from a braille indicator next to them.
    // After the ellipsis or long dash, no space before: a closing fraction indicator ⠼, the "/" ⠸⠌, an opening
    //   cancellation indicator ⠪, or the termination indicator ⠻ (Nemeth 2022 Example 8-66).
    //   Note: the fraction line ⠌ is not listed due to example 42(4), which shows a space before the "/".
    // Before the ellipsis or long dash, no space after: an opening fraction indicator ⠹, the termination indicator ⠻, or a letter.
    static REMOVE_SPACE_AFTER_ELLIPSIS_BEFORE_INDICATOR: Lazy<Regex> =
        lazy_regex!(r"(⠄⠄⠄|⠤⠤⠤⠤)[Ww]+([⠼⠸⠪⠻])");
    static REMOVE_SPACE_BEFORE_ELLIPSIS_AFTER_INDICATOR: Lazy<Regex> =
        lazy_regex!(r"([⠹⠻Ll])[Ww]+(⠄⠄⠄|⠤⠤⠤⠤)");
    // A level indicator (baseline or script) before an ellipsis or long dash goes after the space (8.8.1), next to the
    //   ellipsis (8.8.2b): the indicator marks the level of the symbols that follow it (14.3, 14.9.5; Examples 14-114, 14-115).
    //   Moving it after the space also keeps it from being removed as a level indicator before a space.
    static MOVE_LEVEL_IND_AFTER_SPACE_BEFORE_ELLIPSIS: Lazy<Regex> =
        lazy_regex!(r"((?:[↑↓]+[b𝑏]?|[b𝑏]))([Ww]+)(⠄⠄⠄|⠤⠤⠤⠤)");

    // Hack to convert non-numeric '.' to numeric '.'
    // The problem is that the numbers are hidden inside of mover -- this might be more general than rule 99_2.
    static DOTS_99_A_2: Lazy<Regex> = lazy_regex!(r"𝑁⠨mN");

    // Punctuation is one or two chars. There are (currently) only 3 2-char punct chars (—‘’) -- we explicitly list them below
    static REMOVE_SPACE_BEFORE_PUNCTUATION_151: Lazy<Regex> =
        lazy_regex!(r"w(P.[⠤⠦⠠]?|[\u2800-\u28FF]?⠾)");
    // The period of an abbreviation ('A' marks its end) isn't punctuation for this rule: a comparison sign after it
    //   is spaced (Example 10-44: "3 ft. = 1 yd.")
    static REMOVE_SPACE_AFTER_PUNCTUATION_151: Lazy<Regex> =
        lazy_regex!(r"(?P<abbr>A?)(?P<punct>P.[⠤⠦⠠]?|[\u2800-\u28FF]?⠷)w");

    // Multipurpose indicator insertion
    // 149 -- consecutive comparison operators have no space -- instead a multipurpose indicator is used (doesn't require a regex)

    // 177.2 -- add after a letter and before a digit (or decimal pt) -- digits will start with N
    static MULTI_177_2: Lazy<Regex> = lazy_regex!(r"([Ll].A?)[N𝑁]");

    // keep between numeric subscript and digit ('M' added by subscript rule)
    static MULTI_177_3: Lazy<Regex> = lazy_regex!(r"([N𝑁].)M([N𝑁].)");

    // Add after decimal pt for non-digits except for comma and punctuation
    // Note: since "." can be in the middle of a number, there is not necessarily a "N"
    // Although not mentioned in 177_5, don't add an 'M' before an 'm'
    static MULTI_177_5: Lazy<Regex> =
        lazy_regex!(r"([N𝑁]⠨)([^⠂⠆⠒⠲⠢⠖⠶⠦⠔N𝑁,Pm])");

    // Rule II.9: the numeric indicator is needed (N -> n) after any of these (the 'pre' that is kept).
    //   Each branch is one case of the rule. They can be one regex because no 'pre' contains an 'N' or 'n':
    //   changing one 'N' can't make or break another match, so one pass gives the same result as one pass per case.
    // Punctuation (9b): only the punctuation chars that don't add a space after them get here (spaces are 9a).
    //   Punctuation is one cell or one of the 2-cell ones (— ‘ ’), so a level indicator after it isn't part of it:
    //   a superscript after an abbreviation's period has no numeric indicator (Example 10-51).
    // A hyphen (9f) might encode as either "P⠤" or "⠤" depending on the tag used (caution about rule 11d).
    static NUM_IND_9: Lazy<Regex> = lazy_regex!(r"(?x)
        (?P<pre>
            (?:^|[,Ww])(?:B?⠤)?         # 9a: start of line or after a space, with an optional (maybe bold) minus
          | (?:⠠⠷|⠠⠳|⠠⠈⠷)⠤?             # 9c: the left enlarged grouping symbol of a matrix/determinant, optional minus (3.3.3)
          | ⠈⠠⠎ | ⠈⠠⠏ | ⠨⠼ | ⠈⠼         # 9d: section mark (§), paragraph mark (¶), number sign, asterisk
          | [SB𝔹TIR]+?                  # 9e: a typeface change
          | ⠸⠫                          # 9e: an interior shape modifier
          | (?:A|P.)P?⠤                 # 9f: a hyphen after a word, abbreviation, or punctuation
          | P(?:⠤⠤|⠠[⠦⠴]|.)⠤?           # 9b: punctuation, optional minus
        )N");

    // Enclosed list exception
    // Normally we don't add numeric indicators in enclosed lists (done in get_braille_nemeth_chars).
    // The green book says "at the start" of an item, don't add the numeric indicator.
    // The NFB list exceptions after function abbreviations and angles, but what this really means is "after a space"
    static NUM_IND_ENCLOSED_LIST: Lazy<Regex> = lazy_regex!(r"w([⠂⠆⠒⠲⠢⠖⠶⠦⠔⠴])");

    // Punctuation chars (Rule 38.6 says don't use before ",", "hyphen", "-", "…")
    // Never use punctuation indicator before these (38-6)
    //      "…": "⠀⠄⠄⠄"
    //      "-": "⠸⠤" (hyphen and dash)
    //      ",": "⠠⠀"     -- spacing already added
    // 8.3.3: no punctuation indicator on a hyphen or a dash. They are punctuation, so they are marked 'P' until the
    //   numeric indicator after them is added (3.3.2, 3.3.8; 8-37 "6.5–7.5", 3-44 "4.5 mL-5.3 mL").
    // No punctuation indicator after a hyphen either: what follows it doesn't follow a numeral or math
    //   (3-45 "\"3.5\"-\"4.5\""). A hyphen is "P⠤" and a dash "P⠤⠤" (a minus is "⠤"); the dash is tried first.
    static REMOVE_PUNCT_IND_AROUND_DASH: Lazy<Regex> = lazy_regex!(r"P(⠤⠤|⠤P|⠤)");

    // Rule 10.6.1: a space on each side of an abbreviation. One with a number before it already has the space before it ('W'),
    //   and 'A' marks its end. Add the space before +, −, or a multiplication dot after it. The abbreviation's period, scripts,
    //   and closing cancellation indicator come before the space (Examples 10-46, 10-48, and 10-51).
    //   Rule 10.6.2: no space before a multiplication dot that has an abbreviation with no value after it (`kg⋅m`).
    //   A "-" followed by letters is a hyphen joining two parts of an abbreviation, not a minus (10-11 "ft.-lbs.", 10-56 "watt-hour").
    static ABBREVIATION_SPACE_10_6: Lazy<Regex> =
        lazy_regex!(r"(W⠪?E?(?:C?L.)+A(?:P⠲)?(?:[↑↓][^Wwb]*b)?⠻?)(B?(?:⠬|⠤[^CLE]|⠡[^CLE]))");

    // Before 79b (punctuation)
    static REMOVE_LEVEL_IND_BEFORE_SPACE_COMMA_PUNCT: Lazy<Regex> = lazy_regex!(r"(?:[↑↓]+[b𝑏]?|[b𝑏])([Ww,P]|$)");

    // Most commas have a space after them, but not when followed by a close quote (others?)
    static NO_SPACE_AFTER_COMMA: Lazy<Regex> = lazy_regex!(r",P⠴"); // captures both single and double close quote
    static REMOVE_LEVEL_IND_BEFORE_BASELINE: Lazy<Regex> = lazy_regex!(r"(?:[↑↓mb𝑏]+)([b𝑏])");

    // Except for the four chars above, the unicode rules always include a punctuation indicator.
    // The cases to remove them (that seem relevant to MathML) are:
    //   Beginning of line or after a space (V 38.1)
    //   After a word or abbreviation (38.4) -- 'A' marks the end of one (added by the rules)
    //   2nd or subsequent punctuation (includes, "-", etc) (38.7)
    static REMOVE_AFTER_PUNCT_IND: Lazy<Regex> = lazy_regex!(r"(^|[Ww]|A)P(.)");
    // 8.3.2: only punctuation at the same level as a word or abbreviation goes without the punctuation indicator,
    //   so a return to the baseline ends the word's 'A' (8-14 "13 sub seven.")
    static WORD_END_BEFORE_LEVEL_CHANGE: Lazy<Regex> = lazy_regex!(r"A([b𝑏])");
    // 8.3.4: only the first mark in a sequence of punctuation marks has the punctuation indicator (8-38 "100%".)
    static REMOVE_PUNCT_IND_IN_SEQUENCE: Lazy<Regex> = lazy_regex!(r"(?P<first>P(?:⠠[⠦⠴]|⠤⠤|.))P");
    // 10.4, 8.3.2: words and abbreviations are punctuated in the literary mode, so a comma after one is the literary
    //   comma (8-30 "{Wed., Thurs., Fri.}", 8-35 "{pennies, nickels, half-dollars}")
    static LITERARY_COMMA_AFTER_WORD: Lazy<Regex> = lazy_regex!(r"(?P<word>A⠲?),");
    static REPLACE_INDICATORS: Lazy<Regex> = lazy_regex!(r"([SB𝔹TIREDGVHUP𝐏CLlAMmb𝑏↑↓Nn𝑁Ww,])");
    static COLLAPSE_SPACES: Lazy<Regex> = lazy_regex!(r"⠀⠀+");

//   debug!("Before:  \"{}\"", raw_braille);
    let raw_braille = BOLD_EXPRESSION.replace_all(&raw_braille, |cap: &Captures| {
        return format!("⠄BW{}WB⠠", cap["expression"].replace('B', ""));
    });

    // replacements might overlap at boundaries (e.g., whitespace) -- need to repeat
    let mut start = 0;
    let mut result = String::with_capacity(raw_braille.len()+ raw_braille.len()/4);  // likely upper bound
    while let Some(matched) = ADD_ENGLISH_LETTER_INDICATOR.find_at(&raw_braille, start) {
        result.push_str(&raw_braille[start..matched.start()]);
        let replacement = ADD_ENGLISH_LETTER_INDICATOR.replace(&raw_braille[matched.start()..matched.end()], |cap: &Captures| {
            let part = |name: &str| cap.name(name).map_or("", |matched| matched.as_str());
            let (open, close) = (part("open"), part("close"));
            // 6.4.8: no indicator for a letter in contact with both the left and right signs of grouping (Example 6-43 "[x]")
            let indicator = if !open.is_empty() && !close.is_empty() {""} else {"E"};
            return format!("{}{open}{indicator}{}{close}", &cap["start"], &cap["letter"]);
        });
        // debug!("matched='{}', start/end={}/{}; replacement: {}", &raw_braille[matched.start()..matched.end()], matched.start(), matched.end(), replacement);
        result.push_str(&replacement);
        // put $end back on because needed for next match (e.g., whitespace at end and then start of next match)
        // but it could also match because it was at the end, in which case "-1" is wrong -- tested after loop for that
        start = matched.end() - 1;
    }
    if !raw_braille.is_empty() && ( start < raw_braille.len()-1 || "WP,".contains(raw_braille.chars().nth_back(0).unwrap()) ) {       // see comment about $end above
        result.push_str(&raw_braille[start..]);
    }
//   debug!("ELIs:    \"{}\"", result);

    let result = NUM_IND_ENCLOSED_LIST.replace_all(&result, "wn${1}");
    let result = ABBREVIATION_SPACE_10_6.replace_all(&result, "${1}W${2}");

    // Remove blanks before and after braille indicators
    let result = REMOVE_SPACE_AFTER_ELLIPSIS_BEFORE_INDICATOR.replace_all(&result, "$1$2");
    let result = REMOVE_SPACE_BEFORE_ELLIPSIS_AFTER_INDICATOR.replace_all(&result, "$1$2");
    let result = MOVE_LEVEL_IND_AFTER_SPACE_BEFORE_ELLIPSIS.replace_all(&result, "$2$1$3");

    let result = REMOVE_SPACE_BEFORE_PUNCTUATION_151.replace_all(&result, "$1");
    let result = REMOVE_SPACE_AFTER_PUNCTUATION_151.replace_all(&result, |cap: &Captures| {
        if !cap["abbr"].is_empty() && cap["punct"].starts_with('P') {
            return cap[0].to_string();
        }
        return format!("{}{}", &cap["abbr"], &cap["punct"]);
    });
//   debug!("spaces:  \"{}\"", result);

    let result = DOTS_99_A_2.replace_all(&result, "N⠨mN");

    // Multipurpose indicator
    let result = result.replace("ww", "m"); // 149
    let result = MULTI_177_2.replace_all(&result, "${1}m${2}");
    let result = MULTI_177_3.replace_all(&result, "${1}m$2");
    let result = MULTI_177_5.replace_all(&result, "${1}m$2");
//   debug!("MULTI:   \"{}\"", result);

    let result = NUM_IND_9.replace_all(&result, "${pre}n");
//   debug!("IND_9:   \"{}\"", result);

    let result = REMOVE_PUNCT_IND_AROUND_DASH.replace_all(&result, |cap: &Captures| {
        return if &cap[1] == "⠤P" {"⠤".to_string()} else {cap[1].to_string()};
    });
//   debug!("A PUNCT: \"{}\"", &result);

    // strip level indicators
    // check first to remove level indicators before baseline, then potentially remove the baseline
    let result = WORD_END_BEFORE_LEVEL_CHANGE.replace_all(&result, "$1");
    let mut result = REMOVE_LEVEL_IND_BEFORE_BASELINE.replace_all(&result, "$1");
//   debug!("Punct  : \"{}\"", &result);
    // checks for punctuation char, so needs to before punctuation is stripped.
    // if '𝑏' is removed, then the highlight needs to be shifted to the left in some cases
    let result = remove_baseline_before_space_or_punctuation(&mut result);
//   debug!("Removed: \"{}\"", &result);

    let result = NO_SPACE_AFTER_COMMA.replace_all(&result, "⠠P⠴");

    let result = REMOVE_PUNCT_IND_IN_SEQUENCE.replace_all(&result, "$first");
    let result = REMOVE_AFTER_PUNCT_IND.replace_all(&result, "$1$2");
    let result = LITERARY_COMMA_AFTER_WORD.replace_all(&result, "${word}⠂W");
//   debug!("Punct38: \"{}\"", &result);

    let result = REPLACE_INDICATORS.replace_all(&result, |cap: &Captures| {
        match NEMETH_INDICATOR_REPLACEMENTS.get(&cap[0]) {
            None => {error!("REPLACE_INDICATORS and NEMETH_INDICATOR_REPLACEMENTS are not in sync"); ""},
            Some(&ch) => ch,
        }
    });

    // Remove unicode blanks at start and end -- do this after the substitutions because ',' introduces spaces
    let result = result.trim_start_matches('⠀').trim_end_matches('⠀');
    let result = COLLAPSE_SPACES.replace_all(result, "⠀");
   
    return result.to_string();

    fn remove_baseline_before_space_or_punctuation<'a>(braille: &'a mut Cow<'a, str>) -> Cow<'a, str> {
        // If the baseline highlight is at the end of the string and it is going to be deleted by the regex,
        //   then we need to shift the highlight to the left if what is to it's left is not whitespace (which should never be a highlight end)
        // This only happens when BrailleNavHighlight == "EndPoints".
        let highlight_style = PreferenceManager::get().borrow().pref_to_string("BrailleNavHighlight");
        if highlight_style == "EndPoints" &&
            let Some(last_highlighted) = braille.rfind(|ch| is_highlighted(ch) || ch == '𝑏') &&
            braille[last_highlighted..].starts_with('𝑏') {
                    let i_after_baseline = last_highlighted + '𝑏'.len_utf8();
                    if i_after_baseline == braille.len() || braille[i_after_baseline..].starts_with(['W', 'w', ',', 'P']) {
                        // shift the highlight to the left after doing just the replacement (if any) that the regex below does
                        // the shift runs until a non blank braille char is found
                        let mut bytes_deleted = 0;
                        let mut char_to_highlight = "".to_string();   // illegal value
                        for ch in braille[..last_highlighted].chars().rev() {
                            bytes_deleted += ch.len_utf8();
                            if (0x2801..0x28FF).contains(&(ch as u32)) {
                                char_to_highlight = highlight(ch).to_string();
                                break;
                            }
                        }
                        braille.to_mut().replace_range(last_highlighted-bytes_deleted..last_highlighted+'𝑏'.len_utf8(),
                                                        &char_to_highlight);
                    }
                }
        return REMOVE_LEVEL_IND_BEFORE_SPACE_COMMA_PUNCT.replace_all(braille, "$1");

    }
}

// Typeface: S: sans-serif, B: bold, T: script/blackboard, I: italic, R: Roman
// Language: E: English, D: German, G: Greek, V: Greek variants, H: Hebrew, U: Russian
// Indicators: C: capital, N: number, P: punctuation, M: multipurpose
// Others:
//      W -- whitespace that should be kept (e.g, in a numeral)
//      𝑁 -- hack for special case of a lone decimal pt -- not considered a number but follows rules mostly 
// Note: some "positive" patterns find cases to keep the char and transform them to the lower case version
static UEB_INDICATOR_REPLACEMENTS: phf::Map<&str, &str> = phf_map! {
    "S" => "XXX",    // sans-serif -- from prefs
    "B" => "⠘",     // bold
    "𝔹" => "XXX",     // blackboard -- from prefs
    "T" => "⠈",     // script
    "I" => "⠨",     // italic -- used for digits (not math letters)
    "R" => "",      // roman
    // "E" => "⠰",     // English
    "1" => "⠰",      // Grade 1 symbol
    "𝟙" => "⠰⠰",     // Grade 1 word
    "L" => "",       // Letter left in to assist in locating letters
    "A" => "",       // Letter accent indicator -- should be followed by accent cells and then "L" for char
    "D" => "XXX",    // German (Deutsche) -- from prefs
    "G" => "⠨",      // Greek
    "V" => "⠨⠈",     // Greek Variants
    // "H" => "⠠⠠",  // Hebrew
    // "U" => "⠈⠈",  // Russian
    "C" => "⠠",      // capital
    "𝐶" => "⠠",      // capital that never should get word indicator (from chemical element)
    "N" => "⠼",     // number indicator
    "t" => "⠱",     // shape terminator
    "W" => "⠀",     // whitespace
    "𝐖"=> "⠀",     // whitespace (hard break -- basically, it separates exprs)
    "s" => "⠆",     // typeface single char indicator
    "w" => "⠂",     // typeface word indicator
    "e" => "⠄",     // typeface & capital terminator 
    "o" => "",       // flag that what follows is an open indicator (used for standing alone rule)
    "c" => "",       // flag that what follows is an close indicator (used for standing alone rule)
    "b" => "",       // flag that what follows is an open or close indicator (used for standing alone rule)
    "k" => "",       // contraction break between separate letters (see remove_unneeded_mode_changes_contracting)
    "," => "⠂",     // comma
    "." => "⠲",     // period
    "-" => "-",     // hyphen
    "—" => "⠠⠤",   // normal dash (2014) -- assume all normal dashes are unified here [RUEB appendix 3]
    "―" => "⠐⠠⠤",  // long dash (2015) -- assume all long dashes are unified here [RUEB appendix 3]
    "#" => "",      // signals end of script
    // '(', '{', '[', '"', '\'', '“', '‘', '«',    // opening chars
    // ')', '}', ']', '\"', '\'', '”', '’', '»',           // closing chars
    // ',', ';', ':', '.', '…', '!', '?'                    // punctuation           

};

// static LETTERS: phf::Set<char> = phf_set! {
//     '⠁', '⠃', '⠉', '⠙', '⠑', '⠋', '⠛', '⠓', '⠊', '⠚', '⠅', '⠇', '⠍', 
//     '⠝', '⠕', '⠏', '⠟', '⠗', '⠎', '⠞', '⠥', '⠧', '⠺', '⠭', '⠽', '⠵',
// };

fn is_letter_number(ch: char) -> bool {
    matches!(ch, '⠁' | '⠃' | '⠉' | '⠙' | '⠑' | '⠋' | '⠛' | '⠓' | '⠊' | '⠚')
}

fn is_braille_char(ch: char) -> bool {
    ('\u{2800}'..='\u{28ff}').contains(&ch)
}

/// After an 'A' accent indicator, skip accent braille cells and return the index of the following 'L'.
/// Returns None if the accented-letter pattern is malformed.
fn index_after_accent_to_l(chars: &[char], after_a: usize) -> Option<usize> {
    let mut j = after_a;
    while j < chars.len() && is_braille_char(chars[j]) {
        j += 1;
    }
    if j < chars.len() && chars[j] == 'L' {
        Some(j)
    } else {
        None
    }
}

static SHORT_FORMS: phf::Set<&str> = phf_set! {
    "L⠁L⠃", "L⠁L⠃L⠧", "L⠁L⠉", "L⠁L⠉L⠗", "L⠁L⠋",
    "L⠁L⠋L⠝", "L⠁L⠋L⠺", "L⠁L⠛", "L⠁L⠛L⠌", "L⠁L⠇",
     "L⠁L⠇L⠍", "L⠁L⠇L⠗", "L⠁L⠇L⠞", "L⠁L⠇L⠹", "L⠁L⠇L⠺",
     "L⠃L⠇", "L⠃L⠗L⠇", "L⠉L⠙", "L⠙L⠉L⠇", "L⠙L⠉L⠇L⠛",
     "L⠙L⠉L⠧", "L⠙L⠉L⠧L⠛", "L⠑L⠊", "L⠋L⠗", "L⠋L⠌", "L⠛L⠙",
     "L⠛L⠗L⠞", "L⠓L⠍", "L⠓L⠍L⠋", "L⠓L⠻L⠋", "L⠊L⠍L⠍", "L⠇L⠇", "L⠇L⠗",
     "L⠍L⠽L⠋", "L⠍L⠡", "L⠍L⠌", "L⠝L⠑L⠉", "L⠝L⠑L⠊", "L⠏L⠙",
     "L⠏L⠻L⠉L⠧", "L⠏L⠻L⠉L⠧L⠛", "L⠏L⠻L⠓", "L⠟L⠅", "L⠗L⠉L⠧",
     "L⠗L⠉L⠧L⠛", "L⠗L⠚L⠉", "L⠗L⠚L⠉L⠛", "L⠎L⠙", "L⠎L⠡", "L⠞L⠙",
     "L⠞L⠛L⠗", "L⠞L⠍", "L⠞L⠝", "L⠭L⠋", "L⠭L⠎", "L⠽L⠗", "L⠽L⠗L⠋",
     "L⠽L⠗L⠧L⠎", "L⠮L⠍L⠧L⠎", "L⠡L⠝", "L⠩L⠙", "L⠹L⠽L⠋", "L⠳L⠗L⠧L⠎",
     "L⠺L⠙", "L⠆L⠉", "L⠆L⠋", "L⠆L⠓", "L⠆L⠇", "L⠆L⠝", "L⠆L⠎", "L⠆L⠞",
     "L⠆L⠽", "L⠒L⠉L⠧", "L⠒L⠉L⠧L⠛", "L⠐L⠕L⠋"
};

fn is_letter_prefix(ch: char) -> bool {
    matches!(ch, 'B' | 'I' | '𝔹' | 'S' | 'T' | 'D' | 'C' | '𝐶' | '𝑐' | 'A')
}

// Trim braille spaces before and after braille indicators
// In order: fraction, /, cancellation, letter, baseline
// Note: fraction over is not listed due to example 42(4) which shows a space before the "/"
// static ref REMOVE_SPACE_BEFORE_BRAILLE_INDICATORS: Regex =
//     Regex::new(r"(⠄⠄⠄|⠤⠤⠤)W+([⠼⠸⠪])").unwrap();
static REPLACE_INDICATORS: Lazy<Regex> = lazy_regex!(r"([1𝟙SB𝔹TIREDGVHP𝐶𝑐CLAMNW𝐖swe,.-—―#ocbk])");
static COLLAPSE_SPACES: Lazy<Regex> = lazy_regex!(r"⠀⠀+");

/// Transcriber-defined typeforms pulled from prefs (their braille is configurable), used by the
/// UEB-family indicator replacement for blackboard `𝔹`, sans-serif `S`, fraktur `D`, Greek variant `V`.
struct UserTypeforms {
    double_struck: String,
    sans_serif: String,
    fraktur: String,
    greek_variant: String,
}

impl UserTypeforms {
    /// Read the four typeforms from prefs named `<prefix>_DoubleStruck`, `<prefix>_SansSerif`, etc.
    fn from_prefs(pref_manager: &Ref<PreferenceManager>, prefix: &str) -> UserTypeforms {
        return UserTypeforms {
            double_struck: pref_manager.pref_to_string(&format!("{prefix}_DoubleStruck")),
            sans_serif: pref_manager.pref_to_string(&format!("{prefix}_SansSerif")),
            fraktur: pref_manager.pref_to_string(&format!("{prefix}_Fraktur")),
            greek_variant: pref_manager.pref_to_string(&format!("{prefix}_GreekVariant")),
        };
    }
}

/// Replace the symbolic indicator chars (matched by `regex`) with their braille cells using `map`,
/// pulling the transcriber-defined typeforms from `typeforms`. Shared by the UEB-family codes
/// (UEB, Vietnam, Finnish, Swedish). `map_name` is only used in the "out of sync" error message.
fn apply_indicator_replacements(
    raw_braille: &str,
    regex: &Regex,
    map: &phf::Map<&'static str, &'static str>,
    map_name: &str,
    typeforms: &UserTypeforms,
) -> String {
    return regex.replace_all(raw_braille, |cap: &Captures| {
        let matched_char = &cap[0];
        match matched_char {
            "𝔹" => typeforms.double_struck.as_str(),
            "S" => typeforms.sans_serif.as_str(),
            "D" => typeforms.fraktur.as_str(),
            "V" => typeforms.greek_variant.as_str(),
            _ => match map.get(matched_char) {
                None => {error!("REPLACE_INDICATORS and {map_name} are not in sync: missing '{matched_char}'"); ""},
                Some(&ch) => ch,
            },
        }
    }).to_string();
}

fn is_short_form(chars: &[char]) -> bool {
    let chars_as_string = chars.iter().map(|ch| ch.to_string()).collect::<String>();
    return SHORT_FORMS.contains(&chars_as_string);
}

fn ueb_cleanup(pref_manager: Ref<PreferenceManager>, raw_braille: String) -> String {
    // debug!("ueb_cleanup: start={}", raw_braille);
    let result = typeface_to_word_mode(&raw_braille);
    let result = capitals_to_word_mode(&result);

    let use_only_grade1 = pref_manager.pref_to_string("UEB_START_MODE").as_str() == "Grade1";
    
    // 𝐖 is a unit hard-break. For GTM 1.7 it is still a symbols-sequence boundary (same as W),
    // so G1 passage decisions (1.7.3(b) / 1.7.5(c)) see the whole expression.
    let result = pick_start_mode(&result, use_only_grade1);

    // The capitals terminator is "⠠⠄" (RUEB 8.6). The terminator of a typeform has the typeform before the 'e' (e.g., 'Be').
    // This is done last because the code above expects a letter after a 'C'.
    static CAPITALS_TERMINATOR: Lazy<Regex> = lazy_regex!("([⠀-⣿])e");
    let result = CAPITALS_TERMINATOR.replace_all(&result, "${1}Ce");

    let result = result.replace("tW", "W");

    // these typeforms need to get pulled from user-prefs as they are transcriber-defined
    let typeforms = UserTypeforms::from_prefs(&pref_manager, "UEB");
    let result = apply_indicator_replacements(&result, &REPLACE_INDICATORS, &UEB_INDICATOR_REPLACEMENTS,
        "UEB_INDICATOR_REPLACEMENTS", &typeforms);

    // Remove unicode blanks at start and end -- do this after the substitutions because ',' introduces spaces
    // let result = result.trim_start_matches('⠀').trim_end_matches('⠀');
    let result = COLLAPSE_SPACES.replace_all(&result, "⠀");
   
    return result.to_string();

    fn pick_start_mode(raw_braille: &str, use_only_grade1: bool) -> String {
        // Decide grade 1 indicator placement per ICEB GTM 1.7 (2025).
        // BANA's 2026 guidance adopts the same GTM §1.7 rules:
        //   https://www.brailleauthority.org/sites/default/files/2026-07/Guidance%20on%20Transcribing%20Math%20and%20Science%20in%20UEB%202026.pdf
        // GTM 1.7.3 decides indicators per *symbols-sequence* (RUEB 2.1 -- text separated by spaces):
        //   (a) allow one grade 1 symbol per symbols-sequence, or a grade 1 word indicator if a sequence needs more than one;
        //   (b) use a grade 1 passage only if three or more symbols-sequences each need a grade 1 symbol or word indicator.
        // Grade 1 symbol indicators forced by 'a-j' following a digit are not counted (GTM 1.7.3 note).
        // debug!("before determining mode:  '{}'", raw_braille);

        // Capital passage (RUEB §8.5): like word mode's extra 'C' (CC…), passage uses CCC…Ce.
        // Count G1 on the original (with capital markers) so standing-alone letters still force
        // passage when needed (BANA Ex 5-15), but apply mode changes after stripping C/𝐶: inside
        // the passage the letters have no capital indicator, so a-j after a digit needs grade 1.
        // The passage holds only capitals, whose letters are read separately (chemical elements
        // in "CH", points in "ST"), so they are not contracted (GTM 16.2; RUEB 10.12.1).
        let had_unit_break = raw_braille.contains('𝐖');
        let raw_braille = raw_braille.replace('𝐖', "W");
        let use_cap_passage = is_cap_passage_mode_good(&raw_braille);
        let stripped_caps = remove_ligature_capital_indicator(&raw_braille.replace(['C', '𝐶'], ""));
        let apply_to = if use_cap_passage { stripped_caps.as_str() } else { raw_braille.as_str() };
        let contract = !use_cap_passage;
        let result = if use_only_grade1 {
            remove_unneeded_mode_changes_contracting(apply_to, UEB_Mode::Grade1, UEB_Duration::Passage, contract)
        } else {
            gtm_1_7_mode(&raw_braille, apply_to, had_unit_break, contract)
        };
        if use_cap_passage {
            return convert_to_cap_passage_mode(&result);
        }
        return result;

        /// Return true if capital passage mode should be used (RUEB §8.5 / BANA Ex 5-15).
        /// Requires no lowercase letters, and either ≥5 capital indicators (chem / dense caps)
        /// or ≥3 letter-bearing symbols-sequences that are fully capitalized.
        /// Grade 1 / numeric / other non-letter markers are transparent (do not abort the scan).
        fn is_cap_passage_mode_good(braille: &str) -> bool {
            let mut n_caps = 0;
            let mut n_letter_seqs = 0;
            let mut seq_has_letter = false;
            let mut is_cap_mode = false;
            let mut cap_mode = UEB_Duration::Symbol;    // real value set when is_cap_mode is set to true
            let mut chars = braille.chars();

            // look CL or CCL for caps (CC runs until we get whitespace)
            // if we find an L not in caps mode, we return false
            // Note: caps can be C𝐶, whitespace can be W𝐖
            while let Some(ch) = chars.next() {
                if ch == 'L' {
                    if !is_cap_mode {
                        return false;
                    }
                    seq_has_letter = true;
                    chars.next();       // skip letter
                    if cap_mode == UEB_Duration::Symbol {
                        is_cap_mode = false;
                    }
                } else if ch == 'C' || ch == '𝐶' {
                    if is_cap_mode {
                        if cap_mode == UEB_Duration::Symbol {
                            cap_mode = UEB_Duration::Word;
                        }
                    } else {
                        is_cap_mode = true;
                        cap_mode = UEB_Duration::Symbol;
                    }
                    n_caps += 1;
                } else if ch == 'W' || ch == '𝐖' {
                    if seq_has_letter {
                        n_letter_seqs += 1;
                        seq_has_letter = false;
                    }
                    is_cap_mode = false;
                }
                // else: '1', '𝟙', 'N', operators, typeforms, etc. — transparent
            }
            if seq_has_letter {
                n_letter_seqs += 1;
            }
            return n_caps >= 5 || n_letter_seqs >= 3;
        }

        /// After G1 placement: strip any leftover capital markers and wrap with intermediate
        /// `CCC`…`Ce` (same map as word mode: C→⠠, e→⠄ → ⠠⠠⠠…⠠⠄). Applied after
        /// remove_unneeded_mode_changes so parsers never treat passage opener as CL letters.
        /// If G1 passage is present (⠰⠰⠰…⠰⠄), capital passage goes inside (BANA Ex 5-15).
        fn convert_to_cap_passage_mode(braille: &str) -> String {
            let body = braille.replace(['C', '𝐶'], "");
            const G1_START: &str = "⠰⠰⠰";
            const G1_END: &str = "⠰⠄";
            if let Some(rest) = body.strip_prefix(G1_START)
                && let Some(mid) = rest.strip_suffix(G1_END) {
                    return format!("{G1_START}CCC{mid}Ce{G1_END}");
                }
            return format!("CCC{body}Ce");
        }

        /// Return true if the sequence of chars forces a '1' at the `i`th position
        /// Note: `chars[i]` should be '1'
        fn is_forced_grade1(chars: &[char], i: usize) -> bool {
            // A '1' is forced if 'a-j' follows a digit
            assert_eq!(chars[i], '1', "'is_forced_grade1' didn't start with '1'");
            // check that a-j follows the '1' -- we have '1Lx' where 'x' is the letter to check
            if i+2 < chars.len() && is_letter_number(unhighlight(chars[i+2])) {
                // check for a number before the '1'
                // this will be 'N' followed by LETTER_NUMBERS or the number ".", ",", or " "
                for j in (0..i).rev() {
                    let ch = chars[j];
                    if !(is_letter_number(unhighlight(ch)) || ".,W𝐖".contains(ch)) {
                        return ch == 'N'
                    }
                }
            }
            return false;
        }

        /// Count the number of non-forced grade 1 indicators needed for a single symbols-sequence.
        /// (Forced indicators -- 'a-j' following a digit -- are excluded per the GTM 1.7.3 note.)
        fn grade1_count(raw_word: &str) -> usize {
            let grade2 = remove_unneeded_mode_changes(raw_word, UEB_Mode::Grade2, UEB_Duration::Symbol);
            let chars = grade2.chars().collect::<Vec<char>>();
            return chars.iter().enumerate()
                .filter(|&(i, &ch)| ch == '1' && !is_forced_grade1(&chars, i))
                .count();
        }

        /// True if this symbols-sequence contains a literary English word (4+ letters).
        /// GTM 1.7.5: short math names (sin, cos, lim, min, …) and single-letter variables
        /// are not treated as words.
        fn sequence_contains_word(raw_word: &str) -> bool {
            let chars: Vec<char> = raw_word.chars().collect();
            let mut run = 0usize;
            let mut i = 0usize;
            while i < chars.len() {
                let ch = chars[i];
                if ch == 'L' {
                    run += 1;
                    i += 1;
                    if i < chars.len() {
                        i += 1; // skip the braille cell after 'L'
                    }
                    if run >= 4 {
                        return true;
                    }
                } else if ch == 'A' {
                    run += 1;
                    i += 1;
                    if run >= 4 {
                        return true;
                    }
                } else if is_math_alphabet_typeform(ch) {
                    // Double-struck/script/fraktur/sans-serif letters are not part of an English word.
                    let end = math_typeform_item_end(&chars, i);
                    i = if end > i { end } else { i + 1 };
                    run = 0;
                } else if matches!(ch, 'C' | '𝐶' | 'G' | 'V' | 'B' | 'I' | 's' | 'w' | 'e') {
                    i += 1; // letter prefixes / literary typeform — do not break the run
                } else {
                    run = 0;
                    i += 1;
                }
            }
            false
        }

        /// G2 form of a general-fraction sequence when two symbol indicators keep words
        /// contracted (GTM 1.7.5(a)). `None` if more than two G1 symbols would remain.
        fn g2_two_symbol_form(raw_word: &str, contract: bool) -> Option<String> {
            // Only the GTM 1.7.5(a) case: a general fraction whose numerator/denominator
            // contain literary words. Superscripts, radicals, etc. keep 1.7.3 word indicators.
            if !(raw_word.contains('⠷') && raw_word.contains("⠨⠌")) {
                return None;
            }
            let g2 = remove_unneeded_mode_changes_contracting(raw_word, UEB_Mode::Grade2, UEB_Duration::Symbol, contract);
            let chars: Vec<char> = g2.chars().collect();
            let n_g1 = chars.iter().enumerate()
                .filter(|&(i, &ch)| ch == '1' && !is_forced_grade1(&chars, i))
                .count();
            if n_g1 <= 2 {
                Some(g2)
            } else {
                None
            }
        }

        /// True if there is a run of 4+ lowercase letters (a word, not a formula such as "HNCO")
        fn contains_lowercase_word(raw_word: &str) -> bool {
            let chars: Vec<char> = raw_word.chars().collect();
            let mut run = 0;
            for i in 0..chars.len() {
                if chars[i] == 'L' && !(i > 0 && (chars[i-1] == 'C' || chars[i-1] == '𝐶')) {
                    run += 1;
                    if run >= 4 {
                        return true;
                    }
                } else if !(i > 0 && chars[i-1] == 'L') {
                    run = 0;
                }
            }
            return false;
        }

        /// GTM 1.7.5(b): if a symbols-sequence starts with a word (4+ letters) that needs no grade 1
        /// indicator, return the sequence with the word in grade 2 followed by a grade 1 word
        /// indicator and the rest of the sequence. `None` if the sequence doesn't start that way.
        fn leading_word_split(count_word: &str, apply_word: &str, contract: bool) -> Option<String> {
            let count_chars: Vec<char> = count_word.chars().collect();
            let apply_chars: Vec<char> = apply_word.chars().collect();
            let count_end = leading_word_end(&count_chars)?;
            let apply_end = leading_word_end(&apply_chars)?;
            let count_word_part: String = count_chars[..count_end].iter().collect();
            if grade1_count(&count_word_part) != 0 {
                return None;
            }
            let word: String = apply_chars[..apply_end].iter().collect();
            let rest: String = apply_chars[apply_end..].iter().collect();
            return Some(remove_unneeded_mode_changes_contracting(&word, UEB_Mode::Grade2, UEB_Duration::Symbol, contract) +
                        "⠰⠰" + &remove_unneeded_mode_changes_contracting(&rest, UEB_Mode::Grade1, UEB_Duration::Word, contract));

            fn leading_word_end(chars: &[char]) -> Option<usize> {
                let mut n_letters = 0;
                let mut i = 0;
                while i < chars.len() {
                    match chars[i] {
                        'C' | '𝐶' => i += 1,
                        'L' if i + 1 < chars.len() => { n_letters += 1; i += 2; },
                        _ => break,
                    }
                }
                return if n_letters >= 4 && i < chars.len() { Some(i) } else { None };
            }
        }

        /// ICEB GTM 1.7 grade 1 indicator placement (per symbols-sequence).
        /// GTM 1.7.3: one grade 1 symbol per sequence, or a word indicator if more than one.
        /// GTM 1.7.5(a): for a sequence containing word(s), allow two grade 1 symbol
        /// indicators when that keeps the words in their usual contracted form
        /// (e.g. ⠷…⠾ around work/distance). More than two still uses a word indicator.
        /// `count_src` decides passage vs word vs symbol; changes are applied to `apply_to`
        /// (may differ when capital markers were stripped for capital-passage mode).
        fn gtm_1_7_mode(count_src: &str, apply_to: &str, had_unit_break: bool, contract: bool) -> String {
            let count_words: Vec<&str> = count_src.split('W').collect();
            let apply_words: Vec<&str> = apply_to.split('W').collect();
            assert_eq!(count_words.len(), apply_words.len(),
                "gtm_1_7_mode: count_src and apply_to must have the same number of symbols-sequences");

            // Count how many symbols-sequences (whitespace-separated) need a non-forced grade 1 indicator.
            let n_seq_needing = count_words.iter().filter(|raw_word| grade1_count(raw_word) >= 1).count();

            // GTM 1.7.3(b) / 1.7.5(c): use a grade 1 passage if three or more sequences
            // each need grade 1. 1.7.5(c) starts the passage at the first such sequence so
            // preceding words (e.g. "speed", "reliability") stay contracted. That delayed start is
            // used when spaced units (𝐖) joined the expression or a lowercase word comes first;
            // otherwise a passage wraps the whole expression (chem, roots, labelled equations).
            if n_seq_needing >= 3 {
                let first = count_words.iter().position(|w| grade1_count(w) >= 1)
                    .expect("n_seq_needing >= 3 implies a sequence that needs grade 1");
                // GTM 1.7.5(c): also delay the start when a word precedes the first sequence
                // that needs grade 1, so that word stays contracted.
                let delay_start = first > 0 &&
                    (had_unit_break || count_words[..first].iter().any(|w| contains_lowercase_word(w)));
                if delay_start {
                    let prefix: Vec<String> = apply_words[..first].iter()
                        .map(|w| remove_unneeded_mode_changes_contracting(w, UEB_Mode::Grade2, UEB_Duration::Symbol, contract))
                        .collect();
                    let rest = apply_words[first..].join("W");
                    let passage = remove_unneeded_mode_changes_contracting(&rest, UEB_Mode::Grade1, UEB_Duration::Passage, contract);
                    let mut out = prefix.join("W");
                    if !out.is_empty() {
                        out.push('W');
                    }
                    out.push_str("⠰⠰⠰");
                    out.push_str(&passage);
                    out.push_str("⠰⠄");
                    return out;
                }
                let grade1_passage = remove_unneeded_mode_changes_contracting(apply_to, UEB_Mode::Grade1, UEB_Duration::Passage, contract);
                return "⠰⠰⠰".to_string() + &grade1_passage + "⠰⠄";
            }

            // GTM 1.7.3(a): per sequence, allow one grade 1 symbol indicator, or a grade 1 word
            // indicator if the sequence needs more than one.
            let words = count_words.iter().zip(apply_words.iter())
                .map(|(&count_word, &apply_word)| {
                    let n_g1 = grade1_count(count_word);
                    if n_g1 >= 2 {
                        // GTM 1.7.5(a): two symbol indicators if that preserves contractions
                        if sequence_contains_word(count_word)
                            && let Some(g2) = g2_two_symbol_form(apply_word, contract) {
                                g2
                            } else if let Some(split) = leading_word_split(count_word, apply_word, contract) {
                                // GTM 1.7.5(b): the word indicator goes just before the first symbol
                                // that could be misread, so a leading word stays contracted.
                                split
                            } else {
                                "⠰⠰".to_string() + &remove_unneeded_mode_changes_contracting(apply_word, UEB_Mode::Grade1, UEB_Duration::Word, contract)
                            }
                    } else {
                        // 0 or 1 grade 1 indicators: the grade 2 form leaves a single symbol indicator inline
                        remove_unneeded_mode_changes_contracting(apply_word, UEB_Mode::Grade2, UEB_Duration::Symbol, contract)
                    }
                })
                .collect::<Vec<String>>();
            return words.join("W");
        }
    }
}

fn typeface_to_word_mode(braille: &str) -> String {
    static HAS_TYPEFACE: Lazy<Regex> = lazy_regex!("[BI𝔹STD]");
    // debug!("before typeface fix:  '{}'", braille);

    let mut result = "".to_string();
    let chars = braille.chars().collect::<Vec<char>>();
    let mut word_mode = Vec::with_capacity(5);
    let mut word_mode_end = Vec::with_capacity(5);
    let mut i = 0;
    while i < chars.len() {
        let ch = chars[i];
        if HAS_TYPEFACE.is_match(ch.to_string().as_str()) {
            let i_next_char_target = find_next_char(&chars[i+1..], ch);
            if word_mode.contains(&ch) {
                if i_next_char_target.is_none() {
                    word_mode.retain(|&item| item!=ch);  // drop the char since word mode is done
                    word_mode_end.push(ch);   // add the char to signal to add end sequence
                }
            } else {
                result.push(ch);
                if i_next_char_target.is_some() {
                    result.push('w');     // typeface word indicator
                    word_mode.push(ch);      // starting word mode for this char
                } else {
                    result.push('s');     // typeface single char indicator
                }
            }
            i += 1; // eat "B", etc
        } else if ch == 'L' || ch == 'N' {
            result.push(chars[i]);
            result.push(chars[i+1]);
            if !word_mode_end.is_empty() && i+2 < chars.len() && !(chars[i+2] == 'W'|| chars[i+2] == '𝐖') {
                // add terminator unless word sequence is terminated by end of string or whitespace
                for &ch in &word_mode_end {
                    result.push(ch);
                    result.push('e');
                };
                word_mode_end.clear();
            }
            i += 2; // eat Ll/Nd
        } else {
            result.push(ch);
            i += 1;
        }
    }
    return result;

}

/// "Æ" and "Œ" have a second capital indicator ("⠠") before the ligature indicator ("⠘⠖"): "⠠⠁⠠⠘⠖⠑" (RUEB 4.3.3).
/// Capitals word mode and passage mode also apply to the second letter of the ligature (RUEB 4.3.2), so it is removed there.
fn remove_ligature_capital_indicator(braille: &str) -> String {
    static LIGATURE_CAPITAL_INDICATOR: Lazy<Regex> = lazy_regex!(r"[⠠⣠]([⠘⣘][⠖⣖])");     // also with highlighting
    return LIGATURE_CAPITAL_INDICATOR.replace_all(braille, "$1").to_string();
}

fn capitals_to_word_mode(braille: &str) -> String {
    use std::iter::FromIterator;
    // debug!("before capitals fix:  '{}'", braille);

    let mut result = "".to_string();
    let chars = braille.chars().collect::<Vec<char>>();
    let mut is_word_mode = false;
    let mut i = 0;
    // look for a sequence of CLxCLy... and create CCLxLy...
    while i < chars.len() {
        let ch = chars[i];
        if ch == 'C' {
            // '𝑐' should only occur after a 'C', so we don't have top-level check for it
            let mut next_non_cap = i+1;
            while let Some(i_next) = find_next_char(&chars[next_non_cap..], '𝑐') {
                next_non_cap += i_next + 1; // C/𝑐, L, letter
            }
            if find_next_char(&chars[next_non_cap..], 'C').is_some() { // next letter sequence "C..."
                if is_next_char_start_of_section_12_modifier(&chars[next_non_cap+1..]) {
                    // to me this is tricky -- section 12 modifiers apply to the previous item
                    // the last clause of the "item" def is the previous indivisible symbol" which ICEB 2.1 say is:
                    //   braille sign: one or more consecutive braille characters comprising a unit,
                    //     consisting of a root on its own or a root preceded by one or more
                    //     prefixes (also referred to as braille symbol)
                    // this means the capital indicator needs to be stated and can't be part of a word or passage
                    is_word_mode = false;
                    result.push_str(String::from_iter(&chars[i..next_non_cap]).as_str());
                    i = next_non_cap;
                    continue;
                }
                if is_word_mode {
                    i += 1;     // skip the 'C'
                } else {
                    // start word mode -- need an extra 'C'
                    result.push('C');
                    is_word_mode = true;
                }
            } else if is_word_mode {
                i += 1;         // skip the 'C'
            }
            if chars[next_non_cap] == 'G' {
                // Greek letters are a bit exceptional in that the pattern is "CGLx" -- bump 'i'
                next_non_cap += 1;
            }
            if chars[next_non_cap] == 'A' {
                // Accented capital: CA...Lx
                match index_after_accent_to_l(&chars, next_non_cap + 1) {
                    Some(i_l) => next_non_cap = i_l,
                    None => {
                        error!("capitals_to_word_mode: internal error: didn't find L after CA in '{}'.",
                               chars[i..].iter().take(8).collect::<String>());
                    }
                }
            }
            if chars[next_non_cap] != 'L' {
                error!("capitals_to_word_mode: internal error: didn't find L after C in '{}'.",
                       chars[i..next_non_cap+2].iter().collect::<String>().as_str());
            }
            let i_braille_char = next_non_cap + 2;
            let letter = String::from_iter(&chars[i..i_braille_char]);
            result.push_str(&if is_word_mode {remove_ligature_capital_indicator(&letter)} else {letter});
            i = i_braille_char;
        } else if ch == 'A' {
            // Lowercase accented letter: A...Lx
            if is_word_mode {
                result.push('e');
                is_word_mode = false;
            }
            match index_after_accent_to_l(&chars, i + 1) {
                Some(i_l) => {
                    let i_braille_char = i_l + 2;
                    result.push_str(String::from_iter(&chars[i..i_braille_char]).as_str());
                    i = i_braille_char;
                }
                None => {
                    error!("capitals_to_word_mode: internal error: didn't find L after A in '{}'.",
                           chars[i..].iter().take(8).collect::<String>());
                    result.push(ch);
                    i += 1;
                }
            }
        } else if ch == 'L' {       // must be lowercase -- uppercase consumed above
            // assert!(LETTERS.contains(&unhighlight(chars[i+1]))); not true for other alphabets
            if is_word_mode {
                result.push('e');       // terminate Word mode (letter after caps)
                is_word_mode = false;
            }
            result.push('L');
            result.push(chars[i+1]);
            i += 2; // eat L, letter
        } else {
            if is_word_mode && matches!(ch, 'G' | 'V') {
                result.push('e');       // a lowercase Greek letter needs a terminator like other letters
            }
            is_word_mode = false;   // non-letters terminate cap word mode
            result.push(ch);
            i += 1;
        }
    }
    return result;

    fn is_next_char_start_of_section_12_modifier(chars: &[char]) -> bool {
        // first find the L and eat the char so that we are at the potential start of where the target lies
        let chars_len = chars.len();
        let mut i_cap = 0;
        while chars[i_cap] != 'C' {     // we know 'C' is in the string, so no need to check for exceeding chars_len
            i_cap += 1;
        }
        for i_end in i_cap+1..chars_len {
            if chars[i_end] == 'L' {
                // skip the next char to get to the real start, and then look for the modifier string or next L/N
                // debug!("   after L '{}'", chars[i_end+2..].iter().collect::<String>());
                for i in i_end+2..chars_len {
                    let ch = chars[i];
                    if ch == '1' {
                        // Fix: there's probably a much better way to check if we have a match against one of "⠱", "⠘⠱", "⠘⠲", "⠸⠱", "⠐⠱ ", "⠨⠸⠱"
                        if chars[i+1] == '⠱' {
                            return true;
                        } else if i+2 < chars_len {
                            let mut str = chars[i+1].to_string();
                            str.push(chars[i+2]);
                            if str == "⠘⠱" || str == "⠘⠲" || str == "⠸⠱" || str == "⠐⠱" {
                                return true;
                            } else if i+3 < chars_len {
                                str.push(chars[i+3]);
                                return str == "⠨⠸⠱";
                            }
                            return false;
                        }
                    }
                    if ch == 'L' || ch == 'N' || !is_letter_prefix(ch) {
                        return false;
                    }
                }
            }
        }
        return false;
    }    
}

fn find_next_char(chars: &[char], target: char) -> Option<usize> {        
    // first find the L or N and eat the char so that we are at the potential start of where the target lies
    // debug!("Looking for '{}' in '{}'", target, chars.iter().collect::<String>());
    for i_end in 0..chars.len() {
        if chars[i_end] == 'L' || chars[i_end] == 'N' {
            // skip the next char to get to the real start, and then look for the target
            // stop when L/N signals past potential target or we hit some non L/N char (actual braille)
            // debug!("   after L/N '{}'", chars[i_end+2..].iter().collect::<String>());
            for (i, &ch) in chars.iter().enumerate().skip(i_end+2) {
                if ch == 'L' || ch == 'N' || !is_letter_prefix(ch) {
                    return None;
                } else if ch == target {
                    // debug!("   found target");
                    return Some(i);
                }
            }
        }
    }
    return None;
}

#[allow(non_camel_case_types)]
#[derive(Debug, PartialEq, Copy, Clone)]
enum UEB_Mode {
    Numeric,        // also includes Grade1
    Grade1,
    Grade2,
}

#[allow(non_camel_case_types)]
#[derive(Debug, PartialEq, Copy, Clone)]
enum UEB_Duration {
    // Standing alone: A braille symbol that is standing alone may have a contracted (grade 2) meaning.
    // A letter or unbroken sequence of letters is “standing alone” if the symbols before and after the letter or
    //   sequence are spaces, hyphens, dashes or any combination thereof, including some common punctuation.
    // Item: An “item” is defined as the next symbol or one of seven groupings listed in Rules of Unified English Braille, §11.4.1.
    Symbol,

    // The grade 1 word indicator sets grade 1 mode for the next word or symbol sequence.
    // A symbol sequence in UEB is defined as an unbroken string of braille signs,
    //   whether alphabetic or non-alphabetic, preceded and followed by a space.
    Word,
    Passage,
}

// used to determine standing alone (on left side)
fn is_left_intervening_char(ch: char) -> bool {
    matches!(ch, 'B' | 'I' | '𝔹' | 'S' | 'T' | 'D' | 'C' | '𝐶' | 's' | 'w')
}

/// Double-struck / script / fraktur / sans-serif: math alphabets, not literary emphasis.
fn is_math_alphabet_typeform(ch: char) -> bool {
    matches!(ch, '𝔹' | 'T' | 'D' | 'S')
}

/// Advance past one letter with optional capital, Greek, and accent prefixes (`C? G|V? A…? L cell`).
fn skip_one_prefixed_letter(chars: &[char], mut i: usize) -> usize {
    if i >= chars.len() {
        return i;
    }
    if matches!(chars[i], 'C' | '𝐶') {
        i += 1;
    }
    if i < chars.len() && matches!(chars[i], 'G' | 'V') {
        i += 1;
    }
    if i < chars.len() && chars[i] == 'A' {
        match index_after_accent_to_l(chars, i + 1) {
            Some(i_l) => i = i_l,
            None => return i,
        }
    }
    if i < chars.len() && chars[i] == 'L' {
        i += 1;
        if i < chars.len() {
            i += 1; // braille cell
        }
    }
    i
}

/// End index of a math-alphabet typeform item starting at `i` (`𝔹`/`T`/`D`/`S`).
/// `s` covers one letter; `w` covers the typeform word until its terminator.
fn math_typeform_item_end(chars: &[char], i: usize) -> usize {
    if i >= chars.len() || !is_math_alphabet_typeform(chars[i]) {
        return i;
    }
    let typeform = chars[i];
    let mut j = i + 1;
    let word_mode = j < chars.len() && chars[j] == 'w';
    if j < chars.len() && matches!(chars[j], 's' | 'w') {
        j += 1;
    }
    if word_mode {
        loop {
            let next = skip_one_prefixed_letter(chars, j);
            if next == j {
                break;
            }
            j = next;
        }
        if j + 1 < chars.len() && chars[j] == typeform && chars[j + 1] == 'e' {
            j += 2;
        } else if j < chars.len() && chars[j] == 'e' {
            j += 1;
        }
        return j;
    }
    return skip_one_prefixed_letter(chars, j);
}

/// RUEB 10.6.2: lower groupsigns "be", "con", "dis" only at the beginning of a word.
/// Beginning of a word = letters-sequence after space, hyphen or dash, optionally with
/// intervening punctuation/indicators from RUEB 2.6.2 (opening brackets/quotes, typeform,
/// capitals). Math operators and fraction indicators are not word boundaries.
/// `word_start` is the index of the first char of a grade-2 letter run ('L', 'C', or 'A').
fn allows_lower_word_sign_at(chars: &[char], word_start: usize) -> bool {
    if word_start >= chars.len() {
        return false;
    }
    if word_start == 0 {
        return true;
    }
    let mut j = word_start;
    while j > 0 {
        j -= 1;
        let ch = chars[j];
        // 2.6.2 intervening symbols (opening punctuation flags, typeform, capitals, etc.)
        if is_left_intervening_char(ch) || matches!(ch, 'e' | 'c' | 's' | 'w' | 'o' | 'b' | 'G' | 'V') {
            continue;
        }
        // Must be space, hyphen or dash (RUEB 10.6.2 Note)
        return "W𝐖-—―".contains(ch);
    }
    true
}

/// Return value for use_g1_word_mode()
#[derive(Debug, PartialEq)]
enum Grade1WordIndicator {
    NotInWord,        // no '𝟙' in the current/next word
    InWord,           // '𝟙' in the current/next word
    NotInChars,       // no '𝟙' in the entire string (optimization for common case)
}

fn remove_unneeded_mode_changes(raw_braille: &str, start_mode: UEB_Mode, start_duration: UEB_Duration) -> String {
    return remove_unneeded_mode_changes_contracting(raw_braille, start_mode, start_duration, true);
}

/// `remove_unneeded_mode_changes`, but grade 2 contractions are only used if `contract` is true.
fn remove_unneeded_mode_changes_contracting(raw_braille: &str, start_mode: UEB_Mode, start_duration: UEB_Duration, contract: bool) -> String {
    // FIX: need to be smarter about moving on wrt to typeforms/typefaces, caps, bold/italic. [maybe just let them loop through the default?]
    let mut mode = start_mode;
    let mut duration = start_duration;
    let mut start_g2_letter = None;    // used for start of contraction checks
    let mut i_g2_start = None;  // set to 'i' when entering G2 mode; None in other modes. '1' indicator goes here if standing alone
    let mut cap_word_mode = false;     // only set to true in G2 to prevent contractions
    let mut result = String::default();
    // 'k' (from invisible times between separate letter variables) ends a run of letters for contractions
    // without producing any braille (RUEB 10.12.1: "st" in s⁢t is not ⠌). Take it out of 'chars' so nothing
    // else (standing alone, grade 1 decisions) sees it, and remember where each run must end.
    // It is also in UEB_INDICATOR_REPLACEMENTS (as "") in case one is left.
    const CONTRACTION_BREAK: char = 'k';
    let mut chars = Vec::with_capacity(raw_braille.len());
    let mut contraction_breaks = Vec::new();
    for ch in raw_braille.chars() {
        if ch == CONTRACTION_BREAK {
            contraction_breaks.push(chars.len());
        } else {
            chars.push(ch);
        }
    }
    let mut g1_word_indicator = Grade1WordIndicator::NotInChars;        // almost always true (and often irrelevant)
    if mode == UEB_Mode::Grade2 || duration == UEB_Duration::Symbol {
        g1_word_indicator = use_g1_word_mode(&chars);
        if g1_word_indicator == Grade1WordIndicator::InWord {
            mode = UEB_Mode::Grade1;
            if duration == UEB_Duration::Symbol {
                duration = UEB_Duration::Word;     // if Passage mode, leave as is
                result.push('𝟙')
            }
        }
    }
    let mut i = 0;
    while i < chars.len() {
        let ch = chars[i];
        match mode {
            UEB_Mode::Numeric => {
                // Numeric Mode: (from https://uebmath.aphtech.org/lesson1.0 and lesson4.0)
                // Symbols that can appear within numeric mode include the ten digits, comma, period, simple fraction line,
                // line continuation indicator, and numeric space digit symbols.
                // A space or any other symbol not listed here terminates numeric mode.
                // Numeric mode is also terminated by the "!" -- used after a script
                //
                // The numeric indicator also turns on grade 1 mode.
                // When grade 1 mode is set by the numeric indicator,
                //   grade 1 indicators are not used unless a single lower-case letter a-j immediately follows a digit.
                // Grade 1 mode when set by the numeric indicator is terminated by a space, hyphen, dash, or a grade 1 indicator.
                i_g2_start = None;
                // debug!("Numeric: ch={}, duration: {:?}", ch, duration);
                match ch {
                    'L' => {
                        // terminate numeric mode -- duration doesn't change
                        // let the default case handle pushing on the chars for the letter
                        if is_letter_number(unhighlight(chars[i+1])) {
                            result.push('1');   // need to distinguish a-j from a digit
                        }
                        result.push(ch);
                        i += 1;
                        mode = UEB_Mode::Grade1;
                        // duration remains Word
                    },
                    'A' if is_letter_number(unhighlight(chars[i+1])) => {
                        // "æ" starts with "⠁", which would be a digit -- otherwise the same as 'L'
                        result.push('1');
                        mode = UEB_Mode::Grade1;
                    },
                    '1' | '𝟙' => {
                        // numeric mode implies grade 1, so don't output indicator;
                        i += 1;
                        mode = UEB_Mode::Grade1;
                        if start_duration == UEB_Duration::Passage {
                            duration = UEB_Duration::Passage;      // otherwise it remains at Word
                        }
                    },
                    '#' => {
                        // terminate numeric mode -- duration doesn't change
                        i += 1;
                        if i+1 < chars.len() && matches!(chars[i], 'L' | 'A') && is_letter_number(unhighlight(chars[i+1])) {
                            // special case where the script was numeric and a letter follows, so need to put out G1 indicator
                            result.push('1');
                            // the G1 case should work with 'L' now
                        }
                        mode = UEB_Mode::Grade1;
                    },
                    'N' => {
                        // stay in the same mode (includes numeric "," and "." space) -- don't let default get these chars
                        result.push(chars[i+1]);
                        i += 2;
                    },
                    _ => {
                        // moving out of numeric mode
                        result.push(ch);
                        i += 1;
                        if "W𝐖-—―".contains(ch) {
                            mode = start_mode;
                            if mode == UEB_Mode::Grade2 {
                                start_g2_letter = None;        // will be set to real letter
                            }
                            if start_duration != UEB_Duration::Passage {
                                duration = UEB_Duration::Symbol;
                            }
                        } else {
                            mode = UEB_Mode::Grade1
                        }
                    },
                }
            },
            UEB_Mode::Grade1 => {
                // Grade 1 Mode:
                // The numeric indicator also sets grade 1 mode.
                // Grade 1 mode, when initiated by the numeric indicator, is terminated by a space, hyphen, dash or grade 1 terminator.
                // Grade 1 mode is also set by grade 1 indicators.
                i_g2_start = None;
                // debug!("Grade 1: ch={}, duration: {:?}", ch, duration);
                match ch {
                    'L' => {
                        // note: be aware of '#' case for Numeric because '1' might already be generated
                        // let the default case handle pushing on the chars for the letter
                        result.push(ch);
                        i += 1;
                    },
                    'A' => {
                        // Accented letter: keep A...Lx together so accent cells don't end G1 symbol mode
                        match index_after_accent_to_l(&chars, i + 1) {
                            Some(i_l) => {
                                result.extend(chars[i..i_l + 2].iter().copied()); // A + accents + L + letter
                                i = i_l + 2;
                            }
                            None => {
                                result.push(ch);
                                i += 1;
                            }
                        }
                    },
                    '1' | '𝟙' => {
                        assert!(ch == '1' || duration != UEB_Duration::Symbol);     // if '𝟙', should be Word or Passage duration
                        // nothing to do -- let the default case handle the following chars
                        i += 1;
                    },
                    'N' => {
                        result.push(ch);
                        result.push(chars[i+1]);
                        i += 2;
                        mode = UEB_Mode::Numeric;
                        duration = UEB_Duration::Word;
                    },
                    'W' | '𝐖' => {
                        // this terminates a word mode if there was one
                        result.push(ch);
                        i += 1;
                        if start_duration != UEB_Duration::Passage {
                            duration = UEB_Duration::Symbol;
                            mode = UEB_Mode::Grade2;
                        }
                    },
                    _ => {
                        result.push(ch);
                        i += 1;
                        if duration == UEB_Duration::Symbol && !is_letter_prefix(ch) {
                            mode = start_mode;
                        }
                    }
                }
                if mode == UEB_Mode::Grade2 {
                    start_g2_letter = None;        // will be set to real letter
                }

            },
            UEB_Mode::Grade2 => {
                // note: if we ended up using a '1', it only extends to the next char, which is also dealt with, so mode doesn't change
               if i_g2_start.is_none() {
                   i_g2_start = Some(i);
                   cap_word_mode = false;
               }
                // debug!("Grade 2: ch={}, duration: {:?}", ch, duration);
                match ch {
                    '𝔹' | 'T' | 'D' | 'S' => {
                        // Math-alphabet typeform: this letter is not part of an English word
                        // (GTM 11.6). Close any current contraction run, emit the typeform
                        // item on its own, then let following letters start a new word.
                        if let Some(start) = start_g2_letter {
                            if contract && !cap_word_mode {
                                result = contract_letter_run(&chars, start, i, &contraction_breaks, result);
                            }
                            cap_word_mode = false;
                            start_g2_letter = None;
                        }
                        let unit_end = math_typeform_item_end(&chars, i);
                        // Typeform prefix (`𝔹s`) must precede the grade 1 indicator: ⠈⠆⠰⠠⠗, not ⠰⠈⠆⠠⠗.
                        let mut letter_start = i + 1;
                        if letter_start < unit_end && matches!(chars[letter_start], 's' | 'w') {
                            letter_start += 1;
                        }
                        result.extend(chars[i..letter_start].iter().copied());
                        if let Some(letter_idx) = chars[i..unit_end].iter().position(|&c| c == 'L') {
                            let (is_alone, _, n_letters) = stands_alone(&chars, i + letter_idx);
                            if is_alone && n_letters == 1 {
                                result.push('1');
                                mode = UEB_Mode::Grade1;
                            }
                        }
                        result.extend(chars[letter_start..unit_end].iter().copied());
                        i = unit_end;
                    },
                    'L' => {
                        if start_g2_letter.is_none() {
                            start_g2_letter = Some(i);
                        }
                        let (is_alone, right_matched_chars, n_letters) = stands_alone(&chars, i);
                        // GTM 1.2.1 says we only need to use G1 for single letters or sequences that are a shortform (e.g, "ab")
                        if is_alone && (n_letters == 1 || is_short_form(&right_matched_chars[..2*n_letters])) {
                            // debug!("  is_alone -- pushing '1'");
                            result.push('1');
                            mode = UEB_Mode::Grade1;
                        }
                        // debug!("  pushing {:?}", right_matched_chars);
                        right_matched_chars.iter().for_each(|&ch| result.push(ch));
                        i += right_matched_chars.len();
                    },
                    'C' => {
                        // Want 'C' before 'L' (or 'CA...L' / 'CGL'). Could be CC for word cap -- if so, eat it and move on
                        // Note: guaranteed that there is a char after the 'C', so chars[i+1] is safe
                        if chars[i+1] == 'C' {
                            cap_word_mode = true;
                            i += 1;
                        } else {
                            let mut letter_idx = i + 1;
                            let is_greek = chars[letter_idx] == 'G';
                            if is_greek {
                                letter_idx += 1;
                            }
                            if letter_idx < chars.len() && chars[letter_idx] == 'A' {
                                match index_after_accent_to_l(&chars, letter_idx + 1) {
                                    Some(i_l) => letter_idx = i_l,
                                    None => {
                                        error!("Internal error: 'CA' without L at index={i} in '{raw_braille}'");
                                        result.push('C');
                                        i += 1;
                                        continue;
                                    }
                                }
                            }
                            let (is_alone, right_matched_chars, n_letters) = stands_alone(&chars, letter_idx);
                            // GTM 1.2.1 says we only need to use G1 for single letters or sequences that are a shortform (e.g, "ab")
                            if is_alone && (n_letters == 1 || is_short_form(&right_matched_chars[..2*n_letters])) {
                                // debug!("  is_alone -- pushing '1'");
                                result.push('1');
                                mode = UEB_Mode::Grade1;
                            }
                            if cap_word_mode {
                                result.push('C');   // first 'C' if cap word
                            }
                            result.push('C');
                            if is_greek {
                                result.push('G');
                            }
                            start_g2_letter = Some(i);
                            // right_matched starts at A or L (not including C/G)
                            right_matched_chars.iter().for_each(|&ch| result.push(ch));
                            i += 1 + if is_greek {1} else {0} + right_matched_chars.len();
                        }
                    },
                    'A' => {
                        // Accented lowercase letter: A...Lx
                        match index_after_accent_to_l(&chars, i + 1) {
                            Some(i_l) => {
                                if start_g2_letter.is_none() {
                                    start_g2_letter = Some(i);
                                }
                                let (is_alone, right_matched_chars, n_letters) = stands_alone(&chars, i_l);
                                if is_alone && (n_letters == 1 || is_short_form(&right_matched_chars[..2*n_letters])) {
                                    result.push('1');
                                    mode = UEB_Mode::Grade1;
                                }
                                right_matched_chars.iter().for_each(|&ch| result.push(ch));
                                i += right_matched_chars.len();
                            }
                            None => {
                                error!("Internal error: 'A' without L at index={i} in '{raw_braille}'");
                                result.push(ch);
                                i += 1;
                            }
                        }
                    },
                    '1' => {
                        // Contract the preceding letter run before consuming '1'. The '1' arm used
                        // to increment first, so handle_contractions saw "work1" and the whole-word
                        // patterns `^work$` / `^time$` failed (GTM 1.7.9 work/distance, 1.7.5(a) time).
                        if let Some(start) = start_g2_letter {
                            if contract && !cap_word_mode {
                                result = contract_letter_run(&chars, start, i, &contraction_breaks, result);
                            }
                            cap_word_mode = false;
                            start_g2_letter = None;
                        }
                        result.push(ch);
                        i += 1;
                        mode = UEB_Mode::Grade1;
                        duration = UEB_Duration::Symbol;
                    },
                    '𝟙' => {
                        // '𝟙' should have forced G1 Word mode
                        error!("Internal error: '𝟙' found in G2 mode: index={i} in '{raw_braille}'");
                        i += 1;
                    }
                    'N' => {
                        result.push(ch);
                        result.push(chars[i+1]);
                        i += 2;
                        mode = UEB_Mode::Numeric;
                        duration = UEB_Duration::Word;
                    },
                    _ => {
                        if let Some(start) = start_g2_letter {
                            if contract && !cap_word_mode {
                                result = contract_letter_run(&chars, start, i, &contraction_breaks, result);
                            }
                            cap_word_mode = false;
                            start_g2_letter = None;     // not start of char sequence
                        }
                        result.push(ch);
                        i += 1;
                        if !is_left_intervening_char(ch) {
                            cap_word_mode = false;
                            i_g2_start = Some(i);
                        }

                    }
                }
                if mode != UEB_Mode::Grade2 && contract && !cap_word_mode &&
                   let Some(start) = start_g2_letter {
                        result = contract_letter_run(&chars, start, i, &contraction_breaks, result);
                        start_g2_letter = None;     // not start of char sequence
                    }
            },
        }

        if (ch == 'W' || ch == '𝐖') && g1_word_indicator != Grade1WordIndicator::NotInChars &&
           (mode == UEB_Mode::Grade2 || duration == UEB_Duration::Symbol) {
            g1_word_indicator = use_g1_word_mode(&chars[i..]);
            if g1_word_indicator == Grade1WordIndicator::InWord {
                mode = UEB_Mode::Grade1;
                if duration == UEB_Duration::Symbol {
                    duration = UEB_Duration::Word;     // if Passage mode, leave as is
                    result.push('𝟙')
                }
            }
        }
    }
    if mode == UEB_Mode::Grade2 && contract && !cap_word_mode &&
       let Some(start) = start_g2_letter {
            result = contract_letter_run(&chars, start, i, &contraction_breaks, result);
        }

    return result;


    fn use_g1_word_mode(chars: &[char]) -> Grade1WordIndicator {
        // debug!("use_g1_word_mode: chars='{:?}'", chars);
        for &ch in chars {
            if ch == 'W' || ch == '𝐖' {
                return Grade1WordIndicator::NotInWord;       // reached a word boundary
            }
            if ch == '𝟙' {
                return Grade1WordIndicator::InWord;        // need word mode in this "word"
            }
        }
        return Grade1WordIndicator::NotInChars;               // 
    }
}

/// Returns a tuple:
///   true if the ith char "stands alone" (UEB 2.6)
///   the chars on the right that are part of the standing alone sequence
///   the number of letters in that sequence
/// This basically means a letter sequence surrounded by white space with some potentially intervening chars
/// The intervening chars can be typeform/cap indicators, along with various forms of punctuation
/// The ith char should be an "L"
/// This assumes that there is whitespace before and after the character string
fn stands_alone(chars: &[char], i: usize) -> (bool, &[char], usize) {
    // scan backward and check the conditions for "standing-alone"
    // we scan forward and check the conditions for "standing-alone"
    assert_eq!(chars[i], 'L', "'stands_alone' starts with non 'L'");
    // debug!("stands_alone: i={}, chars: {:?}", i, chars);
    // Exclude accent prefix A... immediately before this L (part of the same letter)
    let mut letter_start = i;
    let mut left_end = i;
    if left_end > 0 {
        let mut j = left_end;
        while j > 0 && is_braille_char(chars[j - 1]) {
            j -= 1;
        }
        if j > 0 && chars[j - 1] == 'A' {
            letter_start = j - 1;
            left_end = j - 1;
        }
    }
    if !left_side_stands_alone(&chars[0..left_end]) {
        return (false, &chars[letter_start..i+2], 0);
    }

    let (mut is_alone, n_letters, n_right_matched) = right_side_stands_alone(&chars[i+2..]);
    // debug!("left is alone, right is alone: {}, : n_letters={}, n_right_matched={}", is_alone, n_letters, n_right_matched);

    if is_alone && n_letters == 1 {
        let ch = unhighlight(chars[i+1]);
        if ch=='⠁' || ch=='⠊' || ch=='⠕' {      // a, i, o
            is_alone = false;
        }
        // The ligatures (æ, œ) and ð, þ, ß aren't the letter of a wordsign, so they don't need a grade 1 indicator
        if letter_start < i && (ch=='⠫' || ch=='⠮' || chars[letter_start..i].iter().any(|&ch| unhighlight(ch) == '⠖')) {
            is_alone = false;
        }
    }
    // Include any A... prefix so callers emit the full accented letter
    return (is_alone, &chars[letter_start..i+2+n_right_matched], n_letters);

    /// chars before 'L'
    fn left_side_stands_alone(chars: &[char]) -> bool {
        // scan backwards to skip letters and intervening chars
        // once we hit an intervening char, only intervening chars are allowed if standing alone
        let mut intervening_chars_mode = false; // true when we are on the final stretch
        let mut i = chars.len();
        while i > 0 {
            i -= 1;
            let ch = chars[i];
            let prev_ch = if i > 0 {chars[i-1]} else {' '};  // ' ' is a char not in input
            // debug!("  left alone: prev/ch {}/{}", prev_ch, ch);
            if (!intervening_chars_mode && prev_ch == 'L') ||
               (prev_ch == 'o' || prev_ch == 'b') {
                intervening_chars_mode = true;
                i -= 1;       // ignore 'Lx' and also ignore 'ox'
            } else if is_left_intervening_char(ch) {
                intervening_chars_mode = true;
            } else {
                return "W𝐖-—―".contains(ch);
            }
        }

        return true;
    }

    // chars after character we are testing
    fn right_side_stands_alone(chars: &[char]) -> (bool, usize, usize) {
        // scan forward to skip letters and intervening chars
        // once we hit an intervening char, only intervening chars are allowed if standing alone ('c' and 'b' are part of them)
        let mut intervening_chars_mode = false; // true when we are on the final stretch
        let mut i = 0;
        let mut n_letters = 1;      // we have skipped the first letter
        while i < chars.len() {
            let ch = chars[i];
            // debug!("  right alone: ch/next {}/{}", ch, if i+1<chars.len() {chars[i+1]} else {' '});
            if !intervening_chars_mode && ch == 'L' {
                n_letters += 1;
                i += 1;       // ignore 'Lx' and also ignore 'ox'
            } else if !intervening_chars_mode && ch == 'A' {
                // Accented letter A...Lx counts as one letter
                match index_after_accent_to_l(chars, i + 1) {
                    Some(i_l) => {
                        n_letters += 1;
                        i = i_l + 1; // now at letter braille; loop end advances past it
                    }
                    None => {
                        return (false, n_letters, i);
                    }
                }
            } else if ch == 'c' || ch == 'b' {
                i += 1;       // ignore 'Lx' and also ignore 'ox'
            } else if is_right_intervening_char(ch) {  
                intervening_chars_mode = true;
            } else {
                return if "W𝐖-—―".contains(ch) {(true, n_letters, i)} else {(false, n_letters, i)};
            }
            i += 1;
        }

        return (true, n_letters, chars.len());

        // see RUEB 2.6.3
        fn is_right_intervening_char(ch: char) -> bool {
            matches!(ch, 'B' | 'I' | '𝔹' | 'S' | 'T' | 'D' | 'C' | '𝐶' | 's' | 'w' | 'e')
        }
    }
}


/// Return a modified result if chars can be contracted.
/// Otherwise, the original string is returned
/// `handle_contractions` on `chars[start..end]`, contracting each piece between contraction breaks separately.
/// Like `handle_contractions`, `result` must end with the letters `chars[start..end]`.
fn contract_letter_run(chars: &[char], start: usize, end: usize, breaks: &[usize], mut result: String) -> String {
    let inner_breaks: Vec<usize> = breaks.iter().copied().filter(|&i_break| start < i_break && i_break < end).collect();
    if inner_breaks.is_empty() {
        return handle_contractions(chars, start, end, result);
    }
    // 'handle_contractions' rewrites the end of 'result', so take the run off and put it back one piece at a time
    let run: String = chars[start..end].iter().collect();
    if !result.ends_with(&run) {
        error!("Internal error: contract_letter_run: '{result}' doesn't end with '{run}'");
        return result;
    }
    result.truncate(result.len() - run.len());
    let mut piece_start = start;
    for piece_end in inner_breaks.into_iter().chain(std::iter::once(end)) {
        result.extend(chars[piece_start..piece_end].iter());
        result = handle_contractions(chars, piece_start, piece_end, result);
        piece_start = piece_end;
    }
    return result;
}

fn handle_contractions(full_chars: &[char], start: usize, end: usize, mut result: String) -> String {
    struct Replacement {
        pattern: String,
        replacement: &'static str,
        skip_if_word_in: Option<&'static phf::Set<&'static str>>,
        word_start_only: bool,
    }

    const ASCII_TO_UNICODE: &[char] = &[
        '⠀', '⠮', '⠐', '⠼', '⠫', '⠩', '⠯', '⠄', '⠷', '⠾', '⠡', '⠬', '⠠', '⠤', '⠨', '⠌',
        '⠴', '⠂', '⠆', '⠒', '⠲', '⠢', '⠖', '⠶', '⠦', '⠔', '⠱', '⠰', '⠣', '⠿', '⠜', '⠹',
        '⠈', '⠁', '⠃', '⠉', '⠙', '⠑', '⠋', '⠛', '⠓', '⠊', '⠚', '⠅', '⠇', '⠍', '⠝', '⠕',
        '⠏', '⠟', '⠗', '⠎', '⠞', '⠥', '⠧', '⠺', '⠭', '⠽', '⠵', '⠪', '⠳', '⠻', '⠘', '⠸',
    ];

    // Whole words where the lower groupsign 'cc' must not apply (10.11.1 compound/function names).
    static CC_EXCEPTION_WORDS: phf::Set<&str> = phf_set! {
        "L⠁L⠗L⠉L⠉L⠕L⠎",       // arccos
        "L⠁L⠗L⠉L⠉L⠕L⠎L⠊L⠝L⠑", // arccosine
        "L⠁L⠗L⠉L⠉L⠕L⠎L⠓",     // arccosh
        "L⠁L⠗L⠉L⠉L⠕L⠎L⠑L⠉",   // arccosec
        "L⠁L⠗L⠉L⠉L⠕L⠎L⠑L⠉L⠁L⠝L⠞", // arccosecant
        "L⠁L⠗L⠉L⠉L⠕L⠞",       // arccot
        "L⠁L⠗L⠉L⠉L⠕L⠞L⠁L⠝L⠛L⠑L⠝L⠞", // arccotangent
        "L⠁L⠗L⠉L⠉L⠎L⠉",       // arccsc
    };

    // Words where the 'ea' lower groupsign must not apply (re- prefix morpheme boundary).
    static EA_EXCEPTION_WORDS: phf::Set<&str> = phf_set! {
        "L⠗L⠑L⠁L⠉L⠞L⠁L⠝L⠉L⠑", // reactance
        "L⠗L⠑L⠁L⠉L⠞L⠊L⠕L⠝",     // reaction
        "L⠗L⠑L⠁L⠉L⠞L⠊L⠧L⠊L⠞L⠽", // reactivity
    };

    // Words where "be" is not the first syllable (RUEB 10.6.1 "But:" cases and similar).
    static BE_EXCEPTION_WORDS: phf::Set<&str> = phf_set! {
        "L⠃L⠑L⠁L⠗L⠊L⠝L⠛",     // bearing
        "L⠃L⠑L⠝L⠉L⠓L⠍L⠁L⠗L⠅", // benchmark
    };

    // It would be much better from an extensibility point of view to read the table in from a file
    static CONTRACTIONS: LazyLock<Vec<Replacement>> = LazyLock::new(|| { vec![
            // 10.9: initial-letter (dot-5) wordsigns -- whole word only
            Replacement{ pattern: format!("^{}$", to_unicode_braille("time")), replacement: "⠐⠞", skip_if_word_in: None, word_start_only: false },
            Replacement{ pattern: format!("^{}$", to_unicode_braille("work")), replacement: "⠐⠺", skip_if_word_in: None, word_start_only: false },
            Replacement{ pattern: format!("^{}$", to_unicode_braille("leverage")), replacement: "⠇⠐⠑⠁⠛⠑", skip_if_word_in: None, word_start_only: false },

            // 10.7.1: dot-5 initial-letter contractions (as wordsigns / groupsigns)
            Replacement{ pattern: format!("^{}", to_unicode_braille("through")), replacement: "⠐⠹", skip_if_word_in: None, word_start_only: false },
            Replacement{ pattern: format!("(?P<s>L.){}(?P<e>L.)", to_unicode_braille("part")), replacement: "${s}⠐⠏${e}", skip_if_word_in: None, word_start_only: false },

            // 10.3: Strong contractions
            Replacement{ pattern: to_unicode_braille("and"), replacement: "L⠯", skip_if_word_in: None, word_start_only: false },
            Replacement{ pattern: to_unicode_braille("for"), replacement: "L⠿", skip_if_word_in: None, word_start_only: false },
            Replacement{ pattern: to_unicode_braille("of"), replacement: "L⠷", skip_if_word_in: None, word_start_only: false },
            Replacement{ pattern: to_unicode_braille("the"), replacement: "L⠮", skip_if_word_in: None, word_start_only: false },
            Replacement{ pattern: to_unicode_braille("with"), replacement: "L⠾", skip_if_word_in: None, word_start_only: false },

            // 10.6.1-10.6.4 / 10.10.4: lower groupsigns be/con/dis -- only at word start,
            // and preferred over other groupsigns (e.g. "distance" is ⠲⠞⠨⠑, not di+st+ance).
            Replacement{ pattern: format!("^{}", to_unicode_braille("be")), replacement: "⠆", skip_if_word_in: Some(&BE_EXCEPTION_WORDS), word_start_only: true },
            Replacement{ pattern: format!("^{}", to_unicode_braille("con")), replacement: "⠒", skip_if_word_in: None, word_start_only: true },
            Replacement{ pattern: format!("^{}", to_unicode_braille("dis")), replacement: "⠲", skip_if_word_in: None, word_start_only: true },
            
            // 10.8: final-letter group signs (these need to precede 'en' and any other shorter contraction)
            Replacement{ pattern: "(?P<s>L.)L⠍L⠑L⠝L⠞".to_string(), replacement: "${s}L⠰L⠞", skip_if_word_in: None, word_start_only: false }, // ment
            Replacement{ pattern: "(?P<s>L.)L⠞L⠊L⠕L⠝".to_string(), replacement: "${s}L⠰L⠝", skip_if_word_in: None, word_start_only: false }, // tion
            Replacement{ pattern: "(?P<s>L.)L⠊L⠞L⠽".to_string(), replacement: "${s}L⠰L⠽", skip_if_word_in: None, word_start_only: false }, // ity
            Replacement{ pattern: "(?P<s>L.)L⠁L⠝L⠉L⠑".to_string(), replacement: "${s}L⠨L⠑", skip_if_word_in: None, word_start_only: false }, // ance
            Replacement{ pattern: "(?P<s>L.)L⠎L⠊L⠕L⠝".to_string(), replacement: "${s}L⠨L⠝", skip_if_word_in: None, word_start_only: false }, // sion
            Replacement{ pattern: "(?P<s>L.)L⠑L⠝L⠉L⠑".to_string(), replacement: "${s}L⠰L⠑", skip_if_word_in: None, word_start_only: false }, // ence
            Replacement{ pattern: "(?P<s>L.)L⠝L⠑L⠎L⠎".to_string(), replacement: "${s}L⠰L⠎", skip_if_word_in: None, word_start_only: false }, // ness
            Replacement{ pattern: "(?P<s>L.)L⠕L⠥L⠝L⠙".to_string(), replacement: "${s}L⠨L⠙", skip_if_word_in: None, word_start_only: false }, // ound
            Replacement{ pattern: "(?P<s>L.)L⠕L⠥L⠝L⠞".to_string(), replacement: "${s}L⠨L⠞", skip_if_word_in: None, word_start_only: false }, // ount
            Replacement{ pattern: "(?P<s>L.)L⠇L⠑L⠎L⠎".to_string(), replacement: "${s}L⠨L⠎", skip_if_word_in: None, word_start_only: false }, // less
            Replacement{ pattern: "(?P<s>L.)L⠕L⠝L⠛".to_string(), replacement: "${s}L⠰L⠛", skip_if_word_in: None, word_start_only: false }, // ong
            Replacement{ pattern: "(?P<s>L.)L⠋L⠥L⠇".to_string(), replacement: "${s}L⠰L⠇", skip_if_word_in: None, word_start_only: false }, // ful

            // 10.4: Strong group signs
            Replacement{ pattern: to_unicode_braille("ch"), replacement: "L⠡", skip_if_word_in: None, word_start_only: false },
            Replacement{ pattern: to_unicode_braille("gh"), replacement: "L⠣", skip_if_word_in: None, word_start_only: false },
            Replacement{ pattern: to_unicode_braille("sh"), replacement: "L⠩", skip_if_word_in: None, word_start_only: false },
            Replacement{ pattern: to_unicode_braille("th"), replacement: "L⠹", skip_if_word_in: None, word_start_only: false },
            Replacement{ pattern: to_unicode_braille("wh"), replacement: "L⠱", skip_if_word_in: None, word_start_only: false },
            Replacement{ pattern: to_unicode_braille("ed"), replacement: "L⠫", skip_if_word_in: None, word_start_only: false },
            Replacement{ pattern: to_unicode_braille("er"), replacement: "L⠻", skip_if_word_in: None, word_start_only: false },
            Replacement{ pattern: to_unicode_braille("ou"), replacement: "L⠳", skip_if_word_in: None, word_start_only: false },
            Replacement{ pattern: to_unicode_braille("ow"), replacement: "L⠪", skip_if_word_in: None, word_start_only: false },
            Replacement{ pattern: to_unicode_braille("st"), replacement: "L⠌", skip_if_word_in: None, word_start_only: false },
            Replacement{ pattern: "(?P<s>L.)L⠊L⠝L⠛".to_string(), replacement: "${s}L⠬", skip_if_word_in: None, word_start_only: false },  // 'ing', not at start
            Replacement{ pattern: to_unicode_braille("ar"), replacement: "L⠜", skip_if_word_in: None, word_start_only: false },

            // 10.6.5: Lower group signs preceded and followed by letters
            // FIX: don't match if after/before a cap letter -- can't use negative pattern (?!...) in regex package
            Replacement{ pattern: "(?P<s>L.)L⠑L⠁(?P<e>L.)".to_string(), replacement: "${s}L⠂${e}", skip_if_word_in: Some(&EA_EXCEPTION_WORDS), word_start_only: false },  // ea
            Replacement{ pattern: "(?P<s>L.)L⠃L⠃(?P<e>L.)".to_string(), replacement: "${s}L⠆${e}", skip_if_word_in: None, word_start_only: false },  // bb
            Replacement{ pattern: "(?P<s>L.)L⠉L⠉(?P<e>L.)".to_string(), replacement: "${s}L⠒${e}", skip_if_word_in: Some(&CC_EXCEPTION_WORDS), word_start_only: false },  // cc
            Replacement{ pattern: "(?P<s>L.)L⠋L⠋(?P<e>L.)".to_string(), replacement: "${s}L⠖${e}", skip_if_word_in: None, word_start_only: false },  // ff
            Replacement{ pattern: "(?P<s>L.)L⠛L⠛(?P<e>L.)".to_string(), replacement: "${s}L⠶${e}", skip_if_word_in: None, word_start_only: false },  // gg

            // 10.6.8: lower group signs; also 10.6.2 word signs when at word start ("sin", etc.)
            // FIX: these need restrictions about only applying when upper dots are present
            Replacement{ pattern: to_unicode_braille("en"), replacement: "⠢", skip_if_word_in: None, word_start_only: false },
            Replacement{ pattern: to_unicode_braille("in"), replacement: "⠔", skip_if_word_in: None, word_start_only: false },
           
        ]
    });

    static CONTRACTION_PATTERNS: LazyLock<RegexSet> = LazyLock::new(|| init_patterns(&CONTRACTIONS));
    static CONTRACTION_REGEX: LazyLock<Vec<Regex>> = LazyLock::new(|| init_regex(&CONTRACTIONS));

    let word_start_ok = allows_lower_word_sign_at(full_chars, start);
    let chars = &full_chars[start..end];
    // A non-English letter glued to an English word (GTM 1.7.9 Δtime, or a
    // double-struck/script/fraktur letter) is not part of the English
    // letters-sequence; contract the following word on its own (time → ⠐⠞).
    let skip = leading_non_word_letter_len(chars);
    if skip > 0 && skip < chars.len() {
        return handle_contractions(full_chars, start + skip, end, result);
    }
    // Abbreviated function names (definitions.yaml FunctionNames) are spelled out.
    // Spelled-out names such as "argument" still contract. A capital starts a new
    // factor in the same letters-sequence ("xSin", "sinA").
    let tokens = letter_tokens(chars);
    let any_function = tokens.iter().any(|token| token.is_function);
    if any_function && tokens.iter().all(|token| token.is_function) {
        return result;
    }
    if any_function {
        let chars_as_str: String = chars.iter().collect();
        result.truncate(result.len() - chars_as_str.len());
        let mut i = 0;
        for token in &tokens {
            if token.start > i {
                let gap = &chars[i..token.start];
                result.extend(gap.iter().copied());
                result = apply_contractions(gap, false, result);
            }
            let token_chars = &chars[token.start..token.end];
            result.extend(token_chars.iter().copied());
            if !token.is_function {
                result = apply_contractions(token_chars, i == 0 && word_start_ok, result);
            }
            i = token.end;
        }
        if i < chars.len() {
            let tail = &chars[i..];
            result.extend(tail.iter().copied());
            result = apply_contractions(tail, false, result);
        }
        return result;
    }
    return apply_contractions(chars, word_start_ok, result);

    fn to_unicode_braille(ascii: &str) -> String {
        let mut unicode = String::with_capacity(4*ascii.len());   // 'L' + 3 bytes for braille char
        for ch in ascii.as_bytes() {
            unicode.push('L');
            unicode.push(ASCII_TO_UNICODE[(ch.to_ascii_uppercase() - 32) as usize])
        }
        return unicode;
    }

    /// `result` must already end with `chars`. Contractions are applied in place.
    fn apply_contractions(chars: &[char], word_start_ok: bool, mut result: String) -> String {
        // A modified or ligatured letter ('A...Lx') can't be part of a contraction (RUEB 4.2.4, 4.3.2), so its 'L' is changed
        // to 'M' here. It can be next to one (RUEB 10.6.5, 10.8.1) -- see 'allow_modified_neighbors'.
        static MODIFIED_LETTER: Lazy<Regex> = lazy_regex!(r"(A[⠀-⣿]+)L");
        let original_chars_as_str: String = chars.iter().collect();
        let mut chars_as_str = MODIFIED_LETTER.replace_all(&original_chars_as_str, "${1}M").to_string();
        result.truncate(result.len() - original_chars_as_str.len());
        let matches = CONTRACTION_PATTERNS.matches(&chars_as_str);
        for i in matches.iter() {
            let element = &CONTRACTIONS[i];
            if let Some(exceptions) = element.skip_if_word_in
                && exceptions.contains(&original_chars_as_str) {
                    continue;
                }
            if element.word_start_only && !word_start_ok {
                continue;
            }
            chars_as_str = CONTRACTION_REGEX[i].replace_all(&chars_as_str, element.replacement).to_string();
        }
        result.push_str(&chars_as_str.replace('M', "L"));
        return result;
    }

    /// The letter before a contraction can be a modified letter ("M" at this point), and so can the one after it (starts with "A").
    fn allow_modified_neighbors(pattern: &str) -> String {
        return pattern.replace("(?P<s>L.)", "(?P<s>[LM].)").replace("(?P<e>L.)", "(?P<e>[LA].)");
    }

    struct LetterToken {
        start: usize,
        end: usize,
        is_function: bool,
    }

    /// Leading English letters, split before each capital after the first letter.
    /// Stops at the first non-letter (a number indicator, for example).
    fn letter_tokens(chars: &[char]) -> Vec<LetterToken> {
        let mut tokens = Vec::new();
        let mut i = 0;
        while i < chars.len() {
            let start = i;
            let mut word = String::new();
            loop {
                if i >= chars.len() {
                    break;
                }
                let capital = chars[i] == 'C' || chars[i] == '𝐶';
                if capital && !word.is_empty() {
                    break;
                }
                if capital {
                    i += 1;
                    if i >= chars.len() || chars[i] != 'L' {
                        word.clear();
                        i = start;
                        break;
                    }
                }
                if i >= chars.len() || chars[i] != 'L' || i + 1 >= chars.len() {
                    break;
                }
                let Some(letter) = cell_to_letter(chars[i + 1]) else {
                    break;
                };
                word.push(if capital { letter.to_ascii_uppercase() } else { letter });
                i += 2;
            }
            if word.is_empty() {
                break;
            }
            tokens.push(LetterToken {
                start,
                end: i,
                is_function: is_abbreviated_function_name(&word),
            });
        }
        tokens
    }

    fn cell_to_letter(cell: char) -> Option<char> {
        const LETTERS: &str = "abcdefghijklmnopqrstuvwxyz";
        for letter in LETTERS.chars() {
            let idx = (letter.to_ascii_uppercase() as usize) - 32;
            if ASCII_TO_UNICODE[idx] == cell {
                return Some(letter);
            }
        }
        None
    }

    /// True for function-name abbreviations (`sin`, `arctan`), which are not contracted.
    /// A spelled-out name (`argument`, `sine`) is a `FunctionNames` entry whose longest
    /// function-name prefix leaves an English ending (`arg` + `ument`, `sin` + `e`).
    fn is_abbreviated_function_name(word: &str) -> bool {
        if word.is_empty() || !function_name_defined(word) {
            return false;
        }
        let lower = word.to_ascii_lowercase();
        let mut prefix_end = 0;
        for (i, _) in lower.char_indices().skip(1) {
            if function_name_defined(&lower[..i]) {
                prefix_end = i;
            }
        }
        if prefix_end == 0 {
            return true;
        }
        let rest = &lower[prefix_end..];
        if function_name_defined(rest) {
            return true; // arc+tan, lim+inf: still an abbreviation
        }
        let has_vowel = rest.bytes().any(|b| matches!(b, b'a' | b'e' | b'i' | b'o' | b'u' | b'y'));
        let spelled_out = has_vowel && (rest.len() >= 3 || rest == "e" || rest == "it");
        !spelled_out
    }

    fn function_name_defined(word: &str) -> bool {
        if word.is_empty() {
            return false;
        }
        use crate::xpath_functions::IsInDefinition;
        if IsInDefinition::is_defined_in(word, &SPEECH_DEFINITIONS, "FunctionNames").unwrap_or(false) {
            return true;
        }
        // "Sin" is the same name as "sin"; definitions.yaml lists the lowercase form.
        if word.bytes().any(|b| b.is_ascii_uppercase()) {
            return IsInDefinition::is_defined_in(&word.to_ascii_lowercase(), &SPEECH_DEFINITIONS, "FunctionNames").unwrap_or(false);
        }
        false
    }

    fn leading_non_word_letter_len(chars: &[char]) -> usize {
        if chars.is_empty() {
            return 0;
        }
        if is_math_alphabet_typeform(chars[0]) {
            let end = math_typeform_item_end(chars, 0);
            return if end < chars.len() { end } else { 0 };
        }
        let mut i = 0;
        if i < chars.len() && matches!(chars[i], 'C' | '𝐶') {
            i += 1;
        }
        if i < chars.len() && matches!(chars[i], 'G' | 'V') {
            i += 1;
            if i < chars.len() && chars[i] == 'L' {
                i += 1;
                if i < chars.len() {
                    i += 1; // braille cell
                }
                return i;
            }
        }
        0
    }

    fn init_patterns(contractions: &[Replacement]) -> RegexSet {
        let patterns = contractions.iter().map(|c| allow_modified_neighbors(&c.pattern));
        return RegexSet::new(patterns).unwrap();
    }

    fn init_regex(contractions: &[Replacement]) -> Vec<Regex> {
        return contractions.iter()
            .map(|c| Regex::new(&allow_modified_neighbors(&c.pattern)).unwrap())
            .collect();
    }
}




static VIETNAM_INDICATOR_REPLACEMENTS: phf::Map<&str, &str> = phf_map! {
    "S" => "XXX",    // sans-serif -- from prefs
    "B" => "⠘",     // bold
    "𝔹" => "XXX",     // blackboard -- from prefs
    "T" => "⠈",     // script
    // "E" => "⠰",     // English
    "1" => "⠠",     // Grade 1 symbol
    "L" => "",     // Letter left in to assist in locating letters
    "D" => "XXX",     // German (Deutsche) -- from prefs
    "G" => "⠰",     // Greek
    "V" => "XXX",    // Greek Variants
    // "H" => "⠠⠠",    // Hebrew
    // "U" => "⠈⠈",    // Russian
    "C" => "⠨",      // capital
    "𝑐" => "",       // second or latter braille cell of a capital letter
    "𝐶" => "⠨",      // capital that never should get word indicator (from chemical element)
    "N" => "⠼",     // number indicator
    "t" => "⠱",     // shape terminator
    "W" => "⠀",     // whitespace"
    "𝐖"=> "⠀",     // whitespace
    "s" => "⠆",     // typeface single char indicator
    "w" => "",     // typeface word indicator
    "e" => "",     // typeface & capital terminator 
    "o" => "",       // flag that what follows is an open indicator (used for standing alone rule)
    "c" => "",     // flag that what follows is an close indicator (used for standing alone rule)
    "b" => "",       // flag that what follows is an open or close indicator (used for standing alone rule)
    "," => "⠂",     // comma
    "." => "⠲",     // period
    "-" => "-",     // hyphen
    "—" => "⠠⠤",   // normal dash (2014) -- assume all normal dashes are unified here [RUEB appendix 3]
    "―" => "⠐⠠⠤",  // long dash (2015) -- assume all long dashes are unified here [RUEB appendix 3]
    "#" => "",      // signals end of script
    "!" => "",      // Hack used to prevent some regular expression matches
};

fn vietnam_cleanup(pref_manager: Ref<PreferenceManager>, raw_braille: String) -> String {
    // Deal with Vietnamese "rhymes" -- moving accents around
    // See "Vietnamese Uncontracted Braille Update in MathCAT" or maybe https://icanreadvietnamese.com/blog/14-rule-of-tone-mark-placement
    // Note: I don't know how to write (for example) I_E_RULE so that it excludes "qu" and "gi", so I use two rules
    // The first rule rewrites the patterns with "qu" and "gi" to add "!" to prevent a match of the second rule -- "!" is dropped later
    static QU_GI_RULE_EXCEPTION: Lazy<Regex> = lazy_regex!(r"(L⠟L⠥|L⠛L⠊)");
    static IUOY_E_RULE: Lazy<Regex> = lazy_regex!(r"L(⠊|⠥|⠕|⠽)(L[⠔⠰⠢⠤⠠])L(⠑|⠣)"); // ie, ue, oe, and ye rule
    static UO_A_RULE: Lazy<Regex> = lazy_regex!(r"L(⠥|⠕)(L[⠔⠰⠢⠤⠠])L(⠁|⠡|⠜)"); // ua, oa rule
    static UU_O_RULE: Lazy<Regex> = lazy_regex!(r"L(⠥|⠳)(L[⠔⠰⠢⠤⠠])L(⠪|⠹)"); // uo, ưo rule
    static UYE_RULE: Lazy<Regex> = lazy_regex!(r"L⠥L([⠔⠰⠢⠤⠠])L⠽L⠣"); // uo, ưo rule
    static UY_RULE: Lazy<Regex> = lazy_regex!(r"L⠥L([⠔⠰⠢⠤⠠])L⠽"); // uo, ưo rule
    static REPLACE_INDICATORS: Lazy<Regex> = lazy_regex!(r"([1𝟙SB𝔹TIREDGVHP𝐶𝑐CLMNW𝐖swe,.-—―#ocb!])");
    // debug!("vietnam_cleanup: start={}", raw_braille);
    let result = typeface_to_word_mode(&raw_braille);
    let result = capitals_to_word_mode(&result);

    let result = result.replace("tW", "W");
    let result = result.replace("CG", "⠸");    // capital Greek letters are problematic in Vietnam braille
    let result = result.replace("CC", "⠸");    // capital word more is the same as capital Greek letters
    // debug!("   after typeface/caps={}", &result);

    // deal with "rhymes"
    let result = QU_GI_RULE_EXCEPTION.replace_all(&result, "${1}!");
    // debug!("          after except={}", &result);
    let result = IUOY_E_RULE.replace_all(&result, "${2}L${1}L${3}");
    // debug!("          after IUOY_E={}", &result);
    let result = UO_A_RULE.replace_all(&result, "${2}L${1}L${3}");
    // debug!("          after   UO_A={}", &result);
    let result = UU_O_RULE.replace_all(&result, "${2}L${1}L${3}");
    // debug!("          after   UO_O={}", &result);
    let result = UYE_RULE.replace_all(&result, "${1}L⠥L⠽L⠣");  // longer match first
    // debug!("          after    UYE={}", &result);
    let result = UY_RULE.replace_all(&result, "${1}L⠥L⠽");
    // debug!("          after     UY={}", &result);

    // these typeforms need to get pulled from user-prefs as they are transcriber-defined
    let typeforms = UserTypeforms::from_prefs(&pref_manager, "Vietnam");

    // This reuses the code just for getting rid of unnecessary "L"s and "N"s
    let result = remove_unneeded_mode_changes(&result, UEB_Mode::Grade1, UEB_Duration::Passage);


    let result = apply_indicator_replacements(&result, &REPLACE_INDICATORS, &VIETNAM_INDICATOR_REPLACEMENTS,
        "VIETNAM_INDICATOR_REPLACEMENTS", &typeforms);

    // Remove unicode blanks at start and end -- do this after the substitutions because ',' introduces spaces
    // let result = result.trim_start_matches('⠀').trim_end_matches('⠀');
    let result = COLLAPSE_SPACES.replace_all(&result, "⠀");
   
    return result.to_string();
}


static CMU_INDICATOR_REPLACEMENTS: phf::Map<&str, &str> = phf_map! {
    // Only Fraktur, double-struck, script, and bold are marked (from prefs, handled in cmu_cleanup); other typefaces are not marked
    "S" => "",      // sans-serif
    // "B" => "",      // bold -- from prefs (handled in cmu_cleanup)
    // "𝔹" => "⠬",     // blackboard -- from prefs (handled in cmu_cleanup)
    // "T" => "⠈",     // script -- from prefs (handled in cmu_cleanup)
    "I" => "",      // italic -- used for digits (not math letters)
    // "R" => "",      // roman
    // "E" => "⠰",     // English
    "1" => "⠐",     // Grade 1 symbol -- used here for a-j after number
    "L" => "",     // Letter left in to assist in locating letters
    // "D" => "⠠",     // German (Gothic) -- from prefs (handled in cmu_cleanup)
    "G" => "⠈",     // Greek
    "V" => "⠈⠬",    // Greek Variants
    // "H" => "⠠⠠",    // Hebrew
    // "U" => "⠈⠈",    // Russian
    "C" => "⠨",      // capital
    "𝐶" => "⠨",      // capital that never should get word indicator (from chemical element)
    "N" => "⠼",     // number indicator
    "𝑁" => "",      // continue number
    // "t" => "⠱",     // shape terminator
    "W" => "⠀",     // whitespace"
    "𝐖"=> "⠀",     // whitespace
    // "𝘄" => "⠀",    // add whitespace if char to the left has dots 1, 2, or 3 -- special rule handled separately, so commented out
    "s" => "",     // typeface single char indicator
    // "w" => "⠂",     // typeface word indicator
    // "e" => "⠄",     // typeface & capital terminator 
    // "o" => "",       // flag that what follows is an open indicator (used for standing alone rule)
    // "c" => "",       // flag that what follows is an close indicator (used for standing alone rule)
    // "b" => "",       // flag that what follows is an open or close indicator (used for standing alone rule)
    "," => "⠂",     // comma
    "." => "⠄",     // period
    "-" => "⠤",     // hyphen
    "—" => "⠤⠤",   // normal dash (2014) -- assume all normal dashes are unified here [RUEB appendix 3]
    // "―" => "⠐⠤⠤",  // long dash (2015) -- assume all long dashes are unified here [RUEB appendix 3]
    "#" => "⠼",      // signals to end/restart of numeric mode (mixed fractions)
};


fn cmu_cleanup(pref_manager: Ref<PreferenceManager>, raw_braille: String) -> String {
    static ADD_WHITE_SPACE: Lazy<Regex> = lazy_regex!(r"𝘄(.)|𝘄$");
    // The rules for fractions start with "#" so that a digit before the fraction isn't read as part of the numerator ("2 1/x").
    // An invisible times is also "#" ("2 3^x" isn't "23^x").
    // Remove it if there isn't a digit ("N" and a cell) before it.
    static UNNEEDED_NUMBER_RESTART: Lazy<Regex> = lazy_regex!(r"(N.)?#");

    // debug!("cmu_cleanup: start={}", raw_braille);
    // let result = typeface_to_word_mode(&raw_braille);

    // let result = result.replace("tW", "W");

    // Fraktur, double-struck, script, and bold letters use the typographic variant prefixes (1.3) from the prefs:
    //   the pref's first char is the prefix for lowercase letters, the second for uppercase (it replaces the capital indicator)
    // Other typefaces (italic, sans-serif) are not marked (see CMU_INDICATOR_REPLACEMENTS)
    let (fraktur_lower, fraktur_upper) = typeform_prefixes(&pref_manager.pref_to_string("CMU_Fraktur"));
    let (double_struck_lower, double_struck_upper) = typeform_prefixes(&pref_manager.pref_to_string("CMU_DoubleStruck"));
    let (script_lower, script_upper) = typeform_prefixes(&pref_manager.pref_to_string("CMU_Script"));
    let (bold_lower, bold_upper) = typeform_prefixes(&pref_manager.pref_to_string("CMU_Bold"));
    // bold Fraktur is just Fraktur (CMU 1.3 uses it as the example) and bold script is just script; bold sans-serif is bold
    let result = UNNEEDED_NUMBER_RESTART.replace_all(&raw_braille, |cap: &Captures| {
        return if cap.get(1).is_some() {cap[0].to_string()} else {String::new()};
    });
    let result = result.replace("BD", "D")
                                .replace("BTs", "Ts")
                                .replace("CG", "⠘")
                                .replace("𝔹C", &double_struck_upper)
                                .replace("DC", &fraktur_upper)
                                .replace("TsC", &script_upper)      // script letters in a range have a single char indicator ("s")
                                .replace("TC", &script_upper)
                                .replace("BSC", &bold_upper)
                                .replace("BC", &bold_upper);
    // let result = result.replace("CC", "⠸");


    // debug!("Before remove mode changes: '{}'", &result);
    // This reuses the code just for getting rid of unnecessary "L"s and "N"s
    let result = remove_unneeded_mode_changes(&result, UEB_Mode::Grade1, UEB_Duration::Passage);
    let result = result.replace("𝑁N", "");
    // debug!(" After remove mode changes: '{}'", &result);

    let result = REPLACE_INDICATORS.replace_all(&result, |cap: &Captures| {
        match &cap[0] {
            "D" => fraktur_lower.as_str(),
            "𝔹" => double_struck_lower.as_str(),
            "T" => script_lower.as_str(),
            "B" => bold_lower.as_str(),
            indicator => match CMU_INDICATOR_REPLACEMENTS.get(indicator) {
                None => {error!("REPLACE_INDICATORS and CMU_INDICATOR_REPLACEMENTS are not in sync"); ""},
                Some(&ch) => ch,
            },
        }
    });
    let result = ADD_WHITE_SPACE.replace_all(&result, |cap: &Captures| {
        if cap.get(1).is_none() {
            return "⠀".to_string();
        } else {
            // debug!("ADD_WHITE_SPACE match='{}', has left dots = {}", &cap[1], has_left_dots(cap[1].chars().next().unwrap()));
            let mut next_chars = cap[1].chars();
            let next_char = next_chars.next().unwrap();
            assert!(next_chars.next().is_none());
            return (if has_left_dots(next_char) {"⠀"} else {""}).to_string() + &cap[1];
        }
    });
    
    // Remove unicode blanks at start and end -- do this after the substitutions because ',' introduces spaces
    let result = COLLAPSE_SPACES.replace_all(&result, "⠀");
    let result = result.trim_start_matches('⠀');            // don't trip end (e.g., see once::vector_11_2_5)
    return result.to_string();

    fn has_left_dots(ch: char) -> bool {
        // Unicode braille is set up so dot 1 is 2^0, dot 2 is 2^1, etc -- the left dots are 1, 2, and 3
        return ( (ch as u32 - 0x2800) & 0b111 ) > 0;
    }

    /// Returns the (lowercase, uppercase) prefixes from a typeform pref such as "⠠⠰".
    /// An empty pref means no prefix: the letter is written as a plain letter (an uppercase letter keeps its capital indicator).
    fn typeform_prefixes(pref: &str) -> (String, String) {
        let mut chars = pref.chars();
        return match (chars.next(), chars.next()) {
            (None, _) => (String::new(), "C".to_string()),
            (Some(lower), None) => (lower.to_string(), lower.to_string()),
            (Some(lower), Some(upper)) => (lower.to_string(), upper.to_string()),
        };
    }
}



#[derive(Debug, PartialEq, Copy, Clone)]
enum BrailleLevel {
    Beginner,
    Intermediate,
    Advanced,
}

impl BrailleLevel {
    fn from(level: &str) -> BrailleLevel {
        match level {
            "Beginner" => BrailleLevel::Beginner,
            "Advanced" => BrailleLevel::Advanced,
            _ => BrailleLevel::Intermediate,
        }
    }
}

static POLISH_INDICATOR_REPLACEMENTS: phf::Map<&str, &str> = phf_map! {
    // '+' and '-' are used in state machine -- don't use them here
    // 'T' and 't' are used in state machine -- don't use them here
    "B" => "⠨",     // bold (p. 6)
    "s" => "⠘",     // script (handwriting) (p. 6)
    "𝔹" => "⠨",     // blackboard -- spec only shows some upper case versions (encoded as 𝔹Lx) -- this is just a guess 
    "I" => "⠸",     // italic 
    "𝒍" => "⠠",     // Lower case Roman letter left in to assist in locating letters
    "l" => "⠠",     // Forced output of Lower case Roman letter left in to assist in locating letters
    "L" => "⠨",     // Upper case Roman letter left in to assist in locating letters
    "𝐿" => "⠨",     // Chemical element: like cap, but if followed by a lower case letter (e.g., Na), no lower case letter indicator
    "𝐶" => "⠸",     // Chemical element: run of single letter chemical elements
    "D" => "⠠",     // German (Gothic)
    "g" => "⠰",     // Lower case Greek
    "G" => "⠸",     // Upper case Greek
    "V" => "⠈⠬",    // Greek Variants
    // "H" => "⠠⠠",    // Hebrew
    // "U" => "⠈⠈",    // Russian
    "N" => "⠼",      // number indicator
    "n" => "",       // drop number follows -- no need for indicator
    "F" => "⠆",      // fraction start indicator
    "f" => "⠰",      // fraction end indicator
    "U" => "⠻",     // unit indicator
    "u" => "",      // signal end of unit mode (it could be several chars long)
    "w" => "⠀",     // whitespace after function name
    "W" => "⠀",     // whitespace"
    "P" => "",       // signal next char is punctuation
    "p" => "",       // pseudo-script "optional" character representation where we can delete the first char sometimes (° and ′)
    "!" => "⠫W",    // '!' is either punctuation or factorial -- we use the default of factorial and a regex will change it to punctuation when needed
    "(" => "⠣",   // lef paren
    "[" => "⠷",   // left bracket
    "{" => "⠪",   // left curly brace
    ")" => "⠜",   // right paren
    "]" => "⠾",   // right bracket
    "}" => "⠕",   // right curly brace
    "#" => "⠼",      // forces numeric mode indicator even if in numeric Mode
    "<" => "",       // start of simple projector (numerator, exponent, ...)
    "/" => "⠳",      // fraction line
    ">" => "",       // end of simple projector
    "≪" => "",       // start of compound projector
    "≫" => "",       // end of compound projector

};


fn polish_cleanup(_pref_manager: Ref<PreferenceManager>, raw_braille: String) -> String {
    // Repeating decimals can have the form "0,(3)", but the comma rule can't get the comma right (should be number comma) -- fix it here
    static REPEATING_DECIMAL_COMMA: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(N.)P⠂W(\((N.)+\))").unwrap());

    // Remove closing indicators before open indicators and before end of string
    // The close fraction indicator should NOT go away nor should a ≫.. at the end of the line
    // I don't know how to do this with one regex, so I add a second one that deals only with the end of the string
    // Simple projectors: p22
    // Explanation:
    //  ((>[^⠰])+) -- one or more simple close terminators; they can't contain fractions
    // followed by one of
    //  (<[^⠰]) -- simple opening, but not a fraction start (part c)
    //  ([W>≫/≪])
    //    W - white space (part a)
    //    > - simple closing and fraction close (parts b & d)
    //    ≫ - complex and detailed closing (part b)
    //    / - fraction bar (part d)
    //    ≪ - complex and detailed open (part c)
    //    )\]} -- closing brackets (part e)
    // part f dealing with drop numbers is handled because they have an opening indicator
    static REMOVE_SIMPLE_CLOSE_INDICATORS: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"((>[^⠰])+)((<[^⠆])|([W>≫/≪)\]})]))").unwrap()
    });

    // Compound (composite?, complex?) projectors: p23
    // Explanation:
    //  ((≫.])+) -- one or more compound or detailed close terminators
    // followed by one of
    //  ([W≫/≪])
    //    W - white space (part a)
    //    ≫ - complex or detailed closing (part b)
    //    ≪ -- complex or detailed opening (part c)
    //    )\]} -- closing brackets (part d)
    //    (>⠰) - fraction end (part e) -- only valid if in denominator -- FIX: need a separate rule
    static REMOVE_COMPOUND_CLOSE_INDICATORS: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"((≫..)+)([W≫≪)\]}]|(>⠰))").unwrap());

    // Detailed projectors: p23 -- they end with a detailed close projector, so no remove rule

    // End of expression terminates simple and compound projectors (blank would also terminate),
    // so their closes can be dropped (detailed closes '≫⠨.' are always kept).
    static REMOVE_CLOSE_INDICATORS_AT_END: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"((⠈?(>[^⠰]))|(≫⠐.))+$").unwrap());
    // Only simple closes at EOS (used when a trailing compound close must be kept).
    static REMOVE_SIMPLE_CLOSE_INDICATORS_AT_END: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(⠈?(>[^⠰]))+$").unwrap());
    // Spec (compound projectors): blank/EOS can omit ⠐⠱ (a), but keep ⠐⠱ when still needed (b).
    // After an *exponent* drop inside a compound *script*, the drop returns only one row and the
    // outer script is still open off the base row (e.g. P_{n²} vs (P_n)²) — keep ≫⠐⠱.
    // Do NOT keep when:
    // - the compound is a root (⠩), e.g. √(v₁²+v₂²) — blank/EOS is enough (physics_p60_1)
    // - the drop is a nested *subscript* drop (⠡), e.g. U_{R₂} (physics_p68_4a)
    // - a fraction bar precedes the drop (rule e) — excluded because we require <[⠬⠌] immediately before n.
    static KEEP_COMPOUND_CLOSE_AFTER_SCRIPT_DROP: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"≪⠐[⠡⠬⠌][^≪≫]*<[⠬⠌]n.≫⠐.$").unwrap());

    // The Polish team said that ⠐⠱ is needed before a blank if a simple projector ends at the same place and both are inside
    // of a detailed projector (first example on p. 39). The compound close has to be protected before the other rules remove it.
    static DETAILED_PROJECTOR: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"≪⠨(?:[^≫]|≫⠐⠱)*≫⠨⠱").unwrap());

    // Also drop numbers close a projector, so we need to remove closing indicators before drop numbers (p22, f [only after scripts])
    // The close fraction indicator should NOT go away nor should a 'W' (used after lim, integral, etc)
    static REMOVE_CLOSE_INDICATORS_BEFORE_DROP_NUMBERS: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(>[^⠰])(n.)").unwrap());
    static REMOVE_CLOSE_INDICATORS_AFTER_DROP_NUMBERS: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"([⠡⠬⠌]⠤?(?:N.)*(?:n.)+)(>[^W⠰])").unwrap());

    // This rule is not in the spec, but discussion with the Polish team said close indicators before commas should go away
    static REMOVE_SCRIPT_CLOSE_INDICATORS_BEFORE_COMMA: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r">⠱P⠂W").unwrap());

    // p51: shorter form for ° and ′ unless they follow a drop number (in which case they would also be a drop number)
    //   also if it follows a regular number, then it might be interpreted as a numeric fraction
    // replace rule uses dots 45 and 'p' gets replaced by nothing later on
    static SCRIPT_AFTER_DROP_NUMBERS: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"([nN].)p").unwrap());

    // p51: minutes followed by seconds keeps the 'p'
    static MINUTES_SECONDS: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"p⠔(N.+)p⠔⠔").unwrap());

    // "!" is either punctuation or factorial -- we only use the punctuation form when it follows two capital letters
    // (a "!" that follows two letters of a text is handled in unicode.yaml)
    static EXCLAMATION_MARK_IS_PUNCTUATION: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(L.L.)!").unwrap());

    // Need to add dot-6 between a number and punctuation
    // Also add dot-6 between '}' and ',' (see bottom of p13 for '}' reason (done with simple replacement below)
    // Also need to special case empty set which seems to act as a number without a number sign (⠯⠕)
    static NUMBER_DOT6_PUNCTUATION: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"([Nn].(>[^⠰]|≫⠐.)*|⠯⠕)(P.)").unwrap());

    static REPLACE_INDICATORS: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"([B𝔹IsREDgGVH𝒍lL𝐿𝐶MnNUuwWPp!(\[{)\]}#</>≪≫])").unwrap());

    static BLANKS_AT_ENDS: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^⠀+|⠀+$").unwrap());

    let braille_level = BrailleLevel::from(&PreferenceManager::get().borrow().pref_to_string("Polish_BrailleLevel"));

    debug!("polish_cleanup:      '{}'", raw_braille);
    // let result = typeface_to_word_mode(&raw_braille);

    // these typeforms need to get pulled from user-prefs as they are transcriber-defined
    // let double_struck = pref_manager.pref_to_string("Polish_DoubleStruck");
    // let sans_serif = pref_manager.pref_to_string("Polish_SansSerif");
    // let fraktur = pref_manager.pref_to_string("Polish_Fraktur");

    // dots 7 & 8 (the navigation highlight) would keep the patterns from matching, so they are taken out until the end
    let first_char_only = PreferenceManager::get().borrow().pref_to_string("BrailleNavHighlight") == "FirstChar";
    let result = BrailleWithoutHighlight::new(&raw_braille, first_char_only);
    let result = result.replace_all(&MINUTES_SECONDS, "⠘⠔${1}⠘⠔⠔");

    // we have to do one or the other replacement for "!" because of the white space
    let result = result.replace_all(&EXCLAMATION_MARK_IS_PUNCTUATION, "${1}P⠖W")
                       .replace("!", "⠫W"); // factorial
    debug!("After ! is punctuatin'{}'", result.braille);
    let result = result.replace_all(&REPEATING_DECIMAL_COMMA, "${1}N⠂${2}");
    let result = result.replace_all(&NUMBER_DOT6_PUNCTUATION, "${1}⠠${3}")
                       .replace("}P⠂", "}⠠P⠂");   // bottom of p13 -- '},'
    debug!(" After dot6 punc:    '{}'", result.braille);
    let (new_braille, steps) = polish_remove_unneeded_mode_changes(&result.braille);
    let result = result.replace_steps(new_braille, &steps);
    debug!(" After mode changes: '{}'", result.braille);
    let result = result.replace("nN", "")
                       .replace("BI", "B")
                    //    .replace("DC", "⠰")
                       .replace("}P⠂", "}⠠P⠂");       // special case: bottom of page 13
    debug!(" After substitution: '{}'", result.braille);
    let result = result.replace_all(&DETAILED_PROJECTOR, |cap: &Captures| cap[0].replace(">⠱≫⠐⠱W", "⠐⠱W"));
    let result = result.replace_all(&REMOVE_CLOSE_INDICATORS_BEFORE_DROP_NUMBERS, "${2}");
    let result = result.replace_all(&REMOVE_CLOSE_INDICATORS_AFTER_DROP_NUMBERS, "${1}");
    let result = result.replace_all(&REMOVE_SCRIPT_CLOSE_INDICATORS_BEFORE_COMMA, "P⠂W"); // FIX: doesn't need to be regex
    let result = result.replace_all(&REMOVE_SIMPLE_CLOSE_INDICATORS, "${3}");
    let result = result.replace_all(&REMOVE_COMPOUND_CLOSE_INDICATORS, "${3}");
    let result = if braille_level == BrailleLevel::Beginner {
        result
    } else if KEEP_COMPOUND_CLOSE_AFTER_SCRIPT_DROP.is_match(&result.braille) {
        // keep trailing compound close after nested exponent drop; only strip simple closes
        result.replace_all(&REMOVE_SIMPLE_CLOSE_INDICATORS_AT_END, "")
    } else {
        result.replace_all(&REMOVE_CLOSE_INDICATORS_AT_END, "")
    };
    let result = result.replace_all(&SCRIPT_AFTER_DROP_NUMBERS, "${1}⠘");

    let result = result.replace_all(&REPLACE_INDICATORS, |cap: &Captures| {
        match POLISH_INDICATOR_REPLACEMENTS.get(&cap[0]) {
            None => {error!("REPLACE_INDICATORS and POLISH_INDICATOR_REPLACEMENTS are not in sync"); ""},
            Some(&ch) => ch,
        }
    });
    // let result = ADD_WHITE_SPACE.replace_all(&result, |cap: &Captures| {
    //     if cap.get(1).is_none() {
    //         return "⠀".to_string();
    //     } else {
    //         // debug!("ADD_WHITE_SPACE match='{}', has left dots = {}", &cap[1], has_left_dots(cap[1].chars().next().unwrap()));
    //         let mut next_chars = cap[1].chars();
    //         let next_char = next_chars.next().unwrap();
    //         assert!(next_chars.next().is_none());
    //         return (if has_left_dots(next_char) {"⠀"} else {""}).to_string() + &cap[1];
    //     }
    // });
    
    // Remove unicode blanks at start and end -- do this after the substitutions because ',' introduces spaces
    let result = result.replace_all(&COLLAPSE_SPACES, "⠀");
    let result = result.replace_all(&BLANKS_AT_ENDS, "");
    return result.add_highlight();
}

/// Braille whose navigation highlight (dots 7 & 8) was taken out, so that cleaning it up doesn't depend on what is highlighted.
/// The replacements keep track of where the highlight belongs, and `add_highlight` puts it back.
struct BrailleWithoutHighlight {
    braille: String,
    /// Byte indexes of the first and last highlighted chars
    highlight: Option<(usize, usize)>,
    /// Only the first char is highlighted. The end of the highlight isn't known in this case, so the end of the braille is used.
    first_char_only: bool,
}

impl BrailleWithoutHighlight {
    fn new(raw_braille: &str, first_char_only: bool) -> Self {
        // adding dots doesn't change the length of a char, so the indexes are the same without them
        let highlight = raw_braille.find(is_highlighted).map(|start| {
            let end = if first_char_only {raw_braille.char_indices().next_back().map(|(i, _)| i)} else {raw_braille.rfind(is_highlighted)};
            return (start, end.unwrap_or(start));
        });
        return BrailleWithoutHighlight{ braille: raw_braille.chars().map(unhighlight).collect(), highlight, first_char_only };
    }

    /// Like `str::replace`
    fn replace(self, from: &str, to: &str) -> Self {
        let mut new_braille = String::with_capacity(self.braille.len());
        let mut steps = Vec::new();
        let mut end = 0;
        for (i, _) in self.braille.match_indices(from) {
            new_braille.push_str(&self.braille[end..i]);
            end = i + from.len();
            let new_start = new_braille.len();
            new_braille.push_str(to);
            steps.push((i..end, new_start..new_braille.len()));
        }
        new_braille.push_str(&self.braille[end..]);
        return self.replace_steps(new_braille, &steps);
    }

    /// Like `Regex::replace_all`
    fn replace_all(self, re: &Regex, mut replacement: impl Replacer) -> Self {
        let mut new_braille = String::with_capacity(self.braille.len());
        let mut steps = Vec::new();
        let mut end = 0;
        for cap in re.captures_iter(&self.braille) {
            let old = cap.get(0).unwrap().range();      // group 0 always exists
            new_braille.push_str(&self.braille[end..old.start]);
            end = old.end;
            let new_start = new_braille.len();
            replacement.replace_append(&cap, &mut new_braille);
            steps.push((old, new_start..new_braille.len()));
        }
        new_braille.push_str(&self.braille[end..]);
        return self.replace_steps(new_braille, &steps);
    }

    /// Change the braille to 'new_braille'. Each step is a range in the old braille and what it became in the new braille.
    /// The steps are in order, and what is between them is the same in both.
    fn replace_steps(self, new_braille: String, steps: &[BrailleStep]) -> Self {
        let highlight = self.highlight.and_then(|(start, end)| {
            let new_start = new_index(&self.braille, &new_braille, steps, start, true)?;
            let new_end = new_index(&self.braille, &new_braille, steps, end, false)?;
            // the start moves to the right and the end to the left if their char is gone, so they cross if nothing is left
            return if new_start <= new_end {Some((new_start, new_end))} else {None};
        });
        return BrailleWithoutHighlight{ braille: new_braille, highlight, first_char_only: self.first_char_only };

        /// Return where the char at the byte index 'i' is in the new braille.
        /// If the char is gone, return the index of the next char if 'is_start' is true and of the previous char otherwise.
        fn new_index(old_braille: &str, new_braille: &str, steps: &[BrailleStep], i: usize, is_start: bool) -> Option<usize> {
            let i_step = steps.partition_point(|(old, _)| old.end <= i);
            let (old, new) = match steps.get(i_step) {
                Some(step) if step.0.contains(&i) => step.clone(),
                _ if i_step == 0 => return Some(i),
                _ => {
                    let (old, new) = &steps[i_step-1];
                    return Some(i - old.end + new.end);
                },
            };

            // skip what is the same at the start and end of the step
            let (old_text, new_text) = (&old_braille[old.clone()], &new_braille[new.clone()]);
            let i = i - old.start;
            let prefix = common_len(old_text.chars(), new_text.chars());
            if i < prefix {
                return Some(new.start + i);
            }
            let suffix = common_len(old_text[prefix..].chars().rev(), new_text[prefix..].chars().rev());
            if i >= old_text.len() - suffix {
                return Some(new.end - (old_text.len() - i));
            }

            let old_text = &old_text[prefix..old_text.len()-suffix];
            let new_text = &new_text[prefix..new_text.len()-suffix];
            let new_start = new.start + prefix;
            let old_ch = old_text[i-prefix..].chars().next()?;
            let old_before = &old_text[..i-prefix];
            if old_text.chars().count() == new_text.chars().count() {       // chars were replaced
                return new_text.char_indices().nth(old_before.chars().count()).map(|(i, _)| new_start + i);
            }
            if is_cell(&old_ch) && old_text.chars().filter(is_cell).eq(new_text.chars().filter(is_cell)) {     // only indicators changed
                let n_before = old_before.chars().filter(is_cell).count();
                return new_text.char_indices().filter(|(_, ch)| is_cell(ch)).nth(n_before).map(|(i, _)| new_start + i);
            }
            return if is_start {
                Some(new_start).filter(|&i| i < new_braille.len())
            } else {
                new_braille[..new_start + new_text.len()].char_indices().next_back().map(|(i, _)| i)
            };
        }

        /// The number of bytes that are the same at the start of both
        fn common_len(chars1: impl Iterator<Item=char>, chars2: impl Iterator<Item=char>) -> usize {
            return chars1.zip(chars2).take_while(|(ch1, ch2)| ch1 == ch2).map(|(ch, _)| ch.len_utf8()).sum();
        }

        fn is_cell(ch: &char) -> bool {
            return ('\u{2800}'..='\u{28FF}').contains(ch);
        }
    }

    /// Return the braille with dots 7 & 8 added to the first and last highlighted chars.
    /// `highlight_braille_chars` does the ones between them if that is what the user wants.
    fn add_highlight(self) -> String {
        let Some((start, end)) = self.highlight else {
            return self.braille;
        };
        return self.braille.char_indices()
                    .map(|(i, ch)| if i == start || (i == end && !self.first_char_only) {highlight(ch)} else {ch})
                    .collect();
    }
}

/// A range in the old braille and what it became in the new braille (byte indexes)
type BrailleStep = (Range<usize>, Range<usize>);

#[derive(Debug, Clone, PartialEq, Display)]
enum BrailleMode {
    Letter,
    CapLetter,
    // Greek,
    // CapGreek,
    Number,
    None,
}

#[derive(Debug)]
struct Projectors {
    i_depths: usize,          // index into projector_depths (only increments)
    depths: Vec<usize>,       // depths calculated by max_nesting_depths
    depth_stack: Vec<usize>,  // keep track of current project depth (push on '<', pop on '>')
}

impl fmt::Display for Projectors {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        return write!(f, "depths={:?}, @i={}, depth_stack={:?}", self.depths, self.i_depths, self.depth_stack);
    }
}

impl Projectors {
    fn new(projector_depths: Vec<usize>) -> Projectors {
        return Projectors{
            i_depths: 0,
            depths: projector_depths,
            depth_stack: vec![0],
        }
    }

    fn push(&mut self) -> usize {
                let projector_depth = self.depths[self.i_depths];
                self.depth_stack.push(projector_depth);
                self.i_depths += 1;
                return projector_depth;
    }

    fn pop(&mut self) -> usize {
                self.depth_stack.pop().unwrap_or_default();  // back to previous depth
                return self.depth_stack[self.depth_stack.len()-1];
    }
}

/// Returns the new braille and which part of 'raw_braille' each part of it came from. 'raw_braille' must not be highlighted.
fn polish_remove_unneeded_mode_changes(raw_braille: &str) -> (String, Vec<BrailleStep>) {
    // The basic idea is that we stay in a mode until we encounter a character that requires a mode change
    // Some entries:
    //   lx  -- letter mode, followed by a letter
    //   Lx, 𝐿x -- capital letter mode, followed by a letter
    //   gx  -- Greek letter mode, followed by a letter
    //   Gx -- capital Greek letter mode, followed by a letter
    // Based on conversations with the Polish team:
    //   Restate cap letter mode if not in a run of cap letters (not if scripted or subscripted)
    //   Always restart Greek letters
    // Full (long) fraction form: Beginner, or nested fractions (p30 — outer full, inner short).
    // Do not use raw-stream length: long single-level fractions (p28_2/5) stay short per Rules 1/4.
    let mut mode = BrailleMode::None;
    let mut letter_mode = BrailleMode::None; // used to determine if we need to output 'L' (etc) for letter mode
    let mut unit_mode = false;
    let mut bracket_nesting_depth = 0;
    let mut result = String::default();
    let chars = raw_braille.chars().collect::<Vec<char>>();
    let mut i = 0;
    let braille_level = BrailleLevel::from(&PreferenceManager::get().borrow().pref_to_string("Polish_BrailleLevel"));
    // let braille_level_beginner = braille_level == "Beginner";
    // let braille_level_intermediate = braille_level == "Intermediate";
    let mut projector_depths = Projectors::new(max_nesting_depths(&chars, true));
    let mut projector_depth = 0;
    let mut projector_nesting = 0; // how many projectors/fractions are open (stack size)
    debug!("Projector depths = {}", projector_depths);
    let mut fraction_depths = Projectors::new(max_nesting_depths(&chars, false));
    let mut fraction_depth = 0;
    debug!("Fraction depths = {}", fraction_depths);
    let mut use_long_fraction_form: bool = false;
    let mut use_long_fraction_stack: Vec<bool> = vec![false];
    // projector_nesting when the current fraction opened — blanks deeper than this (roots/scripts) still use fillers
    let mut fraction_projector_bases: Vec<usize> = vec![0];
    let mut typeface = String::new();       // typeface of the last letter (e.g., bold)
    let mut next_typeface = String::new();  // typeface that was just read; it belongs to the next letter
    let mut step_starts = Vec::new();       // index in 'chars' and length of 'result' at the start of each step
    while i < chars.len() {
        step_starts.push((i, result.len()));
        let ch = chars[i];
        // debug!(" ...mode={}, l_mode={}, u_mode={}, p/n depth = {}/{}, long?={}, ch/next {}/{}, result='{}'",
        //         mode, letter_mode, unit_mode, projector_depth, nesting_depth, use_long_fraction_form,ch, if i+1<chars.len() {chars[i+1]} else {' '}, &result);
        match ch {
            'l' | 'L' => {
                if unit_mode {
                    if ch == 'L' || mode != BrailleMode::Letter {
                        result.push(ch);
                    }
                    mode = BrailleMode::Letter;
                    letter_mode = BrailleMode::Letter;
                } else {
                    let new_mode = if ch == 'l' { BrailleMode::Letter } else { BrailleMode::CapLetter };
                    let i_typeface = i - next_typeface.chars().count();
                    if letter_mode != new_mode
                        || typeface != next_typeface    // the sign also ends the previous typeface (p. 8, rule 4)
                        || (mode == BrailleMode::Number
                            && is_letter_number(chars[i + 1]))
                        || letter_mode == BrailleMode::None
                        || (ch == 'L' && !previous_was_cap_letter(&chars, i_typeface))
                    {
                        // we only output indicator if the letter is a-j
                        result.push_str(&next_typeface);
                        result.push(ch);
                    }
                    typeface = std::mem::take(&mut next_typeface);
                    mode = new_mode.clone();
                    letter_mode = new_mode;
                }
                result.push(chars[i+1]);
                i += 2;
            },
            '𝒍' => {
                // forced lower case letter indicator
                result.push(ch);
                mode = BrailleMode::Letter;
                letter_mode = BrailleMode::Letter;
                i += 1;
            },
            '𝐿' => {
                // chemical element start (might have a lower case letter after it)
                // if there is a run of 𝐿 with no lowercase letter or number in between, then generate 𝐶
                let (end, mut run): (usize, String) = if braille_level == BrailleLevel::Advanced {chemical_element_run(&chars[i..])} else {(0, String::new())};
                if is_after_subscript_projector(&chars[..i]) {
                    run.clear();
                }
                if end > 0 {
                    debug!("end={end}, run='{run}'");
                    if run.is_empty() {
                        result.push_str(chars[i..i+end].iter()
                                    .filter_map(|&c| if c == 'l' {None} else {Some(c)})
                                    .collect::<String>().as_str());
                    } else {
                        result.push('𝐶');
                        result.push_str(&run);
                    }
                    i += end;
                } else {
                    result.push(ch);
                    result.push(chars[i+1]);
                    // debug!("Found 𝐿, i={i}, len={}, result={result}", chars.len());
                    i += 2;
                    if i+1 < chars.len() && chars[i] == 'l' {
                        result.push(chars[i+1]);        // skip the 'l' and just output the letter
                        i += 2;
                    }
                }
                mode = BrailleMode::None;
                letter_mode = BrailleMode::None;    // the "n" in the "2n" of "CₙH₂ₙ₊₂" needs an indicator (p. 88)
            },
            'g' | 'G' => {
                // if unit_mode || text_mode {
                //     result.push(ch);
                //     mode = BrailleMode::Greek;      // doesn't matter whether lower or cap
                // } else {
                //     let new_mode = if ch == 'g' { BrailleMode::Greek } else { BrailleMode::CapGreek };
                //     if braille_level != BrailleLevel::Advanced || mode != new_mode {
                //         result.push(ch);
                //     }
                //     mode = new_mode;
                //     letter_mode = BrailleMode::None;
                // }
                result.push_str(&next_typeface);
                result.push(ch);
                mode = BrailleMode::None;
                letter_mode = BrailleMode::None;
                result.push(chars[i+1]);
                i += 2;
            },
            '𝔹' => {   // 𝔹Lx
                // The spec only has 𝕀𝕎 as consecutive letters; if not consecutive, then the indicators are used
                if i < 3 || chars[i-3] != '𝔹' {
                    result.push(chars[i]);
                    result.push(chars[i+1]);
                }
                mode = BrailleMode::None;
                letter_mode = BrailleMode::None;
                result.push(chars[i+2]);
                i += 3;
            },
            'f' => {
                // "function" indicator -- change to letter mode
                mode = BrailleMode::Letter;
                i += 1;
            },
            'U' => {
                // If we are in units mode, then 'U' is not output again. Consider m/s, we 's' doesn't output 'U' again
                // Units mode sets lower case mode. Unit mode only last until the end of unit mode, in which case we revert to lower case mode
                // Units mode also means that cap/greek indicators only last for the next char
                if !unit_mode {
                    mode = BrailleMode::Letter;
                    letter_mode = BrailleMode::Letter;
                    unit_mode = true;
                    if !(result.ends_with('/') && is_after_unit_and_fraction_bar(&chars[..i])) {
                        result.push(ch);
                    }
                }
                i += 1;
            },
            'u' => {
                // end units mode, sort of. We don't want to output another 'U', but we do want to reset to lower case mode (p74)
                // Units mode also apparently doesn't follow caps mode rules and caps only apply to that unit
                mode = BrailleMode::Letter;
                letter_mode = BrailleMode::Letter;
                result.push(ch);        // FIX: do we need to include this
                i += 1;
            },
            'T' | 't' => {
                // Text has separate rules: no state, and math restarts after it.
                // Find the end of the text run, output it and reset the state
                // no reason to keep 'T'/'t' in the output
                // if ch == 'T' {
                //     mode = BrailleMode::Letter;
                //     letter_mode = BrailleMode::Letter;
                // }
                i += 1;
                while i < chars.len() && chars[i] != 't' {
                    let ch = chars[i];
                    if ch != 'l' {  // lowercase is the default
                        result.push(chars[i]);
                    }
                    i += 1;
                }
                i += 1;     // ignore 't'
                mode = BrailleMode::None;
                letter_mode = BrailleMode::None;
                unit_mode = false;
            },
            'N' => {
                if mode != BrailleMode::Number {
                    mode = BrailleMode::Number;
                    result.push(ch);
                }
                result.push(chars[i+1]);
                i += 2;
            },
            'n' => {
                // 'n' seems to cancel Number mode 
                mode = BrailleMode::None;
                result.push(ch);
                result.push(chars[i+1]);
                i += 2;
            },
            '#' => {
                // force a number sign if an 'N' follows
                if i+1<chars.len() && chars[i+1] == 'N' {
                    result.push(ch);
                }
                mode = BrailleMode::Number;
                i += 1;
            },
            'B' | 'I' | 's' | 'D' => {
                // The sign for a typeface can only be used with the sign for an alphabet (p. 6), so wait for the letter.
                // It is lost if there is no letter (e.g., a bold digit).
                next_typeface.push(ch);
                i += 1;
                continue;
            },
            'W' | 'w' => {
                if mode == BrailleMode::Number {
                    mode = BrailleMode::None;
                }
                unit_mode = false;
                if !use_long_fraction_form && fraction_depth == 1 && i+1 < chars.len() && chars[i+1] == '/' {
                    // drop whitespace before '/' (nothing to do)
                } else if !use_long_fraction_form && i+1 < chars.len() && chars[i+1] == '>' {
                    // drop whitespace before '>' (nothing to do)
                } else if (ch == 'W' || ch == 'w') && bracket_nesting_depth == 0 && (
                    // short form: blanks inside a simple/compound projector become fillers
                    (!use_long_fraction_form && (projector_depth == 1 || projector_depth == 2) && fraction_depth < 2)
                    // full form: still fill blanks inside nested roots/scripts, not at fraction baseline
                    || (use_long_fraction_form
                        && projector_nesting > *fraction_projector_bases.last().unwrap_or(&0))
                    // full form exception: the blank after a factorial is a filler unless it is before the fraction bar (p. 55)
                    || (use_long_fraction_form && i > 0 && chars[i-1] == '⠫'
                        && chars[i+1..].iter().find(|&&ch| ch != 'W').is_some_and(|&ch| ch != '/'))
                ) {
                    result.push('⠈');               // substitute "filler" character
                } else {
                    result.push(ch);
                }
                i += 1;
            },
            '<' => {
                 // group felt should always announce internal fractions except numeric ones (they aren't marked with '<')
                let parent_fraction_depth = fraction_depth; 
                projector_depth = projector_depths.push();
                projector_nesting += 1;
                if chars[i+1] == '⠆' { // fractions aren't projectors
                    fraction_depth = fraction_depths.push();
                    fraction_projector_bases.push(projector_nesting);
                    // Full form when: Beginner; nested fractions (p30); or a root inside this fraction
                    // (geometry/physics examples). Do not use raw length — long single-level
                    // algebraic fractions stay short (p28_2/5).
                    use_long_fraction_form = fraction_depth > 1
                        || braille_level == BrailleLevel::Beginner
                        || (fraction_contains_root(&chars[i..])
                            && fraction_numerator_has_baseline_whitespace(&chars[i..]));
                    use_long_fraction_stack.push(use_long_fraction_form);
                    // debug!("(@<: i={i} (after), frac parent/depth={parent_fraction_depth}/{fraction_depth}, {fraction_depths}, use_long={use_long_fraction_form}");
                    let has_keep_fraction_start_char = chars[i+2] == '+';
                    // Look for '<⠆⠤' -- all other patterns can drop fraction start ('⠆') -- p26, rule 4b
                    // Also keep '⠆' when the numerator is long (p27: "when the numerator is long...")
                    const LONG_NUMERATOR: usize = 4;  // # of letter/number atoms in numerator (see count_fraction_numerator_atoms)
                    let i_numerator_end = i+2 + chars[i+2..].iter().position(|&ch| ch == '/').unwrap_or(0);
                    let numerator = &chars[i+2..i_numerator_end];
                    let is_long_numerator = count_fraction_numerator_atoms(numerator) >= LONG_NUMERATOR;
                    if chars[i+2] == '-' {      // hack to signal not to use start fraction indicator (for open, always more chars)
                        i += 1;
                    } else if fraction_depth < 2 && parent_fraction_depth < 2 {
                        if chars[i+2] == '⠤' || use_long_fraction_form || has_keep_fraction_start_char || is_long_numerator {
                            result.push('⠆');
                        }
                    } else if braille_level != BrailleLevel::Beginner && !numerator.contains(&'<') &&
                              numerator.starts_with(&['U']) && numerator.ends_with(&['u', 'W']) {
                        // fraction of units that is inside another fraction: no '⠆' (F/m on p. 76)
                    } else if parent_fraction_depth >= 2 &&
                              projector_nesting - 1 > fraction_projector_bases[fraction_projector_bases.len()-2] &&
                              !is_long_numerator && !numerator.contains(&'<') {
                        // short fraction in a root or script that is inside another fraction: no '⠆' (v/c in physics_p68_5)
                    } else {
                        if i > 0 && matches!(chars[i-1], '⠡' | '⠬' | '⠌') {
                            result.push('⠈');       // otherwise, "⠬⠆" is "squared" (p. 33)
                        }
                        result.push('<');
                        result.push('⠆');
                    }
                    if has_keep_fraction_start_char {
                        i += 1;         // skip over the char
                    }
                } else {
                    if projector_depth <= 1 { 
                        result.push('<');
                    } else {
                        // compound or detailed projector
                        result.push('≪');
                        result.push( if projector_depth == 2 {'⠐'} else {'⠨'} );
                    }
                    result.push(chars[i+1]);
                }

                mode = BrailleMode::None;
                i += 2;
            },
            '>' => {
                // '>' should be at the same level as the matching '<' -- pop after deciding on '>' or '≫'
                // debug!("@>: i={i}, depth={projector_depth}, {projector_depths}");
                // debug!("@>: i={i}, frac depth={fraction_depth}, {fraction_depths}");
                if chars[i+1] == '⠰' { // fractions aren't projectors; the indicator goes away (full form doesn't use ">'")
                    if i+2 < chars.len() && chars[i+2] == '-' {
                        i += 1;     // hack to signal not to use end fraction indicator
                    } else if fraction_depth > 1 || use_long_fraction_form {
                        result.push('>');
                        result.push('⠰');
                    }
                    fraction_depth = fraction_depths.pop();  // back to previous depth
                    fraction_projector_bases.pop();
                    use_long_fraction_stack.pop();
                    use_long_fraction_form = *use_long_fraction_stack.last().unwrap_or(&false);
                } else if projector_depth == 1 || chars[i+1] == 'W' {   // 'W' for lim, integral, ... -- forces close
                    if i+2 < chars.len() && chars[i+2] == '+' {
                        // hack to force close terminator to avoid being deleted
                        // in this case, we don't output the ">" so the REMOVE_XXX regex patterns won't find it.
                        result.push(chars[i+1]);
                        i += 1;     // skip '+'
                    } else {
                        result.push('>');
                        result.push(chars[i+1]);
                    }
                } else {
                    // compound or detailed projector
                    result.push('≫');
                    result.push( if projector_depth == 2 {'⠐'} else {'⠨'} );
                    result.push(chars[i+1]);
                    if chars.get(i+2) == Some(&'+') {
                        i += 1;     // skip '+' (see above)
                    }
                }
                projector_depth = projector_depths.pop();  // back to previous depth
                projector_nesting = projector_nesting.saturating_sub(1);
                i += 2;
            },
            '/' => {
                if mode == BrailleMode::Number {
                    mode = BrailleMode::None;       // "/" seems to reset number mode based on examples I found
                }

                debug!("@{i}: /, use_long={use_long_fraction_form}");
                // skip whitespace around "/" -- already processed previous whitespace
                result.push('/');
                if fraction_depth < 2 && !use_long_fraction_form && chars.get(i+1) == Some(&'W') {
                    i += 1;     // skip whitespace
                }
                i += 1;
            }
            _ => {
                if mode == BrailleMode::Number {
                    mode = BrailleMode::None;
                }
                unit_mode = false;
                if projector_depth == 1 || projector_depth == 2 {
                    if ch == '(' || ch == '[' || ch == '{' {
                        bracket_nesting_depth += 1;
                    } else if ch == ')' || ch == ']' || ch == '}' {
                        bracket_nesting_depth -= 1;
                    }
                }
                result.push(ch);
                i += 1;
            },
        }
        next_typeface.clear();
        if mode == BrailleMode::Number || mode == BrailleMode::None {
            unit_mode = false;
        }

        // look back to see if previous non-space char was 'L' or matches the regex that allows for a script/modifier in between (chars[i]=='L')
        fn previous_was_cap_letter(chars: &[char], i: usize) -> bool {
            static SIMPLE_SCRIPT_MODIFIER_CAP_LETTER: LazyLock<Regex> = LazyLock::new(|| {
                Regex::new(r"L.p(⠔|⠔⠔)").unwrap() // ′ and ″ seem most likely (see Modifiers in definitions.yaml)
            });
            static SIMPLE_SCRIPT_AFTER_CAP_LETTER: LazyLock<Regex> = LazyLock::new(|| {
                Regex::new(r"L.<.[lLnN].>.").unwrap() // something A_1 A_2
            });

            if i >= 2 {
                if chars[i-2] == 'L' {
                    return true;
                }
                if i >= 4 && SIMPLE_SCRIPT_MODIFIER_CAP_LETTER.is_match(&chars[i-4..i].iter().collect::<String>()) {
                    return true;
                }
                if i >= 8 && SIMPLE_SCRIPT_AFTER_CAP_LETTER.is_match(&chars[i-8..i].iter().collect::<String>()) {
                    return true;
                }
            }
            return false;
        }   
    }

    step_starts.push((chars.len(), result.len()));
    let byte_indexes = raw_braille.char_indices().map(|(i, _)| i).chain([raw_braille.len()]).collect::<Vec<usize>>();
    let steps = step_starts.windows(2)
                    .map(|pair| (byte_indexes[pair[0].0]..byte_indexes[pair[1].0], pair[0].1..pair[1].1))
                    .collect();
    return (result, steps);

    /// Return true if 'chars' ends with a subscript that isn't just a lowered number (e.g., the "2n+1" in "CₙH₂ₙ₊₁OH").
    /// The shortened form isn't used for the elements after it (p. 88).
    fn is_after_subscript_projector(chars: &[char]) -> bool {
        if !chars.ends_with(&['>', '⠱']) {
            return false;
        }
        let mut depth = 0;
        for i in (0..chars.len()-1).rev() {
            match chars[i] {
                '>' => depth += 1,
                '<' => {
                    depth -= 1;
                    if depth == 0 {
                        return chars[i+1] == '⠡';
                    }
                },
                _ => (),
            }
        }
        return false;
    }

    /// Return the tuple (i_stop, new_str)
    ///   The input string  consists of the char sequence 𝐿x𝐿y... with the possible addition of subscripts ('nd') and parens
    /// If there is a lower case letter, 'new_str' is empty, otherwise it uses the shortened form omitting the cap indicator
    /// The shortened form ends before a second carbon: in "CH₃CH₂OH", the indicator is repeated for each group (p. 91).
    /// 'chars' should start at the first 𝐿
    fn chemical_element_run(chars: &[char]) -> (usize, String) {
        let mut run = chars[1].to_string();
        let mut i = 2;
        let mut n_letters = 1;
        let mut use_short_form = true;
        let is_carbon = |i: usize| chars[i] == '𝐿' && chars[i+1] == '⠉';
        let mut second_carbon = None;       // index in 'chars', length of 'run', and number of letters before it
        let mut has_carbon = is_carbon(0);
        // debug!("chemical_element_run: start with {run}");
        while i < chars.len() {
            if is_carbon(i) {
                if has_carbon && second_carbon.is_none() {
                    second_carbon = Some((i, run.len(), n_letters));
                }
                has_carbon = true;
            }
            match chars[i] {
                '𝐿' => {n_letters += 1; i += 2;},
                'n' => i += 2,
                'l' => {use_short_form = false; i += 2;},
                // '(' | ')' => i += 1,  // allow parens in chemical formulas
                _ => break,
            }
            run.push(chars[i-1]);   // only meaningful if use_short_form == true
        }
        if use_short_form && let Some((i_second, run_len, n_letters_before)) = second_carbon {
            i = i_second;
            run.truncate(run_len);
            n_letters = n_letters_before;
        }
        if !use_short_form || n_letters == 1 {
            run.clear();
        }
        return (i, run);
    }


    const MAX_CHARS_FOR_INTERMEDIATE: usize = 8;

    /// Return a vector whose ith entry is the nesting depth of the ith '<'
    /// If 'any_start_indicator' is false, the ith entry is a fraction start ("<⠆")
    /// This is modified by the BrailleLevel:
    ///    Beginner: forces all depths to be "detailed"/"full record" (3)
    ///    Intermediate: TBD (for now, leaves "short" sequences alone and force details/full for others)
    ///    Advanced: uses the true nesting levels
    fn max_nesting_depths(chars: &[char], any_start_indicator: bool) -> Vec<usize> {
        let braille_level = BrailleLevel::from(&PreferenceManager::get().borrow().pref_to_string("Polish_BrailleLevel"));
        let mut result = Vec::new();
        let mut i = 0;
        while i < chars.len() {
            if chars[i] == '<' && (any_start_indicator || chars[i+1] == '⠆') {
                let i_start = i;
                i += 1;
                let (depths,_has_whitespace) = depth_of_indicators(chars, &mut i, any_start_indicator, braille_level);
                // For non-advanced, if non fractions are long or if a fraction has whitespace (not counting space around "/"),
                //   we use 0 which will force a longer form.
                // Otherwise, we calculate the nesting depth which is one more than all the children
                let mut new_depth = 0;
                if braille_level == BrailleLevel::Advanced ||
                   !((any_start_indicator && depths.is_empty() && i - i_start > MAX_CHARS_FOR_INTERMEDIATE) ||
                     has_whitespace_ignoring_fraction_bar(&chars[i_start..i])) {
                    new_depth = depth_from_children(&chars[i_start..i], &depths, any_start_indicator);
                }
                debug!("i_start={i_start}, i={i}, chars='{}', depths={:?}, new_depth={new_depth}",
                        chars[i_start..i].iter().copied().collect::<String>(), depths);
                result.push(new_depth);
                result.extend(depths);
            } else {
                i += 1;
            }
        }
        match braille_level {
            BrailleLevel::Beginner => {
                // if fractions, move to level 2 so they always have start/end spacing
                // otherwise, if they are all 1, leave alone, otherwise bump to 3 
                if any_start_indicator {
                    if result.iter().any(|&d| d > 1) {
                        result.iter_mut().for_each(|d| *d = 3);
                    } else {
                        result.iter_mut().for_each(|d| *d = 1);     // a simple start sign needs fillers (p. 22, p. 56)
                    }
                } else {
                    result.iter_mut().for_each(|d| *d = 2);
                }
            },
            BrailleLevel::Intermediate => {
                // change the 0's to 3's
                result.iter_mut().for_each(|depth| if *depth==0 {*depth = 3});
            },
            BrailleLevel::Advanced => {}
        }
        return result;

        /// Returns the depth of 'chars' ("<...>"), given the depths of what is in it.
        /// A fraction isn't a projector, so it isn't a level of its own unless there is another fraction in it.
        /// A projector with a fraction in it is at least compound (p. 23, p. 32).
        fn depth_from_children(chars: &[char], depths: &[usize], any_start_indicator: bool) -> usize {
            let max_depth = depths.iter().copied().max().unwrap_or(0);
            let is_simple_fraction = any_start_indicator && chars[1] == '⠆' &&
                                     !chars[2..].windows(2).any(|pair| pair == ['<', '⠆']);
            return if is_simple_fraction {max_depth.max(1)} else {max_depth + 1};
        }

        /// Recursive call that returns depths of the open and close up to the matching close.
        /// Starts at character after '<' and returns after processing '>'
        fn depth_of_indicators(chars: &[char], i: &mut usize, any_start_indicator: bool, braille_level: BrailleLevel) -> (Vec<usize>, bool) {
            // allows for ...^2 and ...^b and similar, which has coding x<.Nd>. and x<.la>. (starts first '.', ends at last '.')
            let mut result = Vec::new();
            let mut has_whitespace = false;
            while *i < chars.len() {
                match chars[*i] {
                    '<' => {
                        let i_start = *i;
                        *i += 1;
                        if any_start_indicator || chars[*i] == '⠆' {  // fraction start
                            let (depths,_has_whitespace) = depth_of_indicators(chars, i, any_start_indicator, braille_level);
                            let mut new_depth = 0;
                            if braille_level == BrailleLevel::Advanced ||
                               !((any_start_indicator && depths.is_empty() && *i - i_start > MAX_CHARS_FOR_INTERMEDIATE) ||
                                 has_whitespace_ignoring_fraction_bar(&chars[i_start..*i])) {
                                new_depth = depth_from_children(&chars[i_start..*i], &depths, any_start_indicator);
                            }
                            debug!("...i_start={i_start}, i={}, chars='{}', depths={:?}, new_depth={new_depth}",
                                    *i, chars[i_start..*i].iter().copied().collect::<String>(), depths);
                            result.push(new_depth);
                            result.extend(depths);
                        }
                    }
                    '>' => {
                        *i += 1;
                        if any_start_indicator || chars[*i] == '⠰' {  // fraction end
                            return (result, has_whitespace);
                        }
                    }
                    'W' => {
                        has_whitespace = true;
                        *i += 1;
                    }
                    _ => {
                        *i += 1;
                    }
                }
            }
            return (result, has_whitespace);
        }

        /// Returns true if there are any whitespace chars in the sequence '<...>', but ignore any around "/"
        fn has_whitespace_ignoring_fraction_bar(chars: &[char]) -> bool {
            // Don't need to worry about 'W' being first or last chars
            debug!("has_whitespace_ignoring_fraction_bar: chars='{}', answer={}", chars.iter().copied().collect::<String>(),
                    chars.iter().enumerate()
                        .any(|(i, &ch)| ch == 'W' && chars[i-1] != '/' && chars[i+1] != '/'));
            return chars.iter().enumerate()
                        .any(|(i, &ch)| ch == 'W' && chars[i-1] != '/' && chars[i+1] != '/');
        }
    }}

    /// True if this fraction (starting at `<⠆`) contains a square/nth root before its `>⠰`.
    /// Those cases use full fraction form (spaces + end indicator), cf. geometry/physics examples.
    fn fraction_contains_root(chars: &[char]) -> bool {
        let mut depth = 0usize;
        let mut i = 0;
        while i + 1 < chars.len() {
            if chars[i] == '<' && chars[i + 1] == '⠆' {
                depth += 1;
                i += 2;
            } else if chars[i] == '>' && chars[i + 1] == '⠰' {
                if depth <= 1 {
                    return false;
                }
                depth -= 1;
                i += 2;
            } else if chars[i] == '<' && (chars[i + 1] == '⠩' || chars[i + 1] == '⠌') {
                // ⠩ sqrt; ⠌ may be mroot index or superscript — only treat as root when
                // followed later by ⠩ in the same fraction (mroot pattern <⠌...>⠱<⠩)
                if chars[i + 1] == '⠩' {
                    return true;
                }
                // look ahead for mroot: <⠌ ... >⠱ <⠩
                let rest = &chars[i + 2..];
                if let Some(close) = rest.iter().position(|&c| c == '>') &&
                   rest[close + 1..].starts_with(&['⠱', '<', '⠩']) {
                    return true;
                }
                i += 2;
            } else {
                i += 1;
            }
        }
        false
    }

    /// Whitespace in the numerator at the fraction's own baseline (not inside a nested
    /// root/script, and not the spaces around `/`). Used with roots to select full form
    /// (physics/geometry) without forcing it for `\sqrt{…}/\sqrt{…}` or `\sqrt{3x+2}/(3x+2)`.
    fn fraction_numerator_has_baseline_whitespace(chars: &[char]) -> bool {
        // chars starts at `<⠆`
        if chars.len() < 2 || chars[0] != '<' || chars[1] != '⠆' {
            return false;
        }
        let mut projector_nesting = 1usize; // the fraction itself
        let mut i = 2;
        while i + 1 < chars.len() {
            if chars[i] == '/' && projector_nesting == 1 {
                return false; // reached bar with no baseline blank in numerator
            }
            if chars[i] == '<' {
                projector_nesting += 1;
                i += 2;
            } else if chars[i] == '>' {
                projector_nesting = projector_nesting.saturating_sub(1);
                i += 2;
            } else if (chars[i] == 'W' || chars[i] == 'w') && projector_nesting == 1 {
                let prev = if i > 0 { chars[i - 1] } else { '\0' };
                let next = chars[i + 1];
                // spaces around the fraction bar don't count (short form drops them)
                if prev != '/' && next != '/' {
                    return true;
                }
                i += 1;
            } else {
                i += 1;
            }
        }
        false
    }

    /// Return true if 'chars' ends with a unit (maybe with an exponent) and a fraction bar.
    /// The spec doesn't repeat the unit sign after the bar: "m/s²" is "⠻⠍⠳⠎⠬⠆" (p. 69, p. 74, p. 75, p. 76)
    fn is_after_unit_and_fraction_bar(chars: &[char]) -> bool {
        let Some(i_bar) = chars.iter().rposition(|&ch| ch != 'W') else {return false;};
        let Some(mut i_end) = chars[..i_bar].iter().rposition(|&ch| ch != 'W') else {return false;};
        if i_end > 0 && chars[i_end-1] == '>' {     // skip the exponent ("<⠬...>⠱")
            match chars[..i_end].iter().rposition(|&ch| ch == '<') {
                Some(i_start) if i_start > 0 => i_end = i_start - 1,
                _ => return false,
            }
        }
        return chars[i_bar] == '/' && chars[i_end] == 'u';
    }

    /// Count letter/number atoms in a fraction numerator stream (mode letter + cell).
    /// A run of `N`/`n` (e.g. decimal `1,6` → `N⠁N⠂N⠋`) counts as one atom so that
    /// "long numerator" (p27) is not tripped by decimal commas (p28_3).
    /// A script that is a whole number (lowered digits, so it starts with `n`) isn't counted: T₁-T₂ (p61, p66) and
    /// v₀ᵧ² (p67) are short, but 3a+2b (p27) is long.
    /// The spec doesn't define "long". The Polish team said that it is more than 3 letters or numbers (`LONG_NUMERATOR`).
    /// Not counting scripts is a guess that fits the examples.
    fn count_fraction_numerator_atoms(chars: &[char]) -> usize {
        let mut i = 0;
        let mut count = 0;
        while i < chars.len() {
            match chars[i] {
                'l' | 'L' | 'g' | 'G' | 'f' | 'U' | '𝐿' | '𝔹' | 'B' | 'I' | 's' | 'D' | '𝒍' => {
                    count += 1;
                    i += if i + 1 < chars.len() { 2 } else { 1 };
                }
                'N' | 'n' => {
                    if chars[i] == 'N' {
                        count += 1;
                    }
                    while i < chars.len() && (chars[i] == 'N' || chars[i] == 'n') {
                        i += if i + 1 < chars.len() { 2 } else { 1 };
                    }
                }
                _ => {
                    i += 1;
                }
            }
        }
        count
    }

    /// Return a vector whose ith entry is the length of the ith fraction (not including the <⠆ and >⠰)
    #[allow(dead_code)]
    fn find_fraction_lengths_stack(chars: &[char]) -> Vec<usize> {
        let mut stack: Vec<usize> = Vec::new();
        let mut results: Vec<(usize, usize)> = Vec::new(); // (start_index, length)
        let mut i = 0;

        while i < chars.len() - 1 {
            let ch = chars[i];
            if ch == '<' && chars[i + 1] == '⠆' {
                stack.push(i);
                i += 2;
            } else if ch == '>' && chars[i + 1] == '⠰' {
                if let Some(start_index) = stack.pop() {
                    let length = i - start_index;
                    results.push((start_index, length));
                }
                i += 2;
            } else {
                i += 1;
            }
        }

        // Sort results by the order of opening "<:" markers
        results.sort_by_key(|&(start, _)| start);
        return results.into_iter().map(|(_, len)| len).collect();
    }

static SWEDISH_INDICATOR_REPLACEMENTS: phf::Map<&str, &str> = phf_map! {
    // FIX: this needs cleaning up -- not all of these are used
    "S" => "XXX",    // sans-serif -- from prefs
    "B" => "⠨",     // bold
    "𝔹" => "XXX",     // blackboard -- from prefs
    "T" => "⠈",     // script
    "I" => "⠨",     // italic -- used for digits (not math letters)
    "R" => "",      // roman
    "1" => "⠱",     // Grade 1 symbol (used for number followed by a letter)
    "L" => "",     // Letter left in to assist in locating letters
    "D" => "XXX",     // German (Deutsche) -- from prefs
    "G" => "⠰",     // Greek
    "V" => "XXX",    // Greek Variants
    // "H" => "⠠⠠",    // Hebrew
    // "U" => "⠈⠈",    // Russian
    "C" => "⠠",      // capital
    "𝑐" => "",       // second or latter braille cell of a capital letter
    "𝐶" => "⠠",      // capital that never should get word indicator (from chemical element)
    "N" => "⠼",     // number indicator
    "t" => "⠱",     // shape terminator
    "W" => "⠀",     // whitespace"
    "𝐖"=> "⠀",     // whitespace
    "w" => "⠀",     // whitespace after function name
    "s" => "",     // typeface single char indicator
    "e" => "",     // typeface & capital terminator 
    "E" => "⠱",     // empty base -- see index of radical
    "o" => "",       // flag that what follows is an open indicator (used for standing alone rule)
    "c" => "",     // flag that what follows is an close indicator (used for standing alone rule)
    "b" => "",       // flag that what follows is an open or close indicator (used for standing alone rule)
    "," => "⠂",     // comma
    "." => "⠲",     // period
    "-" => "-",     // hyphen
    "—" => "⠠⠤",   // normal dash (2014) -- assume all normal dashes are unified here [RUEB appendix 3]
    "―" => "⠐⠠⠤",  // long dash (2015) -- assume all long dashes are unified here [RUEB appendix 3]
    "#" => "",      // signals end of script

};


static FINNISH_INDICATOR_REPLACEMENTS: phf::Map<&str, &str> = phf_map! {
    // FIX: this needs cleaning up -- not all of these are used
    "S" => "XXX",    // sans-serif -- from prefs
    "B" => "⠨",     // bold
    "𝔹" => "XXX",     // blackboard -- from prefs
    "T" => "⠈",     // script
    "I" => "⠨",     // italic
    "R" => "",      // roman
    "E" => "⠰",     // English
    "1" => "⠀",     // Grade 1 symbol (used for number followed by a letter)
    "L" => "",     // Letter left in to assist in locating letters
    "D" => "XXX",     // German (Deutsche) -- from prefs
    "G" => "⠨",     // lowercase Greek (uppercase is handled with "CG" replacement below)
    "V" => "XXX",    // Greek Variants
    // "H" => "⠠⠠",    // Hebrew
    // "U" => "⠈⠈",    // Russian
    "C" => "⠠",      // capital
    "𝑐" => "",       // second or latter braille cell of a capital letter
    "𝐶" => "⠠",      // capital that never should get whitespace in front (from chemical element)
    "N" => "⠼",     // number indicator
    "n" => "",     // number indicator for drop numbers (special case with close parens)
    "t" => "⠱",     // shape terminator
    "W" => "⠀",     // whitespace"
    "𝐖"=> "⠀ ⠀",     // doubled whitespace (don't want collapsed to a single whitespace --add a regular space in between and remove it later)
    "s" => "⠆",     // typeface single char indicator
    "w" => "",     // typeface word indicator
    "e" => "",     // typeface & capital terminator 
    "," => "⠂",     // comma
    "." => "⠲",     // period
    "-" => "-",     // hyphen
    "—" => "⠠⠤",   // normal dash (2014) -- assume all normal dashes are unified here [RUEB appendix 3]
    "―" => "⠐⠠⠤",  // long dash (2015) -- assume all long dashes are unified here [RUEB appendix 3]
    "(" => "⠦",     // Not really needed, but done for consistency with ")"
    ")" => "⠴",     // Needed for rules with drop numbers to avoid mistaking for dropped 0, also for whitespace removal
    "{" => "⠫",     // Not really needed, but done for consistency with "}"
    "}" => "⠻",     // for whitespace removal
    "[" => "⠷",     // Not really needed, but done for consistency with "]"
    "]" => "⠾",     // for whitespace removal
    "〘" => "⠣",    // used for divided by
    "〙" => "⠜",    // used for multiplied by
    "⸨ " => "⠦",    // parenthesis only if the contents contains whitespace
    "⸩" => "⠴",     // end parenthesis only if the contents contains whitespace
    "↗" => "⠬",     // superscript
    "↘" => "⠡",     // subscript
    "↑" => "⠔",     // overscript
    "↓" => "⠢",     // underscript
    "|" => "⠸",    // vertical bar
    "#" => "⠼",      // start of fraction in numeric fraction
    "p" => "⠠",      // separator (used before punctuation or before parens following a drop number; also next char is not a number)
    "Z" => "⠐",     // signals end of index of root, integrand/lim from function ("zone change")

};

fn finnish_cleanup(pref_manager: Ref<PreferenceManager>, raw_braille: String) -> String {
    // don't include '𝐖' (special cased below)
    static REPLACE_INDICATORS: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"([SB𝔹TIREDGVHUP𝐏C𝐶LlMmb↗↘↑↓|Nn𝑁W𝐖w#pZ,(){}\[\]〘〙⸨⸩])").unwrap());
    // Numbers need to end with a space, but sometimes there is one there for other reasons
    // Not sure if this is correct -- awaiting reply concerning extend of Greek run. This assumes a single char
    static ADD_SPACE_AFTER_GREEK: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(GL.)[^W↗↘↑↓]").unwrap());
    static ADD_SEPARATOR_AFTER_DROP_NUMBER_: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"([n].)\)").unwrap());

    static REMOVE_UNNEEDED_SPACE_AROUND_MULTIPLIED_BY: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"W?〙W(N.)").unwrap());
    static REMOVE_UNNEEDED_SPACE_AROUND_DIVIDED_BY: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"([nN].)W〘").unwrap());

    // Numbers typically end with a space, but sometimes not (captured by the following regexes)
    // Ellipsis at the end of a number are treated as being part of the number (in match, we don't add whitespace)
    // ⠯ is a binomial fraction -- based on the test, whitespace is not needed before it
    static REMOVE_UNNEEDED_SPACE_BEFORE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"[W𝐖]([n𝐶#↗↘↑↓⠯Z)⸩}\]|,])").unwrap());
    static REMOVE_UNNEEDED_SPACE_AFTER: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"([Z\(⸨\[])W").unwrap());

    debug!("finnish_cleanup: start={}", raw_braille);
    let result = ADD_SPACE_AFTER_GREEK.replace_all(&raw_braille, "${1}W");
    let result = REMOVE_UNNEEDED_SPACE_AROUND_MULTIPLIED_BY.replace_all(&result, "〙${1}");
    let result = REMOVE_UNNEEDED_SPACE_AROUND_DIVIDED_BY.replace_all(&result, "${1}〘");

    // We need to remove spaces before checking if grouping is needed
    // But that might introduce more cases where grouping is needed, so we need to check again after groupin
    let result = REMOVE_UNNEEDED_SPACE_AFTER.replace_all(&result, "${1}");
    let result = REMOVE_UNNEEDED_SPACE_BEFORE.replace_all(&result, "$1");
    debug!("   before opt grouping={}", result);
    let result = finnish_handle_optional_grouping(&result);
    let result = REMOVE_UNNEEDED_SPACE_AFTER.replace_all(&result, "${1}");
    let result = REMOVE_UNNEEDED_SPACE_BEFORE.replace_all(&result, "$1");
    debug!("    after opt grouping={}", result);

    // this needs to be after dealing with optional parens
    let result = ADD_SEPARATOR_AFTER_DROP_NUMBER_.replace_all(&result, "${1}p)");
    let result = result.replace("CG", "⠸");

    // debug!("   after typeface/caps={}", &result);

    // these typeforms need to get pulled from user-prefs as they are transcriber-defined
    let double_struck = pref_manager.pref_to_string("Finnish_DoubleStruck");
    let sans_serif = pref_manager.pref_to_string("Finnish_SansSerif");
    let fraktur = pref_manager.pref_to_string("Finnish_Fraktur");
    let greek_variant = pref_manager.pref_to_string("Finnish_GreekVariant");

    // This reuses the code just for getting rid of unnecessary "L"s and "N"s
    let result = remove_unneeded_mode_changes(&result, UEB_Mode::Grade1, UEB_Duration::Passage);
    debug!("   remove mode changes={}", result);


    let result = REPLACE_INDICATORS.replace_all(&result, |cap: &Captures| {
        let matched_char = &cap[0];
        match matched_char {
            "𝔹" => &double_struck,
            "S" => &sans_serif,
            "D" => &fraktur,
            "V" => &greek_variant,
            _ => match FINNISH_INDICATOR_REPLACEMENTS.get(matched_char) {
                None => {error!("REPLACE_INDICATORS and FINISH_INDICATOR_REPLACEMENTS are not in sync: missing '{}'", matched_char); ""},
                Some(&ch) => ch,
            },
        }
    });

    // Remove unicode blanks at start and end -- do this after the substitutions because ',' introduces spaces (also zone end)
    let result = result.trim_start_matches('⠀').trim_end_matches(['⠀', '⠐']);
    debug!("            after trim={}", result);
    let result = COLLAPSE_SPACES.replace_all(result, "⠀");
    // hack for "|:" which requires a double space
    return result.replace(" ","");
}

/// Resolve optional grouping markers `⸨`…`⸩` from Finnish rules before indicator replacement.
/// They aren't needed around bracketing chars or if the contents does not contain whitespace ('W' or '𝐖')
fn finnish_handle_optional_grouping(braille: &str) -> String {
    const START: char = '⸨';
    const END: char = '⸩';
    let mut result = braille.to_string();
    loop {
        let next = finnish_handle_optional_grouping_pass(&result);
        if next == result {
            return next;
        }
        result = next;
    }

    /// Performs one pass of handling Finnish grouping markers (`⸨...⸩`), possibly inserting parentheses.
    fn finnish_handle_optional_grouping_pass(braille: &str) -> String {
        let mut out = String::with_capacity(braille.len());
        let mut rest = braille;
        while let Some(i) = rest.find(START) {
            out.push_str(&rest[..i]);
            rest = &rest[i + START.len_utf8()..];
            match finnish_find_matching_end(rest) {
                None => {
                    out.push(START);
                    out.push_str(rest);
                    return out;
                }
                Some(j) => {
                    let inner = &rest[..j];
                    rest = &rest[j + END.len_utf8()..];
                    if (inner.contains('W') || inner.contains('𝐖')) &&
                        !finnish_inner_has_edge_grouping(inner) &&
                        !finnish_is_already_grouped(&out, rest)
                    {
                        out.push('(');
                        out.push_str(inner);
                        out.push(')');
                    } else {
                        out.push_str(inner);
                    }
                }
            }
        }
        out.push_str(rest);
        return out;
    }
    
    /// Index in `rest` of the `⸩` that closes the `⸨` at the start of `rest` (nested pairs supported).
    fn finnish_find_matching_end(rest: &str) -> Option<usize> {
        let mut nested = 0usize;
        for (i, ch) in rest.char_indices() {
            if ch == START {
                nested += 1;
            } else if ch == END {
                if nested == 0 {
                    return Some(i);
                }
                nested -= 1;
            }
        }
        return None;
    }
    
    fn finnish_inner_has_edge_grouping(inner: &str) -> bool {
        return match (inner.chars().next(), inner.chars().last()) {
            (Some(first), Some(last)) => finnish_grouping_pair_matches(first, last),
            _ => false,
        };
    }
    
    fn finnish_is_already_grouped(before: &str, after: &str) -> bool {
        let (Some(open), Some(close)) = (before.chars().last(), after.chars().next()) else {
            return false;
        };
        return finnish_grouping_pair_matches(open, close);
    }

    fn finnish_grouping_pair_matches(open: char, close: char) -> bool {
        matches!((open, close), ('(', ')') | ('[', ']') | ('{', '}'))
    }
}


fn swedish_cleanup(pref_manager: Ref<PreferenceManager>, raw_braille: String) -> String {
    // FIX: need to implement this -- this is just a copy of the Vietnam code
    // Empty bases are ok if they follow whitespace
    static EMPTY_BASE: Lazy<Regex> = lazy_regex!(r"(^|[W𝐖w])E");
    // debug!("swedish_cleanup: start={}", raw_braille);
    // Swedish has the Greek indicator before the capital indicator (math spec 2.2). This is also used for ∑ and ∏ (9.5).
    let result = typeface_to_word_mode(&raw_braille.replace("CG", "GC"));
    let result = capitals_to_word_mode(&result);

    // debug!("   after typeface/caps={}", &result);

    // these typeforms need to get pulled from user-prefs as they are transcriber-defined (Swedish reuses the Vietnam prefs)
    let typeforms = UserTypeforms::from_prefs(&pref_manager, "Vietnam");

    // This reuses the code just for getting rid of unnecessary "L"s and "N"s
    let result = remove_unneeded_mode_changes(&result, UEB_Mode::Grade1, UEB_Duration::Passage);
    // debug!("   after removing mode changes={}", &result);


    let result = EMPTY_BASE.replace_all(&result, "$1");
    let result = apply_indicator_replacements(&result, &REPLACE_INDICATORS, &SWEDISH_INDICATOR_REPLACEMENTS,
        "SWEDISH_INDICATOR_REPLACEMENTS", &typeforms);

    // Remove unicode blanks at start and end -- do this after the substitutions because ',' introduces spaces
    // let result = result.trim_start_matches('⠀').trim_end_matches('⠀');
    let result = COLLAPSE_SPACES.replace_all(&result, "⠀");
   
    return result.to_string();
}

static FRENCH_INDICATOR_REPLACEMENTS: phf::Map<&str, &str> = phf_map! {
    // Keys match indicator chars emitted by French unicode.yaml, unicode-full.yaml, and French_Rules.yaml
    "S" => "⠸",     // sans-serif -- the general code uses the same indicator for all changes of typeface
    "B" => "⠸",     // bold
    "𝔹" => "⠨",     // blackboard
    "T" => "⠈",     // script
    "I" => "⠸",     // italic
    "1" => "",     // Grade 1 symbol (used for number followed by a letter, but irrelevant for French, but generated by UEB cleanup)
    "L" => "",     // Letter left in to assist in locating letters
    "D" => "⠸",     // German (Deutsche) -- see sans-serif
    "G" => "⠘",     // Greek
    "H" => "⠘⠘",     // Hebrew
    "C" => "⠨",      // capital
    "𝐶" => "⠨",      // capital that never should get whitespace in front (from chemical element)
    "N" => "",     // number indicator
    "W" => "⠀",     // whitespace"
    "s" => "⠆",     // typeface single char indicator
    "o" => "⠰",     // Opening group indicator
    "c" => "⠆",     // Closing group indicator
    "b" => "⠰",     // Optional opening group indicator
    "e" => "⠆",     // Optional closing group indicator
    ";" => "⠆",     // Need to be able to detect ';' and potentially add dot-6 (see 7° Ponctuations)
    "P" => "⠠⠄",     // Math modifier and code change indicator
};

/// Remove optional group indicators `b`/`e` when not needed; promote to mandatory `o`/`c` when they are.
/// Optional pairs nest like parentheses. Resolve outer pairs before inner ones.
/// A pair is kept when its content ends with a letter/number (`L`/`N` + braille) before `e`, and a
/// letter/number follows the next `b` (or directly) after `e`.
/// Because it fits in the algorithm, dealing with ';' (need to add dot-6 if inside of a block) is also handled
fn remove_optional_group_indicators(braille: &str) -> String {
    let chars: Vec<char> = braille.chars().collect();
    let mut stack: Vec<usize> = Vec::new();
    let mut pairs: Vec<(usize, usize)> = Vec::new();

    for (i, &ch) in chars.iter().enumerate() {
        if ch == 'b' {
            stack.push(i);
        } else if ch == 'e' && let Some(b_idx) = stack.pop() {
            pairs.push((b_idx, i));
        }
    }

    let mut convert_to_oc = vec![false; chars.len()];
    let mut remove = vec![false; chars.len()];

    for (b_idx, e_idx) in pairs.into_iter().rev() {
        let needed = letter_or_number_before_e(b_idx, e_idx, &chars, &remove, &convert_to_oc)
            && letter_or_number_after_b(e_idx, &chars, &remove, &convert_to_oc);
        if needed {
            convert_to_oc[b_idx] = true;
            convert_to_oc[e_idx] = true;
        } else {
            remove[b_idx] = true;
            remove[e_idx] = true;
        }
    }

    // 7° Ponctuations: when the formula contains any block symbols (start/end of block, dots 5-6 /
    // dots 2-3), a ';' is preceded by dot-6 so it isn't confused with the end-of-block indicator
    // (which is also dots 2-3). This applies to every ';' in the formula, not just those nested
    // inside a block. Blocks in the output are the surviving 'o'/'c' (literal or converted b/e).
    let has_block = convert_to_oc.iter().any(|&converted| converted)
        || chars.iter().zip(remove.iter()).any(|(&ch, &removed)| !removed && (ch == 'o' || ch == 'c'));

    let mut result = String::with_capacity(braille.len());
    for (i, &ch) in chars.iter().enumerate() {
        if remove[i] {
            continue;
        }
        // A ';' gets a leading dot-6; the dots-23 itself comes from the ';' -> "⠆" mapping in
        // FRENCH_INDICATOR_REPLACEMENTS.
        if ch == ';' && has_block {
            result.push('⠠');
        }
        if convert_to_oc[i] {
            result.push(if ch == 'b' { 'o' } else { 'c' });
        } else {
            result.push(ch);
        }
    }
    return result;
}

fn is_letter_or_number_start(chars: &[char], i: usize, remove: &[bool]) -> bool {
    if i + 1 >= chars.len() || remove[i] {
        return false;
    }
    if chars[i] != 'L' && chars[i] != 'N' {
        return false;
    }
    return !remove[i + 1] && !is_optional_group_or_mode_marker(chars[i + 1]);
}

fn is_optional_group_or_mode_marker(ch: char) -> bool {
    return matches!(ch, 'b' | 'e' | 'o' | 'c' | 'L' | 'N' | 'W' | 'P' | 'C' | '1' | '#');
}

fn letter_or_number_before_e(
    b_idx: usize,
    e_idx: usize,
    chars: &[char],
    remove: &[bool],
    convert_to_oc: &[bool],
) -> bool {
    let mut i = e_idx;
    while i > b_idx {
        i -= 1;
        if remove[i] {
            continue;
        }
        if chars[i] == 'e' && !convert_to_oc[i] {
            continue;
        }
        if chars[i] == 'e' && convert_to_oc[i] {
            continue;
        }
        if chars[i] == 'L' || chars[i] == 'N' {
            return true;
        }
        if i > b_idx {
            let mut j = i;
            loop {
                if j <= b_idx {
                    return false;
                }
                j -= 1;
                if remove[j] {
                    continue;
                }
                if chars[j] == 'e' && !convert_to_oc[j] {
                    continue;
                }
                if chars[j] == 'e' && convert_to_oc[j] {
                    continue;
                }
                return chars[j] == 'L' || chars[j] == 'N';
            }
        }
        return false;
    }
    return false;
}

fn letter_or_number_after_b(
    e_idx: usize,
    chars: &[char],
    remove: &[bool],
    convert_to_oc: &[bool],
) -> bool {
    let mut i = e_idx + 1;
    while i < chars.len() {
        if remove[i] {
            i += 1;
            continue;
        }
        if chars[i] == 'e' && convert_to_oc[i] {
            i += 1;
            continue;
        }
        if chars[i] == 'b' {
            return is_letter_or_number_start(chars, i + 1, remove);
        }
        return is_letter_or_number_start(chars, i, remove);
    }
    return false;
}

fn french_cleanup(_pref_manager: Ref<PreferenceManager>, raw_braille: String) -> String {
    // FIX: need to implement this -- this is just a copy of the Vietnam code
    static SAME_TYPEFORM_INDICATOR: Lazy<Regex> = lazy_regex!(r"[SBID]{2,}");
    static REPLACE_INDICATORS: Lazy<Regex> = lazy_regex!(r"([1SB𝔹TILDGHC𝐶NWscocbe;])");
    debug!("french_cleanup: start={}", raw_braille);
    // let result = typeface_to_word_mode(&raw_braille);
    // let result = capitals_to_word_mode(&result);

    let result = remove_optional_group_indicators(&raw_braille);
    // check to see if math modifier and code change indicator are needed at start (p8)
    let result = if let Some(stripped) = result.strip_prefix('P') {
        let prefix = if result.contains('o') { "⠠⠄" } else { "⠠" };
        let mut new_string = String::with_capacity(stripped.len() + prefix.len());
        new_string.push_str(prefix);
        new_string.push_str(stripped);
        new_string
    } else {
        result
    };

    // This reuses the code just for getting rid of unnecessary "L"s and "N"s
    let result = remove_unneeded_mode_changes(&result, UEB_Mode::Grade1, UEB_Duration::Passage);
    debug!("   after removing mode changes={}", result);

    // remove any grouping pair at the start or end -- we ensure they are a pair but making sure there is no "o" inside the string
    let result = if result.starts_with('o') && result.ends_with('c') && !result[1..result.len() - 1].contains('o') {
        // Remove the first and last characters by slicing
        &result[1..result.len() - 1]
    } else {
        &result
    };

    // Bold, italic, sans-serif, and Fraktur all have the same indicator. It is only used once (e.g., for bold Fraktur).
    let result = SAME_TYPEFORM_INDICATOR.replace_all(result, "B");
    let result: Cow<'_, str> = REPLACE_INDICATORS.replace_all(&result, |cap: &Captures| {
        match FRENCH_INDICATOR_REPLACEMENTS.get(&cap[0]) {
                None => {error!("REPLACE_INDICATORS and FRENCH_INDICATOR_REPLACEMENTS are not in sync: missing '{}'", &cap[0]); ""},
                Some(&ch) => ch,
        }
    });

    // Remove unicode blanks at start and end -- do this after the substitutions because ',' introduces spaces
    // let result = result.trim_start_matches('⠀').trim_end_matches('⠀');
    let result = COLLAPSE_SPACES.replace_all(&result, "⠀");
   
    return result.to_string();
}

fn russian_cleanup(_pref_manager: Ref<PreferenceManager>, raw_braille: String) -> String {
    static REPLACE_INDICATORS: Lazy<Regex> = lazy_regex!(r"([LNW#])");
    static COLLAPSE_SPACES: Lazy<Regex> = lazy_regex!(r"⠀+");
    static PERIODIC_DECIMAL_NUM_INDICATOR: Lazy<Regex> = lazy_regex!(r"(N[⠚⠁⠃⠉⠙⠑⠋⠛⠓⠊]+⠂[⠚⠁⠃⠉⠙⠑⠋⠛⠓⠊]*⠣)N([⠚⠁⠃⠉⠙⠑⠋⠛⠓⠊]+⠜)");

    let mut raw_braille_without_repeated_number_indicators = String::with_capacity(raw_braille.len());
    let mut previous_char_was_digit = false;
    for ch in raw_braille.chars() {
        if ch == 'N' && previous_char_was_digit {
            previous_char_was_digit = false;
            continue;
        }
        raw_braille_without_repeated_number_indicators.push(ch);
        if ch != '𝒢' {
            previous_char_was_digit = matches!(ch, '⠚' | '⠁' | '⠃' | '⠉' | '⠙' | '⠑' | '⠋' | '⠛' | '⠓' | '⠊');
        }
    }

    let raw_braille_without_periodic_number_indicator = PERIODIC_DECIMAL_NUM_INDICATOR
        .replace_all(&raw_braille_without_repeated_number_indicators, "$1$2");
    let result = add_russian_typeform_indicators(&raw_braille_without_periodic_number_indicator);
    let result = add_russian_alphabet_indicators(&result);
    let result = REPLACE_INDICATORS.replace_all(&result, |cap: &Captures| {
        match &cap[0] {
            "C" => "⠨",
            "L" => "",
            "N" => "⠼",
            "W" => "⠀",
            "#" => "",
            _ => "",
        }
    });
    let result = result.replace("⠠⠙⠊⠧", "⠫⠙⠊⠧")
                       .replace('𝒢', "⠄");
    return COLLAPSE_SPACES.replace_all(&result, "⠀")
                          .trim_matches('⠀')
                          .to_string();

    fn add_russian_typeform_indicators(raw_braille: &str) -> String {
        let mut result = String::with_capacity(raw_braille.len());
        let mut active_typeforms: Vec<char> = Vec::with_capacity(2);
        let mut pending_typeforms: Vec<char> = Vec::with_capacity(2);
        let mut previous_was_capital_marker = false;

        for ch in raw_braille.chars() {
            if is_russian_typeform_marker(ch) {
                if !pending_typeforms.contains(&ch) {
                    pending_typeforms.push(ch);
                }
                previous_was_capital_marker = false;
                continue;
            }
            if matches!(ch, 's' | 'w' | 'e') && (!pending_typeforms.is_empty() || !active_typeforms.is_empty()) {
                continue;
            }

            if is_russian_token_start(ch) {
                if !previous_was_capital_marker {
                    close_inactive_typeforms(&mut result, &mut active_typeforms, &pending_typeforms);
                }
                for &typeform in &pending_typeforms {
                    if !active_typeforms.contains(&typeform) {
                        result.push_str(russian_typeform_indicator(typeform));
                        active_typeforms.push(typeform);
                    }
                }
                pending_typeforms.clear();
            } else if !pending_typeforms.is_empty() {
                close_inactive_typeforms(&mut result, &mut active_typeforms, &pending_typeforms);
                for &typeform in &pending_typeforms {
                    if !active_typeforms.contains(&typeform) {
                        result.push_str(russian_typeform_indicator(typeform));
                        result.push_str(russian_typeform_indicator(typeform));
                    }
                }
                pending_typeforms.clear();
            } else if !active_typeforms.is_empty() && !is_russian_token_body(ch) {
                close_all_typeforms(&mut result, &mut active_typeforms);
            }

            result.push(ch);
            previous_was_capital_marker = ch == 'C';
        }

        close_all_typeforms(&mut result, &mut active_typeforms);
        return result;
    }

    fn is_russian_typeform_marker(ch: char) -> bool {
        matches!(ch, 'B' | 'I' | 'T' | 'D' | 'S' | '𝔹')
    }

    fn is_russian_token_start(ch: char) -> bool {
        matches!(ch, 'l' | 'u' | 'g' | 'v' | 'L' | 'N' | 'C')
    }

    fn is_russian_token_body(ch: char) -> bool {
        ('\u{2801}'..='\u{28ff}').contains(&ch)
    }

    fn close_inactive_typeforms(result: &mut String, active_typeforms: &mut Vec<char>, pending_typeforms: &[char]) {
        let mut i = active_typeforms.len();
        while i > 0 {
            i -= 1;
            if !pending_typeforms.contains(&active_typeforms[i]) {
                let typeform = active_typeforms.remove(i);
                result.push_str(russian_typeform_indicator(typeform));
            }
        }
    }

    fn close_all_typeforms(result: &mut String, active_typeforms: &mut Vec<char>) {
        while let Some(typeform) = active_typeforms.pop() {
            result.push_str(russian_typeform_indicator(typeform));
        }
    }

    fn russian_typeform_indicator(typeform: char) -> &'static str {
        match typeform {
            'B' => "⠻",                         // Russian bold indicator, dots 12456.
            'I' | 'T' | 'D' | 'S' | '𝔹' => "⠸", // Russian typeform indicator, dots 456.
            _ => "",
        }
    }

    fn add_russian_alphabet_indicators(raw_braille: &str) -> String {
        let mut result = String::with_capacity(raw_braille.len());
        let mut alphabet_mode = None;
        let mut capital_marker_pending = false;
        for ch in raw_braille.chars() {
            match ch {
                'C' => {
                    if alphabet_mode != Some('u') {
                        result.push('⠨');
                        alphabet_mode = Some('u');
                    }
                    capital_marker_pending = true;
                },
                'l' if capital_marker_pending => {
                    capital_marker_pending = false;
                },
                'l' | 'u' | 'g' | 'v' => {
                    capital_marker_pending = false;
                    if alphabet_mode != Some(ch) {
                        result.push_str(match ch {
                            'l' => "⠠",  // Latin lowercase: dots 6
                            'u' => "⠨",  // Latin uppercase: dots 4-6
                            'g' => "⠰",  // Greek lowercase: dots 5-6
                            'v' => "⠸",  // Greek uppercase: dots 4-5-6
                            _ => unreachable!(),
                        });
                        alphabet_mode = Some(ch);
                    }
                },
                'N' | '#' => {
                    capital_marker_pending = false;
                    alphabet_mode = None;
                    result.push(ch);
                },
                _ => {
                    capital_marker_pending = false;
                    result.push(ch);
                },
            }
        }
        return result;
    }
}

/// Page numbers are from 数学・情報処理点字表記解説 2019年版 (Braille Authority of Japan).
/// The input uses the marker chars listed at the start of Japanese/unicode.yaml and Japanese/Japanese_Rules.yaml.
fn japanese_cleanup(_pref_manager: Ref<PreferenceManager>, raw_braille: String) -> String {
    let raw_braille = mark_unknown_chars(&raw_braille.replace("KJ", ""));    // one word can be split into several leaves
    let raw_braille = mark_units(&join_names_of_points(&clean_japanese_words(&raw_braille)));
    let mut result = String::with_capacity(raw_braille.len());
    let mut needs_two_spaces = false;       // the last expression has a space in it, or it is '∴' or '∵' (p. 7, 65)
    for expression in raw_braille.split('X') {
        let expression = clean_expression(expression);
        if expression.is_empty() {
            continue;
        }
        let plain = expression.chars().map(unhighlight).collect::<String>();
        let is_connective = plain == "⠌⠄" || plain == "⠡⠁";
        if !result.is_empty() {
            result.push_str(if needs_two_spaces || is_connective {"⠀⠀"} else {"⠀"});
        }
        result.push_str(&expression);
        needs_two_spaces = is_connective || plain.contains('⠀');
    }
    return result;

    /// Translate the marker chars in one expression.
    fn clean_expression(raw_braille: &str) -> String {
        let mut result = String::with_capacity(raw_braille.len());
        let mut in_number = false;          // the last cell is part of a number that the next digit continues
        let mut after_number = false;       // the last cell is part of a number
        let mut starts_with_number = false;
        let mut chars = raw_braille.chars().peekable();
        while let Some(ch) = chars.next() {
            match ch {
                '#' => in_number = false,
                'N' => {
                    if !in_number {
                        starts_with_number |= result.is_empty();
                        result.push('⠼');
                    }
                    if let Some(digit) = chars.next() {
                        result.push(digit);
                    }
                    (in_number, after_number) = (true, true);
                },
                'L' => {
                    // a-j are also the digits, so after a number they need an indicator (p. 15)
                    if after_number && chars.peek().is_some_and(|&letter| is_digit_cell(letter)) {
                        result.push('⠰');
                    }
                    if let Some(letter) = chars.next() {
                        result.push(letter);
                    }
                    (in_number, after_number) = (false, false);
                },
                'u' => {
                    // one indicator between a number and a-j would mean a letter on the baseline (p. 37)
                    let mut rest = chars.clone();
                    if after_number && rest.next() == Some('L') && rest.next().is_some_and(is_digit_cell) {
                        result.push('⠰');
                    }
                    result.push('⠰');
                    (in_number, after_number) = (false, false);
                },
                'C' | 'G' => {
                    // Greek letters have one indicator for both "Greek" and "capital" (p. 16)
                    result.push(match ch {
                        'C' if chars.peek() == Some(&'G') => { chars.next(); '⠨' },
                        'C' => '⠠',
                        _ => '⠈',
                    });
                    (in_number, after_number) = (false, false);
                    if chars.peek() == Some(&'L') {
                        chars.next();
                    }
                },
                'd' => {
                    // the degree sign ends in a letter, so a letter after it needs a separator (p. 60)
                    if chars.peek() == Some(&'L') {
                        result.push('⠄');
                    }
                },
                'J' | 'K' => {                      // start and end of Japanese words
                    result.push('⠶');
                    (in_number, after_number) = (false, false);
                },
                _ => {
                    result.push(if ch == 'W' {'⠀'} else {ch});
                    (in_number, after_number) = (false, false);
                },
            }
        }
        let result = result.trim_matches('⠀');
        // an expression starts with an indicator unless it starts with a number (p. 22); signs that stand alone aren't expressions (p. 52, 65)
        let plain = result.chars().map(unhighlight).collect::<String>();
        if starts_with_number || matches!(plain.as_str(), "" | "⠌⠄" | "⠡⠁" | "⠂⠂⠂") {
            return result.to_string();
        }
        return format!("⠰{result}");
    }

    /// Do 'Regex::replace_all' on the braille without the navigation highlight (dots 7-8).
    /// 'replacement' gets the same part of the highlighted braille. That works because adding dots doesn't change the length of a char.
    fn replace_ignoring_highlight(re: &Regex, raw_braille: &str, replacement: impl Fn(&Captures, &dyn Fn(&str) -> String) -> String) -> String {
        let plain = raw_braille.chars().map(unhighlight).collect::<String>();
        let mut result = String::with_capacity(raw_braille.len());
        let mut end = 0;
        for cap in re.captures_iter(&plain) {
            let whole_match = cap.get(0).unwrap();      // group 0 always exists
            result.push_str(&raw_braille[end..whole_match.start()]);
            result.push_str(&replacement(&cap, &|name| cap.name(name).map_or("", |part| &raw_braille[part.range()]).to_string()));
            end = whole_match.end();
        }
        result.push_str(&raw_braille[end..]);
        return result;
    }

    /// Join the kana, letters and digits in Japanese words, 'J' ... 'K' (p. 6, 21). The marker chars are listed in unicode.yaml.
    fn clean_japanese_words(raw_braille: &str) -> String {
        static WORDS: Lazy<Regex> = lazy_regex!(r"J(?P<words>[^K]*)K");
        static VOICING_MARK: Lazy<Regex> = lazy_regex!(r"(?:[kps][⠐⠠]?(?P<kana>.))?v(?P<voicing>.)");
        static PARTICLE: Lazy<Regex> = lazy_regex!(r"(?P<before>^|W)p(?P<kana>.)(?P<after>W|$)");
        static SYLLABLE: Lazy<Regex> = lazy_regex!(r"[kp](?P<voicing>[⠐⠠⠲]?)(?P<kana>.)s(?P<small>.)");
        static LONG_VOWEL: Lazy<Regex> = lazy_regex!(r"(?P<kana>[^NL][⠩⠹⠝⠍⠭⠽⠙⠬⠊⠪⠺⠞⠎⠮⠾⠚⠜])k(?P<u>⠉)(?P<small>s?)");
        static LETTERS: Lazy<Regex> = lazy_regex!(r"(?P<letters>(?:C?G?L.)+)(?P<kana>[kps]?)");
        static HIRAGANA_AFTER_LETTER: Lazy<Regex> = lazy_regex!(r"(?P<letter>L.)h(?P<type>[kps])(?P<cell>.)");
        static NUMBER: Lazy<Regex> = lazy_regex!(r"(?P<number>N.(?:⠂?N.)*)(?P<kana>[kps][⠁⠃⠉⠋⠊⠑⠓⠙⠛⠚])?");
        return replace_ignoring_highlight(&WORDS, raw_braille, |_, part| {
            // the particle rule for one element is in japanese_braille_chars(); this is for a letter at the end of the element before it
            let words = replace_ignoring_highlight(&HIRAGANA_AFTER_LETTER, &part("words"), |cap, part| {
                let cell = part("cell");
                let cell = match (&cap["type"], &cap["cell"]) {
                    ("p", "⠥") => copy_highlight(&cell, '⠄').to_string(),
                    ("p", _) => copy_highlight(&cell, '⠋').to_string(),
                    _ => cell,
                };
                return format!("{}W{}{cell}", part("letter"), if &cap["type"] == "p" {"k"} else {&cap["type"]});
            });
            let words = replace_ignoring_highlight(&VOICING_MARK, &words.replace('h', ""), |cap, part|
                if cap.name("kana").is_some() {format!("k{}{}", part("voicing"), part("kana"))} else {"".to_string()});
            let words = replace_ignoring_highlight(&PARTICLE, &words, |cap, part|
                format!("{}k{}{}", part("before"), copy_highlight(&part("kana"), if &cap["kana"] == "⠥" {'⠄'} else {'⠋'}), part("after")));
            let words = replace_ignoring_highlight(&SYLLABLE, &words, |cap, part|
                match syllable(&cap["voicing"], &cap["kana"], &cap["small"]) {
                    Some((sign, cell)) => format!("k{}{}", copy_highlight(&(part("voicing") + &part("kana")), sign), copy_highlight(&part("small"), cell)),
                    None => format!("k{}{}s{}", part("voicing"), part("kana"), part("small")),
                });
            let words = replace_ignoring_highlight(&LONG_VOWEL, &words, |cap, part|
                format!("{}k{}{}", part("kana"), if cap["small"].is_empty() {copy_highlight(&part("u"), '⠒').to_string()} else {part("u")}, part("small")));
            let words = replace_ignoring_highlight(&LETTERS, &words, |cap, part| {
                let letters = part("letters").replace("CG", "⠨").replace('G', "⠈").replace('L', "");
                let is_all_caps = cap["letters"].matches('C').count() > 1 && cap["letters"].matches('C').count() == cap["letters"].matches('L').count();
                let letters = if is_all_caps {format!("⠠⠠{}", letters.replace('C', ""))} else {letters.replace('C', "⠠")};
                return format!("⠰{letters}{}", if part("kana").is_empty() {""} else {"⠤k"});
            });
            let words = replace_ignoring_highlight(&NUMBER, &words, |_, part|      // the kana would look like digits
                format!("⠼{}{}{}", part("number").replace('N', ""), if part("kana").is_empty() {""} else {"⠤"}, part("kana")));
            return format!("J{}K", words.replace(['k', 'p', 's'], ""));
        });

        /// The sign and the cell for a kana followed by a small one, such as "キャ" or "ファ".
        /// Dots 1, 2 and 4 of a cell are the vowel, and the other dots are the consonant.
        fn syllable(voicing: &str, kana: &str, small: &str) -> Option<(char, char)> {
            let (kana, small) = (kana.chars().next()?, small.chars().next()?);
            let with_vowel = |consonant: char, vowel: char| char::from_u32((consonant as u32 & !0b1011) | vowel as u32);
            let pick = |plain, voiced, half_voiced| match voicing {"⠐" | "⠲" => voiced, "⠠" => half_voiced, _ => plain};
            let is_i_column = kana as u32 & 0b1011 == 0b0011;
            return match (kana, small) {
                (_, '⠌' | '⠬' | '⠜') if is_i_column => {
                    let vowel = match small {'⠌' => '⠁', '⠬' => '⠉', _ => '⠊'};
                    Some((pick('⠈', '⠘', '⠨'), with_vowel(kana, vowel)?))
                },
                ('⠟', '⠬') => Some((pick('⠨', '⠸', '⠨'), '⠝')),                                  // テュ
                ('⠭', '⠬') => Some(('⠨', '⠬')),                                                  // フュ
                (_, '⠋') if is_i_column => Some((pick('⠈', '⠘', '⠈'), with_vowel(kana, small)?)),
                ('⠹' | '⠟', '⠃') => Some((pick('⠈', '⠘', '⠈'), with_vowel(kana, small)?)),       // スィ ティ
                ('⠞', '⠉') => Some((pick('⠢', '⠲', '⠢'), '⠝')),                                  // トゥ
                ('⠉' | '⠩' | '⠝' | '⠭', '⠁' | '⠃' | '⠋' | '⠊') => {                              // ウ ク ツ フ
                    let consonant = if kana == '⠉' && voicing == "⠲" {'⠭'} else {kana};           // "ヴァ" uses the cell for "ハ"
                    Some((pick('⠢', '⠲', '⠢'), with_vowel(consonant, small)?))
                },
                _ => None,
            };
        }

        fn copy_highlight(from: &str, to: char) -> char {
            return if from.chars().any(is_highlighted) {highlight(to)} else {to};
        }
    }

    /// A character without a definition arrives as 'U' and its code point ("x" and four hex digits, or "y" and six).
    /// Dots 456 marks a sign that isn't in the rules (p. 87), and all dots stand for the sign itself.
    fn mark_unknown_chars(raw_braille: &str) -> String {
        static UNKNOWN_CHAR: Lazy<Regex> = lazy_regex!(r"U(?P<code>L⠭([LN].){4}|L⠽([LN].){6})");
        return replace_ignoring_highlight(&UNKNOWN_CHAR, raw_braille, |_, part| {
            let code = part("code");
            let is_start_highlighted = code.chars().nth(1).is_some_and(is_highlighted);
            let is_end_highlighted = code.chars().last().is_some_and(is_highlighted);
            return [if is_start_highlighted {'⣸'} else {'⠸'}, if is_end_highlighted {'⣿'} else {'⠿'}].iter().collect();
        });
    }

    /// 'M' is before each unit and 'E' after it (not counting its exponent). A unit, or several that are multiplied or divided, takes one indicator: "3 m/s" is ⠼⠉⠰⠍⠌⠎.
    /// These rules are from the Braille Authority's note on the 2019 changes, section 2(1):
    ///   https://braille.jp/_files/00006279/mathsci.pdf
    /// * a unit in print brackets, such as "[m/s]", is in ⠶ ... ⠶
    /// * after a variable, the indicator would look like a lower script, so the unit is in unit brackets, ⠐⠶ ... ⠶⠂
    /// * a unit in kana is enclosed like other words, and takes an indicator only if it is part of a longer unit
    fn mark_units(raw_braille: &str) -> String {
        static UNITS: Lazy<Regex> = Lazy::new(|| {
            let unit = r"M+[^ME]+E+(?:[⠣⠩⠱]|⠘⠦[^⠴]*⠴|⠘⠷[^⠾]*⠾|⠘#(?:N.)+|⠘[CG]*L.)?";
            return Regex::new(&format!(r"(?P<open>⠠⠷|⠦)?(?P<units>{unit}(?:[⠌⠄]?{unit}|[⠌⠄]?⠦{unit}(?:[⠌⠄]?{unit})*⠴)*)(?P<close>⠾⠄|⠴)?")).unwrap();
        });
        static ENDS_WITH_VARIABLE: Lazy<Regex> = lazy_regex!(
            r"L.(?:⠤|[⠣⠩⠱]|⠘⠦[^⠴]*⠴|⠘⠷[^⠾]*⠾|⠘#(?:N.)+|⠘[CG]*L.|u⠦[^⠴]*⠴|u#(?:N.)+|u[CG]*L.|⠠[⠂⠆⠒⠲⠢⠖⠶⠦⠔⠴])*$");
        static STARTS_WITH_LETTER: Lazy<Regex> = lazy_regex!(r"^P?[CG]*L");
        static ONE_WORD: Lazy<Regex> = lazy_regex!(r"^M+J[^K]*KE+[^M]*$");
        static STARTS_WITH_SCRIPT: Lazy<Regex> = lazy_regex!(r"^(?:[⠣⠩⠱⠘u]|⠠[⠂⠆⠒⠲⠢⠖⠶⠦⠔⠴])");
        let plain = raw_braille.chars().map(unhighlight).collect::<String>();
        let result = replace_ignoring_highlight(&UNITS, raw_braille, |cap, part| {
            let (open, close) = (part("open"), part("close"));
            let before = plain[..cap.name("units").unwrap().start()].trim_end_matches('W');      // group always matches
            let after = &plain[cap.name("units").unwrap().end()..];
            let mut units = String::new();
            let mut last = '⠌';
            for ch in part("units").chars() {
                if ch == 'E' {
                    continue;
                }
                if ch != 'M' {
                    units.push(ch);
                } else if !matches!(last, '⠌' | '⠄' | '⠦' | 'M') {
                    units.push('⠄');         // units next to each other are multiplied
                }
                last = unhighlight(ch);
            }
            // parentheses that only group what a root or a script applies to, or a denominator, aren't about the unit
            let is_enclosed = cap.name("open").is_some() && cap.name("close").is_some() && (&cap["open"] == "⠦") == (&cap["close"] == "⠴") &&
                              (&cap["open"] != "⠦" || !plain[..cap.get(0).unwrap().start()].ends_with(['⠌', '⠄', '⠜', '⠻', '⠘', 'u']) &&
                                                      !STARTS_WITH_SCRIPT.is_match(&plain[cap.get(0).unwrap().end()..]));
            let bracket = |print: &str| if print.chars().any(is_highlighted) {'⣶'} else {'⠶'};
            if ONE_WORD.is_match(&cap["units"]) {
                return if is_enclosed {
                    units.replace('J', &bracket(&open).to_string()).replace('K', &bracket(&close).to_string())
                } else {
                    format!("{open}{units}{close}")
                };
            }
            if is_enclosed {
                return format!("{}⠰{units}{}", bracket(&open), bracket(&close));
            }
            if ENDS_WITH_VARIABLE.is_match(before) || STARTS_WITH_LETTER.is_match(after) {
                return format!("{open}⠐⠶{units}⠶⠂{close}");
            }
            // the indicator at the start of an expression is also the one for the unit
            let needs_indicator = !before.is_empty() && !before.ends_with('X');
            return format!("{open}{}{units}{close}", if needs_indicator {"⠰"} else {""});
        });
        return result.replace(['M', 'E'], "");
    }

    /// 'P' marks where the names of points can start, as in "∠ABC". Two or more names take one double capital sign (p. 53).
    /// Names can have primes and lower scripts (p. 54), but a name after a number with an indicator would look like
    /// a lowercase letter, so such a number ends the double sign. If there are lowercase names, each capital keeps its own sign (p. 55).
    fn join_names_of_points(raw_braille: &str) -> String {
        static NAMES: Lazy<Regex> = lazy_regex!(
            r"(?P<sign>[⠹⠬⠪⠌]?)P(?P<names>(CL.(⠤|u⠦[^⠴]*⠴|uL.|⠠[⠂⠆⠒⠲⠢⠖⠶⠦⠔⠴])*)+)(?P<lower>L)?");
        static CAPITAL_OR_SCRIPT: Lazy<Regex> = lazy_regex!(r"(?P<script>u⠦[^⠴]*⠴)|CL");
        let result = replace_ignoring_highlight(&NAMES, raw_braille, |cap, part| {
            let (sign, names, lower) = (part("sign"), part("names"), part("lower"));
            let n_names = CAPITAL_OR_SCRIPT.captures_iter(&cap["names"]).filter(|cap| cap.name("script").is_none()).count();
            if n_names < 2 || (!sign.is_empty() && !lower.is_empty()) {
                return format!("{sign}{names}{lower}");
            }
            let names = replace_ignoring_highlight(&CAPITAL_OR_SCRIPT, &names, |cap, part| {
                return if cap.name("script").is_some() {part("script")} else {"L".to_string()};
            });
            // a separator ends the capitals (p. 55)
            let separator = if lower.is_empty() {""} else {"⠄"};
            return format!("{sign}⠠⠠{names}{separator}{lower}");
        });
        return result.replace('P', "");
    }

    fn is_digit_cell(ch: char) -> bool {
        return matches!(unhighlight(ch), '⠁' | '⠃' | '⠉' | '⠙' | '⠑' | '⠋' | '⠛' | '⠓' | '⠊' | '⠚');
    }
}

fn is_japanese_char(ch: char) -> bool {
    return matches!(ch, '\u{3005}'..='\u{3007}' | '\u{3041}'..='\u{30fa}' | '\u{30fc}'..='\u{30ff}' | '\u{3400}'..='\u{4dbf}' | '\u{4e00}'..='\u{9fff}');
}

/// Signs that end the words in text such as "底辺×高さ"
fn is_operator_in_japanese(ch: char) -> bool {
    return "+-−±∓×÷⋅=≠≒<>≦≧≤≥⩽⩾()[]{}/%°:²³".contains(ch);
}

/// Full-width ASCII chars are written like the ordinary ones.
fn half_width(text: &str) -> String {
    return text.chars()
        .map(|ch| if ('\u{ff01}'..='\u{ff5e}').contains(&ch) {char::from_u32(ch as u32 - 0xfee0).unwrap_or(ch)} else {ch})
        .collect();
}

/// Typefaces aren't distinguished, so @mathvariant isn't used (数学・情報処理点字表記解説 2019年版, p. 15).
fn japanese_braille_chars(text: &str, node: Element) -> Result<String> {
    // "\\" isn't in the rules, but it starts the code point of an unknown char
    let text = half_width(text).replace('\\', "?");
    if !text.chars().any(is_japanese_char) {
        if let Some(i_dot) = text.find('\u{307}') && name(node) == "mn" {
            // a repeating decimal: dot 2 comes before the first digit that has a dot above it (p. 13)
            let i_digit = text[..i_dot].char_indices().last().map_or(0, |(i, _)| i);
            return Ok(braille_replace_chars(&text[..i_digit], node)? + "N⠂" + &braille_replace_chars(&text[i_digit..].replace('\u{307}', ""), node)?);
        }
        return braille_replace_chars(&text, node);
    }

    static PARTS: Lazy<Regex> = lazy_regex!(
        r"(?P<words>[^-+−±∓×÷⋅=≠≒<>≦≧≤≥⩽⩾()\[\]{}/%°:²³]*[々-〇ぁ-ヺー-ヿ㐀-䶿一-鿿][^-+−±∓×÷⋅=≠≒<>≦≧≤≥⩽⩾()\[\]{}/%°:²³]*)|(?P<number>[0-9][0-9.]*)|(?P<other>.)");
    static KANJI: Lazy<Regex> = lazy_regex!(r"[々-〇㐀-䶿一-鿿]");        // their readings aren't known (p. 7)
    static PARTICLE: Lazy<Regex> = lazy_regex!(r"([A-Za-zΑ-Ωα-ω])([ぁ-ゖ])");      // hiragana after a letter is nearly always a particle
    let mut result = String::new();
    for cap in PARTS.captures_iter(&text) {
        if let Some(words) = cap.name("words") {
            let words = words.as_str().trim();
            let starts_with_hiragana = words.starts_with(|ch| ('ぁ'..='ゖ').contains(&ch));
            let words = KANJI.replace_all(words, "〓");
            let words = PARTICLE.replace_all(&words, |cap: &Captures| {
                let kana = match &cap[2] {"は" => "ワ", "へ" => "エ", kana => kana};       // written as they sound
                return format!("{} {kana}", &cap[1]);
            });
            let words = words
                .replace(['、', ','], "⠰").replace('。', "⠲").replace('・', "⠐").replace(['「', '」'], "⠤").replace('?', "⠢").replace('!', "⠖").replace('.', "⠂");
            result += &format!("J{}{}K", if starts_with_hiragana {"h"} else {""}, braille_replace_chars(&words, node)?);
        } else if let Some(number) = cap.name("number") {
            result += &format!("#{}", braille_replace_chars(number.as_str(), node)?.replace('⠲', "N⠂"));
        } else {
            result += &braille_replace_chars(&cap["other"], node)?;
        }
    }
    return Ok(result);
}

#[allow(non_snake_case)]
fn LaTeX_cleanup(_pref_manager: Ref<PreferenceManager>, raw_braille: String) -> String {
    static REMOVE_SPACE: Lazy<Regex> = lazy_regex!(r" ([\^_,;)\]}])"); // '^', '_', ',', ';', ')', ']', '}'
    static COLLAPSE_SPACES: Lazy<Regex> = lazy_regex!(r" +");
    // debug!("LaTeX_cleanup: start={}", raw_braille);
    let result = raw_braille.replace('𝐖', " ").replace(POSTFIX_CONCAT_INDICATOR, "");
    // let result = COLLAPSE_SPACES.replace_all(&raw_braille, "⠀");
    let result = COLLAPSE_SPACES.replace_all(&result, " ");
    // debug!("After collapse: {}", &result);
    let result = REMOVE_SPACE.replace_all(&result, "$1");
    // debug!("After remove: {}", &result);
    // let result = result.trim_matches('⠀');
    let result = result.trim_matches(' ');
   
    return result.to_string();
}

#[allow(non_snake_case)]
fn ASCIIMath_cleanup(_pref_manager: Ref<PreferenceManager>, raw_braille: String) -> String {
    static REMOVE_SPACE_BEFORE_OP: Lazy<Regex> = lazy_regex!(r#"([\w\d]) +([^\w\d"]|[\^_,;)\]}])"#);
    static REMOVE_SPACE_AFTER_OP: Lazy<Regex> = lazy_regex!(r#"([^\^_,;)\]}\w\d"]) +([\w\d])"#);
    static COLLAPSE_SPACES: Lazy<Regex> = lazy_regex!(r" +");
    // debug!("ASCIIMath_cleanup: start={}", raw_braille);
    let result  = raw_braille.replace("|𝐖__|", "|𝐰__|");    // protect the whitespace to prevent misinterpretation as lfloor
    let result = result.replace('𝐖', " ");
    let result = COLLAPSE_SPACES.replace_all(&result, " ");
    // debug!("After collapse: {}", &result);
    let result = REMOVE_SPACE_BEFORE_OP.replace_all(&result, "$1$2");
    let result = REMOVE_SPACE_AFTER_OP.replace_all(&result, "$1$2");
    let result = result.replace('𝐰', " ");     // spaces around relational operators
    let result = COLLAPSE_SPACES.replace_all(&result, " ");
    // NBSP maps to `\𝐰` (forced space). Inside text(...), that should be a plain space, not `\ `.
    let result = plain_spaces_inside_asciimath_text(&result);
    // debug!("After remove: {}", &result);
    // let result = result.trim_matches('⠀');
    let result = result.trim_matches(' ');
   
    return result.to_string();
}

/// Replace `\ ` with ` ` inside `text(...)` arguments only (keep forced spaces elsewhere, e.g. `10\ 000`).
fn plain_spaces_inside_asciimath_text(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    let mut result = String::with_capacity(s.len());
    let mut i = 0;
    while i < chars.len() {
        if i + 5 <= chars.len() &&
            chars[i] == 't' &&
            chars[i + 1] == 'e' &&
            chars[i + 2] == 'x' &&
            chars[i + 3] == 't' &&
            chars[i + 4] == '('
        {
            result.push_str("text(");
            i += 5;
            let mut depth = 1;
            while i < chars.len() && depth > 0 {
                if chars[i] == '(' {
                    depth += 1;
                    result.push('(');
                    i += 1;
                } else if chars[i] == ')' {
                    depth -= 1;
                    result.push(')');
                    i += 1;
                } else if depth == 1 &&
                    chars[i] == '\\' &&
                    i + 1 < chars.len() &&
                    chars[i + 1] == ' '
                {
                    result.push(' ');
                    i += 2;
                } else {
                    result.push(chars[i]);
                    i += 1;
                }
            }
        } else {
            result.push(chars[i]);
            i += 1;
        }
    }
    return result;
}


/************** Braille xpath functionality ***************/
use crate::canonicalize::{as_element, as_text, has_intent, name};
use crate::xpath_functions::{IsBracketed, is_leaf, validate_one_node};
use std::result::Result as StdResult;
use sxd_document_no_unsafe::dom::ParentOfChild;
use sxd_xpath_no_unsafe::function::Error as XPathError;
use sxd_xpath_no_unsafe::function::{Args, Function};
use sxd_xpath_no_unsafe::{context, nodeset::*, Value};

pub struct NemethNestingChars;
const NEMETH_FRAC_LEVEL: &str = "data-nemeth-frac-level";    // name of attr where value is cached
const FIRST_CHILD_ONLY: &[&str] = &["mroot", "msub", "msup", "msubsup", "munder", "mover", "munderover", "mmultiscripts"];
impl NemethNestingChars {
    // returns a 'repeat_char' corresponding to the Nemeth rules for nesting
    // a linear fraction ("2/3") has no indicators, but a fraction that contains one is a complex fraction (13.5, Example 13-25)
    // note: this value is likely one char too long because the starting fraction is counted
    fn nemeth_frac_value(node: Element, repeat_char: &str) -> String {
        let children = node.children();
        let name = name(node);
        if is_leaf(node) {
            return "".to_string();
        } else if name == "mfrac" {
            // have we already computed the value?
            if let Some(value) = node.attribute_value(NEMETH_FRAC_LEVEL) {
                return value.to_string();
            }

            let num_value = NemethNestingChars::nemeth_frac_value(as_element(children[0]), repeat_char);
            let denom_value = NemethNestingChars::nemeth_frac_value(as_element(children[1]), repeat_char);
            let mut max_value = if num_value.len() > denom_value.len() {num_value} else {denom_value};
            max_value += repeat_char;
            node.set_attribute_value(NEMETH_FRAC_LEVEL, &max_value);
            return max_value;
        } else if FIRST_CHILD_ONLY.contains(&as_str!(name)) {
            // only look at the base -- ignore scripts/index
            return NemethNestingChars::nemeth_frac_value(as_element(children[0]), repeat_char);
        } else {
            let is_linear_fraction = children.iter().any(|&child| is_slash(as_element(child)));  // the "/" in "2/3"
            let mut result = if is_linear_fraction {repeat_char.to_string()} else {"".to_string()};
            for child in children {
                let value = NemethNestingChars::nemeth_frac_value(as_element(child), repeat_char);
                if value.len() > result.len() {
                    result = value;
                }
            }
            return result;
        }

        fn is_slash(node: Element) -> bool {
            return crate::canonicalize::name(node) == "mo" && as_text(node) == "/";
        }
    }

    fn nemeth_root_value(node: Element, repeat_char: &str) -> StdResult<String, XPathError> {
        // returns the correct number of repeat_chars to use
        // note: because the highest count is toward the leaves and
        //    because this is a loop and not recursive, caching doesn't work without a lot of overhead
        let parent = node.parent().unwrap();
        if let ParentOfChild::Element(e) =  parent {
            let mut parent = e;
            let mut result = "".to_string();
            loop {
                let name = name(parent);
                if name == "math" {
                    return Ok( result );
                }
                if name == "msqrt" || name == "mroot" {
                    result += repeat_char;
                }
                let parent_of_child = parent.parent().unwrap();
                if let ParentOfChild::Element(e) =  parent_of_child {
                    parent = e;
                } else {
                    return Err( sxd_xpath_no_unsafe::function::Error::Other { what: "Internal error in nemeth_root_value: didn't find 'math' tag".to_string() } );
                }
            }
        }
        return Err( XPathError::Other { what: "Internal error in nemeth_root_value: didn't find 'math' tag".to_string() } );
    }
}

impl Function for NemethNestingChars {
/**
 * Returns a string with the correct number of nesting chars (could be an empty string)
 * @param(node) -- current node
 * @param(char) -- char (string) that should be repeated
 * Note: as a side effect, an attribute with the value so repeated calls to this or a child will be fast
 */
 fn evaluate<'d>(&self,
                        _context: &context::Evaluation<'_, 'd>,
                        args: Vec<Value<'d>>)
                        -> StdResult<Value<'d>, XPathError>
    {
        let mut args = Args(args);
        args.exactly(2)?;
        let repeat_char = args.pop_string()?;
        let node = crate::xpath_functions::validate_one_node(args.pop_nodeset()?, "NestingChars")?;
        if let Node::Element(el) = node {
            let name = name(el);
            // it is likely a bug to call this one a non mfrac
            if name == "mfrac" {
                // because it is called on itself, the fraction is counted one too many times -- chop one off
                // this is slightly messy because we are chopping off a char, not a byte
                const BRAILLE_BYTE_LEN: usize = "⠹".len();      // all Unicode braille symbols have the same number of bytes
                return Ok( Value::String( NemethNestingChars::nemeth_frac_value(el, &repeat_char)[BRAILLE_BYTE_LEN..].to_string() ) );
            } else if name == "msqrt" || name == "mroot" {
                return Ok( Value::String( NemethNestingChars::nemeth_root_value(el, &repeat_char)? ) );
            } else {
                return Err(XPathError::Other { what: format!("NestingChars chars should be used only on 'mfrac'. '{}' was passed in", name) });
            }
        } else {
            // not an element, so nothing to do
            return Ok( Value::String("".to_string()) );
        }
    }
}

pub struct BrailleChars;
impl BrailleChars {
    // returns a string for the chars in the *leaf* node.
    // this string follows the Nemeth rules typefaces and deals with mathvariant
    //  which has partially turned chars to the alphanumeric block
    fn get_braille_chars(node: Element, code: &str, text_range: Option<Range<usize>>) -> StdResult<String, XPathError> {
        let result = match get_braille_code(code) {
            Some(braille_code) => braille_code.get_braille_chars(node, text_range),
            None => return Err(sxd_xpath_no_unsafe::function::Error::Other { what: format!("get_braille_chars: unknown braille code '{code}'") }),
        };
        return match result {
            Ok(string) => Ok(make_quoted_string(string)),
            Err(err) => return Err(sxd_xpath_no_unsafe::function::Error::Other { what: err.to_string() }),
        }
    }

    /// Italic typeform is for digits (and numeric punctuation like '.'), not math letters.
    fn uses_italic_typeform(node_name: &str, text: &str) -> bool {
        if node_name == "mn" {
            return true;
        }
        !text.is_empty() && text.chars().all(|ch| ch.is_ascii_digit() || matches!(ch, '.' | ',' | '−' | '-' | '+'))
    }

    fn get_braille_nemeth_chars(node: Element, text_range: Option<Range<usize>>) -> Result<String> {
        // To greatly simplify typeface/language generation, the chars have unique ASCII chars for them:
        // Typeface: S: sans-serif, B: bold, 𝔹: blackboard, T: script, I: italic, R: Roman
        // Language: E: English, D: German, G: Greek, V: Greek variants, H: Hebrew, U: Russian
        // Indicators: C: capital, L: letter, N: number, P: punctuation, M: multipurpose
        static PICK_APART_CHAR: Lazy<Regex> = lazy_regex!(r"(?P<face>[SB𝔹TIR]*)(?P<lang>[EDGVHU]?)(?P<cap>C?)(?P<letter>L?)(?P<num>[N]?)(?P<char>.)");
        let raw_math_variant = node.attribute_value("mathvariant");
        let math_variant = raw_math_variant.as_deref();
        let text = BrailleChars::substring(as_str!(as_text(node)), &text_range);
        let node_name = as_str!(name(node));
        if matches!(node_name, "mtext" | "ms") && let Some(braille) = nemeth_text_with_typeforms(node, &text)? {
            return Ok( braille );
        }
        // An explicit italic (the attribute or math alphanumeric chars) is indicated; a plain 'mi' is only italic by default (7.4.3).
        // Math alphanumeric chars are how some software writes that default, so a letter needs regular 'mi's to contrast with.
        // A name with several letters ("\mathit{mach}") is usually set in italic, so that isn't indicated either (8-9). Words in an 'mtext' are.
        // In "\boldsymbol{a+b}", the letters are bold italic because they are italic by default, so they are only bold (7-3 "αβ").
        // 7.5.1: signs only have a boldface form (KaTeX makes that "+" bold italic).
        let is_number = node_name == "mn" || (!text.is_empty() && text.chars().all(|ch| ch.is_ascii_digit() || matches!(ch, '.' | ',')));
        let italic_ok = node_name != "mo" && (is_number || math_variant != Some("bold-italic")) &&
                        !(node_name == "mi" && (is_italic_name(node) || (math_variant.is_none() && is_default_italic(node))));
        // Fraktur is the German alphabet in Nemeth, not a typeform (Rule 7.1 lists six typeforms),
        // so digits in fraktur are regular type and digits in bold fraktur are bold.
        // Canonicalize changes letters to the fraktur chars, which unicode.yaml gives the German indicator ('D'), so only
        // a letter that is still something else gets it here (adding it to both doubled the indicator: "⠸⠸⠠⠁").
        let is_fraktur = matches!(math_variant, Some("fraktur" | "bold-fraktur"));
        let  attr_typeface = match math_variant {
            None => "R",
            Some(variant) => match variant {
                "bold" => "B",
                "italic" => if italic_ok {"I"} else {"R"},
                "bold-italic" => if italic_ok {"BI"} else {"B"},
                "double-struck" => "𝔹",
                "script" => "T",
                "bold-script" => "BT",
                "fraktur" => "R",
                "bold-fraktur" => "B",
                "sans-serif" | "sans-serif-italic" => "S",
                "bold-sans-serif" | "sans-serif-bold-italic" => "SB",
                _ => "R",       // normal, monospace, and unknown
            },
        };
        let braille_chars = braille_replace_chars(&text, node)?;
        // debug!("Nemeth chars: text='{}', braille_chars='{}'", &text, &braille_chars);
        
        // we want to pull the prefix (typeface, language) out to the front until a change happens
        // the same is true for number indicator
        // also true (sort of) for capitalization -- if all caps, use double cap in front (assume abbr or Roman Numeral)
        
        // we only care about this for numbers and identifiers/text, so we filter for only those
        let is_in_enclosed_list = node_name != "mo" && BrailleChars::is_in_enclosed_list(node);
        let is_mn_in_enclosed_list = is_in_enclosed_list && node_name == "mn";
        // 6.4.12: a one-letter symbol of a chemical element has no English-letter indicator (Examples 4-3 and 6-53)
        let is_chem_element = has_intent(node, ":chemical-element") ||
                              node.attribute_value("data-chem-element").is_some_and(|likelihood| as_str!(likelihood) != "0");
        let is_function_name = node_name == "mi" && crate::definitions::SPEECH_DEFINITIONS.with(|definitions| {
            return definitions.borrow().get_hashset("FunctionNames").is_some_and(|names| names.contains(text.as_str()));
        });
        let mut typeface = "R".to_string();     // assumption is "R" and if attr or letter is different, something happens
        let mut is_all_caps = true;
        let mut has_letter_with_typeform = false;
        let mut is_all_caps_valid = false;      // all_caps only valid if we did a replacement
        let result = PICK_APART_CHAR.replace_all(&braille_chars, |caps: &Captures| {
            // debug!("  face: {:?}, lang: {:?}, num {:?}, letter: {:?}, cap: {:?}, char: {:?}",
            //        &caps["face"], &caps["lang"], &caps["num"], &caps["letter"], &caps["cap"], &caps["char"]);
            let mut nemeth_chars = "".to_string();
            let face_stripped;
            // the "." or "," in a numeral with bold digit characters ("𝟒.𝟓") doesn't end the typeform (7.2.2)
            let is_separator = node_name == "mn" && math_variant.is_none() && caps["letter"].is_empty() &&
                               !"⠂⠆⠒⠲⠢⠖⠶⠦⠔⠴".contains(&caps["char"]);
            let char_face = if caps["face"].is_empty() && is_separator {
                typeface.as_str()
            } else if caps["face"].is_empty() {
                attr_typeface
            } else if italic_ok {
                &caps["face"]
            } else {
                face_stripped = caps["face"].replace('I', "");
                if face_stripped.is_empty() {"R"} else {&face_stripped}
            };
            let lang = if !caps["lang"].is_empty() || caps["letter"].is_empty() {
                &caps["lang"]
            } else if is_fraktur {
                "D"
            } else if char_face.contains('I') && !is_function_name {
                "E"         // 6.3.4: a letter in nonregular type has the English-letter indicator (bold letters have it in unicode.yaml)
            } else {
                ""
            };
            // 7.2.1: each letter in a sequence of letters has its own typeform indicator (6-12 bold "AB")
            let is_letter_with_typeform = node_name == "mi" && char_face != "R" && !lang.is_empty();
            has_letter_with_typeform |= is_letter_with_typeform;
            let typeface_changed = typeface != char_face || is_letter_with_typeform;
            if typeface_changed {
                typeface = char_face.to_string();   // needs to outlast this instance of the loop
                nemeth_chars += &typeface;
                nemeth_chars += lang;
            } else {
                nemeth_chars += lang;
            }
            // debug!("  typeface changed: {}, is_in_list: {}; num: {}", typeface_changed, is_in_enclosed_list, !caps["num"].is_empty());
            if !caps["num"].is_empty() && (typeface_changed || !is_mn_in_enclosed_list) {
                nemeth_chars += "N";
            }
            is_all_caps_valid = true;
            is_all_caps &= !&caps["cap"].is_empty();
            nemeth_chars += &caps["cap"];       // will be stripped later if all caps
            if is_in_enclosed_list || is_chem_element {
                nemeth_chars += &caps["letter"].replace('L', "l");      // 'l' never gets an English-letter indicator
            } else {
                nemeth_chars += &caps["letter"];
            }
            nemeth_chars += &caps["char"];
            return nemeth_chars;
        });
        // debug!("  result: {}", &result);
        let result = if node_name == "mtext" || node_name == "ms" {
            mark_abbreviations(mark_word_ends(&result), &text)
        } else {
            result.to_string()
        };
        // 3.6: the letters in a numeral to a base other than 10 are digits (3-87 "13TE7", 3-93 "FA9,B7C.0A"): they are
        //   lowercase (a capital in print gets a transcriber's note) and are transcribed by the rules for numerals (3.6.3),
        //   so they have no English-letter indicator and a numeral that starts with one has the numeric indicator (3-91 "t2e4").
        //   A Roman numeral is an mn too, but its letters are letters.
        if node_name == "mn" && node.attribute("data-roman-numeral").is_none() && text.chars().any(|ch| ch.is_ascii_alphabetic()) {
            static LETTER_DIGIT: Lazy<Regex> = lazy_regex!(r"C?L(.)");
            return Ok( LETTER_DIGIT.replace_all(&result, "N$1").to_string() );
        }
        let result = if node_name == "mo" && attr_typeface == "B" {
            place_bold_sign_indicator(result, &text)
        } else {
            result
        };
        let mut text_chars = text.chars();     // see if more than one char
        if is_all_caps_valid && is_all_caps && !has_letter_with_typeform && text_chars.next().is_some() &&  text_chars.next().is_some() {
            return Ok( "CC".to_string() + &result.replace('C', ""));
        } else {
            return Ok( result );
        }

        /// True if `mi` is a single italic math alphanumeric char (e.g., "𝑎") and the expression has no plain single-letter `mi`s
        /// (e.g., "a"), so all of the variables are in the same typeform and the italic doesn't mean anything (7.4.3).
        fn is_default_italic(mi: Element) -> bool {
            let mut root = mi;
            while name(root) != "math" && let Some(parent) = root.parent().and_then(|parent| parent.element()) {
                root = parent;
            }
            return is_one_letter(mi) && !has_plain_letter(root);

            fn is_one_letter(mi: Element) -> bool {
                let text = as_text(mi);
                let mut chars = text.chars();
                return chars.next().is_some_and(|ch| ch.is_alphabetic()) && chars.next().is_none();
            }

            fn has_plain_letter(element: Element) -> bool {
                if is_leaf(element) {
                    return name(element) == "mi" && element.attribute("mathvariant").is_none() && is_one_letter(element) &&
                           as_text(element).chars().all(|ch| matches!(ch, 'a'..='z' | 'A'..='Z' | 'α'..='ω' | 'Α'..='Ω'));
                }
                return element.children().iter().any(|&child| child.element().is_some_and(has_plain_letter));
            }
        }

        /// True if `mi` has several letters and all of them are italic (the attribute or math alphanumeric chars)
        fn is_italic_name(mi: Element) -> bool {
            let math_variant = mi.attribute_value("mathvariant");
            let text = as_text(mi);
            let letters = || text.chars().filter(|ch| ch.is_alphabetic());
            return letters().count() > 1 && letters().all(|ch| char_typeform(ch, math_variant.as_deref()) == Some("I"));
        }

        /// The typeform indicator for a letter or digit, "" for regular type, or `None` if it isn't one that is used with words
        fn char_typeform(ch: char, math_variant: Option<&str>) -> Option<&'static str> {
            return match ch {
                '𝐀'..='𝐳' | '𝚨'..='𝛡' | '𝟊' | '𝟋' => Some("B"),
                '𝐴'..='𝑧' | 'ℎ' | '𝛢'..='𝜛' => Some("I"),
                '𝑨'..='𝒛' | '𝜜'..='𝝕' => Some("BI"),
                '𝟎'..='𝟗' => Some(if math_variant == Some("bold-italic") {"BI"} else {"B"}),
                '\u{1D400}'..='\u{1D7FF}' | '\u{2102}'..='\u{2138}' => None,
                _ => match math_variant {
                    None | Some("normal") => Some(""),
                    Some("bold") => Some("B"),
                    Some("italic") => Some("I"),
                    Some("bold-italic") => Some("BI"),
                    _ => None,
                },
            };
        }

        /// Rule 7.3: the typeform indicator of a word is before the word, not before each letter, and there are no English-letter
        /// indicators (7-13). Two or more words with the same typeform are between opening and closing indicators (7-18).
        /// A hyphen doesn't end the typeform, but the typeform terminator comes before it if regular type follows it (7-14 to 7-17).
        /// Only bold, italic, and bold italic have indicators for words.
        /// Returns `None` if there are none of these to indicate or if the text is something this doesn't handle.
        fn nemeth_text_with_typeforms(node: Element, text: &str) -> Result<Option<String>> {
            const TERMINATOR: &str = "⠠⠄";
            let math_variant = node.attribute_value("mathvariant");
            let math_variant = math_variant.as_deref();
            let is_space = |ch: char| ch.is_whitespace();
            let words = text.split(is_space).map(|word| split_at_hyphens(word, math_variant)).collect::<Option<Vec<_>>>();
            let Some(words) = words else {
                return Ok( None );      // some other typeform or it changes inside of a word
            };

            // the typeform in effect at the start and the one that follows the end when this text is joined to its neighbors by a hyphen
            let mut current = if text.starts_with('-') || is_after_hyphen(node) {neighbor_typeform(node, true)} else {""};
            let after_text = if text.ends_with('-') {neighbor_typeform(node, false)} else {""};
            if current.is_empty() && words.iter().flatten().all(|part| part.typeform.unwrap_or_default().is_empty()) {
                return Ok( None );
            }

            let mut result = String::with_capacity(6*text.len());
            let mut i = 0;
            while i < words.len() {
                if i > 0 {
                    result.push('W');
                    current = "";
                }
                let typeform = word_typeform(&words[i]);
                let n_words = words[i..].iter().take_while(|word| !typeform.is_empty() && word_typeform(word) == typeform).count();
                if (n_words > 1 || (n_words == 1 && is_expression(&words[i]))) && current.is_empty() {
                    let phrase = words[i..i+n_words].iter()
                        .map(|word| braille_word(node, word, typeform, ""))
                        .collect::<Result<Vec<String>>>()?
                        .join("W");
                    result += &format!("{TERMINATOR}{typeform}W{phrase}W{typeform}{TERMINATOR}");
                    i += n_words;
                } else {
                    let after_word = if i + 1 == words.len() {after_text} else {""};
                    result += &braille_word(node, &words[i], current, after_word)?;
                    i += 1;
                }
            }
            return Ok( Some(result) );

            /// The part of a word between hyphens. `typeform` is the indicator ("" for regular type) or `None` if there are no letters or digits
            struct WordPart {
                text: String,
                typeform: Option<&'static str>,
            }

            fn split_at_hyphens(word: &str, math_variant: Option<&str>) -> Option<Vec<WordPart>> {
                return word.split('-').map(|part| {
                    let mut typeforms = part.chars().filter(|ch| ch.is_alphanumeric()).map(|ch| char_typeform(ch, math_variant));
                    let typeform = match typeforms.next() {
                        None => None,
                        Some(first) => Some(first?),
                    };
                    if typeforms.any(|other| other != typeform) {
                        return None;
                    }
                    return Some( WordPart{ text: part.to_string(), typeform } );
                }).collect();
            }

            /// The typeform if it is the same for all of the word; otherwise "".
            fn word_typeform(word: &[WordPart]) -> &'static str {
                let mut typeforms = word.iter().filter_map(|part| part.typeform);
                let first = typeforms.next().unwrap_or_default();
                return if typeforms.all(|typeform| typeform == first) {first} else {""};
            }

            /// 7.3.5: a number with a symbol ("59%") is an expression, not a word
            fn is_expression(word: &[WordPart]) -> bool {
                let has_char = |test: fn(char) -> bool| word.iter().any(|part| part.text.chars().any(test));
                return has_char(char::is_numeric) && !has_char(char::is_alphabetic) &&
                       has_char(|ch| !ch.is_alphanumeric() && !".,;:!?'\"()".contains(ch));
            }

            /// Braille for a word when the `current` typeform is in effect before it.
            /// `after_word` is the typeform of what follows the word if the word ends with a hyphen.
            fn braille_word(node: Element, word: &[WordPart], mut current: &'static str, after_word: &'static str) -> Result<String> {
                let is_single_letter = word.len() == 1 && word[0].text.chars().filter(|ch| ch.is_alphanumeric()).count() == 1 &&
                                       word[0].text.chars().any(|ch| ch.is_alphabetic());
                let mut result = String::new();
                for (i, part) in word.iter().enumerate() {
                    let is_last = i + 1 == word.len();
                    let typeform = part.typeform.unwrap_or(if is_last && i > 0 {after_word} else {current});
                    if i > 0 {
                        if typeform.is_empty() && !current.is_empty() {
                            result += TERMINATOR;
                        }
                        result += "P⠤";
                    }
                    if part.typeform.is_none() {
                        // nothing for the indicator to apply to (e.g., it is just a hyphen); what follows needs to know the old typeform
                        result += &braille_without_typeforms(node, &part.text)?;
                        continue;
                    }
                    if is_single_letter && current.is_empty() {
                        // a letter, not a word: it has an English-letter indicator (7.2.1)
                        if !typeform.is_empty() {
                            result += typeform;
                            result.push('E');
                        }
                    } else if typeform != current {
                        result += typeform;
                    }
                    result += &braille_without_typeforms(node, &part.text)?;
                    current = typeform;
                }
                return Ok( result );
            }

            /// Braille for the text as if it were regular type
            fn braille_without_typeforms(node: Element, text: &str) -> Result<String> {
                static TYPEFORM_AND_LANGUAGE: Lazy<Regex> = lazy_regex!(r"[BI]+E?");
                if text.is_empty() {
                    return Ok( String::new() );
                }
                let braille = braille_replace_chars(text, node)?;
                let braille = TYPEFORM_AND_LANGUAGE.replace_all(&braille, "");
                let letters = text.chars().filter(|ch| ch.is_alphabetic()).count();
                let braille = if letters > 1 && braille.matches('C').count() == letters {
                    "CC".to_string() + &braille.replace('C', "")
                } else {
                    braille.to_string()
                };
                return Ok( mark_word_ends(&braille) );
            }

            /// True if what is before `node` ends with a hyphen
            fn is_after_hyphen(node: Element) -> bool {
                return neighbors(node, true).first()
                        .is_some_and(|&previous| name(previous) == "mtext" && as_text(previous).ends_with('-'));
            }

            /// The typeform of the letter or digit that is closest to `node` in the number or text that touches it, skipping hyphens
            fn neighbor_typeform(node: Element, is_before: bool) -> &'static str {
                for neighbor in neighbors(node, is_before) {
                    if !matches!(as_str!(name(neighbor)), "mn" | "mtext") {
                        return "";
                    }
                    let math_variant = neighbor.attribute_value("mathvariant");
                    let text = as_text(neighbor);
                    let mut chars = text.chars().filter(|&ch| ch != '-');
                    let closest = if is_before {chars.next_back()} else {chars.next()};
                    if let Some(ch) = closest {
                        return if ch.is_alphanumeric() {char_typeform(ch, math_variant.as_deref()).unwrap_or_default()} else {""};
                    }
                }
                return "";
            }

            /// The siblings before or after `node`, closest first, without the invisible times that canonicalization adds
            fn neighbors(node: Element, is_before: bool) -> Vec<Element> {
                let mut siblings = if is_before {node.preceding_siblings()} else {node.following_siblings()};
                if is_before {
                    siblings.reverse();
                }
                return siblings.into_iter().map(as_element)
                        .filter(|&sibling| !(name(sibling) == "mo" && as_text(sibling) == "\u{2062}"))
                        .collect();
            }
        }

        /// Put the 'B' of a boldface sign where Nemeth has it (Rules 19, 20, and 22.3):
        /// * after a blank or multipurpose indicator that comes before the sign
        /// * on both bars of a double bar
        /// * in an arrow, after the shape and direction indicators (bold → is ⠫⠸⠒⠒⠕, which can't use the contracted form)
        fn place_bold_sign_indicator(braille: String, text: &str) -> String {
            static ARROW: Lazy<Regex> = lazy_regex!(r"⠫(?P<direction>[⠣⠩⠘⠰]*)(?P<rest>[^⠫⠐]+)");
            let Some(sign) = braille.strip_prefix('B') else {
                return braille;
            };
            // ' ' is there when the 'm' is its own part of the char's definition (parts are joined with ' ')
            let unspaced = sign.trim_start_matches(['w', 'm', ' ']);
            let before = &sign[..sign.len() - unspaced.len()];
            if unspaced == "⠳⠳" {
                return format!("{before}B⠳B⠳");
            }
            // a negated arrow (↛) doesn't start with the shape indicator, and other shapes (□) aren't listed in boldface
            if !unspaced.starts_with('⠫') || !text.chars().all(|ch| matches!(ch, '←'..='⇿' | '⟰'..='⟿' | '⤀'..='⥿' | '⬀'..='⯿')) {
                // Rule 7.5.1: only the signs that Rules 19, 20, and 21 list have a boldface form. Any other sign is written as usual.
                let is_listed = matches!(text, "+" | "-" | "−" | "‒" | "=" | "[" | "]" | "|" | "‖");
                return if is_listed { format!("{before}B{unspaced}") } else { format!("{before}{unspaced}") };
            }
            let arrow = if unspaced == "⠫⠕" { "⠫⠒⠒⠕" } else { unspaced };
            let bold_arrow = ARROW.replace_all(arrow, |caps: &Captures| {
                let rest = &caps["rest"];
                let bold = if rest.starts_with('⠸') { "" } else { "B" };    // some, such as ⇨, are already like bold arrows
                return format!("⠫{}{bold}{rest}", &caps["direction"]);
            });
            return format!("{before}{bold_arrow}");
        }

        /// Mark a one-letter abbreviation in the text of an mtext, which `mark_word_ends` can't tell from a single letter:
        /// a known unit that is one letter and follows a space (" L", 10-20). It has the English-letter indicator 'E' (10.3),
        /// and 'A' marks its end so that no punctuation indicator comes after it (8.3.2).
        /// An abbreviation that ends with a period isn't an mtext: canonicalize makes it an mi ("c.", "m.p.h.").
        fn mark_abbreviations(braille: String, text: &str) -> String {
            static UNIT_LETTER: Lazy<Regex> = lazy_regex!(r"^(?P<space>W+)(?P<letter>C?L.)$");
            let trimmed = text.trim_matches(|ch: char| ch.is_whitespace());
            if trimmed.len() == 1 && trimmed.chars().all(|ch| ch.is_ascii_alphabetic()) &&
               trimmed.len() < text.len() && crate::canonicalize::is_known_unit_token_text(trimmed) {
                return UNIT_LETTER.replace(&braille, "${space}E${letter}A").to_string();
            }
            return braille;
        }

        /// Add 'A' after the last letter of each word so that the cleanup code knows not to add a punctuation
        /// indicator after it (8.3.2). A word has at least two letters: a single letter might be an abbreviation
        /// (Example 8-28, "c."), but it is usually a letter, which does get a punctuation indicator.
        /// The indicators that can come between the letters of a word are typeface, language, and capital indicators.
        fn mark_word_ends(braille: &str) -> String {
            let chars: Vec<char> = braille.chars().collect();
            let mut result = String::with_capacity(braille.len() + 4);
            let mut n_letters = 0;      // letters so far in the current word
            let mut i = 0;
            while i < chars.len() {
                result.push(chars[i]);
                if (chars[i] == 'L' || chars[i] == 'l') && i + 1 < chars.len() {
                    i += 1;
                    result.push(chars[i]);      // the letter
                    n_letters += 1;
                    let next_letter = chars[i+1..].iter()
                        .find(|&&ch| !"SB𝔹TIREDGVHUC".contains(ch));
                    if !matches!(next_letter, Some('L') | Some('l')) {
                        if n_letters > 1 {
                            result.push('A');
                        }
                        n_letters = 0;
                    }
                }
                i += 1;
            }
            return result;
        }
    }

    fn get_braille_ueb_chars(node: Element, text_range: Option<Range<usize>>) -> Result<String> {
        // Because in UEB typeforms and caps may extend for multiple tokens,
        //   this routine merely deals with the mathvariant attr.
        // Canonicalize has already transformed all chars it can to math alphanumerics, but not all have bold/italic 
        // The typeform/caps transforms to (potentially) word mode are handled later.
        let text = BrailleChars::substring(as_str!(as_text(node)), &text_range);
        return BrailleChars::braille_chars_with_typeforms(node, &text);
    }

    /// Translates `text` (the text of `node`) to braille chars and adds the bold, italic, and typeface markers
    /// from `node`'s mathvariant. Used by UEB and CMU (which also use the same markers in their unicode.yaml).
    fn braille_chars_with_typeforms(node: Element, text: &str) -> Result<String> {
        static HAS_TYPEFACE: Lazy<Regex> = lazy_regex!(".*?(double-struck|script|fraktur|sans-serif).*");
        static PICK_APART_CHAR: Lazy<Regex> = lazy_regex!(r"(?P<bold>B??)(?P<italic>I??)(?P<face>[S𝔹TD]??)s??(?P<cap>C??)(?P<greek>G??)(?P<accent>(?:A[⠀-⣿]+)??)(?P<char>[NL].)");
    
        let raw_math_variant = node.attribute_value("mathvariant");
        let math_variant = raw_math_variant.as_deref();
        let mut braille_chars = braille_replace_chars(text, node)?;

        // debug!("braille_chars_with_typeforms: before/after unicode.yaml: '{}'/'{}'", text, braille_chars);
        if math_variant.is_none() {         // nothing we need to do
            return Ok(braille_chars);
        }
        // mathvariant could be "sans-serif-bold-italic" -- get the parts
        // Italic typeform for digits (GTM 2.7); math letters do not get italic (GTM 1.5).
        let math_variant = math_variant.unwrap();
        let italic_ok = BrailleChars::uses_italic_typeform(as_str!(name(node)), text);
        let italic = italic_ok && math_variant.contains("italic");
        if italic && !braille_chars.contains('I') {
            braille_chars = "I".to_string() + &braille_chars;
        }
        if !italic_ok {
            braille_chars = braille_chars.replace('I', "");
        }
        let bold = math_variant.contains("bold");
        if bold && !braille_chars.contains('B') {
            braille_chars = "B".to_string() + &braille_chars;
        }
        let typeface = match HAS_TYPEFACE.find(math_variant) {
            None => "",
            Some(m) => match m.as_str() {
                "double-struck" => "𝔹",
                "script" => "T",
                "fraktur" => "D",
                "sans-serif" => "S",
                //  don't consider monospace as a typeform
                _ => "",
            },
        };
        let result = PICK_APART_CHAR.replace_all(&braille_chars, |caps: &Captures| {
            // debug!("captures: {:?}", caps);
            // debug!("  bold: {:?}, italic: {:?}, face: {:?}, cap: {:?}, char: {:?}",
            //        &caps["bold"], &caps["italic"], &caps["face"], &caps["cap"], &caps["char"]);
            if bold || !caps["bold"].is_empty() {"B"} else {""}.to_string()
                + if italic || !caps["italic"].is_empty() {"I"} else {""}
                + if !&caps["face"].is_empty() {&caps["face"]} else {typeface}
                + &caps["cap"]
                + &caps["greek"]
                + &caps["accent"]
                + &caps["char"]
        });
        return Ok(result.to_string())
    }

    fn get_braille_russian_chars(node: Element, text_range: Option<Range<usize>>) -> Result<String> {
        // Russian italic typeform for letters is left unchanged pending external advice.
        let text = BrailleChars::substring(as_str!(as_text(node)), &text_range);
        let text = add_russian_digit_group_separators(text, node);
        let braille_chars = braille_replace_chars(&text, node)?;
        let Some(raw_math_variant) = node.attribute_value("mathvariant") else {
            return Ok(braille_chars);
        };
        let math_variant = as_str!(raw_math_variant);

        let mut prefix = String::new();
        let mut suffix = String::new();
        if math_variant.contains("bold") && !braille_chars.contains('B') {
            prefix.push('⠻');
            suffix.insert(0, '⠻');
        }
        if math_variant.contains("italic") && !braille_chars.contains('I') {
            prefix.push('⠸');
            suffix.insert(0, '⠸');
        }
        let has_typeface_marker = braille_chars.contains('T')
            || braille_chars.contains('D')
            || braille_chars.contains('S')
            || braille_chars.contains('𝔹');
        if !has_typeface_marker {
            let typeface = match math_variant {
                "double-struck" | "script" | "fraktur" | "sans-serif" => Some("⠸"),
                _ => None,
            };
            if let Some(indicator) = typeface {
                prefix.push_str(indicator);
                suffix.insert_str(0, indicator);
            }
        }

        return Ok(prefix + &braille_chars + &suffix);

        fn add_russian_digit_group_separators(text: String, node: Element) -> String {
            const GROUP_SEPARATOR: char = '\u{e02a}';

            // Column arithmetic keeps the digit columns contiguous. The Russian
            // examples for this layout omit the point-3 separator even for results
            // longer than four digits.
            let mut ancestor = Some(node);
            while let Some(element) = ancestor {
                if crate::canonicalize::has_intent(element, ":column-arithmetic") {
                    return text;
                }
                ancestor = element.parent().and_then(|parent| parent.element());
            }

            let is_groupable_digit = |ch: char| ch.is_ascii_digit() || ('\u{e020}'..='\u{e029}').contains(&ch);
            let digit_count = text.chars().count();
            if digit_count <= 4 || !text.chars().all(is_groupable_digit) {
                return text;
            }

            let first_group_len = match digit_count % 3 {
                0 => 3,
                remainder => remainder,
            };
            let mut result = String::with_capacity(text.len() + digit_count / 3);
            for (index, ch) in text.chars().enumerate() {
                if index > 0 && index >= first_group_len && (index - first_group_len) % 3 == 0 {
                    result.push(GROUP_SEPARATOR);
                }
                result.push(ch);
            }
            return result;
        }
    }

    fn get_braille_cmu_chars(node: Element, text_range: Option<Range<usize>>) -> Result<String> {
        // In CMU, we need to replace spaces used for number blocks with "."
        // For other numbers, we need to add "." to create digit blocks

        let text = BrailleChars::substring(as_str!(as_text(node)), &text_range);
        let text = add_separator(text);
        // CMU: italic typeform for digits only (not math letters) -- same as UEB
        return BrailleChars::braille_chars_with_typeforms(node, &text);

        fn add_separator(text: String) -> String {
            use crate::definitions::BRAILLE_DEFINITIONS;
            if let Some(text_without_arc) = text.strip_prefix("arc") {
                // "." after arc (7.5.3)
                let is_function_name = BRAILLE_DEFINITIONS.with(|definitions| {
                    let definitions = definitions.borrow();
                    let set = definitions.get_hashset("CMUFunctionNames").unwrap();
                    return set.contains(&text);
                });
                if is_function_name {
                    return "arc.".to_string() + text_without_arc;
                }
            } 
            return text;
        }
    }

    fn get_braille_finnish_chars(mathml: Element, text_range: Option<Range<usize>>) -> Result<String> {
        // Numbers need block separators.
        // FIX: this needs to deal with typefaces properly -- currently we fall back to UEB behavior
        let math_variant = mathml.attribute_value("mathvariant");
        if math_variant.is_none() && name(mathml) == "mn" {
            let number = as_str!(as_text(mathml));
            let number =  match text_range {
                None => number,
                Some(range) => &number[range],
            };
            let number = number.replace([' ', ' '], ".");       // space and non-breaking space
            if number.is_ascii() && number.len() > 4 {
                // at this point, we know each digit is one char in the string

                //let mut braille_chars = braille_replace_chars(&number, mathml)?;
                let mut parts = number.split(',');      // decimal separator
                let int_part = parts.next().unwrap();
                let mut answer = "".to_string();
                if int_part.len() > 4 && !int_part.contains('.') {   // if it has '.'s, then assume it is already in number blocks
                    // go thru blocks of three, but start with the leading chars
                    let excess = int_part.len() % 3;
                    answer = if excess > 0 {&int_part[..excess]} else {""}.to_string();
                    for i in 0..int_part.len()/3 {
                        let start = excess + 3*i;
                        answer += ".";
                        answer += &int_part[start..start+3]
                    }
                } else {
                    answer += int_part;
                }
                if let Some(decimal_part) = parts.next() {
                    answer += ",";
                    if decimal_part.len() > 3  && !decimal_part.contains('.') {   // if it has '.'s, then assume it is already in number blocks
                        // go thru blocks of three, then add on extra chars (opposite of int loop)
                        let excess = decimal_part.len() % 3;
                        for i in 0..decimal_part.len()/3 {
                            let start = 3*i;
                            answer += &decimal_part[start..start+3];
                            if start + 3 < decimal_part.len() {
                                answer += ".";
                            }
                        }
                        if excess > 0 {
                            answer += &decimal_part[decimal_part.len()-excess..]
                        }
                    } else {
                        answer += decimal_part;
                    }
                }
                return braille_replace_chars(&answer, mathml);      // what else is possible?
            }
            // at this point, we know each digit is one char in the string
            return braille_replace_chars(&number, mathml);      // what else is possible?
        } else {
            return BrailleChars::get_braille_ueb_chars(mathml, text_range);
        }
    }

    fn get_braille_vietnam_chars(node: Element, text_range: Option<Range<usize>>) -> Result<String> {
        // this is basically the same as for ueb except:
        // 1. we deal with switching '.' and ',' if in English style for numbers
        // 2. if it is identified as a Roman Numeral, we make all but the first char lower case because they shouldn't get a cap indicator
        // 3. double letter chemical elements should NOT be part of a cap word sequence
        if name(node) == "mn" {
            // text of element is modified by these if needed
            lower_case_roman_numerals(node);
            switch_if_english_style_number(node);
        }
        let result = BrailleChars::get_braille_ueb_chars(node, text_range)?;
        return Ok(result);

        fn lower_case_roman_numerals(mn_node: Element) {
            if mn_node.attribute("data-roman-numeral").is_some() {
                // the letters are all ASCII, but there can be a non-breaking space next to them, which isn't part of the number
                let text = as_text(mn_node);
                let text = text.trim();
                if !text.is_ascii() || text.is_empty() {
                    return;
                }
                let mut new_text = String::from(&text[..1]);
                new_text.push_str(text[1..].to_ascii_lowercase().as_str());    // works for single char too
                mn_node.set_text(&new_text);
            }
        }
        fn switch_if_english_style_number(mn_node: Element) {
            let text = as_text(mn_node);
            let dot = text.find('.');
            let comma = text.find(',');
            match (dot, comma) {
                (None, None) => (),
                (Some(dot), Some(comma)) => {
                    if comma < dot {
                        // switch dot/comma -- using "\x01" as a temp when switching the two chars
                        let switched = text.replace('.', "\x01").replace(',', ".").replace('\x01', ",");
                        mn_node.set_text(&switched);
                    }
                },
                (Some(dot), None) => {
                    // If it starts with a '.', a leading 0, or if there is only one '.' and not three chars after it
                    if dot==0 ||
                       (dot==1 && text.starts_with('0')) ||
                       (text[dot+1..].find('.').is_none() && text[dot+1..].len()!=3) {
                        mn_node.set_text(&text.replace('.', ","));
                    }
                },
                (None, Some(comma)) => {
                    // if there is more than one ",", than it can't be a decimal separator
                    if text[comma+1..].find(',').is_some() {
                        mn_node.set_text(&text.replace(',', "."));
                    }
                },
            }
        }

    }


    fn is_in_enclosed_list(node: Element) -> bool {
        // Nemeth Rule 10 defines an enclosed list:
        // 1: begins and ends with fence
        // 2: FIX: not implemented -- must contain no word, abbreviation, ordinal or plural ending
        // 3: function names or signs of shape and the signs which follow them are a single item (not a word)
        // 4: an item of the list may be an ellipsis or any sign used for omission
        // 5: no relational operator may appear within the list
        // 6: the list must have at least 2 items.
        //       Items are separated by commas, can not have other punctuation (except ellipsis and dash)

        // BrailleChars() on a string creates a temporary leaf not in the tree (e.g., BrailleMessages text)
        if node.parent().is_none() {
            return false;
        }
        let mut parent = get_parent(node);
        while name(parent) == "mrow" {
            if IsBracketed::is_bracketed(parent, "", "", true, false) {
                for child in parent.children() {
                    if !child_meets_conditions(as_element(child)) {
                        return false;
                    }
                }
                return true;
            }
            parent = get_parent(parent);
        }
        return false;

        fn child_meets_conditions(node: Element) -> bool {
            let name = as_str!(name(node));
            return match name {
                "mi" | "mn" => true,
                "mo"  => !crate::canonicalize::is_relational_op(node),
                "mtext" | "ms" => {
                    let raw_text = as_text(node);
                    let text = raw_text.trim();
                    return text=="?" || text=="-?-" || text.is_empty();
                },
                "mrow" => {
                    if IsBracketed::is_bracketed(node, "", "", false, false) {
                        return child_meets_conditions(as_element(node.children()[1]));
                    } else {
                        for child in node.children() {
                            if !child_meets_conditions(as_element(child)) {
                                return false;
                            }
                        }
                    }  
                    true      
                },
                "menclose" => {
                    if let Some(notation) = node.attribute_value("notation").as_deref() {
                        if notation != "box" {
                            return false;
                        }
                        let child = as_element(node.children()[0]);     // menclose has exactly one child
                        return is_leaf(child) && as_text(child) == "?";
                    }
                    return false;
                },
                _ => {
                    for child in node.children() {
                        if !child_meets_conditions(as_element(child)) {
                            return false;
                        }
                    }
                    true
                },
            }
        }
    }

    /// Extract the `char`s from `str` within `range` (these are chars, not byte offsets)
    fn substring(str: &str, text_range: &Option<Range<usize>>) -> String {
        return match text_range {
            None => str.to_string(),
            Some(range) => str.chars().skip(range.start).take(range.end - range.start).collect(),
        }
    }
}

impl Function for BrailleChars {
    /**
     * Returns a string with the correct number of nesting chars (could be an empty string)
     * @param(node) -- current node or string
     * @param(char) -- char (string) that should be repeated
     * Note: as a side effect, an attribute with the value so repeated calls to this or a child will be fast
     */
    fn evaluate<'d>(&self,
                        context: &context::Evaluation<'_, 'd>,
                        args: Vec<Value<'d>>)
                        -> StdResult<Value<'d>, XPathError>
    {
        use crate::canonicalize::create_mathml_element;
        let mut args = Args(args);
        if let Err(e) = args.exactly(2).or_else(|_| args.exactly(4)) {
            return Err( XPathError::Other { what: format!("BrailleChars requires 2 or 4 args: {e}") });
        };

        let range = if args.len() == 4 {
            let end = args.pop_number()? as usize - 1;      // non-inclusive at end, 0-based
            let start = args.pop_number()? as usize - 1;    // inclusive at start, a 0-based
            Some(start..end)
        } else {
            None
        };
        let braille_code = args.pop_string()?;
        let v: Value<'_> = args.0.pop().ok_or(XPathError::ArgumentMissing)?;
        let node = match v {
            Value::Nodeset(nodes) => {
                validate_one_node(nodes, "BrailleChars")?.element().unwrap()
            },
            Value::Number(n) => {
                let new_node = create_mathml_element(&context.node.document(), "mn");
                new_node.set_text(&n.to_string());
                new_node
            },
            Value::String(s) => {
                let new_node = create_mathml_element(&context.node.document(), "mi");   // FIX: try to guess mi vs mo???
                new_node.set_text(&s);
                new_node
            },
            _ => {
                return Ok( Value::String("".to_string()) ) // not an element, so nothing to do
            },
        };

        if !is_leaf(node) {
            return Err( XPathError::Other { what: format!("BrailleChars called on non-leaf element '{}'", mml_to_string(node)) } );
        }
        return Ok( Value::String( BrailleChars::get_braille_chars(node, &braille_code, range)? ) );
    }
}

pub struct NeedsToBeGrouped;
impl NeedsToBeGrouped {
    // ordinals often have an irregular start (e.g., "half") before becoming regular.
    // if the number is irregular, return the ordinal form, otherwise return 'None'.
    fn needs_grouping_for_cmu(element: Element, _is_base: bool) -> bool {
        let node_name = name(element);
        let children = element.children();
        if node_name == "mrow" {
            // check for bracketed exprs
            if IsBracketed::is_bracketed(element, "", "", false, true) {
                return false;
            }

            // check for prefix and postfix ops at start or end (=> len()==2, prefix is first op, postfix is last op)
            // Letter-like operators such as ∂ are grouped with what follows them (CMU 9.3: ∂f/∂x is ⠢⠸⠙⠋⠔⠲⠢⠸⠙⠭⠔), unlike n! or -x.
            if children.len() == 2 &&
                (name(as_element(children[0])) == "mo" || name(as_element(children[1])) == "mo") &&
                !starts_with_letter_like_operator(element) {
                return false;
            }

            if children.len() != 3 {  // ==3, need to check if it a linear fraction
                return true;
            }
            let operator = as_element(children[1]);
            if name(operator) != "mo" || as_text(operator) != "/" {
                return true;
            }
        }

        if !(node_name == "mrow" || node_name == "mfrac") {
            return false;
        }
        // check for numeric fractions (regular fractions need brackets, not numeric fractions), either as an mfrac or with "/"
        // if the fraction starts with a "-", it is still a numeric fraction that doesn't need parens
        let mut numerator = as_element(children[0]);
        let denominator = as_element(children[children.len()-1]);
        let decimal_separator = crate::interface::get_preference("DecimalSeparators").unwrap()
                                                        .chars().next().unwrap_or('.');
        if is_integer(denominator, decimal_separator) {
            // check numerator being either an integer "- integer"
            if name(numerator) == "mrow" {
                let numerator_children = numerator.children();
                if !(numerator_children.len() == 2 &&
                        name(as_element(numerator_children[0])) == "mo" &&
                        as_text(as_element(numerator_children[0])) == "-") {
                    return true;
                }
                numerator = as_element(numerator_children[1]);
            }
            return !is_integer(numerator, decimal_separator);
        }
        return true;

        fn is_integer(mathml: Element, decimal_separator: char) -> bool {
            return name(mathml) == "mn" && !as_text(mathml).contains(decimal_separator)
        }

        /// Returns true if `mrow` starts with an operator that is a letter or looks like one, as in "∂x", "∆x", or "ⅆx".
        fn starts_with_letter_like_operator(mrow: Element) -> bool {
            let first = as_element(mrow.children()[0]);
            return name(first) == "mo" && matches!(as_str!(as_text(first)), "∂" | "𝜕" | "∆" | "Δ" | "∇" | "ⅆ" | "ⅅ");
        }
    }

    fn needs_grouping_for_french(mathml: Element, _is_base: bool) -> bool {
        // French rules are from p26: Blocks (also mentioned elsewhere in the spec)
        // if we have a "- xxx", we treat the MathML as if it were just "xxx".
        //   apparently, based on function_partial_derivative_14_1_04, the same goes for '∂' -- generalizing to all prefix ops...
        // Grouping is also needed if what follows (w/o regard to structure) is a digit or letter.
        // use crate::xpath_functions::IsInDefinition;
        let children = mathml.children();
        let mathml = if name(mathml) == "mrow" && children.len() == 2 &&
                                     name(as_element(children[0])) == "mo" {    // assuming it is a prefix op since it starts an mrow
            as_element(children[1])
        } else {
            mathml
        };

        debug!("needs_grouping_for_french: mathml (sans '-') = {}", mml_to_string(mathml));
        let node_name = as_str!(name(mathml));
        let children = mathml.children();
        match node_name {
            "mn" | "mi" | "mtext" => {
                return as_text(mathml).contains(char::is_whitespace);
            },
            "mo" => { return as_text(mathml).chars().nth(1).is_some(); },  // guessing that single chars operator don't need grouping based on set_not_belong_tor_6_4_04
            "ms" => {
                return false; // FIX: is this true? Do quotes group the contents?
            },
            "mrow" => {
                if IsBracketed::is_bracketed(mathml, "", "", false, false) {
                    return false;
                }
                // look for "a", "a b", etc -- last example on p26 shows "b d" doesn't need grouping
                // also apparently brackets are also acceptable (see last example on p43 where numerator isn't grouped)
                if children.iter().enumerate().all(|(i, &child)| {
                    let child = as_element(child);
                    if i % 2 == 1 {
                        name(child) == "mo" && as_text(child) == "\u{2062}"   // invisible times
                    } else {
                        name(child) == "mi" || (name(child) == "mrow" && IsBracketed::is_bracketed(child, "", "", false, false))
                    }
                }) {
                    return false;
                }
                return !(
                    children.len() == 3 &&
                    name(as_element(children[0])) == "mi" &&  // maybe don't need this check? E.g, sin^2 x.
                    name(as_element(children[1])) == "mo" && as_text(as_element(children[1])) == "\u{2061}"
                );
            },
            _ => return true,
        }
    }

    /// True if 'mathml' is more than one "element" (数学・情報処理点字表記解説 2019年版, p. 11).
    /// One element: an unsigned number, a letter, a fraction, a letter with a lower script or primes, and anything in brackets.
    /// Not one element: anything with a sign, a product, a root, or a power.
    /// A script belongs to the element before it, so a base with more than one element needs parentheses. Names such as "sin" don't.
    fn needs_grouping_for_japanese(mathml: Element, is_base: bool) -> bool {
        if is_base {
            return match as_str!(name(mathml)) {
                "mrow" => !IsBracketed::is_bracketed(mathml, "", "", false, true),
                "msqrt" | "mroot" => true,
                "msup" | "msubsup" => NeedsToBeGrouped::needs_grouping_for_japanese(mathml, false),
                "mmultiscripts" => mathml.children().iter().skip(1).map(|child| as_element(*child))
                    .take_while(|script| name(*script) != "mprescripts")
                    .skip(1).step_by(2)             // the upper scripts
                    .any(|script| !(name(script) == "none" || is_leaf(script) && as_text(script).chars().all(|ch| "′″‴⁗'".contains(ch)))),
                "mtext" => {
                    // a calculation in one element, such as "たて+1"
                    let text = half_width(as_str!(as_text(mathml)));
                    let is_bracketed = text.starts_with(['(', '[', '{']) && text.find([')', ']', '}']) == Some(text.len() - 1);
                    let inside = text.trim_matches(is_operator_in_japanese);
                    !is_bracketed && text.chars().any(|ch| ch.is_ascii_digit() || is_japanese_char(ch)) && inside.contains(|ch| "+-−±∓×÷⋅=".contains(ch))
                },
                _ => false,
            };
        }
        match as_str!(name(mathml)) {
            "mn" | "mfrac" | "msub" => return false,
            "mi" | "mo" | "mtext" => {
                // Japanese words are always enclosed (p. 6), and the points of a figure are one element (p. 39)
                let text = half_width(as_str!(as_text(mathml)));
                return text.chars().count() > 1 && !text.chars().all(|ch| ch.is_ascii_uppercase()) &&
                       (!text.chars().any(is_japanese_char) || text.chars().any(is_operator_in_japanese));
            },
            "msup" | "msubsup" => {
                let children = mathml.children();
                let script = as_element(children[children.len() - 1]);
                return !(is_leaf(script) && as_text(script).chars().all(|ch| "′″‴⁗'".contains(ch)));
            },
            "mrow" => {
                // a function and its argument, such as "log x", isn't grouped (p. 35)
                let children = mathml.children();
                if children.len() == 3 && is_leaf(as_element(children[1])) && as_text(as_element(children[1])) == "\u{2061}" {
                    return NeedsToBeGrouped::needs_grouping_for_japanese(as_element(children[2]), false);
                }
                return !IsBracketed::is_bracketed(mathml, "", "", false, true);
            },
            _ => return true,
        }
    }

    fn needs_grouping_for_swedish(mathml: Element, is_base: bool) -> bool {
        use crate::xpath_functions::IsInDefinition;
        let mut node_name = as_str!(name(mathml));
        if mathml.attribute_value("data-roman-numeral").is_some() {
            node_name = "mi";           // roman numerals don't follow number rules
        }

        match node_name {
            "mn" => return false,
            "mi" | "mo" | "mtext" => {
                let text = as_str!(as_text(mathml));
                let parent = get_parent(mathml);   // there is always a "math" node
                let parent_name = name(parent);   // there is always a "math" node
                if is_base && (parent_name == "msub" || parent_name == "msup" || parent_name == "msubsup") && !text.contains([' ', '\u{00A0}']) {
                    return false;
                }
                let mut chars = text.chars();
                let first_char = chars.next().unwrap();             // canonicalization assures it isn't empty;
                let is_one_char = chars.next().is_none();
                // '¨', etc., brailles as two chars -- there probably is some exception list but I haven't found it -- these are the ones I know about
                return !((is_one_char && !['¨', '″', '‴', '⁗'].contains(&first_char)) ||                       // clause 8
                            // "lim", "cos", etc., appear not to get parens, but the rules don't mention it (tests show it)
                            IsInDefinition::is_defined_in(text, &SPEECH_DEFINITIONS, "FunctionNames").unwrap() ||
                            IsInDefinition::is_defined_in(text, &SPEECH_DEFINITIONS, "Arrows").unwrap() ||          // clause 4
                            IsInDefinition::is_defined_in(text, &SPEECH_DEFINITIONS, "GeometryShapes").unwrap());   // clause 5
            },
            "mrow" => {
                // check for bracketed exprs
                if IsBracketed::is_bracketed(mathml, "", "", false, true) {
                    return false;
                }

                // check for prefix at start
                // example 7.12 has "2-" in superscript and is grouped, so we don't consider postfix ops
                let children = mathml.children();
                if children.len() == 2 &&
                    (name(as_element(children[0])) == "mo") {
                    return false;
                }
                return true;
            },
            "mfrac" => {
                // exclude simple fractions -- they are not bracketed with start/end marks
                let children = mathml.children();
                return !(NeedsToBeGrouped::needs_grouping_for_swedish(as_element(children[0]), true) ||
                         NeedsToBeGrouped::needs_grouping_for_swedish(as_element(children[0]), true));
            },
            // At least for msup (Ex 7.7, and 7.32 and maybe more), spec seems to feel grouping is not needed.
            // "msub" | "msup" | "msubsup" | "munder" | "mover" | "munderover" => return true,
            "mtable" => return true,    // Fix: should check for trivial cases that don't need grouping
            _ => return false,
        }
    }

    /// Returns true if the element needs grouping symbols
    /// Bases need extra attention because if they are a number and the item to the left is one, that needs distinguishing
    fn needs_grouping_for_ueb(mathml: Element, is_base: bool) -> bool {
        // From GTM 7.1
        // 1. An entire number, i.e. the initiating numeric symbol and all succeeding symbols within the numeric mode thus
        //     established (which would include any interior decimal points, commas, separator spaces, or simple numeric fraction lines).
        // 2. An entire general fraction, enclosed in fraction indicators.
        // 3. An entire radical expression, enclosed in radical indicators.
        // 4. An arrow.
        // 5. An arbitrary shape.
        // 6. Any expression enclosed in matching pairs of round parentheses, square brackets or curly braces.
        // 7. Any expression enclosed in the braille grouping indicators.   [Note: not possible here]
        // 8. If none of the foregoing apply, the item is simply the [this element's] individual symbol.

        use crate::xpath_functions::IsInDefinition;
        let mut node_name = as_str!(name(mathml));
        if mathml.attribute_value("data-roman-numeral").is_some() {
            node_name = "mi";           // roman numerals don't follow number rules
        }
        match node_name {
            "mn" => {   
                if !is_base {
                    return false;
                }                                                                                        // clause 1
                // two 'mn's can be adjacent, in which case we need to group the 'mn' to make it clear it is separate (see bug #204)
                let parent = get_parent(mathml);   // there is always a "math" node
                let grandparent = if name(parent) == "math" {parent} else {get_parent(parent)};
                if name(grandparent) != "mrow" {
                    return false;
                }
                let preceding = parent.preceding_siblings();
                if preceding.len()  < 2 {
                    return false;
                }
                // any 'mn' would be separated from this node by invisible times
                let previous_child = as_element(preceding[preceding.len()-1]);
                if name(previous_child) == "mo" && as_text(previous_child) == "\u{2062}" {
                    let previous_child = as_element(preceding[preceding.len()-2]);
                    return name(previous_child) == "mn"
                } else {
                    return false;
                }
            },
            "mi" | "mo" | "mtext" => {
                let text = as_str!(as_text(mathml));
                let parent = get_parent(mathml);   // there is always a "math" node
                let parent_name = name(parent);   // there is always a "math" node
                if is_base && (parent_name == "msub" || parent_name == "msup" || parent_name == "msubsup") && !text.contains([' ', '\u{00A0}']) {
                    return false;
                }
                let mut chars = text.chars();
                let first_char = chars.next().unwrap();             // canonicalization assures it isn't empty;
                let is_one_char = chars.next().is_none();
                // '¨', etc., brailles as two chars -- there probably is some exception list but I haven't found it -- these are the ones I know about
                return !((is_one_char && !['¨', '″', '‴', '⁗'].contains(&first_char)) ||                       // clause 8
                            // "lim", "cos", etc., appear not to get parens, but the rules don't mention it (tests show it)
                            IsInDefinition::is_defined_in(text, &SPEECH_DEFINITIONS, "FunctionNames").unwrap() ||
                            IsInDefinition::is_defined_in(text, &SPEECH_DEFINITIONS, "Arrows").unwrap() ||          // clause 4
                            IsInDefinition::is_defined_in(text, &SPEECH_DEFINITIONS, "GeometryShapes").unwrap());   // clause 5
            },
            "mfrac" => return false,                                                     // clause 2 (test GTM 8.2(4) shows numeric fractions are not special)                                 
            "msqrt" | "mroot" => return false,                                           // clause 3
                    // clause 6 only mentions three grouping chars, I'm a little suspicious of that, but that's what it says
            "mrow" => return !(IsBracketed::is_bracketed(mathml, "(", ")", false, false) ||  
                                IsBracketed::is_bracketed(mathml, "[", "]", false, false) || 
                                IsBracketed::is_bracketed(mathml, "{", "}", false, false) ),
            "msub" | "msup" | "msubsup" => {
                // I'm a little dubious about the false value, but see GTM 7.7(2)
                if !is_base {
                    return true;
                } 
                // need to group nested scripts in base -- see GTM 12.2(2)                                         
                let parent = get_parent(mathml);   // there is always a "math" node
                let parent_name = name(parent);   // there is always a "math" node
                return parent_name == "munder" || parent_name == "mover" || parent_name == "munderover";
            },
            _ => return true,
        }

    }
}

impl Function for NeedsToBeGrouped {
    // convert a node to an ordinal number
    fn evaluate<'d>(&self,
                        _context: &context::Evaluation<'_, 'd>,
                        args: Vec<Value<'d>>)
                        -> StdResult<Value<'d>, XPathError>
    {
        let mut args = Args(args);
        args.exactly(3)?;
        let is_base = args.pop_boolean()?;
        let braille_code = args.pop_string()?;
        let node = validate_one_node(args.pop_nodeset()?, "NeedsToBeGrouped")?;
        if let Node::Element(e) = node {
            let answer = match get_braille_code(&braille_code) {
                Some(code) => code.needs_grouping(e, is_base)?,
                None => return Err(XPathError::Other { what: format!("NeedsToBeGrouped: braille code arg '{braille_code:?}' is not a known code ('UEB', 'CMU', or 'Swedish')") }),
            };
            return Ok( Value::Boolean( answer ) );
        }

        return Err(XPathError::Other { what: format!("NeedsToBeGrouped: first arg '{node:?}' is not a node") });
    }
}
    
    
    
#[cfg(test)]
mod tests {
    use super::*;
    #[allow(unused_imports)]
    use crate::init_logger;
    use crate::interface::*;
    use log::debug;

    fn braille_test<F>(f: F) -> Result<()>
    where
        F: FnOnce() -> Result<()> + std::panic::UnwindSafe,
    {
        use std::panic::{catch_unwind, AssertUnwindSafe};
        init_panic_handler();
        let result = catch_unwind(AssertUnwindSafe(f));
        return report_any_panic(result);
    }

    fn init_braille_mathml(mathml: &str) -> Result<()> {
        use std::panic::{catch_unwind, AssertUnwindSafe};
        init_panic_handler();
        let result = catch_unwind(AssertUnwindSafe(|| {
            set_rules_dir(super::super::abs_rules_dir_path())?;
            set_mathml(mathml)?;
            return Ok( () );
        }));
        return report_any_panic(result);
    }

    #[test]
    fn handle_optional_grouping_no_markers() {
        assert_eq!(finnish_handle_optional_grouping("NnW⠴"), "NnW⠴");
    }

    #[test]
    fn handle_optional_grouping_w_becomes_parens() {
        assert_eq!(finnish_handle_optional_grouping("⸨W⠴⸩"), "(W⠴)");
        assert_eq!(finnish_handle_optional_grouping("⸨𝐖N⸩"), "(𝐖N)");
        assert_eq!(finnish_handle_optional_grouping("N⠙WWL⠭W⠌⸨N⠋WW(N⠁WW⠤L⠭)⸩"), "N⠙WWL⠭W⠌(N⠋WW(N⠁WW⠤L⠭))");
    }

    #[test]
    fn handle_optional_grouping_whitespace_without_w_drops_markers() {
        assert_eq!(finnish_handle_optional_grouping("⸨⠀⸩"), "⠀");
        assert_eq!(finnish_handle_optional_grouping("Nn⸨ ⸩W⠴"), "Nn W⠴");
    }

    #[test]
    fn handle_optional_grouping_no_whitespace_drops_markers() {
        assert_eq!(finnish_handle_optional_grouping("⸨⠴⸩"), "⠴");
        assert_eq!(finnish_handle_optional_grouping("Nn⸨N⸩"), "NnN");
    }

    #[test]
    fn handle_optional_grouping_multiple_pairs() {
        assert_eq!(finnish_handle_optional_grouping("a⸨W⸩b⸨⠀⸩c"), "a(W)b⠀c");
    }

    #[test]
    fn handle_optional_grouping_unbalanced_start() {
        assert_eq!(finnish_handle_optional_grouping("x⸨y"), "x⸨y");
    }

    #[test]
    fn handle_optional_grouping_outside_grouping() {
        assert_eq!(finnish_handle_optional_grouping("⸨(N)⸩"), "(N)");      // matched () on inner
        assert_eq!(finnish_handle_optional_grouping("⸨[N]⸩"), "[N]");      // matched [] on inner
        assert_eq!(finnish_handle_optional_grouping("⸨[NW)⸩"), "([NW))");    // mismatched, but no whitespace so no wrapping
        assert_eq!(finnish_handle_optional_grouping("⸨[N)⸩"), "[N)");    // mismatched, but no whitespace so no wrapping
        assert_eq!(finnish_handle_optional_grouping("⸨W⠴)⸩"), "(W⠴))");    // trailing ) only
        assert_eq!(finnish_handle_optional_grouping("⸨W⠤⸩"), "(W⠤)");    // still wrap when no edge brackets
        assert_eq!(finnish_handle_optional_grouping("(⸨W⠴⸩)"), "(W⠴)");  // not "((W⠴))"
        assert_eq!(finnish_handle_optional_grouping("L⠇L⠊L⠍↓⸨L⠭W⠤⠱WN⠚↑⸨⠖⸩⸩ZL⠋(L⠭)"), "L⠇L⠊L⠍↓(L⠭W⠤⠱WN⠚↑⠖)ZL⠋(L⠭)");
    }

    #[test]
    fn ueb_highlight_24() -> Result<()> {       // issue 24
        return braille_test(|| {
        let mathml_str = "<math display='block' id='id-0'>
            <mrow id='id-1'>
                <mn id='id-2'>4</mn>
                <mo id='id-3'>&#x2062;</mo>
                <mi id='id-4'>a</mi>
                <mo id='id-5'>&#x2062;</mo>
                <mi id='id-6'>c</mi>
            </mrow>
        </math>";
        init_braille_mathml(mathml_str)?;
        set_preference("BrailleCode", "UEB")?;
        set_preference("BrailleNavHighlight", "All")?;
        let braille = get_braille("id-2")?;
        assert_eq!("⣼⣙⠰⠁⠉", braille);
        set_navigation_node("id-2", 0)?;
        assert_eq!( get_braille_position()?, (0,2));

        let braille = get_braille("id-4")?;
        assert_eq!("⠼⠙⣰⣁⠉", braille);
        set_navigation_node("id-4", 0)?;
        assert_eq!( get_braille_position()?, (2,4));
        return Ok( () );
        });
    }
    
    /// Nemeth separates table rows with "⣍", which has dots 7 & 8 like a highlighted char.
    /// It must not be taken as part of the highlight: only the navigation node is highlighted.
    #[test]
    fn nemeth_highlight_table_row_separator() -> Result<()> {
        return braille_test(|| {
        let mathml_str = "<math id='m'><mtable id='t'>
                <mtr id='r1'><mtd id='d1'><mi id='x'>x</mi></mtd><mtd id='d2'><mn id='three'>3</mn></mtd></mtr>
                <mtr id='r2'><mtd id='d3'><mi id='y'>y</mi></mtd><mtd id='d4'><mn id='one'>1</mn></mtd></mtr>
            </mtable></math>";
        init_braille_mathml(mathml_str)?;
        set_preference("BrailleCode", "Nemeth")?;
        set_preference("BrailleNavHighlight", "All")?;
        assert_eq!(get_braille("x")?, "⣰⣭⠀⠼⠒⠀⣍⠽⠀⠼⠂");
        set_navigation_node("x", 0)?;
        assert_eq!(get_braille_position()?, (0,2));
        assert_eq!(get_braille("three")?, "⠰⠭⠀⣼⣒⠀⣍⠽⠀⠼⠂");
        set_navigation_node("three", 0)?;
        assert_eq!(get_braille_position()?, (3,5));
        assert_eq!(get_braille("y")?, "⠰⠭⠀⠼⠒⠀⣍⣽⠀⠼⠂");
        set_navigation_node("y", 0)?;
        assert_eq!(get_braille_position()?, (7,8));
        set_preference("BrailleNavHighlight", "Off")?;
        assert_eq!(get_braille("x")?, "⠰⠭⠀⠼⠒⠀⣍⠽⠀⠼⠂");
        return Ok( () );
        });
    }

    /// The double capital sign "⠠⠠" at the start of the braille was counted as three chars, which was a crash.
    /// The highlight and the position must start at the first "⠠".
    #[test]
    fn nemeth_highlight_double_capital_at_start() -> Result<()> {
        return braille_test(|| {
        init_braille_mathml("<math id='m'><mi id='x'>II</mi></math>")?;
        set_preference("BrailleCode", "Nemeth")?;
        set_preference("BrailleNavHighlight", "All")?;
        assert_eq!(get_braille("x")?, "⣠⣠⣊⣊");
        set_navigation_node("x", 0)?;
        assert_eq!(get_braille_position()?, (0,4));
        set_preference("BrailleNavHighlight", "FirstChar")?;
        assert_eq!(get_braille("x")?, "⣠⠠⠊⠊");
        return Ok( () );
        });
    }

    /// Not all of the characters are braille cells in ASCIIMath or if a preference isn't braille, so the highlight can't be adjusted.
    /// This used to crash: "𝑏" was taken for Nemeth's marker for a highlighted baseline indicator, and each character for 3 bytes.
    /// The positions are for all of the expression, and they count characters, not bytes.
    #[test]
    fn highlight_if_not_only_braille_cells() -> Result<()> {
        return braille_test(|| {
        init_braille_mathml("<math id='m'><mrow id='r'><mi id='b'>𝑏</mi><mo id='p'>+</mo><mi id='x' mathvariant='sans-serif'>x</mi></mrow></math>")?;
        set_preference("BrailleCode", "ASCIIMath")?;
        for highlight_style in ["Off", "FirstChar", "EndPoints", "All"] {
            set_preference("BrailleNavHighlight", highlight_style)?;
            assert_eq!(get_braille("")?, "𝑏+sf x");
            assert_eq!(get_braille("b")?, "𝑏+sf x");
            set_navigation_node("x", 0)?;
            assert_eq!(get_braille_position()?, (0, 6));
            assert_eq!(crate::interface::get_navigation_node_from_braille_position(5)?.0, "r");
        }

        set_preference("BrailleCode", "UEB")?;
        set_preference("UEB_SansSerif", "XX")?;
        let braille = get_braille("")?;
        assert_eq!(braille, "⠃⠐⠖XX⠆⠭");
        assert_eq!(get_braille("x")?, "⠃⠐⠖XX⠆⣭");      // the rules still mark the cells
        assert_eq!(get_braille_position()?, (0, 7));
        for position in 0..braille.chars().count() {
            crate::interface::get_navigation_node_from_braille_position(position)?;
        }
        return Ok( () );
        });
    }

    /// The highlight must not include the end of the symbol that is before the indicators (here, "⠬").
    #[test]
    fn nemeth_highlight_indicators_after_symbol() -> Result<()> {
        return braille_test(|| {
        for (leaf, expected) in [
            ("<mi id='x'>A</mi>", "⠽⠬⣠⣁"),         // capital
            ("<mi id='x'>AB</mi>", "⠽⠬⣠⣠⣁⣃"),      // word in capitals
            ("<mi id='x'>Σ</mi>", "⠽⠬⣨⣠⣎"),        // Greek capital
            ("<mi id='x'>ш</mi>", "⠽⠬⣈⣈⣱"),        // Russian
        ] {
            init_braille_mathml(&format!("<math id='m'><mi id='y'>y</mi><mo id='p'>+</mo>{leaf}</math>"))?;
            set_preference("BrailleCode", "Nemeth")?;
            set_preference("BrailleNavHighlight", "All")?;
            assert_eq!(get_braille("x")?, expected, "{leaf}");
        }
        return Ok( () );
        });
    }

    /// A typeform indicator before the script or the Russian indicator is part of the highlight.
    #[test]
    fn nemeth_highlight_typeform_and_alphabet() -> Result<()> {
        return braille_test(|| {
        init_braille_mathml("<math id='m'><mi id='x' mathvariant='script'>ш</mi></math>")?;
        set_preference("BrailleCode", "Nemeth")?;
        set_preference("BrailleNavHighlight", "All")?;
        assert_eq!(get_braille("x")?, "⣈⣈⣈⣱");
        init_braille_mathml("<math id='m'><mn id='x' mathvariant='bold-script'>7</mn></math>")?;
        assert_eq!(get_braille("x")?, "⣸⣈⣼⣶");
        return Ok( () );
        });
    }

    /// Highlighting and finding the position need each cell to be a braille character. In French and Russian, some characters
    /// before the navigation node used to be print characters: that crashed or changed those characters.
    #[test]
    fn highlight_after_characters_from_general_code() -> Result<()> {
        return braille_test(|| {
        for (code, text, expected, position) in [
            ("French", "?", "⠢⣭", (1, 2)),
            ("French", "∝", "⠐⠌⠭⠣⠣⠡⠙⣭", (7, 8)),       // spelled in hex: \x221d
            ("Russian", "$", "⠈⠙⣠⣭", (2, 4)),
        ] {
            init_braille_mathml(&format!("<math id='m'><mtext id='t'>{text}</mtext><mi id='x'>x</mi></math>"))?;
            set_preference("BrailleCode", code)?;
            set_preference("BrailleNavHighlight", "All")?;
            assert_eq!(get_braille("x")?, expected, "{code} {text}");
            set_navigation_node("x", 0)?;
            assert_eq!(get_braille_position()?, position, "{code} {text}");
        }
        return Ok( () );
        });
    }

    /// msubsup becomes a power of a subscripted base in the intent tree: navigation can be on that base (v₀), which is not
    /// in the MathML. Its braille is that of the nearest node that is in the MathML (the msubsup), not an error.
    #[test]
    fn highlight_intent_only_navigation_node() -> Result<()> {
        return braille_test(|| {
        init_braille_mathml("<math id='m'><msubsup id='s'><mi id='v'>v</mi><mn id='zero'>0</mn><mi id='x'>x</mi></msubsup></math>")?;
        set_preference("BrailleCode", "Nemeth")?;
        set_preference("BrailleNavHighlight", "All")?;
        set_preference("NavMode", "Enhanced")?;
        do_navigate_command("ZoomIn")?;
        assert_eq!(get_navigation_mathml_id()?, ("s".to_string(), 1));
        assert_eq!(get_navigation_braille()?, "⠧⠴⠘⠭");
        assert_eq!(get_braille("s")?, "⣧⣴⣘⣭");
        assert_eq!(get_braille_position()?, (0,4));
        return Ok( () );
        });
    }

    #[test]
    fn ueb_lower_word_sign_contractions() -> Result<()> {
        return braille_test(|| {
        init_braille_mathml("<math><mtext>distance</mtext></math>")?;
        set_preference("BrailleCode", "UEB")?;
        let distance = get_braille("")?;
        // RUEB 10.6.1 / 10.10.4: distance at word start uses dis lower groupsign
        assert_eq!(distance, "⠲⠞⠨⠑", "dis lower groupsign at word start: got '{distance}'");
        // After fraction open (not a RUEB 10.6.2 word start), dis must not apply; st+ance may.
        init_braille_mathml("<math><mfrac><mtext>distance</mtext><mtext>time</mtext></mfrac></math>")?;
        let frac = get_braille("")?;
        assert!(!frac.contains("⠲"), "dis wrongly used after fraction open: got '{frac}'");
        assert!(frac.contains("⠙⠊⠌⠨⠑") || frac.contains("⠙⠊⠎⠞⠁⠝⠉⠑"),
            "expected st+ance or uncontracted distance after fraction open: got '{frac}'");
        init_braille_mathml("<math><mtext>include</mtext></math>")?;
        assert!(get_braille("")?.starts_with("⠔"), "in lower groupsign at word start");
        return Ok(());
        });
    }

    #[test]
    // This test probably should be repeated for each braille code and be taken out of here
    fn find_mathml_from_braille() -> Result<()> { 
        return braille_test(|| {
        use std::time::Instant;
        let mathml_str = "<math id='id-0'>
        <mrow data-changed='added' id='id-1'>
          <mi id='id-2'>x</mi>
          <mo id='id-3'>=</mo>
          <mfrac id='id-4'>
            <mrow id='id-5'>
              <mrow data-changed='added' id='id-6'>
                <mo id='id-7'>-</mo>
                <mi id='id-8'>b</mi>
              </mrow>
              <mo id='id-9'>±</mo>
              <msqrt id='id-10'>
                <mrow data-changed='added' id='id-11'>
                  <msup id='id-12'>
                    <mi id='id-13'>b</mi>
                    <mn id='id-14'>2</mn>
                  </msup>
                  <mo id='id-15'>-</mo>
                  <mrow data-changed='added' id='id-16'>
                    <mn id='id-17'>4</mn>
                    <mo data-changed='added' id='id-18'>&#x2062;</mo>
                    <mi id='id-19'>a</mi>
                    <mo data-changed='added' id='id-20'>&#x2062;</mo>
                    <mi id='id-21'>c</mi>
                  </mrow>
                </mrow>
              </msqrt>
            </mrow>
            <mrow id='id-22'>
              <mn id='id-23'>2</mn>
              <mo data-changed='added' id='id-24'>&#x2062;</mo>
              <mi id='id-25'>a</mi>
            </mrow>
          </mfrac>
        </mrow>
       </math>";
        init_braille_mathml(mathml_str)?;
        set_preference("BrailleNavHighlight", "Off")?;

        set_preference("BrailleCode", "Nemeth")?;
        let _braille = get_braille("")?;
        let answers= &[2, 3, 3, 3, 3, 4, 7, 8, 9, 9,   10, 13, 12, 14, 12, 15, 17, 19, 21, 10,   4, 23, 25, 4];
        let answers = answers.map(|num| format!("id-{}", num));
        debug!("\n*** Testing Nemeth ***");
        for (i, answer) in answers.iter().enumerate() {
            debug!("\n===  i={}  ===", i);
            let instant = Instant::now();
            let (id, _offset) = crate::interface::get_navigation_node_from_braille_position(i)?;
            N_PROBES.with(|n| {debug!("test {:2} #probes = {}", i, n.borrow())});
            debug!("Time taken: {}ms", instant.elapsed().as_millis());
            assert_eq!(*answer, id, "\nNemeth test ith position={}", i);
        }

        set_preference("BrailleCode", "UEB")?;
        let _braille = get_braille("")?;
        let answers= &[2, 2, 3, 3, 3, 3, 4, 4, 4, 7,   7, 8, 9, 9, 10, 13, 12, 14, 14, 15,   15, 17, 17, 19, 19, 21, 10, 4, 4, 23,   23, 25, 25, 4];
        let answers = answers.map(|num| format!("id-{}", num));
        debug!("\n\n*** Testing UEB ***");
        for (i, answer) in answers.iter().enumerate() {
            debug!("\n===  i={}  ===", i);
            let instant = Instant::now();
            let (id, _offset) = crate::interface::get_navigation_node_from_braille_position(i)?;
            N_PROBES.with(|n| {debug!("test {:2} #probes = {}", i, n.borrow())});
            debug!("Time taken: {}ms", instant.elapsed().as_millis());
            assert_eq!(*answer, id, "\nUEB test ith position={}", i);
        }
        set_preference("BrailleCode", "CMU")?;
        let braille = get_braille("")?;
        let answers= &[2, 3, 5, 7, 8, 9, 9, 9, 10, 10,   11, 13, 12, 14, 14, 15, 17, 17, 19, 19,   21, 11, 5, 4, 22, 23, 23, 25, 25, 22,];
        let answers = answers.map(|num| format!("id-{}", num));
        debug!("\n\n*** Testing CMU ***");
        debug!("Braille: {}", braille);
        for (i, answer) in answers.iter().enumerate() {
            debug!("\n===  i={}  ===", i);
            let instant = Instant::now();
            let (id, _offset) = crate::interface::get_navigation_node_from_braille_position(i)?;
            N_PROBES.with(|n| {debug!("test {:2} #probes = {}", i, n.borrow())});
            debug!("Time taken: {}ms", instant.elapsed().as_millis());
            assert_eq!(*answer, id, "\nCMU test ith position={}", i);
        }
        return Ok( () );
        });
    }
    
    #[test]
    /// The estimated length of "C=" is half of its real length. The search used to eliminate one child at a time because of that,
    /// and each time, all of the expression was translated to braille. It should only take a few tries, and find the right child.
    fn find_mathml_in_long_row() -> Result<()> {
        return braille_test(|| {
        const N_REPEATS: usize = 60;
        let row = (0..N_REPEATS).map(|i| format!("<mi id='c{i}'>C</mi><mo id='eq{i}'>=</mo>")).collect::<String>();
        init_braille_mathml(&format!("<math id='math'><mrow id='row'>{row}<mi id='last'>C</mi></mrow></math>"))?;
        set_preference("BrailleNavHighlight", "Off")?;
        set_preference("BrailleCode", "Nemeth")?;
        let braille = get_braille("")?;
        let letters = braille.chars().enumerate().filter(|(_, ch)| *ch == '⠉').map(|(i, _)| i).collect::<Vec<usize>>();
        assert_eq!(N_REPEATS + 1, letters.len(), "one 'C' for each repeat in '{braille}'");
        for i in [0, 1, N_REPEATS/4, N_REPEATS/2, 3*N_REPEATS/4, N_REPEATS - 1] {
            let (id, _offset) = crate::interface::get_navigation_node_from_braille_position(letters[i])?;
            assert_eq!(format!("c{i}"), id, "\nposition={}", letters[i]);
            let n_probes = N_PROBES.with(|n| *n.borrow());
            assert!(n_probes <= 20, "{n_probes} probes to find 'c{i}'");
        }
        return Ok( () );
        });
    }

    #[test]
    /// The second cell of "∝" has dots 1-6. It should be found when it is highlighted, so both cells of "∝" should give the operator.
    /// The spaces around it should also give the operator because Nemeth adds them for a comparison operator.
    fn find_mathml_from_full_cell() -> Result<()> {
        return braille_test(|| {
        return check_ids("Nemeth", "<mi id='x'>x</mi><mo id='op'>∝</mo><mi id='y'>y</mi>", "⠭⠀⠸⠿⠀⠽", &["x", "op", "op", "op", "op", "y"]);
        });
    }

    #[test]
    /// The rules add spaces around an arrow, so the spaces should give the arrow.
    fn find_mathml_from_space_by_arrow() -> Result<()> {
        return braille_test(|| {
        check_ids("Nemeth", "<mi id='x'>x</mi><mo id='op'>→</mo><mi id='y'>y</mi>", "⠭⠀⠫⠕⠀⠽", &["x", "op", "op", "op", "op", "y"])?;
        return check_ids("UEB", "<mn id='2'>2</mn><mo id='op'>→</mo><mn id='3'>3</mn>", "⠼⠃⠀⠰⠳⠕⠀⠼⠉",
                         &["2", "2", "op", "op", "op", "op", "op", "3", "3"]);
        });
    }

    #[test]
    /// CMU has no list of comparison operators because it doesn't add spaces around them. Looking for the MathML at a space
    /// next to an operator used to fail because of that. The space is not part of the operator, so it should give the row.
    fn find_mathml_from_space_in_cmu() -> Result<()> {
        return braille_test(|| {
        return check_ids("CMU", "<mi id='a'>a</mi><mo id='op'>|</mo><mi id='b'>b</mi>", "⠁⠸⠀⠃", &["a", "op", "row", "b"]);
        });
    }

    /// Check the braille of a row with the contents `mathml`, and the id that is found for each cell of it.
    fn check_ids(code: &str, mathml: &str, braille: &str, ids: &[&str]) -> Result<()> {
        init_braille_mathml(&format!("<math id='math'><mrow id='row'>{mathml}</mrow></math>"))?;
        set_preference("BrailleNavHighlight", "Off")?;
        set_preference("BrailleCode", code)?;
        assert_eq!(braille, get_braille("")?, "{code}");
        assert_eq!(braille.chars().count(), ids.len());
        for (position, answer) in ids.iter().enumerate() {
            let (id, _offset) = crate::interface::get_navigation_node_from_braille_position(position)?;
            assert_eq!(*answer, id, "\n{code}, position={position}");
        }
        return Ok( () );
    }

    #[test]
    #[allow(non_snake_case)]
    fn test_UEB_start_mode() -> Result<()> {
        return braille_test(|| {
        let mathml_str = "<math><msup><mi>x</mi><mi>n</mi></msup></math>";
        init_braille_mathml(mathml_str)?;
        set_preference("BrailleCode", "UEB")?;
        set_preference("UEB_START_MODE", "Grade2")?;
        let braille = get_braille("")?;
        assert_eq!("⠭⠰⠔⠝", braille, "Grade2");
        set_preference("UEB_START_MODE", "Grade1")?;
        let braille = get_braille("")?;
        assert_eq!("⠭⠔⠝", braille, "Grade1");
        return Ok( () );
        });
    }

    #[test]
    fn french_remove_optional_group_indicators() {
        assert_eq!(remove_optional_group_indicators("bLxe+"), "Lx+");
        assert_eq!(remove_optional_group_indicators("bLxeLy"), "oLxcLy");
        assert_eq!(remove_optional_group_indicators("bLxbe+NeLz"), "oLx+NcLz");
        // inner e is followed by outer e, then L — resolve outer pair first
        assert_eq!(remove_optional_group_indicators("bbLx+NeeLy"), "ooLx+NccLy");
        // adjacent pairs: second is removed first, then first sees L after it
        assert_eq!(
            remove_optional_group_indicators("bL⠈N⠹⠜L⠁ebL⠈N⠩⠜L⠃e"),
            "oL⠈N⠹⠜L⠁cL⠈N⠩⠜L⠃"
        );
    }

    /// Letter-to-Unicode-braille mapping (matches handle_contractions).
    const TEST_ASCII_TO_UNICODE: &[char] = &[
        '⠀', '⠮', '⠐', '⠼', '⠫', '⠩', '⠯', '⠄', '⠷', '⠾', '⠡', '⠬', '⠠', '⠤', '⠨', '⠌',
        '⠴', '⠂', '⠆', '⠒', '⠲', '⠢', '⠖', '⠶', '⠦', '⠔', '⠱', '⠰', '⠣', '⠿', '⠜', '⠹',
        '⠈', '⠁', '⠃', '⠉', '⠙', '⠑', '⠋', '⠛', '⠓', '⠊', '⠚', '⠅', '⠇', '⠍', '⠝', '⠕',
        '⠏', '⠟', '⠗', '⠎', '⠞', '⠥', '⠧', '⠺', '⠭', '⠽', '⠵', '⠪', '⠳', '⠻', '⠘', '⠸',
    ];

    fn ascii_to_uncontracted_braille(word: &str) -> String {
        word.bytes()
            .map(|b| TEST_ASCII_TO_UNICODE[(b.to_ascii_uppercase() - 32) as usize])
            .collect()
    }

    /// Run handle_contractions on a lowercase ASCII word (L-cell input) and return Unicode braille.
    fn contract_word(word: &str) -> String {
        let l_chars: Vec<char> = word.bytes()
            .flat_map(|b| {
                let ch = TEST_ASCII_TO_UNICODE[(b.to_ascii_uppercase() - 32) as usize];
                ['L', ch]
            })
            .collect();
        let input: String = l_chars.iter().collect();
        let output = handle_contractions(&l_chars, 0, l_chars.len(), input);
        output.chars().filter(|&c| c != 'L').collect()
    }

    /// Grade-2 contraction coverage for technical vocabulary (311 words).
    /// Cross-check goldens at https://brailletranslators.com/ (Grade 2 / UEB).
    /// Should contract (225): force, work, time, speed, distance, area, height, weight, power, energy, density, gravity, acceleration, length, width, depth, cost, profit, interest, revenue, clearance, conductance, capacitance, resistance, impedance, reactance, variance, tolerance, luminosity, reliability, velocity, viscosity, precision, tension, efficiency, frequency, valence, stiffness, thickness, displacement, concentration, consumption, duration, elevation, fraction, friction, inflation, iteration, population, position, potential, production, resolution, rotation, charge, chord, pitch, growth, head, heat, reach, shear, margin, salary, offset, income, input, inventory, current, error, leverage, temperature, turnover, accuracy, breadth, strength, spread, discount, count, version, inductance, intensity, interval, perimeter, probability, utility, validity, parity, permeability, proportion, uncertainty, circumference, capacity, deceleration, dilution, enthalpy, entropy, equity, expense, gradient, headroom, inertia, latency, longitude, permittivity, period, principal, sensitivity, stress, throughput, thrust, wavelength, absorption, activation, activity, admittance, affinity, albedo, aperture, attenuation, average, bandwidth, baseline, bearing, benchmark, boiling, boundary, cohesion, compliance, compression, conductivity, coverage, damping, deflection, departure, depreciation, deviation, diffusion, dispersion, dissipation, distortion, divergence, downforce, elasticity, emissivity, emission, erosion, evaporation, expansion, expectation, extent, feedback, fidelity, filament, hardness, humidity, hysteresis, illuminance, incidence, index, inflow, influx, inhibition, injection, irradiance, kinetic, leakage, luminance, maturity, mean, median, melting, minimum, mobility, molarity, moisture, opacity, oscillation, outflow, overlap, parallax, parameter, peak, percentile, percentage, polarization, propagation, purity, quality, quantity, quenching, quotient, radiance, radiation, reaction, reactivity, redshift, reflectance, reflection, refraction, reluctance, remanence, resistivity, resonance, restitution, retardation, rigidity, salinity, saturation, scalar, scattering, separation, shrinkage, similarity, battery, diameter, epoch, gain, jitter, joule, momentum, shift, step, stride, zenith
    /// Should not contract (86): mass, volume, base, rate, drag, drift, gap, lag, loss, pace, radius, range, ratio, risk, run, scale, size, slope, tax, torque, capital, impulse, latitude, magnitude, premium, pressure, response, return, trajectory, voltage, aspect, backlog, curvature, dosage, dose, equilibrium, excess, exposure, fatigue, hydraulic, lifetime, likelihood, maximum, metric, orbit, osmosis, pulse, quanta, quantum, regret, residual, ripple, root, rotor, sag, secant, signal, altitude, amplitude, angle, bias, bitrate, budget, bulk, decay, deficit, degree, delay, duty, lift, limit, load, modulus, payload, phase, price, sample, skew, slack, span, supply, total, value, vector, wage, yield
    /// Note: abbreviated function names are spelled out; spelled-out names still contract. See tests/braille/UEB/other.rs.
    #[test]
    fn ueb_technical_word_contractions() {
        // Load FunctionNames so abbreviated names in this list are left uncontracted.
        crate::interface::set_rules_dir(crate::abs_rules_dir_path()).unwrap();
        crate::interface::set_preference("Language", "en").unwrap();
        crate::interface::set_mathml("<math><mi>x</mi></math>").unwrap();
        const SHOULD_CONTRACT: &[(&str, &str)] = &[
            ("force", "⠿⠉⠑"),
            ("work", "⠐⠺"),
            ("time", "⠐⠞"),
            ("speed", "⠎⠏⠑⠫"),
            ("distance", "⠲⠞⠨⠑"),
            ("area", "⠜⠑⠁"),
            ("height", "⠓⠑⠊⠣⠞"),
            ("weight", "⠺⠑⠊⠣⠞"),
            ("power", "⠏⠪⠻"),
            ("energy", "⠢⠻⠛⠽"),
            ("density", "⠙⠢⠎⠰⠽"),
            ("gravity", "⠛⠗⠁⠧⠰⠽"),
            ("gradient", "⠛⠗⠁⠙⠊⠢⠞"),
            ("acceleration", "⠁⠒⠑⠇⠻⠁⠰⠝"),
            ("length", "⠇⠢⠛⠹"),
            ("width", "⠺⠊⠙⠹"),
            ("depth", "⠙⠑⠏⠹"),
            ("cost", "⠉⠕⠌"),
            ("profit", "⠏⠗⠷⠊⠞"),
            ("interest", "⠔⠞⠻⠑⠌"),
            ("revenue", "⠗⠑⠧⠢⠥⠑"),
            ("clearance", "⠉⠇⠑⠜⠨⠑"),
            ("conductance", "⠒⠙⠥⠉⠞⠨⠑"),
            ("capacitance", "⠉⠁⠏⠁⠉⠊⠞⠨⠑"),
            ("resistance", "⠗⠑⠎⠊⠌⠨⠑"),
            ("impedance", "⠊⠍⠏⠫⠨⠑"),
            ("reactance", "⠗⠑⠁⠉⠞⠨⠑"),
            ("variance", "⠧⠜⠊⠨⠑"),
            ("tolerance", "⠞⠕⠇⠻⠨⠑"),
            ("luminosity", "⠇⠥⠍⠔⠕⠎⠰⠽"),
            ("reliability", "⠗⠑⠇⠊⠁⠃⠊⠇⠰⠽"),
            ("velocity", "⠧⠑⠇⠕⠉⠰⠽"),
            ("viscosity", "⠧⠊⠎⠉⠕⠎⠰⠽"),
            ("precision", "⠏⠗⠑⠉⠊⠨⠝"),
            ("tension", "⠞⠢⠨⠝"),
            ("efficiency", "⠑⠖⠊⠉⠊⠢⠉⠽"),
            ("frequency", "⠋⠗⠑⠟⠥⠢⠉⠽"),
            ("valence", "⠧⠁⠇⠰⠑"),
            ("stiffness", "⠌⠊⠖⠰⠎"),
            ("thickness", "⠹⠊⠉⠅⠰⠎"),
            ("displacement", "⠲⠏⠇⠁⠉⠑⠰⠞"),
            ("concentration", "⠒⠉⠢⠞⠗⠁⠰⠝"),
            ("consumption", "⠒⠎⠥⠍⠏⠰⠝"),
            ("duration", "⠙⠥⠗⠁⠰⠝"),
            ("elevation", "⠑⠇⠑⠧⠁⠰⠝"),
            ("fraction", "⠋⠗⠁⠉⠰⠝"),
            ("friction", "⠋⠗⠊⠉⠰⠝"),
            ("inflation", "⠔⠋⠇⠁⠰⠝"),
            ("iteration", "⠊⠞⠻⠁⠰⠝"),
            ("population", "⠏⠕⠏⠥⠇⠁⠰⠝"),
            ("position", "⠏⠕⠎⠊⠰⠝"),
            ("potential", "⠏⠕⠞⠢⠞⠊⠁⠇"),
            ("production", "⠏⠗⠕⠙⠥⠉⠰⠝"),
            ("resolution", "⠗⠑⠎⠕⠇⠥⠰⠝"),
            ("rotation", "⠗⠕⠞⠁⠰⠝"),
            ("charge", "⠡⠜⠛⠑"),
            ("chord", "⠡⠕⠗⠙"),
            ("pitch", "⠏⠊⠞⠡"),
            ("growth", "⠛⠗⠪⠹"),
            ("head", "⠓⠂⠙"),
            ("heat", "⠓⠂⠞"),
            ("reach", "⠗⠂⠡"),
            ("shear", "⠩⠑⠜"),
            ("margin", "⠍⠜⠛⠔"),
            ("salary", "⠎⠁⠇⠜⠽"),
            ("offset", "⠷⠋⠎⠑⠞"),
            ("income", "⠔⠉⠕⠍⠑"),
            ("input", "⠔⠏⠥⠞"),
            ("inventory", "⠔⠧⠢⠞⠕⠗⠽"),
            ("current", "⠉⠥⠗⠗⠢⠞"),
            ("error", "⠻⠗⠕⠗"),
            ("leverage", "⠇⠐⠑⠁⠛⠑"),
            ("temperature", "⠞⠑⠍⠏⠻⠁⠞⠥⠗⠑"),
            ("turnover", "⠞⠥⠗⠝⠕⠧⠻"),
            ("accuracy", "⠁⠒⠥⠗⠁⠉⠽"),
            ("breadth", "⠃⠗⠂⠙⠹"),
            ("strength", "⠌⠗⠢⠛⠹"),
            ("spread", "⠎⠏⠗⠂⠙"),
            ("discount", "⠲⠉⠨⠞"),
            ("count", "⠉⠨⠞"),
            ("version", "⠧⠻⠨⠝"),
            ("inductance", "⠔⠙⠥⠉⠞⠨⠑"),
            ("intensity", "⠔⠞⠢⠎⠰⠽"),
            ("interval", "⠔⠞⠻⠧⠁⠇"),
            ("perimeter", "⠏⠻⠊⠍⠑⠞⠻"),
            ("probability", "⠏⠗⠕⠃⠁⠃⠊⠇⠰⠽"),
            ("utility", "⠥⠞⠊⠇⠰⠽"),
            ("validity", "⠧⠁⠇⠊⠙⠰⠽"),
            ("parity", "⠏⠜⠰⠽"),
            ("permeability", "⠏⠻⠍⠂⠃⠊⠇⠰⠽"),
            ("proportion", "⠏⠗⠕⠏⠕⠗⠰⠝"),
            ("uncertainty", "⠥⠝⠉⠻⠞⠁⠔⠞⠽"),
            ("circumference", "⠉⠊⠗⠉⠥⠍⠋⠻⠰⠑"),
            ("capacity", "⠉⠁⠏⠁⠉⠰⠽"),
            ("deceleration", "⠙⠑⠉⠑⠇⠻⠁⠰⠝"),
            ("dilution", "⠙⠊⠇⠥⠰⠝"),
            ("enthalpy", "⠢⠹⠁⠇⠏⠽"),
            ("entropy", "⠢⠞⠗⠕⠏⠽"),
            ("equity", "⠑⠟⠥⠰⠽"),
            ("expense", "⠑⠭⠏⠢⠎⠑"),
            ("headroom", "⠓⠂⠙⠗⠕⠕⠍"),
            ("inertia", "⠔⠻⠞⠊⠁"),
            ("latency", "⠇⠁⠞⠢⠉⠽"),
            ("longitude", "⠇⠰⠛⠊⠞⠥⠙⠑"),
            ("permittivity", "⠏⠻⠍⠊⠞⠞⠊⠧⠰⠽"),
            ("period", "⠏⠻⠊⠕⠙"),
            ("principal", "⠏⠗⠔⠉⠊⠏⠁⠇"),
            ("sensitivity", "⠎⠢⠎⠊⠞⠊⠧⠰⠽"),
            ("stress", "⠌⠗⠑⠎⠎"),
            ("throughput", "⠐⠹⠏⠥⠞"),
            ("thrust", "⠹⠗⠥⠌"),
            ("wavelength", "⠺⠁⠧⠑⠇⠢⠛⠹"),
            ("absorption", "⠁⠃⠎⠕⠗⠏⠰⠝"),
            ("activation", "⠁⠉⠞⠊⠧⠁⠰⠝"),
            ("activity", "⠁⠉⠞⠊⠧⠰⠽"),
            ("admittance", "⠁⠙⠍⠊⠞⠞⠨⠑"),
            ("affinity", "⠁⠖⠔⠰⠽"),
            ("albedo", "⠁⠇⠃⠫⠕"),
            ("aperture", "⠁⠏⠻⠞⠥⠗⠑"),
            ("attenuation", "⠁⠞⠞⠢⠥⠁⠰⠝"),
            ("average", "⠁⠧⠻⠁⠛⠑"),
            ("bandwidth", "⠃⠯⠺⠊⠙⠹"),
            ("baseline", "⠃⠁⠎⠑⠇⠔⠑"),
            ("bearing", "⠃⠑⠜⠬"),
            ("benchmark", "⠃⠢⠡⠍⠜⠅"),
            ("boiling", "⠃⠕⠊⠇⠬"),
            ("boundary", "⠃⠨⠙⠜⠽"),
            ("cohesion", "⠉⠕⠓⠑⠨⠝"),
            ("compliance", "⠉⠕⠍⠏⠇⠊⠨⠑"),
            ("compression", "⠉⠕⠍⠏⠗⠑⠎⠨⠝"),
            ("conductivity", "⠒⠙⠥⠉⠞⠊⠧⠰⠽"),
            ("coverage", "⠉⠕⠧⠻⠁⠛⠑"),
            ("damping", "⠙⠁⠍⠏⠬"),
            ("deflection", "⠙⠑⠋⠇⠑⠉⠰⠝"),
            ("departure", "⠙⠑⠐⠏⠥⠗⠑"),
            ("depreciation", "⠙⠑⠏⠗⠑⠉⠊⠁⠰⠝"),
            ("deviation", "⠙⠑⠧⠊⠁⠰⠝"),
            ("diffusion", "⠙⠊⠖⠥⠨⠝"),
            ("dispersion", "⠲⠏⠻⠨⠝"),
            ("dissipation", "⠲⠎⠊⠏⠁⠰⠝"),
            ("distortion", "⠲⠞⠕⠗⠰⠝"),
            ("divergence", "⠙⠊⠧⠻⠛⠰⠑"),
            ("downforce", "⠙⠪⠝⠿⠉⠑"),
            ("elasticity", "⠑⠇⠁⠌⠊⠉⠰⠽"),
            ("emissivity", "⠑⠍⠊⠎⠎⠊⠧⠰⠽"),
            ("emission", "⠑⠍⠊⠎⠨⠝"),
            ("erosion", "⠻⠕⠨⠝"),
            ("evaporation", "⠑⠧⠁⠏⠕⠗⠁⠰⠝"),
            ("expansion", "⠑⠭⠏⠁⠝⠨⠝"),
            ("expectation", "⠑⠭⠏⠑⠉⠞⠁⠰⠝"),
            ("extent", "⠑⠭⠞⠢⠞"),
            ("feedback", "⠋⠑⠫⠃⠁⠉⠅"),
            ("fidelity", "⠋⠊⠙⠑⠇⠰⠽"),
            ("filament", "⠋⠊⠇⠁⠰⠞"),
            ("hardness", "⠓⠜⠙⠰⠎"),
            ("humidity", "⠓⠥⠍⠊⠙⠰⠽"),
            ("hysteresis", "⠓⠽⠌⠻⠑⠎⠊⠎"),
            ("illuminance", "⠊⠇⠇⠥⠍⠔⠨⠑"),
            ("incidence", "⠔⠉⠊⠙⠰⠑"),
            ("index", "⠔⠙⠑⠭"),
            ("inflow", "⠔⠋⠇⠪"),
            ("influx", "⠔⠋⠇⠥⠭"),
            ("inhibition", "⠔⠓⠊⠃⠊⠰⠝"),
            ("injection", "⠔⠚⠑⠉⠰⠝"),
            ("irradiance", "⠊⠗⠗⠁⠙⠊⠨⠑"),
            ("kinetic", "⠅⠔⠑⠞⠊⠉"),
            ("leakage", "⠇⠂⠅⠁⠛⠑"),
            ("luminance", "⠇⠥⠍⠔⠨⠑"),
            ("maturity", "⠍⠁⠞⠥⠗⠰⠽"),
            ("mean", "⠍⠂⠝"),
            ("median", "⠍⠫⠊⠁⠝"),
            ("melting", "⠍⠑⠇⠞⠬"),
            ("minimum", "⠍⠔⠊⠍⠥⠍"),
            ("mobility", "⠍⠕⠃⠊⠇⠰⠽"),
            ("molarity", "⠍⠕⠇⠜⠰⠽"),
            ("moisture", "⠍⠕⠊⠌⠥⠗⠑"),
            ("opacity", "⠕⠏⠁⠉⠰⠽"),
            ("oscillation", "⠕⠎⠉⠊⠇⠇⠁⠰⠝"),
            ("outflow", "⠳⠞⠋⠇⠪"),
            ("overlap", "⠕⠧⠻⠇⠁⠏"),
            ("parallax", "⠏⠜⠁⠇⠇⠁⠭"),
            ("parameter", "⠏⠜⠁⠍⠑⠞⠻"),
            ("peak", "⠏⠂⠅"),
            ("percentile", "⠏⠻⠉⠢⠞⠊⠇⠑"),
            ("percentage", "⠏⠻⠉⠢⠞⠁⠛⠑"),
            ("polarization", "⠏⠕⠇⠜⠊⠵⠁⠰⠝"),
            ("propagation", "⠏⠗⠕⠏⠁⠛⠁⠰⠝"),
            ("purity", "⠏⠥⠗⠰⠽"),
            ("quality", "⠟⠥⠁⠇⠰⠽"),
            ("quantity", "⠟⠥⠁⠝⠞⠰⠽"),
            ("quenching", "⠟⠥⠢⠡⠬"),
            ("quotient", "⠟⠥⠕⠞⠊⠢⠞"),
            ("radiance", "⠗⠁⠙⠊⠨⠑"),
            ("radiation", "⠗⠁⠙⠊⠁⠰⠝"),
            ("reaction", "⠗⠑⠁⠉⠰⠝"),
            ("reactivity", "⠗⠑⠁⠉⠞⠊⠧⠰⠽"),
            ("redshift", "⠗⠫⠩⠊⠋⠞"),
            ("reflectance", "⠗⠑⠋⠇⠑⠉⠞⠨⠑"),
            ("reflection", "⠗⠑⠋⠇⠑⠉⠰⠝"),
            ("refraction", "⠗⠑⠋⠗⠁⠉⠰⠝"),
            ("reluctance", "⠗⠑⠇⠥⠉⠞⠨⠑"),
            ("remanence", "⠗⠑⠍⠁⠝⠰⠑"),
            ("resistivity", "⠗⠑⠎⠊⠌⠊⠧⠰⠽"),
            ("resonance", "⠗⠑⠎⠕⠝⠨⠑"),
            ("restitution", "⠗⠑⠌⠊⠞⠥⠰⠝"),
            ("retardation", "⠗⠑⠞⠜⠙⠁⠰⠝"),
            ("rigidity", "⠗⠊⠛⠊⠙⠰⠽"),
            ("salinity", "⠎⠁⠇⠔⠰⠽"),
            ("saturation", "⠎⠁⠞⠥⠗⠁⠰⠝"),
            ("scalar", "⠎⠉⠁⠇⠜"),
            ("scattering", "⠎⠉⠁⠞⠞⠻⠬"),
            ("separation", "⠎⠑⠏⠜⠁⠰⠝"),
            ("shrinkage", "⠩⠗⠔⠅⠁⠛⠑"),
            ("similarity", "⠎⠊⠍⠊⠇⠜⠰⠽"),
            ("battery", "⠃⠁⠞⠞⠻⠽"),
            ("diameter", "⠙⠊⠁⠍⠑⠞⠻"),
            ("epoch", "⠑⠏⠕⠡"),
            ("gain", "⠛⠁⠔"),
            ("jitter", "⠚⠊⠞⠞⠻"),
            ("joule", "⠚⠳⠇⠑"),
            ("momentum", "⠍⠕⠰⠞⠥⠍"),
            ("shift", "⠩⠊⠋⠞"),
            ("step", "⠌⠑⠏"),
            ("stride", "⠌⠗⠊⠙⠑"),
            ("zenith", "⠵⠢⠊⠹"),
        ];
        const SHOULD_NOT_CONTRACT: &[&str] = &[
            "mass", "volume", "base", "rate", "drag", "drift", "gap", "lag", "loss", "pace",
            "radius", "range", "ratio", "risk", "run", "scale", "size", "slope", "tax", "torque",
            "capital", "impulse", "latitude", "magnitude", "premium", "pressure", "response", "return",
            "trajectory", "voltage", "aspect", "backlog", "curvature", "dosage", "dose", "equilibrium",
            "excess", "exposure", "fatigue", "hydraulic", "lifetime", "likelihood", "maximum", "metric",
            "orbit", "osmosis", "pulse", "quanta", "quantum", "regret", "residual", "ripple", "root",
            "rotor", "sag", "secant", "signal", "altitude", "amplitude", "angle", "bias", "bitrate",
            "budget", "bulk", "decay", "deficit", "degree", "delay", "duty", "lift", "limit", "load",
            "modulus", "payload", "phase", "price", "sample", "skew", "slack", "span", "supply",
            "total", "value", "vector", "wage", "yield",
        ];

        for &(word, expected) in SHOULD_CONTRACT {
            let got = contract_word(word);
            assert_eq!(expected, got, "word '{word}'");
            assert_ne!(ascii_to_uncontracted_braille(word), got, "word '{word}' should contract");
        }
        for &word in SHOULD_NOT_CONTRACT {
            let got = contract_word(word);
            let uncontracted = ascii_to_uncontracted_braille(word);
            assert_eq!(uncontracted, got, "word '{word}' should not contract");
        }
    }

    #[test]
    #[ignore]
    fn ueb_technical_word_contractions_probe_batch2() {
        let try_contract = [
            "circumference", "capacity", "deceleration", "dilution", "enthalpy", "entropy", "equity", "expense",
            "gradient", "headroom", "inertia", "latency", "longitude", "permittivity", "period", "principal",
            "sensitivity", "stress", "throughput", "thrust", "wavelength", "absorption", "activation", "activity",
            "admittance", "affinity", "albedo", "aperture", "attenuation", "average", "bandwidth", "baseline",
            "bearing", "benchmark", "boiling", "boundary", "cohesion", "compliance", "compression", "conductivity",
            "coverage", "damping", "deflection", "departure", "depreciation", "deviation", "diffusion", "dispersion",
            "dissipation", "distortion", "divergence", "downforce", "elasticity", "emissivity", "emission", "erosion",
            "evaporation", "expansion", "expectation", "extent", "feedback", "fidelity", "filament", "hardness",
            "humidity", "hysteresis", "illuminance", "incidence", "index", "inflow", "influx", "inhibition",
            "injection", "irradiance", "kinetic", "leakage", "luminance", "maturity", "mean", "median", "melting",
            "minimum", "mobility", "molarity", "moisture", "opacity", "oscillation", "outflow", "overlap", "parallax",
            "parameter", "peak", "percentile", "percentage", "polarization", "propagation", "purity", "quality",
            "quantity", "quenching", "quotient", "radiance", "radiation", "reaction", "reactivity", "redshift",
            "reflectance", "reflection", "refraction", "reluctance", "remanence", "resistivity", "resonance",
            "restitution", "retardation", "rigidity", "salinity", "saturation", "scalar", "scattering", "separation",
            "shrinkage", "similarity", "battery", "diameter", "epoch", "gain", "jitter", "joule", "momentum", "shift",
            "step", "stride", "zenith",
        ];
        let try_not = [
            "capital", "impulse", "latitude", "magnitude", "premium", "pressure", "response", "return", "trajectory",
            "voltage", "aspect", "backlog", "curvature", "dosage", "dose", "equilibrium", "excess", "exposure",
            "fatigue", "hydraulic", "lifetime", "likelihood", "maximum", "metric", "orbit", "osmosis", "pulse",
            "quanta", "quantum", "regret", "residual", "ripple", "root", "rotor", "sag", "secant", "signal",
            "altitude", "amplitude", "angle", "bias", "bitrate", "budget", "bulk", "decay", "deficit", "degree",
            "delay", "duty", "lift", "limit", "load", "modulus", "payload", "phase", "price", "sample", "skew",
            "slack", "span", "supply", "total", "value", "vector", "wage", "yield",
        ];
        let mut out = String::new();
        for w in try_contract {
            let c = contract_word(w);
            out.push_str(&format!("(\"{w}\", \"{c}\"),\n"));
        }
        for w in try_not {
            out.push_str(&format!("// no: {w}\n"));
        }
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("notes/_batch2_goldens.txt");
        std::fs::write(path, out).unwrap();
    }

    #[test]
    #[ignore]
    fn ueb_technical_word_contractions_probe() {
        let should_contract = [
            "force", "work", "time", "speed", "distance", "area", "height", "weight", "power", "energy",
            "density", "gravity", "acceleration", "length", "width", "depth", "cost", "profit", "interest", "revenue",
            "clearance", "conductance", "capacitance", "resistance", "impedance", "reactance", "variance", "tolerance",
            "luminosity", "reliability", "velocity", "viscosity", "precision", "tension", "efficiency", "frequency",
            "valence", "stiffness", "thickness", "displacement", "concentration", "consumption", "duration", "elevation",
            "fraction", "friction", "inflation", "iteration", "population", "position", "potential", "production",
            "resolution", "rotation", "charge", "chord", "pitch", "growth", "head", "heat", "reach", "shear", "margin",
            "salary", "offset", "income", "input", "inventory", "current", "error", "leverage", "temperature",
            "turnover", "accuracy", "breadth", "strength", "spread", "discount", "count", "version", "inductance",
            "intensity", "interval", "perimeter", "probability", "utility", "validity", "parity", "permeability",
            "proportion", "uncertainty",
        ];
        let should_not = [
            "mass", "volume", "base", "rate", "drag", "drift", "gap", "lag", "loss", "pace",
            "radius", "range", "ratio", "risk", "run", "scale", "size", "slope", "tax", "torque",
        ];
        eprintln!("=== SHOULD CONTRACT ===");
        for w in should_contract {
            let c = contract_word(w);
            let u = ascii_to_uncontracted_braille(w);
            eprintln!("(\"{w}\", \"{c}\"), // uncontracted={u} changed={}", c != u);
        }
        eprintln!("=== SHOULD NOT CONTRACT ===");
        for w in should_not {
            let c = contract_word(w);
            let u = ascii_to_uncontracted_braille(w);
            eprintln!("{w}: contracted={c} uncontracted={u} ok={}", c == u);
        }
    }
}
