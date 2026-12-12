//! Checks the tests in `tests/FromBraille` (braille → MathML) against the tests in `tests/braille` (MathML → braille).
//!
//! At one time, many of the expected values in `tests/FromBraille` were whatever the parser gave for the braille,
//! so those tests passed when the parser was wrong. This test keeps that from happening again. The rules are:
//! * A test in `tests/FromBraille` must have the braille and MathML of the test in `tests/braille` with the same name.
//! * If braille can't show a difference, the test can have an equivalent of that MathML.
//!   A comment starting with `// equivalent:` must give the reason.
//! * A comment starting with `// input only:` must explain braille that no test in `tests/braille` has.
//!   A file can have one `//! input only:` comment for all of its tests.
//! * A comment starting with `// other braille:` must explain a second way to write the braille for the same MathML.
//!
//! These comments go before the `let expr` or the `test_from_braille` that they are for.
#![cfg(feature = "from-braille")]
#![allow(non_snake_case)]
#![allow(clippy::needless_return)]

mod common;

use common::*;
use regex::{Captures, Regex};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

/// A call to `test_braille` or `test_from_braille` (or to the `_prefs` version)
struct Call {
    prefs: Vec<(String, String)>,
    mathml: String,
    braille: String,
    /// The special comments between the previous call and this one, such as "equivalent"
    comments: Vec<String>,
}

/// A test function and the calls in it
struct Test {
    file: String,
    name: String,
    calls: Vec<Call>,
}

/// The value of the Rust string literal captured by `raw` (`r"…"` or `r#"…"#`) or `plain` (`"…"`).
fn literal(captures: &Captures, raw: &str, raw_hash: &str, plain: &str) -> Option<String> {
    if let Some(text) = captures.name(raw).or(captures.name(raw_hash)) {
        return Some(text.as_str().to_string());
    }
    let text = captures.name(plain)?.as_str();
    let escape = Regex::new(r"(?s)\\(u\{([0-9a-fA-F]+)\}|\r?\n\s*|.)").unwrap();
    return Some(escape.replace_all(text, |c: &Captures| {
        if let Some(code) = c.get(2) {
            return char::from_u32(u32::from_str_radix(code.as_str(), 16).unwrap()).unwrap().to_string();
        }
        return match &c[1] {
            "n" => "\n".to_string(),
            "t" => "\t".to_string(),
            "r" => "\r".to_string(),
            other if other.trim().is_empty() => String::new(),     // line continuation
            other => other.to_string(),
        };
    }).to_string());
}

