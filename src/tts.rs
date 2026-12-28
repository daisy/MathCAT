//! #Speech Engine Information
//!
//! ## Pitch (default 140hz)
//! ### SAPI4: Relative pitch
//! * Number is relative to the default/current pitch.
//! * 50 is 1/2 of the default/current pitch, 200 is 2 times the default/current pitch.
//!
//!  Note: no range is specified by the spec
//! ### SAPI5: Relative pitch
//! From https://documentation.help/SAPI-5/sapi.xsd
//! * A value of +10 sets a voice to speak at four-thirds (or 4/3) of its default pitch.
//! * Each increment between –10 and +10 is logarithmically distributed such that
//!   incrementing/decrementing by 1 is multiplying/dividing the pitch by the 24th root of 2 (about 1.03).
//! * Values more extreme than –10 and 10 will be passed to an engine but SAPI 5compliant engines may not support
//!   such extremes and instead may clip the pitch to the maximum or minimum pitch it supports.
//! * Values of –24 and +24 must lower and raise pitch by 1 octave respectively.
//!   All incrementing/decrementing by 1 must multiply/divide the pitch by the 24th root of 2.
//! 
//! Note: an octave is a doubling of frequency, so pitch change of 100% should turn into +/- 24
//! ### SSML: Relative pitch
//! * pitch in hertz (default/current man's voice is about 100hz, woman's 180hz)
//!
//! Note: other legal values for SSML are not supported, and all numbers are interpreted as relative changes
//! ### Eloquence: Absolute pitch (relative pitch not supported by Eloquence)
//! * Range is 0 - 100.  Guess is that 0 ~= 42hz, 100 ~= 422hz based on supported \"sapi\" values
//! ## Rate (default 180 words/min)
//! ### SAPI4: Absolute rate
//! * Number is relative to the default/current rate
//! * 50 is 1/2 of the default/current rate, 200 is 2 times the default/current rate
//!
//! Note: no range is specified by the spec
//! ### SAPI5: Relative rate
//! * Number is in range -10 to 10
//! * -10 is 1/3 of the default/current speed; 10 3 times the default/current speech
//! * changes are logarithmic -- a change of +/-1 corresponds to multiplying/dividing by 10th root of 3 (10*log_3(change))
//! ### SSML: Relative rate %
//! * 100% is no change, 50% is half the current rate, 200% is doubling the rate
//!
//!  Note:  other legal values for SSML are not supported, and all numbers are interpreted as relative changes
//! ### Eloquence: Absolute rate (relative rate not supported by Eloquence)
//! * Range is 0 - 250, which manual seems to indicate corresponds to 70 - 1297 words/min.
//! * * Window-Eyes only seems to give values in range 1 - 150.
//! * On the low end, 1 ~= 72words/min
//! * On the high end, I can't tell, but 80 seems to be a bit over twice normal (~400 words/min?)
//!   250 ~= 1297 words/min based on supported "sapi" values
//!
//! Note: this means words/min = 4.18 * Eloquence rate + 66
//! So the relative pause rate is 180/computed value
//!
//!
//! ## Volume (default 100 \[full])
//! ### SAPI4: Relative volume
//! * Number is relative to the default/current rate
//! * Range is 0 - 065535
//! ### SAPI5: Relative volume
//! * Number is in range 0 to 100
//! ### SSML: Relative volume
//! * Number is in range 0 to 100
//!
//! Note:  other legal values for SSML are not supported, and all numbers are interpreted as relative changes
//! ### Eloquence: Absolute volume (relative volume not supported by Eloquence)
//! * Range is 0 - 100
//!
//! ## Pause
//! * All systems -- pauses are given in milliseconds
//!
//! Note: Pauses on output are scaled based on the ratio of the current rate to the default rate (180 wpm)
#![allow(clippy::needless_return)]

use crate::{errors::*, prefs::PreferenceManager, speech::ReplacementArray};
use sxd_document_no_unsafe::dom::Element;
use yaml_rust::Yaml;

use std::fmt;
use crate::speech::{RulesFor, SpeechRulesWithContext, MyXPath, TreeOrString};
use std::string::ToString;
use std::str::FromStr;
use strum::{Display, EnumString};
use log::warn;
use lazy_regex::{lazy_regex, Lazy};
use regex::Regex;
use sxd_xpath_no_unsafe::Value;
use html_escape::encode_safe;

const MIN_PAUSE:f64 = 50.0;         // ms -- avoids clutter of putting out pauses that probably can't be heard
const PAUSE_SHORT:f64 = 200.0;  // ms
const PAUSE_MEDIUM:f64 = 400.0; // ms
const PAUSE_LONG:f64 = 800.0;   // ms
const PAUSE_XLONG:f64 = 1600.0;   // ms
const PAUSE_AUTO:f64 = 987654321.5;   // ms -- hopefully unique
pub const PAUSE_AUTO_STR: &str = "\u{F8FA}\u{F8FA}";
const RATE_FROM_CONTEXT:f64 = 987654321.5;   // hopefully unique

const MAX_TRANSLATE_RECURSION: usize = 5;   // probably never more than three -- prevents infinite loop/stack overflows bugs

/// TTSCommand are the supported TTS commands
/// When parsing the YAML rule files, they are converted to these enums
#[derive(Debug, Clone, PartialEq, Eq, Display, EnumString)]
#[strum(serialize_all = "snake_case")]  // allows lower case
pub enum TTSCommand {
    Pause,
    Rate,
    Volume,
    Pitch,
    Audio,
    Gender,
    Voice,
    Spell,
    Bookmark,
    Pronounce,
}

#[derive(Debug, Clone)]
pub struct Pronounce {
    text: String,       // plain text
    ipa: String,        // how to pronounce it (empty if the plain text is good enough)
}


