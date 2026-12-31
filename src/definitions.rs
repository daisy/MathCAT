//! # Definitions module
//! This module is responsible for reading in the definitions files and converting them to either vectors or hashmaps so that
//! the definitions can be used by the program.
//!
//! ## Leaked Implementation Details
//! There is no escaping some implementation details.
//! Because these definitions are stored in global variables, the variables need to be protected
//!   in some way so they can be written at runtime when the files are read.
//!   This is done by putting them inside of a lock (`thread_local`).
//!
//! Each global is a `RefCell<Definitions>`, so access means calling `with` on the global and then borrowing it.
//!
//! The definitions are put inside of two global variables: [`SPEECH_DEFINITIONS`] and [`BRAILLE_DEFINITIONS`].
//!
//! //! Note: some of the variables are `vec`s and some are `hashset`s.
//! Numbers are typically vectors so that indexing a digit is easy.
//! Others such as `functions_names` are a hashset because you just want to know if an `mi` is a known name or not.
//! The functions `as_vec` and `as_hashset` should be used on the appropriate variable.
//! ## Names
//! The names of "variables" in the definition files use camel case (e.g., "FunctionNames"). In the code, to fit with rust
//! naming conventions, snake case is used (e.g, "function_names"). 
//!
//! See the struct [`Definitions`] for the variables that are read in.
#![allow(clippy::needless_return)]

use yaml_rust::yaml::Hash;
use yaml_rust::Yaml;
use crate::errors::*;
use crate::prefs::*;
use std::{cell::RefCell, cell::RefMut};
use std::path::{Path, PathBuf};
use std::collections::{HashMap, HashSet};
use crate::shim_filesystem::read_to_string_shim;

/// The name of the map of pronunciations in definitions.yaml. It is the only definition that is a map of maps.
pub const PRONUNCIATIONS: &str = "Pronunciations";

#[derive(Debug, Clone)]
pub enum DefinitionCollection {
    Vec(Vec<String>),
    Set(HashSet<String>),
    Map(HashMap<String, String>),
}

/// Global structure containing all of the definitions.
/// Each field in the structure corresponds to a named value read in from the `definitions.yaml` files.
///
/// The names of "variables" in the definition files use camel case (e.g., "FunctionNames"). In the code, to fit with rust
/// naming conventions, snake case is used (e.g, "function_names").
///
/// There should only be two instances of this structure ([`SPEECH_DEFINITIONS`] and [`BRAILLE_DEFINITIONS`])
// FIX: this probably can done with a macro to remove all the repetition
pub struct Definitions {
    pub name_to_var_mapping: HashMap<String, DefinitionCollection>,
}

impl Default for Definitions {
    fn default() -> Self {
        Definitions {
            name_to_var_mapping: HashMap::with_capacity(30),
        }
    }
}

impl Definitions {
    pub fn get_hashset(&self, name: &str) -> Option<&HashSet<String>> {
        match self.name_to_var_mapping.get(name)? {
            DefinitionCollection::Set(set) => Some(set),
            _ => None,
        }
    }

    pub fn get_hashmap(&self, name: &str) -> Option<&HashMap<String, String>> {
        match self.name_to_var_mapping.get(name)? {
            DefinitionCollection::Map(map) => Some(map),
            _ => None,
        }
    }

    pub fn get_vec(&self, name: &str) -> Option<&Vec<String>> {
        match self.name_to_var_mapping.get(name)? {
            DefinitionCollection::Vec(vec) => Some(vec),
            _ => None,
        }
    }
}

thread_local!{
    /// Global variable containing all of the definitions.
    /// See [`Definitions`] for more details.
    pub static SPEECH_DEFINITIONS: RefCell<Definitions> = RefCell::new( Definitions::default() );
    pub static BRAILLE_DEFINITIONS: RefCell<Definitions> = RefCell::new( Definitions::default() );
}

