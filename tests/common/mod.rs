//!  Useful functionality for testing
#![allow(clippy::needless_return)]

use regex::Regex;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::LazyLock;
pub use libmathcat::interface::*;
use anyhow::Result;


#[allow(dead_code)] 
pub fn init_logger() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("debug"))
        .is_test(true)
        .format_timestamp(None)
        .format_module_path(false)
        .format_indent(None)
        .format_level(false)
        .init();
}

/// Build Absolute path to rules dir for testing
pub fn abs_rules_dir_path() -> String {
    cfg_if::cfg_if! {
    if #[cfg(feature = "include-zip")] {
          "Rules".to_string()
    } else {
        // Package root (works for `cargo test` and `cargo llvm-cov`, which uses
        // target/llvm-cov-target/... so relative paths from current_exe() break).
        return std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("Rules")
            .to_str()
            .expect("CARGO_MANIFEST_DIR and Rules path must be UTF-8")
            .to_string();
        }
    }
}


// Normalize speech text for comparison: collapse all whitespace (including newlines in r#"..."# literals).
#[allow(dead_code)]     // used in testing
fn normalize_speech_text(str: &str) -> String {
    static WHITESPACE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+").unwrap());
    String::from(WHITESPACE.replace_all(str.trim(), " "))
}

#[allow(dead_code)]     // used in testing
fn check_answer(test: &str, target: &str, failure_message: &str) {
    init_panic_handler();
    let result = catch_unwind(AssertUnwindSafe(|| {
        if let Err(e) = set_mathml(test) {
            panic!("{}", errors_to_string(&e));
        };
        match get_spoken_text() {
            Ok(speech) => assert_eq!(
                normalize_speech_text(target),
                normalize_speech_text(&speech),
                "\ntest with {} failed",
                failure_message
            ),
            Err(e) => panic!("{}", errors_to_string(&e)),
        };
        Ok(())
    }));
    if let Err(e) = report_any_panic(result) {
        panic!("{}", e);
    }
}

fn set_default_speech_prefs() {
    set_rules_dir(abs_rules_dir_path()).unwrap();
    libmathcat::speech::SPEECH_RULES.with(|rules| {
        let rules = rules.borrow_mut();
        let mut prefs = rules.pref_manager.borrow_mut();
        prefs.set_user_prefs("DecimalSeparator", "Auto").unwrap();
        prefs.set_user_prefs("DigitGrouping", "Auto").unwrap();
        prefs.set_user_prefs("SpeechOverrides_CapitalLetters", "").unwrap();         // makes testing simpler
        prefs.set_user_prefs("MathRate", "100").unwrap();                            // makes testing simpler
        prefs.set_user_prefs("PauseFactor", "100").unwrap();                         // makes testing simpler
        prefs.set_user_prefs("Verbosity", "Medium").unwrap();
        prefs.set_user_prefs("Impairment", "Blindness").unwrap();
    });
}

/// Initialize navigation prefs + MathML for `tests/Languages/*/navigate.rs`.
/// Uses the same prefs as `src/navigate.rs` tests via [`set_navigation_test_preferences`],
/// except `AutoZoomOut` is false (language ZoomIn speech tests need that).
#[allow(dead_code)]     // used in testing
pub fn init_nav(language: &str, mathml: &str) -> Result<()> {
    set_rules_dir(abs_rules_dir_path())?;
    set_navigation_test_preferences(language, "Enhanced", false)?;
    set_mathml(mathml)?;
    return Ok(());
}

