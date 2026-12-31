//! The interface module provides functionality both for calling from an API and also running the code from `main`.
//!
#![allow(non_snake_case)]
#![allow(clippy::needless_return)]
use std::cell::RefCell;

use crate::canonicalize::{as_text, create_mathml_element};
use crate::errors::*;
use phf::{phf_map, phf_set};
use lazy_regex::{lazy_regex, Lazy};
use regex::{Captures, Regex};
use sxd_document_no_unsafe::dom::{Element, Document, ChildOfRoot, ChildOfElement, Attribute};
use sxd_document_no_unsafe::parser;
use sxd_document_no_unsafe::Package;
use sxd_document_no_unsafe::{as_str, as_qname};

use crate::canonicalize::{as_element, name};
use crate::shim_filesystem::{find_all_dirs_shim, find_files_in_dir_that_ends_with_shim, is_dir_shim};
use log::{debug, error};

use crate::navigate::*;
use crate::pretty_print::mml_to_string;
use crate::xpath_functions::{is_leaf, IsNode};
use std::panic::{catch_unwind, AssertUnwindSafe};

/// Maximum depth of the MathML that is given to MathCAT, to prevent stack overflow (a 1MB stack overflowed at about 400 levels).
/// It is larger than `MAX_CANONICAL_DEPTH` because many of the levels are often `mrow`s, `mstyle`s, etc., that canonicalization removes.
pub const MAX_DEPTH: usize = 200;

/// Maximum depth of the MathML after it is canonicalized, to prevent stack overflow in what uses it (speech, braille, navigation).
/// It is also the maximum depth of the intent tree.
/// It is checked separately because canonicalization can nest a flat row: each prefix operator starts an `mrow`.
///
/// A stack overflow can't be caught, so this has to be safe for the smallest stack that is likely: 1MB (the default for a
/// program on Windows). That is enough for 250 levels of the worst case that was found (nested `mmultiscripts`), and part of
/// the stack is used by the program that calls MathCAT. Real expressions rarely have more than 15 levels.
///
/// The functions in speech.rs that apply the rules call each other several times for each level (about 20 calls for
/// `mmultiscripts`), so their stack frames need to be small. That is why many functions there are `#[inline(never)]`: if a
/// function is inlined, what it stores is part of the caller's frame even when it isn't called.
pub const MAX_CANONICAL_DEPTH: usize = 128;

/// Return an error if there are more than `max_depth` levels of elements in `mathml`
pub fn assure_depth(mathml: Element, max_depth: usize) -> Result<()> {
    let mut elements = vec![(mathml, 1)];       // not recursive because the tree might be very deep
    while let Some((element, depth)) = elements.pop() {
        if depth > max_depth {
            bail!("MathML is too deeply nested to process");
        }
        elements.extend(element.children().iter().filter_map(|child| child.element()).map(|child| (child, depth + 1)));
    }
    return Ok( () );
}

// Limits on the speech (or braille) and on the intent tree for an expression, to prevent DoS attacks.
// Both are relative to the size of the MathML string given to `set_mathml` (not counting whitespace), with a minimum.
// The minimums cover short expressions, where the ratios vary the most. The per-byte limits only matter for long ones
//   (over 2,000 bytes for speech, over 500 for intent), where the ratios average out. In MathCAT's tests (all languages
//   and speech styles), expressions of 500 bytes or more have at most 1.5 bytes of speech and 0.4 intent nodes per byte.
//   The largest ratios for any expression (4.1 and 0.8) are still under the limits.
// Going past a limit means some part of the expression is being repeated many times (e.g., nested intervals in
//   ClearSpeak, or a nested intent such as `_($a,$a)`), which can take time exponential in the size of the MathML.
/// Most bytes of speech (or braille) per byte of MathML
pub const SPEECH_BYTES_PER_MATHML_BYTE: usize = 5;
/// The speech (or braille) limit is never less than this
pub const MIN_SPEECH_BYTES_LIMIT: usize = 10_000;
/// Most intent tree nodes per byte of MathML
pub const INTENT_NODES_PER_MATHML_BYTE: usize = 2;
/// The intent tree limit is never less than this
pub const MIN_INTENT_NODES_LIMIT: usize = 1_000;

thread_local! {
    /// The size of the MathML string given to `set_mathml`, not counting whitespace (used for the limits above)
    static MATHML_SIZE: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// The most bytes of speech (or braille) that can be generated for the current MathML
pub fn speech_bytes_limit() -> usize {
    return MATHML_SIZE.with(|size| MIN_SPEECH_BYTES_LIMIT.max(SPEECH_BYTES_PER_MATHML_BYTE * size.get()));
}

/// The most nodes that can be built for the intent tree of the current MathML
pub fn intent_nodes_limit() -> usize {
    return MATHML_SIZE.with(|size| MIN_INTENT_NODES_LIMIT.max(INTENT_NODES_PER_MATHML_BYTE * size.get()));
}

#[cfg(feature = "enable-logs")]
use std::sync::Once;
#[cfg(feature = "enable-logs")]
static INIT: Once = Once::new();

fn enable_logs() {
    #[cfg(feature = "enable-logs")]
    INIT.call_once(||{
        #[cfg(target_os = "android")]
        {
            use log::*;
            use android_logger::*;
        
            android_logger::init_once(
                Config::default()
                .with_max_level(LevelFilter::Trace)
                .with_tag("MathCat")
            );    
            trace!("Activated Android logger!");  
        }    
    });
}

// For getting a message from a panic
thread_local! {
    // Stores (Message, File, Line)
    static PANIC_INFO: RefCell<Option<(String, String, u32)>> = const { RefCell::new(None) };
    /// The number of MathCAT calls on this thread that are catching panics (see [`catch_panics`]).
    static CATCHING_PANICS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Initialize the panic handler to catch panics and store the message, file, and line number in `PANIC_INFO`.
///
/// Installed once. A panic inside a MathCAT call (see [`catch_panics`]) is returned to the caller as an error
/// (see [`report_any_panic`]), so it isn't printed, except under `#[cfg(test)]`.
/// Any other panic (e.g., a failed assert in a test, or a panic in the program that uses MathCAT)
/// is passed on to the previous hook, which prints it.
pub fn init_panic_handler() {
    use std::panic;
    use std::sync::Once;

    static INSTALL: Once = Once::new();
    INSTALL.call_once(|| {
        let previous = panic::take_hook();
        panic::set_hook(Box::new(move |info| {
            let (file, line) = info.location()
                .map(|l| (l.file().to_string(), l.line()))
                .unwrap_or_else(|| ("unknown".to_string(), 0));

            let payload = info.payload();
            let msg = if let Some(s) = payload.downcast_ref::<&'static str>() {
                s.to_string()
            } else if let Some(s) = payload.downcast_ref::<String>() {
                s.clone()
            } else {
                "Unknown panic payload".to_string()
            };

            // Use try_with/try_borrow_mut to ensure the hook never panics itself
            let _ = PANIC_INFO.try_with(|cell| {
                if let Ok(mut slot) = cell.try_borrow_mut() {
                    *slot = Some((msg, file, line));
                }
            });

            // A panic in a MathCAT call becomes an error, so ATs don't want it printed too; other panics are not MathCAT's.
            let caught_by_mathcat = CATCHING_PANICS.try_with(|n| n.get() > 0).unwrap_or(false);
            if cfg!(test) || !caught_by_mathcat {
                previous(info);
            }
        }));
    });
}

pub fn report_any_panic<T>(result: Result<Result<T, Error>, Box<dyn std::any::Any + Send>>) -> Result<T, Error> {
    match result {
        Ok(val) => val,
        Err(payload) => {
            // Prefer details captured by the hook (includes file:line).
            if let Some((msg, file, line)) = PANIC_INFO.with(|cell| cell.borrow_mut().take()) {
                return Err(anyhow::anyhow!(
                    "MathCAT crash! Please report the following information: '{}' at {}:{}",
                    msg, file, line
                ));
            }
            // Fallback: catch_unwind always provides the payload even if the hook did not run.
            let msg = if let Some(s) = payload.downcast_ref::<&'static str>() {
                (*s).to_string()
            } else if let Some(s) = payload.downcast_ref::<String>() {
                s.clone()
            } else {
                return Err(anyhow::anyhow!("MathCAT crash! -- please report"));
            };
            Err(anyhow::anyhow!(
                "MathCAT crash! Please report the following information: '{}'",
                msg
            ))
        }
    }
} 

/// Calls `f`, returning any panic in it as an error (see [`report_any_panic`]).
/// MathCAT's panic hook doesn't print such a panic (see [`init_panic_handler`]).
fn catch_panics<T>(f: impl FnOnce() -> Result<T>) -> Result<T> {
    init_panic_handler();
    CATCHING_PANICS.with(|n| n.set(n.get() + 1));
    let result = catch_unwind(AssertUnwindSafe(f));
    CATCHING_PANICS.with(|n| n.set(n.get() - 1));
    return report_any_panic(result);
}

/// Attributes MathCAT writes while it works on an expression. If the input already has one,
/// later code can treat the caller's tree as MathCAT's own and crash or loop
/// (for example `data-from-mathml` made chemistry detection recurse until the stack overflowed).
/// Names that start with `data-annotation` are also MathCAT's: canonicalization copies
/// `<annotation>` and `<annotation-xml>` onto those attributes.
/// Kept, because MathCAT reads them from the input:
/// * `data-latex` and `data-mjx-...` (MathJax, including mhchem)
/// * `data-braille-typeform` (Russian braille layout)
/// * `data-unicode` (a braille override some codes honor)
///
/// These are MathCAT's own, but they are also kept. MathCAT's output might be given back to it, and what they say about
/// the author's MathML isn't anywhere else in that output:
/// * `data-previous-space-width` and `data-following-space-width` (the spaces that were next to a token; braille needs them)
/// * `data-added` (something is missing)
/// * `data-acts_as_operator` ("∇×" and "∇⋅")
/// * `data-stackalign` (how elementary math was aligned)
/// * the marks on an invisible operator that MathCAT added -- see `is_kept_on_invisible_operator`
static MATHCAT_DATA_ATTRS: phf::Set<&str> = phf_set! {
    "data-changed",
    "data-chem-element",
    "data-chem-equation",
    "data-chem-equation-op",
    "data-chem-formula",
    "data-chem-formula-op",
    "data-chem-orbital",
    "data-chem-orbital-separator",
    "data-chem-specification",
    "data-chem-spin",
    "data-chemical-bond",
    "data-chem-state",
    "data-chem-table-scanned",
    "data-crossout",
    "data-decimalpoint",
    "data-digit-col",
    "data-elem-carry-terminator",
    "data-empty-in-2D",
    "data-from-mathml",
    "data-function-guess",
    "data-function-likelihood",
    "data-grid-skip",
    "data-id-added",
    "data-id-offset",
    "data-intent-overlay-name",
    "data-intent-overlay-text",
    "data-intent-property",
    "data-intent-type",
    "data-likely-unit",
    "data-longdiv-layout",
    "data-longdiv-separator",
    "data-maybe-chemistry",
    "data-merged",
    "data-nemeth-frac-level",
    "data-not-place-value",
    "data-number",
    "data-operator",
    "data-operator-column",
    "data-position",
    "data-repeating-decimal",
    "data-repeating-decimal-digit",
    "data-roman-numeral",
    "data-row-digits",
    "data-separator",
    "data-separator-column",
    "data-space-after",
    "data-split",
    "data-such-that",
    "data-unit-grouping",
    "data-width",
    "data-written-number",
};

fn is_mathcat_data_attr(name: &str) -> bool {
    return MATHCAT_DATA_ATTRS.contains(name) ||
           name == "data-annotation" ||
           name.starts_with("data-annotation-");
}

