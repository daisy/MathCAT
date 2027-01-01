//! The speech module is where the speech rules are read in and speech generated.
//!
//! The speech rules call out to the preferences and tts modules and the dividing line is not always clean.
//! A number of useful utility functions used by other modules are defined here.
#![allow(clippy::needless_return)]
use std::path::PathBuf;
use std::collections::HashMap;
use std::cell::{RefCell, RefMut};
use std::fmt::Debug;
use sxd_document_no_unsafe::dom::{ChildOfElement, Document, Element};
use sxd_document_no_unsafe::{Package, QName};
use sxd_document_no_unsafe::{as_str, as_qname};
use sxd_xpath_no_unsafe::context::Evaluation;
use sxd_xpath_no_unsafe::{Factory, Value, XPath};
use sxd_xpath_no_unsafe::nodeset::Node;
use std::fmt;
use std::time::SystemTime;
use strum::Display;
use crate::definitions::read_definitions_file;
use crate::errors::*;
use crate::prefs::*;
use crate::xpath_functions::is_leaf;
use yaml_rust::{YamlLoader, Yaml, yaml::Hash};
use crate::tts::*;
use crate::infer_intent::*;
use crate::pretty_print::{mml_to_string, yaml_to_string};
use std::path::Path;
use std::rc::Rc;
use crate::shim_filesystem::{read_to_string_shim, canonicalize_shim};
use crate::canonicalize::{as_element, create_mathml_element, mathml_element_children, set_mathml_name, name, NumberStyle, MATHML_FROM_NAME_ATTR};
use lazy_regex::{lazy_regex, Lazy};
use regex::Regex;
#[allow(unused_imports)]
use log::{debug, error, info, warn};


pub const NAV_NODE_SPEECH_NOT_FOUND: &str = "NAV_NODE_NOT_FOUND";

/// Like lisp's ' (quote foo), this is used to block "replace_chars" being called.
///   Unlike lisp, this appended to the end of a string (more efficient)
/// At the moment, the only use is BrailleChars(...) -- internally, it calls replace_chars and we don't want it called again.
/// Note: an alternative to this hack is to add "xq" (execute but don't eval the result), but that's heavy-handed for the current need
const NO_EVAL_QUOTE_CHAR: char = '\u{efff}';            // a private space char
const NO_EVAL_QUOTE_CHAR_AS_BYTES: [u8;3] = [0xee,0xbf,0xbf];
const N_BYTES_NO_EVAL_QUOTE_CHAR: usize = NO_EVAL_QUOTE_CHAR.len_utf8();

/// Converts 'string' into a "quoted" string -- use is_quoted_string and unquote_string
pub fn make_quoted_string(mut string: String) -> String {
    string.push(NO_EVAL_QUOTE_CHAR);
    return string;
}

/// Checks the string to see if it is "quoted"
pub fn is_quoted_string(str: &str) -> bool {
    if str.len() < N_BYTES_NO_EVAL_QUOTE_CHAR {
        return false;
    }
    let bytes = str.as_bytes();
    return bytes[bytes.len()-N_BYTES_NO_EVAL_QUOTE_CHAR..] == NO_EVAL_QUOTE_CHAR_AS_BYTES;
}

/// Converts 'string' into a "quoted" string -- use is_quoted_string and unquote_string
/// IMPORTANT: this assumes the string is quoted -- no check is made
pub fn unquote_string(str: &str) -> &str {
    return &str[..str.len()-N_BYTES_NO_EVAL_QUOTE_CHAR];
}


/// The main external call, `intent_from_mathml` returns a string for the speech associated with the `mathml`.
///   It matches against the rules that are computed by user prefs such as "Language" and "SpeechStyle".
///
/// The speech rules assume `mathml` has been "cleaned" via the canonicalization step.
///
/// If the preferences change (and hence the speech rules to use change), or if the rule file changes,
///   `intent_from_mathml` will detect that and (re)load the proper rules.
///
/// A string is returned in all cases.
/// If there is an error, the speech string will indicate an error.
pub fn intent_from_mathml<'m>(mathml: Element, doc: Document<'m>) -> Result<Element<'m>> {
    let intent_tree = intent_rules(&INTENT_RULES, doc, mathml, "")?;
    crate::interface::assure_depth(intent_tree, crate::interface::MAX_CANONICAL_DEPTH)?;    // an intent can add levels
    normalize_numbers(intent_tree);
    crate::infer_intent::mark_unit_containers(intent_tree);
    crate::infer_intent::parse_equation_rows(intent_tree)?;
    crate::interface::assure_depth(intent_tree, crate::interface::MAX_CANONICAL_DEPTH)?;    // the parsing can add levels
    crate::infer_intent::set_id_offsets(intent_tree);
    doc.root().append_child(intent_tree);
    return Ok(intent_tree);
}

/// The most rules that can be nested, to prevent stack overflow (see `MAX_CANONICAL_DEPTH`).
/// Limiting the depth of the MathML isn't enough: a rule can also go on to a sibling or to more of the same leaf.
/// For each level of the MathML, there is typically one rule, but two if the element only has an intent property.
const MAX_MATCH_DEPTH: usize = 2 * crate::interface::MAX_CANONICAL_DEPTH;

/// The number as it was written, for an `mn` whose text was changed by `normalize_numbers`
const WRITTEN_NUMBER: &str = "data-written-number";

/// Change numbers from another locale to use the marks in the preferences (see `NumberStyle::normalize`), so that the speech
/// rules find the decimal mark and don't remove it as a mark between groups of digits (e.g., "2.5" is not "25" in German).
/// Elementary math is skipped: it has its own decimal mark (@data-decimalpoint).
///
/// Returns the elements that were changed. `restore_numbers` undoes the changes.
pub fn normalize_numbers(element: Element) -> Vec<Element> {
    let mut changed = Vec::new();
    normalize(element, &NumberStyle::from_prefs(), &mut changed);
    return changed;

    fn normalize<'m>(element: Element<'m>, style: &NumberStyle, changed: &mut Vec<Element<'m>>) {
        if matches!(as_str!(name(element)), "mstack" | "mlongdiv") {
            return;
        }
        if name(element) == "mn" {
            let text = crate::canonicalize::as_text(element).to_string();
            let new_text = style.normalize(&text);
            if new_text != text {
                element.set_attribute_value(WRITTEN_NUMBER, &text);
                element.set_text(&new_text);
                changed.push(element);
            }
            return;
        }
        for child in element.children() {
            if let ChildOfElement::Element(child) = child {
                normalize(child, style, changed);
            }
        }
    }
}

/// Undo the changes made by `normalize_numbers`
pub fn restore_numbers(changed: &[Element]) {
    for element in changed {
        if let Some(text) = element.attribute_value(WRITTEN_NUMBER) {
            element.set_text(as_str!(text));
        }
        element.remove_attribute(WRITTEN_NUMBER);
    }
}

pub fn speak_mathml(mathml: Element, nav_node_id: &str, nav_node_offset: usize) -> Result<String> {
    return speak_rules(&SPEECH_RULES, mathml, nav_node_id, nav_node_offset);
}

pub fn overview_mathml(mathml: Element, nav_node_id: &str, nav_node_offset: usize) -> Result<String> {
    return speak_rules(&OVERVIEW_RULES, mathml, nav_node_id, nav_node_offset);
}


fn intent_rules<'m>(rules: &'static std::thread::LocalKey<RefCell<SpeechRules>>, doc: Document<'m>, mathml: Element, nav_node_id: &'m str) -> Result<Element<'m>> {
    rules.with(|rules| {
        rules.borrow_mut().read_files()?;
        let rules = rules.borrow();
        // debug!("intent_rules:\n{}", mml_to_string(mathml));
        let should_set_literal_intent = rules.pref_manager.borrow().pref_to_string("SpeechStyle").as_str() == "LiteralSpeak";
        let original_intent = mathml.attribute_value("intent");
        if should_set_literal_intent {
            if let Some(ref intent) = original_intent {
                let intent = if intent.contains('(') {intent.replace('(', ":literal(")} else {intent.to_string() + ":literal"};
                mathml.set_attribute_value("intent", &intent);
            } else {
                mathml.set_attribute_value("intent", ":literal");
            };
        }
        let overlay = overlay_intents(mathml);
        let mut rules_with_context = SpeechRulesWithContext::new(&rules, doc, nav_node_id, 0);
        let intent =  rules_with_context.match_pattern::<Element<'m>>(mathml);
        drop(overlay);
        let intent = intent.context("Pattern match/replacement failure!")?;
        let answer = if name(intent) == "TEMP_NAME" {   // unneeded extra layer
            assert_eq!(intent.children().len(), 1);
            as_element(intent.children()[0])
        } else {
            intent
        };
        if should_set_literal_intent {
            if let Some(original_intent) = original_intent {
                mathml.set_attribute_value("intent", as_str!(original_intent));
            } else {
                mathml.remove_attribute("intent");
            }
        }
        return Ok(answer);
    })
}

/// Join words that the language contracts ("Contractions" in definitions.yaml), e.g., Spanish "de el" → "del".
/// The words usually come from different rules (a function says "de", its argument starts with "el"),
/// so this is done on the final speech. Only whole words separated by spaces are joined,
/// so a pause or a bookmark between them blocks it. Languages without "Contractions" don't change.
fn apply_contractions(speech: &str) -> String {
    return crate::definitions::SPEECH_DEFINITIONS.with(|definitions| {
        let definitions = definitions.borrow();
        let Some(contractions) = definitions.get_hashmap("Contractions") else {
            return speech.to_string();
        };
        let mut result = speech.to_string();
        for (from, to) in contractions.iter() {
            let words = from.split_whitespace().map(regex::escape).collect::<Vec<String>>();
            if let Ok(pattern) = Regex::new(&format!(r"\b{}\b", words.join(" +"))) {
                result = pattern.replace_all(&result, regex::NoExpand(to)).into_owned();
            }
        }
        return result;
    });
}

/// Speak the MathML
/// If 'nav_node_id' is not an empty string, then the element with that id will have [[...]] around it
fn speak_rules(rules: &'static std::thread::LocalKey<RefCell<SpeechRules>>, mathml: Element, nav_node_id: &str, nav_node_offset: usize) -> Result<String> {
    return rules.with(|rules| {
        rules.borrow_mut().read_files()?;
        let rules = rules.borrow();
        // debug!("speak_rules:\n{}", mml_to_string(mathml));
        let new_package = Package::new();
        let mut rules_with_context = SpeechRulesWithContext::new(&rules, new_package.as_document(), nav_node_id, nav_node_offset);
        rules_with_context.is_nav_node_made_by_intent = crate::navigate::get_node_made_by_intent(mathml, nav_node_id, nav_node_offset).is_some();
        let speech_string = nestable_speak_rules(& mut rules_with_context, mathml)?;

        let speech = rules.pref_manager.borrow().get_tts()
            .merge_pauses(remove_optional_indicators(
                &speech_string.replace(CONCAT_STRING, "")
                                   .replace(CONCAT_INDICATOR, "")
                                   .replace(POSTFIX_CONCAT_STRING, "")
                                   .replace(POSTFIX_CONCAT_INDICATOR, "")
                            )
            .trim_start().trim_end_matches([' ', ',', ';']));
        // something that says nothing (e.g., a blank carry in elementary math) leaves the spaces around it next to each other
        static EXTRA_SPACES: Lazy<Regex> = lazy_regex!(r" {2,}");
        return Ok( apply_contractions(&EXTRA_SPACES.replace_all(&speech, " ")) );
    });

    fn nestable_speak_rules<'c, 's:'c, 'm:'c>(rules_with_context: &mut SpeechRulesWithContext<'c, 's, 'm>, mathml: Element<'c>) -> Result<String> {
        let mut speech_string = rules_with_context.match_pattern::<String>(mathml)
                    .context("Pattern match/replacement failure!")?;
        // debug!("Speech string: {}", speech_string);
        // Note: [[...]] is added around a matching child, but if the "id" is on 'mathml', the whole string is used
        if !rules_with_context.nav_node_id.is_empty() {
            // See https://github.com/daisy/MathCAT/issues/174 for why we can just start the speech at the nav node
            let raw_intent_attr = mathml.attribute_value("data-intent-property");
            let intent_attr = raw_intent_attr.as_deref().unwrap_or_default();
            if let Some(start) = speech_string.find("[[") {
                match speech_string[start+2..].find("]]") {
                    None => bail!("Internal error: looking for '[[...]]' during navigation -- only found '[[' in '{}'", speech_string),
                    Some(end) => speech_string = speech_string[start+2..start+2+end].to_string(),
                }
            } else if !intent_attr.contains(":literal:") {
                // try again with LiteralSpeak -- some parts might have been elided in other SpeechStyles
                mathml.set_attribute_value("data-intent-property", (":literal:".to_string() + intent_attr).as_str());
                let speech = nestable_speak_rules(rules_with_context, mathml);
                mathml.set_attribute_value("data-intent-property", intent_attr);
                return speech;
            } else {
                bail!(NAV_NODE_SPEECH_NOT_FOUND); //  NAV_NODE_SPEECH_NOT_FOUND is tested for later
            }
        }
        return Ok(speech_string);
    }
}

/// Converts its argument to a string that can be used in a debugging message.
pub fn yaml_to_type(yaml: &Yaml) -> String {
    return match yaml {
        Yaml::Real(v)=> format!("real='{v:#}'"),
        Yaml::Integer(v)=> format!("integer='{v:#}'"),
        Yaml::String(v)=> format!("string='{v:#}'"),
        Yaml::Boolean(v)=> format!("boolean='{v:#}'"),
        Yaml::Array(v)=> match v.len() {
            0 => "array with no entries".to_string(),
            1 => format!("array with the entry: {}", yaml_to_type(&v[0])),
            _ => format!("array with {} entries. First entry: {}", v.len(), yaml_to_type(&v[0])),
        }
        Yaml::Hash(h)=> {
            let first_pair = 
                if h.is_empty() {
                    "no pairs".to_string()
                } else {
                    let (key, val) = h.iter().next().unwrap();
                    format!("({}, {})", yaml_to_type(key), yaml_to_type(val))
                };
            format!("dictionary with {} pair{}. A pair: {}", h.len(), if h.len()==1 {""} else {"s"}, first_pair)
        }
        Yaml::Alias(_)=> "Alias".to_string(),
        Yaml::Null=> "Null".to_string(),
        Yaml::BadValue=> "BadValue".to_string(),       
    }
}

fn yaml_type_err(yaml: &Yaml, str: &str) -> Error {
    anyhow!("Expected {}, found {}", str, yaml_to_type(yaml))
}


fn find_str<'a>(dict: &'a Yaml, key: &'a str) -> Option<&'a str> {
    return dict[key].as_str();
}

/// Returns the Yaml as a `Hash` or an error if it isn't.
pub fn as_hash_checked(value: &Yaml) -> Result<&Hash> {
    let result = value.as_hash();
    let result = result.ok_or_else(|| yaml_type_err(value, "hashmap"))?;
    return Ok( result );
}

/// Returns the Yaml as a `Vec` or an error if it isn't.
pub fn as_vec_checked(value: &Yaml) -> Result<&Vec<Yaml>> {
    let result = value.as_vec();
    let result = result.ok_or_else(|| yaml_type_err(value, "array"))?;
    return Ok( result );
}

/// Returns the Yaml as a `&str` or an error if it isn't.
pub fn as_str_checked(yaml: &Yaml) -> Result<&str> {
    return yaml.as_str().ok_or_else(|| yaml_type_err(yaml, "string"));
}


/// A bit of a hack to concatenate replacements (without a ' ').
/// The CONCAT_INDICATOR is added by a "ct:" (instead of 't:') in the speech rules
/// and checked for by the tts code.
pub const CONCAT_INDICATOR: &str = "\u{F8FE}";

// This is the pattern that needs to be matched (and deleted)
pub const CONCAT_STRING: &str = " \u{F8FE}";

// a similar hack to delete a space afterward
pub const POSTFIX_CONCAT_INDICATOR: &str = "\u{F8FF}";

// This is the pattern that needs to be matched (and deleted)
pub const POSTFIX_CONCAT_STRING: &str = "\u{F8FF} ";

// a similar hack to potentially delete (repetitive) optional replacements
// the OPTIONAL_INDICATOR is added by "ot:" before and after the optional string
const OPTIONAL_INDICATOR: &str  = "\u{F8FD}";
const OPTIONAL_INDICATOR_LEN: usize = OPTIONAL_INDICATOR.len();

pub fn remove_optional_indicators(str: &str) -> String {
    return str.replace(OPTIONAL_INDICATOR, "");
}

/// Given a string that should be Yaml, it calls `build_fn` with that string.
/// The build function/closure should process the Yaml as appropriate and capture any errors and write them to `std_err`.
/// The returned value should be a Vector containing the paths of all the files that were included.
pub fn compile_rule<F>(str: &str, mut build_fn: F) -> Result<Vec<PathBuf>> where
            F: FnMut(&Yaml) -> Result<Vec<PathBuf>> {
    let docs = YamlLoader::load_from_str(str);
    match docs {
        Err(e) => {
            bail!("Parse error!!: {}", e);
        },
        Ok(docs) => {
            if docs.len() != 1 {
                bail!("Didn't find rules!");
            }
            return build_fn(&docs[0]);
        }
    }
}

pub fn process_include<F>(current_file: &Path, new_file_name: &str, mut read_new_file: F) -> Result<Vec<PathBuf>>
                    where F: FnMut(&Path) -> Result<Vec<PathBuf>> {
    let parent_path = current_file.parent();
    if parent_path.is_none() {
        bail!("Internal error: {:?} is not a valid file name", current_file);
    }
    let mut new_file = match canonicalize_shim(parent_path.unwrap()) {
        Ok(path) => path,
        Err(e) => bail!("process_include: canonicalize failed for {} with message {}", parent_path.unwrap().display(), e),
    };

    // the referenced file might be in a directory that hasn't been zipped up -- find the dir and call the unzip function
    for unzip_dir in new_file.ancestors() {
        if unzip_dir.ends_with("Rules") {
            break;      // nothing to unzip
        }
        if unzip_dir.ends_with("Languages") || unzip_dir.ends_with("Braille") {
            // get the subdir ...Rules/Braille/en/...
            // could have ...Rules/Braille/definitions.yaml, so 'next()' doesn't exist in this case, but the file wasn't zipped up
            if let Some(subdir) = new_file.strip_prefix(unzip_dir).unwrap().iter().next() {
                let default_lang = if unzip_dir.ends_with("Languages") {"en"} else {"UEB"};
                PreferenceManager::unzip_files(unzip_dir, subdir.to_str().unwrap(), Some(default_lang)).unwrap_or_default();
            }
        }
    }
    new_file.push(new_file_name);
    info!("...processing include: {new_file_name}...");
    let new_file = match crate::shim_filesystem::canonicalize_shim(new_file.as_path()) {
        Ok(buf) => buf,
        Err(msg) => bail!("-include: constructed file name '{}' causes error '{}'",
                                 new_file.to_str().unwrap(), msg),
    };

    let mut included_files = read_new_file(new_file.as_path())?;
    let mut files_read = vec![new_file];
    files_read.append(&mut included_files);
    return Ok(files_read);
}

/// As the name says, TreeOrString is either a Tree (Element) or a String
/// It is used to share code during pattern matching
pub trait TreeOrString<'c, 'm:'c, T: Debug> : Debug {
    fn from_element(e: Element<'m>) -> Result<T>;
    fn from_string(s: String, doc: Document<'m>) -> Result<T>;
    fn replace_tts<'s:'c, 'r>(tts: &TTS, command: &TTSCommandRule, prefs: &PreferenceManager, rules_with_context: &'r mut SpeechRulesWithContext<'c, 's,'m>, mathml: Element<'c>) -> Result<T>;
    fn replace<'s:'c, 'r>(ra: &ReplacementArray, rules_with_context: &'r mut SpeechRulesWithContext<'c, 's,'m>, mathml: Element<'c>) -> Result<T>;
    fn replace_nodes<'s:'c, 'r>(rules: &'r mut SpeechRulesWithContext<'c, 's,'m>, nodes: Vec<Node<'c>>, mathml: Element<'c>) -> Result<T>;
    fn highlight_braille(braille: T, highlight_style: String) -> T;
    fn mark_nav_speech(speech: T) -> T;
    /// Sanitize xpath-derived literal text before it becomes speech (not used for intent/braille trees).
    fn sanitize_xpath_string(s: String, _rules_with_context: &SpeechRulesWithContext<'c, '_, 'm>) -> String {
        return s;
    }
}

impl<'c, 'm:'c> TreeOrString<'c, 'm, String> for String {
    fn from_element(_e: Element<'m>) -> Result<String> {
         bail!("from_element not allowed for strings");
    }

    fn from_string(s: String, _doc: Document<'m>) -> Result<String> {
        return Ok(s);
    }

    fn replace_tts<'s:'c, 'r>(tts: &TTS, command: &TTSCommandRule, prefs: &PreferenceManager, rules_with_context: &'r mut SpeechRulesWithContext<'c, 's,'m>, mathml: Element<'c>) -> Result<String> {
        return tts.replace_string(command, prefs, rules_with_context, mathml);
    }

    fn replace<'s:'c, 'r>(ra: &ReplacementArray, rules_with_context: &'r mut SpeechRulesWithContext<'c, 's,'m>, mathml: Element<'c>) -> Result<String> {
        return ra.replace_array_string(rules_with_context, mathml);
    }

    fn replace_nodes<'s:'c, 'r>(rules: &'r mut SpeechRulesWithContext<'c, 's,'m>, nodes: Vec<Node<'c>>, mathml: Element<'c>) -> Result<String> {
        return rules.replace_nodes_string(nodes, mathml);
    }

    fn highlight_braille(braille: String, highlight_style: String) -> String {
        return SpeechRulesWithContext::highlight_braille_string(braille, highlight_style);
    }

    fn mark_nav_speech(speech: String) -> String {
        return SpeechRulesWithContext::mark_nav_speech(speech);
    }

    // SSML/SAPI escaping is applied in replace_chars; xpath literals go through that path.
}