/// Run navigation `commands` in order and compare each result (trailing separators trimmed) with `expected`.
#[allow(dead_code)]     // used in testing
pub fn assert_nav_sequence(language: &str, mathml: &str, commands: &[&str], expected: &[&str]) -> Result<()> {
    init_panic_handler();
    let result = catch_unwind(AssertUnwindSafe(|| {
        init_nav(language, mathml)?;
        for (command, expected) in commands.iter().zip(expected) {
            let speech = do_navigate_command(command)?;
            assert_eq!(*expected, speech.trim_end_matches([' ', ',', ';']), "command '{command}'");
        }
        return Ok(());
    }));
    return report_any_panic(result);
}
// Compare the result of speaking the mathml input to the output 'speech'
// This uses default preferences
#[allow(dead_code)]     // used in testing
pub fn test(language: &str, style: &str, mathml: &str, speech: &str) -> Result<()> {
    init_panic_handler();
    let result = catch_unwind(AssertUnwindSafe(|| {
        set_default_speech_prefs();
        set_preference("Language", language).unwrap();
        set_preference("SpeechStyle", style).unwrap();
        check_answer(mathml, speech, &format!("{}/{}", language, style));
        Ok(())
    }));
    report_any_panic(result)
}

// Compare the result of speaking the mathml input to the output 'speech'
// This takes the speech style along with a vector of (pref_name, pref_value)
#[allow(dead_code)]     // used in testing
#[allow(non_snake_case)]
pub fn test_prefs(language: &str, speech_style: &str, test_prefs: Vec<(&str, &str)>, mathml: &str, speech: &str) -> Result<()> {
    init_panic_handler();
    let result = catch_unwind(AssertUnwindSafe(|| {
        set_default_speech_prefs();
        set_preference("Language", language).unwrap();
        set_preference("SpeechStyle", speech_style).unwrap();
        for &(pref_name, pref_value) in &test_prefs {
            set_preference(pref_name, pref_value).unwrap();
        };
        check_answer(mathml, speech, &format!("{}/{} with prefs {:#?}", language, speech_style, test_prefs));
        Ok(())
    }));
    report_any_panic(result)
}

// Compare the result of speaking the mathml input to the output 'speech'
// This forces the use of ClearSpeak and sets a single ClearSpeak preference
#[allow(dead_code)]     // used in testing
#[allow(non_snake_case)]
pub fn test_ClearSpeak(language: &str, pref_name: &str, pref_value: &str, mathml: &str, speech: &str) -> Result<()> {
    let prefs = vec![(pref_name, pref_value)];
    test_prefs(language, "ClearSpeak", prefs, mathml, speech)
}

// Compare the result of speaking the mathml input to the output 'speech'
// This forces the use of ClearSpeak and sets multiple ClearSpeak preferences
#[allow(dead_code)]     // used in testing
#[allow(non_snake_case)]
pub fn test_ClearSpeak_prefs(language: &str, prefs: Vec<(&str, &str)>, mathml: &str, speech: &str) -> Result<()> {
    test_prefs(language, "ClearSpeak", prefs, mathml, speech)
}

/// Speech language to use when testing a given `BrailleCode`.
/// Nemeth, UEB, LaTeX, and ASCIIMath use English; other codes use their natural language pack.
fn language_for_braille_code(code: &str) -> &'static str {
    match code {
        "Vietnam" => "vi",
        "CMU" => "es",
        "Swedish" => "sv",
        "French" => "fr",
        "Russian" => "ru",
        "Polish" => "pl",
        _ => "en",
    }
}

fn set_language_for_braille_code(code: &str) {
    set_preference("Language", language_for_braille_code(code)).unwrap();
}

// Compare the result of brailling the mathml input to the output (Unicode) 'braille'
#[allow(dead_code)]     // used in testing
#[allow(non_snake_case)]
pub fn test_braille(code: &str, mathml: &str, braille: &str) -> Result<()> {
    init_panic_handler();
    let result = catch_unwind(AssertUnwindSafe(|| {
        set_rules_dir(abs_rules_dir_path()).unwrap();
        set_preference("DecimalSeparator", "Auto").unwrap();
        set_preference("BrailleNavHighlight", "Off").unwrap();
        set_preference("BrailleNavHighlight", "Off").unwrap();
        set_preference("BrailleCode", code).unwrap();
        set_preference("LaTeX_UseShortName", "false").unwrap();
        set_preference("Polish_BrailleLevel", "Advanced").unwrap();
        set_preference("CMU_Abbreviate", "false").unwrap();
        set_preference("CMU_Fraktur", "⠠⠰").unwrap();
        set_preference("CMU_DoubleStruck", "⠬⠩").unwrap();
        set_preference("CMU_Script", "").unwrap();
        set_preference("CMU_Bold", "").unwrap();
        set_language_for_braille_code(code);
        if let Err(e) = set_mathml(mathml) {
            panic!("{}", errors_to_string(&e));
        };
        match get_braille("") {
            Ok(result) => assert_eq!(braille, &result),
            Err(e) => panic!("{}", errors_to_string(&e)),
        };
        Ok(())
    }));
    report_any_panic(result)
}

