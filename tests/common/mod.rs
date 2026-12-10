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
        "Finnish" => "fi",
        "French" => "fr",
        "Russian" => "ru",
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

        let children = mathml.children();
        if children.is_empty() || (children.len() == 1 && children[0].element().is_none()) {
            return mathml;
        }

        for child in children {
            clean_attrs(child.element().unwrap());
        }
        mathml
    }

    report_any_panic(result)
}

/// Attrs ignored when comparing FromBraille parse output to forward-test MathML
/// (mirrors `IGNORE_ATTRS` in MathMLData/compare_mathml_in_csv.py `areCanonicallyEqual`,
/// plus a few presentation-only attrs that forward UEB does not encode).
#[allow(dead_code)]
pub const FROM_BRAILLE_IGNORE_ATTRS: &[&str] = &[
    "id",
    "class",
    "displaystyle",
    "scriptlevel",
    "xmlns",
    "display",
    "data-id-added",
    // LaTeX environments infer intent (`:matrix`, `:piecewise`, …) that the source tree may not carry.
    "intent",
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
    "data-mjx-auto-op",
    "data-mjx-texclass",
    "stretchy",
    "accent",
    "accentover",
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
    "mathvariant",
    "intent",
    "arg",
    "bevelled",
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

/// Normalize for comparison the same way as `areCanonicallyEqual` in
/// MathMLData/compare_mathml_in_csv.py (after SetMathML + attr strip).
#[cfg(feature = "from-braille")]
fn normalize_from_braille_canon(mathml: &str) -> String {
    mathml
        .replace("<mtext", "<mi")
        .replace("</mtext>", "</mi>")
        .replace("<mprescripts></mprescripts>", "<mprescripts/>")
        // Adjacent identifiers may get U+2062 or U+2063 from canonicalize; braille
        // does not encode which invisible operator was intended.
        .replace('\u{2062}', "\u{2063}")
        .replace("&#x2062;", "&#x2063;")
        .replace("&#x2062", "&#x2063")
}

/// Parse `braille` and require the result to be canonically equal to `mathml`
/// (both sides run through [`set_mathml`], then compared with attrs stripped).
#[allow(dead_code)] // used in testing
#[allow(non_snake_case)]
#[cfg(feature = "from-braille")]
pub fn test_from_braille(code: &str, mathml: &str, braille: &str) -> Result<()> {
    test_from_braille_prefs(code, vec![], mathml, braille)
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
    use libmathcat::pretty_print::mml_to_string;
    use sxd_document_no_unsafe::parser;

    init_panic_handler();
    let result = catch_unwind(AssertUnwindSafe(|| {
        set_rules_dir(abs_rules_dir_path()).unwrap();
        set_preference("DecimalSeparator", "Auto").unwrap();
        set_preference("BrailleNavHighlight", "Off").unwrap();
        set_preference("BrailleCode", code).unwrap();
        set_preference("LaTeX_UseShortName", "false").unwrap();
        set_language_for_braille_code(code);

        // Match `test_braille_prefs`: reset then apply case-specific overrides.
        set_preference("UseSpacesAroundAllOperators", "false").unwrap();
        for &(pref_name, pref_value) in &test_prefs {
            set_preference(pref_name, pref_value).unwrap();
        }

        let parsed = libmathcat::parser::Braille_to_MathML(braille, code).unwrap_or_else(|e| {
            panic!("{code} parse failed: {e}\nbraille={braille}\nexpected≈{mathml}")
        });

        // Canonicalize both sides the same way (SetMathML), then compare trees.
        let expected_canon = set_mathml(mathml).unwrap_or_else(|e| {
            panic!("{code} set_mathml(expected) failed: {e}\nmathml={mathml}")
        });
        let parsed_canon = set_mathml(&parsed).unwrap_or_else(|e| {
            panic!("{code} set_mathml(parsed) failed: {e}\nparsed={parsed}")
        });
        let expected_canon = normalize_from_braille_canon(&expected_canon);
        let parsed_canon = normalize_from_braille_canon(&parsed_canon);

        let pkg_expected = parser::parse(&expected_canon).expect("parse expected canon MathML");
        let pkg_parsed = parser::parse(&parsed_canon).expect("parse parsed canon MathML");
        let el_expected = get_element(&pkg_expected);
        let el_parsed = get_element(&pkg_parsed);
        trim_element(el_expected, false);
        trim_element(el_parsed, false);

        if let Err(e) = is_same_element(el_expected, el_parsed, FROM_BRAILLE_IGNORE_ATTRS) {
            panic!(
                "{code} FromBraille canonical mismatch: {e}\nbraille: {braille}\n\
                 raw parsed:\n{parsed}\n\
                 expected (canon):\n{}\nparsed (canon):\n{}",
                mml_to_string(el_expected),
                mml_to_string(el_parsed)
            );
        }
        Ok(())
    }));
    report_any_panic(result)
}
