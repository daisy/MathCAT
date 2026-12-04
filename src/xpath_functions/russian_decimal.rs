//! Russian readings of a decimal prefix and its repeating digit sequence.

use super::{Args, Error, Function, Node, SPEECH_DEFINITIONS, ToCardinal, Value, context};
use sxd_document_no_unsafe::as_qname;

pub(super) struct RussianRepeatingDecimal;

impl RussianRepeatingDecimal {
    fn text(value: Value<'_>) -> String {
        if let Value::Nodeset(nodes) = value {
            return nodes.document_order().iter().map(|node| {
                if let Node::Element(element) = node {
                    if as_qname!(element.name()).local_part() == "minus" && element.children().len() == 1 {
                        return format!("-{}", node.string_value());
                    }
                    if as_qname!(element.name()).local_part() == "plus" && element.children().len() == 1 {
                        return format!("+{}", node.string_value());
                    }
                }
                return node.string_value();
            }).collect();
        }
        return value.string();
    }

    fn digits(text: &str) -> String {
        return SPEECH_DEFINITIONS.with(|definitions| {
            let definitions = definitions.borrow();
            let Some(ones) = definitions.get_vec("NumbersOnes") else {
                return text.to_string();
            };
            return text.chars().map(|digit| {
                return digit.to_digit(10).and_then(|index| ones.get(index as usize).cloned())
                    .unwrap_or_else(|| digit.to_string());
            }).collect::<Vec<_>>().join(" ");
        });
    }

    fn singular(digits: &str) -> bool {
        return digits.ends_with('1') && !digits.ends_with("11");
    }

    fn cardinal(digits: &str, feminine: bool) -> String {
        let digits = digits.trim_start_matches('0');
        let digits = if digits.is_empty() { "0" } else { digits };
        let scales = SPEECH_DEFINITIONS.with(|definitions| {
            return definitions.borrow().get_vec("RussianCardinalScales").map(|values| values.to_vec());
        }).unwrap_or_default();
        if digits.len() > 3 * (scales.len() + 1) {
            // Preserve arbitrarily long digit sequences without floating-point rounding.
            return Self::digits(digits);
        }
        let mut words = Vec::new();
        let groups = digits.as_bytes().rchunks(3).collect::<Vec<_>>();
        for (scale, group) in groups.iter().enumerate().rev() {
            let group = std::str::from_utf8(group).unwrap_or_default();
            let value = group.parse::<usize>().unwrap_or_default();
            if value == 0 && groups.len() > 1 {
                continue;
            }
            let mut word = ToCardinal::convert(&value.to_string());
            if (scale == 0 && feminine) || scale == 1 {
                let replacement = if Self::singular(group) {
                    Some(("один", "одна"))
                } else if group.ends_with('2') && !group.ends_with("12") {
                    Some(("два", "две"))
                } else {
                    None
                };
                if let Some((ending, feminine_ending)) = replacement
                    && let Some(prefix) = word.strip_suffix(ending) {
                    word = format!("{prefix}{feminine_ending}");
                }
            }
            words.push(word);
            if scale > 0 {
                let forms = scales[scale - 1].split(';').collect::<Vec<_>>();
                let form = if value % 100 >= 11 && value % 100 <= 14 {
                    2
                } else if value % 10 == 1 {
                    0
                } else if (2..=4).contains(&(value % 10)) {
                    1
                } else {
                    2
                };
                words.push(forms.get(form).unwrap_or(&"").to_string());
            }
        }
        return words.join(" ");
    }

    fn format(prefix: &str, period: &str, concise: bool) -> String {
        let words = SPEECH_DEFINITIONS.with(|definitions| {
            return definitions.borrow().get_hashmap("RussianDecimalSpeech").map(|values| values.clone());
        }).unwrap_or_default();
        let phrase = |key: &str| -> &str {
            return words.get(key).map(String::as_str).unwrap_or("");
        };
        let mut speech = Vec::new();
        let prefix = prefix.trim();
        if !prefix.is_empty() {
            let (sign, unsigned) = if let Some(unsigned) = prefix.strip_prefix(['-', '−']) {
                (phrase("minus"), unsigned)
            } else if let Some(unsigned) = prefix.strip_prefix('+') {
                (phrase("plus"), unsigned)
            } else {
                ("", prefix)
            };
            if !sign.is_empty() {
                speech.push(sign.to_string());
            }
            let (whole, fraction) = unsigned.split_once(['.', ',']).unwrap_or((unsigned, ""));
            let whole = if whole.is_empty() { "0" } else { whole };
            if !whole.bytes().all(|digit| digit.is_ascii_digit())
                || !fraction.bytes().all(|digit| digit.is_ascii_digit()) {
                return format!("{prefix} {period} {}", phrase("period"));
            }
            let places = SPEECH_DEFINITIONS.with(|definitions| {
                return definitions.borrow().get_vec("RussianDecimalPlaces").map(|values| values.to_vec());
            }).unwrap_or_default();
            if concise || fraction.len() > places.len() {
                speech.push(Self::cardinal(whole, false));
                speech.push(phrase("separator").to_string());
                if !fraction.is_empty() {
                    speech.push(format!("{},", Self::digits(fraction)));
                }
            } else {
                speech.push(Self::cardinal(whole, true));
                speech.push(phrase(if Self::singular(whole) { "whole-singular" } else { "whole-plural" }).to_string());
                if !fraction.is_empty() {
                    speech.push(Self::cardinal(fraction, true));
                    let denominator = &places[fraction.len() - 1];
                    speech.push(if Self::singular(fraction) {
                        format!("{}ая", denominator.strip_suffix("ых").unwrap_or(denominator))
                    } else {
                        denominator.clone()
                    });
                }
                speech.push(phrase("and").to_string());
            }
        }
        speech.push(if period.starts_with('0') && period.len() > 1 {
            Self::digits(period)
        } else if period.bytes().all(|digit| digit.is_ascii_digit()) && !period.is_empty() {
            Self::cardinal(period, false)
        } else {
            period.to_string()
        });
        speech.push(phrase("period").to_string());
        return speech.join(" ");
    }
}

impl Function for RussianRepeatingDecimal {
    fn evaluate<'d>(&self, _context: &context::Evaluation<'_, 'd>, args: Vec<Value<'d>>) -> Result<Value<'d>, Error> {
        let mut args = Args(args);
        args.exactly(3)?;
        let concise = args.0.pop().ok_or(Error::ArgumentMissing)?.boolean();
        let period = Self::text(args.0.pop().ok_or(Error::ArgumentMissing)?);
        let prefix = Self::text(args.0.pop().ok_or(Error::ArgumentMissing)?);
        return Ok(Value::String(Self::format(&prefix, &period, concise)));
    }
}