impl<'c, 'm:'c> TreeOrString<'c, 'm, Element<'m>> for Element<'m> {
    fn from_element(e: Element<'m>) -> Result<Element<'m>> {
         return Ok(e);
    }

    fn from_string(s: String, doc: Document<'m>) -> Result<Element<'m>> {
        // FIX: is 'mi' really ok?  Don't want to use TEMP_NAME because this name needs to move to the outside world
        let leaf = create_mathml_element(&doc, "mi");
        leaf.set_text(&s);
        return Ok(leaf);
}

    fn replace_tts<'s:'c, 'r>(_tts: &TTS, _command: &TTSCommandRule, _prefs: &PreferenceManager, _rules_with_context: &'r mut SpeechRulesWithContext<'c, 's,'m>, _mathml: Element<'c>) -> Result<Element<'m>> {
        bail!("Internal error: applying a TTS rule to a tree");
    }

    fn replace<'s:'c, 'r>(ra: &ReplacementArray, rules_with_context: &'r mut SpeechRulesWithContext<'c, 's,'m>, mathml: Element<'c>) -> Result<Element<'m>> {
        return ra.replace_array_tree(rules_with_context, mathml);
    }

    fn replace_nodes<'s:'c, 'r>(rules: &'r mut SpeechRulesWithContext<'c, 's,'m>, nodes: Vec<Node<'c>>, mathml: Element<'c>) -> Result<Element<'m>> {
        return rules.replace_nodes_tree(nodes, mathml);
    }

    fn highlight_braille(_braille: Element<'c>, _highlight_style: String) -> Element<'m> {
        panic!("Internal error: highlight_braille called on a tree");
    }

    fn mark_nav_speech(_speech: Element<'c>) -> Element<'m> {
        panic!("Internal error: mark_nav_speech called on a tree");
    }
}

/// 'Replacement' is an enum that contains all the potential replacement types/structs
/// Hence there are fields 'Test' ("test:"), 'Text" ("t:"), "XPath", etc
#[derive(Debug, Clone)]
#[allow(clippy::upper_case_acronyms)]
enum Replacement {
    // Note: all of these are pointer types
    Text(String),
    XPath(MyXPath),
    Intent(Box<Intent>),
    Test(Box<TestArray>),
    TTS(Box<TTSCommandRule>),
    With(Box<With>),
    SetVariables(Box<SetVariables>),
    Insert(Box<InsertChildren>),
    Translate(TranslateExpression),
    Phrase(Box<Phrase>),
    /// Special-case for `mmultiscripts`: process base, then each pre/post script pair (#234).
    Mmultiscripts(Box<MmultiscriptsReplacement>),
}

impl fmt::Display for Replacement {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        return write!(f, "{}",
            match self {
                Replacement::Test(c) => c.to_string(),
                Replacement::Text(t) => format!("t: \"{t}\""),
                Replacement::XPath(x) => x.to_string(),
                Replacement::Intent(i) => i.to_string(),
                Replacement::TTS(t) => t.to_string(),
                Replacement::With(w) => w.to_string(),
                Replacement::SetVariables(v) => v.to_string(),
                Replacement::Insert(ic) => ic.to_string(),
                Replacement::Translate(x) => x.to_string(),
                Replacement::Phrase(p) => p.to_string(),
                Replacement::Mmultiscripts(m) => m.to_string(),
            }
        );
    }
}

impl Replacement {   
    fn build(replacement: &Yaml) -> Result<Replacement> {
        // Replacement -- single key/value (see below for allowed values)
        let Some(dictionary) = replacement.as_hash() else {
            bail!("  expected a key/value pair. Found {}.",  yaml_to_string(replacement, 0));
        };
        if dictionary.is_empty() { 
            bail!("No key/value pairs found for key 'replace'.\n\
                Suggestion: are the following lines indented properly?");
        }
        if dictionary.len() > 1 { 
            bail!("Should only be one key/value pair for the replacement.\n    \
                    Suggestion: are the following lines indented properly?\n    \
                    The key/value pairs found are\n{}", yaml_to_string(replacement, 2));
        }

        // get the single value
        let (key, value) = dictionary.iter().next().unwrap();
        let key = key.as_str().ok_or_else(|| anyhow!("replacement key(e.g, 't') is not a string"))?;
        match key {
            "t" | "T" => {
                return Ok( Replacement::Text( as_str_checked(value)?.to_string() ) );
            },
            "ct" | "CT" => {
                return Ok( Replacement::Text( CONCAT_INDICATOR.to_string() + as_str_checked(value)? ) );
            },
            "tc" | "TC" => {
                return Ok( Replacement::Text( as_str_checked(value)?.to_string() + POSTFIX_CONCAT_INDICATOR ) );
            },
            "ot" | "OT" => {
                let text = as_str_checked(value)?;
                if text.trim().is_empty() {
                    return Ok( Replacement::Text( text.to_string() ) );
                }
                return Ok( Replacement::Text( OPTIONAL_INDICATOR.to_string() + text + OPTIONAL_INDICATOR ) );
            },
            "x" => {
                return Ok( Replacement::XPath( MyXPath::build(value)
                    .context("while trying to evaluate value of 'x:'")? ) );
            },
            "pause" | "rate" | "pitch" | "volume" | "audio" | "gender" | "voice" | "spell" | "SPELL" | "bookmark" | "pronounce" | "PRONOUNCE" => {
                return Ok( Replacement::TTS( TTS::build(&key.to_ascii_lowercase(), value)? ) );
            },
            "intent" => {
                return Ok( Replacement::Intent( Intent::build(value)? ) );
            },
            "test" => {
                return Ok( Replacement::Test( Box::new( TestArray::build(value)? ) ) );
            },
            "with" => {
                return Ok( Replacement::With( With::build(value)? ) );
            },
            "set_variables" => {
                return Ok( Replacement::SetVariables( SetVariables::build(value)? ) );
            },
            "insert" => {
                return Ok( Replacement::Insert( InsertChildren::build(value)? ) );
            },
            "translate" => {
                return Ok( Replacement::Translate( TranslateExpression::build(value)
                    .context("while trying to evaluate value of 'speak:'")? ) );
            },
            "phrase" => {
                return Ok( Replacement::Phrase( Phrase::build(value).context("'phrase:'")? ) );
            },
            "mmultiscripts" => {
                return Ok( Replacement::Mmultiscripts( MmultiscriptsReplacement::build(value)? ) );
            },
            _ => {
                bail!("Unknown 'replace' command ({}) with value: {}", key, yaml_to_string(value, 0));
            }
        }
    }
}

// structure used when "insert:" is encountered in a rule
// the 'replacements' are inserted between each node in the 'xpath'
#[derive(Debug, Clone)]
struct InsertChildren {
    xpath: MyXPath,                     // the replacement nodes
    replacements: ReplacementArray,     // what is inserted between each node
}

#[cfg_attr(coverage, coverage(off))]
impl fmt::Display for InsertChildren {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        return write!(f, "InsertChildren:\n  nodes {}\n  replacements {}", self.xpath, self.replacements);
    }
}


impl InsertChildren {
    fn build(insert: &Yaml) -> Result<Box<InsertChildren>> {
        // 'insert:' -- 'nodes': xxx 'replace': xxx
        if insert.as_hash().is_none() {
            bail!("'insert' value should be a dictionary with keys 'nodes' and 'replace'. Found {}", yaml_to_string(insert, 0));
        }
        let nodes = &insert["nodes"];
        if nodes.is_badvalue() { 
            bail!("Missing 'nodes' as part of 'insert'.\n    \
                  Suggestion: add 'nodes:' or if present, indent so it is contained in 'insert'");
        }
        let nodes = as_str_checked(nodes)?;
        let replace = &insert["replace"];
        if replace.is_badvalue() { 
            bail!("Missing 'replace' as part of 'insert'.\n    \
                  Suggestion: add 'replace:' or if present, indent so it is contained in 'insert'");
        }
        return Ok( Box::new( InsertChildren {
            xpath: MyXPath::new(nodes.to_string())?,
            replacements: ReplacementArray::build(replace).context("'replace:'")?,
        } ) );
    }
    
    // It would be most efficient to do an xpath eval, get the nodes (type: NodeSet) and then intersperse the node_replace()
    //   calls with replacements for the ReplacementArray parts. But that causes problems with the "pause: auto" calculation because
    //   the replacements are segmented (can't look to neighbors for the calculation there)
    // An alternative is to introduce another Replacement enum value, but that's a lot of complication for not that much
    //    gain (and Node's have contagious lifetimes)
    // The solution adopted is to find out the number of nodes and build up MyXPaths with each node selected (e.g, "*" => "*[3]")
    //    and put those nodes into a flat ReplacementArray and then do a standard replace on that.
    //    This is slower than the alternatives, but reuses a bunch of code and hence is less complicated.
    #[inline(never)]     // see MAX_CANONICAL_DEPTH
    fn replace<'c, 's:'c, 'm: 'c, T:TreeOrString<'c, 'm, T>>(&self, rules_with_context: &mut SpeechRulesWithContext<'c, 's,'m>, mathml: Element<'c>) -> Result<T> {
        return self.expand(rules_with_context, mathml)?.replace(rules_with_context, mathml);
    }

    /// Returns the flat array of replacements described above
    #[inline(never)]     // see MAX_CANONICAL_DEPTH
    fn expand<'c, 's:'c, 'm: 'c>(&self, rules_with_context: &mut SpeechRulesWithContext<'c, 's,'m>, mathml: Element<'c>) -> Result<ReplacementArray> {
        let result = self.xpath.evaluate(&rules_with_context.context_stack.base, mathml)
                .with_context(||format!("in '{}' replacing after pattern match", self.xpath.rc.string) )?;
        match result {
            Value::Nodeset(nodes) => {
                if nodes.size() == 0 {
                    bail!("During replacement, no matching element found");
                };
                let nodes = nodes.document_order();
                let n_nodes = nodes.len();
                let mut expanded_result = Vec::with_capacity(n_nodes + (n_nodes+1)*self.replacements.replacements.len());
                expanded_result.push(
                    Replacement::XPath(
                        MyXPath::new(format!("{}[{}]", self.xpath.rc.string , 1))?
                    )
                );
                for i in 2..n_nodes+1 {
                    // Make the 1-based index of the following child available to separators (e.g. arity glue).
                    expanded_result.push(Replacement::SetVariables(Box::new(SetVariables {
                        variables: VariableDefinitions::from_literal_number("InsertIndex", i as f64)?,
                    })));
                    expanded_result.extend_from_slice(&self.replacements.replacements);
                    expanded_result.push(
                        Replacement::XPath(
                            MyXPath::new(format!("{}[{}]", self.xpath.rc.string , i))?
                        )
                    );
                }
                return Ok( ReplacementArray{ replacements: expanded_result } );
            },

            // FIX: should the options be errors???
            Value::String(t) => { return Ok( text(rules_with_context.replace_chars(&t, mathml)?) ); },
            Value::Number(num)  => { return Ok( text(num.to_string()) ); },
            Value::Boolean(b)  => { return Ok( text(b.to_string()) ); },          // FIX: is this right???
        }

        fn text(string: String) -> ReplacementArray {
            return ReplacementArray{ replacements: vec![Replacement::Text(string)] };
        }
    }    
}

/// Replacement used when `mmultiscripts:` is encountered in a rule (issue #234).
/// Requires `process-order` listing `base`, `prescripts`, and `postscripts` exactly once
/// (speech typically `[base, prescripts, postscripts]`; most braille `[prescripts, base, postscripts]`).
/// Within each script phase, pairs run sub then super.
/// For each pair, `$Subscript`, `$Superscript`, and `$ScriptIndex` (1-based) are defined.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MmultiscriptsPhase {
    Base,
    Prescripts,
    Postscripts,
}

#[derive(Debug, Clone)]
struct MmultiscriptsReplacement {
    process_order: [MmultiscriptsPhase; 3],
    base: ReplacementArray,
    prescript_sub: ReplacementArray,
    prescript_super: ReplacementArray,
    postscript_sub: ReplacementArray,
    postscript_super: ReplacementArray,
}

#[cfg_attr(coverage, coverage(off))]
impl fmt::Display for MmultiscriptsReplacement {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let order = self.process_order.iter().map(|p| match p {
            MmultiscriptsPhase::Base => "base",
            MmultiscriptsPhase::Prescripts => "prescripts",
            MmultiscriptsPhase::Postscripts => "postscripts",
        }).collect::<Vec<_>>().join(", ");
        return write!(f,
            "mmultiscripts:\n  process-order: [{order}]\n  base: {}\n  prescript-sub: {}\n  \
             prescript-super: {}\n  postscript-sub: {}\n  postscript-super: {}",
            self.base, self.prescript_sub, self.prescript_super, self.postscript_sub, self.postscript_super);
    }
}

impl MmultiscriptsReplacement {
    fn build(dict: &Yaml) -> Result<Box<MmultiscriptsReplacement>> {
        if dict.as_hash().is_none() {
            bail!("'mmultiscripts' value should be a dictionary with keys 'process-order', 'base', \
                   'prescript-sub', 'prescript-super', 'postscript-sub', and 'postscript-super'");
        }
        return Ok( Box::new( MmultiscriptsReplacement {
            process_order: Self::build_process_order(dict)?,
            base: Self::optional_replacements(dict, "base")?,
            prescript_sub: Self::optional_replacements(dict, "prescript-sub")?,
            prescript_super: Self::optional_replacements(dict, "prescript-super")?,
            postscript_sub: Self::optional_replacements(dict, "postscript-sub")?,
            postscript_super: Self::optional_replacements(dict, "postscript-super")?,
        } ) );
    }

    fn build_process_order(dict: &Yaml) -> Result<[MmultiscriptsPhase; 3]> {
        let value = &dict["process-order"];
        if value.is_badvalue() {
            bail!("mmultiscripts requires 'process-order: [base, prescripts, postscripts]' \
                   (or another permutation of those three phases)");
        }
        let Some(items) = value.as_vec() else {
            bail!("mmultiscripts 'process-order' must be an array of three phase names \
                   (base, prescripts, postscripts); found {}", yaml_to_string(value, 0));
        };
        if items.len() != 3 {
            bail!("mmultiscripts 'process-order' must list exactly three phases; found {}", items.len());
        }
        let mut seen_base = false;
        let mut seen_pre = false;
        let mut seen_post = false;
        let mut order = [MmultiscriptsPhase::Base; 3];
        for (i, item) in items.iter().enumerate() {
            let name = as_str_checked(item)
                .with_context(|| format!("mmultiscripts 'process-order' entry #{}", i + 1))?;
            let phase = match name {
                "base" => {
                    if seen_base {
                        bail!("mmultiscripts 'process-order' lists 'base' more than once");
                    }
                    seen_base = true;
                    MmultiscriptsPhase::Base
                },
                "prescripts" => {
                    if seen_pre {
                        bail!("mmultiscripts 'process-order' lists 'prescripts' more than once");
                    }
                    seen_pre = true;
                    MmultiscriptsPhase::Prescripts
                },
                "postscripts" => {
                    if seen_post {
                        bail!("mmultiscripts 'process-order' lists 'postscripts' more than once");
                    }
                    seen_post = true;
                    MmultiscriptsPhase::Postscripts
                },
                _ => bail!("mmultiscripts 'process-order' unknown phase '{name}'; \
                           expected base, prescripts, or postscripts"),
            };
            order[i] = phase;
        }
        if !(seen_base && seen_pre && seen_post) {
            bail!("mmultiscripts 'process-order' must include base, prescripts, and postscripts exactly once");
        }
        return Ok(order);
    }

    fn optional_replacements(dict: &Yaml, key: &str) -> Result<ReplacementArray> {
        let value = &dict[key];
        if value.is_badvalue() {
            return Ok( ReplacementArray::build_empty() );
        }
        return ReplacementArray::build(value)
            .with_context(|| format!("mmultiscripts '{key}'"));
    }

    /// Collect 1-based child indices for each (sub, super) pair of postscripts and of prescripts.
    #[allow(clippy::type_complexity)]  // adding extra typing is noise
    fn collect_script_pairs(mathml: Element) -> Result<(Vec<(usize, usize)>, Vec<(usize, usize)>)> {
        let children = mathml_element_children(mathml);
        if children.is_empty() {
            bail!("mmultiscripts has no children");
        }
        // children[0] is the base; walk the rest looking for <mprescripts/>
        let mut i = 1;
        let mut postscripts = Vec::new();
        while i < children.len() {
            if as_str!(name(children[i])) == "mprescripts" {
                i += 1;
                break;
            }
            if i + 1 >= children.len() {
                break; // unpaired trailing child -- ignore (matches prior xpath logic)
            }
            postscripts.push((i + 1, i + 2)); // convert to 1-based positions for *[n]
            i += 2;
        }
        let mut prescripts = Vec::new();
        while i + 1 < children.len() {
            prescripts.push((i + 1, i + 2));
            i += 2;
        }
        return Ok( (postscripts, prescripts) );
    }

    fn pair_with(sub_idx: usize, super_idx: usize, script_index: usize,
                 sub_reps: &ReplacementArray, super_reps: &ReplacementArray) -> Result<Replacement> {
        let mut variables = VariableDefinitions::new(3);
        variables.push(VariableDefinition {
            name: "Subscript".to_string(),
            value: MyXPath::new(format!("*[{sub_idx}]"))?,
        });
        variables.push(VariableDefinition {
            name: "Superscript".to_string(),
            value: MyXPath::new(format!("*[{super_idx}]"))?,
        });
        variables.push(VariableDefinition {
            name: "ScriptIndex".to_string(),
            value: MyXPath::new(script_index.to_string())?,
        });
        let mut replacements = Vec::with_capacity(sub_reps.replacements.len() + super_reps.replacements.len());
        replacements.extend_from_slice(&sub_reps.replacements);
        replacements.extend_from_slice(&super_reps.replacements);
        return Ok( Replacement::With(Box::new(With {
            variables,
            replacements: ReplacementArray { replacements },
        })) );
    }

    fn append_script_pairs(expanded: &mut Vec<Replacement>,
                           pairs: &[(usize, usize)],
                           sub_reps: &ReplacementArray,
                           super_reps: &ReplacementArray) -> Result<()> {
        for (i, &(sub_idx, super_idx)) in pairs.iter().enumerate() {
            expanded.push( Self::pair_with(sub_idx, super_idx, i + 1, sub_reps, super_reps)? );
        }
        return Ok(());
    }

    #[inline(never)]     // see MAX_CANONICAL_DEPTH
    fn replace<'c, 's:'c, 'm: 'c, T:TreeOrString<'c, 'm, T>>(&self, rules_with_context: &mut SpeechRulesWithContext<'c, 's,'m>, mathml: Element<'c>) -> Result<T> {
        let (postscripts, prescripts) = Self::collect_script_pairs(mathml)?;
        let mut expanded = Vec::with_capacity(
            self.base.replacements.len() + 2 * (prescripts.len() + postscripts.len())
        );
        for phase in self.process_order {
            match phase {
                MmultiscriptsPhase::Base => {
                    expanded.extend_from_slice(&self.base.replacements);
                },
                MmultiscriptsPhase::Prescripts => {
                    Self::append_script_pairs(&mut expanded, &prescripts, &self.prescript_sub, &self.prescript_super)?;
                },
                MmultiscriptsPhase::Postscripts => {
                    Self::append_script_pairs(&mut expanded, &postscripts, &self.postscript_sub, &self.postscript_super)?;
                },
            }
        }
        return ReplacementArray { replacements: expanded }.replace(rules_with_context, mathml);
    }
}


static ATTR_NAME_VALUE: Lazy<Regex> = lazy_regex!(
    // match name='value', where name is sort of an NCNAME (see CONCEPT_OR_LITERAL in infer_intent.rs)
    // The quotes can be either single or double quotes
    r#"(?P<name>[^\s\u{0}-\u{40}\[\\\]^`\u{7B}-\u{BF}][^\s\u{0}-\u{2C}/:;<=>?@\[\\\]^`\u{7B}-\u{BF}]*)\s*=\s*('(?P<value>[^']+)'|"(?P<dqvalue>[^"]+)")"#
);

// structure used when "intent:" is encountered in a rule
// the name is either a string or an xpath that needs evaluation. 99% of the time it is a string
#[derive(Debug, Clone)]
struct Intent {
    name: Option<String>,           // name of node
    xpath: Option<MyXPath>,         // alternative to directly using the string
    attrs: String,                  // optional attrs -- format "attr1='val1' [attr2='val2'...]"
    children: ReplacementArray,     // children of node
}

impl fmt::Display for Intent {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let name = if let Some(name) = &self.name {
            name.to_string()
        } else {
            self.xpath.as_ref().unwrap().to_string()
        };
        return write!(f, "intent: {}: {},  attrs='{}'>\n      children: {}",
                        if self.name.is_some() {"name"} else {"xpath-name"}, name,
                        self.attrs,
                        self.children);
    }
}

impl Intent {
    fn build(yaml_dict: &Yaml) -> Result<Box<Intent>> {
        // 'intent:' -- 'name': xxx 'children': xxx
        if yaml_dict.as_hash().is_none() {
            bail!("Array found for contents of 'intent' -- should be dictionary with keys 'name' and 'children'")
        }
        let name = &yaml_dict["name"];
        let xpath_name = &yaml_dict["xpath-name"];
        if name.is_badvalue() && xpath_name.is_badvalue(){ 
            bail!("Missing 'name' or 'xpath-name' as part of 'intent'.\n    \
                  Suggestion: add 'name:' or if present, indent so it is contained in 'intent'");
        }
        let attrs = &yaml_dict["attrs"];
        let replace = &yaml_dict["children"];
        if replace.is_badvalue() {
            bail!("Missing 'children' as part of 'intent'.\n    \
                  Suggestion: add 'children:' or if present, indent so it is contained in 'intent'");
        }
        return Ok( Box::new( Intent {
            name: if name.is_badvalue() {None} else {Some(as_str_checked(name).context("'name'")?.to_string())},
            xpath: if xpath_name.is_badvalue() {None} else {Some(MyXPath::build(xpath_name).context("'intent'")?)},
            attrs: if attrs.is_badvalue() {"".to_string()} else {as_str_checked(attrs).context("'attrs'")?.to_string()},
            children: ReplacementArray::build(replace).context("'children:'")?,
        } ) );
    }
        
