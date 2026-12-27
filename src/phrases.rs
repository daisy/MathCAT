//! Translated phrases used by `phrase:` in speech and navigation rules.
//!
//! The words are in the `Phrases` map in `definitions.yaml` so that rules can be shared by all languages.
//! Each value is a template: the text to say, with `{1}`, `{2}`, ... where the rule's `slots` go.
//! Because the whole phrase is translated, a language can put the slots in whatever order it needs:
//! ```yaml
//! - Phrases: {
//!     "MoveNext": "move right",
//!     "DigitInColumn": "{1} in the {2} column",
//!   }
//! ```
//!
//! **Forms:** some languages need a different form of a word depending upon the words around it (e.g., grammatical case).
//! A template asks for a form with `{1:form}`. This is only meaningful for a slot that is a `lookup`:
//! if the slot looks up a word in `PartNames`, then `{1:of}` looks it up in `PartNames:of`.
//! If that map doesn't exist or doesn't have the word, then `PartNames` is used.
//!
//! **Exceptions:** a key can be made more specific by adding `:xxx`.
//! If there is no phrase for the key `out:root index`, then the phrase for `out` is used.
//!
//! If a key has three parts, the middle one is less important than the last one. For example, if there is no phrase for
//! `derivative:2:Verbose`, then `derivative:Verbose`, `derivative:2`, and `derivative` are tried (in that order).

use crate::definitions::SPEECH_DEFINITIONS;
use crate::errors::{bail, Result};

/// The name of the map in definitions.yaml
pub const PHRASES: &str = "Phrases";

fn definition(map_name: &str, key: &str) -> Option<String> {
    return SPEECH_DEFINITIONS.with(|definitions| {
        let definitions = definitions.borrow();
        let map = definitions.get_hashmap(map_name)?;
        return map.get(key).cloned();
    });
}

/// Find the template for `key`. If there isn't one, remove the last `:xxx` from the key and try again.
/// For a key with three parts, removing the middle part is tried before removing the last part.
pub fn find_phrase(key: &str) -> Option<String> {
    if let [first, _, last] = key.split(':').collect::<Vec<&str>>()[..] &&
       let Some(phrase) = definition(PHRASES, key).or_else(|| definition(PHRASES, &format!("{first}:{last}"))) {
        return Some(phrase);
    }

    let mut key = key;
    loop {
        if let Some(phrase) = definition(PHRASES, key) {
            return Some(phrase);
        }
        key = key.rsplit_once(':')?.0;
    }
}

/// Find the word for `key` in `map_name`, using the requested form of the word if there is one.
/// If there is no word, the key is used (the keys are English words).
pub fn find_word(map_name: &str, key: &str, form: &str) -> String {
    if !form.is_empty() &&
       let Some(word) = definition(&format!("{map_name}:{form}"), key) {
        return word;
    }
    return definition(map_name, key).unwrap_or_else(|| key.to_string());
}

/// Replace each `{n}` or `{n:form}` in `template` with the result of calling `slot_value(n, form)`, where `n` starts at 1.
/// Extra spaces that result from an empty slot are removed.
pub fn fill_template<F>(template: &str, mut slot_value: F) -> Result<String>
where
    F: FnMut(usize, &str) -> Result<String>, {
    let mut result = String::with_capacity(template.len() + 32);
    let mut rest = template;
    while let Some(start) = rest.find('{') {
        let Some(len) = rest[start..].find('}') else {
            bail!("Missing '}}' in phrase '{}'", template);
        };
        append_text(&mut result, &rest[..start]);
        let (number, form) = split_slot(&rest[start + 1..start + len]);
        let Ok(number) = number.parse::<usize>() else {
            bail!("'{{{}}}' in phrase '{}' should be a number or a number:form", number, template);
        };
        append_text(&mut result, slot_value(number, form)?.trim());
        rest = &rest[start + len + 1..];
    }
    append_text(&mut result, rest);
    return Ok(result.trim().to_string());

    fn split_slot(slot: &str) -> (&str, &str) {
        return slot.split_once(':').unwrap_or((slot, ""));
    }

    /// An empty slot would otherwise leave two spaces
    fn append_text(result: &mut String, text: &str) {
        let text = if result.ends_with(' ') || result.is_empty() {text.trim_start_matches(' ')} else {text};
        result.push_str(text);
    }
}

