//! Preferences come from either the user or are programmatically set by the AT.
//! Either source can set any preference, but users and AT typically set different preferences.
//!
//! User prefs are read in from a YAML file (prefs.yaml). They can be written by hand.
//! Set `MATHCAT_IGNORE_USER_PREFS` (any value, including empty) to skip the per-user file.
//! In the future, there will hopefully be a nice UI that writes out the YAML file.
//!
//! AT prefs are set via the API given in the [crate::interface] module.
//! These in turn call [`PreferenceManager::set_string_pref`] and [`PreferenceManager::set_api_float_pref`].
//! Ultimately, user and api prefs are stored in a hashmap.
//!
//! Preferences can be found in a few places:
//! 1. Language-independent prefs found in the Rules dir
//! 2. Language-specific prefs
//! 3. Language-region-specific prefs
//! 
//! If there are multiple definitions, the later ones overwrite the former ones.
//! This means that region-specific variants will overwrite more general variants.
//!
//! Note: there are a number of public 'get_xxx' functions that really are meant to be public only to the [crate::speech] module as speech needs access
//! to the preferences to generate the speech.
#![allow(clippy::needless_return)]
use yaml_rust::{Yaml, YamlLoader};
use crate::pretty_print::yaml_to_string;
use crate::tts::TTS;
use std::cell::RefCell;
use std::rc::Rc;
use log::{debug, error, warn};
use std::path::{Path, PathBuf};
use crate::speech::{as_str_checked, RulesFor, FileAndTime};
use std::collections::{HashMap, HashSet};
use phf::phf_set;
use crate::shim_filesystem::*;
use crate::errors::*;

/// Use to indicate preference not found with Preference::to_string()
pub static NO_PREFERENCE: &str = "\u{FFFF}";



// Preferences are recorded here
/// Preferences are stored in a HashMap. It maps the name of the pref (a String) to its value (stored as YAML string/float)
pub type PreferenceHashMap = HashMap<String, Yaml>;
#[derive(Debug, Clone, Default)]
pub struct Preferences {
    prefs: PreferenceHashMap        // FIX: pub so can get at iterator, should add iterator to Preferences instead
}

use std::fmt;
impl fmt::Display for Preferences {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let mut pref_vec: Vec<(&String, &Yaml)> = self.prefs.iter().collect();
        pref_vec.sort();
        for (name, value) in pref_vec {
            writeln!(f, "    {}: {}", name, yaml_to_string(value, 0))?;
        }
        return Ok(());
    }
}

/// How the digits of large numbers are grouped, in addition to groups of three digits (which are accepted everywhere).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DigitGrouping {
    /// Only groups of three digits (e.g., "1,234,567")
    Threes,
    /// The last three digits and then groups of two digits (e.g., "12,34,567")
    Indian,
    /// Groups of four digits (e.g., "1,2345,6789")
    Fours,
}

impl Preferences{
    // default values needed in case nothing else gets set 
    fn user_defaults() -> Preferences {
        let mut prefs = PreferenceHashMap::with_capacity(39);
        prefs.insert("Language".to_string(), Yaml::String("en".to_string()));
        prefs.insert("LanguageAuto".to_string(), Yaml::String("".to_string()));     // illegal value so change will be recognized
        prefs.insert("SpeechStyle".to_string(), Yaml::String("ClearSpeak".to_string()));
        prefs.insert("Verbosity".to_string(), Yaml::String("Medium".to_string()));
        prefs.insert("SpeechOverrides_CapitalLetters".to_string(), Yaml::String("".to_string())); // important for testing
        prefs.insert("Blind".to_string(), Yaml::Boolean(true));
        prefs.insert("MathRate".to_string(), Yaml::Real("100.0".to_string()));
        prefs.insert("PauseFactor".to_string(), Yaml::Real("100.0".to_string()));
        prefs.insert("NavMode".to_string(), Yaml::String("Enhanced".to_string()));
        prefs.insert("Overview".to_string(), Yaml::Boolean(false));
        prefs.insert("ResetOverView".to_string(), Yaml::Boolean(true));
        prefs.insert("NavVerbosity".to_string(), Yaml::String("Verbose".to_string()));
        prefs.insert("AutoZoomOut".to_string(), Yaml::Boolean(true));
        prefs.insert("BrailleCode".to_string(), Yaml::String("Nemeth".to_string()));
        prefs.insert("BrailleNavHighlight".to_string(), Yaml::String("EndPoints".to_string()));
        prefs.insert("UEB_START_MODE".to_string(), Yaml::String("Grade2".to_string()));
        prefs.insert("UEB_UseSpatialNumericPassage".to_string(), Yaml::Boolean(true));
        prefs.insert("DecimalSeparators".to_string(), Yaml::String(".".to_string()));
        prefs.insert("BlockSeparators".to_string(), Yaml::String(", \u{00A0}\u{202F}".to_string()));
        prefs.insert("DigitGrouping".to_string(), Yaml::String("Auto".to_string()));
    
        return Preferences{ prefs };
    }

    // default values needed in case nothing else gets set 
    fn api_defaults() -> Preferences {
        let mut prefs = PreferenceHashMap::with_capacity(19);
        prefs.insert("TTS".to_string(), Yaml::String("none".to_string()));
        prefs.insert("Pitch".to_string(), Yaml::Real("0.0".to_string()));
        prefs.insert("Rate".to_string(), Yaml::Real("180.0".to_string()));
        prefs.insert("Volume".to_string(), Yaml::Real("100.0".to_string()));
        prefs.insert("Voice".to_string(), Yaml::String("none".to_string()));
        prefs.insert("Gender".to_string(), Yaml::String("none".to_string()));
        prefs.insert("Bookmark".to_string(), Yaml::Boolean(false));
        prefs.insert("CapitalLetters_UseWord".to_string(), Yaml::Boolean(true));
        prefs.insert("CapitalLetters_Pitch".to_string(), Yaml::Real("0.0".to_string()));
        prefs.insert("CapitalLetters_Beep".to_string(), Yaml::Boolean(false));
        // width of the braille display in cells: 0 means braille is linear (one line); otherwise, matrices, etc.,
        // are laid out spatially on several lines (separated by '\n')
        prefs.insert("BrailleLineLength".to_string(), Yaml::Integer(0));
        prefs.insert("IntentErrorRecovery".to_string(), Yaml::String("IgnoreIntent".to_string()));    // also Error
        prefs.insert("CheckRuleFiles".to_string(), Yaml::String(
                    (if cfg!(target_family = "wasm") {"None"} else {"Prefs"}).to_string()));    // avoid checking for rule files being changed (40% speedup!) (All, Prefs, None)
        return Preferences{ prefs };
    }

    fn read_prefs_file(file: &Path, mut base_prefs: Preferences) -> Result<Preferences> {
        let file_name = file.to_str().unwrap();
        let file_contents = read_to_string_shim(file)
            .with_context(|| format!("Couldn't read file {file_name}"))?;
        let docs = YamlLoader::load_from_str(&file_contents)
            .with_context(|| format!("Yaml parse error in preference file {file_name}."))?;
        if docs.len() != 1 {
            bail!("MathCAT: error in prefs file '{}'.\nFound {} 'documents' -- should only be 1.", file_name, docs.len());
        }

        let doc = &docs[0];
        const SECTIONS: [&str; 4] = ["Speech", "Navigation", "Braille", "Other"];
        if cfg!(debug_assertions) {
            for section in SECTIONS {
                verify_keys(doc, section, file_name)?;
            }
        }
        for section in SECTIONS {
            add_prefs(&mut base_prefs.prefs, &doc[section], "", file_name);
        }
        return Ok(base_prefs);



        fn verify_keys(dict: &Yaml, key: &str, file_name: &str) -> Result<()> {
            let prefs = &dict[key];
            if prefs.is_badvalue() {
                bail!("Yaml error in file {}.\nDidn't find '{}' key.", file_name, key);
            }
            if prefs.as_hash().is_none() {
                bail!("Yaml error in file {}.\n'{}' key is not a dictionary. Value found is {}.",
                            file_name, key, yaml_to_string(dict, 1));
            }
            return Ok(());
        }

        fn add_prefs(map: &mut PreferenceHashMap, new_prefs: &Yaml, name_prefix: &str, file_name: &str) {
            if new_prefs.is_badvalue() || new_prefs.is_null() || new_prefs.as_hash().is_none() {
                return;
            }
            let new_prefs = new_prefs.as_hash().unwrap();
            for (yaml_name, yaml_value) in new_prefs {
                let name = as_str_checked(yaml_name);
                if let Err(e) = name {
                    error!("{}", e.context(
                        format!("name '{}' is not a string in file {}", yaml_to_string(yaml_name, 0), file_name)));
                } else {
                    match yaml_value {
                        Yaml::Hash(_) => add_prefs(map, yaml_value, &(name.unwrap().to_string() + "_"), file_name),
                        Yaml::Array(_) => error!("name '{}' has illegal array value {} in file '{}'",
                                                 yaml_to_string(yaml_name, 0), yaml_to_string(yaml_value, 0), file_name),
                        Yaml::String(_) | Yaml::Boolean(_) | Yaml::Integer(_) | Yaml::Real(_) => {
                            let trimmed_name = name_prefix.to_string() + name.unwrap().trim();
                            let mut yaml_value = yaml_value.to_owned();
                            if let Some(value) = yaml_value.as_str() {
                                yaml_value = Yaml::String(value.to_string());
                            }
                            map.insert(trimmed_name, yaml_value);
                        },
                        _ => error!("name '{}' has illegal {:#?} value {} in file '{}'",
                                    yaml_to_string(yaml_name, 0), yaml_value, yaml_to_string(yaml_value, 0), file_name),
                    }
                }                  
            }
        }
    }
}


thread_local!{
    static DEFAULT_USER_PREFERENCES: Preferences = Preferences::user_defaults();
    static DEFAULT_API_PREFERENCES: Preferences = Preferences::api_defaults();
    static PREF_MANAGER: Rc<RefCell<PreferenceManager>> = 
            Rc::new( RefCell::new( PreferenceManager::default() ) );

}

/// PreferenceManager keeps track of user and api prefs along with current files
///
/// If one of the `FileAndTime` files changes while the program is running, the values will auto-update
/// Among other things, that means that a UI that changes a user pref will be reflected the next time someone gets speech, braille, etc.
//
// Note: I experimented with PREF_MANAGER being a Result<PreferenceManager> in the case of no rule files,
//   but it ended up being a mess (lots of unwrapping). Having a field is much cleaner.
//   Also note that if 'error' is not an empty string, SpeechRules can't work so using those requires a check.
#[derive(Debug, Default)]
pub struct PreferenceManager {
    rules_dir: PathBuf,                   // full path to rules dir
    user_prefs: Preferences,              // prefs that come from reading prefs.yaml (system and user locations)
    api_prefs: Preferences,               // prefs set by API calls (along with some defaults not in the user settings such as "pitch")
    sys_prefs_file: Option<FileAndTime>,  // the system prefs.yaml file
    user_prefs_file: Option<FileAndTime>, // the user prefs.yaml file
    intent: PathBuf,                      // the intent rule style file
    speech: PathBuf,                      // the speech rule style file
    overview: PathBuf,                    // the overview rule file
    navigation: PathBuf,                  // the navigation rule file
    speech_unicode: PathBuf,              // short unicode.yaml file
    speech_unicode_full: PathBuf,         // full unicode.yaml file
    speech_defs: PathBuf,                 // the definition.yaml file
    braille: PathBuf,                     // the braille rule file
    braille_unicode: PathBuf,             // short braille unicode file
    braille_unicode_full: PathBuf,        // full braille unicode file
    braille_defs: PathBuf,                // the definition.yaml file
}