/// Remove MathCAT's own `data-*` attributes from the parsed tree before canonicalization.
fn strip_mathcat_attributes(mathml: Element, depth: usize) {
    if depth > MAX_DEPTH {
        return;
    }

    let could_be_added_operator = could_be_added_operator(mathml);
    let mut to_remove = Vec::new();
    for attr in mathml.attributes() {
        let attr_name = attr.name();
        let qname = as_qname!(attr_name);
        let local = as_str!(qname.local_part());
        if is_mathcat_data_attr(local) && !(could_be_added_operator && is_kept_on_invisible_operator(local, as_str!(attr.value()))) {
            let namespace = qname.namespace_uri().map(|uri| as_str!(uri).to_string());
            to_remove.push((namespace, local.to_string()));
        }
    }
    for (namespace, local) in to_remove {
        if let Some(namespace) = namespace {
            mathml.remove_attribute((namespace.as_str(), local.as_str()));
        } else {
            mathml.remove_attribute(local.as_str());
        }
    }

    for child in mathml.children() {
        if let ChildOfElement::Element(child) = child {
            strip_mathcat_attributes(child, depth + 1);
        }
    }
    return;

    /// Is it an "mo" with one of the characters U+2061 - U+2064 in a place where MathCAT adds them?
    /// Anywhere else (e.g., in an "mfrac"), the marks are not MathCAT's and can cause a crash.
    fn could_be_added_operator(element: Element) -> bool {
        use crate::canonicalize::name;
        if as_str!(name(element)) != "mo" ||
           !element.parent().and_then(|parent| parent.element()).is_some_and(|parent| matches!(as_str!(name(parent)), "mrow" | "math")) {
            return false;
        }
        // 'as_text' can't be used because the input might have elements inside of the "mo"
        let children = element.children();
        return children.len() == 1 &&
               children[0].text().is_some_and(|text| matches!(as_str!(text.text()).trim(), "\u{2061}" | "\u{2062}" | "\u{2063}" | "\u{2064}"));
    }

    /// Without `data-changed='added'`, an operator that MathCAT added would look like it is the author's, and those are
    /// spoken differently (e.g., the U+2061 in "f(x)" is "of" in LiteralSpeak only if it is the author's).
    /// `data-function-guess` says that "times" might be "of".
    fn is_kept_on_invisible_operator(attr_name: &str, value: &str) -> bool {
        use crate::canonicalize::{ADDED_ATTR_VALUE, CHANGED_ATTR};
        return (attr_name == CHANGED_ATTR && value == ADDED_ATTR_VALUE) ||
               (attr_name == "data-function-guess" && value == "true");
    }
}

// wrap up some common functionality between the call from 'main' and AT
fn cleanup_mathml(mathml: Element) -> Result<Element> {
    assure_depth(mathml, MAX_DEPTH)?;       // must be first: what follows is recursive
    strip_mathcat_attributes(mathml, 0);
    trim_doc(&mathml.document());
    let mathml = crate::canonicalize::canonicalize(mathml)?;
    let mathml = add_ids(mathml);
    return Ok(mathml);
}

thread_local! {
    /// The current node being navigated (also spoken and brailled) is stored in `MATHML_INSTANCE`.
    pub static MATHML_INSTANCE: RefCell<Package> = init_mathml_instance();
}

fn init_mathml_instance() -> RefCell<Package> {
    let package = parser::parse("<math></math>")
        .expect("Internal error in 'init_mathml_instance;: didn't parse initializer string");
    return RefCell::new(package);
}

/// Set the Rules directory
/// IMPORTANT: this should be the very first call to MathCAT. If 'dir' is an empty string, the environment var 'MathCATRulesDir' is tried.
pub fn set_rules_dir(dir: impl AsRef<str>) -> Result<()> {
    enable_logs();
    let dir = dir.as_ref().to_string();
    return catch_panics(|| {
        use std::path::PathBuf;
        let dir_os = if dir.is_empty() {
            std::env::var_os("MathCATRulesDir").unwrap_or_default()
        } else {
            std::ffi::OsString::from(&dir)
        };
        let pref_manager = crate::prefs::PreferenceManager::get();
        pref_manager.borrow_mut().initialize(PathBuf::from(dir_os))
    });
}

/// Returns the version number (from Cargo.toml) of the build
pub fn get_version() -> String {
    enable_logs();
    const VERSION: &str = env!("CARGO_PKG_VERSION");
    return VERSION.to_string();
}