    #[inline(never)]     // see MAX_CANONICAL_DEPTH
    fn replace<'c, 's:'c, 'm: 'c, T:TreeOrString<'c, 'm, T>>(&self, rules_with_context: &mut SpeechRulesWithContext<'c, 's,'m>, mathml: Element<'c>) -> Result<T> {
        let result = self.children.replace::<Element<'m>>(rules_with_context, mathml)
                    .context("replacing inside 'intent'")?;
        let mut result = lift_children(result);
        // If all there is is literal text, 'result' is renamed below, so its text becomes the text of the new element (as with 'x: "text()"')
        if name(result) != "TEMP_NAME" && name(result) != "Unknown" && !is_literal_text(result) {
            // this case happens when you have an 'intent' replacement as a direct child of an 'intent' replacement
            let temp = create_mathml_element(&result.document(), "TEMP_NAME");
            temp.append_child(result);
            result = temp;
        }
        if let Some(intent_name) = &self.name {
            result.set_attribute_value(MATHML_FROM_NAME_ATTR, as_str!(name(mathml)));
            set_mathml_name(result, intent_name.as_str());
        }
        if let Some(my_xpath) = &self.xpath{    // self.xpath_name must be != None
            let xpath_value = my_xpath.evaluate(rules_with_context.get_context(), mathml)?;
            match xpath_value {
                Value::String(intent_name) => {
                    result.set_attribute_value(MATHML_FROM_NAME_ATTR, as_str!(name(mathml)));
                    set_mathml_name(result, intent_name.as_str())
                },
                _ => bail!("'xpath-name' value '{}' was not a string", my_xpath),
            }
        }
        if self.name.is_none() && self.xpath.is_none() {
            bail!("Intent::replace: internal error -- neither 'name' nor 'xpath' is set");
        };
        
        for attr in mathml.attributes() {
            result.set_attribute_value(as_qname!(attr.name()), as_str!(attr.value()));
        }

        // can't test against name == "math" because intent might a new element
        if mathml.parent().is_some() && mathml.parent().unwrap().element().is_some() &&
           result.attribute_value("id") == crate::canonicalize::get_parent(mathml).attribute_value("id") {
            // avoid duplicate ids -- it's a bug if it does, but this helps in that case
            result.remove_attribute("id");
        }

        if !self.attrs.is_empty() {
            // debug!("MathML after children, before attr processing:\n{}", mml_to_string(mathml));
            // debug!("Result after children, before attr processing:\n{}", mml_to_string(result));
            // debug!("Intent::replace attrs = \"{}\"", &self.attrs);
            for cap in ATTR_NAME_VALUE.captures_iter(&self.attrs) {
                let matched_value = if cap["value"].is_empty() {&cap["dqvalue"]} else {&cap["value"]};
                let value_as_xpath = MyXPath::new(matched_value.to_string()).context("attr value inside 'intent'")?;
                let value = value_as_xpath.evaluate(rules_with_context.get_context(), result)
                        .context("attr xpath evaluation value inside 'intent'")?;
                let mut value = value.into_string();
                if &cap["name"] == INTENT_PROPERTY {
                    value = simplify_fixity_properties(&value);
                }
                // debug!("Intent::replace match\n  name={}\n  value={}\n  xpath value={}", &cap["name"], &cap["value"], &value);
                if &cap["name"] == INTENT_PROPERTY && value == ":" {
                    // should have been an empty string, so remove the attribute
                    result.remove_attribute(INTENT_PROPERTY);
                } else {
                    result.set_attribute_value(&cap["name"], &value);
                }
            };
        }

        // debug!("Result from 'intent:'\n{}", mml_to_string(result));
        return T::from_element(result);


        /// Returns true if `result` is the 'mi' that `from_string` creates for literal text (e.g., 't: "-"').
        /// An 'mi' that an 'intent' replacement creates always has MATHML_FROM_NAME_ATTR.
        fn is_literal_text(result: Element) -> bool {
            return name(result) == "mi" && result.attribute(MATHML_FROM_NAME_ATTR).is_none();
        }

        /// "lift" up the children any "TEMP_NAME" child -- could short circuit when only one child
        ///
        /// TEMP_NAME is only ever a transport wrapper created by `replace_nodes_tree`, so wrappers can nest:
        /// a rule whose replacement is a bare `x:` (e.g., the mrow 'matrix' rule returns `x: "*[2]"`) yields
        /// TEMP_NAME(matrix), and the parent intent's `x: "*[1]"` wraps that again. Lifting only one level left
        /// `power(TEMP_NAME(matrix), 2)`, spoken as "TEMP NAME of the 2 by 2 matrix ... squared" (issue #762).
        /// Nested wrappers whose children are all elements are flattened; a leaf wrapper (text from a Text or
        /// Attribute node) is only unwrapped when it is a direct child, matching the previous behavior.
        fn lift_children(result: Element) -> Element {
            // debug!("lift_children:\n{}", mml_to_string(result));
            // most likely there will be the same number of new children as result has, but there could be more
            let mut new_children = Vec::with_capacity(2*result.children().len());
            for child_of_element in result.children() {
                push_lifted(child_of_element, &mut new_children, true);
            }
            result.replace_children(new_children);
            return result;

            fn push_lifted<'a>(child_of_element: ChildOfElement<'a>, new_children: &mut Vec<ChildOfElement<'a>>, is_direct_child: bool) {
                if let ChildOfElement::Element(child) = child_of_element && name(child) == "TEMP_NAME" {
                    let grandchildren = child.children();
                    let is_leaf_wrapper = grandchildren.iter().any(|gc| matches!(gc, ChildOfElement::Text(_)));
                    if is_direct_child || !is_leaf_wrapper {
                    	for grandchild in grandchildren {
                            push_lifted(grandchild, new_children, false);
                    	}
                        return;
                    }
                }
                new_children.push(child_of_element);
            }
        }
    }    
}

// structure used when "with:" is encountered in a rule
// the variables are placed on (and later) popped of a variable stack before/after the replacement
#[derive(Debug, Clone)]
struct With {
    variables: VariableDefinitions,     // variables and values
    replacements: ReplacementArray,     // what to do with these vars
}

#[cfg_attr(coverage, coverage(off))]
impl fmt::Display for With {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        return write!(f, "with:\n      variables: {}\n      replace: {}", self.variables, self.replacements);
    }
}


impl With {
    fn build(vars_replacements: &Yaml) -> Result<Box<With>> {
        // 'with:' -- 'variables': xxx 'replace': xxx
        if vars_replacements.as_hash().is_none() {
            bail!("Array found for contents of 'with' -- should be dictionary with keys 'variables' and 'replace'")
        }
        let var_defs = &vars_replacements["variables"];
        if var_defs.is_badvalue() { 
            bail!("Missing 'variables' as part of 'with'.\n    \
                  Suggestion: add 'variables:' or if present, indent so it is contained in 'with'");
        }
        let replace = &vars_replacements["replace"];
        if replace.is_badvalue() { 
            bail!("Missing 'replace' as part of 'with'.\n    \
                  Suggestion: add 'replace:' or if present, indent so it is contained in 'with'");
        }
        return Ok( Box::new( With {
            variables: VariableDefinitions::build(var_defs).context("'variables'")?,
            replacements: ReplacementArray::build(replace).context("'replace:'")?,
        } ) );
    }

    #[inline(never)]     // see MAX_CANONICAL_DEPTH
    fn replace<'c, 's:'c, 'm: 'c, T:TreeOrString<'c, 'm, T>>(&self, rules_with_context: &mut SpeechRulesWithContext<'c, 's,'m>, mathml: Element<'c>) -> Result<T> {
        rules_with_context.context_stack.push(self.variables.clone(), mathml)?;
        let result = self.replacements.replace(rules_with_context, mathml)
                    .context("replacing inside 'with'")?;
        rules_with_context.context_stack.pop();
        return Ok( result );
    }    
}

// structure used when "set_variables:" is encountered in a rule
// the variables are global and are placed in the base context and never popped off
#[derive(Debug, Clone)]
struct SetVariables {
    variables: VariableDefinitions,     // variables and values
}

#[cfg_attr(coverage, coverage(off))]
impl fmt::Display for SetVariables {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        return write!(f, "SetVariables: variables {}", self.variables);
    }
}


impl SetVariables {
    fn build(vars: &Yaml) -> Result<Box<SetVariables>> {
        // 'set_variables:' -- 'variables': xxx (array)
        if vars.as_vec().is_none() {
            bail!("'set_variables' -- should be an array of variable name, xpath value");
        }
        return Ok( Box::new( SetVariables {
            variables: VariableDefinitions::build(vars).context("'set_variables'")?
        } ) );
    }
        
    #[inline(never)]     // see MAX_CANONICAL_DEPTH
    fn replace<'c, 's:'c, 'm: 'c, T:TreeOrString<'c, 'm, T>>(&self, rules_with_context: &mut SpeechRulesWithContext<'c, 's,'m>, mathml: Element<'c>) -> Result<T> {
        rules_with_context.context_stack.set_globals(self.variables.clone(), mathml)?;
        return T::from_string( "".to_string(), rules_with_context.doc );
    }    
}


/// Allow speech of an expression in the middle of a rule (used by "WhereAmI" for navigation)
#[derive(Debug, Clone)]
struct TranslateExpression {
    xpath: MyXPath,     // variables and values
}

#[cfg_attr(coverage, coverage(off))]
impl fmt::Display for TranslateExpression {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        return write!(f, "speak: {}", self.xpath);
    }
}


impl TranslateExpression {
    fn build(vars: &Yaml) -> Result<TranslateExpression> {
        // 'translate:' -- xpath (should evaluate to an id)
        return Ok( TranslateExpression { xpath: MyXPath::build(vars).context("'translate'")? } );
    }
        
    #[inline(never)]     // see MAX_CANONICAL_DEPTH
    fn replace<'c, 's:'c, 'm:'c, T:TreeOrString<'c, 'm, T>>(&self, rules_with_context: &mut SpeechRulesWithContext<'c, 's,'m>, mathml: Element<'c>) -> Result<T> {
        if self.xpath.rc.string.starts_with('@') {
            let xpath_value = self.xpath.evaluate(rules_with_context.get_context(), mathml)?;
            let id = match xpath_value {
                Value::String(s) => Some(s),
                Value::Nodeset(nodes) => {
                    if nodes.size() == 1 {
                        nodes.document_order_first().unwrap().attribute().map(|attr| attr.value().to_string())
                    } else {
                        None
                    }
                },
                _ => None,
            };
            match id {
                None => bail!("'translate' value '{}' is not a string or an attribute value (correct by using '@id'??):\n", self.xpath),
                Some(id) => {
                    // Start at the top because the context can matter. E.g., a row of a matrix is spoken differently if the matrix isn't known.
                    let mut top = mathml;
                    while let Some(parent) = top.parent().and_then(|parent| parent.element()) {
                        top = parent;
                    }
                    let speech = match speak_mathml(top, &id, 0) {
                        // it might not be spoken as an individual item (e.g., a digit in elementary math)
                        Err(e) if e.to_string() == NAV_NODE_SPEECH_NOT_FOUND => speak_mathml(mathml, &id, 0)?,
                        result => result?,
                    };
                    return T::from_string(speech.trim_start_matches([' ', ',', ';']).to_string(), rules_with_context.doc);
                }
            }
        } else {
            return T::from_string(
                self.xpath.replace(rules_with_context, mathml).context("'translate'")?,
                rules_with_context.doc
            );
        }  
    } 
}


/// What goes into one of the slots (`{1}`, `{2}`, ...) of a phrase
#[derive(Debug, Clone)]
enum PhraseSlot {
    Replacement(Replacement),
    /// a word from a map in definitions.yaml -- the phrase can ask for a form of the word (e.g., `{1:of}`)
    Lookup{ map: String, key: MyXPath },
}

/// A phrase that is in the `Phrases` map of definitions.yaml. See the module `phrases` for the details.
///
/// The words are not in the rule, so a rule that only uses phrases can be used for all languages.
#[derive(Debug, Clone)]
struct Phrase {
    key: MyXPath,           // evaluates to the key for the phrase
    slots: Vec<PhraseSlot>,
}

#[cfg_attr(coverage, coverage(off))]
impl fmt::Display for Phrase {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "phrase:\n      key: {}\n      slots:", self.key)?;
        for slot in &self.slots {
            match slot {
                PhraseSlot::Replacement(r) => write!(f, "\n      - {r}")?,
                PhraseSlot::Lookup{map, key} => write!(f, "\n      - lookup: {map}, key: {key}")?,
            }
        }
        return Ok(());
    }
}

impl Phrase {
    fn build(phrase: &Yaml) -> Result<Box<Phrase>> {
        // 'phrase:' string   (the key for the phrase)
        // or
        // 'phrase:' -- one of 'key': string or 'xpath-key': xpath; 'slots': array of replacements and/or 'lookup's (optional)
        if let Some(key) = phrase.as_str() {
            return Ok( Box::new( Phrase { key: Phrase::literal_key(key)?, slots: vec![] } ) );
        }
        if phrase.as_hash().is_none() {
            bail!("Should be the key for a phrase or a dictionary with 'key' (or 'xpath-key') and 'slots'. Found {}", yaml_to_string(phrase, 0));
        }
        let key = match (&phrase["key"], &phrase["xpath-key"]) {
            (Yaml::BadValue, Yaml::BadValue) => bail!("Missing 'key' or 'xpath-key'"),
            (key, Yaml::BadValue) => Phrase::literal_key(as_str_checked(key).context("'key'")?)?,
            (Yaml::BadValue, key) => MyXPath::build(key).context("'xpath-key'")?,
            _ => bail!("Only one of 'key' and 'xpath-key' can be used"),
        };
        let slots = match &phrase["slots"] {
            Yaml::BadValue => vec![],
            slots => as_vec_checked(slots).context("'slots'")?
                        .iter()
                        .map(Phrase::build_slot)
                        .collect::<Result<Vec<PhraseSlot>>>().context("'slots'")?,
        };
        return Ok( Box::new( Phrase { key, slots } ) );
    }

    fn literal_key(key: &str) -> Result<MyXPath> {
        if key.contains('\'') {
            bail!("The key \"{}\" for a phrase can't contain a quote mark", key);
        }
        return MyXPath::new(format!("'{key}'"));
    }

    fn build_slot(slot: &Yaml) -> Result<PhraseSlot> {
        // 'lookup:' -- 'map': string (map name in definitions.yaml), 'key': xpath
        let lookup = &slot["lookup"];
        if lookup.is_badvalue() {
            return Ok( PhraseSlot::Replacement( Replacement::build(slot)? ) );
        }
        return Ok( PhraseSlot::Lookup {
            map: as_str_checked(&lookup["map"]).context("'map' in 'lookup'")?.to_string(),
            key: MyXPath::build(&lookup["key"]).context("'key' in 'lookup'")?,
        } );
    }

    #[inline(never)]     // see MAX_CANONICAL_DEPTH
    fn replace<'c, 's:'c, 'm: 'c, T:TreeOrString<'c, 'm, T>>(&self, rules_with_context: &mut SpeechRulesWithContext<'c, 's,'m>, mathml: Element<'c>) -> Result<T> {
        let key = self.key.evaluate(rules_with_context.get_context(), mathml)?.string();
        let Some(template) = crate::phrases::find_phrase(&key) else {
            // an error would stop speech/navigation for something that likely is just an incomplete translation
            warn!("No phrase '{key}' in '{}' in definitions.yaml", crate::phrases::PHRASES);
            return T::from_string("".to_string(), rules_with_context.doc);
        };
        let phrase = crate::phrases::fill_template(&template, |number, form| {
            return match number.checked_sub(1).and_then(|i| self.slots.get(i)) {
                None => bail!("The phrase '{}' uses slot {}, but there are only {} slots in the rule", template, number, self.slots.len()),
                Some(PhraseSlot::Replacement(replacement)) => rules_with_context.replace::<String>(replacement, mathml),
                Some(PhraseSlot::Lookup{map, key}) => {
                    let key = key.evaluate(rules_with_context.get_context(), mathml)?.string();
                    Ok( crate::phrases::find_word(map, &key, form) )
                },
            };
        }).with_context(|| format!("while using the phrase '{key}'"))?;
        return T::from_string(phrase, rules_with_context.doc);
    }
}


/// An array of rule `Replacement`s (text, xpath, tts commands, etc)
#[derive(Debug, Clone)]
pub struct ReplacementArray {
    replacements: Vec<Replacement>
}

impl fmt::Display for ReplacementArray {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        return write!(f, "{}", self.pretty_print_replacements());
    }
}

impl ReplacementArray {
    /// Return an empty `ReplacementArray`
    pub fn build_empty() -> ReplacementArray {
        return ReplacementArray {
            replacements: vec![]
        }
    }

    /// Convert a Yaml input into a [`ReplacementArray`].
    /// Any errors are passed back out.
    pub fn build(replacements: &Yaml) -> Result<ReplacementArray> {
        // replacements is either a single replacement or an array of replacements
        let result= if let Some(replacements) = replacements.as_vec() {
            replacements
                .iter()
                .enumerate()    // useful for errors
                .map(|(i, r)| Replacement::build(r)
                            .with_context(|| format!("replacement #{} of {}", i+1, replacements.len())))
                .collect::<Result<Vec<Replacement>>>()?
        } else {
            vec![ Replacement::build(replacements)?]
        };

        return Ok( ReplacementArray{ replacements: result } );
    }