impl fmt::Display for PreferenceManager {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        writeln!(f, "PreferenceManager:")?;
        writeln!(f, "  user prefs:\n{}", self.user_prefs)?;
        writeln!(f, "  api prefs:\n{}", self.api_prefs)?;
        writeln!(f, "  style files: {:?}", self.speech.as_path())?;
        writeln!(f, "  unicode files: {:?}", self.speech_unicode.as_path())?;
        writeln!(f, "  intent files: {:?}", self.intent.as_path())?;
        writeln!(f, "  speech definition files: {:?}", self.speech_defs)?;
        writeln!(f, "  braille definition files: {:?}", self.braille_defs)?;
        return Ok(());
    }
}

impl PreferenceManager {
    /// Initialize (the) PreferenceManager (a global var).
    /// 'rules_dir' is the path to "Rules" unless the env var MathCATRulesDir is set
    /// 
    /// If rules_dir is an empty PathBuf, the existing rules_dir is used (an error if it doesn't exist)
    pub fn initialize(&mut self, rules_dir: PathBuf) -> Result<()> {
        // Resolve the rules directory to an absolute, canonical path.
        // If canonicalize() fails (e.g., ACCESS_DENIED in containers), fall back to:
        //   - returning the path as-is if it is already absolute,
        //   - prepending the current working directory if it is relative.
        // Note: if current_dir() also fails, unwrap_or_default yields an empty PathBuf,
        //       and the result may remain relative.
        #[cfg(not(feature = "include-zip"))]
        let rules_dir = canonicalize_shim(&rules_dir)
            .with_context(|| format!("set_rules_dir: could not canonicalize path {}", rules_dir.display()))?;

        self.set_rules_dir(&rules_dir)?;
        self.set_preference_files()?;
        self.set_all_files(&rules_dir)?;
        return Ok( () );
        
    }

    pub fn get() -> Rc<RefCell<PreferenceManager>> {
        return PREF_MANAGER.with( |pm| pm.clone() );
    }

    /// Return a `PreferenceHashMap` that is the merger of the api prefs onto the user prefs.
    pub fn merge_prefs(&self) -> PreferenceHashMap {
        let mut merged_prefs = self.user_prefs.prefs.clone();
        merged_prefs.extend(self.api_prefs.prefs.clone());
        debug!("user: NavVerbosity {}, merged {}",
                self.user_prefs.prefs.get("NavVerbosity").unwrap().as_str().unwrap(),
                merged_prefs.get("NavVerbosity").unwrap().as_str().unwrap());
        return merged_prefs;
    }

    /// Set the rules dir and return failure if it is a bad directory (non-existent, can't find all files, ...)
    fn set_rules_dir(&mut self, rules_dir: &Path) -> Result<()> {
        // Fix: should make sure all files exists -- fail if not true
        if !is_dir_shim(rules_dir) {
            bail!("Unable to find MathCAT Rules directory '{}'", rules_dir.to_string_lossy())
        }
        self.rules_dir = rules_dir.to_path_buf();
        return Ok( () );
    }

    /// Set the rules dir and return failure if it is a bad directory (non-existent, can't find all files, ...)
    pub fn get_rules_dir(&self) -> PathBuf {
        // Fix: should make sure rules_dir is set -- fail if not true
        return self.rules_dir.clone();
    }

    /// Read the preferences from the files (if not up to date) and set the preferences and preference files
    /// Returns failure if the files don't exist or have errors
    pub fn set_preference_files(&mut self) -> Result<()> {
        return self.set_preference_files_using(user_config_dir);

        /// The directory with the user's preferences: None if they are ignored or if there is no such directory (typical for Android apps)
        fn user_config_dir() -> Option<PathBuf> {
            if PreferenceManager::ignore_user_prefs(std::env::var_os("MATHCAT_IGNORE_USER_PREFS").as_deref()) {
                return None;
            }
            return dirs::config_dir();
        }
    }

    /// Does the work of `set_preference_files`. `user_config_dir` is only called if the files need to be read.
    fn set_preference_files_using(&mut self, user_config_dir: impl FnOnce() -> Option<PathBuf>) -> Result<()> {
        // first, read in the preferences -- need to determine which files to read next
        // the prefs files are in the rules dir and the user dir; differs from other files
        if self.api_prefs.prefs.is_empty() {
            self.api_prefs = Preferences{ prefs: DEFAULT_API_PREFERENCES.with(|defaults| defaults.prefs.clone()) };
        }

        let should_update_system_prefs = self.sys_prefs_file.is_none() || !self.sys_prefs_file.as_ref().unwrap().is_up_to_date();
        let should_update_user_prefs = self.user_prefs_file.is_none() || !self.user_prefs_file.as_ref().unwrap().is_up_to_date();
        if !(should_update_system_prefs || should_update_user_prefs) {
            return Ok( () );            // no need to do anything else
        }

        let mut prefs = Preferences::default();

        let system_prefs_file: PathBuf = self.rules_dir.join("prefs.yaml");
        if is_file_shim(&system_prefs_file) {
            let defaults = DEFAULT_USER_PREFERENCES.with(|defaults| defaults.clone());
            prefs = Preferences::read_prefs_file(&system_prefs_file, defaults)?;
            self.sys_prefs_file = Some( FileAndTime::new_with_time(system_prefs_file.clone()) );
        } else {
            error!("MathCAT couldn't open file system preference file '{}'.\nUsing fallback defaults which may be inappropriate.",
                        system_prefs_file.to_str().unwrap());
        };

        let user_prefs_file = user_config_dir().map(|dir| dir.join("MathCAT/prefs.yaml"));
        if let Some(user_prefs_file) = &user_prefs_file && is_file_shim(user_prefs_file) {
            prefs = Preferences::read_prefs_file(user_prefs_file, prefs)?;
        }
        // Always set the file and time (with an empty path if there is no config dir). Otherwise, the files would be read again
        // on every call, which throws away the preferences that were set by the caller, such as "Language" (#277).
        self.user_prefs_file = Some( FileAndTime::new_with_time(user_prefs_file.clone().unwrap_or_default()) );

        if prefs.prefs.is_empty() {
            let user_prefs_file_name = match user_prefs_file {
                None => "No user config directory".to_string(),
                Some(file) => file.to_string_lossy().to_string(),
            };
            bail!("Didn't find preferences in rule directory ('{}') or user directory ('{}')", system_prefs_file.to_string_lossy(), user_prefs_file_name);
        }
        if let Some(braille_code) = prefs.prefs.get("BrailleCode") {
            let braille_code = self.braille_code_name(braille_code.as_str().unwrap_or_default());
            prefs.prefs.insert("BrailleCode".to_string(), Yaml::String(braille_code));
        }
        self.set_files_based_on_changes(&prefs)?;
        self.user_prefs = prefs;

        // with "Language: Auto", the separators come from "LanguageAuto" (set by the caller), not from the prefs file
        self.set_separators(&self.speech_language())?;
        
        return Ok( () );
    }

    /// True when `MATHCAT_IGNORE_USER_PREFS` is present. An empty value still counts as set.
    fn ignore_user_prefs(flag: Option<&std::ffi::OsStr>) -> bool {
        flag.is_some()
    }

    fn set_all_files(&mut self, rules_dir: &Path) -> Result<()> {
        // try to find ./Rules/lang/style.yaml and ./Rules/lang/style.yaml
        // we go through a series of fallbacks -- we try to maintain the language if possible

        let language = self.speech_language();
        let language_dir = rules_dir.join("Languages");
        self.set_speech_files(&language_dir, &language, None)?;  // also sets style file

        let braille_code = self.pref_to_string("BrailleCode");
        let braille_dir = rules_dir.join("Braille");
        self.set_braille_files(&braille_dir, &braille_code)?;
        return Ok(());
    }

    fn set_speech_files(&mut self, language_dir: &Path, language: &str, new_speech_style: Option<&str>) -> Result<()> {
        PreferenceManager::unzip_files(language_dir, language, Some("en"))?;
        let find = |file_name: &str| PreferenceManager::find_file(language_dir, language, Some("en"), file_name);
        self.intent = find("intent.yaml")?;
        self.overview = find("overview.yaml")?;
        self.navigation = find("navigate.yaml")?;

        self.speech_unicode = find("unicode.yaml")?;
        self.speech_unicode_full = find("unicode-full.yaml")?;

        self.speech_defs = find("definitions.yaml")?;

        match new_speech_style {
            Some(style_name) => self.set_style_file(language_dir, language, style_name)?,
            // use the old style name if one isn't given
            None => self.set_style_file(language_dir, language, &self.pref_to_string("SpeechStyle"))?,
        }
        return Ok( () );
    }

    /// The speech files that `set_speech_files` sets (the ones `invalidate_speech_language_caches` invalidates the caches of)
    fn speech_files(&self) -> [PathBuf; 7] {
        return [
            self.intent.clone(), self.overview.clone(), self.navigation.clone(),
            self.speech_unicode.clone(), self.speech_unicode_full.clone(),
            self.speech_defs.clone(), self.speech.clone(),
        ];
    }

    fn set_style_file(&mut self, language_dir: &Path, language: &str, style_file_name: &str) -> Result<()> {
        let style_file_name = style_file_name.to_string() + "_Rules.yaml";
        self.speech = PreferenceManager::find_file(language_dir, language, Some("en"), &style_file_name)?;
        // debug!("set_style_file: language_dir: {}, language: {}, style_file_name: {}, self.speech: {}",
        //        language_dir.display(), language, style_file_name, self.speech.display());
        return Ok( () );
    }