/// Reads the `definitions.yaml` files specified by current_files -- these are presumed to need updating. 
///
/// If there is a failure during read, the error is propagated to the caller
pub fn read_definitions_file(use_speech_defs: bool) -> Result<Vec<PathBuf>> {
    // for each file in `locations`, read the contents and process them
    let pref_manager = PreferenceManager::get();
    let pref_manager = pref_manager.borrow();
    let file_path = pref_manager.get_definitions_file(use_speech_defs);
    let definitions = if use_speech_defs {&SPEECH_DEFINITIONS} else {&BRAILLE_DEFINITIONS};
    definitions.with( |defs| defs.borrow_mut().name_to_var_mapping.clear() );
    let files_read = read_one_definitions_file(use_speech_defs, file_path)
        .with_context(|| format!("in file '{}'", file_path.to_string_lossy()))?;
    let mut seen: HashSet<String> = HashSet::with_capacity(files_read.len());
    let mut new_files: Vec<PathBuf> = Vec::with_capacity(files_read.len());
    for p in files_read {
        let canon = crate::shim_filesystem::canonicalize_shim(&p).unwrap_or(p);
        let key = canon.to_string_lossy().to_string();
        if seen.insert(key) {
            new_files.push(canon);
        }
    }

    // merge the contents of `TrigFunctions` into a set that contains all the function names (from `AdditionalFunctionNames`).
    return definitions.with(|defs| {
        let mut defs = defs.borrow_mut();
        make_all_set_references_valid(&mut defs);
        return Ok(new_files);
    });
    

    /// Make references to all used set be valid by creating empty sets if they weren't defined
    fn make_all_set_references_valid(defs: &mut RefMut<Definitions>) {
        // FIX: this list is created by hand -- it would be better if there was a way to create the list Automatically
        // Note: "FunctionNames" is created in build_all_functions_set() if not already set
        let used_set_names = ["GeometryPrefixOperators", "LikelyFunctionNames", "TrigFunctionNames", "AdditionalFunctionNames", "Arrows", "GeometryShapes"];
        // let name_to_mapping = defs.name_to_var_mapping.borrow_mut();
        for set_name in used_set_names {
            if defs.get_hashset(set_name).is_none() {
                defs.name_to_var_mapping.insert(set_name.to_string(), DefinitionCollection::Set(HashSet::new()));
            }
        }
        if defs.get_hashset("FunctionNames").is_none() {
            let all_functions = build_all_functions_set(defs);
            defs.name_to_var_mapping.insert("FunctionNames".to_string(), DefinitionCollection::Set(all_functions));
        }
    }

    /// merge "TrigFunctions" and "AdditionalFunctionNames" into a new set named "FunctionNames"
    fn build_all_functions_set(defs: &mut RefMut<Definitions>) -> HashSet<String> {
        let mut all_functions = defs.get_hashset("AdditionalFunctionNames").unwrap().clone();
        all_functions.extend(defs.get_hashset("TrigFunctionNames").unwrap().iter().cloned());
        return all_functions;
    }
}

/// Is `text` in the list (or a key in the map) `name` of the speech definitions? Not if there is no such list.
pub(crate) fn in_speech_definitions(name: &str, text: &str) -> bool {
    return SPEECH_DEFINITIONS.with(|definitions| {
        let definitions = definitions.borrow();
        return definitions.get_hashset(name).is_some_and(|set| set.contains(text)) ||
            definitions.get_hashmap(name).is_some_and(|map| map.contains_key(text));
    });
}

/// True when `text` is a known unit name, SI-prefixed unit, or currency symbol in the speech definitions.
pub(crate) fn is_known_unit(text: &str) -> bool {
    if ["SIUnits", "UnitsWithoutPrefixes", "EnglishUnits", "CurrencySymbols"].iter().any(|name| in_speech_definitions(name, text)) {
        return true;
    }
    if text.strip_prefix("da").is_some_and(|unit| in_speech_definitions("SIUnits", unit)) {
        return true;
    }
    let mut chars = text.chars();
    return chars.next().is_some_and(|prefix| in_speech_definitions("SIPrefixes", &prefix.to_string())) &&
        in_speech_definitions("SIUnits", chars.as_str());
}

/// True for an abbreviation of a unit that can have a period, such as "ft.". The symbols for SI units never have one.
#[cfg(feature = "from-braille-nemeth")]
pub(crate) fn is_unit_with_period(text: &str) -> bool {
    return in_speech_definitions("EnglishUnits", text) || in_speech_definitions("UnitsWithoutPrefixes", text);
}