    /// Do all the replacements in `mathml` using `rules`.
    pub fn replace<'c, 's:'c, 'm:'c, T:TreeOrString<'c, 'm, T>>(&self, rules_with_context: &mut SpeechRulesWithContext<'c, 's,'m>, mathml: Element<'c>) -> Result<T> {
        return T::replace(self, rules_with_context, mathml);
    }

    #[inline(never)]     // see MAX_CANONICAL_DEPTH
    pub fn replace_array_string<'c, 's:'c, 'm:'c>(&self, rules_with_context: &mut SpeechRulesWithContext<'c, 's,'m>, mathml: Element<'c>) -> Result<String> {
        // loop over the replacements and build up a vector of strings, excluding empty ones.
        // * eliminate any redundance
        // * add/replace auto-pauses
        // * join the remaining vector together
        let mut replacement_strings = Vec::with_capacity(self.replacements.len());   // probably conservative guess
        let mut n_bytes = 0;
        for replacement in self.replacements.iter() {
            let string: String = rules_with_context.replace(replacement, mathml)?;
            if !string.is_empty() {
                // Speech that keeps growing means some part of the expression is repeated many times (e.g., nested
                //   intervals in ClearSpeak), which can take time exponential in the size of the MathML
                n_bytes += string.len() + 1;
                if n_bytes > rules_with_context.speech_bytes_limit {
                    return speech_too_long(rules_with_context.speech_bytes_limit);
                }
                replacement_strings.push(string);
            }
        }

        return join_strings(rules_with_context, replacement_strings);

        #[inline(never)]     // see MAX_CANONICAL_DEPTH
        fn speech_too_long(limit: usize) -> Result<String> {
            bail!("The speech is too long to generate (over {} bytes): part of the math is probably repeated many times.", limit);
        }

        #[inline(never)]     // see MAX_CANONICAL_DEPTH
        fn join_strings(rules_with_context: &SpeechRulesWithContext, mut replacement_strings: Vec<String>) -> Result<String> {
            if replacement_strings.is_empty() {
                return Ok( "".to_string() );
            }
            // delete an optional text that is repetitive
            // we do this by looking for the optional text marker, and if present, check for repetition at end of previous string
            // if repetitive, we delete the optional string
            // if not, we leave the markers because the repetition might happen several "levels" up
            // this could also be done in a final cleanup of the entire string (where we remove any markers),
            //   but the match is harder (rust regex lacks look behind pattern match) and it is less efficient
            // Note: we skip the first string since it can't be repetitive of something at this level
            for i in 1..replacement_strings.len()-1 {
                if let Some(bytes) = is_repetitive(&replacement_strings[i-1], &replacement_strings[i])  {
                    replacement_strings[i] = bytes.to_string();
                }
            }

            for i in 0..replacement_strings.len() {
                if replacement_strings[i].contains(PAUSE_AUTO_STR) {
                    let before = if i == 0 {""} else {&replacement_strings[i-1]};
                    let after = if i+1 == replacement_strings.len() {""} else {&replacement_strings[i+1]};
                    replacement_strings[i] = replacement_strings[i].replace(
                        PAUSE_AUTO_STR,
                        &rules_with_context.speech_rules.pref_manager.borrow().get_tts().compute_auto_pause(&rules_with_context.speech_rules.pref_manager.borrow(), before, after)?);
                }
            }

            // join the strings together with spaces in between
            // concatenation (removal of spaces) is saved for the top level because they otherwise are stripped at the wrong sometimes
            return Ok( replacement_strings.join(" ") );
        }

        /// delete an optional text (in 'next') that is repetitive at the end of 'prev'
        /// we do this by looking for the optional text marker, and if present, check for repetition at end of previous string
        /// if repetitive, we delete the optional string
        fn is_repetitive<'a>(prev: &str, next: &'a str) -> Option<&'a str> {
            // OPTIONAL_INDICATOR optionally surrounds the end of 'prev'(ignoring trailing whitespace)
            // OPTIONAL_INDICATOR surrounds the start of 'next'
            // minor optimization -- lots of short strings and the OPTIONAL_INDICATOR takes a few bytes, so skip the check for those strings
            if next.len() <=  2 * OPTIONAL_INDICATOR_LEN {
                return None;
            }

            let start_repeat_word_in_next = next.trim_start().strip_prefix(OPTIONAL_INDICATOR)?;
            let i_end = start_repeat_word_in_next.find(OPTIONAL_INDICATOR)
                .unwrap_or_else(|| panic!("Internal error: missing end optional char -- text handling is corrupted!"));
            let repeat_word = &start_repeat_word_in_next[..i_end];
            if repeat_word.is_empty() {
                return None;
            }
            // debug!("check if '{}' is repetitive, end_index={}", repeat_word, i_end);
            // debug!("   prev: '{}', next '{}'", prev, next);

            let prev_trimmed = prev.trim_end();
            let ends_with_word = prev_trimmed.len() > repeat_word.len() && prev_trimmed.ends_with(repeat_word);
            let ends_with_wrapped_word =
                prev_trimmed
                    .strip_suffix(OPTIONAL_INDICATOR)
                    .and_then(|s| s.strip_suffix(repeat_word))
                    .and_then(|s| s.strip_suffix(OPTIONAL_INDICATOR))
                    .is_some();
            if ends_with_word || ends_with_wrapped_word {
                // debug!("  is repetitive");
                return Some(start_repeat_word_in_next[i_end + OPTIONAL_INDICATOR_LEN..].trim_start());  // remove repeat word and OPTIONAL_INDICATOR
            } else {
                return None;
            }
        }
    }

    #[inline(never)]     // see MAX_CANONICAL_DEPTH
    pub fn replace_array_tree<'c, 's:'c, 'm:'c>(&self, rules_with_context: &mut SpeechRulesWithContext<'c, 's,'m>, mathml: Element<'c>) -> Result<Element<'m>> {
        crate::infer_intent::count_intent_node(rules_with_context)?;
        // shortcut for common case (don't build a new tree node)
        if self.replacements.len() == 1 {
            return rules_with_context.replace::<Element<'m>>(&self.replacements[0], mathml);
        }

        let new_element = create_mathml_element(&rules_with_context.doc, "Unknown");  // Hopefully set later (in Intent::Replace())
        let new_children = self.replacements.iter()
            .map(|child| Ok(ChildOfElement::Element(rules_with_context.replace::<Element<'m>>(child, mathml)?)))
            .collect::<Result<Vec<_>>>()?;
        new_element.append_children(new_children);
        return Ok(new_element);
    }


    /// Return true if there are no replacements.
    pub fn is_empty(&self) -> bool {
        return self.replacements.is_empty();
    }
    
    fn pretty_print_replacements(&self) -> String {
        let mut group_string = String::with_capacity(128);
        if self.replacements.len() == 1 {
            group_string += &format!("[{}]", self.replacements[0]);
        } else {
            group_string += &self.replacements.iter()
                    .map(|replacement| format!("\n  - {replacement}"))
                    .collect::<Vec<String>>()
                    .join("");
            group_string += "\n";
        }
        return group_string;
    }
}



// MyXPath is a wrapper around an 'XPath' that keeps around the original xpath expr (as a string) so it can be used in error reporting.
// Because we want to be able to clone them and XPath doesn't support clone(), this is a wrapper around an internal MyXPath.
// It supports the standard SpeechRule functionality of building and replacing.
#[derive(Debug)]
struct RCMyXPath {
    xpath: XPath,
    string: String,        // store for error reporting
}

#[derive(Debug, Clone)]
pub struct MyXPath {
    rc: Rc<RCMyXPath>        // rather than putting Rc around both 'xpath' and 'string', just use one and indirect to internal RCMyXPath
}


impl fmt::Display for MyXPath {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        return write!(f, "\"{}\"", self.rc.string);
    }
}

// pub fn xpath_count() -> (usize, usize) {
//     return (XPATH_CACHE.with( |cache| cache.borrow().len()), unsafe{XPATH_CACHE_HITS} );
// }
thread_local!{
    static XPATH_CACHE: RefCell<HashMap<String, MyXPath>> = RefCell::new( HashMap::with_capacity(2047) );
}
// static mut XPATH_CACHE_HITS: usize = 0;

/// The value of an xpath that is used as a replacement
enum NodesOrString<'c> {
    Nodes(Vec<Node<'c>>),
    String(String),
}

impl MyXPath {
    fn new(xpath: String) -> Result<MyXPath> {
        return XPATH_CACHE.with( |cache|  {
            let mut cache = cache.borrow_mut();
            return Ok(
                match cache.get(&xpath) {
                    Some(compiled_xpath) => {
                        // unsafe{ XPATH_CACHE_HITS += 1;};
                        compiled_xpath.clone()
                    },
                    None => {
                        let new_xpath = MyXPath {
                            rc: Rc::new( RCMyXPath {
                                xpath: MyXPath::compile_xpath(&xpath)?,
                                string: xpath.clone()
                            })};
                        cache.insert(xpath.clone(), new_xpath.clone());
                        new_xpath
                    },
                }
            )
        });
    }

    pub fn build(xpath: &Yaml) -> Result<MyXPath> {
        let xpath = match xpath {
            Yaml::String(s) => s.to_string(),
            Yaml::Integer(i) => i.to_string(),
            Yaml::Real(s) => s.to_string(),
            Yaml::Boolean(s) => s.to_string(),
            Yaml::Array(v) =>
                // array of strings -- concatenate them together
                v.iter()
                    .map(as_str_checked)
                    .collect::<Result<Vec<&str>>>()?
                    .join(" "),
            _ => bail!("Bad value when trying to create an xpath: {}", yaml_to_string(xpath, 1)),
        };
        return MyXPath::new(xpath);
    }

    fn compile_xpath(xpath: &str) -> Result<XPath> {
        let factory = Factory::new();
        let xpath_with_debug_info = MyXPath::add_debug_string_arg(xpath)?;
        let compiled_xpath = factory.build(&xpath_with_debug_info)
                        .with_context(|| format!(
                            "Could not compile XPath for pattern:\n{}{}",
                            xpath, more_details(xpath)))?;
        return Ok(compiled_xpath);

        
        fn more_details(xpath: &str) -> String {
            // try to give a better error message by counting [], (), 's, and "s
            let as_bytes = xpath.trim().as_bytes();
            if as_bytes.is_empty() {
                return "\nxpath is empty string".to_string();
            }
            if as_bytes[0] == b'\'' && as_bytes[as_bytes.len()-1] != b'\'' {
                return "\nmissing \"'\"".to_string();
            }
            if (as_bytes[0] == b'"' && as_bytes[as_bytes.len()-1] != b'"') ||
               (as_bytes[0] != b'"' && as_bytes[as_bytes.len()-1] == b'"'){
                return "\nmissing '\"'".to_string();
            }

            let mut i_bytes = 0;      // keep track of # of bytes into string for error reporting
            let mut paren_count = 0;    // counter to make sure they are balanced
            let mut i_paren = 0;      // position of the outermost open paren
            let mut bracket_count = 0;
            let mut i_bracket = 0;
            for ch in xpath.chars() {
                if ch == '(' {
                    if paren_count == 0 {
                        i_paren = i_bytes;
                    }
                    paren_count += 1;
                } else if ch == '[' {
                    if bracket_count == 0 {
                        i_bracket = i_bytes;
                    }
                    bracket_count += 1;
                } else if ch == ')' {
                    if paren_count == 0 {
                        return format!("\nExtra ')' found after '{}'", &xpath[i_paren..i_bytes]);
                    }
                    paren_count -= 1;
                    if paren_count == 0 && bracket_count > 0 && i_bracket > i_paren {
                        return format!("\nUnclosed brackets found at '{}'", &xpath[i_paren..i_bytes]);
                    }
                } else if ch == ']' {
                    if bracket_count == 0 {
                        return format!("\nExtra ']' found after '{}'", &xpath[i_bracket..i_bytes]);
                    }
                    bracket_count -= 1;
                    if bracket_count == 0 && paren_count > 0 && i_paren > i_bracket {
                        return format!("\nUnclosed parens found at '{}'", &xpath[i_bracket..i_bytes]);
                    }
                }
                i_bytes += ch.len_utf8();
            }
            return "".to_string();
        }
    }

    /// Convert DEBUG(...) input to the internal function which is DEBUG(arg, arg_as_string)
    fn add_debug_string_arg(xpath: &str) -> Result<String> {
        // do a quick check to see if "DEBUG" is in the string -- this is the common case
        let Some(debug_start) = xpath.find("DEBUG(") else {
            return Ok( xpath.to_string() );
        };
        let mut before_paren = xpath[..debug_start+5].to_string();   // includes "DEBUG"
        let chars = xpath[debug_start+5..].chars().collect::<Vec<char>>();     // begins at '('
        before_paren.push_str(&chars_add_debug_string_arg(&chars).with_context(|| format!("In xpath='{xpath}'"))?);
        // debug!("add_debug_string_arg: {}", before_paren);
        return Ok(before_paren);

        fn chars_add_debug_string_arg(chars: &[char]) -> Result<String>  {
            // Find all the DEBUG(...) commands in 'xpath' and adds a string argument.
            // The DEBUG function that is used internally takes two arguments, the second one being a string version of the DEBUG arg.
            //   Being a string, any quotes need to be escaped, and DEBUGs inside of DEBUGs need more escaping.
            //   This is done via recursive calls to this function.
            assert_eq!(chars[0], '(', "{} does not start with ')'", chars.iter().collect::<String>());
            let mut count = 1;  // open/close count
            let mut i = 1;
            let mut inside_quote = false;
            while i < chars.len() {
                let ch = chars[i];
                match ch {
                    '\\' => {
                        if i+1 == chars.len() {
                            bail!("Syntax error in DEBUG: last char is escape char\nDebug string: '{}'", chars.iter().collect::<String>());
                        }
                        i += 1;
                    },
                    '\'' => inside_quote = !inside_quote,
                    '(' if !inside_quote => {
                        count += 1;
                        // FIX: it would be more efficient to spot "DEBUG" preceding this and recurse rather than matching the whole string and recursing
                    },
                    '(' => (),
                    ')' if !inside_quote => {
                        count -= 1;
                        if count == 0 {
                            let arg = &chars[1..i].iter().collect::<String>();
                            let escaped_arg = arg.replace('"', "\\\"");
                            // DEBUG(...) may be inside 'arg' -- recurse
                            let processed_arg = MyXPath::add_debug_string_arg(arg)?;

                            // DEBUG(...) may be in the remainder of the string -- recurse
                            let processed_rest = MyXPath::add_debug_string_arg(&chars[i+1..].iter().collect::<String>())?;
                            return Ok( format!("({processed_arg}, \"{escaped_arg}\"){processed_rest}") );
                        }
                    },
                    ')' => (),
                    _ => (),
                }
                i += 1;
            }
            bail!("Syntax error in DEBUG: didn't find matching closing paren\nDEBUG{}", chars.iter().collect::<String>());
        }
    }

    #[inline(never)]     // see MAX_CANONICAL_DEPTH
    fn is_true(&self, context: &sxd_xpath_no_unsafe::Context, mathml: Element) -> Result<bool> {
        // return true if there is no condition or if the condition evaluates to true
        return Ok(
            match self.evaluate(context, mathml)? {
                Value::Boolean(b) => b,
                Value::Nodeset(nodes) => nodes.size() > 0,
                _                      => false,      
            }
        )
    }

    #[inline(never)]     // see MAX_CANONICAL_DEPTH
    pub fn replace<'c, 's:'c, 'm:'c, T:TreeOrString<'c, 'm, T>>(&self, rules_with_context: &mut SpeechRulesWithContext<'c, 's,'m>, mathml: Element<'c>) -> Result<T> {
        if self.rc.string == "process-intent(.)" {
            return T::from_element( infer_intent(rules_with_context, mathml)? );
        }
        
        return match self.nodes_or_string(rules_with_context, mathml)? {
            NodesOrString::Nodes(nodes) => rules_with_context.replace_nodes(nodes, mathml),
            NodesOrString::String(string) => T::from_string(string, rules_with_context.doc),
        };
    }

    /// Evaluate the xpath. Any value other than nodes is turned into the string to use for it.
    #[inline(never)]     // see MAX_CANONICAL_DEPTH
    fn nodes_or_string<'c, 's:'c, 'm:'c>(&self, rules_with_context: &mut SpeechRulesWithContext<'c, 's,'m>, mathml: Element<'c>) -> Result<NodesOrString<'c>> {
        let result = self.evaluate(&rules_with_context.context_stack.base, mathml)
                .with_context(|| format!("in '{}' replacing after pattern match", self.rc.string) )?;
        let string = match result {
                Value::Nodeset(nodes) => {
                    if nodes.size() == 0 {
                        bail!("During replacement, no matching element found");
                    }
                    return Ok( NodesOrString::Nodes(nodes.document_order()) );
                },
                Value::String(s) => s,
                Value::Number(num) => num.to_string(),
                Value::Boolean(b) => b.to_string(),          // FIX: is this right???
        };
        // Hack!: this test for input that starts with a '$' (defined variable), avoids a double evaluate;
        // We don't need NO_EVAL_QUOTE_CHAR here, but the more general solution of a quoted execute (- xq:) would avoid this hack
        let string = if self.rc.string.starts_with('$') {string} else {rules_with_context.replace_chars(&string, mathml)?};
        return Ok( NodesOrString::String(string) );
    }

    #[inline(never)]     // see MAX_CANONICAL_DEPTH
    pub fn evaluate<'c>(&self, context: &sxd_xpath_no_unsafe::Context<'c>, mathml: Element<'c>) -> Result<Value<'c>> {
        // debug!("evaluate: {}", self);
        let result = self.rc.xpath.evaluate(context, mathml);
        return match result {
            Ok(val) => Ok( val ),
            Err(e) => {
                // debug!("MyXPath::trying to evaluate:\n  '{}'\n caused the error\n'{}'", self, e.to_string().replace("OwnedPrefixedName { prefix: None, local_part:", "").replace(" }", ""));
                bail!( "{}\n\n",
                     // remove confusing parts of error message from xpath
                    e.to_string().replace("OwnedPrefixedName { prefix: None, local_part:", "").replace(" }", "") );
            }
        };
    }

    pub fn test_input<F>(self, f: F) -> bool where F: Fn(&str) -> bool {
        return f(self.rc.string.as_ref());
    }
}

// 'SpeechPattern' holds a single pattern.
// Some info is not needed beyond converting the Yaml to the SpeechPattern, but is useful for error reporting.
// The two main parts are the pattern to be matched and the replacements to do if there is a match.
// Any variables/prefs that are defined/set are also stored.
#[derive(Debug)]
struct SpeechPattern {
    pattern_name: String,
    tag_name: String,
    file_name: String,
    pattern: MyXPath,                     // the xpath expr to attempt to match
    match_uses_var_defs: bool,            // include var_defs in context for matching
    var_defs: VariableDefinitions,        // any variable definitions [can be and probably is an empty vector most of the time]
    replacements: ReplacementArray,       // the replacements in case there is a match
}

impl fmt::Display for SpeechPattern {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        return write!(f, "[name: {}, tag: {},\n  variables: {:?}, pattern: {},\n  replacement: {}]",
                self.pattern_name, self.tag_name, self.var_defs, self.pattern,
                self.replacements.pretty_print_replacements());
    }
}

impl SpeechPattern  {
    fn build(dict: &Yaml, file: &Path, rules: &mut SpeechRules) -> Result<Option<Vec<PathBuf>>> {
        // Rule::SpeechPattern
        //   build { "pattern_name", "tag_name", "pattern", "replacement" }
        // or recurse via include: file_name

        // debug!("\nbuild_speech_pattern: dict:\n{}", yaml_to_string(dict, 0));
        if let Some(include_file_name) = find_str(dict, "include") {
            let do_include_fn = |new_file: &Path| {
                rules.read_patterns(new_file)
            };

            return Ok( Some(process_include(file, include_file_name, do_include_fn)?) );
        }

        if dict.is_null() {
            bail!("Expected a rule, found an empty value (two consecutive '-'s?)");
        }

        let pattern_name = find_str(dict, "name");

        // tag_named can be either a string (most common) or an array of strings
        let mut tag_names: Vec<&str> = Vec::new();
        match find_str(dict, "tag") {
            Some(str) => tag_names.push(str),
            None => {
                // check for array
                let tag_array  = &dict["tag"];
                tag_names = vec![];
                if tag_array.is_array() {
                    for (i, name) in tag_array.as_vec().unwrap().iter().enumerate() {
                        match as_str_checked(name) {
                            Err(e) => return Err(
                                e.context(
                                    format!("tag name '{}' is not a string in:\n{}",
                                        yaml_to_string(&tag_array.as_vec().unwrap()[i], 0),
                                        yaml_to_string(dict, 1)))
                            ),
                            Ok(str) => tag_names.push(str),
                        };
                    }
                } else {
                    bail!("Errors trying to find 'tag' in:\n{}", yaml_to_string(dict, 1));
                }
            }
        }

        if pattern_name.is_none() {
            bail!("Errors trying to find 'name' in:\n{}", yaml_to_string(dict, 1));
        };
        let pattern_name = pattern_name.unwrap().to_string();

        // FIX: add check to make sure tag_name is a valid MathML tag name
        if dict["match"].is_badvalue() {
            bail!("Did not find 'match' in\n{}", yaml_to_string(dict, 1));
        }
        if dict["replace"].is_badvalue() {
            bail!("Did not find 'replace' in\n{}", yaml_to_string(dict, 1));
        }
    
        // xpath's can't be cloned, so we need to do a 'build_xxx' for each tag name
        for tag_name in tag_names {
            let tag_name = tag_name.to_string();
            let pattern_xpath = MyXPath::build(&dict["match"])
                    .with_context(|| {
                        format!("value for 'match' in rule ({}: {}):\n{}",
                                tag_name, pattern_name, yaml_to_string(dict, 1))
                    })?;
            let var_defs = VariableDefinitions::build(&dict["variables"])
                    .with_context(|| {
                        format!("value for 'variables' in rule ({}: {}):\n{}",
                                tag_name, pattern_name, yaml_to_string(dict, 1))
                    })?;
            let speech_pattern =
                Box::new( SpeechPattern{
                    pattern_name: pattern_name.clone(),
                    tag_name: tag_name.clone(),
                    file_name: file.to_str().unwrap().to_string(),
                    match_uses_var_defs: var_defs.is_any_used_in(&pattern_xpath.rc.string),
                    pattern: pattern_xpath,
                    var_defs,
                    replacements: ReplacementArray::build(&dict["replace"])
                        .with_context(|| {
                            format!("value for 'replace' in rule ({}: {}). Replacements:\n{}",
                                    tag_name, pattern_name, yaml_to_string(&dict["replace"], 1))
                    })?
                } );
            // get the array of rules for the tag name
            let rule_value = rules.rules.entry(tag_name).or_default();

            // if the name exists, replace it. Otherwise add the new rule
            match rule_value.iter().enumerate().find(|&pattern| pattern.1.pattern_name == speech_pattern.pattern_name) {
                None => rule_value.push(speech_pattern),
                Some((i, _old_pattern)) => {
                    let old_rule = &rule_value[i];
                    info!("\n\n***WARNING***: replacing {}/'{}' in {} with rule from {}\n",
                            old_rule.tag_name, old_rule.pattern_name, old_rule.file_name, speech_pattern.file_name);
                    rule_value[i] = speech_pattern;
                },
            }
        }

        return Ok(None);
    }
}


// 'Test' holds information used if the replacement is a "test:" clause.
// The condition is an xpath expr and the "else:" part is optional.

#[derive(Debug, Clone)]
struct TestArray {
    tests: Vec<Test>
}

impl fmt::Display for TestArray {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for test in &self.tests {
            writeln!(f, "{test}")?;
        }
        return Ok( () );
    }
}

impl TestArray {
    fn build(test: &Yaml) -> Result<TestArray> {
        // 'test:' for convenience takes either a dictionary with keys if/else_if/then/then_test/else/else_test or
        //      or an array of those values (there should be at most one else/else_test)

        // if 'test' is a dictionary ('Hash'), we convert it to an array with one entry and proceed
        let tests = if test.as_hash().is_some() {
            vec![test]
        } else if let Some(vec) = test.as_vec() {
            vec.iter().collect()
        } else {
            bail!("Value for 'test:' is neither a dictionary or an array.")
        };

        // each entry in 'tests' should be a dictionary with keys if/then/then_test/else/else_test
        // a valid entry is one of:
        //   if:/else_if:, then:/then_test: and optional else:/else_test: -- if there is an else, it should be the last entry in 'tests'
        //   else:/else_test: -- if this case, it should be the last entry in 'tests'
        // 'if:' should only be the first entry in the array; 'else_if' should never be the first entry. Otherwise, they are the same
        let mut test_array: Vec<Test> = vec![];
        for test in tests {
            if test_array.last().is_some_and(|previous| previous.else_part.is_some()) {
                bail!("'else'/'else_test' is not in the last entry of 'test:', so this entry would never be used:\n{}", yaml_to_string(test, 2));
            }
            let Some(test_hash) = test.as_hash() else {
                bail!("Value for array entry in 'test:' must be a dictionary/contain keys");
            };
            let if_part = &test[if test_array.is_empty() {"if"} else {"else_if"}];
            if !if_part.is_badvalue() {
                // first case: if:, then:, optional else:
                let condition = Some( MyXPath::build(if_part)? );
                let then_part = TestOrReplacements::build(test, "then", "then_test", true)?;
                let else_part = TestOrReplacements::build(test, "else", "else_test", false)?;
                let n_keys = if else_part.is_none() {2} else {3};
                if test_hash.len() > n_keys {
                    bail!("A key other than 'if', 'else_if', 'then', 'then_test', 'else', or 'else_test' was found in the 'then' clause of 'test'");
                };
                test_array.push(
                    Test { condition, then_part, else_part }
                );
            } else {
                // second case: should be else/else_test
                let else_part = TestOrReplacements::build(test, "else", "else_test", true)?;
                if test_hash.len() > 1 {
                    bail!("A key other than 'if', 'else_if', 'then', 'then_test', 'else', or 'else_test' was found the 'else' clause of 'test'");
                };
                test_array.push(
                    Test { condition: None, then_part: None, else_part }
                );
            }
        };

        if test_array.is_empty() {
            bail!("No entries for 'test:'");
        }

        return Ok( TestArray { tests: test_array } );
    }