    /// Returns the name of the braille code whose rules are used for `braille_code`.
    /// It must be spelled exactly like the code's name: the name also chooses the code that cleans up what the rules write.
    /// * "nemeth" is "Nemeth" (on Windows, the directory would be found with either name)
    /// * a code that has only rules (no Rust code) keeps its name, so a new code can be tried without compiling MathCAT
    /// * a region is ignored because no braille code has one
    /// * "UEB" is used if there are no rules for the code, as it is for the files (see `set_braille_files`)
    fn braille_code_name(&self, braille_code: &str) -> String {
        let braille_dir = self.rules_dir.join("Braille");
        let code = braille_code.split('-').next().unwrap_or_default();
        let code = crate::braille::braille_code_name(code).unwrap_or(code);
        let is_dir_name = !code.is_empty() && code.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '_');
        if is_dir_name && is_dir_shim(&braille_dir.join(code)) {
            return code.to_string();
        }
        warn!("Couldn't find rules for braille code '{braille_code}'");
        return if is_dir_shim(&braille_dir.join("UEB")) {"UEB".to_string()} else {braille_code.to_string()};
    }

    fn set_braille_files(&mut self, braille_rules_dir: &Path, braille_code_name: &str) -> Result<()> {
        // Fix: Currently the braille code and the directory it lives in have to have the same name
        PreferenceManager::unzip_files(braille_rules_dir, braille_code_name, Some("UEB"))?;

        let find = |file_name: &str| PreferenceManager::find_file(braille_rules_dir, braille_code_name, Some("UEB"), file_name);
        self.braille = find(&(braille_code_name.to_string() + "_Rules.yaml"))?;

        self.braille_unicode = find("unicode.yaml")?;
        self.braille_unicode_full = find("unicode-full.yaml")?;

        self.braille_defs = find("definitions.yaml")?;
        return Ok( () );
    }

    /// If some preferences have changed, we may need to recompute other ones
    /// The key prefs are Language, SpeechStyle, and BrailleCode, along with DecimalSeparator
    fn set_files_based_on_changes(&mut self, new_prefs: &Preferences) -> Result<()> {
        let old_language = self.user_prefs.prefs.get("Language");       // not set if first time
        if old_language.is_none() {
            return Ok( () );            // if "Language" isn't set yet, nothing else is either -- first time through, so no updating needed.
        }

        let old_language = old_language.unwrap();
        let new_language = new_prefs.prefs.get("Language").unwrap();
        debug!("set_files_based_on_changes: old_language={old_language:?}, new_language={new_language:?}");
        let language = self.resolve_speech_language(new_language.as_str().unwrap().to_string());
        if old_language != new_language {
            let language_dir = self.rules_dir.join("Languages");
            self.set_speech_files(&language_dir, &language, None)?;  // also sets style file
        } else {
            let old_speech_style = self.user_prefs.prefs.get("SpeechStyle").unwrap();
            let new_speech_style = new_prefs.prefs.get("SpeechStyle").unwrap();
            let language_dir = self.rules_dir.join("Languages");
            if old_speech_style != new_speech_style {
                self.set_speech_files(&language_dir, &language, new_speech_style.as_str())?;
            }
        }

        let old_braille_code = self.user_prefs.prefs.get("BrailleCode").unwrap();
        let new_braille_code = new_prefs.prefs.get("BrailleCode").unwrap();
        if old_braille_code != new_braille_code {
            let braille_code_dir = self.rules_dir.join("Braille");
            self.set_braille_files(&braille_code_dir, new_braille_code.as_str().unwrap())?;  // also sets style file
        }

        return Ok( () );
    }

    /// Unzip the files if needed
    /// Returns true if it unzipped them
    pub fn unzip_files(path: &Path, lang: &str, default_lang: Option<&str>) -> Result<bool> {
        return PreferenceManager::unzip_files_locked(path, lang, default_lang);
    }

    fn unzip_files_locked(path: &Path, lang: &str, default_lang: Option<&str>) -> Result<bool> {
        thread_local!{
            /// when a language/braille code dir is unzipped, it is recorded here
            static UNZIPPED_FILES: RefCell<HashSet<String>> = RefCell::new( HashSet::with_capacity(31));
        }
        // ignore regional subdirs
        let dir = PreferenceManager::get_language_dir(path, lang, default_lang)?;
        let language = if dir.ends_with(lang) {lang} else {dir.file_name().unwrap().to_str().unwrap()};
        let zip_file_name = language.to_string() + ".zip";
        let zip_file_path = dir.join(&zip_file_name);
        let zip_file_string = zip_file_path.to_string_lossy().to_string();
        // debug!("unzip_files: dir: {}, zip_file_name: {}, zip_file_path: {}", dir.display(), zip_file_name, zip_file_string);
        if UNZIPPED_FILES.with( |unzipped_files| unzipped_files.borrow().contains(&zip_file_string)) {
            return Ok(false);
        }

        let result = match zip_extract_shim(&dir, &zip_file_name) {
            Err(e) => {
                if lang.contains('-') {
                    // try again in parent dir of regional language
                    let language = lang.split_once('-').unwrap_or((lang, "")).0; // get the parent language
                    // debug!("unzip_files: trying again in parent language: {}", language);
                    PreferenceManager::unzip_files_locked(path, language, default_lang)
                                                .with_context(|| format!("Couldn't open zip file {zip_file_string} in parent {language}: {e}."))?
                } else {
                    // maybe just regional dialects
                    let mut regional_dirs = Vec::new();
                    find_all_dirs_shim(&dir, &mut regional_dirs);
                    for dir in regional_dirs {
                        // debug!("unzip_files: trying again in subdir: {}", dir.display());
                        let language = format!("{}-{}", lang, dir.file_name().unwrap().to_str().unwrap());
                        if let Ok(result) =PreferenceManager::unzip_files_locked(path, &language, default_lang) {
                            return Ok(result);
                        }
                    }
                    bail!("Couldn't open zip file {}: {}.", zip_file_string, e)
                }
            },
            Ok(result) => {
                result
            },
        };

        UNZIPPED_FILES.with( |unzipped_files| unzipped_files.borrow_mut().insert(zip_file_string.clone()) );
        return Ok(result);
    }

    /// Set BlockSeparators and DecimalSeparators
    /// FIX: changing these values could change the parse, so we really should reparse the original expr, but that doesn't exist anymore (store the original string???)
    ///
    /// Note: DecimalSeparator is user-facing (can be Auto), DecimalSeparators is code-facing (always a char)
    fn set_separators(&mut self, language_country: &str) -> Result<()> {
        // This list was generated from https://en.wikipedia.org/wiki/Decimal_separator#Countries_using_decimal_point
        // The countries were then mapped to language(s) using https://en.wikipedia.org/wiki/List_of_official_languages_by_country_and_territory
        // When a language was used in other countries that used a "," separator, the language+country is listed 
        //   Sometimes there are multiple languages used in a country -- they are all listed, sometimes with a country code
        // The country code isn't used when the language is used in smaller countries (i.e, when "." is more likely correct)
        //   This decision is sometimes a bit arbitrary
        //   For example, Swahili (sw) is used in: Democratic Republic of the Congo, Kenya, Rwanda, Tanzania, and Uganda.
        //   Of these, Kenya, Tanzania, and Uganda are listed as using "." and I include Swahili in the list below.
        static USE_DECIMAL_SEPARATOR: phf::Set<&str> = phf_set! {
            "en", "bn", "km", "el-cy", "tr-cy", "zh", "es-do", "ar", "es-sv", "es-gt", "es-hn", "hi", "as", "gu", "kn", "ks",
            "ml", "mr", "ne", "or", "pa", "sa", "sd", "ta", "te", "ur", "he", "ja", "sw", "ko", "de-li", "ms", "dv", "mt", "es-mx", "my",
            "af-na", "es-ni", "es-pa", "fil", "ms-sg", "si", "th",
            "fa",   // Persian: '٫' with Persian digits, '.' with Latin digits -- never ','
            "es-419", // latin america
        };
        
        let decimal_separator = self.pref_to_string("DecimalSeparator");
        if !["Auto", ",", "."].contains(&decimal_separator.as_str()) {
            return Ok( () );
        }

        if language_country == "Auto" && decimal_separator == "Auto" {
            return Ok( () );        // "Auto" doesn't tell us anything -- we will get called again when Language is set
        }

        let language_country = language_country.to_ascii_lowercase();
        let language_country = &language_country;
        let mut lang_country_split = language_country.split('-');
        let language = lang_country_split.next().unwrap_or("");
        let country = lang_country_split.next().unwrap_or("");
        let mut use_period = decimal_separator == ".";
        if decimal_separator == "Auto" {
            // if we don't have a match for the lang-country, then just try lang
            use_period = USE_DECIMAL_SEPARATOR.contains(language_country) || USE_DECIMAL_SEPARATOR.contains(language);
        }
        // debug!("set_separators: use_period: {}", use_period);
        self.user_prefs.prefs.insert("DecimalSeparators".to_string(), Yaml::String((if use_period {"."} else {","}).to_string()));
        let mut block_separators =  (if use_period {", \u{00A0}\u{202F}"} else {". \u{00A0}\u{202F}"}).to_string();
        if country == "ch" || country == "li" { // Switzerland and Liechtenstein also use ` as a block separator, at least in some cases
            block_separators.push('\'');
        }
        self.user_prefs.prefs.insert("BlockSeparators".to_string(), Yaml::String(block_separators));
        return Ok( () );
    }


    /// The value of the "DigitGrouping" preference. "Auto" (or an unknown value) is based on the language used for speech.
    pub(crate) fn digit_grouping(&self) -> DigitGrouping {
        // The languages whose numbers use the pattern "#,##,##0" in the Unicode CLDR.
        // Kannada, Sinhala, and Urdu are not listed because the CLDR has groups of three digits for them.
        static USE_INDIAN_GROUPING: phf::Set<&str> = phf_set! {
            "as", "bn", "brx", "ccp", "dz", "gu", "hi", "kok", "kxv", "ml", "mr", "ne", "or", "pa", "sa", "ta", "te", "xnr",
            "en-in",
        };
        // The CLDR has groups of three digits for these, but numbers are named by ten thousands, so groups of four are also used.
        static USE_GROUPS_OF_FOUR: phf::Set<&str> = phf_set! { "zh", "ja", "ko" };

        return match self.pref_to_string("DigitGrouping").as_str() {
            "3" => DigitGrouping::Threes,
            "Indian" => DigitGrouping::Indian,
            "4" => DigitGrouping::Fours,
            _ => {
                let language_country = self.speech_language().to_ascii_lowercase();
                let language = language_country.split('-').next().unwrap_or_default();
                if USE_INDIAN_GROUPING.contains(&language_country) || USE_INDIAN_GROUPING.contains(language) {
                    DigitGrouping::Indian
                } else if USE_GROUPS_OF_FOUR.contains(language) {
                    DigitGrouping::Fours
                } else {
                    DigitGrouping::Threes
                }
            },
        };
    }

    /// Find a file matching `file_name` by starting in the regional directory and looking to the language.
    /// If that fails, fall back to looking for the default repeating the same process -- something needs to be found or MathCAT crashes
    fn find_file(rules_dir: &Path, lang: &str, default_lang: Option<&str>, file_name: &str) -> Result<PathBuf> {
        // rules_dir: is the root of the search
        //   to that we add the language dir(s)
        //   if file_name doesn't exist in the language dir(s), we try to find it in the default dir
        //   the exception to this is if it ends with _Rules.yaml, we look for other _Rules.yaml files
        // returns the location of the file_name found

        // start by trying to find a dir that exists
        let lang_dir = PreferenceManager::get_language_dir(rules_dir, lang, default_lang)?;
        // now find the file name in the dirs
        // we start with the deepest dir and walk back to towards Rules
        let mut alternative_style_file = None;      // back up in case we don't find the target style in lang_dir
        let looking_for_style_file = file_name.ends_with("_Rules.yaml");
        for os_path in lang_dir.ancestors() {   // ancestor returns self and ancestors
            let path = os_path.join(file_name);
            // debug!("find_file: checking file: {}", path.to_string_lossy());
            if is_file_shim(&path) {
                // we make an exception for definitions.yaml -- there a language specific checks for Hundreds, etc
                if !(file_name == "definitions.yaml" && os_path.ends_with("Rules")) {
                    // debug!("find_file -- found={}", path.to_string_lossy());
                    return Ok(path);
                }
            };
            if looking_for_style_file && alternative_style_file.is_none() &&
               let Ok(alt_file_path) = find_any_style_file(os_path) {
                    // debug!("find_file: found alternative style file '{}'", alt_file_path.display());
                    alternative_style_file = Some(alt_file_path);
                }
            if os_path.ends_with("Rules") {
                // at root of Rules directory
                break;
            }
        }


        if let Some(result) = alternative_style_file {
            // debug!("find_file: found alternative_style_file '{}'", result.to_string_lossy());
            return Ok(result);     // found an alternative style file in the same lang dir
        }

        // try a subdir (regional dialect) of the language dir
        let mut regional_dirs = Vec::new();
        find_all_dirs_shim(&lang_dir, &mut regional_dirs);
        for dir in regional_dirs {
            // debug!("find_file: trying again in subdir: {}", dir.display());
            // debug!(" ... files found = {:?}", find_files_in_dir_that_ends_with_shim(&dir, file_name));
            if find_files_in_dir_that_ends_with_shim(&dir, ".yaml").contains(&file_name.to_string()) {
                let path = dir.join(file_name);
                if is_file_shim(&path) {
                    return Ok(path);
                }
            }
        }

        if let Some(default_lang) = default_lang {
            // try again with the default language (we're likely in trouble)
            return PreferenceManager::find_file(rules_dir, default_lang, None, file_name);
        }
        
        // We are done for -- MathCAT can't do anything without the required files!
        bail!("Wasn't able to find/read MathCAT required file in directory: {}\n\
               Initially looked in there for language specific directory: {}\n\
               Looking for file: {}",
            rules_dir.to_str().unwrap(), lang, file_name);


        /// try to find a xxx_Rules.yaml file -- returns an error if none is found ()
        fn find_any_style_file(path: &Path) -> Result<PathBuf> {    
            // try to find a xxx_Rules.yaml file
            // we find the first file because this is the deepest (most language specific) speech rule file
            let rule_files = find_files_in_dir_that_ends_with_shim(path, "_Rules.yaml");
            if rule_files.is_empty() {
                bail!{"didn't find file"};
            } else {
                return Ok( path.join(rule_files[0].clone()) );
            }
        }
    }

    fn get_language_dir(rules_dir: &Path, lang: &str, default_lang: Option<&str>) -> Result<PathBuf> {
        // return 'Rules/Language/fr', 'Rules/Language/en/gb', etc, if they exist.
        // fall back to main language, and then to default_dir if language dir doesn't exist
        let full_path = rules_dir.join(lang.replace('-', std::path::MAIN_SEPARATOR_STR));
        for parent in full_path.ancestors() {
            if parent == rules_dir {
                break;
            } else if is_dir_shim(parent) {
                return Ok(parent.to_path_buf());
            }
        }

        // didn't find the language -- try again with the default language
        match default_lang {
            Some(default_lang) => {
                warn!("Couldn't find rules for language {lang}, ");
                return PreferenceManager::get_language_dir(rules_dir, default_lang, None);
            },
            None => {
                // We are done for -- MathCAT can't do anything without the required files!
                bail!("Wasn't able to find/read directory for language {}\n
                        Wasn't able to find/read MathCAT default language directory: {}",
                        lang, rules_dir.join(default_lang.unwrap_or("")).as_os_str().to_str().unwrap());
            }
        }
    }

    
    /// Return the speech rule style file locations.
    pub fn get_rule_file(&self, name: &RulesFor) -> &Path {
        let files = match name {
            RulesFor::Intent => &self.intent,
            RulesFor::Speech => &self.speech,
            RulesFor::OverView => &self.overview,
            RulesFor::Navigation => &self.navigation,
            RulesFor::Braille => &self.braille,
        };
        return files.as_path();
    }

    /// Return the unicode.yaml file locations.
    pub fn get_speech_unicode_file(&self) ->(&Path, &Path) {
        return (self.speech_unicode.as_path(), self.speech_unicode_full.as_path());
    }

    /// Return the unicode.yaml file locations.
    pub fn get_braille_unicode_file(&self) -> (&Path, &Path) {
        return (self.braille_unicode.as_path(), self.braille_unicode_full.as_path());
    }

    /// Return the definitions.yaml file locations.
    pub fn get_definitions_file(&self, use_speech_defs: bool) -> &Path {
        let defs_file = if use_speech_defs {&self.speech_defs} else {&self.braille_defs};
        return defs_file;
    }

    /// Return the TTS engine currently in use.
    pub fn get_tts(&self) -> TTS {
        let tts: String = self.pref_to_string("TTS");
        return tts.parse().unwrap_or_else(|_| {
            warn!("found unknown value for TTS: '{tts}'");
            TTS::None
        })
    }

    /// Set the string-valued preference.
    /// 
    /// Note: changing the language, speech style, or braille code might fail if the files don't exist.
    ///   If this happens, the preference is not set and an error is returned.
    /// If "LanguageAuto" is set, we assume "Language" has already be checked to be "Auto"
    pub fn set_string_pref(&mut self, key: &str, value: &str) -> Result<()> {

        // verify language, braille, and SpeechStyle because these are used as access into the file system
        // should be an ascii string with only letters, dashes, and underscores
        if matches!(key, "Language" | "BrailleCode" | "SpeechStyle") &&
           !value.chars().all(|c| matches!(c, 'a'..='z' | 'A'..='Z' | '_' | '-')) {
            bail!("{} is an invalid value! Must contains only ascii letters, '_', or'-'", key);
        }

        // don't do an update if the value hasn't changed
        let api_pref: Option<&Yaml> = self.api_prefs.prefs.get(key);
        if api_pref.is_none() && !self.user_prefs.prefs.contains_key(key) {
            bail!("{key} is an unknown MathCAT preference!");
        }
        // the old value might not be a string (e.g., "DigitGrouping: 4" in a prefs file is an integer)
        if self.pref_to_string(key) == value {
            return Ok( () );
        }
        let braille_code;
        let value = if key == "BrailleCode" {
            braille_code = self.braille_code_name(value);
            if self.pref_to_string(key) == braille_code {
                return Ok( () );
            }
            braille_code.as_str()
        } else {
            value
        };
        // "LanguageAuto" is set by the caller (the AT), so it is an API preference: as a user preference, reading the prefs
        // file again would throw it away. It is only an API preference already if "Language" was changed to "Auto".
        let is_user_pref = api_pref.is_none() && key != "LanguageAuto";
        self.reset_files_from_preference_change(key, value)?;

        // the value is known to differ from the old one (see above)
        let is_decimal_separators_changed = key == "DecimalSeparator";
        let is_language_changed = matches!(key, "Language" | "LanguageAuto");
        let current_decimal_separator = self.pref_to_string("DecimalSeparator");

        // debug!("Setting ({}) {} to '{}'", if is_user_pref {"user"} else {"sys"}, key, value);
        if is_user_pref {
            self.user_prefs.prefs.insert(key.to_string(), Yaml::String(value.to_string()));
            if is_decimal_separators_changed || (current_decimal_separator == "Auto" && is_language_changed) {
                self.set_separators(&self.speech_language())?;
            }
        } else {
            // "LanguageAuto" can be here (see reset_files_from_preference_change)
            self.api_prefs.prefs.insert(key.to_string(), Yaml::String(value.to_string()));
        }
        // the code above only updates the separators for user preferences
        if key == "LanguageAuto" && self.pref_to_string("DecimalSeparator") == "Auto" {
            self.set_separators(value)?;
        }
        return Ok( () );
    }

    /// The language used for speech: "Language", or "LanguageAuto" when "Language" is "Auto" ("en" if that isn't set either).
    pub(crate) fn speech_language(&self) -> String {
        return self.resolve_speech_language(self.pref_to_string("Language"));
    }

    fn resolve_speech_language(&self, mut language: String) -> String {
        if language == "Auto" {
            language = self.pref_to_string("LanguageAuto");
            if language.is_empty() || language == "Auto" {
                return "en".to_string();
            }
        }
        return language;
    }

    fn reset_files_from_preference_change(&mut self, changed_pref: &str, changed_value: &str) -> Result<()> {       
        if changed_pref == "Language" && changed_value == "Auto" {
            // Language must have had a non-Auto value -- set LanguageAuto to old value so (probable) next change to LanguageAuto works well
            self.api_prefs.prefs.insert("LanguageAuto".to_string(), Yaml::String(self.speech_language()));
            return Ok( () );
        }

        let changed_pref = if changed_pref == "LanguageAuto" {"Language"} else {changed_pref};
        let language_dir = self.rules_dir.join("Languages");
        match changed_pref {
            "Language" => {
                let old_speech_files = self.speech_files();
                self.set_speech_files(&language_dir, changed_value, None)?;
                // Reading the rule files is slow. A new language often uses the same files
                // (e.g., "en-us" after "en", since there is no "en/us" dir), and then the cached rules are still good.
                if self.speech_files() != old_speech_files {
                    crate::speech::invalidate_speech_language_caches();
                }
            },
            "SpeechStyle" => {
                self.set_style_file(&language_dir, &self.speech_language(), changed_value)?;
                crate::speech::invalidate_speech_style_caches();
            },
            "BrailleCode" => {
                let braille_dir = self.rules_dir.join("Braille");
                self.set_braille_files(&braille_dir, changed_value)?;
                crate::speech::invalidate_braille_caches();
            },
            _ => (),
        }
        return Ok( () );
    }

    /// Set the number-valued preference.
    /// All number-valued preferences are stored with type `f64`.
    pub fn set_api_float_pref(&mut self, key: &str, value: f64) {
        self.api_prefs.prefs.insert(key.to_string(), Yaml::Real(value.to_string()));
    }

    /// Set an integer-valued preference (e.g., `BrailleLineLength`).
    pub fn set_api_integer_pref(&mut self, key: &str, value: usize) {
        self.api_prefs.prefs.insert(key.to_string(), Yaml::Integer(value as i64));
    }

    /// For tests that need a pref without reading a prefs file (nothing is reloaded, unlike [`Self::set_string_pref`]).
    #[cfg(test)]
    pub fn set_api_string_pref(&mut self, key: &str, value: &str) {
        self.api_prefs.prefs.insert(key.to_string(), Yaml::String(value.to_string()));
    }

    pub fn set_api_boolean_pref(&mut self, key: &str, value: bool) {
        self.api_prefs.prefs.insert(key.to_string(), Yaml::Boolean(value));
    }

    /// Return the current speech rate.
    pub fn get_rate(&self) -> f64 {
        return match &self.pref_to_string("Rate").parse::<f64>() {
            Ok(val) => *val,
            Err(_) => {
                warn!("Rate ('{}') can't be converted to a floating point number", self.pref_to_string("Rate"));
                DEFAULT_API_PREFERENCES.with(|defaults| defaults.prefs["Rate"].as_f64().unwrap())
            }
        };
    }

    pub fn get_api_prefs(&self) -> &Preferences {
        return &self.api_prefs;
    }

    /// returns value associated with 'name' or string NO_PREFERENCE
    /// 
    /// Note: Option/Result not used because most of the time we know the preference exists, so no unwrapping is needed for 95% of calls
    pub fn pref_to_string(&self, name: &str) -> String {
        let mut value = self.api_prefs.prefs.get(name);
        if value.is_none() {
            value = self.user_prefs.prefs.get(name);
        }
        return match value {
            None => NO_PREFERENCE.to_string(),
            Some(v) => match v {
                Yaml::String(s) => s.clone(),
                Yaml::Boolean(b)   => b.to_string(),
                Yaml::Integer(i)    => i.to_string(),
                Yaml::Real(s) => s.clone(),
                _  => NO_PREFERENCE.to_string(),       // shouldn't happen
            }
        }
    }

    // occasionally useful to check a pref value when debugging
    // fn get_pref(&self, pref_name: &str) -> String {
    //     return yaml_to_string(self.user_prefs.prefs.get(pref_name).unwrap(), 1);
    // }

    /// Warning!!! This is meant for testing only -- it overwrites any values from a user pref file and will be overwritten if the file is reread.
    ///  set_preference() is the function that should be called.
    /// This differs from set_preference in that the user preferences are changed, not the api ones
    pub fn set_user_prefs(&mut self, key: &str, value: &str) -> Result<()> {
        self.reset_files_from_preference_change(key, value)?;
        let is_decimal_separators_changed = key == "DecimalSeparator" && self.user_prefs.prefs.get("DecimalSeparator").unwrap().as_str().unwrap() != value;
        let is_language_changed = key == "Language" && self.user_prefs.prefs.get("Language").unwrap().as_str().unwrap() != value;
        self.user_prefs.prefs.insert(key.to_string(), Yaml::String(value.to_string()));
        if is_decimal_separators_changed || is_language_changed {
            self.set_separators(&self.speech_language())?;
        }

        return Ok(());
    }
}