impl Pronounce {
    /// The pronunciation for `name` in the `Pronunciations` map of definitions.yaml, if there is one. For example:
    /// `- Pronunciations: { "OrdinalSuffix": {text: "-th", ipa: "θ"} }`
    fn from_definitions(name: &str) -> Result<Option<Pronounce>> {
        use crate::definitions::{PRONUNCIATIONS, SPEECH_DEFINITIONS};
        return SPEECH_DEFINITIONS.with(|definitions| {
            let definitions = definitions.borrow();
            let Some(values) = definitions.get_hashmap(&format!("{PRONUNCIATIONS}:{name}")) else {
                return Ok(None);
            };
            let values = values.iter().map(|(key, value)| (key.as_str(), value.as_str()));
            return Ok( Some( Pronounce::from_key_values(values)
                        .with_context(|| format!("in '{name}' in 'Pronunciations' in definitions.yaml"))? ) );
        });
    }

    fn build(values: &Yaml) -> Result<Pronounce> {
        use crate::speech::{as_str_checked, yaml_to_type};
        use crate::pretty_print::yaml_to_string;

        let mut key_values = Vec::with_capacity(4);
        // values should be an array with potential values for Pronounce
        let values = values.as_vec().ok_or_else(||
                                        anyhow!("'pronounce' value '{}' is not an array", yaml_to_type(values)))?;
        for key_value in values {
            let key_value_hash = key_value.as_hash().ok_or_else(||
                                        anyhow!("pronounce value '{}' is not key/value pair", yaml_to_string(key_value, 0)))?;
            if key_value_hash.len() != 1 {
                bail!("pronounce value {:?} is not a single key/value pair", key_value_hash);
            }
        
            for (key, value) in key_value_hash {
                key_values.push( (as_str_checked(key)?, as_str_checked(value)?) );
            }
        }
        return Pronounce::from_key_values(key_values.into_iter());
    }

    fn from_key_values<'a>(key_values: impl Iterator<Item = (&'a str, &'a str)>) -> Result<Pronounce> {
        let mut text = "";
        let mut ipa = "";
        for (key, value) in key_values {
            match key {
                "text" => text = value,
                "ipa" => ipa = value,
                "sapi5" | "eloquence" => (),        // older rules might have them; the IPA is used instead
                _ => bail!("unknown pronounce type: {} with value {}", key, value),
            }
        }
        if text.is_empty() {
            bail!("'text' key/value is required for 'pronounce' -- it can not be an empty string.")
        }
        return Ok( Pronounce{
            text: text.to_string(),
            ipa: ipa.to_string(),
        } );
    }

    /// The IPA as SAPI5 phonemes, if they are known.
    /// The phonemes depend on the language, and a SAPI5 voice refuses to speak anything if one of them isn't in its language.
    /// Only the ones for English are known here, so in other languages, the plain text has to be used.
    fn sapi5_phonemes(&self, language: &str) -> Option<String> {
        // A US voice and a British voice use different phoneme sets, and MathCAT doesn't know which one will be used.
        // Therefore, this has only the phonemes that are the same in both (e.g., not "y", which is the vowel in the French "tu" in the
        // set for British voices). If something else is needed, the plain text is used.
        const PHONEMES: &[(&str, &str)] = &[
            ("tʃ", "ch"), ("dʒ", "jh"),         // must be before "t" and "d"
            ("ɑ", "aa"), ("æ", "ae"), ("ʌ", "ah"), ("ɔ", "ao"), ("ə", "ax"), ("ɛ", "eh"), ("ɪ", "ih"), ("ʊ", "uh"),
            ("b", "b"), ("d", "d"), ("ð", "dh"), ("f", "f"), ("ɡ", "g"), ("g", "g"), ("h", "h"), ("k", "k"), ("l", "l"), ("m", "m"),
            ("n", "n"), ("ŋ", "ng"), ("p", "p"), ("s", "s"), ("ʃ", "sh"), ("t", "t"), ("θ", "th"), ("v", "v"), ("w", "w"),
            ("z", "z"), ("ʒ", "zh"),
            ("ˈ", ""), ("ˌ", ""), ("ː", ""), (".", ""), (" ", ""),       // stress, length, and syllables aren't needed
        ];

        if language != "en" && !language.starts_with("en-") {
            return None;
        }
        let mut phonemes = Vec::new();
        let mut rest = self.ipa.as_str();
        while !rest.is_empty() {
            let (ipa, phoneme) = PHONEMES.iter().find(|(ipa, _)| rest.starts_with(ipa))?;
            if !phoneme.is_empty() {
                phonemes.push(*phoneme);
            }
            rest = &rest[ipa.len()..];
        }
        return if phonemes.is_empty() {None} else {Some(phonemes.join(" "))};
    }
}

/// TTSCommands are either numbers (f64 because of YAML) or strings
#[derive(Debug, Clone)]
pub enum TTSCommandValue {
    Number(f64),
    String(String),
    XPath(MyXPath),
    Pronounce(Box<Pronounce>),
    PronounceName(String),      // a key in 'Pronunciations' in definitions.yaml
}

impl TTSCommandValue {
    fn get_num(&self) -> Result<f64> {
        match self {
            TTSCommandValue::Number(n) => Ok(*n),
            _ => bail!("Internal error: TTSCommandValue is not a number"),
        }
    }

    fn get_string(&self) -> Result<&String> {
        match self {
            TTSCommandValue::String(s) => Ok(s),
            _ => bail!("Internal error: TTSCommandValue is not a string"),
        }
    }

    fn get_pronounce(&self) -> Result<&Pronounce> {
        match self {
            TTSCommandValue::Pronounce(p) => Ok(p),
            _ => bail!("Internal error: TTSCommandValue is not a 'pronounce' command"),
        }
    }
}