    #[inline(never)]     // see MAX_CANONICAL_DEPTH
    fn replace<'c, 's:'c, 'm:'c, T:TreeOrString<'c, 'm, T>>(&self, rules_with_context: &mut SpeechRulesWithContext<'c, 's,'m>, mathml: Element<'c>) -> Result<T> {
        for test in &self.tests {
            if test.is_true(&rules_with_context.context_stack.base, mathml)? {
                assert!(test.then_part.is_some());
                return test.then_part.as_ref().unwrap().replace(rules_with_context, mathml);
            } else if let Some(else_part) = test.else_part.as_ref() {
                return else_part.replace(rules_with_context, mathml);
            }
        }
        return T::from_string("".to_string(), rules_with_context.doc);
    }
}

#[derive(Debug, Clone)]
// Used to hold then/then_test and also else/else_test -- only one of these can be present at a time
enum TestOrReplacements {
    Replacements(ReplacementArray),     // replacements to use when a test is true
    Test(TestArray),                    // the array of if/then/else tests
}

impl fmt::Display for TestOrReplacements {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        if let TestOrReplacements::Test(_) = self {
            write!(f, "  _test")?;
        }
        write!(f, ":")?;
        return match self {
            TestOrReplacements::Test(t) => write!(f, "{t}"),
            TestOrReplacements::Replacements(r) => write!(f, "{r}"),
        };
    }
}

impl TestOrReplacements {
    fn build(test: &Yaml, replace_key: &str, test_key: &str, key_required: bool) -> Result<Option<TestOrReplacements>> {
        let part = &test[replace_key];
        let test_part = &test[test_key];
        if !part.is_badvalue() && !test_part.is_badvalue() { 
            bail!(format!("Only one of '{}' or '{}' is allowed as part of 'test'.\n{}\n    \
                  Suggestion: delete one or adjust indentation",
                    replace_key, test_key, yaml_to_string(test, 2)));
        }
        if part.is_badvalue() && test_part.is_badvalue() {
            if key_required {
                bail!(format!("Missing one of '{}'/'{}:' as part of 'test:'\n{}\n   \
                    Suggestion: add the missing key or indent so it is contained in 'test'",
                    replace_key, test_key, yaml_to_string(test, 2)))
            } else {
                return Ok( None );
            }
        }
        // at this point, we have only one of the two options
        if test_part.is_badvalue() {
            return Ok( Some( TestOrReplacements::Replacements( ReplacementArray::build(part)? ) ) );
        } else {
            return Ok( Some( TestOrReplacements::Test( TestArray::build(test_part)? ) ) );
        }
    }

    fn replace<'c, 's:'c, 'm:'c, T:TreeOrString<'c, 'm, T>>(&self, rules_with_context: &mut SpeechRulesWithContext<'c, 's,'m>, mathml: Element<'c>) -> Result<T> {
        return match self {
            TestOrReplacements::Replacements(r) => r.replace(rules_with_context, mathml),
            TestOrReplacements::Test(t) => t.replace(rules_with_context, mathml),
        }
    }
}

#[derive(Debug, Clone)]
struct Test {
    condition: Option<MyXPath>,
    then_part: Option<TestOrReplacements>,
    else_part: Option<TestOrReplacements>,
}
impl fmt::Display for Test {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "test: [ ")?;
        if let Some(if_part) = &self.condition {
            write!(f, " if: '{if_part}'")?;
        }
        if let Some(then_part) = &self.then_part {
            write!(f, " then{then_part}")?;
        }
        if let Some(else_part) = &self.else_part {
            write!(f, " else{else_part}")?;
        }
        return write!(f, "]");
    }
}

impl Test {
    #[inline(never)]     // see MAX_CANONICAL_DEPTH
    fn is_true(&self, context: &sxd_xpath_no_unsafe::Context, mathml: Element) -> Result<bool> {
        return match self.condition.as_ref() {
            None => Ok( false ),     // trivially false -- want to do else part
            Some(condition) => condition.is_true(context, mathml)
                                .context("Failure in conditional test"),
        }
    }
}

// Used for speech rules with "variables: ..."
#[derive(Debug, Clone)]
struct VariableDefinition {
    name: String,     // name of variable
    value: MyXPath,   // xpath value, typically a constant like "true" or "0", but could be "*/*[1]" to store some nodes   
}

impl fmt::Display for VariableDefinition {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        return write!(f, "[name: {}={}]", self.name, self.value);
    }   
}

// Used for speech rules with "variables: ..."
#[derive(Debug)]
struct VariableValue<'v> {
    name: String,       // name of variable
    value: Option<Value<'v>>,   // xpath value, typically a constant like "true" or "0", but could be "*/*[1]" to store some nodes   
}

impl fmt::Display for VariableValue<'_> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let value = match &self.value {
            None => "unset".to_string(),
            Some(val) => format!("{val:?}")
        };
        return write!(f, "[name: {}, value: {}]", self.name, value);
    }   
}

impl VariableDefinition {
    fn build(name_value_def: &Yaml) -> Result<VariableDefinition> {
        match name_value_def.as_hash() {
            Some(map) => {
                if map.len() != 1 {
                    bail!("definition is not a key/value pair. Found {}",
                            yaml_to_string(name_value_def, 1) );
                }
                let (name, value) = map.iter().next().unwrap();
                let name = as_str_checked( name)
                    .with_context(|| format!( "definition name is not a string: {}",
                            yaml_to_string(name, 1) ))?.to_string();
                match value {
                    Yaml::Boolean(_) | Yaml::String(_)  | Yaml::Integer(_) | Yaml::Real(_) => (),
                    _ => bail!("definition value is not a string, boolean, or number. Found {}",
                            yaml_to_string(value, 1) )
                };
                return Ok(
                    VariableDefinition{
                        name,
                        value: MyXPath::build(value)?
                    }
                );
            },
            None => bail!("definition is not a key/value pair. Found {}",
                            yaml_to_string(name_value_def, 1) )
        }
    }
}


#[derive(Debug, Clone)]
struct VariableDefinitions {
    defs: Vec<VariableDefinition>
}

impl fmt::Display for VariableDefinitions {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for def in &self.defs {
            write!(f, "{def},")?;
        }
        return Ok( () );
    }
}

struct VariableValues<'v> {
    defs: Vec<VariableValue<'v>>
}

impl fmt::Display for VariableValues<'_> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for value in &self.defs {
            write!(f, "{value}")?;
        }
        return writeln!(f);
    }
}

impl VariableDefinitions {
    fn new(len: usize) -> VariableDefinitions {
        return VariableDefinitions{ defs: Vec::with_capacity(len) };
    }

    /// Single variable bound to a numeric literal (used when expanding `insert:` separators).
    fn from_literal_number(name: &str, value: f64) -> Result<VariableDefinitions> {
        let mut defs = VariableDefinitions::new(1);
        defs.push(VariableDefinition {
            name: name.to_string(),
            value: MyXPath::new(value.to_string())?,
        });
        return Ok(defs);
    }

    fn build(defs: &Yaml) -> Result<VariableDefinitions> {
        if defs.is_badvalue() {
            return Ok( VariableDefinitions::new(0) );
        };
        if let Some(defs) = defs.as_vec() {
            let defs = defs.iter()
                .map(|def| VariableDefinition::build(def).context("definition of 'variables'"))
                .collect::<Result<Vec<_>>>()?;
            return Ok( VariableDefinitions{ defs } );
        }
        bail!( "'variables' is not an array of {{name: xpath-value}} definitions. Found {}'",
                yaml_to_string(defs, 1) );
    }

    fn push(&mut self, var_def: VariableDefinition) {
        self.defs.push(var_def);
    }

    fn len(&self) -> usize {
        return self.defs.len();
    }

    /// True if 'xpath' uses one of these variables. Other variables (preferences and those set by other rules) don't count.
    fn is_any_used_in(&self, xpath: &str) -> bool {
        return xpath.split('$').skip(1).any(|after_dollar| {
            let i_end = after_dollar.find(|ch: char| !(ch.is_alphanumeric() || matches!(ch, '_' | '-' | '.')))
                                    .unwrap_or(after_dollar.len());
            return self.defs.iter().any(|def| def.name == after_dollar[..i_end]);
        });
    }
}

struct ContextStack<'c> {
    // Note: values are generated by calling value_of on an Evaluation -- that makes the two lifetimes the same
    old_values: Vec<VariableValues<'c>>,   // store old values so they can be set on pop 
    base: sxd_xpath_no_unsafe::Context<'c>                      // initial context -- contains all the function defs and pref variables
}

impl fmt::Display for ContextStack<'_> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        writeln!(f, " {} old_values", self.old_values.len())?;
        for values in &self.old_values {
            writeln!(f, "  {values}")?;
        }
        return writeln!(f);
    }
}

impl<'c, 'r> ContextStack<'c> {
    fn new<'a,>(pref_manager: &'a PreferenceManager) -> ContextStack<'c> {
        let prefs = pref_manager.merge_prefs();
        let mut context_stack = ContextStack {
            base: ContextStack::base_context(prefs),
            old_values: Vec::with_capacity(31)      // should avoid allocations
        };
        // FIX: the list of variables to set should come from definitions.yaml
        // These can't be set on the <math> tag because of the "translate" command which starts speech at an 'id'
        context_stack.base.set_variable("MatchingPause", Value::Boolean(false));
        context_stack.base.set_variable("IsColumnSilent", Value::Boolean(false));
        context_stack.base.set_variable("IsReadingElemMathRow", Value::Boolean(false));
        // true when the whole long division is spoken (its rows are explained as steps); a row spoken by itself is spoken like an mstack row
        context_stack.base.set_variable("IsReadingLongDivSteps", Value::Boolean(false));


        return context_stack;
    }

    fn base_context(var_defs: PreferenceHashMap) -> sxd_xpath_no_unsafe::Context<'c> {
        let mut context  = sxd_xpath_no_unsafe::Context::new();
        context.set_namespace("m", "http://www.w3.org/1998/Math/MathML");
        crate::xpath_functions::register_mathcat_xpath_functions(&mut context);
        for (key, value) in var_defs {
            context.set_variable(key.as_str(), yaml_to_value(&value));
            // if let Some(str_value) = value.as_str() {
            //     if str_value != "Auto" {
            //         debug!("Set {}='{}'", key.as_str(), str_value);
            //     }
            // }
        };
        return context;
    }

    fn set_globals(&'r mut self, new_vars: VariableDefinitions, mathml: Element<'c>) -> Result<()> {
        // for each var/value pair, evaluate the value and add the var/value to the base context
        for def in &new_vars.defs {
            // set the new value
            let new_value = match def.value.evaluate(&self.base, mathml) {
                Ok(val) => val,
                Err(_) => bail!(format!("Can't evaluate variable def for {}", def)),
            };
            let qname = QName::new(def.name.as_str());
            self.base.set_variable(qname, new_value);
        }
        return Ok( () );
    }

    fn push(&'r mut self, new_vars: VariableDefinitions, mathml: Element<'c>) -> Result<()> {
        // store the old value and set the new one 
        let mut old_values = VariableValues {defs: Vec::with_capacity(new_vars.defs.len()) };
        let evaluation = Evaluation::new(&self.base, Node::Element(mathml));
        for def in &new_vars.defs {
            // get the old value (might not be defined)
            let qname = QName::new(def.name.as_str());
            let old_value = evaluation.value_of(qname).cloned();
            old_values.defs.push( VariableValue{ name: def.name.clone(), value: old_value} );
        }

        // use a second loop because of borrow problem with self.base and 'evaluation'
        for def in &new_vars.defs {
            // set the new value
            let new_value = match def.value.evaluate(&self.base, mathml) {
                Ok(val) => val,
                Err(_) => Value::Nodeset(sxd_xpath_no_unsafe::nodeset::Nodeset::new()),
            };
            let qname = QName::new(def.name.as_str());
            self.base.set_variable(qname, new_value);
        }
        self.old_values.push(old_values);
        return Ok( () );
    }

    fn pop(&mut self) {
        const MISSING_VALUE: &str = "-- unset value --";     // can't remove a variable from context, so use this value
        let old_values = self.old_values.pop().unwrap();
        for variable in old_values.defs {
            let qname = QName::new(&variable.name);
            let old_value = match variable.value {
                None => Value::String(MISSING_VALUE.to_string()),
                Some(val) => val,
            };
            self.base.set_variable(qname, old_value);
        }
    }
}


fn yaml_to_value<'b>(yaml: &Yaml) -> Value<'b> {
    return match yaml {
        Yaml::String(s) => Value::String(s.clone()),
        Yaml::Boolean(b)  => Value::Boolean(*b),
        Yaml::Integer(i)   => Value::Number(*i as f64),
        Yaml::Real(s)   => Value::Number(s.parse::<f64>().unwrap()),
        _  => {
            error!("yaml_to_value: illegal type found in Yaml value: {}", yaml_to_string(yaml, 1));
            Value::String("".to_string())
        },
    }
}


// Information for matching a Unicode char (defined in unicode.yaml) and building its replacement
struct UnicodeDef {
    ch: u32,
    speech: ReplacementArray
}

impl  fmt::Display for UnicodeDef {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        return write!(f, "UnicodeDef{{ch: {}, speech: {:?}}}", self.ch, self.speech);
    }
}

impl UnicodeDef {
    fn build(unicode_def: &Yaml, file_name: &Path, speech_rules: &SpeechRules, use_short: bool) -> Result<Option<Vec<PathBuf>>> {
        if let Some(include_file_name) = find_str(unicode_def, "include") {
            let do_include_fn = |new_file: &Path| {
                speech_rules.read_unicode(Some(new_file.to_path_buf()), use_short)
            };
            return Ok( Some(process_include(file_name, include_file_name, do_include_fn)?) );
        }
        // key: char, value is replacement or array of replacements
        let Some(dictionary) = unicode_def.as_hash() else {
            bail!("Expected a unicode definition (e.g, '+':[t: \"plus\"]'), found {}", yaml_to_string(unicode_def, 0));
        };
        if dictionary.len() != 1 {
            bail!("Expected a unicode definition (e.g, '+':[t: \"plus\"]'), found {}", yaml_to_string(unicode_def, 0));
        }

        let (ch, replacements) = dictionary.iter().next().ok_or_else(|| anyhow!("Expected a unicode definition (e.g, '+':[t: \"plus\"]'), found {}", yaml_to_string(unicode_def, 0)))?;
        let mut unicode_table = if use_short {
            speech_rules.unicode_short.borrow_mut()
        } else {
            speech_rules.unicode_full.borrow_mut()
        };
        if let Some(str) = ch.as_str() {
            if str.is_empty() {
                bail!("Empty character definition. Replacement is {}", yaml_to_string(replacements, 0));
            }
            let mut chars = str.chars();
            let first_ch = chars.next().unwrap();       // non-empty string, so a char exists
            if chars.next().is_some() {                       // more than one char
                if str.contains('-')  {
                    return process_range(str, replacements, unicode_table);
                } else if first_ch != '0' {     // exclude 0xDDDD
                    for ch in str.chars() {     // restart the iterator
                        let ch_as_str = ch.to_string();
                        if unicode_table.insert(ch as u32, ReplacementArray::build(&substitute_ch(replacements, &ch_as_str))
                                            .with_context(|| format!("In definition of char: '{str}'"))?.replacements).is_some() {
                            error!("*** Character '{}' (0x{:X}) is repeated", ch, ch as u32);
                        }
                    }
                    return Ok(None);
                }
            }
        }

        let ch = UnicodeDef::get_unicode_char(ch)?;
        if unicode_table.insert(ch, ReplacementArray::build(replacements)
                                        .with_context(|| format!("In definition of char: '{}' (0x{})",
                                                                        char::from_u32(ch).unwrap(), ch))?.replacements).is_some() {
            error!("*** Character '{}' (0x{:X}) is repeated", char::from_u32(ch).unwrap(), ch);
        }
        return Ok(None);

        fn process_range(def_range: &str, replacements: &Yaml, mut unicode_table: RefMut<HashMap<u32,Vec<Replacement>>>) -> Result<Option<Vec<PathBuf>>> {
            // should be a character range (e.g., "A-Z")
            // iterate over that range and also substitute the char for '.' in the 
            let mut range = def_range.split('-');
            let first = range.next().unwrap().chars().next().unwrap() as u32;
            let last = range.next().unwrap().chars().next().unwrap() as u32;
            if range.next().is_some() {
                bail!("Character range definition has more than one '-': '{}'", def_range);
            }

            for ch in first..last+1 {
                let ch_as_str = char::from_u32(ch).unwrap().to_string();
                if unicode_table.insert(ch, ReplacementArray::build(&substitute_ch(replacements, &ch_as_str))
                                        .with_context(|| format!("In definition of char: '{def_range}'"))?.replacements).is_some() {
                    error!("*** Character '{}' (0x{:X}) is repeated", char::from_u32(ch).unwrap(), ch);
                }
            };

            return Ok(None)
        }

        fn substitute_ch(yaml: &Yaml, ch: &str) -> Yaml {
            return match yaml {
                Yaml::Array(v) => {
                    Yaml::Array(
                        v.iter()
                         .map(|e| substitute_ch(e, ch))
                         .collect::<Vec<Yaml>>()
                    )
                },
                Yaml::Hash(h) => {
                    Yaml::Hash(
                        h.iter()
                         .map(|(key,val)| (key.clone(), substitute_ch(val, ch)) )
                         .collect::<Hash>()
                    )
                },
                Yaml::String(s) => Yaml::String( s.replace('.', ch) ),
                _ => yaml.clone(),
            }
        }
    }
    
    fn get_unicode_char(ch: &Yaml) -> Result<u32> {
        // either "a" or 0x1234 (number)
        if let Some(ch) = ch.as_str() {
            let mut ch_iter = ch.chars();
            let unicode_ch = ch_iter.next();
            if unicode_ch.is_none() || ch_iter.next().is_some() {
                bail!("Wanted unicode char, found string '{}')", ch);
            };
            return Ok( unicode_ch.unwrap() as u32 );
        }
    
        if let Some(num) = ch.as_i64() {
            return Ok( num as u32 );
        }
        bail!("Unicode character '{}' can't be converted to an code point", yaml_to_string(ch, 0));
    }    
}

// Fix: there should be a cache so subsequent library calls don't have to read in the same speech rules
//   likely a cache of size 1 is fine
// Fix: all statics should be gathered together into one structure that is a Mutex
//   for each library call, we should grab a lock on the Mutex in case others try to call
//   at the same time.
//   If this turns out to be something that others actually do, then a cache > 1 would be good

 type RuleTable = HashMap<String, Vec<Box<SpeechPattern>>>;
 type UnicodeTable = Rc<RefCell<HashMap<u32,Vec<Replacement>>>>;
 type FilesAndTimesShared = Rc<RefCell<FilesAndTimes>>;

 #[derive(Debug, Clone, Copy, PartialEq, Eq, Display)]
 pub enum RulesFor {
     Intent,
     Speech,
     OverView,
     Navigation,
     Braille,
 }

 
#[derive(Debug, Clone)]
pub struct FileAndTime {
    file: PathBuf,
    time: SystemTime,
}

impl FileAndTime {
    fn new(file: PathBuf) -> FileAndTime {
        return FileAndTime {
            file,
            time: SystemTime::UNIX_EPOCH,
        }
    }

    // used for debugging preference settings
    pub fn debug_get_file(&self) -> Option<&str> {
        return self.file.to_str();
    }

    pub fn new_with_time(file: PathBuf) -> FileAndTime {
        return FileAndTime {
            time: FileAndTime::get_metadata(&file),
            file,
        }
    }

    pub fn is_up_to_date(&self) -> bool {
        let file_mod_time = FileAndTime::get_metadata(&self.file);
        return self.time >= file_mod_time;
    }

    fn get_metadata(path: &Path) -> SystemTime {
        use std::fs;
        if !cfg!(target_family = "wasm") {
            let metadata = fs::metadata(path);
            if let Ok(metadata) = metadata &&
               let Ok(mod_time) = metadata.modified() {
                    return mod_time;
                }
        }
        return SystemTime::UNIX_EPOCH
    }

}
#[derive(Debug, Default)]
pub struct FilesAndTimes {
    // ft[0] is the main file -- other files are included by it (or recursively)
    // We could be a little smarter about invalidation by tracking what file is the parent (including file),
    // but it seems more complicated than it is worth
    ft: Vec<FileAndTime>
}

impl FilesAndTimes {
    pub fn new(start_path: PathBuf) -> FilesAndTimes {
        let mut ft = Vec::with_capacity(8);
        ft.push( FileAndTime::new(start_path) );
        return FilesAndTimes{ ft };
    }

    /// Returns true if the main file matches the corresponding preference location and files' times are all current
    pub fn is_file_up_to_date(&self, pref_path: &Path, should_ignore_file_time: bool) -> bool {

        // if the time isn't set or the path is different from the preference (which might have changed), return false
        if self.ft.is_empty() || self.as_path() != pref_path {
            return false;
        }
        if should_ignore_file_time || cfg!(target_family = "wasm") {
            return true;
        }
        if  self.ft[0].time == SystemTime::UNIX_EPOCH {
            return false;
        }


        // check the time stamp on the included files -- if the head file hasn't changed, the paths for the included files will be the same
        for file in &self.ft {
            if !file.is_up_to_date() {
                return false;
            }
        }
        return true;
    }

    fn set_files_and_times(&mut self, new_files: Vec<PathBuf>)  {
        self.ft.clear();
        for path in new_files {
            let time = FileAndTime::get_metadata(&path);      // do before move below
            self.ft.push( FileAndTime{ file: path, time })
        }
    }

    /// Mark cached files as stale so the next `read_files()` reloads them.
    pub fn invalidate(&mut self) {
        self.ft.clear();
    }

    pub fn is_valid(&self) -> bool {
        self.ft.is_empty()
    }

    pub fn as_path(&self) -> &Path {
        assert!(!self.ft.is_empty());
        return &self.ft[0].file;
    }

    pub fn paths(&self) -> Vec<PathBuf> {
        return self.ft.iter().map(|ft| ft.file.clone()).collect::<Vec<PathBuf>>();
    }

}