/// True for the first word of a unit that has two, such as "sq" in "sq. ft."
#[cfg(any(feature = "from-braille-nemeth", feature = "from-braille-ueb"))]
fn is_first_word_of_unit(word: &str) -> bool {
    return SPEECH_DEFINITIONS.with(|definitions| {
        return definitions.borrow().get_hashmap("EnglishUnits").is_some_and(|units| {
            return units.keys().filter_map(|unit| unit.split_once(' ')).any(|(first, _)| first.trim_end_matches('.') == word);
        });
    });
}

/// A unit with more than one letter, also with the s of a plural (`lbs`), or the first word of one (`sq`)
#[cfg(any(feature = "from-braille-nemeth", feature = "from-braille-ueb"))]
pub(crate) fn is_unit(word: &str) -> bool {
    return word.len() > 1 && (is_known_unit(word) || is_first_word_of_unit(word)) ||
        word.len() > 2 && word.strip_suffix('s').is_some_and(is_known_unit);
}

/// True for a name in `FunctionNames`. "Sin" is the same name as "sin"; definitions.yaml lists the lowercase form.
pub(crate) fn is_function_name(word: &str) -> bool {
    return in_speech_definitions("FunctionNames", word) ||
        (word.bytes().any(|b| b.is_ascii_uppercase()) && in_speech_definitions("FunctionNames", &word.to_ascii_lowercase()));
}

/// True for a trig or log function. These are often written with no space or parentheses around them.
#[cfg(any(feature = "from-braille-nemeth", feature = "from-braille-ueb"))]
pub(crate) fn is_trig_function_name(word: &str) -> bool {
    return in_speech_definitions("TrigFunctionNames", word);
}

/// True for an operator that usually has limits, such as ∫, ∑, or ⋃, or for several in a row (`∫∫`)
#[cfg(any(feature = "from-braille-nemeth", feature = "from-braille-ueb"))]
pub(crate) fn is_large_operator(text: &str) -> bool {
    return !text.is_empty() && text.chars().all(|ch| in_speech_definitions("LargeOperators", ch.encode_utf8(&mut [0; 4])));
}

/// True for an arrow or harpoon
#[cfg(any(feature = "from-braille-nemeth", feature = "from-braille-ueb"))]
pub(crate) fn is_arrow(text: &str) -> bool {
    return in_speech_definitions("Arrows", text);
}

/// Does `ch` count as a vowel when deciding if letters are a word?
pub(crate) fn is_vowel(ch: char) -> bool {
    return matches!(ch,
        'a' | 'e' | 'i' | 'o' | 'u' | 'y' |
        'à' | 'á' | 'â' | 'ã' | 'ä' | 'è' | 'é' | 'ê' | 'ë' | 'ì' | 'í' | 'î' | 'ï' |
        'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ú' | 'Ù' | 'û' | 'ü' | 'ý' | 'ÿ' |
        'ả' | 'ạ' | 'ă' | 'ằ' | 'ẳ' | 'ẵ' | 'ắ' | 'ặ' | 'ầ' | 'ẩ' | 'ẫ' | 'ấ' | 'ậ' | 'ẻ' | 'ẽ' | 'ẹ' | 'ề' | 'ể' | 'ễ' | 'ế' | 'ệ' |
        'ỉ' | 'ĩ' | 'ị' | 'ỏ' | 'ọ' | 'ồ' | 'ổ' | 'ỗ' | 'ố' | 'ộ' | 'ơ' | 'ờ' | 'ở' | 'ỡ' | 'ớ' | 'ợ' |
        'ủ' | 'ũ' | 'ụ' | 'ư' | 'ừ' | 'ử' | 'ữ' | 'ứ' | 'ự' | 'ỳ' | 'ỷ' | 'ỹ' | 'ỵ'
    );
}

/// True if a run of letters is more likely a word ("velocity") than variables next to each other ("abcd").
/// It is a word if it is in `KnownWords`, or if it has at least four letters that aren't in alphabetical order, and a vowel.
/// FIX: should add more heuristics to rule out words
pub(crate) fn is_likely_word(text: &str) -> bool {
    if in_speech_definitions("KnownWords", text) {
        return true;
    }
    // FIX: this check needs to be internationalized for other alphabets
    if text.len() < 4 || text.chars().count() < 3 || !text.chars().any(|ch| is_vowel(ch) || !ch.is_ascii_alphabetic()) {
        return false;
    }
    return !is_in_alphabetical_order(text);
}