#[allow(dead_code)]     // used in testing
pub fn test_braille_prefs(code: &str, test_prefs: Vec<(&str, &str)>, mathml: &str, braille: &str) -> Result<()> {
    init_panic_handler();
    let result = catch_unwind(AssertUnwindSafe(|| {
        set_rules_dir(abs_rules_dir_path()).unwrap();
        set_preference("DecimalSeparator", "Auto").unwrap();
        set_preference("BrailleCode", code).unwrap();

        set_language_for_braille_code(code);

        set_preference("UseSpacesAroundAllOperators", "false").unwrap();         // makes testing simpler
        set_preference("CMU_Abbreviate", "false").unwrap();
        set_preference("CMU_Fraktur", "⠠⠰").unwrap();
        set_preference("CMU_DoubleStruck", "⠬⠩").unwrap();
        set_preference("CMU_Script", "").unwrap();
        set_preference("CMU_Bold", "").unwrap();
        for &(pref_name, pref_value) in &test_prefs {
            set_preference(pref_name, pref_value).unwrap();
        };

        if let Err(e) = set_mathml(mathml) {
            panic!("{}", errors_to_string(&e));
        };
        match get_braille("") {
            Ok(result) => assert_eq!(braille, &result),
            Err(e) => panic!("{}", errors_to_string(&e)),
        };
        Ok(())
    }));
    report_any_panic(result)
}

/// Setup braille and assert `get_navigation_node_from_braille_position` result.
#[allow(dead_code)]     // used in testing
pub fn test_braille_nav_position(
    code: &str,
    mathml: &str,
    braille_position: usize,
    expected_node_id: &str,
    expected_offset: usize,
) -> Result<()> {
    init_panic_handler();
    let result = catch_unwind(AssertUnwindSafe(|| {
        set_rules_dir(abs_rules_dir_path()).unwrap();
        set_preference("DecimalSeparator", "Auto").unwrap();
        set_preference("BrailleNavHighlight", "Off").unwrap();
        set_preference("BrailleCode", code).unwrap();
        set_preference("LaTeX_UseShortName", "false").unwrap();
        set_language_for_braille_code(code);
        if let Err(e) = set_mathml(mathml) {
            panic!("{}", errors_to_string(&e));
        };
        match get_navigation_node_from_braille_position(braille_position) {
            Ok((node_id, offset)) => {
                assert_eq!(node_id, expected_node_id);
                assert_eq!(offset, expected_offset);
            }
            Err(e) => panic!("{}", errors_to_string(&e)),
        };
        Ok(())
    }));
    report_any_panic(result)
}