/// `SpeechRulesWithContext` encapsulates a named group of speech rules (e.g, "ClearSpeak")
/// along with the preferences to be used for speech.
pub struct SpeechRules {
    name: RulesFor,
    pub pref_manager: Rc<RefCell<PreferenceManager>>,
    rules: RuleTable,                              // the speech rules used (partitioned into MathML tags in hashmap, then linearly searched)
    rule_files: FilesAndTimes,                     // files that were read
    translate_single_chars_only: bool,             // strings like "half" don't want 'a's translated, but braille does
    unicode_short: UnicodeTable,                   // the short list of rules used for Unicode characters
    unicode_short_files: FilesAndTimesShared,     // files that were read
    unicode_full:  UnicodeTable,                   // the long remaining rules used for Unicode characters
    unicode_full_files: FilesAndTimesShared,      // files that were read
    definitions_files: FilesAndTimesShared,       // files that were read
}

impl fmt::Display for SpeechRules {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        writeln!(f, "SpeechRules '{}'\n{})", self.name, self.pref_manager.borrow())?;
        let mut rules_vec: Vec<(&String, &Vec<Box<SpeechPattern>>)> = self.rules.iter().collect();
        rules_vec.sort_by_key(|(tag_name, _)| *tag_name);
        for (tag_name, rules) in rules_vec {
            writeln!(f, "   {}: #patterns {}", tag_name, rules.len())?;
        };
        return writeln!(f, "   {}+{} unicode entries", self.unicode_short.borrow().len(), self.unicode_full.borrow().len());
    }
}


/// `SpeechRulesWithContext` encapsulates a named group of speech rules (e.g, "ClearSpeak")
/// along with the preferences to be used for speech.
/// Because speech rules can define variables, there is also a context that is carried with them
pub struct SpeechRulesWithContext<'c, 's:'c, 'm:'c> {
    speech_rules: &'s SpeechRules,
    context_stack: ContextStack<'c>,   // current value of (context) variables
    doc: Document<'m>,
    nav_node_id: &'m str,
    nav_node_offset: usize,
    is_nav_node_made_by_intent: bool,   // 'nav_node_offset' is a node that intent made, not a character in a leaf (see `set_id_offsets`)
    pub inside_spell: bool,     // hack to allow 'spell' to avoid infinite loop (see 'spell' implementation in tts.rs)
    pub translate_count: usize, // hack to avoid 'translate' infinite loop (see 'spell' implementation in tts.rs)
    speech_bytes_limit: usize,  // most bytes the speech (or braille) can be (see crate::interface::speech_bytes_limit)
    pub(crate) intent_nodes_limit: usize,  // most nodes the intent tree can have (see crate::interface::intent_nodes_limit)
    pub(crate) intent_nodes_built: usize,  // number of nodes built so far for the intent tree
    pub(crate) intent_depth: usize,        // how many function calls in intents the current one is inside of
    match_depth: usize,         // how many matched rules the current one is inside of (see MAX_MATCH_DEPTH)
}

impl<'c, 's:'c, 'm:'c> fmt::Display for SpeechRulesWithContext<'c, 's,'m> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        writeln!(f, "SpeechRulesWithContext \n{})", self.speech_rules)?;
        return writeln!(f, "   {} context entries, nav node id '({}, {})'", self.context_stack, self.nav_node_id, self.nav_node_offset);
    }
}

thread_local!{
    /// SPEECH_UNICODE_SHORT is shared among several rules, so "RC" is used
    static SPEECH_UNICODE_SHORT: UnicodeTable =
        Rc::new( RefCell::new( HashMap::with_capacity(700) ) );
        
    /// SPEECH_UNICODE_FULL is shared among several rules, so "RC" is used
    static SPEECH_UNICODE_FULL: UnicodeTable =
        Rc::new( RefCell::new( HashMap::with_capacity(6500) ) );
        
    /// BRAILLE_UNICODE_SHORT is shared among several rules, so "RC" is used
    static BRAILLE_UNICODE_SHORT: UnicodeTable =
        Rc::new( RefCell::new( HashMap::with_capacity(500) ) );
        
    /// BRAILLE_UNICODE_FULL is shared among several rules, so "RC" is used
    static BRAILLE_UNICODE_FULL: UnicodeTable =
        Rc::new( RefCell::new( HashMap::with_capacity(4000) ) );

    /// SPEECH_DEFINITION_FILES_AND_TIMES is shared among several rules, so "RC" is used
    static SPEECH_DEFINITION_FILES_AND_TIMES: FilesAndTimesShared =
        Rc::new( RefCell::new(FilesAndTimes::default()) );
        
    /// BRAILLE_DEFINITION_FILES_AND_TIMES is shared among several rules, so "RC" is used
    static BRAILLE_DEFINITION_FILES_AND_TIMES: FilesAndTimesShared =
        Rc::new( RefCell::new(FilesAndTimes::default()) );
        
    /// SPEECH_UNICODE_SHORT_FILES_AND_TIMES is shared among several rules, so "RC" is used
    static SPEECH_UNICODE_SHORT_FILES_AND_TIMES: FilesAndTimesShared =
        Rc::new( RefCell::new(FilesAndTimes::default()) );
        
    /// SPEECH_UNICODE_FULL_FILES_AND_TIMES is shared among several rules, so "RC" is used
    static SPEECH_UNICODE_FULL_FILES_AND_TIMES: FilesAndTimesShared =
        Rc::new( RefCell::new(FilesAndTimes::default()) );
        
    /// BRAILLE_UNICODE_SHORT_FILES_AND_TIMES is shared among several rules, so "RC" is used
    static BRAILLE_UNICODE_SHORT_FILES_AND_TIMES: FilesAndTimesShared =
        Rc::new( RefCell::new(FilesAndTimes::default()) );
        
    /// BRAILLE_UNICODE_FULL_FILES_AND_TIMES is shared among several rules, so "RC" is used
    static BRAILLE_UNICODE_FULL_FILES_AND_TIMES: FilesAndTimesShared =
        Rc::new( RefCell::new(FilesAndTimes::default()) );
        
    /// The current set of speech rules
    // maybe this should be a small cache of rules in case people switch rules/prefs?
    pub static INTENT_RULES: RefCell<SpeechRules> =
            RefCell::new( SpeechRules::new(RulesFor::Intent, true) );

    pub static SPEECH_RULES: RefCell<SpeechRules> =
            RefCell::new( SpeechRules::new(RulesFor::Speech, true) );

    pub static OVERVIEW_RULES: RefCell<SpeechRules> =
            RefCell::new( SpeechRules::new(RulesFor::OverView, true) );

    pub static NAVIGATION_RULES: RefCell<SpeechRules> =
            RefCell::new( SpeechRules::new(RulesFor::Navigation, true) );

    pub static BRAILLE_RULES: RefCell<SpeechRules> =
            RefCell::new( SpeechRules::new(RulesFor::Braille, false) );
}

/// Invalidate speech caches whose paths change when `Language` changes.
pub fn invalidate_speech_language_caches() {
    SPEECH_DEFINITION_FILES_AND_TIMES.with(|files| files.borrow_mut().invalidate());
    SPEECH_UNICODE_SHORT_FILES_AND_TIMES.with(|files| files.borrow_mut().invalidate());
    SPEECH_UNICODE_FULL_FILES_AND_TIMES.with(|files| files.borrow_mut().invalidate());
    INTENT_RULES.with(|rules| rules.borrow_mut().rule_files.invalidate());
    SPEECH_RULES.with(|rules| rules.borrow_mut().rule_files.invalidate());
    OVERVIEW_RULES.with(|rules| rules.borrow_mut().rule_files.invalidate());
    NAVIGATION_RULES.with(|rules| rules.borrow_mut().rule_files.invalidate());
}

/// Invalidate caches whose paths change when `SpeechStyle` changes.
pub fn invalidate_speech_style_caches() {
    SPEECH_RULES.with(|rules| rules.borrow_mut().rule_files.invalidate());
}

/// Invalidate braille caches whose paths change when `BrailleCode` changes.
pub fn invalidate_braille_caches() {
    BRAILLE_DEFINITION_FILES_AND_TIMES.with(|files| files.borrow_mut().invalidate());
    BRAILLE_UNICODE_SHORT_FILES_AND_TIMES.with(|files| files.borrow_mut().invalidate());
    BRAILLE_UNICODE_FULL_FILES_AND_TIMES.with(|files| files.borrow_mut().invalidate());
    BRAILLE_RULES.with(|rules| rules.borrow_mut().rule_files.invalidate());
}

#[cfg(test)]
// Used for testing the cache is invalidated when the language changes in prefs.rs
impl SpeechRules {
    pub(crate) fn rule_files_cache_is_empty(&self) -> bool {
        self.rule_files.is_valid()
    }

    pub(crate) fn definitions_files_cache_is_empty(&self) -> bool {
        self.definitions_files.borrow().is_valid()
    }

    pub(crate) fn definitions_files_cache_path(&self) -> PathBuf {
        self.definitions_files.borrow().as_path().to_path_buf()
    }
}

impl SpeechRules {
    pub fn new(name: RulesFor, translate_single_chars_only: bool) -> SpeechRules {
        let globals = if name == RulesFor::Braille {
            (
                (BRAILLE_UNICODE_SHORT.with(Rc::clone), BRAILLE_UNICODE_SHORT_FILES_AND_TIMES.with(Rc::clone)),
                (BRAILLE_UNICODE_FULL. with(Rc::clone), BRAILLE_UNICODE_FULL_FILES_AND_TIMES.with(Rc::clone)),
                BRAILLE_DEFINITION_FILES_AND_TIMES.with(Rc::clone),
            )
        } else {
            (
                (SPEECH_UNICODE_SHORT.with(Rc::clone), SPEECH_UNICODE_SHORT_FILES_AND_TIMES.with(Rc::clone)),
                (SPEECH_UNICODE_FULL. with(Rc::clone), SPEECH_UNICODE_FULL_FILES_AND_TIMES.with(Rc::clone)),
                SPEECH_DEFINITION_FILES_AND_TIMES.with(Rc::clone),
            )
        };

        return SpeechRules {
            name,
            rules: HashMap::with_capacity(if name == RulesFor::Intent || name == RulesFor::Speech {500} else {50}),                       // lazy load them
            rule_files: FilesAndTimes::default(),
            unicode_short: globals.0.0,       // lazy load them
            unicode_short_files: globals.0.1,
            unicode_full: globals.1.0,        // lazy load them
            unicode_full_files: globals.1.1,
            definitions_files: globals.2,
            translate_single_chars_only,
            pref_manager: PreferenceManager::get(),
        };
}

    pub fn read_files(&mut self) -> Result<()> {
        let check_rule_files = self.pref_manager.borrow().pref_to_string("CheckRuleFiles");
        if check_rule_files != "None" {  // "Prefs" or "All" are other values
            self.pref_manager.borrow_mut().set_preference_files()?;
        }
        let should_ignore_file_time = self.pref_manager.borrow().pref_to_string("CheckRuleFiles") != "All";     // ignore for "None", "Prefs"
        let rule_file = self.pref_manager.borrow().get_rule_file(&self.name).to_path_buf();     // need to create PathBuf to avoid a move/use problem
        if self.rules.is_empty() || !self.rule_files.is_file_up_to_date(&rule_file, should_ignore_file_time) {
            self.rules.clear();
            let files_read = self.read_patterns(&rule_file)?;
            #[cfg(feature = "rule-coverage")]
            for patterns in self.rules.values() {
                for pattern in patterns {
                    crate::rule_coverage::defined_rule(
                        Path::new(&pattern.file_name), &pattern.pattern_name, &pattern.tag_name
                    );
                }
            }
            self.rule_files.set_files_and_times(files_read);
        }

        let pref_manager = self.pref_manager.borrow();
        let unicode_pref_files = if self.name == RulesFor::Braille {pref_manager.get_braille_unicode_file()} else {pref_manager.get_speech_unicode_file()};

        if !self.unicode_short_files.borrow().is_file_up_to_date(unicode_pref_files.0, should_ignore_file_time) {
            self.unicode_short.borrow_mut().clear();
            self.unicode_short_files.borrow_mut().set_files_and_times(self.read_unicode(None, true)?);
        }

        if !self.definitions_files.borrow().is_file_up_to_date(
                            pref_manager.get_definitions_file(self.name != RulesFor::Braille),
                            should_ignore_file_time
        ) {
            self.definitions_files.borrow_mut().set_files_and_times(read_definitions_file(self.name != RulesFor::Braille)?);
        }
        return Ok( () );
    }

    fn read_patterns(&mut self, path: &Path) -> Result<Vec<PathBuf>> {
        // info!("Reading rule file: {}", p.to_str().unwrap());
        let rule_file_contents = read_to_string_shim(path).with_context(|| format!("cannot read file '{}'", path.to_str().unwrap()))?;
        let rules_build_fn = |pattern: &Yaml| {
            self.build_speech_patterns(pattern, path)
                .with_context(||format!("in file {:?}", path.to_str().unwrap()))
        };
        return compile_rule(&rule_file_contents, rules_build_fn)
                .with_context(||format!("in file {:?}", path.to_str().unwrap()));
    }

    fn build_speech_patterns(&mut self, patterns: &Yaml, file_name: &Path) -> Result<Vec<PathBuf>> {
        // Rule::SpeechPatternList
        let Some(patterns_vec) = patterns.as_vec() else {
            bail!(yaml_type_err(patterns, "array"));
        };
        let mut files_read = vec![file_name.to_path_buf()];
        for entry in patterns_vec.iter() {
            if let Some(mut added_files) = SpeechPattern::build(entry, file_name, self)? {
                files_read.append(&mut added_files);
            }
        }
        return Ok(files_read)
    }
    
    fn read_unicode(&self, path: Option<PathBuf>, use_short: bool) -> Result<Vec<PathBuf>> {
        let path = match path {
            Some(p) => p,
            None => {
                // get the path to either the short or long unicode file
                let pref_manager = self.pref_manager.borrow();
                let unicode_files = if self.name == RulesFor::Braille {
                    pref_manager.get_braille_unicode_file()
                } else {
                    pref_manager.get_speech_unicode_file()
                };
                let unicode_files = if use_short {unicode_files.0} else {unicode_files.1};
                unicode_files.to_path_buf()
            }
        };

        // FIX: should read first (lang), then supplement with second (region)
        // info!("Reading unicode file {}", path.to_str().unwrap());
        let unicode_file_contents = read_to_string_shim(&path)?;
        let unicode_build_fn = |unicode_def_list: &Yaml| {
            let Some(unicode_defs) = unicode_def_list.as_vec() else {
                bail!("File '{}' does not begin with an array", yaml_to_type(unicode_def_list));
            };
            let mut files_read = vec![path.to_path_buf()];
            for unicode_def in unicode_defs {
                if let Some(mut added_files) = UnicodeDef::build(unicode_def, &path, self, use_short)
                                                                .with_context(|| {format!("In file {:?}", path.to_str())})? {
                    files_read.append(&mut added_files);
                }
            };
            return Ok(files_read)
        };

        return compile_rule(&unicode_file_contents, unicode_build_fn)
                    .with_context(||format!("in file {:?}", path.to_str().unwrap()));
    }

    pub fn print_sizes() -> String {
        // let _ = &SPEECH_RULES.with_borrow(|rules| {
        //     debug!("SPEECH RULES entries\n");
        //     let rules = &rules.rules;
        //     for (key, _) in rules.iter() {
        //         debug!("key: {}", key);
        //     }
        // });
        let mut answer = rule_size(&SPEECH_RULES, "SPEECH_RULES");
        answer += &rule_size(&INTENT_RULES, "INTENT_RULES");
        answer += &rule_size(&BRAILLE_RULES, "BRAILLE_RULES");
        answer += &rule_size(&NAVIGATION_RULES, "NAVIGATION_RULES");
        answer += &rule_size(&OVERVIEW_RULES, "OVERVIEW_RULES");
        SPEECH_RULES.with_borrow(|rule| {
            answer += &format!("Speech Unicode tables: short={}/{}, long={}/{}\n",
                                rule.unicode_short.borrow().len(), rule.unicode_short.borrow().capacity(),
                                rule.unicode_full.borrow().len(), rule.unicode_full.borrow().capacity());
        });
        BRAILLE_RULES.with_borrow(|rule| {
            answer += &format!("Braille Unicode tables: short={}/{}, long={}/{}\n",
                                rule.unicode_short.borrow().len(), rule.unicode_short.borrow().capacity(),
                                rule.unicode_full.borrow().len(), rule.unicode_full.borrow().capacity());
        });
        return answer;

        fn rule_size(rules: &'static std::thread::LocalKey<RefCell<SpeechRules>>, name: &str) -> String {
            rules.with_borrow(|rule| {
                let hash_map = &rule.rules;
                return format!("{}: {}/{}\n", name, hash_map.len(), hash_map.capacity());
            })
        }
    }
}