/// A copy of some of the rules in a uniquely-named temp dir, so that a test can modify files without touching the real Rules dir
/// (other tests or programs might be reading those files).
/// When this is dropped (even on a panic), all thread-local global state (rules dir, prefs, caches) is restored
/// so other tests sharing the thread are unaffected.
#[cfg(all(test, not(feature = "include-zip")))]
pub(crate) struct TempRulesDir {
    dir: tempfile::TempDir,
}

#[cfg(all(test, not(feature = "include-zip")))]
impl TempRulesDir {
    /// Only the "en" (fallback), "zz" (test language), and "Nemeth" (braille) rules are copied,
    /// plus the top-level files they include (incl. the full system prefs.yaml — partial YAML
    /// left keys like DecimalSeparator missing and crashed on CI with no user AppData prefs).
    pub(crate) fn new() -> TempRulesDir {
        let dir = tempfile::Builder::new()
            .prefix("mathcat-test-rules-")
            .tempdir()
            .expect("create temp rules dir");
        let from = PathBuf::from(crate::abs_rules_dir_path());
        for subdir in ["Languages/en", "Languages/zz", "Intent", "Braille/Nemeth"] {
            copy_dir_all(&from.join(subdir), &dir.path().join(subdir));
        }
        for file in ["definitions.yaml", "intent.yaml", "prefs.yaml", "Languages/navigate.yaml", "Languages/elem-math.yaml", "Languages/calculus.yaml", "Braille/definitions.yaml", "Braille/shared_rules.yaml", "Braille/shared_spatial_rules.yaml"] {
            std::fs::copy(from.join(file), dir.path().join(file)).unwrap();
        }
        return TempRulesDir { dir };

        /// Recursively copy `src` into `dst` (creating `dst`).
        fn copy_dir_all(src: &Path, dst: &Path) {
            std::fs::create_dir_all(dst).unwrap();
            for entry in std::fs::read_dir(src).unwrap() {
                let entry = entry.unwrap();
                let from = entry.path();
                let to = dst.join(entry.file_name());
                if from.is_dir() {
                    copy_dir_all(&from, &to);
                } else {
                    std::fs::copy(&from, &to).unwrap();
                }
            }
        }
    }