#[allow(dead_code)]
pub fn test_intent(mathml: &str, target: &str, test_prefs: Vec<(&str, &str)>) -> Result<()> {
    use sxd_document_no_unsafe::{dom::Element, parser};
    init_panic_handler();
    let result = catch_unwind(AssertUnwindSafe(|| {
        set_rules_dir(abs_rules_dir_path()).unwrap();
        libmathcat::speech::SPEECH_RULES.with(|rules| {
            let rules = rules.borrow_mut();
            let mut prefs = rules.pref_manager.borrow_mut();
            prefs.set_user_prefs("DecimalSeparators", ".").unwrap();
            prefs.set_user_prefs("BlockSeparators", ", ").unwrap();
        });

        // Default fixities come from language definitions; use a stable baseline instead of the OS locale.
        // Explicit test preferences below can still select another language.
        set_preference("Language", "en").unwrap();
        set_preference("IntentErrorRecovery", "Error").unwrap();
        set_preference("SpeechStyle", "SimpleSpeak").unwrap();      // avoids possibility of "LiteralSpeak"
        for &(pref_name, pref_value) in &test_prefs {
            set_preference(pref_name, pref_value).unwrap();
        };

        let package = &parser::parse(target).expect("Failed to parse target input");
        let target_elem = get_element(package);
        // trim_element drops the text of leaves with intent names (e.g., <unit>m</unit>), so put it back
        let mut leaf_texts = Vec::new();
        collect_text_only_elements(target_elem, &mut leaf_texts);
        trim_element(target_elem, true);
        for (leaf, text) in leaf_texts {
            if leaf.children().is_empty() {
                leaf.set_text(&text);
            }
        }

        let new_package = parser::parse(mathml);
        if let Err(e) = new_package {
            panic!("Invalid MathML:\n{}\nError is: {}", mathml, e);
        }

        let new_package = new_package.unwrap();
        let mathml_elem = get_element(&new_package);
        let computed_intent = match libmathcat::get_intent(mathml_elem, new_package.as_document()) {
            Ok(e) => e,
            Err(e) => panic!("in intent_from_mathml: {}", libmathcat::errors_to_string(&e)),
        };

        // remove some attrs that make it harder to handwrite what the intent is:
        //    'id' and 'data-id-added'; leaving 'data-from-mathml' as that is used by the code
        clean_attrs(computed_intent);

        match is_same_element(computed_intent, target_elem, &[]) {
            Ok(_) => Ok(()),
            Err(e) => {
                println!("target:\n{}", libmathcat::pretty_print::mml_to_string(target_elem));
                println!("computed intent:\n{}", libmathcat::pretty_print::mml_to_string(computed_intent));
                panic!("{}", e)
            },
        }
    }));

    return report_any_panic(result);

    fn collect_text_only_elements<'a>(mathml: Element<'a>, out: &mut Vec<(Element<'a>, String)>) {
        let children = mathml.children();
        if children.iter().any(|child| child.element().is_some()) {
            for child in children {
                if let Some(child) = child.element() {
                    collect_text_only_elements(child, out);
                }
            }
            return;
        }
        let text: String = children.iter().filter_map(|child| child.text()).map(|t| t.text().to_string()).collect();
        let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
        if !text.is_empty() {
            out.push((mathml, text));
        }
    }

    fn clean_attrs<'a>(mathml: Element<'a>) -> Element<'a> {
        mathml.remove_attribute("id");
        mathml.remove_attribute("data-id-added");
        mathml.remove_attribute("data-id-offset");      // goes with 'id' (see set_id_offsets)

        let children = mathml.children();
        if children.is_empty() || (children.len() == 1 && children[0].element().is_none()) {
            return mathml;
        }

        for child in children {
            clean_attrs(child.element().unwrap());
        }
        mathml
    }
}

/// Attributes ignored when comparing the parsed MathML to the expected MathML, because braille never shows them.
/// An attribute that some braille code does show must not be here.
/// `mathvariant` and `bevelled` were here once, and so plain signs passed as boldface ones:
/// [`remove_what_braille_does_not_show`] handles the cases where they don't show.
#[allow(dead_code)]
pub const FROM_BRAILLE_IGNORE_ATTRS: &[&str] = &[
    // Bookkeeping added by canonicalization.
    // `intent` is inferred for the LaTeX environments (`:matrix`, `:piecewise`, …); the parsers don't write it.
    "id",
    "data-id-added",
    "intent",
    "arg",
    "data-added",
    "data-changed",
    "data-previous-space-width",
    "data-following-space-width",
    "data-empty-in-2d",
    "data-width",
    "data-function-guess",
    "data-split",
    "data-number",
    "data-roman-numeral",
    "data-latex",
    "data-chem-element",
    "data-chem-formula",
    "data-chem-formula-op",
    "data-chem-equation",
    "data-chem-equation-op",
    "data-chemical-bond",
    "data-maybe-chemistry",
    // Print layout
    "class",
    "xmlns",
    "display",
    "displaystyle",
    "scriptlevel",
    "stretchy",
    "accent",
    "accentover",
    "accentunder",
    "columnspacing",
    "rowspacing",
    "rowlines",
    "columnlines",
    "minlabelspacing",
    "columnalign",
    "rowalign",
    "equalcolumns",
    "equalrows",
    "align",
    "mathcolor",
    "mathbackground",
    "mathsize",
    "minsize",
    "maxsize",
    "lspace",
    "rspace",
    "width",
    "height",
    "depth",
    "fence",
    "separator",
    "movablelimits",
    "largeop",
    "symmetric",
    "form",
];