/// We track three different lifetimes:
///   'c -- the lifetime of the context and mathml
///   's -- the lifetime of the speech rules (which is static)
///   'r -- the lifetime of the reference (this seems to be key to keep the rust memory checker happy)
impl<'c, 's:'c, 'r, 'm:'c> SpeechRulesWithContext<'c, 's,'m> {
    pub fn new(speech_rules: &'s SpeechRules, doc: Document<'m>, nav_node_id: &'m str, nav_node_offset: usize) -> SpeechRulesWithContext<'c, 's, 'm> {
        let mut context_stack = ContextStack::new(&speech_rules.pref_manager.borrow());
        // the speech for the navigation node is found by speaking from the top, so some rules need to know what is being spoken ("" if not navigating)
        context_stack.base.set_variable("NavNodeId", Value::String(nav_node_id.to_string()));
        return SpeechRulesWithContext {
            speech_rules,
            context_stack,
            doc,
            nav_node_id,
            nav_node_offset,
            is_nav_node_made_by_intent: false,
            inside_spell: false,
            translate_count: 0,
            match_depth: 0,
            speech_bytes_limit: crate::interface::speech_bytes_limit(),
            intent_nodes_limit: crate::interface::intent_nodes_limit(),
            intent_nodes_built: 0,
            intent_depth: 0,
        }
    }

    pub fn get_rules(&mut self) -> &SpeechRules {
        return self.speech_rules;
    }

    pub fn escape_string_for_safety(&self, s: String) -> String {
        return crate::tts::escape_string_for_safety(
            s,
            self.speech_rules.name,
            &self.speech_rules.pref_manager.borrow().get_tts(),
        );
    }

    pub fn get_context(&mut self) -> &mut sxd_xpath_no_unsafe::Context<'c> {
        return &mut self.context_stack.base;
    }

    pub fn get_document(&mut self) -> Document<'m> {
        return self.doc;
    }

    pub fn set_nav_node_offset(&mut self, offset: usize) {
        // debug!("Setting nav node offset to {}", offset);
        self.nav_node_offset = offset;
    }

    /// Find the first rule that matches `mathml` and apply it. Its replacements typically call this for the children.
    pub fn match_pattern<T:TreeOrString<'c, 'm, T>>(&'r mut self, mathml: Element<'c>) -> Result<T> {
        if self.match_depth >= MAX_MATCH_DEPTH {
            bail!("MathML is too deeply nested to process");
        }
        self.match_depth += 1;
        let result = self.find_and_apply_rule(mathml);
        self.match_depth -= 1;
        return result;
    }

    #[inline(always)]     // so that it doesn't need a stack frame of its own (see MAX_CANONICAL_DEPTH)
    fn find_and_apply_rule<T:TreeOrString<'c, 'm, T>>(&'r mut self, mathml: Element<'c>) -> Result<T> {
        // debug!("Looking for a match for: \n{}", mml_to_string(mathml));
        let raw_name = mathml.name();
        let tag_name = as_qname!(raw_name).local_part();
        let rules = &self.speech_rules.rules;

        // start with priority rules that apply to any node (should be a very small number)
        if let Some(rule_vector) = rules.get("!*") &&
           let Some(result) = self.find_match(rule_vector, mathml)? {
                return Ok(result);      // found a match
            }
        
        if let Some(rule_vector) = rules.get(tag_name) &&
           let Some(result) = self.find_match(rule_vector, mathml)? {
                return Ok(result);      // found a match
            }

        // no rules for specific element, fall back to rules for "*" which *should* be present in all rule files as fallback
        if let Some(rule_vector) = rules.get("*") &&
           let Some(result) = self.find_match(rule_vector, mathml)? {
                return Ok(result);      // found a match
            }

        // no rules matched -- poorly written rule file -- let flow through to default error
        return Err( no_match_error(self.speech_rules, mathml) );

        #[inline(never)]     // see MAX_CANONICAL_DEPTH
        fn no_match_error(speech_rules: &SpeechRules, mathml: Element) -> Error {
            // report error message with file name
            let speech_manager = speech_rules.pref_manager.borrow();
            let file_name = speech_manager.get_rule_file(&speech_rules.name);
            // FIX: handle error appropriately 
            return anyhow!("\nNo match found!\nMissing patterns in {} for MathML.\n{}", file_name.to_string_lossy(), mml_to_string(mathml));
        }
    }

    #[inline(never)]     // see MAX_CANONICAL_DEPTH
    fn find_match<T:TreeOrString<'c, 'm, T>>(&'r mut self, rule_vector: &[Box<SpeechPattern>], mathml: Element<'c>) -> Result<Option<T>> {
        for pattern in rule_vector {
            // debug!("Pattern name: {}", pattern.pattern_name);
            // always pushing and popping around the match test would be a little cleaner, but push/pop is relatively expensive,
            //   so we optimize and only push first if the variables are needed to do the match
            if pattern.match_uses_var_defs {
                self.context_stack.push(pattern.var_defs.clone(), mathml)?;
            }
            if is_match(pattern, &self.context_stack.base, mathml)? {
                // debug!("  find_match: FOUND!!!");
                if !pattern.match_uses_var_defs && pattern.var_defs.len() > 0 { // don't push them on twice
                    self.context_stack.push(pattern.var_defs.clone(), mathml)?;
                }
                let result = match self.replace_nav_char(mathml)? {
                    Some(ch) => T::from_string(ch, self.doc),
                    None => pattern.replacements.replace(self, mathml),
                };
                if pattern.var_defs.len() > 0 {
                    self.context_stack.pop();
                }
                return match result {
                    Ok(s) => {
                        #[cfg(feature = "rule-coverage")]
                        crate::rule_coverage::matched_rule(
                            Path::new(&pattern.file_name), &pattern.pattern_name, &pattern.tag_name
                        );
                        // for all except braille and navigation, nav_node_id will be an empty string and will not match
                        if self.nav_node_id.is_empty() {
                            Ok( Some(s) )
                        } else {
                            // if self.nav_node_id == mathml.attribute_value("id").as_deref().unwrap_or_default() {debug!("Matched pattern name/tag: {}/{}", pattern.pattern_name, pattern.tag_name)};
                            Ok ( Some(self.nav_node_adjust(s, mathml)) )
                        }
                    },
                    Err(e) => Err( replacement_error(e, pattern, mathml) ),
                }
            } else if pattern.match_uses_var_defs {
                self.context_stack.pop();
            }
        };
        return Ok(None);    // no matches

        #[inline(never)]     // see MAX_CANONICAL_DEPTH
        fn is_match(pattern: &SpeechPattern, context: &sxd_xpath_no_unsafe::Context, mathml: Element) -> Result<bool> {
            return pattern.pattern.is_true(context, mathml).with_context(|| error_string(pattern, mathml) );
        }

        #[inline(never)]     // see MAX_CANONICAL_DEPTH
        fn replacement_error(e: Error, pattern: &SpeechPattern, mathml: Element) -> Error {
            return e.context(format!(
                "attempting replacement pattern: \"{}\" for \"{}\".\n\
                Replacement\n{}\n...due to matching the MathML\n{} with the pattern\n\
                {}\n\
                The patterns are in {}.\n",
                pattern.pattern_name, pattern.tag_name,
                pattern.replacements.pretty_print_replacements(),
                mml_to_string(mathml), pattern.pattern,
                pattern.file_name
            ));
        }

        fn error_string(pattern: &SpeechPattern, mathml: Element) -> String {
            return format!(
                "error during pattern match using: \"{}\" for \"{}\".\n\
                Pattern is \n{}\nMathML for the match:\n\
                {}\
                The patterns are in {}.\n",
                pattern.pattern_name, pattern.tag_name,
                pattern.pattern,
                mml_to_string(mathml),
                pattern.file_name
            );
        }

    }

    /// The speech for the character of the leaf `mathml` that is at the navigation offset.
    /// Returns None if navigation is not on a character of `mathml`. Then all of `mathml` should be spoken.
    /// An offset is not a character if it is for a node that intent made (see `set_id_offsets`), or if it is past the end of the leaf.
    #[inline(never)]     // see MAX_CANONICAL_DEPTH
    fn replace_nav_char(&'r mut self, mathml: Element<'c>) -> Result<Option<String>> {
        if self.nav_node_offset == 0 || self.is_nav_node_made_by_intent ||
           self.nav_node_id != mathml.attribute_value("id").as_deref().unwrap_or_default() || !is_leaf(mathml) {
            return Ok(None);
        }
        // say the character that was written, not the one it was changed to (see `normalize_numbers`)
        let text = mathml.attribute_value(WRITTEN_NUMBER).as_deref()
                    .unwrap_or(as_str!(crate::canonicalize::as_text(mathml))).to_string();
        let Some(ch) = text.chars().nth(self.nav_node_offset-1) else {
            return Ok(None);
        };
        let ch = self.replace_single_char(ch, mathml)?;
        // debug!("replace_nav_char: ch={} from '{}' with nav_node_offset={}",
        //     ch, crate::canonicalize::as_text(mathml), self.nav_node_offset);
        return Ok(Some(ch));
    }

    /// True if `mathml` is a digit of elementary math that was used to speak the number the digit is in (it isn't the speech for just the digit)
    fn is_speaking_elem_math_number(&self, mathml: Element<'c>) -> bool {
        if name(mathml) != "mn" {
            return false;
        }
        let evaluation = Evaluation::new(&self.context_stack.base, Node::Element(mathml));
        return evaluation.value_of(QName::new("IsReadingElemMathRow")).is_some_and(|value| value.boolean());
    }

    #[inline(never)]     // see MAX_CANONICAL_DEPTH
    fn nav_node_adjust<T:TreeOrString<'c, 'm, T>>(&self, speech: T, mathml: Element<'c>) -> T {
      if let Some(id) = mathml.attribute_value("id") &&
         self.nav_node_id == id &&
         !self.is_speaking_elem_math_number(mathml) {
        // A node that intent made has the id of the node it came from and an offset (see `set_id_offsets`).
        // Otherwise, a non-zero offset is a character in a leaf.
        let is_nav_node = match mathml.attribute_value(crate::navigate::ID_OFFSET) {
            Some(offset) => offset == self.nav_node_offset.to_string().as_str(),
            None => self.nav_node_offset == 0 || (is_leaf(mathml) && !self.is_nav_node_made_by_intent),
        };
        if is_nav_node {
          if self.speech_rules.name == RulesFor::Braille {
            let highlight_style =  self.speech_rules.pref_manager.borrow().pref_to_string("BrailleNavHighlight");
            return T::highlight_braille(speech, highlight_style);
          } else {
            // debug!("nav_node_adjust: id='{}' offset='{}/{}'", id, self.nav_node_offset, offset);
            return T::mark_nav_speech(speech)
          }
        }
      }
      return speech;
    }
    
    fn highlight_braille_string(braille: String, highlight_style: String) -> String {
        // add dots 7 & 8 to the Unicode braille (28xx)
        if &highlight_style == "Off" || braille.is_empty() {
            return braille;
        }
        
        // FIX: this seems needlessly complex. It is much simpler if the char can be changed in place...
        // find first char that can get the dots and add them
        let mut chars = braille.chars().collect::<Vec<char>>();

        // the 'b' for baseline indicator is really part of the previous token, so it needs to be highlighted but isn't because it is not Unicode braille
        let baseline_indicator_hack = PreferenceManager::get().borrow().pref_to_string("BrailleCode") == "Nemeth";
        // debug!("highlight_braille_string: highlight_style={}\n braille={}", highlight_style, braille);
        let mut i_first_modified = 0;
        for (i, ch) in chars.iter_mut().enumerate() {
            let modified_ch = add_dots_to_braille_char(*ch, baseline_indicator_hack);
            if *ch != modified_ch {
                *ch = modified_ch; 
                i_first_modified = i;
                break;
            };
        };

        let mut i_last_modified = i_first_modified;
        if &highlight_style != "FirstChar" {
            // find last char so that we know when to modify the char
            for i in (i_first_modified..chars.len()).rev(){
                let ch = chars[i];
                let modified_ch = add_dots_to_braille_char(ch, baseline_indicator_hack);
                chars[i] = modified_ch;
                if ch !=  modified_ch {
                    i_last_modified = i;
                    break;
                }
            }
        }

        if &highlight_style == "All" {
            // finish going through the string
			#[allow(clippy::needless_range_loop)]  // I don't like enumerate/take/skip here
            for i in i_first_modified+1..i_last_modified {
                chars[i] = add_dots_to_braille_char(chars[i], baseline_indicator_hack);
            };
        }

        let result = chars.into_iter().collect::<String>(); 
        // debug!("    result={}", result);
        return result;

        fn add_dots_to_braille_char(ch: char, baseline_indicator_hack: bool) -> char {
            let as_u32 = ch as u32;
            if (0x2800..0x28FF).contains(&as_u32) {
                return unsafe {char::from_u32_unchecked(as_u32 | 0xC0)};  // safe because we have checked the range
            } else if baseline_indicator_hack && ch == 'b' {
                return '𝑏'
            } else {
                return ch;
            }
        }
    }

    fn mark_nav_speech(speech: String) -> String {
        // add unique markers (since speech is mostly ascii letters and digits, most any symbol will do)
        // it's a bug (but happened during intent generation), we might have identical id's, choose innermost one
        // debug!("mark_nav_speech: adding [[ {} ]] ", &speech);
        if !speech.contains("[[") {
            return "[[".to_string() + &speech + "]]";
        } else {
            return speech
        }
    }

    fn replace<T:TreeOrString<'c, 'm, T>>(&'r mut self, replacement: &Replacement, mathml: Element<'c>) -> Result<T> {
        return Ok(
            match replacement {
                Replacement::Text(t) => T::from_string(t.clone(), self.doc)?,
                Replacement::XPath(xpath) => xpath.replace(self, mathml)?,
                Replacement::TTS(tts) => self.replace_tts(tts, mathml)?,
                Replacement::Intent(intent) => {
                    intent.replace(self, mathml)?                     
                },
                Replacement::Test(test) => {
                    test.replace(self, mathml)?                     
                },
                Replacement::With(with) => {
                    with.replace(self, mathml)?                     
                },
                Replacement::SetVariables(vars) => {
                    vars.replace(self, mathml)?                     
                },
                Replacement::Insert(ic) => {
                    ic.replace(self, mathml)?                     
                },
                Replacement::Translate(id) => {
                    id.replace(self, mathml)?
                },
                Replacement::Phrase(phrase) => {
                    phrase.replace(self, mathml)?
                },
                Replacement::Mmultiscripts(m) => {
                    m.replace(self, mathml)?
                },
            }
        )
    }

    #[inline(never)]     // see MAX_CANONICAL_DEPTH
    fn replace_tts<T:TreeOrString<'c, 'm, T>>(&'r mut self, tts: &TTSCommandRule, mathml: Element<'c>) -> Result<T> {
        let speech = self.speech_rules.pref_manager.borrow().get_tts().replace(tts, &self.speech_rules.pref_manager.borrow(), self, mathml)?;
        return T::from_string(speech, self.doc);
    }

    /// Iterate over all the nodes, concatenating the result strings together with a ' ' between them
    /// If the node is an element, pattern match it
    /// For 'Text' and 'Attribute' nodes, convert them to strings
    fn replace_nodes<T:TreeOrString<'c, 'm, T>>(&'r mut self, nodes: Vec<Node<'c>>, mathml: Element<'c>) -> Result<T> {
        return T::replace_nodes(self, nodes, mathml);
    }

    /// Iterate over all the nodes finding matches for the elements
    /// For this case of returning MathML, everything else is an error
    fn replace_nodes_tree(&'r mut self, nodes: Vec<Node<'c>>, _mathml: Element<'c>) -> Result<Element<'m>> {
        let mut children = Vec::with_capacity(3*nodes.len());   // guess (2 chars/node + space)
        for node in nodes {
            let matched = match node {
                Node::Element(n) => self.match_pattern::<Element<'m>>(n)?,
                Node::Text(t) =>  {
                    let leaf = create_mathml_element(&self.doc, "TEMP_NAME");
                    leaf.set_text(as_str!(t.text()));
                    leaf
                },
                Node::Attribute(attr) => {
                    // debug!("  from attr with text '{}'", attr.value());
                    let leaf = create_mathml_element(&self.doc, "TEMP_NAME");
                    leaf.set_text(as_str!(attr.value()));
                    leaf
                },
                _ => {
                    bail!("replace_nodes: found unexpected node type!!!");
                },
            };
            children.push(matched);
        }

        let result = create_mathml_element(&self.doc, "TEMP_NAME");    // FIX: what name should be used?
        result.append_children(children);
        // debug!("replace_nodes_tree\n{}\n====>>>>>\n", mml_to_string(result));
        return Ok( result );
    }

    fn replace_nodes_string(&'r mut self, nodes: Vec<Node<'c>>, mathml: Element<'c>) -> Result<String> {
        // debug!("replace_nodes: working on {} nodes", nodes.len());
        let mut result = String::with_capacity(3*nodes.len());   // guess (2 chars/node + space)
        let mut first_time = true;
        for node in nodes {
            if first_time {
                first_time = false;
            } else {
                result.push(' ');
            };
            let matched = match node {
                Node::Element(n) => self.match_pattern::<String>(n)?,
                Node::Text(t) =>  self.replace_chars(as_str!(t.text()), mathml)?,
                Node::Attribute(attr) => self.replace_chars(as_str!(attr.value()), mathml)?,
                _ => bail!("replace_nodes: found unexpected node type!!!"),
            };
            result += &matched;
        }
        return Ok( result );
    }

    /// Lookup unicode "pronunciation" of char.
    /// Note: TTS is not supported here (not needed and a little less efficient)
    pub fn replace_chars(&'r mut self, str: &str, mathml: Element<'c>) -> Result<String> {
        if is_quoted_string(str) {  // quoted string -- already translated (set in get_braille_chars)
            return Ok(unquote_string(str).to_string());
        }
        self.replace_chars_escaping_xml_chars(str, mathml)
    }

    fn replace_chars_escaping_xml_chars(&'r mut self, str: &str, mathml: Element<'c>) -> Result<String> {
        let chars = str.chars().collect::<Vec<char>>();
        let rules = self.speech_rules;
        // handled in match_pattern -- temporarily leaving as comments in case something is missed and needed here
        // if self.nav_node_offset > 0 && chars.len() > 1 {
        //     if self.nav_node_offset > chars.len() {
        //         debug!("replace_chars: nav_node_offset {} is larger than string length {}", self.nav_node_offset, chars.len());
        //         self.nav_node_offset = chars.len();
        //     }
        //     let ch = chars[self.nav_node_offset-1];
        //     debug!("replace_chars: adjusted string to '{}' based on nav_node_offset {}", ch, self.nav_node_offset);
        //     if rules.translate_single_chars_only {
        //         return self.replace_single_char(ch, mathml);
        //     } else {
        //         return Ok( ch.to_string() );
        //     }
        // }
        // in a string, avoid "a" -> "eigh", "." -> "point", etc
        if rules.translate_single_chars_only {
            if chars.len() == 1 {
                return self.replace_single_char(chars[0], mathml);
            } else if str != "∃!" {
                // more than one char -- user literal (e.g. mtext); fix up non-breaking space
                let s = str.replace('\u{00A0}', " ").replace(['\u{2061}', '\u{2062}', '\u{2063}', '\u{2064}'], "");
                return Ok(self.escape_string_for_safety(s));
            }
        }

        // Speech only gets here for "∃!", which canonicalization merges. Normally, an intent rule gives it its own words.
        //   Those rules aren't used for LiteralSpeak, ":literal", or navigation by character, so each character is spoken.
        let separator = if rules.translate_single_chars_only {" "} else {""};
        let result = chars.iter()
            .map(|&ch| self.replace_single_char(ch, mathml))
            .collect::<Result<Vec<String>>>()?
            .join(separator);
        return Ok(result);
    }

    /// Run a character's replacement list. `replacements` may borrow a unicode table;
    /// the caller decides whether that borrow is safe across the nested lookup.
    fn finish_replacements(&'r mut self, replacements: &[Replacement], mathml: Element<'c>) -> Result<String> {
        // map across all the parts of the replacement, collect them up into a Vec, and then concat them together
        let result = replacements.iter()
                    .map(|replacement|
                         self.replace(replacement, mathml)
                                .with_context(|| format!("Unicode replacement error: {replacement}")) )
                    .collect::<Result<Vec<String>>>()?
                    .join(" ");
        self.translate_count = 0;     // found a replacement, so not in a loop
        return Ok(result);
    }

    fn replace_single_char(&'r mut self, ch: char, mathml: Element<'c>) -> Result<String> {
        let ch_as_u32 = ch as u32;
        let rules = self.speech_rules;
        // A nested lookup mutably borrows unicode_full only, so a short-table hit can
        // keep this borrow. Letters and operators are in that table and are not copied.
        {
            let unicode_short = rules.unicode_short.borrow();
            if let Some(replacements) = unicode_short.get(&ch_as_u32) {
                return self.finish_replacements(replacements, mathml);
            }
        }
        // debug!("replace_single_char: looking for unicode {} for char '{}'/{:#06x}", rules.name, ch, ch_as_u32);

        // see if it in the full unicode table (if it isn't loaded already)
        let (unicode_full_path, should_ignore_file_time) = {
            let pref_manager = rules.pref_manager.borrow();
            let unicode_pref_files = if rules.name == RulesFor::Braille {pref_manager.get_braille_unicode_file()} else {pref_manager.get_speech_unicode_file()};
            let should_ignore_file_time = pref_manager.pref_to_string("CheckRuleFiles") != "All";
            (unicode_pref_files.1.to_path_buf(), should_ignore_file_time)
        };
        // A nested lookup mutably borrows this map only when it also decides the file must be
        // read (a capital spelling its lowercase, while the table is still empty or stale).
        // Copy the rule on that path so the two lookups are not borrowing it at once. Once the
        // file is loaded, the nested lookup only borrows it immutably and the rule is not copied.
        let needs_full_read = rules.unicode_full.borrow().is_empty() || !rules.unicode_full_files.borrow().is_file_up_to_date(&unicode_full_path, should_ignore_file_time);
        if needs_full_read {
            info!("*** Loading full unicode {} for char '{}'/{:#06x}", rules.name, ch, ch_as_u32);
            rules.unicode_full.borrow_mut().clear();
            let files_read = rules.read_unicode(None, false)?;
            rules.unicode_full_files.borrow_mut().set_files_and_times(files_read);
            // when debugging, run a check across the short and full tables to ensure no characters are repeated
            if cfg!(debug_assertions) {
                let unicode_short = rules.unicode_short.borrow();
                let unicode_full = rules.unicode_full.borrow();
                for ch in unicode_short.keys() {
                    if unicode_full.get(ch).is_some() {
                        error!("*** Character '{}' (0x{:X}) is repeated in both short and full unicode tables", *ch, *ch);
                    }
                }
            }
            info!("# Unicode defs = {}/{}", rules.unicode_short.borrow().len(), rules.unicode_full.borrow().len());
            if let Some(replacements) = rules.unicode_full.borrow().get(&ch_as_u32).cloned() {
                return self.finish_replacements(&replacements, mathml);
            }
        } else {
            let unicode_full = rules.unicode_full.borrow();
            if let Some(replacements) = unicode_full.get(&ch_as_u32) {
                return self.finish_replacements(replacements, mathml);
            }
        }
        self.translate_count = 0;     // not in loop
        // debug!("*** Did not find unicode {} for char '{}'/{:#06x}", rules.name, ch, ch_as_u32);
        // The chars used to spell an undefined char (see below) must stay as they are if they aren't defined to avoid a loop
        let is_used_in_spelling = matches!(ch, '\\' | 'x' | 'y' | '0'..='9' | 'a'..='f');
        if rules.translate_single_chars_only || is_used_in_spelling {
            return Ok(self.escape_string_for_safety(String::from(ch)));
        } else if ('\u{2800}'..='\u{28ff}').contains(&ch) {   // braille -- leave as braille
            return Ok(self.escape_string_for_safety(String::from(ch)));
        } else if matches!(rules.pref_manager.borrow().pref_to_string("BrailleCode").as_str(), "LaTeX" | "ASCIIMath") {
            // LaTeX and ASCIIMath are print notations that take any Unicode character (and their
            // input parsers read it back), so the character is written as is, not spelled in hex
            return Ok(self.escape_string_for_safety(String::from(ch)));
        } else {
            // Undefined print char: spell the code point with no quotes.
            // BMP is four hex digits (\xhhhh); above the BMP is six (\yhhhhhh).
            let spelling = if ch_as_u32 < 1 << 16 {
                format!("\\x{ch_as_u32:04x}")
            } else {
                format!("\\y{ch_as_u32:06x}")
            };
            return self.replace_chars(&spelling, mathml);
        }
    }
}

/// The replacement of `str` when every char in it is in the short unicode table and its replacements are only text
/// (most chars). Then the replacements can be joined without making a `SpeechRulesWithContext`, which takes much longer
/// than the lookups (it sets up an XPath context with all the preferences and functions).
/// Returns None if a char needs that (it has a test or isn't in the short table), and the caller does the full replacement.
/// This gives the same result as `replace_chars` for those chars (see `finish_replacements`).
fn replace_chars_with_text_only(rules: &SpeechRules, str: &str) -> Option<String> {
    if rules.translate_single_chars_only || is_quoted_string(str) {
        return None;
    }
    let unicode_short = rules.unicode_short.borrow();
    let mut result = String::with_capacity(3 * str.len());
    for ch in str.chars() {
        let replacements = unicode_short.get(&(ch as u32))?;
        for (i, replacement) in replacements.iter().enumerate() {
            let Replacement::Text(text) = replacement else {
                return None;
            };
            if i > 0 {
                result.push(' ');
            }
            result.push_str(text);
        }
    }
    return Some(result);
}

/// Hack to allow replacement of `str` with braille chars.
pub fn braille_replace_chars(str: &str, mathml: Element) -> Result<String> {
    return BRAILLE_RULES.with(|rules| {
        let rules = rules.borrow();
        let result = match replace_chars_with_text_only(&rules, str) {
            Some(braille) => Ok(braille),
            None => {
                let new_package = Package::new();
                let mut rules_with_context = SpeechRulesWithContext::new(&rules, new_package.as_document(), "", 0);
                rules_with_context.replace_chars(str, mathml)
            },
        };
        return match result {
            Ok(s) => Ok(
                s.replace(CONCAT_STRING, "")
                 .replace(CONCAT_INDICATOR, "") 
                 .replace(POSTFIX_CONCAT_STRING, "")
                 .replace(POSTFIX_CONCAT_INDICATOR, "")
            ),
            Err(e) => Err(e),
        }                   
    })
}



#[cfg(test)]
mod tests {
    #[allow(unused_imports)]
    use crate::init_logger;

    use super::*;