/// The slot numbers used in a template (used to check a phrase against the rules that use it).
#[cfg(test)]
pub fn slot_numbers(template: &str) -> Result<Vec<usize>> {
    let mut numbers = vec![];
    fill_template(template, |number, _| {
        numbers.push(number);
        return Ok("".to_string());
    })?;
    numbers.sort();
    numbers.dedup();
    return Ok(numbers);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fill(template: &str, slots: &[&str]) -> Result<String> {
        return fill_template(template, |number, form| {
            let word = slots[number - 1];
            return Ok( if form.is_empty() {word.to_string()} else {format!("{word}({form})")} );
        });
    }

    /// Slots can be in any order and can be used with no text around them.
    #[test]
    fn slots_in_any_order() -> Result<()> {
        assert_eq!("move right", fill("move right", &[])?);
        assert_eq!("2 in the tens column", fill("{1} in the {2} column", &["2", "tens"])?);
        assert_eq!("十の位に2", fill("{2}の位に{1}", &["2", "十"])?);
        assert_eq!("2", fill("{1}", &["2"])?);
        return Ok(());
    }

    /// A form is passed along to the slot.
    #[test]
    fn slot_forms() -> Result<()> {
        assert_eq!("out of root(of)", fill("out of {1:of}", &["root"])?);
        return Ok(());
    }

    /// Empty slots don't leave extra spaces.
    #[test]
    fn empty_slots() -> Result<()> {
        assert_eq!("in", fill("in {1}", &[""])?);
        assert_eq!("in column", fill("in {1} column", &[""])?);
        assert_eq!("column", fill("{1} column", &[""])?);
        return Ok(());
    }

    /// Mistakes in a template are errors.
    #[test]
    fn bad_templates() {
        assert!(fill("in {1", &["x"]).is_err());
        assert!(fill("in {}", &["x"]).is_err());
        assert!(fill("in {part}", &["x"]).is_err());
    }

    #[cfg(not(feature = "include-zip"))]
    fn load_english_definitions() {
        load_definitions("en");
    }

    #[cfg(not(feature = "include-zip"))]
    fn load_definitions(language: &str) {
        crate::interface::set_rules_dir(crate::abs_rules_dir_path()).unwrap();
        crate::interface::set_preference("Language", language).unwrap();
        crate::speech::SPEECH_RULES.with(|rules| rules.borrow_mut().read_files().unwrap());
    }

    /// The languages that use the shared rules (Languages/navigate.yaml and Languages/elem-math.yaml): the language
    /// directories (and their regional subdirectories) that have a definitions.yaml but not a navigate.yaml of their own.
    #[cfg(not(feature = "include-zip"))]
    fn shared_rules_languages() -> Vec<String> {
        let languages_dir = std::path::Path::new(&crate::abs_rules_dir_path()).join("Languages");
        return all_languages().into_iter()
            .filter(|language| {
                // a regional subdirectory uses the navigate.yaml of its language (e.g., zz-aa)
                let language_dir = languages_dir.join(language.split('-').next().unwrap());
                return !language_dir.join("navigate.yaml").exists() &&
                       !languages_dir.join(language.replace('-', "/")).join("navigate.yaml").exists();
            })
            .collect();
    }

    /// All of the languages that have a definitions.yaml. A regional one has a "-" in its name (e.g., "zh-tw").
    #[cfg(not(feature = "include-zip"))]
    fn all_languages() -> Vec<String> {
        let languages_dir = std::path::Path::new(&crate::abs_rules_dir_path()).join("Languages");
        let mut languages = vec![];
        for entry in std::fs::read_dir(&languages_dir).unwrap() {
            let dir = entry.unwrap().path();
            if !dir.is_dir() {
                continue;
            }
            let name = dir.file_name().unwrap().to_string_lossy().to_string();
            let mut dirs = vec![(dir.clone(), name.clone())];
            for sub_entry in std::fs::read_dir(&dir).unwrap() {
                let sub_dir = sub_entry.unwrap().path();
                if sub_dir.is_dir() && sub_dir.file_name().unwrap() != "SharedRules" {
                    dirs.push((sub_dir.clone(), format!("{}-{}", name, sub_dir.file_name().unwrap().to_string_lossy())));
                }
            }
            languages.extend(dirs.into_iter().filter(|(dir, _)| dir.join("definitions.yaml").exists()).map(|(_, language)| language));
        }
        return languages;
    }

    /// Call `visit(key, value)` for every key/value pair in `yaml`
    #[cfg(not(feature = "include-zip"))]
    fn visit_pairs(yaml: &yaml_rust::Yaml, visit: &mut dyn FnMut(&str, &yaml_rust::Yaml)) {
        if let Some(vec) = yaml.as_vec() {
            for value in vec {
                visit_pairs(value, visit);
            }
        } else if let Some(hash) = yaml.as_hash() {
            for (key, value) in hash {
                visit(key.as_str().unwrap_or_default(), value);
                visit_pairs(value, visit);
            }
        }
    }

    /// The decimal mark in elementary math is said as it was written ("pont" in Hungarian) even if the user's decimal separator
    /// is different, unless the language has a phrase for that (Spanish says the user's decimal separator).
    #[test]
    fn decimal_mark_with_other_separator() {
        load_definitions("hu");
        assert_eq!(find_phrase("DecimalMark:period:separator-comma").unwrap(), "pont");
        assert_eq!(find_phrase("DecimalMark:comma:separator-period").unwrap(), "egész");
        load_definitions("es");
        for key in ["DecimalMark", "DecimalPointCell"] {
            assert_eq!(find_phrase(&format!("{key}:period:separator-comma")).unwrap(), "coma");
            assert_eq!(find_phrase(&format!("{key}:comma:separator-period")).unwrap(), "punto");
            assert_eq!(find_phrase(&format!("{key}:period:separator-period")).unwrap(), "punto");
        }
    }

    /// The words for navigation and for elementary math should all be in definitions.yaml: the shared navigate.yaml and
    /// elem-math.yaml have no words in them.
    /// For each language that uses them, each phrase that they use should be in that language's definitions.yaml
    /// and use the same slots. So should each phrase that English has (a phrase can be used with a computed key),
    /// except for the phrases for derivatives: see `derivative_phrases_exist`.
    #[test]
    #[cfg(not(feature = "include-zip"))]
    fn shared_rule_phrases_exist() {
        // the shared files and the fewest phrases each one should have (a check that the phrases are being found)
        let shared_files = [("Languages/navigate.yaml", 50), ("Languages/elem-math.yaml", 20)];
        let rules_dir = std::path::Path::new(&crate::abs_rules_dir_path()).to_path_buf();
        // read them the way the rules are read: when the rules are zipped, another test may be unzipping them at the same time
        let shared_rules: Vec<(&str, usize, Vec<yaml_rust::Yaml>)> = shared_files.iter()
            .map(|&(file, min_phrases)| {
                let contents = crate::shim_filesystem::read_to_string_shim(&rules_dir.join(file)).unwrap();
                return (file, min_phrases, yaml_rust::YamlLoader::load_from_str(&contents).unwrap());
            })
            .collect();
        load_english_definitions();
        let english_phrases = english_phrases();
        let languages = shared_rules_languages();
        assert!(languages.len() > 10, "only found {languages:?}");
        for language in &languages {
            load_definitions(language);
            for (file, min_phrases, rules) in &shared_rules {
                let mut n_phrases = 0;
                visit_pairs(&rules[0], &mut |key, value| {
                    assert!(!["t", "T", "ct", "CT", "tc", "TC", "ot", "OT"].contains(&key),
                            "'{}: {:?}' in {} should be a phrase in definitions.yaml", key, value, file);
                    if key != "phrase" {
                        return;
                    }
                    n_phrases += 1;
                    let Some(phrase_key) = value.as_str().or_else(|| value["key"].as_str()) else {
                        return;     // computed key
                    };
                    let phrase = find_phrase(phrase_key)
                        .unwrap_or_else(|| panic!("no phrase '{phrase_key}' in {language}/definitions.yaml"));
                    let n_slots = value["slots"].as_vec().map_or(0, |slots| slots.len());
                    let expected = (1..=n_slots).collect::<Vec<usize>>();
                    assert_eq!(expected, slot_numbers(&phrase).unwrap(), "slots for phrase '{}: {}' in {}", phrase_key, phrase, language);
                });
                assert!(n_phrases > *min_phrases, "only found {n_phrases} phrases in {file}");
            }
            for (key, english) in english_phrases.iter().filter(|(key, _)| !is_derivative_key(key)) {
                let phrase = definition(PHRASES, key)
                    .unwrap_or_else(|| panic!("no phrase '{key}' in {language}/definitions.yaml"));
                assert_eq!(slot_numbers(english).unwrap(), slot_numbers(&phrase).unwrap(),
                           "slots for phrase '{}: {}' in {}", key, phrase, language);
            }
        }
    }

    /// Is this the key of a phrase used by the shared calculus.yaml ("kind:order:verbosity")?
    #[cfg(not(feature = "include-zip"))]
    fn is_derivative_key(key: &str) -> bool {
        return DERIVATIVE_KINDS.contains(&key.split(':').next().unwrap());
    }

    #[cfg(not(feature = "include-zip"))]
    const DERIVATIVE_KINDS: [&str; 2] = ["derivative", "partial"];

    /// Every language needs a phrase for every kind, order, and verbosity that the shared calculus.yaml uses.
    /// A language can group orders and verbosities differently than English does, so the keys can differ from the English ones.
    /// However, if some order has a phrase for a verbosity, the others need one also (their own or one for any order: "partial:Verbose").
    /// Otherwise, the phrase that is found for the other orders is the one for a different verbosity.
    #[test]
    #[cfg(not(feature = "include-zip"))]
    fn derivative_phrases_exist() {
        let languages = all_languages();
        assert!(languages.len() > 15, "only found {languages:?}");
        for language in languages.iter().filter(|language| !language.starts_with("zz")) {     // "zz" is just for testing
            load_definitions(language);
            for kind in DERIVATIVE_KINDS {
                for verbosity in ["Terse", "Medium", "Verbose"] {
                    let orders = ["1", "2", "3", "4", "number", "n", "other"];
                    let has_verbosity = |order: &&str| definition(PHRASES, &format!("{kind}:{order}:{verbosity}")).is_some();
                    assert!(definition(PHRASES, &format!("{kind}:{verbosity}")).is_some() ||
                            orders.iter().all(has_verbosity) || !orders.iter().any(has_verbosity),
                            "{language}: only some of the orders have a phrase for '{kind}:...:{verbosity}'");
                    for order in orders {
                        let key = format!("{kind}:{order}:{verbosity}");
                        let phrase = find_phrase(&key).unwrap_or_else(|| panic!("no phrase '{key}' in {language}/definitions.yaml"));
                        let slots = slot_numbers(&phrase).unwrap();
                        assert!(slots.starts_with(&[1, 2]) && slots.iter().all(|&slot| slot <= 9),
                                "slots for phrase '{key}: {phrase}' in {language}");
                        // there is no order to say if it is 1 (3 - 6 are the order)
                        assert!(order != "1" || !slots.iter().any(|slot| (3..=6).contains(slot)),
                                "the order is used in phrase '{key}: {phrase}' in {language}, but it is empty");
                    }
                }
            }
        }
    }

    #[cfg(not(feature = "include-zip"))]
    fn english_phrases() -> Vec<(String, String)> {
        return crate::definitions::SPEECH_DEFINITIONS.with(|definitions| {
            let definitions = definitions.borrow();
            let phrases = definitions.get_hashmap(PHRASES).unwrap();
            return phrases.iter().map(|(key, value)| (key.clone(), value.clone())).collect();
        });
    }

    /// A more specific key is used if it exists, otherwise the part before the ':' is used.
    #[test]
    #[cfg(not(feature = "include-zip"))]
    fn specific_keys() {
        load_english_definitions();
        assert_eq!(Some("out of row {1}".to_string()), find_phrase("out:row"));
        assert_eq!(Some("out of {1}".to_string()), find_phrase("out:numerator"));
        assert_eq!(None, find_phrase("NoSuchPhrase:numerator"));
    }

    /// For a key with three parts, a phrase for the last part is used before a phrase for the middle part.
    #[test]
    #[cfg(not(feature = "include-zip"))]
    fn three_part_keys() {
        load_english_definitions();
        let phrase = |key| definition(PHRASES, key);
        assert_eq!(phrase("partial:2:Verbose"), find_phrase("partial:2:Verbose"));
        assert_eq!(phrase("partial:Verbose"), find_phrase("partial:3:Verbose"));
        assert_eq!(phrase("partial:3"), find_phrase("partial:3:Medium"));
        assert_eq!(phrase("partial"), find_phrase("partial:4:Medium"));
        assert!(["partial:2:Verbose", "partial:Verbose", "partial:3", "partial"].iter().all(|key| phrase(key).is_some()));
    }

    /// If there is no word or no form for a word, fall back to something that can be spoken.
    #[test]
    #[cfg(not(feature = "include-zip"))]
    fn words_fall_back() {
        load_english_definitions();
        assert_eq!("tens", find_word("ColumnsPlace", "1", ""));
        assert_eq!("tens", find_word("ColumnsPlace", "1", "of"));
        assert_eq!("not a part", find_word("PartNames", "not a part", "of"));
    }

    /// The slots used by a template
    #[test]
    fn template_slot_numbers() -> Result<()> {
        assert!(slot_numbers("move right")?.is_empty());
        assert_eq!(vec![1, 2], slot_numbers("{2:of} {1} {2}")?);
        return Ok(());
    }
}