/// Remove the differences that braille can't show, so that two ways to write the same thing compare as equal.
/// This is done to the expected MathML and to the parsed MathML, after both are canonicalized.
///
/// This, [`FROM_BRAILLE_IGNORE_ATTRS`], and the dots in [`compare_for_braille`] are the only places where the
/// comparison is lenient.
/// Each case here must be true for all expressions.
/// A difference that braille can't show in just some expressions belongs in the test for that expression,
/// as an `// equivalent:` comment (see `tests/from_braille_expected.rs`).
///
/// - `mtext` is the same as `mi`.
/// - Invisible times is the same as an invisible comma.
/// - A no-break space in a number is the same as a space.
/// - `msup` on an `mmultiscripts` that has only left scripts is the same as one `mmultiscripts` (the same for `msub` and `msubsup`).
/// - Italic and upright letters are the same, and so are bold italic and bold letters, etc.
///   The codes have an italic indicator, but it is not used for a variable. It is used for digits, so `mn` is not changed.
/// - A `mathvariant` that canonicalization already applied to the characters says nothing more.
/// - `mmultiscripts` with scripts only on the right is the same as `msub`, `msup`, or `msubsup`,
///   with one nested in the other when there is more than one pair.
/// - Primes come first in braille, so x' with a subscript or another superscript is the same as x with all of them.
/// - A bar made with `menclose` (top or bottom) is the same as one made with `mover` or `munder`.
/// - The order of the notations in `menclose` doesn't matter, and all four sides are the same as a box.
/// - One, two, or three dots above or below are the same whichever characters are used for them.
/// - A space at the start or end of text is the same as a space next to the text.
/// - Except in Nemeth, a bevelled fraction is the same as other fractions.
#[cfg(feature = "from-braille")]
fn remove_what_braille_does_not_show(element: sxd_document_no_unsafe::dom::Element, code: &str) {
    use sxd_document_no_unsafe::{dom::Element, QName};

    let name = |e: Element| e.local_name().to_string();
    for child in element.children() {
        if let Some(child) = child.element() {
            remove_what_braille_does_not_show(child, code);
        }
    }

    let set_name = |name: &str| element.set_name(QName::new(name));
    let element_name = name(element);
    if element.attribute_value("mathvariant").map(|v| v.to_string()).as_deref() == Some("normal") {
        element.remove_attribute("mathvariant");    // this can be on an mrow
    }
    match element_name.as_str() {
        "mtext" | "mi" | "mo" | "mn" => {
            if element_name == "mtext" {
                set_name("mi");
            }
            let text = element.children().iter().filter_map(|c| c.text()).map(|t| t.text().to_string()).collect::<String>();
            let is_letters = element_name == "mi" || element_name == "mtext";
            let new_text = text.replace('\u{2062}', "\u{2063}").chars().map(upright_letter).collect::<String>();
            let new_text = if element_name == "mn" { new_text.replace('\u{A0}', " ") } else { new_text };
            let new_text = if is_letters && !new_text.trim_matches('\u{A0}').is_empty() {
                new_text.trim_matches('\u{A0}').replace('\u{A0}', " ")     // braille has only one kind of blank
            } else {
                new_text
            };
            if let Some(variant) = element.attribute_value("mathvariant").map(|v| v.to_string()) {
                let variant = match variant.as_str() {
                    "italic" if is_letters => "",
                    "bold-italic" if is_letters => "bold",
                    "sans-serif-italic" if is_letters => "sans-serif",
                    "sans-serif-bold-italic" if is_letters => "bold-sans-serif",
                    _ => variant.as_str(),
                };
                let is_applied = text.chars().any(|ch| matches!(ch, '\u{1D400}'..='\u{1D7FF}' | '\u{2100}'..='\u{214F}'));
                if variant.is_empty() || is_applied {
                    element.remove_attribute("mathvariant");
                } else {
                    element.set_attribute_value("mathvariant", variant);
                }
            }
            if text != new_text {
                element.set_text(&new_text);
            }
        }
        "mmultiscripts" => {
            let children = element.children().iter().filter_map(|c| c.element()).collect::<Vec<Element>>();
            let has_pair = children.len() >= 3 && children.len() % 2 == 1;
            if has_pair && children.iter().all(|&child| name(child) != "mprescripts") {
                let mut base = children[0];
                for pair in children[1..children.len() - 2].chunks(2) {
                    let inner = element.document().create_element("mmultiscripts");
                    set_scripts(inner, base, pair[0], pair[1]);
                    base = inner;
                }
                set_scripts(element, base, children[children.len() - 2], children[children.len() - 1]);
                remove_what_braille_does_not_show(element, code);
            }
        }
        "msub" | "msup" | "msubsup" => {
            // x' with other scripts: the primes become the first part of the superscript
            let children = element.children().iter().filter_map(|c| c.element()).collect::<Vec<Element>>();
            if name(children[0]) == "mmultiscripts" {
                let left = children[0].children().iter().filter_map(|c| c.element()).collect::<Vec<Element>>();
                if left.len() > 1 && name(left[1]) == "mprescripts" {
                    let none = || element.document().create_element("none");
                    let (subscript, superscript) = match element_name.as_str() {
                        "msub" => (children[1], none()),
                        "msup" => (none(), children[1]),
                        _ => (children[1], children[2]),
                    };
                    let mut new_children = vec![left[0], subscript, superscript];
                    new_children.extend(&left[1..]);
                    set_name("mmultiscripts");
                    element.replace_children(new_children);
                }
            } else if name(children[0]) == "msup" {
                let base = children[0].children().iter().filter_map(|c| c.element()).collect::<Vec<Element>>();
                let is_primes = name(base[1]) == "mo" &&
                    base[1].children().iter().filter_map(|c| c.text()).all(|t| t.text().chars().all(|ch| matches!(ch, '′'..='‴' | '⁗')));
                if is_primes {
                    if element_name == "msub" {
                        set_name("msubsup");
                        element.replace_children([base[0], children[1], base[1]]);
                    } else {
                        let superscript = children[children.len() - 1];
                        let parts = if name(superscript) == "mrow" { superscript.children() } else { vec![superscript.into()] };
                        let mrow = element.document().create_element("mrow");
                        mrow.append_child(base[1]);
                        mrow.append_children(parts);
                        if element_name == "msup" {
                            element.replace_children([base[0], mrow]);
                        } else {
                            element.replace_children([base[0], children[1], mrow]);
                        }
                    }
                }
            }
        }
        "menclose" => {
            let notation = element.attribute_value("notation").map(|v| v.to_string()).unwrap_or_default();
            let mut notations = notation.split_whitespace().collect::<Vec<&str>>();
            notations.sort();
            let script_name = match notations.join(" ").as_str() {
                "top" => "mover",
                "bottom" => "munder",
                "bottom left right top" => {
                    element.set_attribute_value("notation", "box");
                    return;
                }
                sorted => {
                    element.set_attribute_value("notation", sorted);
                    return;
                }
            };
            let bar = element.document().create_element("mo");
            bar.set_text("¯");
            element.append_child(bar);
            element.remove_attribute("notation");
            set_name(script_name);
        }
        "mover" | "munder" | "munderover" => {
            for script in element.children().iter().skip(1).filter_map(|c| c.element()) {
                let text = script.children().iter().filter_map(|c| c.text()).map(|t| t.text().to_string()).collect::<String>();
                let dots = text.replace('¨', "˙˙").replace(['…', '\u{20DB}'], "˙˙˙").replace(['.', '·'], "˙");
                if !text.is_empty() && dots.chars().all(|ch| ch == '˙') {
                    script.set_text(&dots);
                    script.set_name(QName::new("mo"));
                }
            }
        }
        "mfrac" if code != "Nemeth" => element.remove_attribute("bevelled"),
        _ => (),
    }

    /// Make `element` be `base` with the scripts that are not `none`.
    fn set_scripts<'a>(element: Element<'a>, base: Element<'a>, subscript: Element<'a>, superscript: Element<'a>) {
        let is_none = |e: Element| {
            let name = e.local_name().to_string();
            return name == "none" || (name == "mrow" && e.children().is_empty());
        };
        let (script_name, children) = match (is_none(subscript), is_none(superscript)) {
            (true, true) => return,
            (true, false) => ("msup", vec![base, superscript]),
            (false, true) => ("msub", vec![base, subscript]),
            (false, false) => ("msubsup", vec![base, subscript, superscript]),
        };
        element.set_name(QName::new(script_name));
        element.replace_children(children);
    }
}