/// A TTS rule consists of the command, the value, and its replacement
#[derive(Debug, Clone)]
pub struct TTSCommandRule {
    command: TTSCommand,
    value: TTSCommandValue,
    replacements: ReplacementArray
}

impl fmt::Display for TTSCommandRule {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let value = match &self.value {
            TTSCommandValue::String(s) => s.to_string(),
            TTSCommandValue::Number(f) => f.to_string(),
            TTSCommandValue::XPath(p) => p.to_string(),
            TTSCommandValue::Pronounce(p) => format!("{p:?}"),
            TTSCommandValue::PronounceName(name) => name.to_string(),
        };
        if self.command == TTSCommand::Pause {
            return write!(f, "pause: {value}");
        } else {
            return write!(f, "{}: {}{}", self.command, value, self.replacements);
        };
    }
}


/// Supported TTS engines
/// These types should do something for all the TTSCommands
#[allow(clippy::upper_case_acronyms)]
#[allow(dead_code)]
#[derive(Debug, Clone, PartialEq, Eq, Display, EnumString)]
#[strum(ascii_case_insensitive)]
pub enum TTS {
    None,
    SSML,
    SAPI5,
//    Eloquence,
//    Mac,
}

/// Escape literal text so user MathML (e.g. `mtext`) cannot inject SSML/SAPI markup.
/// Applies only when generating speech (not braille) with SSML or SAPI5 output.
/// Returns `s` unchanged when no escaping is needed (no allocation).
pub fn escape_string_for_safety(s: String, rules_for: RulesFor, tts: &TTS) -> String {
    if rules_for == RulesFor::Braille ||
       (*tts != TTS::SSML && *tts != TTS::SAPI5) ||
       !s.contains(['&', '<', '>', '"']) {   // no XML text escape needed
        return s;
    }
    log::debug!("Escaping string for safety: {}", s);
    return encode_safe(&s).into_owned();
}

impl TTS {
    /// Given the tts command ("pause", "rate", etc) and its value, build the TTS data structure for it.
    ///
    /// `tts_command`: one of "pause", "rate", etc
    ///
    /// `value`: keyword 'value' or dict with 'value' and 'replace' (optional) keys
    pub fn build(tts_command: &str, values: &Yaml) -> Result<Box<TTSCommandRule>> {
        use crate::pretty_print::yaml_to_string;
        let hashmap = values.as_hash();
        let tts_value;
        let replacements;
        if hashmap.is_some() {
            tts_value = &values["value"];
            if tts_value.is_badvalue() {
                bail!("{} TTS command is missing a 'value' sub-key. Found\n{}", tts_command, yaml_to_string(values, 1));
            };
            replacements = ReplacementArray::build(&values["replace"])?;
        } else {
            tts_value = values;
            replacements = ReplacementArray::build_empty();
        }
        let tts_str_value = yaml_to_string(tts_value, 0);
        let tts_str_value = tts_str_value.trim();
        let tts_enum = match TTSCommand::from_str(tts_command) {
            Ok(t) => t,
            Err(_) => bail!("Internal error in build_tts: unexpected rule ({:?}) encountered", tts_command),
        };
    
        let tts_command_value = match tts_enum {
            TTSCommand::Pause | TTSCommand::Rate | TTSCommand::Volume | TTSCommand::Pitch => {
                // these strings are almost always what the value will be, so we try them first
                let val = match tts_str_value {
                    "auto" => Ok( PAUSE_AUTO ),
                    "short" => Ok( PAUSE_SHORT ),
                    "medium" => Ok( PAUSE_MEDIUM ),
                    "long" => Ok( PAUSE_LONG ),
                    "xlong" => Ok( PAUSE_XLONG ),
                    "$MathRate" => Ok( RATE_FROM_CONTEXT ), // special case hack -- value determined in replace
                    _ => tts_str_value.parse::<f64>()
                };

                match val {
                    Ok(num) => TTSCommandValue::Number(num),
                    Err(_) => {
                        // let's try as an xpath (e.g., could be '$CapitalLetters_Pitch')
                        TTSCommandValue::XPath(
                            MyXPath::build(tts_value).with_context(|| format!("while trying to evaluate value of '{tts_enum}:'"))?
                        )
                    }
                }
            },
            TTSCommand::Bookmark | TTSCommand::Spell => {
                TTSCommandValue::XPath(
                    MyXPath::build(values).with_context(|| format!("while trying to evaluate value of '{tts_enum}:'"))?
                )
            },
            TTSCommand::Pronounce => {
                match values.as_str() {
                    Some(name) => TTSCommandValue::PronounceName(name.to_string()),
                    None => TTSCommandValue::Pronounce( Box::new( Pronounce::build(values)? ) ),
                }
            },
            _ => {
                TTSCommandValue::String(tts_str_value.to_string())
            },
        };
        return Ok(Box::new(TTSCommandRule {
            command: tts_enum,
            value: tts_command_value,
            replacements,
        }));
    }
    
    /// The rule called to execute the TTSCommand `command`
    /// `prefs` are used for scaling the speech rate
    /// some rules have MathML nested inside, so we need to do replacements on them (hence `rules` and `mathml` are needed)
    ///
    /// A string is returned for the speech engine.
    ///
    /// `auto` pausing is handled at a later phase and a special char is used for it
    pub fn replace<'c, 's:'c, 'm:'c, 'r, T:TreeOrString<'c, 'm, T>>(&self, command: &TTSCommandRule, prefs: &PreferenceManager, rules_with_context: &'r mut SpeechRulesWithContext<'c, 's, 'm>, mathml: Element<'c>) -> Result<T> {
        return T::replace_tts(self, command, prefs, rules_with_context, mathml);
    }