/// Letters in alphabetical order, such as "abc" or "axy", are more likely variables than a word.
pub(crate) fn is_in_alphabetical_order(text: &str) -> bool {
    return text.chars().zip(text.chars().skip(1)).all(|(left, right)| left < right);
}

/// Are the letters next to a function name variables, and not the rest of a word (`sinab` and `single`)? This is like
/// `is_likely_word`, which canonicalization uses. A word also needs at least three more letters here.
#[cfg(any(feature = "from-braille-nemeth", feature = "from-braille-ueb"))]
pub(crate) fn are_variables(letters: &str) -> bool { return letters.len() <= 2 || is_in_alphabetical_order(letters); }


/// True for function-name abbreviations (`sin`, `arctan`), which are not contracted in UEB.
/// A spelled-out name (`argument`, `sine`) is a `FunctionNames` entry whose longest
/// function-name prefix leaves an English ending (`arg` + `ument`, `sin` + `e`).
pub(crate) fn is_abbreviated_function_name(word: &str) -> bool {
    if !is_function_name(word) {
        return false;
    }
    let lower = word.to_ascii_lowercase();
    let Some(prefix_end) = lower.char_indices().skip(1).map(|(i, _)| i).filter(|&i| is_function_name(&lower[..i])).last() else {
        return true;
    };
    let rest = &lower[prefix_end..];
    if is_function_name(rest) {
        return true; // arc+tan, lim+inf: still an abbreviation
    }
    let has_vowel = rest.bytes().any(|b| matches!(b, b'a' | b'e' | b'i' | b'o' | b'u' | b'y'));
    let spelled_out = has_vowel && (rest.len() >= 3 || rest == "e" || rest == "it");
    return !spelled_out;
}

use crate::speech::*;
fn read_one_definitions_file(use_speech_defs: bool, path: &Path) -> Result<Vec<PathBuf>> {
    // read in the file contents   
    let definition_file_contents = read_to_string_shim(path)
            .with_context(|| format!("trying to read {}", path.to_str().unwrap()))?;

    // callback to do the work of building up the defined vectors/hashmaps (in 'build_values') from YAML
    let defs_build_fn = |variable_def_list: &Yaml| {
        // Rule::DefinitionList
        // debug!("variable_def_list {} is\n{}", yaml_to_type(variable_def_list), yaml_to_string(variable_def_list));
        let mut files_read = vec![path.to_path_buf()];
        let vec = crate::speech::as_vec_checked(variable_def_list)
                    .with_context(||format!("in file {:?}", path.to_str()))?;
        for variable_def in vec {
            if let Some(mut added_files) = build_values(variable_def, use_speech_defs, path).with_context(||format!("in file {:?}", path.to_str()))? {
                files_read.append(&mut added_files);
            }
        }
        return Ok(files_read);
    };

    // Convert the file contents to YAML and call the callback
    return crate::speech::compile_rule(&definition_file_contents, defs_build_fn)
        .with_context(|| format!("In file '{}'", path.to_str().unwrap()));
}