/// The upright letter for an italic one, and the bold, sans-serif, or bold sans-serif letter for one that is also italic.
#[cfg(feature = "from-braille")]
fn upright_letter(ch: char) -> char {
    const GREEK: &str = "ΑΒΓΔΕΖΗΘΙΚΛΜΝΞΟΠΡϴΣΤΥΦΧΨΩ∇αβγδεζηθικλμνξοπρςστυφχψω∂ϵϑϰϕϱϖ";
    let shift = |first: u32, new_first: u32| char::from_u32(ch as u32 - first + new_first).unwrap();
    return match ch {
        'ℎ' => 'h',
        '\u{1D434}'..='\u{1D44D}' => shift(0x1D434, 'A' as u32),
        '\u{1D44E}'..='\u{1D467}' => shift(0x1D44E, 'a' as u32),
        '\u{1D468}'..='\u{1D49B}' => shift(0x1D468, 0x1D400),  // bold italic -> bold
        '\u{1D608}'..='\u{1D63B}' => shift(0x1D608, 0x1D5A0),  // sans-serif italic -> sans-serif
        '\u{1D63C}'..='\u{1D66F}' => shift(0x1D63C, 0x1D5D4),  // sans-serif bold italic -> sans-serif bold
        '\u{1D6E2}'..='\u{1D71B}' => GREEK.chars().nth((ch as u32 - 0x1D6E2) as usize).unwrap(),
        '\u{1D71C}'..='\u{1D755}' => shift(0x1D71C, 0x1D6A8),  // Greek bold italic -> bold
        '\u{1D790}'..='\u{1D7C9}' => shift(0x1D790, 0x1D756),  // Greek sans-serif bold italic -> sans-serif bold
        _ => ch,
    };
}