    pub(crate) fn path(&self) -> &Path {
        return self.dir.path();
    }
}

#[cfg(all(test, not(feature = "include-zip")))]
impl Drop for TempRulesDir {
    fn drop(&mut self) {
        let _ = crate::interface::set_preference("CheckRuleFiles", "Prefs");
        PREF_MANAGER.with(|pref_manager| {
            let mut pref_manager = pref_manager.borrow_mut();
            // Force a full re-read: the stale temp paths would otherwise fool the up-to-date check.
            pref_manager.sys_prefs_file = None;
            pref_manager.user_prefs_file = None;
            let _ = pref_manager.initialize(PathBuf::from(crate::abs_rules_dir_path()));
        });
    }
}

#[cfg(test)]
mod tests {
    #[allow(unused_imports)]
    use crate::init_logger;

    // For these tests, it is assumed that there are Rules subdirs zz and zz/aa dir; there is no zz/ab
    // definitions.yaml is in Rules, zz, aa dirs
    // unicode.yaml is in zz
    // ClearSpeak_Rules.yaml is in zz
    // These files are NOT in the zipped up version -- hence the config
    use super::*;

    /// Version of abs_rules_dir_path that returns a PathBuf
    fn abs_rules_dir_path() -> PathBuf {
        return PathBuf::from(super::super::abs_rules_dir_path());
    }
    /// Return a relative path to Rules dir (ie, .../Rules/zz... returns zz/...)
    /// strip .../Rules from file path
    fn rel_path<'a>(rules_dir: &'a Path, path: &'a Path) -> &'a Path {
        let stripped_path = path.strip_prefix(rules_dir).unwrap();
        return stripped_path
    }

    fn speech_rule_files_cache_is_empty() -> bool {
        crate::speech::SPEECH_RULES.with(|rules| rules.borrow().rule_files_cache_is_empty())
    }

    fn speech_definitions_files_cache_is_empty() -> bool {
        crate::speech::SPEECH_RULES.with(|rules| rules.borrow().definitions_files_cache_is_empty())
    }

    fn speech_definitions_files_cache_path() -> PathBuf {
        crate::speech::SPEECH_RULES.with(|rules| rules.borrow().definitions_files_cache_path())
    }

    /// With "Language: Auto", the speech files and the separators follow "LanguageAuto", also when the speech style changes.
    #[test]
    fn automatic_language_style_change() {
        PREF_MANAGER.with(|pref_manager| {
            let mut pref_manager = pref_manager.borrow_mut();
            pref_manager.initialize(abs_rules_dir_path()).unwrap();
            pref_manager.set_user_prefs("Language", "en").unwrap();
            pref_manager.set_user_prefs("SpeechStyle", "ClearSpeak").unwrap();
            pref_manager.set_user_prefs("DecimalSeparator", "Auto").unwrap();
            pref_manager.set_user_prefs("Language", "Auto").unwrap();
            assert_eq!(&pref_manager.pref_to_string("LanguageAuto"), "en");     // the language before "Auto"
            pref_manager.set_string_pref("LanguageAuto", "fr").unwrap();
            assert_eq!(&pref_manager.pref_to_string("DecimalSeparators"), ",");
            assert_eq!(rel_path(&pref_manager.rules_dir, pref_manager.speech.as_path()), PathBuf::from("Languages/fr/ClearSpeak_Rules.yaml"));
            pref_manager.set_string_pref("SpeechStyle", "SimpleSpeak").unwrap();
            assert_eq!(rel_path(&pref_manager.rules_dir, pref_manager.speech.as_path()), PathBuf::from("Languages/fr/SimpleSpeak_Rules.yaml"));
            assert_eq!(&pref_manager.pref_to_string("DecimalSeparators"), ",");
        });
    }

    /// A prefs file reload in Auto mode should not reset the caller's detected language or its decimal mark.
    #[cfg(not(feature = "include-zip"))]
    #[test]
    fn automatic_language_survives_prefs_reload() {
        use crate::interface::{set_preference, set_rules_dir};
        let rules = TempRulesDir::new();
        set_rules_dir(rules.path().to_str().unwrap()).unwrap();
        set_preference("Language", "Auto").unwrap();
        set_preference("LanguageAuto", "zz").unwrap();
        set_preference("DecimalSeparator", "Auto").unwrap();
        set_preference("SpeechStyle", "SimpleSpeak").unwrap();
        let manager = PreferenceManager::get();
        let mut prefs = manager.borrow_mut();
        // Reload the default ClearSpeak style, independent of filesystem timestamp resolution.
        prefs.sys_prefs_file = None;
        prefs.set_preference_files().unwrap();
        assert_eq!(prefs.pref_to_string("LanguageAuto"), "zz");
        assert_eq!(prefs.pref_to_string("DecimalSeparators"), ",");
        assert_eq!(prefs.speech, rules.path().join("Languages/zz/ClearSpeak_Rules.yaml"));
    }

    /// Without a user config directory (e.g., in an Android app), the prefs files should be read only once:
    /// reading them again for each expression would throw away the language the caller set (#277).
    #[test]
    fn language_is_kept_without_config_dir() {
        PREF_MANAGER.with(|pref_manager| {
            let mut pref_manager = pref_manager.borrow_mut();
            pref_manager.initialize(abs_rules_dir_path()).unwrap();
            pref_manager.user_prefs_file = None;       // force the files to be read
            pref_manager.set_preference_files_using(|| None).unwrap();
            pref_manager.set_string_pref("Language", "es").unwrap();
            pref_manager.set_preference_files_using(|| panic!("the prefs files are up to date")).unwrap();
            assert_eq!(&pref_manager.pref_to_string("Language"), "es");
            pref_manager.user_prefs_file = None;       // other tests on this thread should read the user's file again
        });
    }

    /// An unset flag reads the user prefs file. Any set value, including empty, skips it.
    #[test]
    fn ignore_user_prefs_follows_the_flag() {
        use std::ffi::OsStr;
        assert!(!PreferenceManager::ignore_user_prefs(None));
        assert!(PreferenceManager::ignore_user_prefs(Some(OsStr::new("1"))));
        assert!(PreferenceManager::ignore_user_prefs(Some(OsStr::new(""))));
    }