/// Read the tests in all the files of a directory.
/// Only literal strings and variables set to them are understood, so the tests that use loops are left out.
fn read_tests(dir: &Path) -> Vec<Test> {
    let string = |name: &str| format!(r##"(?:r#"(?P<{name}h>.*?)"#|r"(?P<{name}r>[^"]*)"|"(?P<{name}p>(?:[^"\\]|\\.)*)")"##);
    let function = Regex::new(r"(?sm)^#\[test\]\s*(?:#\[[^\n]*\]\s*|//[^\n]*\n)*fn (\w+) ?\(\)[^{\n]*\{(.*?)^\}").unwrap();
    let token = Regex::new(&format!(
        r#"(?sx)
           //\ *(?P<tag>equivalent|input\ only|other\ braille):\ *\S[^\n]*
          |//[^\n]*
          |let\s+(?P<var>\w+)\s*=\s*{value}\s*;
          |\btest_(?:from_)?braille(?:_prefs)?\(\s*"\w+"\s*,
              \s*(?:(?P<prefs>vec!\[.*?\]|prefs(?:\.clone\(\))?)\s*,)?
              \s*(?:(?P<mathml>\w+)|{mathml_string})\s*,\s*{braille}\s*,?\s*\)
          |{other}
        "#,
        value = string("v").replace('#', r"\#"),
        mathml_string = string("m").replace('#', r"\#"),
        braille = string("b").replace('#', r"\#"),
        other = string("o").replace('#', r"\#"),
    )).unwrap();
    let pref = Regex::new(r#"\("([^"]*)",\s*"([^"]*)"\)"#).unwrap();
    let prefs_variable = Regex::new(r"(?s)let prefs = (vec!\[.*?\]);").unwrap();

    let mut tests = Vec::new();
    let mut paths = fs::read_dir(dir).unwrap().map(|entry| entry.unwrap().path()).collect::<Vec<_>>();
    paths.sort();
    for path in paths.iter().filter(|path| path.extension().is_some_and(|ext| ext == "rs")) {
        let text = fs::read_to_string(path).unwrap().replace("\r\n", "\n");
        let is_input_only_file = text.lines().any(|line| line.starts_with("//! input only:"));
        for function in function.captures_iter(&text) {
            let body = &function[2];
            let mut variables = HashMap::new();
            let mut comments = if is_input_only_file { vec!["input only file".to_string()] } else { vec![] };
            let mut calls = Vec::new();
            for token in token.captures_iter(body) {
                if let Some(tag) = token.name("tag") {
                    comments.push(tag.as_str().to_string());
                } else if let Some(variable) = token.name("var") {
                    variables.insert(variable.as_str(), literal(&token, "vr", "vh", "vp").unwrap());
                } else if let Some(braille) = literal(&token, "br", "bh", "bp") {
                    let mathml = match token.name("mathml") {
                        Some(variable) => variables.get(variable.as_str()).cloned(),
                        None => literal(&token, "mr", "mh", "mp"),
                    };
                    let Some(mathml) = mathml else {
                        continue;
                    };
                    let prefs = match token.name("prefs").map(|prefs| prefs.as_str()) {
                        None => "",
                        Some(prefs) if prefs.starts_with("vec!") => prefs,
                        Some(_) => prefs_variable.captures(body).unwrap().get(1).unwrap().as_str(),
                    };
                    let prefs = pref.captures_iter(prefs).map(|p| (p[1].to_string(), p[2].to_string())).collect();
                    let next_comments = comments.iter().filter(|&c| c == "input only file").cloned().collect();
                    calls.push(Call { prefs, mathml, braille, comments: std::mem::replace(&mut comments, next_comments) });
                }
            }
            tests.push(Test {
                file: path.file_name().unwrap().to_string_lossy().to_string(),
                name: function[1].to_string(),
                calls,
            });
        }
    }
    return tests;
}

/// Returns what is wrong with one call in a `tests/FromBraille` test.
fn check_call(code: &str, test: &Test, call: &Call, output_tests: &[Test]) -> Option<String> {
    let is_this_test = |output: &&Test| output.file == test.file && output.name == test.name;
    let is_same_braille = |output: &&Call| output.braille == call.braille && output.prefs == call.prefs;
    let has_comment = |comment: &str| call.comments.iter().any(|c| c == comment);

    // The test with the same name is the one that matters. If it doesn't have this braille, use any that do.
    let mut output_calls = output_tests.iter().filter(is_this_test)
        .flat_map(|t| &t.calls).filter(is_same_braille).collect::<Vec<&Call>>();
    if output_calls.is_empty() {
        output_calls = output_tests.iter().flat_map(|t| &t.calls).filter(is_same_braille).collect();
    }
    if output_calls.is_empty() {
        let has_reason = has_comment("input only") || has_comment("other braille") || has_comment("input only file");
        return if has_reason {
            None
        } else {
            Some("no MathML→braille test has this braille. Use the braille of the test with the same name, \
                  or add an '// input only:' or '// other braille:' comment".to_string())
        };
    }

    let prefs = call.prefs.iter().map(|(name, value)| (name.as_str(), value.as_str())).collect::<Vec<_>>();
    set_from_braille_prefs(code, &prefs);
    let is_same_mathml = output_calls.iter().any(|output| compare_for_braille(code, &output.mathml, &call.mathml).is_ok());
    return match (is_same_mathml, has_comment("equivalent")) {
        (true, false) | (false, true) => None,
        (false, false) => Some("the MathML is not that of the MathML→braille test. If braille can't show the difference, \
                                add an '// equivalent:' comment with the reason. Otherwise use the MathML of that test".to_string()),
        (true, true) => Some("the MathML is that of the MathML→braille test, so remove the '// equivalent:' comment".to_string()),
    };
}

/// Each test in `tests/FromBraille` must have the braille and MathML of the matching test in `tests/braille`,
/// or a comment that says why not.
#[test]
fn expected_mathml_comes_from_output_tests() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
    let mut problems = Vec::new();
    let mut n_calls = 0;
    for code in ["Nemeth", "UEB", "ASCIIMath", "LaTeX"] {
        let output_tests = read_tests(&root.join("braille").join(code));
        for test in read_tests(&root.join("FromBraille").join(code)) {
            let mut add_problem = |braille: &str, problem: &str| {
                problems.push(format!("{code}/{}::{} {braille}\n    {problem}", test.file, test.name));
            };
            for call in &test.calls {
                n_calls += 1;
                if let Some(problem) = check_call(code, &test, call, &output_tests) {
                    add_problem(&call.braille, &problem);
                }
            }
            // If the braille in the output test changes, the input test must change too.
            for output in output_tests.iter().filter(|t| t.file == test.file && t.name == test.name) {
                for output_call in &output.calls {
                    if !test.calls.iter().any(|call| call.braille == output_call.braille && call.prefs == output_call.prefs) {
                        add_problem(&output_call.braille, "the test with this name in tests/braille has this braille, but this test doesn't");
                    }
                }
            }
        }
    }
    assert!(n_calls > 1100, "Only {n_calls} calls to test_from_braille were found. Is 'read_tests' out of date?");
    // MathCAT's panic handler hides the message of an assert, so print the problems.
    println!("{}", problems.join("\n"));
    assert!(problems.is_empty(), "{} problems", problems.len());
}

/// `read_tests` can't read the tests that make MathML and braille in a loop. They must have the same braille
/// strings as the output tests with the same names.
#[test]
fn loops_have_braille_of_output_tests() {
    let function = Regex::new(r"(?sm)^fn (\w+) ?\(\)[^{\n]*\{(.*?)^\}").unwrap();
    let braille = Regex::new("[\u{2800}-\u{28FF}]+").unwrap();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
    let functions = |dir: &str, file: &str| {
        let text = fs::read_to_string(root.join(dir).join(file)).unwrap_or_default().replace("\r\n", "\n");
        return function.captures_iter(&text).map(|f| (f[1].to_string(), f[2].to_string())).collect::<HashMap<_, _>>();
    };
    // the comments can differ
    let cells = |body: &str| body.lines().filter_map(|line| line.split("//").next())
        .flat_map(|line| braille.find_iter(line).map(|m| m.as_str().to_string()).collect::<Vec<_>>()).collect::<Vec<_>>();
    for file in ["Nemeth/other.rs", "UEB/other.rs"] {
        let output_tests = functions("braille", file);
        for (name, body) in functions("FromBraille", file).iter().filter(|(_, body)| body.contains("\", &")) {
            let output = output_tests.get(name).unwrap_or_else(|| panic!("{file}: no output test has the name {name}"));
            assert_eq!(cells(output), cells(body), "{file}: {name} has different braille");
        }
    }
}

/// `read_tests` can miss a call that is written in a new way. Then that call would not be checked.
#[test]
fn all_calls_are_found() {
    // `&` is for MathML that is made in a loop; `loops_have_braille_of_output_tests` checks those.
    let call = Regex::new(r#"(?m)^[^/\n]*\btest_from_braille(?:_prefs)?\((?:\s*$|\s*"\w+",\s*[^&\s])"#).unwrap();
    for code in ["Nemeth", "UEB", "ASCIIMath", "LaTeX"] {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/FromBraille").join(code);
        let in_files = fs::read_dir(&dir).unwrap()
            .map(|entry| call.find_iter(&fs::read_to_string(entry.unwrap().path()).unwrap()).count()).sum::<usize>();
        let found = read_tests(&dir).iter().map(|test| test.calls.len()).sum::<usize>();
        assert_eq!(in_files, found, "{code}: some calls to test_from_braille are not understood by 'read_tests'");
    }
}
