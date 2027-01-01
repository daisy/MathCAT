//! Calls to MathCAT when the Rules directory is missing or invalid must return an error, not crash (panic).
//! Each test runs in its own thread, so each starts without a Rules directory.
//! Run: `cargo test --test invalid_rules_dir`
#![allow(clippy::needless_return)]

mod common;
use common::abs_rules_dir_path;
use libmathcat::interface::*;

/// Calls every interface function and returns the names of those that crashed (panicked).
/// A panic is caught by MathCAT and turned into an error whose message starts with "MathCAT crash!".
fn functions_that_crash() -> Vec<String> {
    let mut crashed = Vec::new();
    check("get_supported_languages", get_supported_languages(), &mut crashed);
    check("get_supported_braille_codes", get_supported_braille_codes(), &mut crashed);
    check("get_supported_speech_styles", get_supported_speech_styles("en"), &mut crashed);
    check("get_preference", get_preference("Language"), &mut crashed);
    check("set_preference", set_preference("Language", "en"), &mut crashed);
    check("set_preference(BrailleCode)", set_preference("BrailleCode", "Nemeth"), &mut crashed);
    check("set_mathml", set_mathml("<math><mi id='x'>x</mi><mo>+</mo><mn>2</mn></math>"), &mut crashed);
    check("get_spoken_text", get_spoken_text(), &mut crashed);
    check("get_overview_text", get_overview_text(), &mut crashed);
    check("get_braille", get_braille(""), &mut crashed);
    check("get_braille(id)", get_braille("x"), &mut crashed);
    check("get_navigation_braille", get_navigation_braille(), &mut crashed);
    check("do_navigate_command", do_navigate_command("ZoomIn"), &mut crashed);
    check("do_navigate_keypress", do_navigate_keypress(39, false, false, false, false), &mut crashed);
    check("set_navigation_node", set_navigation_node("x", 0), &mut crashed);
    check("get_navigation_mathml", get_navigation_mathml(), &mut crashed);
    check("get_navigation_mathml_id", get_navigation_mathml_id(), &mut crashed);
    check("get_navigation_highlight_ids", get_navigation_highlight_ids(), &mut crashed);
    check("get_braille_position", get_braille_position(), &mut crashed);
    check("get_navigation_node_from_braille_position", get_navigation_node_from_braille_position(0), &mut crashed);
    return crashed;

    fn check<T>(name: &str, result: anyhow::Result<T>, crashed: &mut Vec<String>) {
        if let Err(e) = result {
            let message = errors_to_string(&e);
            if message.contains("MathCAT crash") {
                crashed.push(format!("{name}: {message}"));
            }
        }
    }
}

/// `set_rules_dir` was never called: every call returns an error or a value, none crash.
#[test]
fn no_rules_dir_set() {
    let crashed = functions_that_crash();
    assert!(crashed.is_empty(), "these crashed:\n{}", crashed.join("\n"));
}

/// `set_rules_dir` was given a directory that doesn't exist: it returns an error and no later call crashes.
#[test]
fn nonexistent_rules_dir() {
    assert!(set_rules_dir("this directory does not exist").is_err());
    let crashed = functions_that_crash();
    assert!(crashed.is_empty(), "these crashed:\n{}", crashed.join("\n"));
}

/// `set_rules_dir` was given a directory that exists but has no rules in it:
/// it returns an error and no later call crashes.
#[test]
fn empty_rules_dir() {
    let empty_dir = tempfile::tempdir().unwrap();
    assert!(set_rules_dir(empty_dir.path().to_str().unwrap()).is_err());
    let crashed = functions_that_crash();
    assert!(crashed.is_empty(), "these crashed:\n{}", crashed.join("\n"));
}

/// Old packages can contain partially extracted languages. Tell callers to reinstall instead
/// of silently using a fallback language or overwriting edited YAML.
#[cfg(not(feature = "include-zip"))]
#[test]
fn nested_rules_package_reports_migration() {
    let dir = tempfile::tempdir().unwrap();
    let en = dir.path().join("Languages/en");
    std::fs::create_dir_all(&en).unwrap();
    std::fs::write(en.join("en.zip"), []).unwrap();
    let error = set_rules_dir(dir.path().to_str().unwrap()).unwrap_err();
    assert!(errors_to_string(&error).contains("Nested rules ZIPs"));
    assert!(!en.join("unicode.yaml").exists());
}

/// A good Rules directory but no MathML: the lists of languages, braille codes and speech styles aren't empty,
/// and the calls that need a navigation node return an error, they don't crash.
#[test]
fn no_mathml_set() {
    set_rules_dir(abs_rules_dir_path()).unwrap();
    assert!(get_supported_languages().unwrap().iter().any(|lang| lang == "en"));
    assert!(get_supported_braille_codes().unwrap().iter().any(|code| code == "Nemeth"));
    assert!(get_supported_speech_styles("en").unwrap().iter().any(|style| style == "ClearSpeak"));
    assert!(get_navigation_mathml_id().is_err());
    assert!(get_braille_position().is_err());
    assert!(get_navigation_node_from_braille_position(0).is_err());
    let crashed = functions_that_crash();
    assert!(crashed.is_empty(), "these crashed:\n{}", crashed.join("\n"));
}

/// A good Rules directory, then `set_mathml` with MathML that doesn't parse: no later call crashes.
#[test]
fn bad_mathml_set() {
    set_rules_dir(abs_rules_dir_path()).unwrap();
    set_mathml("<math><mi id='x'>x</mi></math>").unwrap();
    assert!(set_mathml("<math><mi>x</math>").is_err());
    assert!(get_navigation_mathml_id().is_err());
    let crashed = functions_that_crash();
    assert!(crashed.is_empty(), "these crashed:\n{}", crashed.join("\n"));
}

/// A good Rules directory followed by a bad one: the bad one returns an error and no later call crashes.
#[test]
fn good_then_nonexistent_rules_dir() {
    set_rules_dir(abs_rules_dir_path()).unwrap();
    set_mathml("<math><mi id='x'>x</mi><mo>+</mo><mn>2</mn></math>").unwrap();
    assert!(set_rules_dir("this directory does not exist").is_err());
    let crashed = functions_that_crash();
    assert!(crashed.is_empty(), "these crashed:\n{}", crashed.join("\n"));
}