    #[test]
    fn separators() {
        PREF_MANAGER.with(|pref_manager| {
            let mut pref_manager = pref_manager.borrow_mut();
            pref_manager.initialize(abs_rules_dir_path()).unwrap();
            pref_manager.set_user_prefs("Language", "en").unwrap();
            pref_manager.set_user_prefs("DecimalSeparator", "Auto").unwrap();
            assert_eq!(&pref_manager.pref_to_string("DecimalSeparators"), ".");
            assert_eq!(&pref_manager.pref_to_string("BlockSeparators"), ", \u{00A0}\u{202F}");

            pref_manager.set_user_prefs("Language", "sv").unwrap();
            assert_eq!(&pref_manager.pref_to_string("DecimalSeparators"), ",");
            assert_eq!(&pref_manager.pref_to_string("BlockSeparators"), ". \u{00A0}\u{202F}");

            // test potentially ambiguous language (defaults to comma decimal separator)
            pref_manager.set_user_prefs("Language", "es").unwrap();
            assert_eq!(&pref_manager.pref_to_string("DecimalSeparators"), ",");
            assert_eq!(&pref_manager.pref_to_string("BlockSeparators"), ". \u{00A0}\u{202F}");

            // test country override
            pref_manager.set_user_prefs("Language", "es-mx").unwrap();
            assert_eq!(&pref_manager.pref_to_string("DecimalSeparators"), ".");
            assert_eq!(&pref_manager.pref_to_string("BlockSeparators"), ", \u{00A0}\u{202F}");

            pref_manager.set_user_prefs("DecimalSeparator", ",").unwrap();
            assert_eq!(&pref_manager.pref_to_string("DecimalSeparators"), ",");
            assert_eq!(&pref_manager.pref_to_string("BlockSeparators"), ". \u{00A0}\u{202F}");

            pref_manager.set_user_prefs("DecimalSeparator", ".").unwrap();
            assert_eq!(&pref_manager.pref_to_string("DecimalSeparators"), ".");
            assert_eq!(&pref_manager.pref_to_string("BlockSeparators"), ", \u{00A0}\u{202F}");

            // set to illegal value -- should leave values as before
            pref_manager.set_user_prefs("DecimalSeparator", ";").unwrap();
            assert_eq!(&pref_manager.pref_to_string("DecimalSeparators"), ".");
            assert_eq!(&pref_manager.pref_to_string("BlockSeparators"), ", \u{00A0}\u{202F}");

            // manual
            pref_manager.set_user_prefs("DecimalSeparators", ",").unwrap();
            pref_manager.set_user_prefs("BlockSeparators", " ").unwrap();
            pref_manager.set_user_prefs("DecimalSeparator", "None").unwrap();
            assert_eq!(&pref_manager.pref_to_string("DecimalSeparators"), ",");
            assert_eq!(&pref_manager.pref_to_string("BlockSeparators"), " ");
        });
    }

    /// "DigitGrouping: Auto" follows the language and country; other values override them.
    #[test]
    fn digit_grouping() {
        PREF_MANAGER.with(|pref_manager| {
            let mut pref_manager = pref_manager.borrow_mut();
            pref_manager.initialize(abs_rules_dir_path()).unwrap();
            pref_manager.set_user_prefs("DigitGrouping", "Auto").unwrap();
            for (language, grouping) in [
                ("en", DigitGrouping::Threes), ("en-IN", DigitGrouping::Indian), ("en-gb", DigitGrouping::Threes),
                ("hi", DigitGrouping::Indian), ("ta-lk", DigitGrouping::Indian), ("te", DigitGrouping::Indian),
                ("ur", DigitGrouping::Threes), ("kn", DigitGrouping::Threes), ("fa", DigitGrouping::Threes),
                ("zh-tw", DigitGrouping::Fours), ("ja", DigitGrouping::Fours), ("ko", DigitGrouping::Fours),
            ] {
                pref_manager.set_user_prefs("Language", language).unwrap();
                assert_eq!(pref_manager.digit_grouping(), grouping, "language '{language}'");
            }
            pref_manager.set_string_pref("DigitGrouping", "Indian").unwrap();
            assert_eq!(pref_manager.digit_grouping(), DigitGrouping::Indian);
            pref_manager.set_string_pref("DigitGrouping", "3").unwrap();
            assert_eq!(pref_manager.digit_grouping(), DigitGrouping::Threes);

            // an unquoted number in a prefs file isn't a string
            pref_manager.user_prefs.prefs.insert("DigitGrouping".to_string(), Yaml::Integer(4));
            assert_eq!(pref_manager.digit_grouping(), DigitGrouping::Fours);
            pref_manager.set_string_pref("DigitGrouping", "Indian").unwrap();
            assert_eq!(pref_manager.digit_grouping(), DigitGrouping::Indian);
        });
    }