/// Do the work of converting a single YAML def into the vec/hashset/hashmap
/// name: [a, b, c] -- assume an indexed vector
/// name: {a, b, c} -- assume a hash set
/// name: {a: A, b: B, c: C} -- assume a hashmap
/// Pronunciations: {a: {...}, b: {...}} -- each entry becomes its own hashmap, named "Pronunciations:a", "Pronunciations:b"
/// Returns all the files that were read
fn build_values(definition: &Yaml, use_speech_defs: bool, path: &Path) -> Result<Option<Vec<PathBuf>>> {
    // Rule::Definition
    let dictionary = crate::speech::as_hash_checked(definition)?;
    if dictionary.len()!=1 {
        bail!("Should only be one definition rule: {}", yaml_to_type(definition));
    }
    let (key, value) = dictionary.iter().next().unwrap();
    let def_name = key.as_str().ok_or_else(|| anyhow!("definition list name '{}' is not a string", yaml_to_type(key)))?;
    if def_name == "include" {
        let do_include_fn = |new_file: &Path| {
            read_one_definitions_file(use_speech_defs, new_file)
        };
        let include_file_name = value.as_str().ok_or_else(|| anyhow!("definition list include name '{}' is not a string", yaml_to_type(value)))?;
        return Ok( Some(crate::speech::process_include(path, include_file_name, do_include_fn)?) );
    }

    if def_name == PRONUNCIATIONS {
        for (entry_name, entry) in crate::speech::as_hash_checked(value)? {
            let name = format!("{def_name}:{}", yaml_string(entry_name)?);
            let entry = entry.as_hash().ok_or_else(|| anyhow!("value for '{name}' is not a dictionary"))?;
            let map = get_map_values(entry).with_context(||format!("while reading value '{name}'"))?;
            insert_definition(use_speech_defs, &name, DefinitionCollection::Map(map));
        }
        return Ok(None);
    }

    let result = if let Some(vec) = value.as_vec() {
        DefinitionCollection::Vec(get_vec_values(vec)?)
    } else {
        let dict = value.as_hash().ok_or_else(|| anyhow!("definition list value '{}' is not an array or dictionary", yaml_to_type(value)))?;
        if dict.is_empty() {
            DefinitionCollection::Set(HashSet::new())
        } else {
            // peak and see if this is a set or a map
            let (_, entry_value) = dict.iter().next().unwrap();
            if entry_value.is_null() {
                DefinitionCollection::Set(get_set_values(dict)
                            .with_context(||format!("while reading value '{def_name}'"))?)
            } else {
                DefinitionCollection::Map(get_map_values(dict)
                            .with_context(||format!("while reading value '{def_name}'"))?)
            }
        }
    };

    insert_definition(use_speech_defs, def_name, result);
    return Ok(None);

    fn insert_definition(use_speech_defs: bool, name: &str, value: DefinitionCollection) {
        let definitions = if use_speech_defs {&SPEECH_DEFINITIONS} else {&BRAILLE_DEFINITIONS};
        definitions.with(|definitions| {
            definitions.borrow_mut().name_to_var_mapping.insert(name.to_string(), value);
        });
    }

    /// Convert a YAML string to an owned string; fail if the value is not a string.
    fn yaml_string(value: &Yaml) -> Result<String> {
        Ok(value.as_str()
            .ok_or_else(|| anyhow!("list entry '{}' is not a string", yaml_to_type(value)))?
            .to_owned()) // &str -> String
    }

    /// Convert a YAML sequence to strings; fail if any entry is not a string.
    fn get_vec_values(values: &[Yaml]) -> Result<Vec<String>> {
        values.iter().map(yaml_string).collect()
    }

    /// Convert null-valued YAML mapping keys to a set; fail on non-string keys or non-null values.
    fn get_set_values(values: &Hash) -> Result<HashSet<String>> {
        values.iter().map(|(key, value)| {
            let key = yaml_string(key)?;
            match value {
                Yaml::Null => Ok(key),
                _ => bail!("list entry '{}' is not a string", yaml_to_type(value)),
            }
        }).collect()
    }

    /// Convert a YAML mapping to string pairs; fail if any key or value is not a string.
    fn get_map_values(values: &Hash) -> Result<HashMap<String, String>> {
        values.iter().map(|(key, value)| {
            Ok((yaml_string(key)?, yaml_string(value)?))
        }).collect()
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vec() {
        let numbers = r#"[NumbersTens: ["", "ten", "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety"]]"#;
        let defs_build_fn = |variable_def_list: &Yaml| {
            // Rule::DefinitionList
            //debug!("variable_def_list {} is\n{}", yaml_to_type(variable_def_list), yaml_to_string(variable_def_list, 0));
            for variable_def in variable_def_list.as_vec().unwrap() {
                if let Err(e) = build_values(variable_def, true, Path::new("")) {
                    bail!("{}", crate::interface::errors_to_string(&e.context(format!("in file {:?}", numbers))));
                }
            }
            return Ok(vec![]);
        };
        compile_rule(numbers, defs_build_fn).unwrap();
        SPEECH_DEFINITIONS.with(|defs| {
            let defs = defs.borrow();
            let names = defs.get_vec("NumbersTens");
            assert!(names.is_some());
            let names = names.unwrap();
            assert_eq!(names.len(), 10);
            assert_eq!(names[0], "");
            assert_eq!(names[9], "ninety");
        });
    }


    #[test]
    fn test_set() {
        let likely_function_names = r#"[LikelyFunctionNames: {"f", "g", "h", "F", "G", "H", "[A-Za-z]+"}]"#;
        let defs_build_fn = |variable_def_list: &Yaml| {
            // Rule::DefinitionList
            //debug!("variable_def_list {} is\n{}", yaml_to_type(variable_def_list), yaml_to_string(variable_def_list, 0));
            for variable_def in variable_def_list.as_vec().unwrap() {
                if let Err(e) = build_values(variable_def, true, Path::new("")) {
                    bail!("{}", crate::interface::errors_to_string(&e.context(format!("in file {:?}", likely_function_names))));
                }
            }
            return Ok(vec![]);
        };
        compile_rule(likely_function_names, defs_build_fn).unwrap();
        SPEECH_DEFINITIONS.with(|defs| {
            let defs = defs.borrow();
            let names = defs.get_hashset("LikelyFunctionNames");
            assert!(names.is_some());
            let names = names.unwrap();
            assert_eq!(names.len(), 7);
            assert!(names.contains("f"));
            assert!(!names.contains("a"));
        });
    }

    #[test]
    fn test_vec_not_numbers() {
        let function_application_word = r#"[FunctionApplicationWord: ["of"]]"#;
        let defs_build_fn = |variable_def_list: &Yaml| {
            for variable_def in variable_def_list.as_vec().unwrap() {
                if let Err(e) = build_values(variable_def, true, Path::new("")) {
                    bail!("{}", crate::interface::errors_to_string(&e.context(format!("in file {:?}", function_application_word))));
                }
            }
            return Ok(vec![]);
        };
        compile_rule(function_application_word, defs_build_fn).unwrap();
        SPEECH_DEFINITIONS.with(|defs| {
            let defs = defs.borrow();
            let word = defs.get_vec("FunctionApplicationWord");
            assert!(word.is_some());
            assert_eq!(word.unwrap().as_slice(), ["of"]);
        });
    }

    #[test]
    fn test_hashmap() {
        let units = r#"[Units: {"A": "amp", "g": "gram", "m": "meter", "sec": "second"}]"#;
        let defs_build_fn = |variable_def_list: &Yaml| {
            // Rule::DefinitionList
            //debug!("variable_def_list {} is\n{}", yaml_to_type(variable_def_list), yaml_to_string(variable_def_list, 0));
            for variable_def in variable_def_list.as_vec().unwrap() {
                if let Err(e) = build_values(variable_def, true, Path::new("")) {
                    bail!("{}", crate::interface::errors_to_string(&e.context(format!("in file {:?}", units))));
                }
            }
            return Ok(vec![]);
        };
        compile_rule(units, defs_build_fn).unwrap();
        SPEECH_DEFINITIONS.with(|defs| {
            let defs = defs.borrow();
            let names = defs.get_hashmap("Units");
            assert!(names.is_some());
            let names = names.unwrap();
            assert_eq!(names.len(), 4);
            assert_eq!(names.get("A").unwrap(), "amp");
            assert_eq!(names.get("sec").unwrap(), "second");
            assert_eq!(names.get("xxx"), None);
        });
    }

    /// The entries of Pronunciations are each a hashmap with the name "Pronunciations:entry".
    #[test]
    fn test_pronunciations() {
        let pronunciations = r#"[Pronunciations: {"OrdinalSuffix": {text: "-th", ipa: "θ"}, "Other": {text: "x"}}]"#;
        let defs_build_fn = |variable_def_list: &Yaml| {
            for variable_def in variable_def_list.as_vec().unwrap() {
                build_values(variable_def, true, Path::new(""))?;
            }
            return Ok(vec![]);
        };
        compile_rule(pronunciations, defs_build_fn).unwrap();
        SPEECH_DEFINITIONS.with(|defs| {
            let defs = defs.borrow();
            let suffix = defs.get_hashmap("Pronunciations:OrdinalSuffix").unwrap();
            assert_eq!(suffix.get("text").unwrap(), "-th");
            assert_eq!(suffix.get("ipa").unwrap(), "θ");
            assert_eq!(defs.get_hashmap("Pronunciations:Other").unwrap().len(), 1);
        });
    }
}