    #[test]
    fn match_uses_only_own_variables() {
        // Evaluating a rule's variables is slow, so it should only be done before the match if the match uses one of them.
        // A preference or a variable with a longer name isn't one of them.
        let match_uses_var_defs = |match_str: &str| {
            let str = format!(r#"{{name: test, tag: mn, match: "{match_str}", variables: [Count: "count(../*)", Text: "."], replace: [x: "$Count"]}}"#);
            let doc = YamlLoader::load_from_str(&str).unwrap();
            let mut rules = SpeechRules::new(RulesFor::Speech, true);
            SpeechPattern::build(&doc[0], Path::new("testing"), &mut rules).unwrap();
            return rules.rules["mn"][0].match_uses_var_defs;
        };
        assert!(match_uses_var_defs("$Count=1"));
        assert!(match_uses_var_defs("$Verbosity='Terse' and string-length($Text)=1"));
        assert!(!match_uses_var_defs("."));
        assert!(!match_uses_var_defs("$Verbosity='Terse'"));
        assert!(!match_uses_var_defs("$CountOfRows=1 and $Text-2='x'"));
    }

    #[test]
    fn literal_text_in_intent() {
        // If the only child in an 'intent' is literal text, it is the text of the new element, as it is with 'x: "text()"'.
        // It doesn't matter what the name is or how the text is found.
        assert_eq!(replace_intent(r#"{name: "mo", children: [t: "-"]}"#), "mo:-");
        assert_eq!(replace_intent(r#"{xpath-name: "'mo'", children: [t: "-"]}"#), "mo:-");
        assert_eq!(replace_intent(r#"{name: "mo", children: [test: {if: "true()", then: [t: "-"]}]}"#), "mo:-");
        assert_eq!(replace_intent(r#"{name: "chemical-formula-operator", children: [t: "-"]}"#), "chemical-formula-operator:-");
        assert_eq!(replace_intent(r#"{name: "mo", children: [x: "text()"]}"#), "mo:+");
        // literal text next to other children needs to be in an element
        assert_eq!(replace_intent(r#"{name: "plus", children: [t: "a", t: "b"]}"#), "plus(mi:a mi:b)");
        // an 'mi' created by a nested intent is still a child
        assert_eq!(replace_intent(r#"{name: "plus", children: [intent: {name: "mi", children: [t: "a"]}]}"#), "plus(mi:a)");

        /// Returns the names and text of what `intent` creates for <mo>+</mo>
        fn replace_intent(intent: &str) -> String {
            crate::interface::set_rules_dir(crate::abs_rules_dir_path()).unwrap();
            let intent = Intent::build(&YamlLoader::load_from_str(intent).unwrap()[0]).unwrap();
            let package = Package::new();
            let mo = create_mathml_element(&package.as_document(), "mo");
            mo.set_text("+");
            return INTENT_RULES.with(|rules| {
                let rules = rules.borrow();
                let new_package = Package::new();
                let mut rules_with_context = SpeechRulesWithContext::new(&rules, new_package.as_document(), "", 0);
                return summary(intent.replace::<Element>(&mut rules_with_context, mo).unwrap());
            });
        }

        fn summary(element: Element) -> String {
            let contents = element.children().iter().map(|child| match child {
                ChildOfElement::Element(child) => summary(*child),
                ChildOfElement::Text(text) => format!(":{}", as_str!(text.text())),
                _ => "?".to_string(),
            }).collect::<Vec<String>>().join(" ");
            let is_text = contents.starts_with(':');
            return if is_text {format!("{}{}", name(element), contents)} else {format!("{}({})", name(element), contents)};
        }
    }

    /// Checks that each rule, written in YAML, can't be built, and that the error message has the expected text.
    fn check_rule_errors(rules_and_errors: &[(&str, &str)]) {
        for (yaml, expected) in rules_and_errors {
            let doc = YamlLoader::load_from_str(yaml).unwrap();
            let mut rules = SpeechRules::new(RulesFor::Speech, true);
            match SpeechPattern::build(&doc[0], Path::new("testing"), &mut rules) {
                Ok(_) => panic!("There should be an error in the rule: {yaml}"),
                Err(e) => check_message(yaml, &crate::errors_to_string(&e), expected),
            }
        }
    }

    /// The same as `check_rule_errors`, but only the contents of the rule's 'replace' is given.
    fn check_replace_errors(replacements_and_errors: &[(&str, &str)]) {
        for (replacement, expected) in replacements_and_errors {
            let rule = format!("{{name: a-name, tag: mi, match: '.', replace: [{replacement}]}}");
            check_rule_errors(&[(&rule, "value for 'replace' in rule (mi: a-name)"), (&rule, expected)]);
        }
    }

    fn check_message(input: &str, message: &str, expected: &str) {
        assert!(message.contains(expected), "\nInput: {input}\nExpected in the message: {expected}\nMessage: {message}");
    }

    #[test]
    fn rule_errors() {
        // A rule with a missing or bad part should say which part it is.
        check_rule_errors(&[
            ("~", "Expected a rule, found an empty value (two consecutive '-'s?)"),
            ("{tag: mi, match: '.', replace: [t: x]}", "Errors trying to find 'name' in:"),
            ("{name: a, match: '.', replace: [t: x]}", "Errors trying to find 'tag' in:"),
            ("{name: a, tag: [mi, 1], match: '.', replace: [t: x]}", "tag name '1' is not a string in:"),
            ("{name: a, tag: mi, replace: [t: x]}", "Did not find 'match' in"),
            ("{name: a, tag: mi, match: '.'}", "Did not find 'replace' in"),
            ("{name: a, tag: mi, match: {b: c}, replace: [t: x]}", "value for 'match' in rule (mi: a)"),
            ("{name: a, tag: mi, match: {b: c}, replace: [t: x]}", "Bad value when trying to create an xpath:"),
        ]);
    }

    #[test]
    fn rule_variables_errors() {
        // Errors in 'variables' should name the rule and say what is wrong with the definition.
        check_rule_errors(&[
            ("{name: a, tag: mi, match: '.', variables: 3, replace: [t: x]}", "value for 'variables' in rule (mi: a)"),
            ("{name: a, tag: mi, match: '.', variables: 3, replace: [t: x]}", "'variables' is not an array of {name: xpath-value} definitions."),
            ("{name: a, tag: mi, match: '.', variables: [3], replace: [t: x]}", "definition is not a key/value pair. Found   3"),
            ("{name: a, tag: mi, match: '.', variables: [{B: '1', C: '2'}], replace: [t: x]}", "definition is not a key/value pair. Found   B:"),
            ("{name: a, tag: mi, match: '.', variables: [{3: '1'}], replace: [t: x]}", "definition name is not a string:   3"),
            ("{name: a, tag: mi, match: '.', variables: [{B: [1]}], replace: [t: x]}", "definition value is not a string, boolean, or number. Found   [1]"),
        ]);
    }

    #[test]
    fn replacement_errors() {
        // Each entry of 'replace' should be one known command with a value.
        check_replace_errors(&[
            ("3", "expected a key/value pair. Found 3."),
            ("{}", "No key/value pairs found for key 'replace'."),
            ("{t: x, x: y}", "Should only be one key/value pair for the replacement."),
            ("3: x", "replacement key(e.g, 't') is not a string"),
            ("foo: x", "Unknown 'replace' command (foo) with value: x"),
            ("t: x, foo: x", "replacement #2 of 2"),
        ]);
    }

    #[test]
    fn wrong_type_errors() {
        // If something should be a string, the message should say what was found instead.
        check_replace_errors(&[
            ("t: 3", "Expected string, found integer='3'"),
            ("t: 1.5", "Expected string, found real='1.5'"),
            ("t: true", "Expected string, found boolean='true'"),
            ("t: ~", "Expected string, found Null"),
            ("t: []", "Expected string, found array with no entries"),
            ("t: [a]", "Expected string, found array with the entry: string='a'"),
            ("t: [a, b]", "Expected string, found array with 2 entries. First entry: string='a'"),
            ("t: {}", "Expected string, found dictionary with 0 pairs. A pair: no pairs"),
            ("t: {a: b}", "Expected string, found dictionary with 1 pair. A pair: (string='a', string='b')"),
        ]);
    }

    #[test]
    fn insert_intent_with_errors() {
        // Commands that need a dictionary should say which key is missing.
        check_replace_errors(&[
            ("insert: ''", "'insert' value should be a dictionary with keys 'nodes' and 'replace'. Found \"\""),
            ("insert: {replace: [t: x]}", "Missing 'nodes' as part of 'insert'."),
            ("insert: {nodes: '*'}", "Missing 'replace' as part of 'insert'."),
            ("intent: [a]", "Array found for contents of 'intent'"),
            ("intent: {children: [t: x]}", "Missing 'name' or 'xpath-name' as part of 'intent'."),
            ("intent: {name: a}", "Missing 'children' as part of 'intent'."),
            ("with: [a]", "Array found for contents of 'with'"),
            ("with: {replace: [t: x]}", "Missing 'variables' as part of 'with'."),
            ("with: {variables: [A: '1']}", "Missing 'replace' as part of 'with'."),
            ("set_variables: ''", "'set_variables' -- should be an array of variable name, xpath value"),
        ]);
    }

    #[test]
    fn phrase_errors() {
        // A phrase needs exactly one key, and a quote mark in it would end the XPath string that is made from it.
        check_replace_errors(&[
            ("phrase: ~", "Should be the key for a phrase or a dictionary with 'key' (or 'xpath-key') and 'slots'. Found ~"),
            ("phrase: {slots: [t: x]}", "Missing 'key' or 'xpath-key'"),
            ("phrase: {key: a, xpath-key: b}", "Only one of 'key' and 'xpath-key' can be used"),
            ("phrase: \"a'b\"", "The key \"a'b\" for a phrase can't contain a quote mark"),
        ]);
    }

    #[test]
    fn mmultiscripts_errors() {
        // 'process-order' has to list each of the three phases once.
        check_replace_errors(&[
            ("mmultiscripts: ''", "'mmultiscripts' value should be a dictionary with keys 'process-order', 'base',"),
            ("mmultiscripts: {base: [t: x]}", "mmultiscripts requires 'process-order: [base, prescripts, postscripts]'"),
            ("mmultiscripts: {process-order: base}", "must be an array of three phase names (base, prescripts, postscripts); found base"),
            ("mmultiscripts: {process-order: [base]}", "must list exactly three phases; found 1"),
            ("mmultiscripts: {process-order: [base, 2, prescripts]}", "mmultiscripts 'process-order' entry #2"),
            ("mmultiscripts: {process-order: [base, foo, prescripts]}", "unknown phase 'foo'; expected base, prescripts, or postscripts"),
            ("mmultiscripts: {process-order: [base, base, prescripts]}", "lists 'base' more than once"),
            ("mmultiscripts: {process-order: [prescripts, prescripts, base]}", "lists 'prescripts' more than once"),
            ("mmultiscripts: {process-order: [postscripts, postscripts, base]}", "lists 'postscripts' more than once"),
        ]);
    }

    #[test]
    fn test_command_errors() {
        // 'test' should say which key is missing or not allowed.
        check_replace_errors(&[
            ("test: 3", "Value for 'test:' is neither a dictionary or an array."),
            ("test: [3]", "Value for array entry in 'test:' must be a dictionary/contain keys"),
            ("test: []", "No entries for 'test:'"),
            ("test: {if: a}", "Missing one of 'then'/'then_test:' as part of 'test:'"),
            ("test: {foo: a}", "Missing one of 'else'/'else_test:' as part of 'test:'"),
            ("test: {if: a, then: [t: x], then_test: [t: x]}", "Only one of 'then' or 'then_test' is allowed as part of 'test'."),
            ("test: {if: a, foo: b, then: [t: x]}", "was found in the 'then' clause of 'test'"),
            ("test: [{if: a, then: [t: x]}, {else: [t: x], foo: b}]", "was found the 'else' clause of 'test'"),
            ("test: [{if: a, then: [t: x]}, {else: [t: y]}, {else_if: b, then: [t: z]}]", "'else'/'else_test' is not in the last entry of 'test:'"),
            ("test: [{if: a, then: [t: x], else: [t: y]}, {else_if: b, then: [t: z]}]", "'else'/'else_test' is not in the last entry of 'test:'"),
            ("test: [{if: a, then: [t: x]}, {else_test: {if: b, then: [t: y]}}, {else: [t: z]}]", "'else'/'else_test' is not in the last entry of 'test:'"),
        ]);
    }

    #[test]
    fn unicode_definition_errors() {
        // An entry in a unicode file should be one character, characters, or a range, with replacements that can be built.
        let definitions_and_errors = [
            ("3", "Expected a unicode definition (e.g, '+':[t: \"plus\"]'), found 3"),
            ("{a: [t: x], b: [t: x]}", "Expected a unicode definition (e.g, '+':[t: \"plus\"]'), found a: [t: x]"),
            ("{'': [t: x]}", "Empty character definition. Replacement is [t: x]"),
            ("{'a-c-e': [t: x]}", "Character range definition has more than one '-': 'a-c-e'"),
            ("{'a-c': [foo: x]}", "In definition of char: 'a-c'"),
            ("{'abc': [foo: x]}", "In definition of char: 'abc'"),
            ("{'a': [foo: x]}", "In definition of char: 'a' (0x"),
            ("{[a]: [t: x]}", "Unicode character '[a]' can't be converted to an code point"),
        ];
        for (yaml, expected) in definitions_and_errors {
            let doc = YamlLoader::load_from_str(yaml).unwrap();
            let rules = SpeechRules::new(RulesFor::Speech, true);
            match UnicodeDef::build(&doc[0], Path::new("testing"), &rules, true) {
                Ok(_) => panic!("There should be an error in the definition: {yaml}"),
                Err(e) => check_message(yaml, &crate::errors_to_string(&e), expected),
            }
        }
    }

    #[test]
    fn xpath_errors() {
        // A bad XPath should say what doesn't match, not just that it couldn't be compiled.
        let xpaths_and_errors = [
            ("", "\nxpath is empty string"),
            (" ", "\nxpath is empty string"),
            ("'a", "\nmissing \"'\""),
            ("\"a", "\nmissing '\"'"),
            ("a\"", "\nmissing '\"'"),
            ("π)", "\nExtra ')' found after 'π'"),
            ("a]", "\nExtra ']' found after 'a'"),
            ("(a[b)", "\nUnclosed brackets found at '(a[b'"),
            ("[a(b]", "\nUnclosed parens found at '[a(b'"),
            ("(a", "Could not compile XPath for pattern:\n(a"),
            ("DEBUG(a", "didn't find matching closing paren"),
            ("DEBUG(a\\", "last char is escape char"),
        ];
        for (xpath, expected) in xpaths_and_errors {
            match MyXPath::new(xpath.to_string()) {
                Ok(_) => panic!("There should be an error in the XPath: {xpath}"),
                Err(e) => check_message(xpath, &crate::errors_to_string(&e), expected),
            }
        }
    }

    #[test]
    fn test_read_statement() {
        let str = r#"---
        {name: default, tag: math, match: ".", replace: [x: "./*"] }"#;
        let doc = YamlLoader::load_from_str(str).unwrap();
        assert_eq!(doc.len(), 1);
        let mut rules = SpeechRules::new(RulesFor::Speech, true);

        SpeechPattern::build(&doc[0], Path::new("testing"), &mut rules).unwrap();
        assert_eq!(rules.rules["math"].len(), 1, "\nshould only be one rule");

        let speech_pattern = &rules.rules["math"][0];
        assert_eq!(speech_pattern.pattern_name, "default", "\npattern name failure");
        assert_eq!(speech_pattern.tag_name, "math", "\ntag name failure");
        assert_eq!(speech_pattern.pattern.rc.string, ".", "\npattern failure");
        assert_eq!(speech_pattern.replacements.replacements.len(), 1, "\nreplacement failure");
        assert_eq!(speech_pattern.replacements.replacements[0].to_string(), r#""./*""#, "\nreplacement failure");
    }

    #[test]
    fn test_read_statements_with_replace() {
        let str = r#"---
        {name: default, tag: math, match: ".", replace: [x: "./*"] }"#;
        let doc = YamlLoader::load_from_str(str).unwrap();
        assert_eq!(doc.len(), 1);
        let mut rules = SpeechRules::new(RulesFor::Speech, true);
        SpeechPattern::build(&doc[0], Path::new("testing"), &mut rules).unwrap();

        let str = r#"---
        {name: default, tag: math, match: ".", replace: [t: "test", x: "./*"] }"#;
        let doc2 = YamlLoader::load_from_str(str).unwrap();
        assert_eq!(doc2.len(), 1);
        SpeechPattern::build(&doc2[0], Path::new("testing"), &mut rules).unwrap();
        assert_eq!(rules.rules["math"].len(), 1, "\nfirst rule not replaced");

        let speech_pattern = &rules.rules["math"][0];
        assert_eq!(speech_pattern.pattern_name, "default", "\npattern name failure");
        assert_eq!(speech_pattern.tag_name, "math", "\ntag name failure");
        assert_eq!(speech_pattern.pattern.rc.string, ".", "\npattern failure");
        assert_eq!(speech_pattern.replacements.replacements.len(), 2, "\nreplacement failure");
    }

    #[test]
    fn test_read_statements_with_add() {
        let str = r#"---
        {name: default, tag: math, match: ".", replace: [x: "./*"] }"#;
        let doc = YamlLoader::load_from_str(str).unwrap();
        assert_eq!(doc.len(), 1);
        let mut rules = SpeechRules::new(RulesFor::Speech, true);
        SpeechPattern::build(&doc[0], Path::new("testing"), &mut rules).unwrap();

        let str = r#"---
        {name: another-rule, tag: math, match: ".", replace: [t: "test", x: "./*"] }"#;
        let doc2 = YamlLoader::load_from_str(str).unwrap();
        assert_eq!(doc2.len(), 1);
        SpeechPattern::build(&doc2[0], Path::new("testing"), &mut rules).unwrap();
        assert_eq!(rules.rules["math"].len(), 2, "\nsecond rule not added");

        let speech_pattern = &rules.rules["math"][0];
        assert_eq!(speech_pattern.pattern_name, "default", "\npattern name failure");
        assert_eq!(speech_pattern.tag_name, "math", "\ntag name failure");
        assert_eq!(speech_pattern.pattern.rc.string, ".", "\npattern failure");
        assert_eq!(speech_pattern.replacements.replacements.len(), 1, "\nreplacement failure");
    }

    #[test]
    fn test_debug_no_debug() {
        let str = r#"*[2]/*[3][text()='3']"#;
        let result = MyXPath::add_debug_string_arg(str);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), str);
    }

    #[test]
    fn test_debug_no_debug_with_quote() {
        let str = r#"*[2]/*[3][text()='(']"#;
        let result = MyXPath::add_debug_string_arg(str);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), str);
    }

    #[test]
    fn test_debug_no_quoted_paren() {
        let str = r#"DEBUG(*[2]/*[3][text()='3'])"#;
        let result = MyXPath::add_debug_string_arg(str);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), r#"DEBUG(*[2]/*[3][text()='3'], "*[2]/*[3][text()='3']")"#);
    }

    #[test]
    fn test_debug_quoted_paren() {
        let str = r#"DEBUG(*[2]/*[3][text()='('])"#;
        let result = MyXPath::add_debug_string_arg(str);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), r#"DEBUG(*[2]/*[3][text()='('], "*[2]/*[3][text()='(']")"#);
    }

    #[test]
    fn test_debug_quoted_paren_before_paren() {
        let str = r#"DEBUG(ClearSpeak_Matrix = 'Combinatorics') and IsBracketed(., '(', ')')"#;
        let result = MyXPath::add_debug_string_arg(str);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), r#"DEBUG(ClearSpeak_Matrix = 'Combinatorics', "ClearSpeak_Matrix = 'Combinatorics'") and IsBracketed(., '(', ')')"#);
    }


// zipped files do NOT include "zz", hence we need to exclude this test
cfg_if::cfg_if! {if #[cfg(not(feature = "include-zip"))] {  
    #[test]
    fn test_up_to_date() {
        use crate::interface::*;
        // Use a copy of the rules -- writing to a file that something else is reading can fail, or the reader might get a partial file
        let temp_rules_dir = crate::prefs::TempRulesDir::new();     // also restores the state when the test exits
        set_rules_dir(temp_rules_dir.path().to_str().unwrap()).unwrap();
        set_preference("Language", "zz-aa").unwrap();
        // not much is support in zz
        if let Err(e) = set_mathml("<math><mi>x</mi></math>") {
            error!("{}", crate::errors_to_string(&e));
            panic!("Should not be an error in setting MathML")
        }

        set_preference("CheckRuleFiles", "All").unwrap();
        assert!(!is_file_time_same(), "file's time did not get updated");
        set_preference("CheckRuleFiles", "None").unwrap();
        assert!(is_file_time_same(), "file's time was wrongly updated (preference 'CheckRuleFiles' should have prevented updating)");

        // change a file, cause read_files to be called, and return if MathCAT noticed the change and updated its time
        fn is_file_time_same() -> bool {
            // read and write a unicode file in a test dir
            // files are read in due to setting the MathML

            use std::time::Duration;
            return SPEECH_RULES.with(|rules| {
                let start_main_file = rules.borrow().unicode_short_files.borrow().ft[0].clone();
                assert!(!start_main_file.file.starts_with(crate::abs_rules_dir_path()), "The real rules shouldn't be modified");
                std::thread::sleep(Duration::from_millis(50));       // make sure the time differs from when the file was copied

                // open the file, read all the contents, then write them back so the time changes
                let contents = std::fs::read(&start_main_file.file).unwrap_or_else(|_| panic!("Failed to read file {} during test", start_main_file.file.to_string_lossy()));
                std::fs::write(start_main_file.file, contents).unwrap();
                std::thread::sleep(Duration::from_millis(50));       // pause a little to make sure the time changes

                // speak should cause the file stored to have a new time
                if let Err(e) = get_spoken_text() {
                    error!("{}", crate::errors_to_string(&e));
                    panic!("Should not be an error in speech")
                }
                return rules.borrow().unicode_short_files.borrow().ft[0].time == start_main_file.time;
            });
        }    
    }
}}

    // #[test]
    // fn test_nested_debug_quoted_paren() {
    //     let str = r#"DEBUG(*[2]/*[3][DEBUG(text()='(')])"#;
    //     let result = MyXPath::add_debug_string_arg(str);
    //     assert!(result.is_ok());
    //     assert_eq!(result.unwrap(), r#"DEBUG(*[2]/*[3][DEBUG(text()='(')], "DEBUG(*[2]/*[3][DEBUG(text()='(')], \"text()='(')]\")"#);
    // }

}