/// Compare `expected` to `parsed` after both are canonicalized with [`set_mathml`] and what braille doesn't show is removed.
/// Returns a description of the first difference along with both trees. The preferences must already be set.
#[allow(dead_code)] // used in testing
#[cfg(feature = "from-braille")]
pub fn compare_for_braille(code: &str, expected: &str, parsed: &str) -> std::result::Result<(), String> {
    use libmathcat::pretty_print::mml_to_string;
    use sxd_document_no_unsafe::parser;

    // The dot operator (U+22C5) and the middle dot (U+B7) have the same cells in all codes.
    // This is done before canonicalization because it groups what is around them in different ways.
    let same_dots = |mathml: &str| mathml.replace('⋅', "·").replace("&#x22C5;", "·").replace("&#xB7;", "·");
    // So do the asterisk operator (U+2217) and `*` in Nemeth.
    let same_asterisks = |mathml: &str| mathml.replace('∗', "*").replace("&#x2217;", "*");
    let same_signs = |mathml: &str| if code == "Nemeth" { same_asterisks(&same_dots(mathml)) } else { same_dots(mathml) };
    let expected = &same_signs(expected);
    let parsed = &same_signs(parsed);

    let expected_canon = set_mathml(expected).unwrap_or_else(|e| {
        panic!("{code} set_mathml(expected) failed: {e}\nmathml={expected}")
    });
    let parsed_canon = set_mathml(parsed).unwrap_or_else(|e| {
        panic!("{code} set_mathml(parsed) failed: {e}\nparsed={parsed}")
    });

    let pkg_expected = parser::parse(&expected_canon).expect("parse expected canon MathML");
    let pkg_parsed = parser::parse(&parsed_canon).expect("parse parsed canon MathML");
    let el_expected = get_element(&pkg_expected);
    let el_parsed = get_element(&pkg_parsed);
    for element in [el_expected, el_parsed] {
        trim_element(element, false);
        remove_what_braille_does_not_show(element, code);
    }

    return is_same_element(el_expected, el_parsed, FROM_BRAILLE_IGNORE_ATTRS).map_err(|e| {
        format!("{e}\nexpected (canon):\n{}\nparsed (canon):\n{}", mml_to_string(el_expected), mml_to_string(el_parsed))
    });
}