    #[test]
    fn find_simple_style() {
        PREF_MANAGER.with(|pref_manager| {
            let mut pref_manager = pref_manager.borrow_mut();
            pref_manager.initialize(abs_rules_dir_path()).unwrap();
            pref_manager.set_user_prefs("Language", "en").unwrap();
            pref_manager.set_user_prefs("SpeechStyle", "ClearSpeak").unwrap();
            assert_eq!(&pref_manager.pref_to_string("Language"), "en");
            assert_eq!(&pref_manager.pref_to_string("SpeechStyle"), "ClearSpeak");
            assert_eq!(rel_path(&pref_manager.rules_dir, pref_manager.speech.as_path()), PathBuf::from("Languages/en/ClearSpeak_Rules.yaml"));
        });
    }

cfg_if::cfg_if! {if #[cfg(not(feature = "include-zip"))] {  
    #[test]
    fn find_style_other_language() {
        // zz dir should have both ClearSpeak and SimpleSpeak styles
        // zz-aa dir should have only ClearSpeak style and unicode.yaml that includes the zz unicode but overrides "+"
        PREF_MANAGER.with(|pref_manager| {
            let mut pref_manager = pref_manager.borrow_mut();
            pref_manager.initialize(abs_rules_dir_path()).unwrap();
            pref_manager.set_user_prefs("Language", "en").unwrap();
            pref_manager.set_user_prefs("SpeechStyle", "SimpleSpeak").unwrap();
            assert_eq!(rel_path(&pref_manager.rules_dir, pref_manager.speech.as_path()), PathBuf::from("Languages/en/SimpleSpeak_Rules.yaml"));

            pref_manager.set_user_prefs("Language", "zz").unwrap();
            assert_eq!(&pref_manager.pref_to_string("Language"), "zz");
            assert_eq!(&pref_manager.pref_to_string("SpeechStyle"), "SimpleSpeak");
            assert_eq!(rel_path(&pref_manager.rules_dir, pref_manager.speech.as_path()), PathBuf::from("Languages/zz/SimpleSpeak_Rules.yaml"));

            // make sure language stays the same
            pref_manager.set_user_prefs("SpeechStyle", "ClearSpeak").unwrap();
            assert_eq!(&pref_manager.pref_to_string("SpeechStyle"), "ClearSpeak");
            assert_eq!(rel_path(&pref_manager.rules_dir, pref_manager.speech.as_path()), PathBuf::from("Languages/zz/ClearSpeak_Rules.yaml"));

            // make sure language stays the same
            pref_manager.set_user_prefs("SpeechStyle", "SimpleSpeak").unwrap();
            assert_eq!(&pref_manager.pref_to_string("SpeechStyle"), "SimpleSpeak");
            assert_eq!(rel_path(&pref_manager.rules_dir, pref_manager.speech.as_path()), PathBuf::from("Languages/zz/SimpleSpeak_Rules.yaml"));
        });
    }

    #[test]
    fn find_regional_overrides() {
        // zz dir should have both ClearSpeak and SimpleSpeak styles
        // zz-aa dir should have ClearSpeak style and unicode.yaml that includes the zz unicode but overrides "+"
        PREF_MANAGER.with(|pref_manager| {
            let mut pref_manager = pref_manager.borrow_mut();
            pref_manager.initialize(abs_rules_dir_path()).unwrap();
            pref_manager.set_user_prefs("SpeechStyle", "ClearSpeak").unwrap();
            pref_manager.set_user_prefs("Language", "zz-aa").unwrap();
            assert_eq!(rel_path(&pref_manager.rules_dir, pref_manager.speech.as_path()), PathBuf::from("Languages/zz/aa/ClearSpeak_Rules.yaml"));

            pref_manager.set_user_prefs("SpeechStyle", "SimpleSpeak").unwrap();
            assert_eq!(rel_path(&pref_manager.rules_dir, pref_manager.speech.as_path()), PathBuf::from("Languages/zz/SimpleSpeak_Rules.yaml"));
        });
    }

    #[test]
    fn find_style_no_sublanguage() {
        PREF_MANAGER.with(|pref_manager| {
            let mut pref_manager = pref_manager.borrow_mut();
            pref_manager.initialize(abs_rules_dir_path()).unwrap();
            pref_manager.set_user_prefs("SpeechStyle", "ClearSpeak").unwrap();
            pref_manager.set_user_prefs("Language", "zz-ab").unwrap();
            assert_eq!(rel_path(&pref_manager.rules_dir, pref_manager.speech.as_path()), PathBuf::from("Languages/zz/ClearSpeak_Rules.yaml"));
        });
    }

    #[test]
    fn found_all_files() {
        PREF_MANAGER.with(|pref_manager| {
            let mut pref_manager = pref_manager.borrow_mut();
            pref_manager.initialize(abs_rules_dir_path()).unwrap();
            pref_manager.set_user_prefs("SpeechStyle", "ClearSpeak").unwrap();
            pref_manager.set_user_prefs("Language", "zz-aa").unwrap();
            pref_manager.set_user_prefs("BrailleCode", "UEB").unwrap();
            assert_eq!(rel_path(&pref_manager.rules_dir, pref_manager.intent.as_path()), PathBuf::from("intent.yaml"));
            assert_eq!(rel_path(&pref_manager.rules_dir, pref_manager.overview.as_path()), PathBuf::from("Languages/zz/overview.yaml"));
            assert_eq!(rel_path(&pref_manager.rules_dir, pref_manager.speech_defs.as_path()), PathBuf::from("Languages/zz/aa/definitions.yaml"));
            assert_eq!(rel_path(&pref_manager.rules_dir, pref_manager.speech.as_path()), PathBuf::from("Languages/zz/aa/ClearSpeak_Rules.yaml"));
            assert_eq!(rel_path(&pref_manager.rules_dir, pref_manager.speech_unicode.as_path()), PathBuf::from("Languages/zz/aa/unicode.yaml"));
            assert_eq!(rel_path(&pref_manager.rules_dir, pref_manager.speech_unicode_full.as_path()), PathBuf::from("Languages/zz/unicode-full.yaml"));
            assert_eq!(rel_path(&pref_manager.rules_dir, pref_manager.braille.as_path()), PathBuf::from("Braille/UEB/UEB_Rules.yaml"));
            assert_eq!(rel_path(&pref_manager.rules_dir, pref_manager.braille_unicode.as_path()), PathBuf::from("Braille/UEB/unicode.yaml"));
            assert_eq!(rel_path(&pref_manager.rules_dir, pref_manager.braille_unicode_full.as_path()), PathBuf::from("Braille/UEB/unicode-full.yaml"));
            assert_eq!(rel_path(&pref_manager.rules_dir, pref_manager.braille_defs.as_path()), PathBuf::from("Braille/UEB/definitions.yaml"));
    
            pref_manager.set_user_prefs("Language", "zz-ab").unwrap();
            assert_eq!(rel_path(&pref_manager.rules_dir, pref_manager.intent.as_path()), PathBuf::from("intent.yaml"));
            assert_eq!(rel_path(&pref_manager.rules_dir, pref_manager.overview.as_path()), PathBuf::from("Languages/zz/overview.yaml"));
            assert_eq!(rel_path(&pref_manager.rules_dir, pref_manager.speech_defs.as_path()), PathBuf::from("Languages/zz/definitions.yaml"));
            assert_eq!(rel_path(&pref_manager.rules_dir, pref_manager.speech.as_path()), PathBuf::from("Languages/zz/ClearSpeak_Rules.yaml"));
            assert_eq!(rel_path(&pref_manager.rules_dir, pref_manager.speech_unicode.as_path()), PathBuf::from("Languages/zz/unicode.yaml"));
            assert_eq!(rel_path(&pref_manager.rules_dir, pref_manager.speech_unicode_full.as_path()), PathBuf::from("Languages/zz/unicode-full.yaml"));
            assert_eq!(rel_path(&pref_manager.rules_dir, pref_manager.braille.as_path()), PathBuf::from("Braille/UEB/UEB_Rules.yaml"));
            assert_eq!(rel_path(&pref_manager.rules_dir, pref_manager.braille_unicode.as_path()), PathBuf::from("Braille/UEB/unicode.yaml"));
            assert_eq!(rel_path(&pref_manager.rules_dir, pref_manager.braille_unicode_full.as_path()), PathBuf::from("Braille/UEB/unicode-full.yaml"));
            assert_eq!(rel_path(&pref_manager.rules_dir, pref_manager.braille_defs.as_path()), PathBuf::from("Braille/UEB/definitions.yaml"));
        })
    }

    #[test]
    fn test_prefs() {
        PREF_MANAGER.with(|pref_manager| {
            // first test with internal settings
            {
                let mut pref_manager = pref_manager.borrow_mut();
                pref_manager.initialize(abs_rules_dir_path()).unwrap();
    
                pref_manager.set_user_prefs("Language", "en").unwrap();
                pref_manager.set_user_prefs("ClearSpeak_AbsoluteValue", "Determinant").unwrap();
                pref_manager.set_user_prefs("ResetNavMode", "true").unwrap();
                pref_manager.set_user_prefs("BrailleCode", "Nemeth").unwrap();
                assert_eq!(pref_manager.pref_to_string("Language").as_str(), "en");
                assert_eq!(pref_manager.pref_to_string("SubjectArea").as_str(), "General");
                assert_eq!(pref_manager.pref_to_string("ClearSpeak_AbsoluteValue").as_str(), "Determinant");
                assert_eq!(pref_manager.pref_to_string("ResetNavMode").as_str(), "true");
                assert_eq!(pref_manager.pref_to_string("BrailleCode").as_str(), "Nemeth");
                assert_eq!(pref_manager.pref_to_string("X_Y_Z").as_str(), NO_PREFERENCE);
            }

            // now test with the interface
            {
                use crate::interface::{set_preference, get_preference};
                set_preference("Language", "zz").unwrap();
                set_preference("ClearSpeak_AbsoluteValue", "Cardinality").unwrap();
                set_preference("Overview", "true").unwrap();
                set_preference("BrailleCode", "UEB").unwrap();
                assert_eq!(&get_preference("Language").unwrap(), "zz");
                assert_eq!(&get_preference("ClearSpeak_AbsoluteValue").unwrap(), "Cardinality");
                assert_eq!(&get_preference("Overview").unwrap(), "true");
                assert_eq!(&get_preference("BrailleCode").unwrap(), "UEB");
                assert!(&get_preference("X_Y_Z").is_err());

            }
        });
    }

    /// With "Language: Auto", the separators come from "LanguageAuto"
    #[test]
    fn separators_follow_language_auto() {
        use crate::interface::{set_preference, get_preference};
        PREF_MANAGER.with(|pref_manager| {
            pref_manager.borrow_mut().initialize(abs_rules_dir_path()).unwrap();
        });
        set_preference("DecimalSeparator", "Auto").unwrap();
        set_preference("Language", "en").unwrap();
        set_preference("Language", "Auto").unwrap();
        // "Auto" alone doesn't say what the separators are, so they are left alone
        assert_eq!(get_preference("DecimalSeparators").unwrap(), ".");

        set_preference("LanguageAuto", "es").unwrap();
        assert_eq!(get_preference("Language").unwrap(), "Auto");
        assert_eq!(get_preference("DecimalSeparators").unwrap(), ",");
        assert_eq!(get_preference("BlockSeparators").unwrap(), ". \u{00A0}\u{202F}");

        set_preference("LanguageAuto", "en").unwrap();
        assert_eq!(get_preference("DecimalSeparators").unwrap(), ".");
        assert_eq!(get_preference("BlockSeparators").unwrap(), ", \u{00A0}\u{202F}");

        set_preference("LanguageAuto", "fr").unwrap();
        assert_eq!(get_preference("DecimalSeparators").unwrap(), ",");

        // country override
        set_preference("LanguageAuto", "es-mx").unwrap();
        assert_eq!(get_preference("DecimalSeparators").unwrap(), ".");

        // changing DecimalSeparator back to Auto uses LanguageAuto too
        set_preference("LanguageAuto", "sv").unwrap();
        set_preference("DecimalSeparator", ".").unwrap();
        assert_eq!(get_preference("DecimalSeparators").unwrap(), ".");
        set_preference("DecimalSeparator", "Auto").unwrap();
        assert_eq!(get_preference("DecimalSeparators").unwrap(), ",");

        // an explicit DecimalSeparator is not changed by LanguageAuto
        set_preference("DecimalSeparator", ".").unwrap();
        set_preference("LanguageAuto", "de").unwrap();
        assert_eq!(get_preference("DecimalSeparators").unwrap(), ".");
        set_preference("DecimalSeparator", "Auto").unwrap();
    }

    #[test]
    fn test_language_change() {
        // set_preference borrows the pref manager, so the previous borrow's lifetime needs to be ended before using it
        PREF_MANAGER.with(|pref_manager| {
            let mut pref_manager = pref_manager.borrow_mut();
            pref_manager.initialize(abs_rules_dir_path()).unwrap();
        });
        crate::interface::set_preference("Language", "en").unwrap();
        crate::interface::set_preference("SpeechStyle", "ClearSpeak").unwrap();
        PREF_MANAGER.with(|pref_manager| {
            let pref_manager = pref_manager.borrow_mut();
            assert_eq!(rel_path(&pref_manager.rules_dir, pref_manager.get_rule_file(&RulesFor::Speech)), PathBuf::from("Languages/en/ClearSpeak_Rules.yaml"));
        });

        crate::interface::set_preference("Language", "zz").unwrap();
        PREF_MANAGER.with(|pref_manager| {
            let pref_manager = pref_manager.borrow_mut();
            assert_eq!(rel_path(&pref_manager.rules_dir, pref_manager.get_rule_file(&RulesFor::Speech)), PathBuf::from("Languages/zz/ClearSpeak_Rules.yaml"));
        });
    }
    
    #[test]
    fn test_speech_style_change() {
        use crate::speech::SPEECH_RULES;

        PREF_MANAGER.with(|pref_manager| {
            let mut pref_manager = pref_manager.borrow_mut();
            pref_manager.initialize(abs_rules_dir_path()).unwrap();
            pref_manager.set_user_prefs("Language", "en").unwrap();
            pref_manager.set_user_prefs("SpeechStyle", "ClearSpeak").unwrap();
            assert_eq!(rel_path(&pref_manager.rules_dir, pref_manager.get_rule_file(&RulesFor::Speech)), PathBuf::from("Languages/en/ClearSpeak_Rules.yaml"));
        });
        SPEECH_RULES.with(|rules| rules.borrow_mut().read_files().unwrap());
        assert!(!speech_rule_files_cache_is_empty());

        PREF_MANAGER.with(|pref_manager| {
            pref_manager.borrow_mut().set_user_prefs("SpeechStyle", "SimpleSpeak").unwrap();
            assert_eq!(rel_path(&pref_manager.borrow().rules_dir, pref_manager.borrow().get_rule_file(&RulesFor::Speech)), PathBuf::from("Languages/en/SimpleSpeak_Rules.yaml"));
        });
        assert!(speech_rule_files_cache_is_empty());
    }

    #[test]
    fn test_language_change_invalidates_definitions_caches() {
        use crate::speech::SPEECH_RULES;

        PREF_MANAGER.with(|pref_manager| {
            pref_manager.borrow_mut().initialize(abs_rules_dir_path()).unwrap();
            pref_manager.borrow_mut().set_user_prefs("Language", "nb").unwrap();
        });
        SPEECH_RULES.with(|rules| rules.borrow_mut().read_files().unwrap());
        let nb_defs_path = speech_definitions_files_cache_path();
        assert!(!speech_definitions_files_cache_is_empty());
        assert!(nb_defs_path.to_string_lossy().contains("nb"));

        PREF_MANAGER.with(|pref_manager| {
            pref_manager.borrow_mut().set_user_prefs("Language", "en").unwrap();
        });
        assert!(speech_definitions_files_cache_is_empty());

        SPEECH_RULES.with(|rules| rules.borrow_mut().read_files().unwrap());
        let en_defs_path = speech_definitions_files_cache_path();
        assert!(!speech_definitions_files_cache_is_empty());
        assert!(en_defs_path.to_string_lossy().contains("en"));
        assert_ne!(nb_defs_path, en_defs_path);
    }

    #[test]
    fn test_language_change_to_same_files_keeps_caches() {
        use crate::speech::SPEECH_RULES;

        PREF_MANAGER.with(|pref_manager| {
            let mut pref_manager = pref_manager.borrow_mut();
            pref_manager.initialize(abs_rules_dir_path()).unwrap();
            pref_manager.set_user_prefs("SpeechStyle", "ClearSpeak").unwrap();
            pref_manager.set_user_prefs("Language", "zz").unwrap();
        });
        SPEECH_RULES.with(|rules| rules.borrow_mut().read_files().unwrap());
        assert!(!speech_rule_files_cache_is_empty());
        assert!(!speech_definitions_files_cache_is_empty());

        // there is no zz/ab dir, so zz-ab uses the zz files: nothing needs to be read again
        PREF_MANAGER.with(|pref_manager| {
            let mut pref_manager = pref_manager.borrow_mut();
            pref_manager.set_user_prefs("Language", "zz-ab").unwrap();
            assert_eq!(&pref_manager.pref_to_string("Language"), "zz-ab");
        });
        assert!(!speech_rule_files_cache_is_empty());
        assert!(!speech_definitions_files_cache_is_empty());

        // zz/aa has its own ClearSpeak_Rules.yaml and definitions.yaml, so zz-aa must read them
        PREF_MANAGER.with(|pref_manager| {
            pref_manager.borrow_mut().set_user_prefs("Language", "zz-aa").unwrap();
        });
        assert!(speech_rule_files_cache_is_empty());
        assert!(speech_definitions_files_cache_is_empty());
    }

    #[test]
    fn test_some_changes() {
        PREF_MANAGER.with(|pref_manager| {
            let mut pref_manager = pref_manager.borrow_mut();
            pref_manager.initialize(abs_rules_dir_path()).unwrap();
            pref_manager.set_user_prefs("Verbosity", "Terse").unwrap();

            assert_eq!(&pref_manager.pref_to_string("Verbosity"), "Terse");

            pref_manager.set_user_prefs("BrailleCode", "UEB").unwrap();
            assert_eq!(rel_path(&pref_manager.rules_dir, pref_manager.get_rule_file(&RulesFor::Braille)), PathBuf::from("Braille/UEB/UEB_Rules.yaml"));

            // make sure they show up when building context for speech generation
            let merged_prefs = pref_manager.merge_prefs();
            assert_eq!(merged_prefs.get("Verbosity").unwrap().as_str().unwrap(), "Terse");
        });

        crate::interface::set_preference("NavVerbosity", "Terse").unwrap();
        PREF_MANAGER.with(|pref_manager| {
            let pref_manager = pref_manager.borrow_mut();
            let merged_prefs = pref_manager.merge_prefs();
            assert_eq!(merged_prefs.get("NavVerbosity").unwrap().as_str().unwrap(), "Terse");
        });
    }

    #[test]
    fn test_illegal_pref_values() {
        PREF_MANAGER.with(|pref_manager| {
            let mut pref_manager = pref_manager.borrow_mut();
            pref_manager.initialize(abs_rules_dir_path()).unwrap();
            assert!(pref_manager.set_string_pref("Language", "../../../my/path").is_err());
            assert!(pref_manager.set_string_pref("BrailleCode", "C:\\my\\path").is_err());
            assert!(pref_manager.set_string_pref("SpeechStyle", "/my/path").is_err());
        });
    }

    /// The name of the braille code must be the one that is used in the code, not only one that finds the rules.
    /// With "nemeth", the braille wasn't cleaned up on Windows and highlighting crashed; "-" and "-Windows" looked in the root directory.
    #[test]
    fn braille_code_is_spelled_as_in_the_code() {
        PREF_MANAGER.with(|pref_manager| {
            let mut pref_manager = pref_manager.borrow_mut();
            pref_manager.initialize(abs_rules_dir_path()).unwrap();
            for (value, code) in [("nemeth", "Nemeth"), ("ueb", "UEB"), ("Nemeth-x", "Nemeth"), ("asciimath", "ASCIIMath"),
                                  ("Unknown", "UEB"), ("CMU", "CMU"), ("-", "UEB"), ("-Windows", "UEB"), ("", "UEB")] {
                pref_manager.set_string_pref("BrailleCode", value).unwrap();
                assert_eq!(pref_manager.pref_to_string("BrailleCode"), code, "BrailleCode={value}");
                assert_eq!(rel_path(&pref_manager.rules_dir, &pref_manager.braille), PathBuf::from(format!("Braille/{code}/{code}_Rules.yaml")));
            }
        });
        // "true" isn't stored as a boolean, which would leave the old files in use
        crate::interface::set_preference("BrailleCode", "true").unwrap();
        assert_eq!(crate::interface::get_preference("BrailleCode").unwrap(), "UEB");
    }

    /// Adding a directory with rules is enough to try a new braille code: it doesn't have to be in the Rust code.
    /// Without a cleanup in Rust, the Nemeth rules leave letters such as "N" in the braille, so this also checks that highlighting doesn't crash.
    #[test]
    fn new_braille_code_needs_only_rules() {
        use std::fs;
        use crate::interface;

        let temp_dir = TempRulesDir::new();     // also restores the state when the test exits
        let braille_dir = temp_dir.path().join("Braille");
        // if the rules are zipped, other tests might have been unzipping the files while they were copied
        PreferenceManager::unzip_files(&braille_dir, "Nemeth", None).unwrap();
        fs::create_dir(braille_dir.join("MyCode")).unwrap();
        for file in ["definitions.yaml", "unicode.yaml", "unicode-full.yaml"] {
            fs::copy(braille_dir.join("Nemeth").join(file), braille_dir.join("MyCode").join(file)).unwrap();
        }
        fs::copy(braille_dir.join("Nemeth/Nemeth_Rules.yaml"), braille_dir.join("MyCode/MyCode_Rules.yaml")).unwrap();

        interface::set_rules_dir(temp_dir.path().to_str().unwrap()).unwrap();
        interface::set_preference("BrailleCode", "MyCode").unwrap();
        assert_eq!(interface::get_preference("BrailleCode").unwrap(), "MyCode");
        PREF_MANAGER.with(|pref_manager| {
            let pref_manager = pref_manager.borrow();
            assert_eq!(rel_path(&pref_manager.rules_dir, &pref_manager.braille), PathBuf::from("Braille/MyCode/MyCode_Rules.yaml"));
        });
        interface::set_mathml("<math><mn>5</mn><mo>+</mo><mfrac id='half'><mi>x</mi><mn>2</mn></mfrac></math>").unwrap();
        assert_eq!(interface::get_braille("").unwrap(), "N⠢⠬⠹L⠭⠌N⠆⠼");
        interface::get_braille("half").unwrap();
    }

    /// Setting `TTS` to its existing value should not copy it from API preferences into user preferences.
    #[test]
    fn unchanged_api_string_pref_is_noop() {
        let mut pref_manager = PreferenceManager {
            api_prefs: Preferences::api_defaults(),
            ..PreferenceManager::default()
        };

        pref_manager.set_string_pref("TTS", "none").unwrap();

        assert!(!pref_manager.user_prefs.prefs.contains_key("TTS"));
    }

    /// #262: MathCAT must notice when a rule file on disk changes and reload it.
    /// This copies the rule files it needs (`en`, `zz`, and `Nemeth`) into a uniquely-named
    /// temp dir, so the test can freely modify files and run in parallel without touching the
    /// real Rules dir or the user's prefs file. All global state is restored on the way out.
    #[test]
    fn test_up_to_date() {
        use std::fs;
        use std::thread::sleep;
        use std::time::Duration;
        use crate::interface;

        let temp_dir = TempRulesDir::new();     // also restores the state when the test exits
        let temp_rules_dir = temp_dir.path();
        // Override only what this test needs (rest of prefs.yaml keeps defaults like DecimalSeparator).
        let prefs_path = temp_rules_dir.join("prefs.yaml");
        let prefs_text = fs::read_to_string(&prefs_path).unwrap()
            .replace("Language: Auto", "Language: zz");
        assert!(prefs_text.contains("Language: zz"), "failed to set Language: zz in copied prefs.yaml");
        fs::write(&prefs_path, prefs_text).unwrap();

        interface::set_rules_dir(temp_rules_dir.to_str().unwrap()).unwrap();

        // Pin in memory so a user prefs.yaml in the config dir cannot override Language/SpeechStyle
        // (and so SpeechStyle stays ClearSpeak until we change it for the reload check).
        PREF_MANAGER.with(|pref_manager| {
            let mut pref_manager = pref_manager.borrow_mut();
            pref_manager.set_string_pref("Language", "zz").unwrap();
            pref_manager.set_string_pref("SpeechStyle", "ClearSpeak").unwrap();
            pref_manager.set_string_pref("BrailleCode", "Nemeth").unwrap();
            assert_eq!(rel_path(&pref_manager.rules_dir, pref_manager.speech.as_path()), PathBuf::from("Languages/zz/ClearSpeak_Rules.yaml"));
            assert_ne!(&pref_manager.pref_to_string("DecimalSeparator"), NO_PREFERENCE,
                       "DecimalSeparator missing — system prefs.yaml incomplete");
        });
        // "All" makes MathCAT check rule-file timestamps (not just prefs), so content edits are noticed.
        interface::set_preference("CheckRuleFiles", "All").unwrap();

        // ---- speech rule file: change its content and confirm the new speech is used ----
        interface::set_mathml("<math><mrow intent='positive($n)'><mo>+</mo><mn arg='n'>10</mn></mrow></math>").unwrap();
        assert_eq!(interface::get_spoken_text().unwrap(), "ClearSpeak positive from zz 10");

        let speech_rule_file = temp_rules_dir.join("Languages/zz/ClearSpeak_Rules.yaml");
        let speech_contents = fs::read_to_string(&speech_rule_file).unwrap();
        fs::write(&speech_rule_file, speech_contents.replace("ClearSpeak positive from zz", "changed positive from zz")).unwrap();
        sleep(Duration::from_millis(5));  // make sure the modification time changes enough to be recognized
        assert_eq!(interface::get_spoken_text().unwrap(), "changed positive from zz 10",
                   "modified speech rule file was not reloaded");

        // ---- changing SpeechStyle must not change the language (still "zz") ----
        interface::set_preference("SpeechStyle", "SimpleSpeak").unwrap();
        PREF_MANAGER.with(|pref_manager| {
            let pref_manager = pref_manager.borrow();
            assert_eq!(&pref_manager.pref_to_string("Language"), "zz", "changing SpeechStyle changed the language");
            assert_eq!(rel_path(&pref_manager.rules_dir, pref_manager.speech.as_path()), PathBuf::from("Languages/zz/SimpleSpeak_Rules.yaml"));
        });
        // the (unmodified) zz SimpleSpeak rules produce their own distinctive text
        assert_eq!(interface::get_spoken_text().unwrap(), "SimpleSpeak positive from zz 10");

        // ---- braille (Nemeth) unicode file: change a char and confirm the new braille is used ----
        let braille_before = interface::get_braille("").unwrap();
        let unicode_file = temp_rules_dir.join("Braille/Nemeth/unicode.yaml");
        let unicode_contents = fs::read_to_string(&unicode_file).unwrap();
        // Remap digit '1' to the distinctive full braille cell '⠿'.
        // Source Rules use block style (`"1": [t: "N⠂"]`); Rules-minimized.zip uses flow (`{"1": [{t: N⠂}]}`).
        let changed_unicode = unicode_contents
            .replace("\"1\": [t: \"N⠂\"]", "\"1\": [t: \"N⠿\"]")
            .replace("{\"1\": [{t: N⠂}]}", "{\"1\": [{t: N⠿}]}");
        assert_ne!(changed_unicode, unicode_contents, "expected to find the Nemeth mapping for '1'");
        fs::write(&unicode_file, changed_unicode).unwrap();
        sleep(Duration::from_millis(5));
        let braille_after = interface::get_braille("").unwrap();
        assert_ne!(braille_after, braille_before, "modified Nemeth unicode file was not reloaded");
        assert!(braille_after.contains('⠿'), "new Nemeth mapping for '1' not reflected in braille: {braille_after}");
    }

}}
}