    pub fn replace_string<'c, 's:'c, 'm, 'r>(&self, command: &TTSCommandRule, prefs: &PreferenceManager, rules_with_context: &'r mut SpeechRulesWithContext<'c, 's, 'm>, mathml: Element<'c>) -> Result<String> {
        // The general idea is we handle the begin tag, the contents, and then the end tag
        // For the begin/end tag, we dispatch off to specialized code for each TTS engine

        // 'bookmark' is special in that we need to eval the xpath
        // rather than pass a bunch of extra info into the generic handling routines, we just deal with them here
        if command.command == TTSCommand::Bookmark {
            // if we aren't suppose to generate bookmarks, short circuit and just return
            if prefs.pref_to_string("Bookmark") != "true"{
                return Ok("".to_string());
            }
            return Ok( match self {
                TTS::None  => "".to_string(),
                TTS::SSML => compute_bookmark_element(&command.value, "mark name", rules_with_context, mathml)?,
                TTS::SAPI5 => compute_bookmark_element(&command.value, "bookmark mark", rules_with_context, mathml)?,
            } );
        }

        let mut command = command.clone();
        if command.command == TTSCommand::Spell {
            // spell is also special because we need to eval the xpath to get the string to spell (typically the text content of an mi)
            match command.value {
                TTSCommandValue::XPath(xpath) => {
                    let value = xpath.evaluate(rules_with_context.get_context(), mathml)
                        .with_context(|| format!("in 'spell': can't evaluate xpath \"{}\"", xpath) )?;
                    let value_string = match value {
                        Value::String(s) => s,
                        Value::Nodeset(nodes) if nodes.size() == 1 => {
                            let node = nodes.iter().next().unwrap();
                            if let Some(text) = node.text() {
                                text.text().to_string()
                            } else if let Some(el) = node.element() {
                                if crate::xpath_functions::is_leaf(el) {
                                    crate::canonicalize::as_text(el).to_string()
                                } else {
                                    bail!("in 'spell': value returned from xpath '{}' does not evaluate to a string",  xpath);
                                }
                            } else {
                                bail!("in 'spell': value returned from xpath '{}' does not evaluate to a string, it is {} nodes",
                                        xpath, nodes.size());
                            }
                        },
                        _ => bail!("in 'spell': value returned from xpath '{}' does not evaluate to a string",  xpath),
                    };
                    // Chemistry wants to spell elements like "Na". But we also have the issue of capitalization (SpeechOverrides_CapitalLetters)
                    //   so the "N" need to use that. The logic for that is already in unicode.yaml. We could replicate that here.
                    // Rather than duplicate the logic (we would need to handle 'a', and who knows what in other languages),
                    //   we split the token into each letter and call the replacement on each letter.
                    // That in turns calls spell again. We end up in an infinite loop. To prevent this we set a flag that says don't recurse.
                    // The only structure to put that in is SpeechRulesWithContext. A bit of a hack to put it there, but better than a static var.
                    // Also, to avoid repeating the code for "cap" over and over, "spell" with "translate" is used. So keep going until no "translate"
                    let xpath_str = xpath.to_string();
                    if rules_with_context.inside_spell && !xpath_str.contains("translate") {
                        command.value = TTSCommandValue::String(value_string);
                        rules_with_context.translate_count  = 0;
                    } else if rules_with_context.translate_count > MAX_TRANSLATE_RECURSION {
                        bail!("Rule error: potential infinite recursion found in translate: {}", xpath_str);
                    } else {
                        // let the call to replace call spell on the individual chars -- that lets an "cap" be outside "spell"
                        rules_with_context.translate_count += 1;
                        let str_with_spaces = value_string.chars()
                                .map(|ch| {
                                    rules_with_context.inside_spell = true;
                                    let spelled_char = rules_with_context.replace_chars(ch.to_string().as_str(), mathml);
                                    rules_with_context.inside_spell = false;
                                    spelled_char
                                })
                                .collect::<Result<Vec<String>>>()?
                                .join(" ");
                        return Ok(str_with_spaces);
                    }             
                },
                _ => bail!("Implementation error: found non-xpath value for spell"),
            }
        } else if command.command == TTSCommand::Rate && self != &TTS::None &&
                  let TTSCommandValue::Number(number_value) = command.value &&
                  number_value == RATE_FROM_CONTEXT {
                    // handle hack for $Rate -- need to look up in context
                    let rate_from_context = crate::navigate::context_get_variable(rules_with_context.get_context(), "MathRate", mathml)?.parse::<usize>().unwrap_or(100);
                    command.value = TTSCommandValue::Number(rate_from_context as f64);
                }

        if let TTSCommandValue::PronounceName(name) = &command.value {
            // looked up now (not when the rules are read) because the definitions might be read after the rules
            let Some(pronounce) = Pronounce::from_definitions(name)? else {
                // like a missing phrase, this is likely an incomplete translation, so it isn't an error
                warn!("No pronunciation '{name}' in 'Pronunciations' in definitions.yaml");
                return Ok("".to_string());
            };
            command.value = TTSCommandValue::Pronounce( Box::new(pronounce) );
        }

        // evaluate any xpath value now to simplify later code
        if let TTSCommandValue::XPath(xpath) = command.value {
            let eval_str = xpath.replace::<String>(rules_with_context, mathml)?;
            // can it be a number?
            command.value = match eval_str.parse::<f64>() {
                Ok(num) => TTSCommandValue::Number(num),
                Err(_) => TTSCommandValue::String(eval_str),
            }
        };


        // small optimization to avoid generating tags that do nothing
        if ((command.command == TTSCommand::Pitch || command.command == TTSCommand::Volume || command.command == TTSCommand::Pause) && command.value.get_num()? == 0.0) ||
           (command.command == TTSCommand::Rate && command.value.get_num()? == 100.0) {
            return command.replacements.replace::<String>(rules_with_context, mathml);
        }

        let (mut result, end_tag) = self.tags(&command, prefs)?;
        if !command.replacements.is_empty()  {
            if result.is_empty() {
                result += " ";
            }
            result += &command.replacements.replace::<String>(rules_with_context, mathml)?;
        }
        return Ok( result + end_tag );


        fn compute_bookmark_element<'c, 's:'c, 'm, 'r>(value: &TTSCommandValue, tag_and_attr: &str, rules_with_context: &'r mut SpeechRulesWithContext<'c, 's, 'm>, mathml: Element<'c>) -> Result<String> {
            match value {
                TTSCommandValue::XPath(xpath) => {
                    let id = xpath.replace::<String>(rules_with_context, mathml)?;
                    return Ok( format!("<{tag_and_attr}='{id}'/>") );
                },
                _ => bail!("Implementation error: found bookmark value that did not evaluate to a string"),
            }
        }
    
    }

    /// The engine's markup that goes before and after the speech of `command`: (start, end)
    fn tags(&self, command: &TTSCommandRule, prefs: &PreferenceManager) -> Result<(String, &'static str)> {
        use TTSCommand::*;
        let value = &command.value;
        return Ok( match (self, &command.command) {
            (_, Pause) => (self.pause(value.get_num()?, prefs), ""),

            // the None engine only outputs pauses (as punctuation) and the text of 'spell' and 'pronounce'
            (TTS::None, Spell)     => (value.get_string()?.to_string(), ""),
            (TTS::None, Pronounce) => plain_text(&value.get_pronounce()?.text),
            (TTS::None, _)         => (String::new(), ""),

            (_, Bookmark) => bail!("Internal error: bookmarks should have been handled earlier"),

            (TTS::SSML, Pitch)     => (format!("<prosody pitch='{}%'>", value.get_num()?), "</prosody>"),
            (TTS::SSML, Rate)      => (format!("<prosody rate='{}%'>", value.get_num()?), "</prosody>"),
            (TTS::SSML, Volume)    => (format!("<prosody volume='{}db'>", value.get_num()?), "</prosody>"),
            (TTS::SSML, Audio)     => (format!("<audio src='{}'>", value.get_string()?), "</audio>"),  // only 'beep' is supported for now
            (TTS::SSML, Gender)    => (format!("<voice required='gender=\"{}\"'>", value.get_string()?), "</voice>"),
            (TTS::SSML, Voice)     => (format!("<voice required='{}'>", value.get_string()?), "</voice>"),
            (TTS::SSML, Spell)     => (format!("<say-as interpret-as='characters'>{}", value.get_string()?), "</say-as>"),
            (TTS::SSML, Pronounce) => {
                let pronounce = value.get_pronounce()?;
                if pronounce.ipa.is_empty() {
                    plain_text(&pronounce.text)
                } else {
                    (format!("<phoneme alphabet='ipa' ph='{}'>{}", pronounce.ipa, pronounce.text), "</phoneme>")
                }
            },

            // pitch must be in [-10, 10], logarithmic based on octaves
            // note MathPlayer uses 'absmiddle' (requires keeping a stack) -- could be 'middle' is not well supported
            (TTS::SAPI5, Pitch)    => (format!("<pitch middle=\"{}\">", (24.0*(1.0+value.get_num()?/100.0).log2()).round()), "</pitch>"),
            // rate must be in [-10, 10], but we get relative %s. 300% => 10 (see comments at top of file)
            (TTS::SAPI5, Rate)     => (format!("<rate speed='{:.1}'>", 10.0*(0.01*value.get_num()?).log(3.0)), "</rate>"),
            (TTS::SAPI5, Volume)   => (format!("<volume level='{}'>", value.get_num()?), "</volume>"),
            (TTS::SAPI5, Audio)    => (String::new(), ""),  // SAPI5 doesn't support audio
            (TTS::SAPI5, Gender)   => (format!("<voice required=\"Gender={}\">", value.get_string()?), "</voice>"),
            (TTS::SAPI5, Voice)    => (format!("<voice required=\"Name={}\">", value.get_string()?), "</voice>"),
            (TTS::SAPI5, Spell)    => (format!("<spell>{}", value.get_string()?), "</spell>"),
            (TTS::SAPI5, Pronounce) => {
                let pronounce = value.get_pronounce()?;
                match pronounce.sapi5_phonemes(&prefs.speech_language()) {
                    Some(phonemes) => (format!("<pron sym='{phonemes}'>{}", pronounce.text), "</pron>"),
                    None => plain_text(&pronounce.text),
                }
            },
        } );

        /// The start and end tags when there is no markup for the pronunciation
        fn plain_text(text: &str) -> (String, &'static str) {
            return (crate::speech::CONCAT_INDICATOR.to_string() + text, "");
        }
    }

    /// The markup for a pause of `amount` ms (before scaling by the PauseFactor and speech rate).
    ///
    /// auto pausing can't be known until neighboring strings are computed,
    /// so for `PAUSE_AUTO` a unique string is returned and the real value is computed later
    fn pause(&self, amount: f64, prefs: &PreferenceManager) -> String {
        return match self {
            TTS::None => {
                // only ',' and ';' are used as '.' didn't seem to reliably generate pauses in tests
                crate::speech::CONCAT_INDICATOR.to_string() + (
                    if amount == PAUSE_AUTO {
                        PAUSE_AUTO_STR
                    } else {
                        let amount = amount * TTS::get_pause_multiplier(prefs);
                        if amount <= MIN_PAUSE {
                            ""
                        } else if amount <= 250.0 {
                            ","
                        } else {
                            ";"
                        }
                    }
                )
            },
            TTS::SSML | TTS::SAPI5 => {
                if amount == PAUSE_AUTO {
                    PAUSE_AUTO_STR.to_string()
                } else {
                    let amount = amount * TTS::get_pause_multiplier(prefs);
                    if amount > MIN_PAUSE {
                        self.pause_tag((amount * 180.0/prefs.get_rate()).round() as usize)
                    } else {
                        "".to_string()
                    }
                }
            },
        };
    }

    fn get_pause_multiplier(prefs: &PreferenceManager) -> f64 {
        return prefs.pref_to_string("PauseFactor").parse::<f64>().unwrap_or(100.)/100.0;
    }

    /// Compute the length of the pause to use.
    ///
    /// The computation is based on the length of the speech strings (after removing tagging).
    /// There is a bias towards pausing more _after_ longer strings.
    pub fn compute_auto_pause(&self, prefs: &PreferenceManager, before: &str, after: &str) -> Result<String> {
        static REMOVE_XML: Lazy<Regex> = lazy_regex!(r"<.+?>"); // punctuation ending with a '.'
        
        
        let (before_len, after_len) = match self {
            TTS::SSML | TTS::SAPI5 => {
                (REMOVE_XML.replace_all(before, "").len(), REMOVE_XML.replace_all(after, "").len())
            },
            _ => {
                (before.len(), after.len())
            },
        };

        // pause values are not cut in stone
        // the calculation bias to 'previous' is based on MathPlayer which used '30 * #-of-descendants-on-left
        // I think I did this as a sort of "take a breath" after saying something long although one might want to do that
        //   before speaking something long.
        if after_len < 3 {
            // hack to prevent pausing before "of" in exprs like "the fourth power of secant, of x"
            // if it should pause anywhere, it should be after the "of"
            return Ok("".to_string()); 
        }
        let pause = std::cmp::min(3000, ((2 * before_len + after_len)/48) * 128);
        // create a TTSCommandRule so we reuse code
        let command = TTSCommandRule {
            command: TTSCommand::Pause,
            value: TTSCommandValue::Number(pause as f64),
            replacements: ReplacementArray::build_empty(),
        };
        return Ok( self.tags(&command, prefs)?.0 );
    }

    /// Take the longest of the pauses
    ///
    /// Two other options are:
    /// 1. average the pauses
    /// 2. add the pauses together.
    ///
    /// Until evidence points otherwise, use 'longest'.
    pub fn merge_pauses(&self, str: &str) -> String {
        // a run is two or more pause tags with only spaces between them (spaces after the last tag are not part of the run)
        static SSML_RUN: Lazy<Regex> = lazy_regex!(r"<break time=[^>]+>(?: *<break time=[^>]+>)+");
        static SAPI5_RUN: Lazy<Regex> = lazy_regex!(r"<silence msec[^>]+>(?: *<silence msec[^>]+>)+");
        return match self {
            TTS::None  => self.merge_pauses_none(str),
            TTS::SSML  => self.merge_pause_runs(str, &SSML_RUN),
            TTS::SAPI5 => self.merge_pause_runs(str, &SAPI5_RUN),
        };
    }

    /// The engine's markup for a pause of `ms` milliseconds (used both when creating and when merging pauses)
    fn pause_tag(&self, ms: usize) -> String {
        return match self {
            TTS::None  => "".to_string(),
            TTS::SSML  => format!("<break time='{ms}ms'/>"),
            TTS::SAPI5 => format!("<silence msec='{ms}'/>"),     // msec is a whole number of milliseconds
        };
    }

    fn merge_pauses_none(&self, str: &str) -> String {
        // punctuation used for pauses is ",", ";" 
        static SPACES: Lazy<Regex> = lazy_regex!(r"\s+([;,])"); // two or more pauses
        static MULTIPLE_PAUSES: Lazy<Regex> = lazy_regex!(r"([,;][,;]+)"); // two or more pauses
        // we reduce all sequences of two or more pauses to a single medium pause
        let merges_string = SPACES.replace_all(str, "$1").to_string();
        let merges_string = MULTIPLE_PAUSES.replace_all(&merges_string, ";").to_string();
        return merges_string;
    }

    /// Replace each run of two or more pause tags (matched by `run`) with one pause as long as the longest in the run.
    fn merge_pause_runs(&self, str: &str, run: &Regex) -> String {
        // the only numbers inside a run of pause tags are the pause lengths
        static NUMBER: Lazy<Regex> = lazy_regex!(r"\d+");
        return run.replace_all(str, |run: &regex::Captures| {
            let longest = NUMBER.find_iter(&run[0])
                .filter_map(|n| n.as_str().parse::<usize>().ok())
                .max()
                .unwrap_or(0);
            return self.pause_tag(longest);
        }).into_owned();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use yaml_rust::YamlLoader;

    #[test]
    fn tts_display_and_case_insensitive_parse() {
        assert_eq!(TTS::SSML.to_string(), "SSML");
        assert_eq!("sapi5".parse::<TTS>(), Ok(TTS::SAPI5));
        assert_eq!("NoNe".parse::<TTS>(), Ok(TTS::None));
    }

    #[test]
    /// Verifies pronounce YAML builds and renders all supported fields. The ones that are only in older rules are ignored.
    fn pronounce_build_and_display() {
        let yaml = YamlLoader::load_from_str(
            r#"
- text: "alpha"
- ipa: "a"
- sapi5: "b"
- eloquence: "c"
"#,
        )
        .unwrap();
        let values = &yaml[0];
        let rule = TTS::build("pronounce", values).unwrap();
        let rendered = format!("{rule}");

        assert!(rendered.contains("text: \"alpha\""));
        assert!(rendered.contains("ipa: \"a\""));
        assert!(!rendered.contains("sapi5"));
        assert!(!rendered.contains("eloquence"));
    }

    /// Shows the derived pronunciation details when displaying a TTS rule.
    #[test]
    fn pronounce_rule_display_uses_debug_fields() {
        let pronounce = Pronounce {
            text: "bli bla blub".to_string(),
            ipa: "a".to_string(),
        };
        let rule = TTSCommandRule {
            command: TTSCommand::Pronounce,
            value: TTSCommandValue::Pronounce(Box::new(pronounce)),
            replacements: ReplacementArray::build_empty(),
        };

        assert_eq!(
            rule.to_string(),
            "pronounce: Pronounce { text: \"bli bla blub\", ipa: \"a\" }\n"
        );
    }

    /// `pronounce: "Name"` uses the pronunciation in definitions.yaml. There is no pronunciation for a name that isn't there.
    #[test]
    #[cfg(not(feature = "include-zip"))]
    fn pronounce_from_definitions() {
        crate::interface::set_rules_dir(crate::abs_rules_dir_path()).unwrap();
        crate::interface::set_preference("Language", "en").unwrap();
        crate::speech::SPEECH_RULES.with(|rules| rules.borrow_mut().read_files().unwrap());

        let yaml = YamlLoader::load_from_str("\"OrdinalSuffix\"").unwrap();
        let rule = TTS::build("pronounce", &yaml[0]).unwrap();
        assert_eq!(rule.to_string(), "pronounce: OrdinalSuffix\n");

        let pronounce = Pronounce::from_definitions("OrdinalSuffix").unwrap().unwrap();
        assert_eq!( ("-th", "θ"), (pronounce.text.as_str(), pronounce.ipa.as_str()) );
        assert!(Pronounce::from_definitions("NoSuchName").unwrap().is_none());
    }

    /// IPA is converted to SAPI5 phonemes only for English and only if all of it is known. Otherwise, the plain text is spoken.
    #[test]
    fn sapi5_phonemes() {
        let phonemes = |ipa: &str, language: &str| Pronounce{ text: "x".to_string(), ipa: ipa.to_string() }.sapi5_phonemes(language);
        assert_eq!(phonemes("θ", "en").as_deref(), Some("th"));
        assert_eq!(phonemes("tʃɪn", "en-gb").as_deref(), Some("ch ih n"));
        assert_eq!(phonemes("jɛs", "en"), None);      // US and British voices have different names for "j"
        assert_eq!(phonemes("jɛm", "fr"), None);
        assert_eq!(phonemes("ʁ", "en"), None);
        assert_eq!(phonemes("", "en"), None);
    }

    /// Without IPA, there isn't any markup.
    #[test]
    fn pronounce_without_ipa() {
        let concat = crate::speech::CONCAT_INDICATOR;
        for tts in [TTS::None, TTS::SSML, TTS::SAPI5] {
            let value = TTSCommandValue::Pronounce(Box::new(Pronounce{ text: "alpha".to_string(), ipa: "".to_string() }));
            assert_tags(tts, TTSCommand::Pronounce, value, &format!("{concat}alpha"), "");
        }
    }

    #[test]
    /// Ensures pronounce requires a text entry and rejects missing text.
    fn pronounce_requires_text() {
        let yaml = YamlLoader::load_from_str(
            r#"
- ipa: "a"
"#,
        )
        .unwrap();
        let values = &yaml[0];
        let err = TTS::build("pronounce", values).unwrap_err();
        assert!(err.to_string().contains("'text' key/value is required"));
    }

    #[test]
    /// Coalesces adjacent punctuation pauses for the None engine.
    fn merge_pauses_none_coalesces() {
        let input = "a,,;b";
        let output = TTS::None.merge_pauses(input);
        assert!(!output.contains(",,"));
        assert!(output.contains(";"));
    }

    #[test]
    /// Uses the maximum pause when merging consecutive SSML breaks.
    fn merge_pauses_ssml_keeps_max() {
        let input = "<break time='100ms'/><break time='300ms'/>";
        let output = TTS::SSML.merge_pauses(input);
        assert!(!output.contains("100ms"));
        assert!(output.contains("300ms"));
    }

    #[test]
    /// Uses the maximum pause when merging consecutive SAPI5 breaks.
    fn merge_pauses_sapi5_keeps_max() {
        let input = "<silence msec='100'/><silence msec='300'/>";
        let output = TTS::SAPI5.merge_pauses(input);
        assert_eq!(output, "<silence msec='300'/>");
    }

    #[test]
    /// Merging a run of pauses keeps the space after the run, the same as for a single pause,
    /// and runs separated by text are merged separately.
    fn merge_pauses_ssml_keeps_surrounding_spaces() {
        let input = "a <break time='100ms'/> <break time='300ms'/> b <break time='500ms'/>  <break time='200ms'/> c";
        let output = TTS::SSML.merge_pauses(input);
        assert_eq!(output, "a <break time='300ms'/> b <break time='500ms'/> c");
    }

    #[test]
    /// Same as the SSML test: the merged SAPI5 pause has the longest length and the space after it is kept.
    fn merge_pauses_sapi5_keeps_surrounding_spaces() {
        let input = "a <silence msec='100'/> <silence msec='300'/> b";
        let output = TTS::SAPI5.merge_pauses(input);
        assert_eq!(output, "a <silence msec='300'/> b");
    }

    /// Prefs for English with the default rate (180) and pause factor (100), so pauses are not scaled.
    fn default_prefs() -> PreferenceManager {
        let mut prefs = PreferenceManager::default();
        prefs.set_api_float_pref("Rate", 180.0);
        prefs.set_api_float_pref("PauseFactor", 100.0);
        prefs.set_api_string_pref("Language", "en");
        return prefs;
    }

    /// Asserts that `tts` puts `start` before and `end` after the speech for `command` with `value`.
    #[track_caller]  // report failures at the line of the caller
    fn assert_tags(tts: TTS, command: TTSCommand, value: TTSCommandValue, start: &str, end: &str) {
        let rule = TTSCommandRule { command, value, replacements: ReplacementArray::build_empty() };
        let (actual_start, actual_end) = tts.tags(&rule, &default_prefs()).unwrap();
        assert_eq!(actual_start, start);
        assert_eq!(actual_end, end);
    }

    fn tts_num(n: f64) -> TTSCommandValue {
        return TTSCommandValue::Number(n);
    }

    fn tts_string(s: &str) -> TTSCommandValue {
        return TTSCommandValue::String(s.to_string());
    }

    fn tts_pronounce() -> TTSCommandValue {
        return TTSCommandValue::Pronounce(Box::new(Pronounce {
            text: "alpha".to_string(), ipa: "ˈælfə".to_string()
        }));
    }

    #[test]
    /// The None engine only outputs pauses as punctuation, the text of 'spell' and 'pronounce', and nothing else.
    fn tags_none() {
        let concat = crate::speech::CONCAT_INDICATOR;
        assert_tags(TTS::None, TTSCommand::Pause, tts_num(400.0), &format!("{concat};"), "");
        assert_tags(TTS::None, TTSCommand::Pause, tts_num(200.0), &format!("{concat},"), "");
        assert_tags(TTS::None, TTSCommand::Pause, tts_num(30.0), concat, "");
        assert_tags(TTS::None, TTSCommand::Pause, tts_num(PAUSE_AUTO), &format!("{concat}{PAUSE_AUTO_STR}"), "");
        assert_tags(TTS::None, TTSCommand::Spell, tts_string("ab"), "ab", "");
        assert_tags(TTS::None, TTSCommand::Pronounce, tts_pronounce(), &format!("{concat}alpha"), "");
        assert_tags(TTS::None, TTSCommand::Pitch, tts_num(50.0), "", "");
        assert_tags(TTS::None, TTSCommand::Voice, tts_string("Zira"), "", "");
    }

    #[test]
    /// The SSML start and end tag for each TTS command.
    fn tags_ssml() {
        assert_tags(TTS::SSML, TTSCommand::Pause, tts_num(400.0), "<break time='400ms'/>", "");
        assert_tags(TTS::SSML, TTSCommand::Pause, tts_num(30.0), "", "");
        assert_tags(TTS::SSML, TTSCommand::Pause, tts_num(PAUSE_AUTO), PAUSE_AUTO_STR, "");
        assert_tags(TTS::SSML, TTSCommand::Pitch, tts_num(50.0), "<prosody pitch='50%'>", "</prosody>");
        assert_tags(TTS::SSML, TTSCommand::Rate, tts_num(200.0), "<prosody rate='200%'>", "</prosody>");
        assert_tags(TTS::SSML, TTSCommand::Volume, tts_num(-6.0), "<prosody volume='-6db'>", "</prosody>");
        assert_tags(TTS::SSML, TTSCommand::Audio, tts_string("beep"), "<audio src='beep'>", "</audio>");
        assert_tags(TTS::SSML, TTSCommand::Gender, tts_string("female"), "<voice required='gender=\"female\"'>", "</voice>");
        assert_tags(TTS::SSML, TTSCommand::Voice, tts_string("Zira"), "<voice required='Zira'>", "</voice>");
        assert_tags(TTS::SSML, TTSCommand::Spell, tts_string("ab"), "<say-as interpret-as='characters'>ab", "</say-as>");
        assert_tags(TTS::SSML, TTSCommand::Pronounce, tts_pronounce(), "<phoneme alphabet='ipa' ph='ˈælfə'>alpha", "</phoneme>");
    }

    #[test]
    /// The SAPI5 start and end tag for each TTS command (some of these are wrong, see issue #1292).
    fn tags_sapi5() {
        assert_tags(TTS::SAPI5, TTSCommand::Pause, tts_num(400.0), "<silence msec='400'/>", "");
        assert_tags(TTS::SAPI5, TTSCommand::Pause, tts_num(30.0), "", "");
        assert_tags(TTS::SAPI5, TTSCommand::Pause, tts_num(PAUSE_AUTO), PAUSE_AUTO_STR, "");
        assert_tags(TTS::SAPI5, TTSCommand::Pitch, tts_num(50.0), "<pitch middle=\"14\">", "</pitch>");
        assert_tags(TTS::SAPI5, TTSCommand::Rate, tts_num(200.0), "<rate speed='6.3'>", "</rate>");
        assert_tags(TTS::SAPI5, TTSCommand::Volume, tts_num(80.0), "<volume level='80'>", "</volume>");
        assert_tags(TTS::SAPI5, TTSCommand::Audio, tts_string("beep"), "", "");
        assert_tags(TTS::SAPI5, TTSCommand::Gender, tts_string("female"), "<voice required=\"Gender=female\">", "</voice>");
        assert_tags(TTS::SAPI5, TTSCommand::Voice, tts_string("Zira"), "<voice required=\"Name=Zira\">", "</voice>");
        assert_tags(TTS::SAPI5, TTSCommand::Spell, tts_string("ab"), "<spell>ab", "</spell>");
        assert_tags(TTS::SAPI5, TTSCommand::Pronounce, tts_pronounce(), "<pron sym='ae l f ax'>alpha", "</pron>");
    }

    /// Returns the same String allocation when escaping is not needed.
    #[test]
    fn escape_string_for_safety_no_alloc_when_clean() {
        let input = "23".to_string();
        let ptr = input.as_ptr();
        let output = escape_string_for_safety(input, RulesFor::Speech, &TTS::SSML);
        assert_eq!(output, "23");
        assert_eq!(output.as_ptr(), ptr);
        let output = escape_string_for_safety(output, RulesFor::Braille, &TTS::SSML);
        assert_eq!(output, "23");
        assert_eq!(output.as_ptr(), ptr);
    }

    #[test]
    fn escape_string_for_safety_escapes_markup() {
        let output = escape_string_for_safety(
            "<break/>".to_string(),
            RulesFor::Speech,
            &TTS::SSML,
        );
        assert_eq!(output, "&lt;break&#x2F;&gt;");
    }

}