/// Set the preferences that a [`test_braille_prefs`] test for `code` uses.
#[allow(dead_code)] // used in testing
#[cfg(feature = "from-braille")]
pub fn set_from_braille_prefs(code: &str, test_prefs: &[(&str, &str)]) {
    set_rules_dir(abs_rules_dir_path()).unwrap();
    set_preference("DecimalSeparator", "Auto").unwrap();
    set_preference("BrailleNavHighlight", "Off").unwrap();
    set_preference("BrailleCode", code).unwrap();
    set_preference("LaTeX_UseShortName", "false").unwrap();
    set_preference("Polish_BrailleLevel", "Advanced").unwrap();
    set_language_for_braille_code(code);

    // Match `test_braille_prefs`: reset then apply case-specific overrides.
    set_preference("UseSpacesAroundAllOperators", "false").unwrap();
    for &(pref_name, pref_value) in test_prefs {
        set_preference(pref_name, pref_value).unwrap();
    }
}

/// Parse `braille` and require the result to be the same as `mathml` (see [`compare_for_braille`]).
///
/// `mathml` must be the MathML of the MathML→braille test with this braille, or an equivalent of it.
/// `tests/from_braille_expected.rs` checks that.
#[allow(dead_code)] // used in testing
#[allow(non_snake_case)]
#[cfg(feature = "from-braille")]
pub fn test_from_braille(code: &str, mathml: &str, braille: &str) -> Result<()> {
    return test_from_braille_prefs(code, vec![], mathml, braille);
}

/// Like [`test_from_braille`], but applies the same preference overrides as
/// [`test_braille_prefs`] so FromBraille / round-trip stay aligned with the
/// forward MathML→braille test that produced the braille string.
#[allow(dead_code)] // used in testing
#[allow(non_snake_case)]
#[cfg(feature = "from-braille")]
pub fn test_from_braille_prefs(
    code: &str,
    test_prefs: Vec<(&str, &str)>,
    mathml: &str,
    braille: &str,
) -> Result<()> {
    init_panic_handler();
    let result = catch_unwind(AssertUnwindSafe(|| {
        set_from_braille_prefs(code, &test_prefs);
        let parsed = libmathcat::parser::Braille_to_MathML(braille, code).unwrap_or_else(|e| {
            panic!("{code} parse failed: {e}\nbraille={braille}\nexpected≈{mathml}")
        });
        if let Err(difference) = compare_for_braille(code, mathml, &parsed) {
            panic!("{code} FromBraille canonical mismatch: braille: {braille}\nraw parsed:\n{parsed}\n{difference}");
        }
        Ok(())
    }));
    return report_any_panic(result);
}