/// This will override any previous MathML that was set.
/// If there is an error, no MathML is set (the previous MathML is not kept).
/// This returns canonical MathML with 'id's set on any node that doesn't have an id.
/// The ids can be used for sync highlighting if the `Bookmark` API preference is true.
pub fn set_mathml(mathml_str: impl AsRef<str>) -> Result<String> {
    enable_logs();
    // if these are present when resent to MathJaX, MathJaX crashes (https://github.com/mathjax/MathJax/issues/2822)
    static MATHJAX_V2: Lazy<Regex> = lazy_regex!(r#"class *= *['"]MJX-.*?['"]"#);
    static MATHJAX_V3: Lazy<Regex> = lazy_regex!(r#"class *= *['"]data-mjx-.*?['"]"#);

    // These have some length limits to avoid DOS attacks via long strings
    static MATHML_PREFIX_DECL: Lazy<Regex> = lazy_regex!(
        r#"\s+xmlns:[[:alpha:]][[:alnum:]]{0,31}\s*=\s*(?:"http://www\.w3\.org/1998/Math/MathML"|'http://www\.w3\.org/1998/Math/MathML')"#);
    static PREFIX: Lazy<Regex> = lazy_regex!(r#"(</?)[[:alpha:]][[:alnum:]]{0,31}:"#);
    // The longest name in src/entities.in is "CounterClockwiseContourIntegral" (31 letters),
    // so 32 is used as the upper bound to keep names of any length resolvable.
    static HTML_ENTITIES: Lazy<Regex> = lazy_regex!(r#"&([a-zA-Z]{2,32});"#);
    // XML doesn't allow a null character, but the parser accepts a reference to it
    static NULL_CHARACTER: Lazy<Regex> = lazy_regex!(r#"\x00|&#x?0+;"#);
    return catch_panics(|| {
        NAVIGATION_STATE.with(|nav_stack| {
            nav_stack.borrow_mut().reset_for_new_expression();
        });

        // Clear the old MathML first so that after any error, API calls do not return the previous user's data (security issue)
        MATHML_INSTANCE.with(|old_package| old_package.replace(parser::parse("<math></math>").unwrap()));

        // We need the main definitions files to be read in so canonicalize can work.
        // This call reads all of them for the current preferences, but that's ok since they will likely be used
        crate::speech::SPEECH_RULES.with(|rules| rules.borrow_mut().read_files())?;

        let mathml_str = mathml_str.as_ref();
        // Safety guard: Reject strings > 1MB to prevent DoS/Stack issues
        if mathml_str.len() > 1024 * 1024 {
            bail!("MathML string of size {} bytes exceeds length limit of 1MB", mathml_str.len());
        }
        MATHML_SIZE.with(|size| size.set(mathml_str.bytes().filter(|b| !b.is_ascii_whitespace()).count()));

        return MATHML_INSTANCE.with(|old_package| {
            static HTML_ENTITIES_MAPPING: phf::Map<&str, &str> = include!("entities.in");

            let mut error_message = "".to_string(); // can't return a result inside the replace_all, so we do this hack of setting the message and then returning the error
                                                                     
            // FIX: need to deal with character data and convert to something the parser knows
            let mathml_str = HTML_ENTITIES.replace_all(mathml_str, |cap: &Captures| match HTML_ENTITIES_MAPPING.get(&cap[1]) {
                    None => {
                        error_message = format!("No entity named '{}'", &cap[0]);
                        cap[0].to_string()
                    }
                    Some(&ch) => ch.to_string(),
                });

            if !error_message.is_empty() {
                bail!(error_message);
            }
            if NULL_CHARACTER.is_match(&mathml_str) {
                bail!("Invalid MathML input: it contains a null character (e.g., '&#0;')");
            }
            let mathml_str = MATHJAX_V2.replace_all(&mathml_str, "");
            let mathml_str = MATHJAX_V3.replace_all(&mathml_str, "");

            // the speech rules use the xpath "name" function and that includes the prefix
            // getting rid of the prefix properly probably involves a recursive replacement in the tree
            // if the prefix is used, it is almost certainly something like "m" or "mml", so this cheat will work.
            // The declaration of the prefix is removed also: otherwise, "name" adds the prefix back.
            // The elements don't need a namespace. Other declarations (e.g., for "xlink") are kept because attributes might use them.
            let mathml_str = MATHML_PREFIX_DECL.replace_all(&mathml_str, "");
            let mathml_str = PREFIX.replace_all(&mathml_str, "$1");

            let new_package = parser::parse(&mathml_str);
            if let Err(e) = new_package {
                bail!("Invalid MathML input:\n{}\nError is: {}", mathml_str, e);
            }

            let new_package = new_package.unwrap();
            let mathml = get_element(&new_package);
            let mathml = cleanup_mathml(mathml)?;
            let mathml_string = mml_to_string(mathml);
            old_package.replace(new_package);

            return Ok(mathml_string);
        });
    });
}

/// Get the spoken text of the MathML that was set.
/// The speech takes into account any AT or user preferences.
pub fn get_spoken_text() -> Result<String> {
    return with_mathml(|mathml| {
        let new_package = Package::new();
        let intent = crate::speech::intent_from_mathml(mathml, new_package.as_document())?;
        debug!("Intent tree:\n{}", mml_to_string(intent));
        let speech = crate::speech::speak_mathml(intent, "", 0)?;
        return Ok(speech);
    });
}

/// Get the spoken text for an overview of the MathML that was set.
/// The speech takes into account any AT or user preferences.
/// Note: this implementation for is currently minimal and should not be used.
pub fn get_overview_text() -> Result<String> {
    return with_mathml(|mathml| {
        let speech = crate::speech::overview_mathml(mathml, "", 0)?;
        return Ok(speech);
    });
}

/// Get the value of the named preference.
/// None is returned if `name` is not a known preference.
pub fn get_preference(name: impl AsRef<str>) -> Result<String> {
    enable_logs();
    let name = name.as_ref().to_string();
    return catch_panics(|| {
        use crate::prefs::NO_PREFERENCE;
        crate::speech::SPEECH_RULES.with(|rules| {
            let rules = rules.borrow();
            let pref_manager = rules.pref_manager.borrow();
            let value = pref_manager.pref_to_string(&name);
            if value == NO_PREFERENCE {
                bail!("No preference named '{}'", name);
            } else {
                return Ok(value);
            }
        })
    });
}

/// Set a MathCAT preference. The preference name should be a known preference name.
/// The value should either be a string or a number (depending upon the preference being set)
/// The list of known user preferences is in the MathCAT user documentation.
/// Here are common preferences set by programs (not settable by the user):
/// * TTS -- SSML, SAPI5, None
///   Use SSML with any speech engine that accepts it: the IPA for a pronunciation is only in the SSML output.
///   Windows SAPI5 voices also accept SSML if the program puts the speech inside of a `<speak>` element.
/// * Pitch -- percentage change from the voice's pitch (default 0: no change)
/// * Rate -- words per minute (should match current speech rate).
///   There is a separate "MathRate" that is user settable that causes a relative percentage change from this rate.
/// * Volume -- default 100
/// * Voice -- set a voice to use (not implemented)
/// * Gender -- set pick any voice of the given gender (not implemented)
/// * Bookmark -- set to `true` if a `mark`/`bookmark` should be part of the returned speech (used for sync highlighting)
///
/// Important: both the preference name and value are case-sensitive
///
/// This function can be called multiple times to set different values.
/// The values are persistent and extend beyond calls to [`set_mathml`].
/// A value can be overwritten by calling this function again with a different value.
///
/// Be careful setting preferences -- these potentially override user settings, so only preferences that really need setting should be set.
pub fn set_preference(name: impl AsRef<str>, value: impl AsRef<str>) -> Result<()> {
    enable_logs();
    let name = name.as_ref().to_string();
    let value = value.as_ref().to_string();
    return catch_panics(|| set_preference_impl(&name, &value));
}

fn set_preference_impl(name: &str, value: &str) -> Result<()> {
    let mut value = value.to_string();
    if name == "Language" || name == "LanguageAuto" {
        // check the format
        if value != "Auto" {
            // could get es, es-419, or en-us-nyc ...  we only care about the first two parts so we clean it up a little
            let mut lang_country_split = value.split('-');
            let language = lang_country_split.next().unwrap_or("");
            let country = lang_country_split.next().unwrap_or("");
            if language.len() != 2 {
                bail!(
                    "Improper format for 'Language' preference '{}'. Should be of form 'en' or 'en-gb'",
                    value
                );
            }
            let mut new_lang_country = language.to_string(); // need a temp value because 'country' is borrowed from 'value' above
            if !country.is_empty() {
                new_lang_country.push('-');
                new_lang_country.push_str(country);
            }
            value = new_lang_country;
        }
        if name == "LanguageAuto" && value == "Auto" {
            bail!("'LanguageAuto' can not have the value 'Auto'");
        }
    }

    // Do not hold a SpeechRules borrow while updating preferences: invalidation clears rule caches.
    let pref_manager = crate::prefs::PreferenceManager::get();
    let mut pref_manager = pref_manager.borrow_mut();
    if name == "LanguageAuto" {
        let language_pref = pref_manager.pref_to_string("Language");
        if language_pref != "Auto" {
            bail!(
                "'LanguageAuto' can only be used when 'Language' has the value 'Auto'; Language={}",
                language_pref
            );
        }
    }
    let lower_case_value = value.to_lowercase();
    if name != "BrailleCode" && (lower_case_value == "true" || lower_case_value == "false") {
        pref_manager.set_api_boolean_pref(name, value.to_lowercase() == "true");
    } else {
        match name {
            "Pitch" | "Rate" | "Volume" | "CapitalLetters_Pitch" | "MathRate" | "PauseFactor" => {
                pref_manager.set_api_float_pref(name, to_float(name, &value)?)
            }
            _ => {
                pref_manager.set_string_pref(name, &value)?;
            }
        }
    };

    return Ok(());
}

fn to_float(name: &str, value: &str) -> Result<f64> {
    return match value.parse::<f64>() {
        Ok(val) => Ok(val),
        Err(_) => bail!("SetPreference: preference'{}'s value '{}' must be a float", name, value),
    };
}

/// Get the braille associated with the MathML that was set by [`set_mathml`].
/// The braille returned depends upon the preference for the `code` preference (default `Nemeth`).
/// If 'nav_node_id' is given, it is highlighted based on the value of `BrailleNavHighlight` (default: `EndPoints`)
pub fn get_braille(nav_node_id: impl AsRef<str>) -> Result<String> {
    return with_mathml(|mathml| {
        // (a node that intent made has the id of the MathML element it came from, so that element is highlighted)
        let braille = crate::braille::braille_mathml(mathml, nav_node_id.as_ref())?.0;
        return Ok(braille);
    });
}

/// Get the braille associated with the current navigation focus of the MathML that was set by [`set_mathml`].
/// The braille returned depends upon the preference for the `code` preference (default `Nemeth`).
/// The returned braille is brailled as if the current navigation focus is the entire expression to be brailled.
pub fn get_navigation_braille() -> Result<String> {
    return with_mathml(|mathml| {
        let new_package = Package::new(); // used if we need to create a new tree
        let new_doc = new_package.as_document();
        let nav_mathml = NAVIGATION_STATE.with(|nav_stack| {
            // a node that intent made is not in the MathML: braille the MathML element it came from
            return match nav_stack.borrow_mut().get_navigation_mathml_or_source(mathml) {
                Err(e) => Err(e),
                Ok((found, offset)) => {
                    // get the MathML node and wrap it inside of a <math> element
                    // if the offset is given, we need to get the character it references
                    if offset == 0 || !is_leaf(found) {
                        if name(found) == "math" {
                            Ok(found)
                        } else {
                            let new_mathml = create_mathml_element(&new_doc, "math");
                            new_mathml.append_child(copy_mathml(found, new_doc));
                            new_doc.root().append_child(new_mathml);
                            Ok(new_mathml)
                        }
                    } else if let Some(ch) = as_text(found).chars().nth(offset) {
                        let internal_mathml = create_mathml_element(&new_doc, as_str!(name(found)));
                        internal_mathml.set_text(&ch.to_string());
                        let new_mathml = create_mathml_element(&new_doc, "math");
                        new_mathml.append_child(internal_mathml);
                        new_doc.root().append_child(new_mathml);
                        Ok(new_mathml)
                    } else {
                        bail!(
                            "Internal error: offset '{}' on leaf element '{}' doesn't exist",
                            offset,
                            mml_to_string(found)
                        );
                    }
                }
            };
        })?;

        let braille = crate::braille::braille_mathml(nav_mathml, "")?.0;
        return Ok(braille);
    });
}

/// Given a key code along with the modifier keys, the current node is moved accordingly (or value reported in some cases).
/// `key` is the [keycode](https://developer.mozilla.org/en-US/docs/Web/API/KeyboardEvent/keyCode#constants_for_keycode_value) for the key (in JavaScript, `ev.key_code`)
/// The spoken text for the new current node is returned.
pub fn do_navigate_keypress(
    key: usize,
    shift_key: bool,
    control_key: bool,
    alt_key: bool,
    meta_key: bool,
) -> Result<String> {
    return with_mathml(|mathml| {
        return do_mathml_navigate_key_press(mathml, key, shift_key, control_key, alt_key, meta_key);
    });
}

/// Given a navigation command, the current node is moved accordingly.
/// This is a higher level interface than `do_navigate_keypress` for applications that want to interpret the keys themselves.
/// The valid commands are:
/// * Standard move commands:
///   `MovePrevious`, `MoveNext`, `MoveStart`, `MoveEnd`, `MoveLineStart`, `MoveLineEnd`
/// * Movement in a table or elementary math:
///   `MoveCellPrevious`, `MoveCellNext`, `MoveCellUp`, `MoveCellDown`, `MoveColumnStart`, `MoveColumnEnd`
/// * Moving into children or out to parents:
///   `ZoomIn`, `ZoomOut`, `ZoomOutAll`, `ZoomInAll`
/// * Undo the last movement command:
///   `MoveLastLocation`
/// * Read commands (standard speech):
///   `ReadPrevious`, `ReadNext`, `ReadCurrent`, `ReadCellCurrent`, `ReadStart`, `ReadEnd`, `ReadLineStart`, `ReadLineEnd`
/// * Describe commands (overview):
///   `DescribePrevious`, `DescribeNext`, `DescribeCurrent`
/// * Location information:
///   `WhereAmI`, `WhereAmIAll`
/// * Change navigation modes (circle up/down):
///   `ToggleZoomLockUp`, `ToggleZoomLockDown`
/// * Speak the current navigation mode
///   `ToggleSpeakMode`
///
/// There are 10 place markers that can be set/read/described or moved to.
/// * Setting:
///   `SetPlacemarker0`, `SetPlacemarker1`, `SetPlacemarker2`, `SetPlacemarker3`, `SetPlacemarker4`, `SetPlacemarker5`, `SetPlacemarker6`, `SetPlacemarker7`, `SetPlacemarker8`, `SetPlacemarker9`
/// * Reading:
///   `Read0`, `Read1`, `Read2`, `Read3`, `Read4`, `Read5`, `Read6`, `Read7`, `Read8`, `Read9`
/// * Describing:
///   `Describe0`, `Describe1`, `Describe2`, `Describe3`, `Describe4`, `Describe5`, `Describe6`, `Describe7`, `Describe8`, `Describe9`
/// * Moving:
///   `MoveTo0`, `MoveTo1`, `MoveTo2`, `MoveTo3`, `MoveTo4`, `MoveTo5`, `MoveTo6`, `MoveTo7`, `MoveTo8`, `MoveTo9`
///
/// When done with Navigation, call with `Exit`
pub fn do_navigate_command(command: impl AsRef<str>) -> Result<String> {
    return with_mathml(|mathml| {
        let Some(cmd) = NAV_COMMANDS.get_key(command.as_ref()) else {   // gets a &'static version of the command.
            bail!("Unknown command in call to DoNavigateCommand()");
        };
        return do_navigate_command_string(mathml, cmd);
    });
}

/// Preferences shared by navigation unit and integration tests.
///
/// Sets `PauseFactor` to 100 so local user prefs (e.g. AppData) cannot change
/// TTS:None pause punctuation (`,` vs `;`) in goldens.
/// `auto_zoom_out` is true for most `src/navigate.rs` tests and false for
/// `tests/Languages/*/navigate.rs`.
pub fn set_navigation_test_preferences(
    language: impl AsRef<str>,
    nav_mode: impl AsRef<str>,
    auto_zoom_out: bool,
) -> Result<()> {
    set_preference("NavMode", nav_mode)?;
    set_preference("NavVerbosity", "Verbose")?;
    set_preference("AutoZoomOut", if auto_zoom_out { "True" } else { "False" })?;
    set_preference("Language", language)?;
    set_preference("SpeechStyle", "SimpleSpeak")?;
    set_preference("Verbosity", "Medium")?;
    set_preference("PauseFactor", "100")?;
    set_preference("Overview", "False")?;
    return Ok(());
}

/// Given an 'id' and an offset, set the navigation node to that id.
/// The offset is usually 0. For a leaf, it can be the character in the leaf (starting at 1).
/// For a node that intent made, it is the offset that [`get_navigation_mathml_id`] returned for that node
/// (the node has the id of the MathML element it came from, and the offset tells it apart from that element).
/// An error is returned if the 'id' doesn't exist
pub fn set_navigation_node(id: impl AsRef<str>, offset: usize) -> Result<()> {
    return with_mathml(|mathml| {
        return set_navigation_node_from_id(mathml, id.as_ref(), offset);
    });
}

/// Return the MathML associated with the current (navigation) node and the offset (see [`get_navigation_mathml_id`]).
/// If the node is one that intent added (e.g., the left side of an equation in a system of equations), it isn't in the MathML:
/// the intent node is returned. It has the id of the MathML element it came from and a `data-id-offset` attribute.
/// Its descendants have the ids of MathML elements (e.g., so they can be highlighted). An id is used only once in it:
/// a descendant that intent also made, from the same element, has no id.
pub fn get_navigation_mathml() -> Result<(String, usize)> {
    return with_mathml(|mathml| {
        return NAVIGATION_STATE.with(|nav_stack| {
            let nav_stack = nav_stack.borrow();
            return match nav_stack.get_navigation_mathml(mathml) {
                Ok((found, offset)) => Ok((mml_to_string(found), offset)),
                Err(e) => match nav_stack.get_navigation_intent_mathml(mathml) {
                    Ok(Some(intent_and_offset)) => Ok(intent_and_offset),
                    _ => Err(e),
                },
            };
        });
    });
}

/// Return the `id` and `offset` associated with the current (navigation) node.
/// The offset is usually 0. For a leaf, it can be the character in the leaf (starting at 1).
/// A node that intent made (one that is not in the MathML, e.g., `v₀` in `v₀²`) has the `id` of the MathML element it came
/// from, and the offset (1, 2, ...) tells it apart from that element.
pub fn get_navigation_mathml_id() -> Result<(String, usize)> {
    return with_mathml(|mathml| {
        check_mathml_was_set(mathml)?;
        return Ok(NAVIGATION_STATE.with(|nav_stack| {
            return nav_stack.borrow().get_navigation_mathml_id(mathml);
        }));
    });
}

/// Return the ids of the MathML elements to highlight for the current (navigation) node, and the character to highlight.
/// The character (starting at 1) is only given when there is one id and it is a leaf: 0 means all of the elements.
/// The navigation node is usually a MathML element, and then its id is returned.
/// A node that intent made (e.g., `v₀` in `v₀²`) is not displayed: the MathML elements in it are returned (`v` and `0`),
/// in document order. If there are none (e.g., a literal in an intent), the id of the element it came from is returned.
/// Unless intent made the navigation node, this is the same as [`get_navigation_mathml_id`] with the id in a list
/// (always when its offset is 0; for a non-zero offset, the node is a character in a leaf or a node that intent made).
pub fn get_navigation_highlight_ids() -> Result<(Vec<String>, usize)> {
    return with_mathml(|mathml| {
        return NAVIGATION_STATE.with(|nav_stack| {
            return nav_stack.borrow().get_navigation_highlight_ids(mathml);
        });
    });
}

/// Return the start and end braille character positions associated with the current (navigation) node.
pub fn get_braille_position() -> Result<(usize, usize)> {
    return with_mathml(|mathml| {
        let nav_node = get_navigation_mathml_id()?;
        let (_, start, end) = crate::braille::braille_mathml(mathml, &nav_node.0)?;
        return Ok((start, end));
    });
}

/// Given a 0-based braille position, return the smallest MathML node enclosing it.
/// This node might be a leaf with an offset.
pub fn get_navigation_node_from_braille_position(position: usize) -> Result<(String, usize)> {
    return with_mathml(|mathml| {
        check_mathml_was_set(mathml)?;
        return crate::braille::get_navigation_node_from_braille_position(mathml, position);
    });
}

/// Returns an error if no MathML was set: [`set_mathml`] wasn't called or it failed.
/// [`set_mathml`] gives the `math` element an id, but the MathML before (or after a failure) is `<math></math>`.
fn check_mathml_was_set(mathml: Element) -> Result<()> {
    if mathml.attribute_value("id").is_none() {
        bail!("No MathML has been set: call SetMathML() first (or it failed)");
    }
    return Ok(());
}

/// Calls `f` with the MathML that was set by [`set_mathml`].
/// Any panic inside `f` is caught and turned into an error (see [`report_any_panic`]).
fn with_mathml<T>(f: impl FnOnce(Element) -> Result<T>) -> Result<T> {
    enable_logs();
    return catch_panics(|| {
        MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            return f(mathml);
        })
    });
}

pub fn get_supported_braille_codes() -> Result<Vec<String>> {
    enable_logs();
    return catch_panics(|| {
        let braille_dir = get_rules_subdir("Braille")?;
        let mut braille_code_paths = Vec::new();

        find_all_dirs_shim(&braille_dir, &mut braille_code_paths);
        let mut braille_code_paths = braille_code_paths.iter()
                        .map(|path| path.strip_prefix(&braille_dir).unwrap().to_string_lossy().to_string())
                        .filter(|string_path| !string_path.is_empty() )
                        .collect::<Vec<String>>();
        braille_code_paths.sort();

        Ok(braille_code_paths)
    });
 }

/// Returns a Vec of all supported languages ("en", "es", ...)
pub fn get_supported_languages() -> Result<Vec<String>> {
    enable_logs();
    return catch_panics(|| {
        let lang_dir = get_rules_subdir("Languages")?;
        let mut lang_paths = Vec::new();

        find_all_dirs_shim(&lang_dir, &mut lang_paths);
        let mut language_paths = lang_paths.iter()
                        .map(|path| path.strip_prefix(&lang_dir).unwrap()
                                                  .to_string_lossy()
                                                  // include-zip stores paths with '/'; native trees use MAIN_SEPARATOR.
                                                  .replace(['/', '\\'], "-")
                                                  .to_string())
                        .filter(|string_path| !string_path.is_empty() )
                        .collect::<Vec<String>>();

        // make sure the 'zz' test dir isn't included (build.rs removes it, but for debugging is there)
        language_paths.retain(|s| !s.starts_with("zz"));
        language_paths.sort();
        Ok(language_paths)
    });
 }

 pub fn get_supported_speech_styles(lang: impl AsRef<str>) -> Result<Vec<String>> {
    enable_logs();
    let lang = lang.as_ref().to_string();
    return catch_panics(|| {
        let lang_dir = get_rules_subdir("Languages")?.join(&lang);
        let mut speech_styles = find_files_in_dir_that_ends_with_shim(&lang_dir, "_Rules.yaml");
        for file_name in &mut speech_styles {
            file_name.truncate(file_name.len() - "_Rules.yaml".len())
        }
        speech_styles.sort();
        speech_styles.dedup(); // remove duplicates -- shouldn't be any, but just in case
        Ok(speech_styles)
    });
 }

/// Returns the directory `name` (e.g., "Languages") in the Rules directory.
/// An error is returned if it doesn't exist (e.g., [`set_rules_dir`] wasn't called or it failed).
fn get_rules_subdir(name: &str) -> Result<std::path::PathBuf> {
    let rules_dir = crate::prefs::PreferenceManager::get().borrow().get_rules_dir();
    let dir = rules_dir.join(name);
    if !is_dir_shim(&dir) {
        bail!("Unable to find the '{}' directory in the Rules directory '{}' (did SetRulesDir() fail?)",
              name, rules_dir.display());
    }
    return Ok(dir);
}

// utility functions

/// Copy (recursively) the (MathML) element into `dest` and return the new one.
/// The Element type does not copy and modifying the structure of an element's child will modify the element, so we need a copy.
/// Nodes are document-local (arena indexes with `no-unsafe`), so the copy must be created in `dest`.
pub fn copy_mathml<'d>(mathml: Element<'_>, dest: Document<'d>) -> Element<'d> {
    return copy_mathml_recursive(mathml, dest, 0);
}

fn copy_mathml_recursive<'d>(mathml: Element<'_>, dest: Document<'d>, depth: usize) -> Element<'d> {
    // Safety: Prevent stack overflow on deeply nested MathML
    if depth > MAX_DEPTH {
        // Return the element as a leaf if it's too deep to prevent crash
        return create_mathml_element(&dest, as_str!(name(mathml)));
    }

    // If it represents MathML, the 'Element' can only have Text and Element children along with attributes
    let children = mathml.children();
    let new_mathml = create_mathml_element(&dest, as_str!(name(mathml)));
    mathml.attributes().iter().for_each(|attr| {
        new_mathml.set_attribute_value(as_qname!(attr.name()), as_str!(attr.value()));
    });

    // can't use is_leaf/as_text because this is also used with the intent tree
    if children.len() == 1 &&
       let Some(text) = children[0].text() {
        new_mathml.set_text(as_str!(text.text()));
        return new_mathml;
        }

    let mut new_children = Vec::with_capacity(children.len());
    for child in children {
        let child = as_element(child);
        let new_child = copy_mathml_recursive(child, dest, depth + 1);
        new_children.push(new_child);
    }
    new_mathml.append_children(new_children);
    return new_mathml;
}

pub fn errors_to_string(e: &Error) -> String {
    enable_logs();
    let mut result = format!("{e}\n");
    for cause in e.chain().skip(1) { // skips original error
        result += &format!("caused by: {cause}\n");
    }
    result
}

fn add_ids(mathml: Element) -> Element {
    use std::time::SystemTime;
    let time = if cfg!(target_family = "wasm") {
        fastrand::usize(..)
    } else {
        SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap()
            .as_millis() as usize
    };
    let mut time_part = radix_fmt::radix(time, 36).to_string();
    if time_part.len() < 3 {
        time_part.push_str("a2c");      // needs to be at least three chars
    }
    let mut random_part = radix_fmt::radix(fastrand::u32(..), 36).to_string();
    if random_part.len() < 4 {
        random_part.push_str("a1b2");      // needs to be at least four chars
    }
    let prefix = "M".to_string() + &time_part[time_part.len() - 3..] + &random_part[random_part.len() - 4..] + "-"; // begin with letter
    add_ids_to_all(mathml, &prefix, 0, 0);
    return mathml;

    fn add_ids_to_all(mathml: Element, id_prefix: &str, count: usize, depth: usize) -> usize {
        // Safety: Prevent stack overflow on deeply nested MathML
        if depth > MAX_DEPTH {
            // Return the element as a leaf if it's too deep to prevent crash
            return count;
        }

        let mut count = count;
        if mathml.attribute("id").is_none() {
            mathml.set_attribute_value("id", (id_prefix.to_string() + &count.to_string()).as_str());
            mathml.set_attribute_value("data-id-added", "true");
            count += 1;
        };

        if crate::xpath_functions::is_leaf(mathml) {
            return count;
        }

        for child in mathml.children() {
            let child = as_element(child);
            count = add_ids_to_all(child, id_prefix, count, depth + 1);
        }
        return count;
    }
}

pub fn get_element(package: &Package) -> Element<'_> {
    enable_logs();
    let doc = package.as_document();
    let mut result = None;
    for root_child in doc.root().children() {
        if let ChildOfRoot::Element(e) = root_child {
            assert!(result.is_none());
            result = Some(e);
        }
    }
    return result.unwrap();
}

/// Get the intent after setting the MathML
/// Used in testing
#[allow(dead_code)]
pub fn get_intent<'a>(mathml: Element<'a>, doc: Document<'a>) -> Result<Element<'a>> {
    crate::speech::SPEECH_RULES.with(|rules|  rules.borrow_mut().read_files().unwrap());
    let mathml = cleanup_mathml(mathml)?;
    return crate::speech::intent_from_mathml(mathml, doc);
}

/// Trim the root element (see [`trim_element`]) and remove the comments and processing instructions that are before or after it.
/// They are siblings of the root element, and canonicalization assumes that siblings are elements.
fn trim_doc(doc: &Document) {
    for root_child in doc.root().children() {
        if let ChildOfRoot::Element(e) = root_child {
            trim_element(e, false);
        } else {
            doc.root().remove_child(root_child); // comment or processing instruction
        }
    }
}

/// Not really meant to be public -- used by tests in some packages
pub fn trim_element(e: Element, allow_structure_in_leaves: bool) {
    trim_element_recursive(e, allow_structure_in_leaves, 0);
}

fn trim_element_recursive(e: Element, allow_structure_in_leaves: bool, depth: usize) {
    // Safety: Prevent stack overflow on deeply nested MathML
    if depth > MAX_DEPTH {
        return;
    }

    // "<mtext>this is text</mtext" results in 3 text children
    // these are combined into one child as it makes code downstream simpler

    // space, tab, newline, carriage return all get collapsed to a single space
    const WHITESPACE: &[char] = &[' ', '\u{0009}', '\u{000A}','\u{000C}', '\u{000D}'];
    static WHITESPACE_MATCH: Lazy<Regex> = lazy_regex!(r#"[ \u{0009}\u{000A}\u{00C}\u{000D}]+"#);

    if is_leaf(e) && (!allow_structure_in_leaves || IsNode::is_mathml(e)) {
        // Assume it is HTML inside of the leaf -- turn the HTML into a string
        make_leaf_element(e);
        return;
    }

    let mut single_text = "".to_string();
    for child in e.children() {
        match child {
            ChildOfElement::Element(c) => {
                trim_element_recursive(c, allow_structure_in_leaves, depth + 1);
            }
            ChildOfElement::Text(t) => {
                single_text += as_str!(t.text());
                e.remove_child(child);
            }
            _ => {
                e.remove_child(child);
            }
        }
    }

    // CSS considers only space, tab, linefeed, and carriage return as collapsable whitespace
    if !(is_leaf(e) || name(e) == "intent-literal" || single_text.is_empty()) {
        // intent-literal comes from testing intent
        // FIX: we have a problem -- what should happen???
        // FIX: For now, just keep the children and ignore the text and log an error -- shouldn't panic/crash
        if !single_text.trim_matches(WHITESPACE).is_empty() {
            error!(
                "trim_element: both element and textual children which shouldn't happen -- ignoring text '{single_text}'"
            );
        }
        return;
    }
    if e.children().is_empty() && !single_text.is_empty() {
        // debug!("Combining text in {}: '{}' -> '{}'", e.name().local_part(), single_text, trimmed_text);
        e.set_text(&WHITESPACE_MATCH.replace_all(&single_text, " "));
    }

    fn make_leaf_element(mathml_leaf: Element) {
        // MathML leaves like <mn> really shouldn't have non-textual content, but you could have embedded HTML
        // Here, we convert them to leaves by grabbing up all the text and making that the content
        // Potentially, we leave them and let (default) rules do something, but it makes other parts of the code
        //   messier because checking the text of a leaf becomes Option<&str> rather than just &str
        let children = mathml_leaf.children();
        if children.is_empty() {
            return;
        }

        if rewrite_and_flatten_embedded_mathml(mathml_leaf) {
            return;
        }

        // gather up the text
        let mut text = "".to_string();
        for child in children {
            let child_text = match child {
                ChildOfElement::Element(child) => {
                    if name(child) == "mglyph" {
                        child.attribute_value("alt").as_deref().unwrap_or("").to_string()
                    } else {
                        gather_text(child)
                    }
                }
                ChildOfElement::Text(t) => {
                    // debug!("ChildOfElement::Text: '{}'", t.text());
                    t.text().to_string()
                }
                _ => "".to_string(),
            };
            if !child_text.is_empty() {
                text += &child_text;
            }
        }

        // get rid of the old children and replace with the text we just built
        mathml_leaf.clear_children();
        mathml_leaf.set_text(WHITESPACE_MATCH.replace_all(&text, " ").trim_matches(WHITESPACE));
        // debug!("make_leaf_element: text is '{}'", crate::canonicalize::as_text(mathml_leaf));

        /// gather up all the contents of the element and return them with a leading space
        fn gather_text(html: Element) -> String {
            let mut text = "".to_string(); // since we are throwing out the element tag, add a space between the contents
            for child in html.children() {
                match child {
                    ChildOfElement::Element(child) => {
                        text += &gather_text(child);
                    }
                    ChildOfElement::Text(t) => text += as_str!(t.text()),
                    _ => (),
                }
            }
            // debug!("gather_text: '{}'", text);
            return text;
        }
    }

    /// A leaf whose element children are all MathML (other than 'mglyph' and 'malignmark', which can be in a leaf)
    ///   becomes an mrow: runs of text become leaves with the leaf's name, a 'math' child is replaced by its children,
    ///   and other elements are kept. Returns false (and changes nothing) for any other leaf.
    /// Examples: <mtext>if <math>...</math> is real</mtext> (issue #382) and KaTeX's "\overset{a}{x}",
    ///   <mi><mover><mo><mi>x</mi></mo><mi>a</mi></mover></mi> (invalid MathML, but the structure is what is meant).
    fn rewrite_and_flatten_embedded_mathml(mathml_leaf: Element) -> bool {
        // first see if it can or needs to be rewritten
        // this is likely rare, so we do a check and if true, to a second pass building the result
        let mut needs_rewrite = false;
        for child in mathml_leaf.children() {
            if let Some(element) = child.element() {
                if !IsNode::is_mathml(element) || matches!(as_str!(name(element)), "mglyph" | "malignmark") {
                    return false; // something other than MathML (e.g., HTML) as a child -- can't rewrite
                }
                needs_rewrite = true;
            }
        };

        if !needs_rewrite {
            return false;
        }

        // now do the rewrite, flatting out the mathml and returning an mrow with the children
        let leaf_name = name(mathml_leaf);
        let doc = mathml_leaf.document();
        let mut new_children = Vec::new();
        let mut text_leaves = Vec::new();   // the leaves made from text
        let mut is_last_mtext = false;
        for child in mathml_leaf.children() {
            if let Some(element) = child.element() {
                trim_element(element, true);
                if name(element) == "math" {
                    new_children.append(&mut element.children());   // don't want 'math' wrapper
                } else {
                    new_children.push(child);
                }
                is_last_mtext = false;
            } else if let Some(text) = child.text() {
                // combine adjacent text nodes into single nodes
                if is_last_mtext {
                    let last_child = new_children.last_mut().unwrap().element().unwrap();
                    let new_text = as_str!(as_text(last_child)).to_string() + as_str!(text.text());
                    last_child.set_text(&new_text);
                } else {
                    let new_leaf_node = create_mathml_element(&doc, as_str!(leaf_name));
                    new_leaf_node.set_text(as_str!(text.text()));
                    new_children.push(ChildOfElement::Element(new_leaf_node));
                    text_leaves.push(new_leaf_node);
                    is_last_mtext = true;
                }
            }
        };

        // clean up whitespace in text nodes
        for child in &mut new_children {    
            if let Some(element) = child.element() && is_leaf(element) {
                let text = as_str!(as_text(element));
                let cleaned_text = WHITESPACE_MATCH.replace_all(text, " ").trim_matches(WHITESPACE).to_string();
                element.set_text(&cleaned_text);
            }
        }
        // text that was only whitespace (e.g., the indentation around an element) isn't kept
        new_children.retain(|child| !child.element().is_some_and(|element|
                                text_leaves.contains(&element) && as_text(element).is_empty()));

        crate::canonicalize::set_mathml_name(mathml_leaf, "mrow");
        mathml_leaf.clear_children();
        mathml_leaf.append_children(new_children);

        // debug!("rewrite_and_flatten_embedded_mathml: flattened\n'{}'", mml_to_string(mathml_leaf));
        return true;
    }
}

// used for testing trim
/// returns Ok() if two Documents are equal or some info where they differ in the Err
#[allow(dead_code)]
fn is_same_doc(doc1: &Document, doc2: &Document) -> Result<()> {
    // assume 'e' doesn't have element children until proven otherwise
    // this means we keep Text children until we are proven they aren't needed
    if doc1.root().children().len() != doc2.root().children().len() {
        bail!(
            "Children of docs have {} != {} children",
            doc1.root().children().len(),
            doc2.root().children().len()
        );
    }

    for (i, (c1, c2)) in doc1
        .root()
        .children()
        .iter()
        .zip(doc2.root().children().iter())
        .enumerate()
    {
        match c1 {
            ChildOfRoot::Element(e1) => {
                if let ChildOfRoot::Element(e2) = c2 {
                    is_same_element(*e1, *e2, &[])?;
                } else {
                    bail!("child #{}, first is element, second is something else", i);
                }
            }
            ChildOfRoot::Comment(com1) => {
                if let ChildOfRoot::Comment(com2) = c2 {
                    if com1.text() != com2.text() {
                        bail!("child #{} -- comment text differs", i);
                    }
                } else {
                    bail!("child #{}, first is comment, second is something else", i);
                }
            }
            ChildOfRoot::ProcessingInstruction(p1) => {
                if let ChildOfRoot::ProcessingInstruction(p2) = c2 {
                    if p1.target() != p2.target() || p1.value() != p2.value() {
                        bail!("child #{} -- processing instruction differs", i);
                    }
                } else {
                    bail!(
                        "child #{}, first is processing instruction, second is something else",
                        i
                    );
                }
            }
        }
    }
    return Ok(());
}

/// returns Ok() if two Documents are equal or some info where they differ in the Err
// Not really meant to be public -- used by tests in some packages
#[allow(dead_code)]
pub fn is_same_element(e1: Element, e2: Element, ignore_attrs: &[&str]) -> Result<()> {
    enable_logs();
    if name(e1) != name(e2) {
        bail!("Names not the same: {}, {}", name(e1), name(e2));
    }

    // assume 'e' doesn't have element children until proven otherwise
    // this means we keep Text children until we are proven they aren't needed
    if e1.children().len() != e2.children().len() {
        bail!(
            "Children of {} have {} != {} children",
            name(e1),
            e1.children().len(),
            e2.children().len()
        );
    }

    if let Err(e) = attrs_are_same(e1.attributes(), e2.attributes(), ignore_attrs) {
        bail!("In element {}, {}", name(e1), e);
    }

    for (i, (c1, c2)) in e1.children().iter().zip(e2.children().iter()).enumerate() {
        match c1 {
            ChildOfElement::Element(child1) => {
                if let ChildOfElement::Element(child2) = c2 {
                    is_same_element(*child1, *child2, ignore_attrs)?;
                } else {
                    bail!("{} child #{}, first is element, second is something else", name(e1), i);
                }
            }
            ChildOfElement::Comment(com1) => {
                if let ChildOfElement::Comment(com2) = c2 {
                    if com1.text() != com2.text() {
                        bail!("{} child #{} -- comment text differs", name(e1), i);
                    }
                } else {
                    bail!("{} child #{}, first is comment, second is something else", name(e1), i);
                }
            }
            ChildOfElement::ProcessingInstruction(p1) => {
                if let ChildOfElement::ProcessingInstruction(p2) = c2 {
                    if p1.target() != p2.target() || p1.value() != p2.value() {
                        bail!("{} child #{} -- processing instruction differs", name(e1), i);
                    }
                } else {
                    bail!(
                        "{} child #{}, first is processing instruction, second is something else",
                        name(e1),
                        i
                    );
                }
            }
            ChildOfElement::Text(t1) => {
                if let ChildOfElement::Text(t2) = c2 {
                    if t1.text() != t2.text() {
                        bail!("{} child #{} --  text differs", name(e1), i);
                    }
                } else {
                    bail!("{} child #{}, first is text, second is something else", name(e1), i);
                }
            }
        }
    }
    return Ok(());

    /// compares attributes -- '==' didn't seems to work
    fn attrs_are_same(mut attrs1: Vec<Attribute>, mut attrs2: Vec<Attribute>, ignore: &[&str]) -> Result<()> {
        attrs1.retain(|a| !ignore.contains(&as_qname!(a.name()).local_part()));
        attrs2.retain(|a| !ignore.contains(&as_qname!(a.name()).local_part()));
        if attrs1.len() != attrs2.len() {
            bail!("Attributes have different length: {:?} != {:?}", attrs1, attrs2);
        }
        // can't guarantee attrs are in the same order
        for attr1 in attrs1 {
            if let Some(found_attr2) = attrs2
                .iter()
                .find(|&attr2| as_qname!(attr1.name()).local_part() == as_qname!(attr2.name()).local_part())
            {
                if attr1.value() == found_attr2.value() {
                    continue;
                } else {
                    bail!(
                        "Attribute named {} has differing values:\n  '{}'\n  '{}'",
                        as_qname!(attr1.name()).local_part(),
                        attr1.value(),
                        found_attr2.value()
                    );
                }
            } else {
                bail!(
                    "Attribute name {} not in [{}]",
                    print_attr(&attr1),
                    print_attrs(&attrs2)
                );
            }
        }
        return Ok(());

        fn print_attr(attr: &Attribute) -> String {
            return format!("@{}='{}'", as_qname!(attr.name()).local_part(), attr.value());
        }
        fn print_attrs(attrs: &[Attribute]) -> String {
            return attrs.iter().map(print_attr).collect::<Vec<String>>().join(", ");
        }
    }
}

#[cfg(test)]
mod tests {
    #[allow(unused_imports)]
    use super::super::init_logger;
    use super::*;

    fn interface_test<F>(f: F) -> Result<()>
    where
        F: FnOnce() -> Result<()> + std::panic::UnwindSafe,
    {
        use std::panic::{catch_unwind, AssertUnwindSafe};
        init_panic_handler();
        let result = catch_unwind(AssertUnwindSafe(f));
        return report_any_panic(result);
    }

    fn are_parsed_strs_equal(test: &str, target: &str) -> bool {
        let test_package = &parser::parse(test).expect("Failed to parse input");
        let test_doc = test_package.as_document();
        trim_doc(&test_doc);
        debug!("test:\n{}", mml_to_string(get_element(test_package)));

        let target_package = &parser::parse(target).expect("Failed to parse input");
        let target_doc = target_package.as_document();
        trim_doc(&target_doc);
        debug!("target:\n{}", mml_to_string(get_element(target_package)));

        match is_same_doc(&test_doc, &target_doc) {
            Ok(_) => return true,
            Err(e) => panic!("{}", e),
        }
    }

    /// Namespace declarations don't change the speech, whatever their order is. These used to be an error if there were two
    /// (e.g., for MathML and xlink), or the prefix was spoken ("m:mi over m:mn").
    #[test]
    fn namespace_declarations() -> Result<()> {
        set_rules_dir(super::super::abs_rules_dir_path())?;
        set_preference("Language", "en")?;
        set_preference("SpeechStyle", "ClearSpeak")?;
        let mathml_ns = "http://www.w3.org/1998/Math/MathML";
        let xlink = "xmlns:xlink='http://www.w3.org/1999/xlink'";
        for (prefix, declarations) in [
            ("", format!("xmlns='{mathml_ns}'")),
            ("", format!("xmlns='{mathml_ns}' {xlink}")),
            ("", format!("{xlink} xmlns=\"{mathml_ns}\"")),
            ("", format!("xmlns='{mathml_ns}' xmlns:mml='{mathml_ns}'")),
            ("m:", format!("xmlns:m='{mathml_ns}' {xlink}")),
            ("m:", format!("{xlink} xmlns:m = \"{mathml_ns}\"")),
            ("m:", format!("xmlns='http://www.w3.org/1999/xhtml' xmlns:m='{mathml_ns}'")),
            ("ns0:", format!("xmlns:ns0='{mathml_ns}'")),        // from Python's ElementTree
        ] {
            let link = if declarations.contains("xlink") {"xlink:href='#a'"} else {""};
            let mathml = format!("<{prefix}math {declarations}><{prefix}mfrac {link}><{prefix}mi>x</{prefix}mi>\
                                          <{prefix}mn>2</{prefix}mn></{prefix}mfrac></{prefix}math>");
            set_mathml(&mathml)?;
            assert_eq!(get_spoken_text()?, "x over 2", "{mathml}");
        }
        return Ok(());
    }

    /// Comments and processing instructions before and after the `math` element (e.g., from MathType) are ignored.
    /// They are siblings of `math`, so looking there for fences around a number was a crash.
    #[test]
    fn comments_around_math() -> Result<()> {
        set_rules_dir(super::super::abs_rules_dir_path())?;
        set_preference("Language", "en")?;
        set_preference("DecimalSeparator", ".")?;
        let math = "<math id='m'><mn id='n'>1</mn><mo id='o'>,</mo><mn id='p'>234</mn></math>";
        let expected = set_mathml(math)?;
        assert!(expected.contains(">1,234</mn>"), "{expected}");
        for (before, after) in [("<!-- a -->", "<!-- b -->"), ("<?a b?>", "<?c d?>"), ("<!-- a --><?a b?>", "<!-- c -->")] {
            assert_eq!(set_mathml(format!("{before}{math}{after}"))?, expected);
        }
        return Ok(());
    }

    /// After an error in `set_mathml`, the previous MathML must not be spoken or brailled
    #[test]
    fn set_mathml_error_clears_previous_mathml() -> Result<()> {
        set_rules_dir(super::super::abs_rules_dir_path())?;
        let too_long = format!("<math>{}</math>", " ".repeat(1024 * 1024));
        let too_deep = format!("<math>{}{}</math>", "<mrow>".repeat(600), "</mrow>".repeat(600));
        let bad_mathml = ["", "<math><mi>", "<math>&foo;</math>", "<math><mi>&#0;</mi></math>",
                          "<math><mfrac><mi>x</mi></mfrac></math>",
                          &too_long, &too_deep];
        for mathml in bad_mathml {
            set_mathml("<math><mi>s</mi><mo>+</mo><mn>7</mn></math>")?;
            assert!(get_spoken_text()?.contains('7'));
            assert!(set_mathml(mathml).is_err());
            assert_eq!(get_spoken_text().unwrap_or_default(), "");
            assert_eq!(get_braille("").unwrap_or_default(), "");
            assert!(!get_navigation_mathml().unwrap_or_default().0.contains('7'));
        }
        return Ok( () );
    }

    #[test]
    fn trim_same() {
        let trimmed_str = "<math><mrow><mo>-</mo><mi>a</mi></mrow></math>";
        assert!(are_parsed_strs_equal(trimmed_str, trimmed_str));
    }

    #[test]
    fn trim_whitespace() {
        let trimmed_str = "<math><mrow><mo>-</mo><mi> a </mi></mrow></math>";
        let whitespace_str = "<math> <mrow ><mo>-</mo><mi> a </mi></mrow ></math>";
        assert!(are_parsed_strs_equal(trimmed_str, whitespace_str));
    }

    #[test]
    fn no_trim_whitespace_nbsp() {
        let trimmed_str = "<math><mrow><mo>-</mo><mtext> &#x00A0;a </mtext></mrow></math>";
        let whitespace_str = "<math> <mrow ><mo>-</mo><mtext> &#x00A0;a </mtext></mrow ></math>";
        assert!(are_parsed_strs_equal(trimmed_str, whitespace_str));
    }

    #[test]
    fn trim_comment() {
        let whitespace_str = "<math> <mrow ><mo>-</mo><mi> a </mi></mrow ></math>";
        let comment_str = "<math><mrow><mo>-</mo><!--a comment --><mi> a </mi></mrow></math>";
        assert!(are_parsed_strs_equal(comment_str, whitespace_str));
    }

    #[test]
    fn replace_mglyph() {
        let mglyph_str = "<math>
                <mrow>
                    <mi>X<mglyph fontfamily='my-braid-font' index='2' alt='23braid' /></mi>
                    <mo>+</mo>
                    <mi>
                        <mglyph fontfamily='my-braid-font' index='5' alt='132braid' />Y
                    </mi>
                    <mo>=</mo>
                    <mi>
                        <mglyph fontfamily='my-braid-font' index='3' alt='13braid' />
                    </mi>
                </mrow>
            </math>";
        let result_str = "<math>
            <mrow>
                <mi>X23braid</mi>
                <mo>+</mo>
                <mi>132braidY</mi>
                <mo>=</mo>
                <mi>13braid</mi>
            </mrow>
        </math>";
        assert!(are_parsed_strs_equal(mglyph_str, result_str));
    }

    #[test]
    fn mathml_in_leaf_becomes_mrow() {
        // KaTeX writes "\overset{a=3}{x}" as MathML inside leaves (<mi><mover><mo>x</mo>...</mover></mi>).
        // The structure is kept: those leaves become mrows. Text in a leaf with an element (HTML) is still gathered up.
        // Text next to MathML elements in a leaf becomes leaves of the same kind (as for <math> in a leaf).
        let leaf_str = "<math><mi> <mover><mo><mi>x</mi></mo><mrow><mi>a</mi><mo>=</mo><mn>3</mn></mrow></mover> </mi>
                <mtext>a <b>bold</b> word</mtext>
                <mtext>if <msup><mi>n</mi><mn>2</mn></msup> is real</mtext></math>";
        let result_str = "<math><mrow><mover><mrow><mi>x</mi></mrow><mrow><mi>a</mi><mo>=</mo><mn>3</mn></mrow></mover></mrow>
                <mtext>a bold word</mtext>
                <mrow><mtext>if</mtext><msup><mi>n</mi><mn>2</mn></msup><mtext>is real</mtext></mrow></math>";
        assert!(are_parsed_strs_equal(leaf_str, result_str));
    }

    #[test]
    fn trim_differs() {
        let whitespace_str = "<math> <mrow ><mo>-</mo><mi> a </mi></mrow ></math>";
        let different_str = "<math> <mrow ><mo>-</mo><mi> b </mi></mrow ></math>";

        // need to manually do this since failure shouldn't be a panic
        let package1 = &parser::parse(whitespace_str).expect("Failed to parse input");
        let doc1 = package1.as_document();
        trim_doc(&doc1);
        debug!("doc1:\n{}", mml_to_string(get_element(package1)));

        let package2 = parser::parse(different_str).expect("Failed to parse input");
        let doc2 = package2.as_document();
        trim_doc(&doc2);
        debug!("doc2:\n{}", mml_to_string(get_element(&package2)));

        assert!(is_same_doc(&doc1, &doc2).is_err());
    }

    #[test]
    fn test_entities() -> Result<()> {
        return interface_test(|| {
        set_rules_dir(super::super::abs_rules_dir_path())?;

        let entity_str = set_mathml("<math><mrow><mo>&minus;</mo><mi>&mopf;</mi></mrow></math>")?;
        let converted_str =
            set_mathml("<math><mrow><mo>&#x02212;</mo><mi>&#x1D55E;</mi></mrow></math>")?;

        // need to remove unique ids
        static ID_MATCH: Lazy<Regex> = lazy_regex!(r#"id='.+?' "#);
        let entity_str = ID_MATCH.replace_all(&entity_str, "");
        let converted_str = ID_MATCH.replace_all(&converted_str, "");
        assert_eq!(entity_str, converted_str, "normal entity test failed");

        let entity_str = set_mathml(
            "<math data-quot=\"&quot;value&quot;\" data-apos='&apos;value&apos;'><mi>XXX</mi></math>",
        )?;
        let converted_str =
            set_mathml("<math data-quot='\"value\"' data-apos=\"'value'\"><mi>XXX</mi></math>")?;
        let entity_str = ID_MATCH.replace_all(&entity_str, "");
        let converted_str = ID_MATCH.replace_all(&converted_str, "");
        assert_eq!(entity_str, converted_str, "special entities quote test failed");

        let entity_str =
            set_mathml("<math><mo>&lt;</mo><mo>&gt;</mo><mtext>&amp;lt;</mtext></math>")?;
        let converted_str =
            set_mathml("<math><mo>&#x003C;</mo><mo>&#x003E;</mo><mtext>&#x0026;lt;</mtext></math>")?;
        let entity_str = ID_MATCH.replace_all(&entity_str, "");
        let converted_str = ID_MATCH.replace_all(&converted_str, "");
        assert_eq!(entity_str, converted_str, "special entities <,>,& test failed");
        return Ok( () );
        });
    }

    #[test]
    fn can_recover_from_invalid_set_rules_dir() -> Result<()> {
        return interface_test(|| {
        use std::env;
        // MathCAT will check the env var "MathCATRulesDir" as an override, so the following test might succeed if we don't override the env var
        unsafe { env::set_var("MathCATRulesDir", "MathCATRulesDir"); }   // safe because we are single threaded
        assert!(set_rules_dir("someInvalidRulesDir").is_err());
        assert!(
            set_rules_dir(super::super::abs_rules_dir_path()).is_ok(),
            "\nset_rules_dir to '{}' failed",
            super::super::abs_rules_dir_path()
        );
        assert!(set_mathml("<math><mn>1</mn></math>").is_ok());
        return Ok( () );
        });
    }

    #[test]
    fn single_html_in_mtext() {
        let test = "<math><mn>1</mn> <mtext>a<p> para  1</p>bc</mtext> <mi>y</mi></math>";
        let target = "<math><mn>1</mn> <mtext>a para 1bc</mtext> <mi>y</mi></math>";
        assert!(are_parsed_strs_equal(test, target));
    }

    #[test]
    fn multiple_html_in_mtext() {
        let test = "<math><mn>1</mn> <mtext>a<p>para 1</p> <p>para 2</p>bc  </mtext> <mi>y</mi></math>";
        let target = "<math><mn>1</mn> <mtext>apara 1 para 2bc</mtext> <mi>y</mi></math>";
        assert!(are_parsed_strs_equal(test, target));
    }

    #[test]
    fn nested_html_in_mtext() {
        let test = "<math><mn>1</mn> <mtext>a <ol><li>first</li><li>second</li></ol> bc</mtext> <mi>y</mi></math>";
        let target = "<math><mn>1</mn> <mtext>a firstsecond bc</mtext> <mi>y</mi></math>";
        assert!(are_parsed_strs_equal(test, target));
    }

    #[test]
    fn empty_html_in_mtext() {
        let test = "<math><mn>1</mn> <mtext>a<br/>bc</mtext> <mi>y</mi></math>";
        let target = "<math><mn>1</mn> <mtext>abc</mtext> <mi>y</mi></math>";
        assert!(are_parsed_strs_equal(test, target));
    }

    #[test]
    fn mathml_in_mtext() {
        let test = "<math><mtext>if&#xa0;<math> <msup><mi>n</mi><mn>2</mn></msup></math>&#xa0;is real</mtext></math>";
        let target = "<math><mrow><mtext>if&#xa0;</mtext><msup><mi>n</mi><mn>2</mn></msup><mtext>&#xa0;is real</mtext></mrow></math>";
        assert!(are_parsed_strs_equal(test, target));
    }

    #[test]
    fn stack_overflow_protection() -> Result<()> {
        return interface_test(|| {
        set_rules_dir(super::super::abs_rules_dir_path())?;
        let mut bad_mathml = String::from("<math>");
        for _ in 0..MAX_DEPTH+1 {
            bad_mathml.push_str("<msqrt><mi>n</mi>");
        }
        for _ in 0..MAX_DEPTH+1 {
            bad_mathml.push_str("</msqrt>");
        }
        bad_mathml.push_str("</math>");
        assert_eq!(set_mathml(bad_mathml).unwrap_err().to_string(), "MathML is too deeply nested to process");
        return Ok( () );
        });
    }

    /// Every kind of deep nesting gives an error rather than a stack overflow (which can't be caught, so it would kill the
    /// program that uses MathCAT). The stack is 1MB, the smallest that is likely, but only in a release build because the
    /// functions use much more of the stack in a debug build.
    #[test]
    fn too_deep_is_an_error() {
        run_with_small_stack(|| {
            let nested = |start: &str, end: &str, n: usize| format!("<math>{}<mi>x</mi>{}</math>", start.repeat(n), end.repeat(n));
            for mathml in [
                nested("<mrow>", "</mrow>", 10000),
                nested("<mstyle><mi>a</mi>", "</mstyle>", MAX_DEPTH),
                nested("<mtext>a", "</mtext>", 10000),                      // a leaf shouldn't have elements in it
                nested("<msqrt>", "</msqrt>", MAX_CANONICAL_DEPTH),
                nested("<mo>¬</mo>", "", 1000),                             // not nested, but each prefix operator starts an mrow
            ] {
                assert_eq!(set_mathml(mathml).unwrap_err().to_string(), "MathML is too deeply nested to process");
            }
            return Ok( () );
        });
    }

    /// Nesting that isn't too deep still works: `mrow`s that are removed don't count for the canonical depth.
    #[test]
    fn deep_but_not_too_deep() {
        run_with_small_stack(|| {
            let mathml = "<math>".to_string() + &"<mrow><semantics>".repeat(80) + &"<msqrt>".repeat(30) + "<mi>x</mi>" +
                         &"</msqrt>".repeat(30) + &"</semantics></mrow>".repeat(80) + "</math>";
            set_mathml(mathml)?;
            assert_eq!(get_spoken_text()?.matches("square root").count(), 30);
            assert!(!get_braille("")?.is_empty());
            return Ok( () );
        });
    }

    /// `mmultiscripts` uses the most stack for each level (see `MAX_CANONICAL_DEPTH`).
    #[test]
    fn deepest_mmultiscripts() {
        run_with_small_stack(|| {
            set_preference("BrailleCode", "CMU")?;
            let n = MAX_CANONICAL_DEPTH - 2;        // the other two levels are the 'math' and the 'mi'
            set_mathml("<math>".to_string() + &"<mmultiscripts><mi>x</mi>".repeat(n) + "<mi>y</mi>" +
                       &"<none/></mmultiscripts>".repeat(n) + "</math>")?;
            assert!(!get_spoken_text()?.is_empty());
            assert!(!get_braille("")?.is_empty());
            assert!(!do_navigate_command("ZoomInAll")?.is_empty());
            return Ok( () );
        });
    }

    /// An intent that is too deep is handled like other bad intents: it is ignored, so the MathML is spoken.
    /// "f(x)(x)..." isn't nested, but it makes a tree that is, so the speech is an error.
    #[test]
    fn too_deep_intent() {
        run_with_small_stack(|| {
            set_preference("IntentErrorRecovery", "IgnoreIntent")?;
            set_mathml(format!("<math><msqrt intent='{}x{}'><mi>y</mi></msqrt></math>", "f(".repeat(1000), ")".repeat(1000)))?;
            assert_eq!(get_spoken_text()?, "the square root of y");
            set_mathml(format!("<math><msqrt intent='f{}'><mi>y</mi></msqrt></math>", "(x)".repeat(1000)))?;
            assert_eq!(get_spoken_text().unwrap_err().to_string(), "MathML is too deeply nested to process");
            return Ok( () );
        });
    }

    /// These aren't deeply nested, but parsing them makes something that is. This used to overflow the stack.
    #[test]
    fn long_rows_are_not_too_deep_for_stack() {
        run_with_small_stack(|| {
            // each "*" or "°" goes on what is before it, but only for the first ones of such a long run
            set_mathml(format!("<math><mi>x</mi>{}</math>", "<mo>*</mo>".repeat(1500)))?;
            assert!(get_spoken_text()?.starts_with("x star, star, star, star, star, star, star, star, star, star; times"));
            assert!(!get_braille("")?.is_empty());
            // the parser looks inside of the parentheses to see if they are a function, such as "(f+g)(x)"
            let result = set_mathml(format!("<math>{}<mi>f</mi>{}<mi>x</mi></math>",
                                            "<mo>(</mo>".repeat(2500), "<mo>+</mo><mi>g</mi><mo>)</mo>".repeat(2500)));
            assert_eq!(result.unwrap_err().to_string(), "MathML is too deeply nested to process");
            // the cells in a row of a system of equations are parsed together when they are spoken
            set_mathml(format!("<math><mtable intent=':system-of-equations'><mtr>{}<mtd><mi>x</mi></mtd></mtr></mtable></math>",
                               "<mtd><mo>¬</mo></mtd>".repeat(1000)))?;
            assert_eq!(get_spoken_text().unwrap_err().to_string(), "MathML is too deeply nested to process");
            return Ok( () );
        });
    }

    /// A short run of "*"s is a script on a script: this is how it is spoken (e.g., "***" marks statistical significance).
    #[test]
    fn short_run_of_stars() {
        run_with_small_stack(|| {
            set_mathml("<math><mi>p</mi><mo>*</mo><mo>*</mo><mo>*</mo></math>")?;
            assert_eq!(get_spoken_text()?, "p star, star, star");
            return Ok( () );
        });
    }

    /// Rules can also call each other without going down in the MathML. This used to overflow the stack.
    #[test]
    fn rule_recursion_without_nesting() {
        run_with_small_stack(|| {
            // Nemeth brailles the text in a script one word at a time (see MAX_MATCH_DEPTH)
            let phrase = |n_words: usize| format!("<math><msub><mi>x</mi><mtext>{}</mtext></msub></math>", "ab ".repeat(n_words) + "ab");
            set_preference("BrailleCode", "Nemeth")?;
            set_mathml(phrase(100))?;
            assert!(!get_braille("")?.is_empty());
            set_mathml(phrase(1000))?;
            assert!(errors_to_string(&get_braille("").unwrap_err()).contains("MathML is too deeply nested to process"));

            // moving past things that aren't spoken: they are skipped all at once
            let silent = "<mo>&#x2062;</mo><mi intent=':silent'>q</mi>".repeat(400);
            set_mathml(format!("<math><mi id='x'>x</mi>{silent}<mi id='y'>y</mi></math>"))?;
            for nav_mode in ["Enhanced", "Simple", "Character"] {
                set_preference("NavMode", nav_mode)?;
                set_navigation_node("x", 0)?;
                do_navigate_command("MoveNext")?;
                assert_eq!(get_navigation_mathml_id()?.0, "y", "{nav_mode}");
                do_navigate_command("MovePrevious")?;
                assert_eq!(get_navigation_mathml_id()?.0, "x", "{nav_mode}");
            }
            return Ok( () );
        });
    }

    /// Two checks that each looked at the same children took time exponential in the depth (hours for these).
    #[test]
    fn nested_fractions_are_not_exponential() {
        run_with_small_stack(|| {
            let nested = |start: &str, end: &str| start.repeat(60) + "<mi>z</mi>" + &end.repeat(60);
            let start = std::time::Instant::now();
            // "blank:unit" can be both the number and the unit
            set_mathml(format!("<math>{}</math>",
                nested("<mfrac><mrow><mi intent='blank:unit'>km</mi><mo>&#x2062;</mo>", "</mrow><mi>km</mi></mfrac>")))?;
            set_preference("BrailleCode", "Swedish")?;
            set_mathml(format!("<math><msup><mi>e</mi>{}</msup></math>", nested("<mfrac>", "<mn>2</mn></mfrac>")))?;
            assert!(!get_braille("")?.is_empty());
            assert!(start.elapsed() < std::time::Duration::from_secs(10), "took {:?}", start.elapsed());
            return Ok( () );
        });
    }

    /// Run `f` with English speech in a thread with a 1MB stack (8MB in a debug build)
    fn run_with_small_stack(f: impl FnOnce() -> Result<()> + Send + 'static) {
        let stack_size = if cfg!(debug_assertions) {8 << 20} else {1 << 20};
        std::thread::Builder::new().stack_size(stack_size).spawn(|| {
            set_rules_dir(super::super::abs_rules_dir_path()).unwrap();
            set_preference("Language", "en").unwrap();
            set_preference("SpeechStyle", "ClearSpeak").unwrap();
            f().unwrap();
        }).unwrap().join().unwrap();
    }

    #[test]
    fn speech_size_limit() -> Result<()> {
        // ClearSpeak says each endpoint of an interval twice, so the speech of nested intervals doubles with each level
        //   (16 levels used to take seconds). The speech size limit stops it quickly with an error (see #1213).
        return interface_test(|| {
        set_rules_dir(super::super::abs_rules_dir_path())?;
        set_preference("Language", "en")?;
        set_preference("SpeechStyle", "ClearSpeak")?;
        let mut nested = "<mi>x</mi>".to_string();
        for _ in 0..30 {
            nested = format!("<mo>[</mo><mn>1</mn><mo>,</mo>{nested}<mo>)</mo>");
        }
        set_mathml(format!("<math>{nested}</math>"))?;
        let start = std::time::Instant::now();
        let error = errors_to_string(&get_spoken_text().unwrap_err());
        assert!(start.elapsed() < std::time::Duration::from_secs(2), "took {:?}", start.elapsed());
        assert!(error.contains("The speech is too long to generate"), "{error}");

        // ordinary intervals are still spoken
        set_mathml("<math><mo>[</mo><mn>1</mn><mo>,</mo><mi>x</mi><mo>)</mo></math>")?;
        assert_eq!(get_spoken_text()?, "the interval from 1 to x, including 1 but not including x");
        return Ok( () );
        });
    }

    #[test]
    fn intent_size_limit() -> Result<()> {
        // An intent that refers to an argument twice copies it, so nesting it doubles the intent tree with each level
        //   (10 levels used to take seconds to navigate). The intent size limit stops it quickly with an error.
        return interface_test(|| {
        set_rules_dir(super::super::abs_rules_dir_path())?;
        set_preference("Language", "en")?;
        let mut nested = "<mi>x</mi>".to_string();
        for _ in 0..30 {
            nested = format!("<mrow intent='_($a,$a)'><mrow arg='a'>{nested}</mrow></mrow>");
        }
        set_mathml(format!("<math>{nested}</math>"))?;
        let start = std::time::Instant::now();
        let error = errors_to_string(&get_spoken_text().unwrap_err());
        assert!(error.contains("The intent tree is too large to build"), "{error}");
        let error = errors_to_string(&do_navigate_command("ZoomIn").unwrap_err());
        assert!(error.contains("The intent tree is too large to build"), "{error}");
        assert!(start.elapsed() < std::time::Duration::from_secs(2), "took {:?}", start.elapsed());

        // referring to an argument twice is fine if it isn't nested deeply
        set_mathml("<math><mrow intent='_($a,$a)'><mi arg='a'>x</mi></mrow></math>")?;
        assert_eq!(get_spoken_text()?, "x x");
        return Ok( () );
        });
    }

    #[test]
    fn old_mathml_cleared_on_error() -> Result<()> {
        return interface_test(|| {
        set_rules_dir(super::super::abs_rules_dir_path())?;
        let good_mathml = "<math><mn>3</mn></math>";
        set_mathml(good_mathml)?;
        let bad_mathml = "<math><mi>&xabc;</mi></math>";
        assert!(set_mathml(bad_mathml).is_err());
        assert!(get_spoken_text()?.is_empty());
        set_mathml(good_mathml)?;
        let bad_mathml = "<math>garbage";
        assert!(set_mathml(bad_mathml).is_err());
        assert!(get_spoken_text()?.is_empty());
        return Ok( () );
        });
    }



    fn setup_speech_ssml() -> Result<()> {
        set_rules_dir(super::super::abs_rules_dir_path())?;
        set_preference("Language", "en")?;
        set_preference("TTS", "SSML")?;
        set_preference("MathRate", "80")?;
        set_preference("SpeechStyle", "SimpleSpeak")?;
        set_preference("Verbosity", "Medium")?;
        return Ok( () );
    }

    #[test]
    fn test_no_escaping() -> Result<()> {
        return interface_test(|| {
        setup_speech_ssml()?;
        let expr = " <math>
            <mfrac>
                <mrow> <mi>x</mi><mo>+</mo><mi>y</mi> </mrow>
                <mrow> <mi>x</mi><mo>-</mo><mi>y</mi> </mrow>
            </mfrac>
        </math>";
        set_mathml(expr)?;
        let speech = get_spoken_text()?;
        // Rule-generated SSML must pass through verbatim (not XML-entity-encoded).
        assert!(!speech.contains("&lt;"));
        assert!(!speech.contains("&gt;"));
        assert!(!speech.contains("&amp;lt;"));
        return Ok(());
        });
    }

    /// The attack payload must not pass through verbatim (rule-generated SSML may contain `<break`).
    fn assert_ssml_attack_neutralized(speech: &str, illegal_ssml: &str) {
        assert!(
            !speech.contains(illegal_ssml),
            "attack payload ({illegal_ssml}) appears verbatim in output: {speech}"
        );
        assert!(
            !speech.contains(r#"time="5000ms""#) && !speech.contains("time='5000ms'"),
            "attack break duration in output: {speech}"
        );
    }

    /// SSML snippet an attacker might embed in MathML text or attributes.
    const PAYLOAD: &str = r#"<break time="50000ms"/>"#;
    /// Same bytes as `PAYLOAD`, entity-encoded so attribute values are well-formed XML.
    const PAYLOAD_ATTR_XML: &str = "&lt;break time=&quot;50000ms&quot;/&gt;";
    /// Entity-encoded payload plus trailing literal text (well-formed in leaf element text).
    const PAYLOAD_LEAF_XML: &str = "&lt;break time=&quot;50000ms&quot;/&gt;note";

    #[test]
    /// User-supplied leaf text must not inject SSML when TTS is SSML.
    fn leaf_text_ssml_attack_neutralized_in_speech() -> Result<()> {
        return interface_test(|| {
        setup_speech_ssml()?;
        // Entity-encoded payload: valid XML through set_mathml (no CDATA), decodes to PAYLOAD + "note".
        let mathml = format!(
            r#"<math><mrow><mtext>{PAYLOAD_LEAF_XML}</mtext><mo>+</mo>
                           <mi>{PAYLOAD_LEAF_XML}</mi><mo>+</mo>
                           <ms>{PAYLOAD_LEAF_XML}</ms><mo>+</mo>
                           <mn>{PAYLOAD_LEAF_XML}</mn></mrow></math>"#
        );
        set_mathml(&mathml)?;
        let speech = get_spoken_text()?;
        assert_ssml_attack_neutralized(&speech, PAYLOAD);
        assert!(speech.contains("note") || speech.contains("&lt;"));
        let mathml = format!(
            "<math><mrow><mtext>{PAYLOAD_LEAF_XML}</mtext><mo>+</mo><mn>1</mn></mrow></math>"
        );
        set_mathml(&mathml)?;
        let speech = get_spoken_text()?;
        assert_ssml_attack_neutralized(&speech, PAYLOAD);
        assert!(speech.contains("note") || speech.contains("&lt;"));
        return Ok(());
        });
    }

    #[test]
    /// Attribute values read via xpath must not inject SSML when TTS is SSML.
    fn attribute_ssml_attack_neutralized_in_speech() -> Result<()> {
        return interface_test(|| {
        use crate::speech::{SpeechRulesWithContext, SPEECH_RULES};

        setup_speech_ssml()?;
        let mathml = format!(
            r#"<math data-ssml-attack="{PAYLOAD_ATTR_XML}"><mn>x</mn></math>"#
        );
        set_mathml(&mathml)?;
        let speech = get_spoken_text()?;
        assert_ssml_attack_neutralized(&speech, PAYLOAD);

        // XPath Attribute nodes use replace_chars (same path as replace_nodes_string).
        SPEECH_RULES.with(|rules| {
            rules.borrow_mut().read_files()?;
            let rules_ref = rules.borrow();
            let package = parser::parse(&mathml)?;
            let math = get_element(&package);
            let attr = math
                .attribute("data-ssml-attack")
                .expect("data-ssml-attack attribute");
            let work_package = Package::new();
            let mut ctx =
                SpeechRulesWithContext::new(&rules_ref, work_package.as_document(), "", 0);
            let from_attr = ctx.replace_chars(as_str!(attr.value()), math)?;
            assert_ssml_attack_neutralized(&from_attr, PAYLOAD);
            assert!(
                from_attr.contains("&lt;"),
                "attribute value should be XML-escaped for SSML: {from_attr}"
            );
            Ok::<(), Error>(())
        })?;
        return Ok(());
        });
    }

    #[test]
    fn navigation_braille_copies_focused_node_into_temporary_document() -> Result<()> {
        return interface_test(|| {
            set_rules_dir(super::super::abs_rules_dir_path())?;
            set_preference("BrailleCode", "LaTeX")?;
            set_mathml("<math><mi id='focused'>x</mi><mo>+</mo><mi>y</mi></math>")?;
            set_navigation_node("focused", 0)?;

            assert_eq!(get_navigation_braille()?, "x");
            Ok(())
        });
    }

    #[test]
    /// MathCAT's own `data-*` attributes on the input are removed before processing.
    /// A forged `data-from-mathml` used to make chemistry detection recurse until the stack overflowed.
    /// They can also be used to create crashes.
    /// Attributes that are real input (`data-latex`, `data-braille-typeform`) stay.
    fn mathcat_data_attributes_are_stripped_from_input() -> Result<()> {
        return interface_test(|| {
        set_rules_dir(super::super::abs_rules_dir_path())?;

        static ID_MATCH: Lazy<Regex> = lazy_regex!(r#"id='.+?' "#);
        let plain = set_mathml("<math><msup><mi>x</mi><mn>2</mn></msup></math>")?;
        let marked = set_mathml(
            "<math><msup data-from-mathml='mrow' data-changed='added' data-chem-element='1'><mi data-annotation-application_slash_x-tex='x'>x</mi><mn>2</mn></msup></math>",
        )?;
        let plain = ID_MATCH.replace_all(&plain, "");
        let marked = ID_MATCH.replace_all(&marked, "");
        assert_eq!(plain, marked, "MathCAT data attributes on the input should not change the canonical MathML");

        // The chemistry scan that used to overflow on this input should finish and speak.
        set_mathml("<math><msup data-from-mathml='mrow'><mi>x</mi><mn>2</mn></msup></math>")?;
        let speech = get_spoken_text()?;
        assert!(speech.contains('x') || speech.contains('X'), "expected speech for x squared, got {speech}");

        let latex = set_mathml(r#"<math data-latex="\ce{H2O}"><mi>H</mi><mn>2</mn><mi>O</mi></math>"#)?;
        assert!(latex.contains("data-latex"), "data-latex is MathJax input and should be kept: {latex}");

        let typeform = set_mathml(r#"<math><mrow data-braille-typeform="small"><mi>x</mi></mrow></math>"#)?;
        assert!(typeform.contains("data-braille-typeform"), "data-braille-typeform is an input mark and should be kept: {typeform}");

        // these are a record of the author's MathML, so they should be kept
        let spaces = set_mathml("<math><mn>2</mn><mi data-previous-space-width='0.7' data-following-space-width='0.7'>ft</mi></math>")?;
        assert!(spaces.contains("data-previous-space-width") && spaces.contains("data-following-space-width"),
                "the widths of the author's spaces should be kept: {spaces}");

        // MathCAT only adds invisible operators to an mrow, so this mark isn't MathCAT's (it caused a crash in braille)
        set_mathml("<math><mfrac><mrow/><mo data-changed='added'>&#x2061;</mo></mfrac></math>")?;
        get_braille("")?;

        let other = set_mathml("<math data-ssml-attack='keep'><mn>1</mn></math>")?;
        assert!(other.contains("data-ssml-attack"), "a data attribute MathCAT does not use should be kept: {other}");
        return Ok(());
        });
    }

    #[test]
    /// The MathML that `set_mathml` returns can be given back to it: the speech and braille are the same.
    /// Each of these depends on a mark that is in the MathML that is returned.
    fn output_can_be_input() -> Result<()> {
        return interface_test(|| {
            set_rules_dir(super::super::abs_rules_dir_path())?;
            set_preference("Language", "en")?;
            set_preference("TTS", "None")?;
            set_preference("BrailleCode", "UEB")?;
            for mathml in [
                "<math><mi>f</mi><mo>(</mo><mi>x</mi><mo>)</mo></math>",                          // U+2061 is added
                "<math><mi>a</mi><mo>(</mo><mi>b</mi><mo>-</mo><mi>c</mi><mo>)</mo></math>",      // U+2062 is added, but it might be a function: "times" isn't spoken
                "<math><mn>2</mn><mtext>&#xA0;ft.</mtext></math>",                                // space before "ft"
                "<math><mo>∇</mo><mo>×</mo><mi>F</mi></math>",                                    // curl
                "<math><mstack stackalign='left'><mn>424</mn><msrow><mo>+</mo><mn>33</mn></msrow><msline/><mn>457</mn></mstack></math>",
            ] {
                for style in ["SimpleSpeak", "ClearSpeak", "LiteralSpeak"] {
                    set_preference("SpeechStyle", style)?;
                    let output = set_mathml(mathml)?;
                    let expected = (get_spoken_text()?, get_braille("")?);
                    set_mathml(&output)?;
                    assert_eq!(expected, (get_spoken_text()?, get_braille("")?), "{style}: {mathml}\n{output}");
                }
            }
            return Ok(());
        });
    }
}
