//! Converts the MathML to some sort of canonical MathML.
//!
//! Some changes made:
//! * &extra whitespace at the start/end of tokens is trimmed.
//! * "equivalent" characters are converted to a chosen character.
//! * known "bad" MathML is cleaned up (this will likely be an ongoing effort)
//! * mrows are added based on operator priorities from the MathML Operator Dictionary
#![allow(clippy::needless_return)]
use crate::errors::*;
use std::rc::Rc;
use std::cell::RefCell;
use sxd_document_no_unsafe::dom::{Element, Document, ChildOfElement, Attribute};
use sxd_document_no_unsafe::QName;
use sxd_document_no_unsafe::{as_str, as_qname};

#[cfg(not(feature = "no-unsafe"))]
pub type NameStr<'a> = &'a str;
#[cfg(feature = "no-unsafe")]
pub type NameStr<'a> = sxd_document_no_unsafe::InternedString;

use phf::{phf_map, phf_set};
use crate::xpath_functions::{IsBracketed, is_leaf, IsNode};
use std::ptr::eq as ptr_eq;
use crate::pretty_print::*;
use crate::prefs::DigitGrouping;
use lazy_regex::{lazy_regex, Lazy};
use regex::Regex;
use std::fmt;
use std::marker::PhantomData;
use crate::chemistry::*;
use unicode_script::Script;
use roman_numerals_rs::RomanNumeral;
use std::sync::LazyLock;
use log::{debug};
use bitflags::bitflags;

pub const CHANGED_ATTR: &str = "data-changed";
pub const ADDED_ATTR_VALUE: &str = "added";
/// On each cell of an elementary math grid: its column, an integer that increases to the left. It says which cells are in the
/// same column (e.g., for moving up and down) and orders the columns; it isn't what the column is called (see
/// [`DATA_COL_NAME_ATTR`]). When the columns are place values and no column is only block separators, it is the place value.
const DATA_COL_ATTR: &str = "data-col";
/// On each cell of an elementary math grid whose columns are place values: what the column is called, which is a key of
/// `ColumnsPlace` in definitions.yaml. That is the place value ("0" = ones, "1" = tens, "-1" = the decimal point,
/// "-2" = tenths, ...), "fraction" (a column with fractions but no digit), "operator" (a column with an operator but no
/// digit), or "separator" (a column with block
/// separators, such as the comma in "2,327", but no digit). It isn't there if the columns aren't place values
/// (`data-not-place-value` is on the container): then a column is called by its number.
/// (See `name_columns` in [`CanonicalizeContext::collect_and_pad_grid_rows`].)
const DATA_COL_NAME_ATTR: &str = "data-col-name";
/// On a row of elementary math: all of its digits, as one number (see [`CanonicalizeContext::annotate_elem_math_numbers`]).
const DATA_ROW_DIGITS_ATTR: &str = "data-row-digits";
/// On the last digit of a number in a row of elementary math: the digits of that number.
const DATA_NUMBER_ATTR: &str = "data-number";
/// On an mlongdiv: how its parts are drawn (see [`LongDivLayout::as_str`]).
/// On the divisor or result of an `mlongdiv` drawn on one line: a symbol that isn't in the MathML but is drawn just before it
/// (e.g., "=" before the result in ":right=right"; see [`LongDivLayout::separator_before`]).
const DATA_LONGDIV_SEPARATOR_ATTR: &str = "data-longdiv-separator";
const DATA_LONGDIV_LAYOUT_ATTR: &str = "data-longdiv-layout";
/// On a cell that is a block separator in a number, such as the comma in "2,327".
const DATA_SEPARATOR_ATTR: &str = "data-separator";
/// On something in a row of elementary math that has nothing in it: "padding" for a blank cell that was added so that every
/// row has a cell in each column, "empty" for any other blank cell (e.g., `<none/>`, or an `mtext` with a no-break space) and
/// for a row that has nothing in it (only blank cells, and in an `msrow`, operators).
/// A block separator (e.g., the space in "2 327") isn't blank. (See `mark_blanks` in [`CanonicalizeContext::collect_and_pad_grid_rows`].)
pub const DATA_BLANK_ATTR: &str = "data-blank";
/// On a carry whose `crossout` crosses out the digit below it, and on that digit: the `crossout` value (e.g., "updiagonalstrike")
/// (see `mark_crossouts` in [`CanonicalizeContext::collect_and_pad_grid_rows`]).
const DATA_CROSSOUT_ATTR: &str = "data-crossout";
/// On each cell of a row of an `mstack` that isn't part of the arrangement (e.g., "= 15" after the answer): it is right of the
/// nearest line above it, or, if that line spans the whole stack, it is a comparison or follows one
/// (see `mark_not_in_arrangement` in [`CanonicalizeContext::collect_and_pad_grid_rows`]).
const DATA_NOT_IN_ARRANGEMENT_ATTR: &str = "data-not-in-arrangement";
pub const INTENT_ATTR: &str = "intent";
pub const ARG_ATTR: &str = "arg";
pub const MATHML_FROM_NAME_ATTR: &str = "data-from-mathml";
const MFENCED_ATTR_VALUE: &str = "from_mfenced";
const EMPTY_IN_2D: &str = "data-empty-in-2D";
const SPACE_AFTER: &str = "data-space-after";
const ACT_AS_OPERATOR: &str = "data-acts_as_operator";
/// On a space that was changed to an 'mo' because it follows an operand: "true" if that operand is likely a function name
const FUNCTION_LIKELIHOOD_ATTR: &str = "data-function-likelihood";
// character to use instead of the text content for priority, etc.
pub const CHEMICAL_BOND: &str ="data-chemical-bond";

/// `arg` and `intent` must stay on their own elements so intent references remain valid.
fn has_arg_or_intent(el: Element<'_>) -> bool {
	return el.attribute(ARG_ATTR).is_some() || el.attribute(INTENT_ATTR).is_some();
}

/// True when neither token carries `arg` or `intent`. Used before merging adjacent `mi`/`mtext`.
pub(crate) fn can_merge_mi_elements(left: Element<'_>, right: Element<'_>) -> bool {
	return !has_arg_or_intent(left) && !has_arg_or_intent(right);
}

/// True when `intent` is property-only (no concept name): trimmed value starts with `:`.
fn intent_is_property_only(intent: &str) -> bool {
	return intent.trim_start().starts_with(':');
}

/// True when the intent of `el` has `value`: a property if `value` starts with ":" (e.g., ":unit"), otherwise the concept name
/// (e.g., "blank"). Only the head of the intent is checked, not its arguments: "power:unit($x:time, 2)" has "power" and ":unit".
pub(crate) fn has_intent(el: Element, value: &str) -> bool {
	return el.attribute_value(INTENT_ATTR).as_deref().is_some_and(|intent| {
		let head = intent.split('(').next().unwrap_or_default();
		let mut parts = head.split(':').map(str::trim);		// the concept name (might be empty) and then the properties
		let concept_name = parts.next().unwrap_or_default();
		return match value.strip_prefix(':') {
			Some(property) => parts.any(|part| part == property),
			None => concept_name == value,
		};
	});
}

/// Unicode normalization (NFC) for negated signs: a sign followed by U+0338 (combining long solidus overlay) becomes
/// the negated character when Unicode has one (e.g., "=" + U+0338 -> "≠"). A sign with no negated character
/// (e.g., "≧" + U+0338) is left alone. Returns `None` if nothing changed.
pub(crate) fn compose_negations(text: &str) -> Option<String> {
	if !text.contains('\u{0338}') {
		return None;
	}
	let mut result = String::with_capacity(text.len());
	let mut changed = false;
	let mut chars = text.chars().peekable();
	while let Some(ch) = chars.next() {
		if chars.peek() == Some(&'\u{0338}') && let Some(negated) = negated_char(ch) {
			result.push(negated);
			chars.next();
			changed = true;
		} else {
			result.push(ch);
		}
	}
	return if changed {Some(result)} else {None};

	/// The canonical compositions with U+0338 (from the Unicode decomposition data)
	fn negated_char(ch: char) -> Option<char> {
		return Some( match ch {
			'=' => '≠', '<' => '≮', '>' => '≯',
			'←' => '↚', '→' => '↛', '↔' => '↮', '⇐' => '⇍', '⇔' => '⇎', '⇒' => '⇏',
			'∃' => '∄', '∈' => '∉', '∋' => '∌', '∣' => '∤', '∥' => '∦',
			'∼' => '≁', '≃' => '≄', '≅' => '≇', '≈' => '≉', '≍' => '≭', '≡' => '≢',
			'≤' => '≰', '≥' => '≱', '≲' => '≴', '≳' => '≵', '≶' => '≸', '≷' => '≹',
			'≺' => '⊀', '≻' => '⊁', '⊂' => '⊄', '⊃' => '⊅', '⊆' => '⊈', '⊇' => '⊉',
			'⊢' => '⊬', '⊨' => '⊭', '⊩' => '⊮', '⊫' => '⊯',
			'≼' => '⋠', '≽' => '⋡', '⊑' => '⋢', '⊒' => '⋣', '⊲' => '⋪', '⊳' => '⋫', '⊴' => '⋬', '⊵' => '⋭',
			_ => return None,
		});
	}
}

/// True when `el`'s intent says it is a blank (an omission): the concept `blank` or the `:blank` property.
/// A shape marked this way stands for something left out (e.g., the □ in "x □ y = y □ x"), so it isn't a function name.
fn has_blank_intent(el: Element<'_>) -> bool {
	return has_intent(el, "blank") || has_intent(el, ":blank");
}

/// True when `el` is a blank (see [`has_blank_intent`]) between two operands, so it stands for an operator
/// (e.g., the □ in "x □ y"). A blank next to an operator or at an end stands for an operand (e.g., the □ in "□ L = 1000 cc").
fn is_blank_operator(el: Element<'_>) -> bool {
	if !has_blank_intent(el) {
		return false;
	}
	let is_operand = |sibling: Option<&ChildOfElement>| sibling.and_then(|child| child.element()).is_some_and(|sibling| name(sibling) != "mo");
	return is_operand(el.preceding_siblings().last()) && is_operand(el.following_siblings().first());
}

/// True when a geometric shape in an `mo` is between two operands, so it is the sign that relates them (e.g., the □ in "x □ y").
/// If an uppercase letter follows it, the shape probably names something (e.g., "m △ABC").
fn is_infix_shape(el: Element<'_>) -> bool {
	let (preceding, following) = (el.preceding_siblings(), el.following_siblings());
	let is_operand = |sibling: Element| {
		return name(sibling) != "mo" && name(sibling) != "mspace" && !(name(sibling) == "mtext" && as_text(sibling).trim().is_empty());
	};
	let (Some(before), Some(after)) = (preceding.last().and_then(|child| child.element()), following.first().and_then(|child| child.element())) else {
		return false;
	};
	return is_operand(before) && is_operand(after) &&
		   !(is_leaf(after) && as_text(after).starts_with(|ch: char| ch.is_uppercase()));
}

/// Add `:unit` to a property-only intent, or set `intent=":unit"` if absent.
/// An element with a concept-name intent is left unchanged.
fn add_unit_property(el: Element<'_>) {
	let intent_attr = el.attribute_value(INTENT_ATTR);
	match intent_attr.as_deref() {
		None => {
			el.set_attribute_value(INTENT_ATTR, ":unit");
		},
		Some(intent) if intent_is_property_only(intent) && !has_intent(el, ":unit") => {
			let mut new_intent = intent.to_string();
			if !new_intent.ends_with(':') {
				new_intent.push(':');
			}
			new_intent.push_str("unit");
			el.set_attribute_value(INTENT_ATTR, &new_intent);
		},
		Some(_) => {},
	}
}

const LIKELY_UNIT_ATTR: &str = "data-likely-unit";
/// Set on `(` / `)` that only group a unit numerator or denominator. Speech skips these; the nodes stay for braille.
const UNIT_GROUPING_ATTR: &str = "data-unit-grouping";

/// True when `text` is a known unit name, SI-prefixed unit, or currency symbol in the speech definitions.
/// An abbreviation with periods ("yd.", "m.p.h.") is looked up without them.
pub(crate) fn is_known_unit_token_text(text: &str) -> bool {
	if text.len() > 1 && let Some(stripped) = text.strip_suffix('.') {
		let letters = stripped.replace('.', "");
		return !letters.is_empty() && is_known_unit_token_text(&letters);
	}
	return crate::definitions::SPEECH_DEFINITIONS.with(|definitions| {
		let defs = definitions.borrow();
		if defs.get_hashmap("SIUnits").is_some_and(|m| m.contains_key(text)) ||
		   defs.get_hashmap("UnitsWithoutPrefixes").is_some_and(|m| m.contains_key(text)) ||
		   defs.get_hashmap("EnglishUnits").is_some_and(|m| m.contains_key(text)) ||
		   defs.get_hashmap("CurrencySymbols").is_some_and(|m| m.contains_key(text)) {
			return true;
		}
		if text.len() >= 3 &&
		   text.starts_with("da") &&
		   defs.get_hashmap("SIUnits").is_some_and(|m| m.contains_key(&text[2..])) {
			return true;
		}
		if text.chars().count() >= 2 {
			let mut chars = text.chars();
			let Some(prefix) = chars.next() else {
				return false;
			};
			let rest: String = chars.collect();
			if defs.get_hashmap("SIPrefixes").is_some_and(|m| m.contains_key(prefix.to_string().as_str())) &&
			   defs.get_hashmap("SIUnits").is_some_and(|m| m.contains_key(rest.as_str())) {
				return true;
			}
		}
		return false;
	});
}

/// True when `text` is an abbreviation that ends with a period: one letter ("c."), letters separated by periods
/// ("m.p.h.", "Ph.D."), or a known unit ("yd."). Its canonical form is one `mi` with the periods in its text.
/// A word that isn't a unit might end a sentence ("sets."), so it isn't one (Nemeth 10.1.2: when in doubt, it isn't).
pub(crate) fn is_abbreviation_with_period(text: &str) -> bool {
	let Some(letters) = text.strip_suffix('.') else {
		return false;
	};
	let parts: Vec<&str> = letters.split('.').collect();
	if !parts.iter().all(|part| !part.is_empty() && part.chars().all(|ch| ch.is_ascii_alphabetic())) {
		return false;
	}
	if parts.len() > 1 {
		return parts.iter().all(|part| part.len() <= 2);
	}
	return letters.len() == 1 || is_known_unit_token_text(letters);
}

/// Stamp `data-likely-unit` on dictionary-matching non-variable `mi`/`mtext` leaves.
/// Returns true when a confirm pass is worthwhile: a leaf was stamped, or an explicit
/// `:unit` leaf sits in a parenthesis group. A superscript between the leaf and that
/// group adds one ancestor to the check (`(m^2·s^2)`).
fn mark_likely_unit_leaves(mathml: Element<'_>) -> bool {
	let tag = as_str!(name(mathml));
	if tag == "mi" || tag == "mtext" {
		// an mtext often has a space before the unit ("60\text{ min}")
		if looks_like_unit_leaf(mathml) &&
		   !is_electron_sublevel(mathml) &&
		   is_known_unit_token_text(as_str!(as_text(mathml)).trim()) {
			mathml.set_attribute_value(LIKELY_UNIT_ATTR, "true");
			return true;
		}
		if has_intent(mathml, ":unit") &&
		   explicit_unit_in_paren_group(mathml) {
			return true;
		}
		return false;
	}
	let mut found = false;
	for child in mathml.children() {
		if let Some(child_el) = child.element() {
			found |= mark_likely_unit_leaves(child_el);
		}
	}
	return found;


	/// Parent, then grandparent. One more ancestor when a superscript is in that chain.
	fn explicit_unit_in_paren_group(leaf: Element<'_>) -> bool {
		let Some(parent) = parent_el(leaf) else {
			return false;
		};
		if is_paren_group(parent) {
			return true;
		}
		let Some(grand) = parent_el(parent) else {
			return false;
		};
		if is_paren_group(grand) {
			return true;
		}
		if is_superscript(parent) || is_superscript(grand) {
			let Some(great) = parent_el(grand) else {
				return false;
			};
			return is_paren_group(great);
		}
		return false;

		fn parent_el(el: Element<'_>) -> Option<Element<'_>> {
			return el.parent().and_then(|node| node.element());
		}
	
		fn is_superscript(el: Element<'_>) -> bool {
			return matches!(as_str!(name(el)), "msup" | "msubsup");
		}
	
		fn is_paren_group(el: Element<'_>) -> bool {
			let children = mathml_element_children(el);
			if children.len() < 2 {
				return false;
			}
			let close = *children.last().unwrap();
			return name(children[0]) == "mo" &&
				as_str!(as_text(children[0])) == "(" &&
				name(close) == "mo" &&
				as_str!(as_text(close)) == ")";
		}
	}

	/// True when an `mi`/`mtext` leaf looks non-variable enough to be a unit token.
	fn looks_like_unit_leaf(el: Element<'_>) -> bool {
		let tag = as_str!(name(el));
		if tag != "mi" && tag != "mtext" {
			return false;
		}
		if el.attribute("data-chem-element").is_some() {
			return false;
		}
		if tag == "mtext" {
			return true;
		}
		let text = as_text(el);
		// Currency symbols are typically single-character `mi` without mathvariant=normal.
		if is_currency_symbol_leaf(el) {
			return true;
		}
		if text.trim().chars().count() > 1 {
			return true;
		}
		return el.attribute_value("mathvariant").as_deref() == Some("normal");
	}
}

/// True when `symbol` is a key in speech `CurrencySymbols`.
fn is_currency_symbol(symbol: &str) -> bool {
	return crate::definitions::SPEECH_DEFINITIONS.with(|definitions| {
		definitions.borrow()
			.get_hashmap("CurrencySymbols")
			.is_some_and(|map| map.contains_key(symbol))
	});
}

/// True when `el` is an `mi`/`mtext` whose text is a `CurrencySymbols` key.
fn is_currency_symbol_leaf(el: Element<'_>) -> bool {
	let tag = as_str!(name(el));
	if tag != "mi" && tag != "mtext" {
		return false;
	}
	let text = as_text(el);
	if text.is_empty() {
		return false;
	}
	return is_currency_symbol(as_str!(text));
}

/// Implied times between a currency symbol and an `mn`, either order (`$` then `5`, or `5` then `€`).
fn is_currency_times_pair(previous: Element<'_>, current: Element<'_>) -> bool {
	let previous_is_mn = name(previous) == "mn";
	let current_is_mn = name(current) == "mn";
	if previous_is_mn && is_currency_symbol_leaf(current) {
		return true;
	}
	if current_is_mn && is_currency_symbol_leaf(previous) {
		return true;
	}
	return false;
}

/// Return the children of `el` that are elements (i.e., all of them unless `el` is a leaf).
pub fn mathml_element_children(el: Element<'_>) -> Vec<Element<'_>> {
	return el.children().iter().filter_map(|c| c.element()).collect();
}

/// Promote likely unit leaves that sit in a confirming context (quantity, product, fraction, equality).
fn confirm_likely_units(mathml: Element<'_>) {
	const UNIT_JOIN_OPS: &[&str] = &["\u{2062}", "·", "⋅", "∙", "×", "/", "∕"];

	confirm_likely_units_in(mathml);
	mark_unit_grouping_parens(mathml);
	strip_likely_unit_attrs(mathml);

	fn is_likely_unit_leaf(el: Element<'_>) -> bool {
		return el.attribute(LIKELY_UNIT_ATTR).is_some();
	}

	fn is_confirmed_or_likely_unit_leaf(el: Element<'_>) -> bool {
		let tag = as_str!(name(el));
		if tag != "mi" && tag != "mtext" {
			return false;
		}
		if is_likely_unit_leaf(el) {
			return true;
		}
		return has_intent(el, ":unit");
	}

	fn is_unit_join_op(el: Element<'_>) -> bool {
		return name(el) == "mo" && UNIT_JOIN_OPS.contains(&as_str!(as_text(el)));
	}

	fn is_equals_op(el: Element<'_>) -> bool {
		return name(el) == "mo" && as_str!(as_text(el)) == "=";
	}

	/// A factor that can participate in a unit product/quotient (leaf, power of unit, fraction of units, or nested product).
	fn is_unit_candidate_factor(el: Element<'_>) -> bool {
		let tag = as_str!(name(el));
		match tag {
			"mi" | "mtext" => return is_confirmed_or_likely_unit_leaf(el),
			"msup" | "msubsup" => {
				let children = mathml_element_children(el);
				return children.first().is_some_and(|base| is_unit_candidate_factor(*base));
			},
			"mfrac" => {
				let children = mathml_element_children(el);
				return children.len() >= 2 &&
					is_unit_quotient_operand(children[0]) &&
					is_unit_quotient_operand(children[1]);
			},
			"mrow" => {
				let children = mathml_element_children(el);
				if let Some(interior) = grouping_paren_interior(&children) {
					return is_unit_grouping_children(interior);
				}
				return is_unit_product_or_quotient_children(&children);
			},
			_ => return false,
		}
	}

	fn is_unit_product_or_quotient_children(children: &[Element<'_>]) -> bool {
		if children.is_empty() {
			return false;
		}
		if children.len() == 1 {
			return is_unit_candidate_factor(children[0]);
		}
		if children.len().is_multiple_of(2) {
			return false;
		}
		for (i, child) in children.iter().enumerate() {
			if i % 2 == 0 {
				if !is_unit_candidate_factor(*child) {
					return false;
				}
			} else if !is_unit_join_op(*child) {
				return false;
			}
		}
		return true;
	}

	/// `(` … `)` around an expression. The returned slice omits the fences.
	fn grouping_paren_interior<'a, 'b>(children: &'b [Element<'a>]) -> Option<&'b [Element<'a>]> {
		if children.len() < 2 ||
		   !is_paren_fence(children[0], "(") ||
		   !is_paren_fence(*children.last().unwrap(), ")") {
			return None;
		}
		return Some(&children[1..children.len() - 1]);

		fn is_paren_fence(el: Element<'_>, ch: &str) -> bool {
			return name(el) == "mo" && as_str!(as_text(el)) == ch;
		}
	}

	/// Number, implied times, then a unit product (`5 ⁢ J`, `5 ⁢ kg·m`).
	fn is_quantity_times_units(children: &[Element<'_>]) -> bool {
		return children.len() >= 3 &&
			is_numeric_quantity(children[0]) &&
			is_unit_join_op(children[1]) &&
			as_str!(as_text(children[1])) == "\u{2062}" &&
			is_unit_product_or_quotient_children(&children[2..]);
	}

	/// Interior of grouping parentheses: a unit product, or a counted unit (`5 J`).
	fn is_unit_grouping_children(children: &[Element<'_>]) -> bool {
		if is_unit_product_or_quotient_children(children) ||
		   is_quantity_times_units(children) {
			return true;
		}
		if children.len() == 1 && name(children[0]) == "mrow" {
			return is_quantity_times_units(&mathml_element_children(children[0]));
		}
		return false;
	}

	/// One side of `/` or of an `mfrac`: a unit factor, a counted unit, or a currency amount.
	fn is_unit_quotient_operand(el: Element<'_>) -> bool {
		if is_unit_candidate_factor(el) || is_currency_amount_expr(el) {
			return true;
		}
		if name(el) == "mrow" &&
		   is_quantity_times_units(&mathml_element_children(el)) {
			return true;
		}
		return false;
	}

	/// Silence parentheses that only group a unit factor inside this numerator or denominator.
	fn mark_parens_in_unit_side(el: Element<'_>) {
		let children = mathml_element_children(el);
		if let Some(interior) = grouping_paren_interior(&children) &&
		   is_unit_grouping_children(interior) {
			mark_fence(children[0]);
			mark_fence(*children.last().unwrap());
			for child in interior {
				mark_unit_factor_parens(*child);
			}
			return;
		}
		mark_unit_factor_parens(el);

		fn mark_fence(el: Element<'_>) {
			el.set_attribute_value(UNIT_GROUPING_ATTR, "true");
		}

		fn mark_unit_factor_parens(el: Element<'_>) {
			let tag = as_str!(name(el));
			let children = mathml_element_children(el);
			if tag == "msup" || tag == "msubsup" {
				if let Some(base) = children.first() {
					mark_parens_in_unit_side(*base);
				}
				return;
			}
			if tag == "mfrac" &&
			   children.len() >= 2 &&
			   is_unit_quotient_operand(children[0]) &&
			   is_unit_quotient_operand(children[1]) {
				mark_parens_in_unit_side(children[0]);
				mark_parens_in_unit_side(children[1]);
				return;
			}
			if tag == "mrow" {
				if is_unit_product_or_quotient_children(&children) ||
				   is_quantity_times_units(&children) {
					for (i, child) in children.iter().enumerate() {
						if i % 2 == 0 {
							mark_parens_in_unit_side(*child);
						}
					}
					return;
				}
				if children.len() == 1 {
					mark_parens_in_unit_side(children[0]);
				}
			}
		}
	}

	/// Mark `(` / `)` on the two sides of a unit quotient. The nodes stay in the tree.
	fn mark_unit_grouping_parens(mathml: Element<'_>) {
		let tag = as_str!(name(mathml));
		let children = mathml_element_children(mathml);
		if tag == "mfrac" &&
		   children.len() >= 2 &&
		   is_unit_quotient_operand(children[0]) &&
		   is_unit_quotient_operand(children[1]) {
			mark_parens_in_unit_side(children[0]);
			mark_parens_in_unit_side(children[1]);
		} else if tag == "mrow" || tag == "math" {
			for (i, child) in children.iter().enumerate() {
				if i == 0 || i + 1 >= children.len() || !is_slash(*child) {
					continue;
				}
				let left = children[i - 1];
				let right = children[i + 1];
				if is_unit_quotient_operand(left) && is_unit_quotient_operand(right) {
					mark_parens_in_unit_side(left);
					mark_parens_in_unit_side(right);
				}
			}
		}
		for child in children {
			mark_unit_grouping_parens(child);
		}

		fn is_slash(el: Element<'_>) -> bool {
			return name(el) == "mo" && matches!(as_str!(as_text(el)), "/" | "∕");
		}
	}

	/// The text of a unit is looked up for speech, so the spaces around it in an mtext ("60\text{ min}") become
	/// the space attributes that whitespace elements become.
	fn move_spaces_out_of_unit_text(el: Element<'_>) {
		let text = as_text(el);
		let trimmed = text.trim();
		if trimmed.len() == text.len() || trimmed.is_empty() {
			return;
		}
		if text.starts_with(char::is_whitespace) && el.attribute("data-previous-space-width").is_none() {
			el.set_attribute_value("data-previous-space-width", "0.7");
		}
		if text.ends_with(char::is_whitespace) && el.attribute("data-following-space-width").is_none() {
			el.set_attribute_value("data-following-space-width", "0.7");
		}
		let trimmed = trimmed.to_string();
		el.set_text(&trimmed);
	}

	fn promote_likely_leaves_in(el: Element<'_>) {
		let tag = as_str!(name(el));
		match tag {
			"mi" | "mtext" => {
				if is_likely_unit_leaf(el) {
					add_unit_property(el);
					move_spaces_out_of_unit_text(el);
				}
			},
			"msup" | "msubsup" => {
				if let Some(base) = mathml_element_children(el).first() {
					promote_likely_leaves_in(*base);
				}
			},
			"mfrac" | "mrow" => {
				for child in mathml_element_children(el) {
					promote_likely_leaves_in(child);
				}
			},
			_ => {},
		}
	}

	fn is_numeric_quantity(el: Element<'_>) -> bool {
		let tag = as_str!(name(el));
		if tag == "mn" || has_blank_intent(el) {
			return true;		// a blank before a unit stands for the number (e.g., "□ L = 1000 cc")
		}
		if tag == "mfrac" {
			let children = mathml_element_children(el);
			return children.len() >= 2 &&
				name(children[0]) == "mn" &&
				name(children[1]) == "mn";
		}
		if tag == "msup" {
			// a power of ten, as in scientific notation (`3.23·10⁶ kg`): the unit comes right after it
			let children = mathml_element_children(el);
			return children.len() == 2 &&
				name(children[0]) == "mn" && as_str!(as_text(children[0])) == "10" &&
				is_integer_exponent(children[1]);
		}
		return false;

		fn is_integer_exponent(el: Element<'_>) -> bool {
			if name(el) == "mn" {
				return true;
			}
			let children = mathml_element_children(el);
			return name(el) == "mrow" && children.len() == 2 &&
				name(children[0]) == "mo" && matches!(as_str!(as_text(children[0])), "-" | "\u{2212}") &&
				name(children[1]) == "mn";
		}
	}

	/// `$ ⁢ 5` or `5 ⁢ €` — currency bound to an amount (used to confirm `/ l` as a unit).
	fn is_currency_amount_mrow(el: Element<'_>) -> bool {
		if name(el) != "mrow" {
			return false;
		}
		let children = mathml_element_children(el);
		if children.len() != 3 ||
		   name(children[1]) != "mo" ||
		   as_str!(as_text(children[1])) != "\u{2062}" {
			return false;
		}
		if is_currency_symbol_leaf(children[0]) && name(children[2]) == "mn" {
			return true;
		}
		if name(children[0]) == "mn" && is_currency_symbol_leaf(children[2]) {
			return true;
		}
		return false;
	}

	/// Currency amount, possibly wrapped in single-child `mrow`s from author markup.
	fn is_currency_amount_expr(el: Element<'_>) -> bool {
		let mut el = el;
		while name(el) == "mrow" {
			let children = mathml_element_children(el);
			if children.len() == 1 {
				el = children[0];
				continue;
			}
			return is_currency_amount_mrow(el);
		}
		return false;
	}

	fn strip_likely_unit_attrs(mathml: Element<'_>) {
		if mathml.attribute(LIKELY_UNIT_ATTR).is_some() {
			mathml.remove_attribute(LIKELY_UNIT_ATTR);
		}
		for child in mathml_element_children(mathml) {
			strip_likely_unit_attrs(child);
		}
	}

	fn confirm_flat_unit_sequence(children: &[Element<'_>]) {
		// Multi-factor product/quotient only (a lone likely token is not enough).
		if children.len() >= 3 &&
		   is_unit_product_or_quotient_children(children) {
			for child in children {
				promote_likely_leaves_in(*child);
			}
		}

		// quantity ⁢ unit  (also allow longer products after the times; single factor OK here)
		// In scientific notation the quantity ends with a power of ten (`3.23 × 10⁶ ⁢ kg`), so it can start later.
		for start in 0..children.len().saturating_sub(2) {
			if (start == 0 || name(children[start]) == "msup") &&
			   is_numeric_quantity(children[start]) &&
			   is_unit_join_op(children[start + 1]) &&
			   as_str!(as_text(children[start + 1])) == "\u{2062}" &&
			   is_unit_product_or_quotient_children(&children[start + 2..]) {
				for child in &children[start + 2..] {
					promote_likely_leaves_in(*child);
				}
				break;
			}
		}

		// ($ ⁢ 5) / gal — currency amount over a unit (or unit product)
		if children.len() >= 3 &&
		   is_currency_amount_mrow(children[0]) &&
		   is_unit_join_op(children[1]) &&
		   matches!(as_str!(as_text(children[1])), "/" | "∕") &&
		   is_unit_product_or_quotient_children(&children[2..]) {
			for child in &children[2..] {
				promote_likely_leaves_in(*child);
			}
		}

		// LHS = unit-product-RHS (RHS may be a single factor, e.g. Hz = s⁻¹)
		if let Some(eq_index) = children.iter().position(|c| is_equals_op(*c)) &&
		   eq_index >= 1 &&
		   eq_index + 1 < children.len() &&
		   is_unit_product_or_quotient_children(&children[eq_index + 1..]) {
			for child in &children[eq_index + 1..] {
				promote_likely_leaves_in(*child);
			}
			let lhs = children[eq_index - 1];
			if is_unit_candidate_factor(lhs) {
				promote_likely_leaves_in(lhs);
			}
		}

		// quantity with a unit = quantity with a unit: the likely unit that ends the left side is a unit too,
		//   even when what comes before it isn't a number (Nemeth 10-22 "□ m² = 100 cm²")
		if let Some(eq_index) = children.iter().position(|c| is_equals_op(*c)) &&
		   eq_index == 1 && children.len() == 3 &&
		   name(children[2]) == "mrow" && is_quantity_times_units(&mathml_element_children(children[2])) &&
		   name(children[0]) == "mrow" {
			let lhs_children = mathml_element_children(children[0]);
			let n = lhs_children.len();
			if n >= 3 &&
			   name(lhs_children[n - 2]) == "mo" && matches!(as_str!(as_text(lhs_children[n - 2])), "\u{2061}" | "\u{2062}") &&
			   is_unit_candidate_factor(lhs_children[n - 1]) {
				promote_likely_leaves_in(lhs_children[n - 1]);
			}
		}
	}

	fn confirm_likely_units_in(mathml: Element<'_>) {
		let tag = as_str!(name(mathml));
		if tag == "mfrac" {
			let children = mathml_element_children(mathml);
			if children.len() >= 2 {
				// the numerator can have a number in it ("60 min" over "h")
				if is_unit_quotient_operand(children[0]) &&
				   is_unit_candidate_factor(children[1]) {
					promote_likely_leaves_in(children[0]);
					promote_likely_leaves_in(children[1]);
				} else if is_currency_amount_expr(children[0]) &&
				          is_unit_candidate_factor(children[1]) {
					// ($5)/gal — confirm the denominator unit for "dollars per gallon"
					promote_likely_leaves_in(children[1]);
				}
			}
		} else if tag == "mrow" || tag == "math" {
			let children = mathml_element_children(mathml);
			confirm_flat_unit_sequence(&children);
		}

		for child in mathml_element_children(mathml) {
			confirm_likely_units_in(child);
		}
	}
}


/// Used when mhchem is detected and we should favor postscripts rather than prescripts in constructing an mmultiscripts
const MHCHEM_MMULTISCRIPTS_HACK: &str = "MHCHEM_SCRIPT_HACK";

// (perfect) hash of operators built from MathML's operator dictionary
static OPERATORS: phf::Map<&str, OperatorInfo> = include!("operator-info.in");


// The set of fence operators that can being either a left or right fence (or infix). For example: "|".
static AMBIGUOUS_OPERATORS: phf::Set<&str> = phf_set! {
	"|", "∥", "\u{2016}"
};

// static vars used when canonicalizing
// lowest priority operator so it is never popped off the stack
static LEFT_FENCEPOST: OperatorInfo = OperatorInfo{ op_type: OperatorTypes::LEFT_FENCE, priority: 0, next: &None };

static INVISIBLE_FUNCTION_APPLICATION: LazyLock<&'static OperatorInfo> = LazyLock::new(|| OPERATORS.get("\u{2061}").unwrap());
static IMPLIED_TIMES: LazyLock<&'static OperatorInfo> = LazyLock::new(|| OPERATORS.get("\u{2062}").unwrap());
static IMPLIED_INVISIBLE_COMMA: LazyLock<&'static OperatorInfo> = LazyLock::new(|| OPERATORS.get("\u{2063}").unwrap());
static IMPLIED_INVISIBLE_PLUS: LazyLock<&'static OperatorInfo> = LazyLock::new(|| OPERATORS.get("\u{2064}").unwrap());

// FIX: any other operators that should act the same (e.g, plus-minus and minus-plus)?
static PLUS: LazyLock<&'static OperatorInfo> = LazyLock::new(|| OPERATORS.get("+").unwrap());
static MINUS: LazyLock<&'static OperatorInfo> = LazyLock::new(|| OPERATORS.get("-").unwrap());
static PREFIX_MINUS: LazyLock<&'static OperatorInfo> = LazyLock::new(|| MINUS.next.as_ref().unwrap());

static TIMES_SIGN: LazyLock<&'static OperatorInfo> = LazyLock::new(|| OPERATORS.get("×").unwrap());
// "/" used for "such that" (e.g., {x / x ∈ ℕ}) gets the same priority as the infix "|" (also used for "such that")
static SUCH_THAT_SLASH: LazyLock<&'static OperatorInfo> =
	LazyLock::new(|| OperatorVersions::new(OPERATORS.get("|").unwrap()).infix.unwrap());
/// attr set on an "/" that means "such that"
const SUCH_THAT_ATTR: &str = "data-such-that";

// IMPLIED_TIMES_HIGH_PRIORITY -- used in trig functions for things like sin 2x cos 2x where want > function app priority
static IMPLIED_TIMES_HIGH_PRIORITY: OperatorInfo = OperatorInfo{
	op_type: OperatorTypes::INFIX, priority: 851, next: &None
};
// Same priority as trig-arg times so `$5/l` and `5€/l` group the amount before `/`.
// A distinct value: `is_trig_arg` matches IMPLIED_TIMES_HIGH_PRIORITY by pointer.
static IMPLIED_TIMES_CURRENCY: OperatorInfo = OperatorInfo{
	op_type: OperatorTypes::INFIX, priority: 851, next: &None
};
// IMPLIED_SEPARATOR_HIGH_PRIORITY -- used for Geometry points like ABC
static IMPLIED_SEPARATOR_HIGH_PRIORITY: OperatorInfo = OperatorInfo{
	op_type: OperatorTypes::INFIX, priority: 901, next: &None
};
// IMPLIED_CHEMICAL_BOND -- used for implicit and explicit bonds
static IMPLIED_CHEMICAL_BOND: OperatorInfo = OperatorInfo{
	op_type: OperatorTypes::INFIX, priority: 905, next: &None
};
static IMPLIED_PLUS_SLASH_HIGH_PRIORITY: OperatorInfo = OperatorInfo{	// (linear) mixed fraction 2 3/4
	op_type: OperatorTypes::INFIX, priority: 881, next: &None
};

// Useful static defaults to have available if there is no character match
static DEFAULT_OPERATOR_INFO_PREFIX: OperatorInfo = OperatorInfo{
	op_type: OperatorTypes::PREFIX, priority: 260, next: &None
};
static DEFAULT_OPERATOR_INFO_INFIX: OperatorInfo = OperatorInfo{
	op_type: OperatorTypes::INFIX, priority: 260, next:& None
};
static DEFAULT_OPERATOR_INFO_POSTFIX: OperatorInfo = OperatorInfo{
	op_type: OperatorTypes::POSTFIX, priority: 260, next: &None
};

// avoids having to use Option<OperatorInfo> in some cases
static ILLEGAL_OPERATOR_INFO: OperatorInfo = OperatorInfo{
	op_type: OperatorTypes::INFIX, priority: 999, next: &None
};

// used to tell if an operator is a relational operator
static EQUAL_PRIORITY: LazyLock<usize> = LazyLock::new(|| OPERATORS.get("=").unwrap().priority);
static ELEMENT_OF_PRIORITY: LazyLock<usize> = LazyLock::new(|| OPERATORS.get("∈").unwrap().priority);
// vertical bars that the operator dictionary gives the priority of "="
static RELATIONAL_BARS: LazyLock<[&'static OperatorInfo; 3]> = LazyLock::new(|| ["∣", "∥", "||"].map(|bar| OPERATORS.get(bar).unwrap()));

// useful for detecting whitespace
static IS_WHITESPACE: Lazy<Regex> = lazy_regex!(r"^\s+$");    // only Unicode whitespace

// Operators are either PREFIX, INFIX, or POSTFIX, but can also have other properties such as LEFT_FENCE
bitflags! {
	#[derive(Clone, Debug, Copy, PartialEq, Eq)]
	struct OperatorTypes: u32 {
		const NONE		= 0x0;
		const PREFIX	= 0x1;
		const INFIX		= 0x2;
		const POSTFIX	= 0x4;
		const FENCE		= 0x8;
		const LEFT_FENCE= 0x9;
		const RIGHT_FENCE=0xc;
		const UNSPECIFIED=0xf;		// 'and-ing will match anything
	}
}
// OperatorInfo is a key structure for parsing.
// They OperatorInfo is this program's representation of MathML's Operator Dictionary.
// The OperatorTypes say how the operator can group (can be overridden with @form="..." on an element).
//   Basically, it says the operator can be at the start, middle, or end of an mrow.
// The priority field gives the relationships between operators so that lower priority operators are towards the root of the tree.
//   E.g.,  '=' is lower priority than (infix) '+', which in turn is lower priority than multiplication.
// The operator info is a linked list because some operators (not many) have alternatives (e.g, '+' is both prefix and infix)
// All OperatorInfo is static info, with some special static defaults to capture when it is not listed in the operator dictionary.
#[derive(Clone, Debug)]
struct OperatorInfo {
	op_type: OperatorTypes,		// can be set on <mo>
	priority: usize,			// not settable on an element
	next: &'static Option<OperatorInfo>,	// can be both prefix & infix (etc) -- chain of options
}

// The character is separated out from the OperatorInfo as this allows the OperatorInfo to be static (can use default values)
#[derive(Clone, Debug)]
struct OperatorPair<'op> {
	ch: NameStr<'op>,
	op: &'static OperatorInfo,
	_phantom: PhantomData<&'op str>,
}

#[cfg(not(feature = "no-unsafe"))]
fn op_ch(s: &'static str) -> NameStr<'static> { s }
#[cfg(feature = "no-unsafe")]
fn op_ch(s: &str) -> NameStr<'static> { sxd_document_no_unsafe::InternedString::from_str(s) }

impl<'op> OperatorPair<'op> {
	fn new() -> OperatorPair<'op> {
		return OperatorPair{
			ch: op_ch("illegal"),				// value 'illegal' used only in debugging, if then
			op: &ILLEGAL_OPERATOR_INFO,		// ILLEGAL_OPERATOR_INFO avoids using <Option>
			_phantom: PhantomData,
		};
	}
}

// OperatorVersions is a convenient data structure when looking to see whether the operator should be prefix, infix, or postfix.
// It is only used in one place in the code, so this could maybe be eliminated and the code localized to where it is used.
#[derive(Debug)]
struct OperatorVersions {
	prefix: Option<&'static OperatorInfo>,
	infix: Option<&'static OperatorInfo>,
	postfix: Option<&'static OperatorInfo>,
}

impl OperatorVersions {
	fn new(op: &'static OperatorInfo) -> OperatorVersions {
		let mut op = op;
		let mut prefix = None;
		let mut infix = None;
		let mut postfix = None;
		loop {
			if op.is_prefix() {
				prefix = Some( op );
			} else if op.is_infix() {
				infix = Some( op )
			} else if op.is_postfix() {
				postfix = Some( op );
			} else {
				panic!("OperatorVersions::new: operator is not prefix, infix, or postfix")
			}
			//let another_op = op.next;
			match &op.next {
				None => break,
				Some(alt_op) => op = alt_op,
			}
		}
		return OperatorVersions{prefix, infix, postfix};
	}
}


impl OperatorInfo {
	fn is_prefix(&self) -> bool {
		return (self.op_type & OperatorTypes::PREFIX) != OperatorTypes::NONE;
	}

	fn is_infix(&self) -> bool {
		return (self.op_type & OperatorTypes::INFIX) != OperatorTypes::NONE;
	}

	fn is_postfix(&self) -> bool {
		return (self.op_type & OperatorTypes::POSTFIX) != OperatorTypes::NONE;
	}

	fn is_left_fence(&self) -> bool {
		return self.op_type & OperatorTypes::LEFT_FENCE == OperatorTypes::LEFT_FENCE;
	}

	fn is_right_fence(&self) -> bool {
		return self.op_type & OperatorTypes::RIGHT_FENCE ==OperatorTypes::RIGHT_FENCE;
	}

	fn is_fence(&self) -> bool {
		return (self.op_type & (OperatorTypes::LEFT_FENCE | OperatorTypes::RIGHT_FENCE)) != OperatorTypes::NONE;
	}

	fn is_operator_type(&self, op_type: OperatorTypes) -> bool {
		return self.op_type & op_type != OperatorTypes::NONE;
	}

	fn is_plus_or_minus(&self) -> bool {
		return ptr_eq(self, *PLUS) || ptr_eq(self, *MINUS);
	}

	fn is_times(&self) -> bool {
		// IMPLIED_TIMES_CURRENCY chains with other times (so `⁢188,23⁢€` stays flat)
		// but its higher priority still binds before `/`.
		return ptr_eq(self, *IMPLIED_TIMES) ||
			ptr_eq(self, *TIMES_SIGN) ||
			ptr_eq(self, &IMPLIED_TIMES_CURRENCY);
	}

	/// True for infix relations: "=", "<", "≤", ... (priority 260), and "∈", "⊂", ... (priority 240).
	/// Two kinds of operators have the priority of "=" but don't count as relations:
	/// * operators that aren't in the operator dictionary -- nothing is known about them
	/// * vertical bars -- they are often fences ("∥x∥=1"), so they shouldn't be in one mrow with "="
	fn is_relation(&self) -> bool {
		return self.is_infix() &&
			(self.priority == *EQUAL_PRIORITY || self.priority == *ELEMENT_OF_PRIORITY) &&
			!ptr_eq(self, &DEFAULT_OPERATOR_INFO_INFIX) &&
			!RELATIONAL_BARS.iter().any(|bar| ptr_eq(self, *bar));
	}

	/// True if 'self' can follow 'previous_op' in the same mrow (e.g., "a+b-c" and "x<y=z").
	/// Relations with different priorities still nest: "x∈A=B" is "x∈(A=B)".
	fn is_nary(&self, previous_op: &OperatorInfo) -> bool {
		return	ptr_eq(previous_op,self) ||
				(previous_op.is_plus_or_minus() && self.is_plus_or_minus()) ||
				(previous_op.is_times() && self.is_times()) ||
				(previous_op.priority == self.priority && previous_op.is_relation() && self.is_relation());
	}
}

// StackInfo contains all the needed information for deciding shift/reduce during parsing.
// The stack itself is just a Vec of StackInfo (since we only push, pop, and look at the top)
// There are a number of useful functions defined on StackInfo. 
struct StackInfo<'a, 'op>{
	mrow: Element<'a>,			// mrow being built
	op_pair: OperatorPair<'op>,	// last operator placed on stack
	is_operand: bool,			// true if child at end of mrow is an operand (as opposed to an operator)
}

impl fmt::Display for StackInfo<'_, '_> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "StackInfo(op={}/{}, is_operand={}, mrow({}",
				show_invisible_op_char(as_str!(self.op_pair.ch)), self.op_pair.op.priority, self.is_operand,
				if self.mrow.children().is_empty() {")"} else {""})?;
		for child in self.mrow.children() {
			let child = as_element(child);
			write!(f, "{}{}", name(child), if child.following_siblings().is_empty() {")"} else {","})?;
		}
        return Ok( () );
    }
}

impl<'a, 'op:'a> StackInfo<'a, 'op> {
	fn new(doc: Document<'a>) -> StackInfo<'a, 'op> {
		// debug!("  new empty StackInfo");
		let mrow = create_mathml_element(&doc, "mrow") ;
		mrow.set_attribute_value(CHANGED_ATTR, ADDED_ATTR_VALUE);
		return StackInfo{
			mrow,
			op_pair: OperatorPair{ ch: op_ch("\u{E000}"), op: &LEFT_FENCEPOST, _phantom: PhantomData },
			is_operand: false,
		}
	}

	fn with_op<'d>(doc: &'d Document<'a>, node: Element<'a>, op_pair: OperatorPair<'op>) -> StackInfo<'a, 'op> {
		// debug!("  new StackInfo with '{}' and operator {}/{}", name(node), show_invisible_op_char(op_pair.ch), op_pair.op.priority);
		let mrow = create_mathml_element(doc, "mrow");
		mrow.set_attribute_value(CHANGED_ATTR, ADDED_ATTR_VALUE);
		mrow.append_child(node);
		return StackInfo {
			mrow,
			op_pair,
			is_operand: false,
		}
	}

	fn priority(&self) -> usize {
		return self.op_pair.op.priority;
	}

	/// The last child, ignoring empty content unless it was parsed as an operand (e.g., an 'mtr' that has an empty 'mi' in it
	/// instead of an 'mtd'): then what follows needs an operator between them.
	fn last_child_in_mrow(&self) -> Option<Element<'a>> {
		let children = self.mrow.children();
		if self.is_operand {
			return children.last().map(|&child| as_element(child));
		}
		for &child in children.iter().rev() {
			let child = as_element(child);
			if let Some(value) = child.attribute_value(CHANGED_ATTR).as_deref()
				&& value == "empty_content" {
					continue;
				}
			return Some(child);
		}
		return None;
	}

	fn add_child_to_mrow(&mut self, child: Element<'a>, child_op: OperatorPair<'op>) {
		// debug!("  adding '{}' to mrow[{}], operator '{}/{}'",
		// 		element_summary(child), self.mrow.children().len(), show_invisible_op_char(child_op.ch), child_op.op.priority);
		self.mrow.append_child(child);
		if ptr_eq(child_op.op, &ILLEGAL_OPERATOR_INFO) {
			assert!(!self.is_operand); 	// should not have two operands in a row (ok to add whitespace)
			self.is_operand = true;
		} else {
			self.op_pair = child_op;
			self.is_operand = false;
		}
	}

	fn remove_last_operand_from_mrow(&mut self) -> Element<'a> {
		let children = self.mrow.children();
		assert!( !children.is_empty() );
		assert!( self.is_operand || children.len()==1 );		// could be operator that is forced to be interpreted as operand -- eg, bad input like "x+("
		self.is_operand = false;
		let last_operand = as_element(children[children.len()-1]);
		// debug!("  Removing last element '{}' from mrow[{}]",element_summary(last_operand), children.len());
		last_operand.remove_from_parent();
		return last_operand;
	}

}


pub fn create_mathml_element<'a>(doc: &Document<'a>, name: &str) -> Element<'a> {
	return doc.create_element(sxd_document_no_unsafe::QName::with_namespace_uri(
		Some("http://www.w3.org/1998/Math/MathML"),
		name));
}

pub fn is_fence(mo: Element) -> bool {
	return CanonicalizeContext::find_operator(None, mo, None, None, None).is_fence();
}

pub fn is_relational_op(mo: Element) -> bool {
	return CanonicalizeContext::find_operator(None, mo, None, None, None).priority == *EQUAL_PRIORITY;
}

pub fn set_mathml_name(element: Element, new_name: &str) {
	element.set_name(QName::with_namespace_uri(Some("http://www.w3.org/1998/Math/MathML"), new_name));
}

/// Replace 'mathml' in the parent (must exist since this only happens for leaves) with the 'replacements' (new children).
/// This handles adding mrows if needed.
/// 
/// Returns first replacement
pub fn replace_children<'a>(mathml: Element<'a>, replacements: Vec<Element<'a>>) -> Element<'a> {
	let parent = get_parent(mathml);
	let parent_name = name(parent);
	// debug!("\nreplace_children: mathml\n{}", mml_to_string(mathml));
	// debug!("replace_children: parent before replace\n{}", mml_to_string(parent));
	// debug!("{} replacements:\n{}", replacements.len(), replacements.iter().map(|e| mml_to_string(e)).collect::<Vec<String>>().join("\n"));
	if ELEMENTS_WITH_FIXED_NUMBER_OF_CHILDREN.contains(as_str!(parent_name)) ||
	   parent_name == "mmultiscripts" {     // each child acts like the parent has a fixed number of children
		// gather up the preceding/following siblings before mucking with the tree structure (mrow.append_children below)
		let mut new_children = mathml.preceding_siblings();
		let mut following_siblings = mathml.following_siblings();

		// debug!("\nreplace_children: mathml\n{}", mml_to_string(mathml));
		// debug!("replace_children: parent before replace\n{}", mml_to_string(parent));
		// wrap an mrow around the replacements and then replace 'mathml' with that
		let mrow = create_mathml_element(&mathml.document(), "mrow");
		add_attrs(mrow, &replacements[0].attributes());
		mrow.append_children(replacements);
		new_children.push(ChildOfElement::Element(mrow));
		new_children.append(&mut following_siblings);
		parent.replace_children(new_children);
		// debug!("replace_children parent after: parent\n{}", mml_to_string(parent));
		// debug!("replace_children: returned mrow\n{}", mml_to_string(mrow));
		return mrow;
	} else {
		// replace the children of the parent with 'replacements' inserted in place of 'mathml'
		let mut new_children = mathml.preceding_siblings();
		let i_first_new_child = new_children.len();
		let mut replacements = replacements.iter().map(|&el| ChildOfElement::Element(el)).collect::<Vec<ChildOfElement>>();
		new_children.append(&mut replacements);
		new_children.append(&mut mathml.following_siblings());
		parent.replace_children(new_children);
		// debug!("replace_children: (will return child[{}]) parent after replace\n{}", i_first_new_child, mml_to_string(parent));
		return as_element(parent.children()[i_first_new_child]);
	}
}

// returns the presentation element of a "semantics" element
pub fn get_presentation_element(element: Element) -> (usize, Element) {
	assert_eq!(name(element), "semantics");
	let children = element.children();
	if let Some( (i, child) ) = children.iter().enumerate().find(|&(_, &child)|
			// it can only be used if it has exactly one element in it (not text, as in an 'annotation')
			if let Some(encoding) = as_element(child).attribute_value("encoding").as_deref() {
				encoding == "MathML-Presentation" && matches!(as_element(child).children()[..], [ChildOfElement::Element(_)])
			} else {
				false
			}) {
		let presentation_annotation = as_element(*child);
		// debug!("get_presentation_element:\n{}", mml_to_string(presentation_annotation));
		return (i, as_element(presentation_annotation.children()[0]));
	} else {
		return (0, as_element(children[0]));
	}
}

/// Canonicalize does several things:
/// 1. cleans up the tree so all extra white space is removed (should only have element and text nodes)
/// 2. normalize the characters
/// 3. clean up "bad" MathML based on known output from some converters (TODO: still a work in progress)
/// 4. the tree is "parsed" based on the mo (priority)/mi/mn's in an mrow
///    *  this adds mrows and some invisible operators (implied times, function app, ...)
///    * extra mrows are removed
///    * implicit mrows are turned into explicit mrows (e.g, there will be a single child of 'math')
///
/// Canonicalize is pretty conservative in adding new mrows and won't do it if:
/// * there is an intent attr
/// * if the mrow starts and ends with a fence (e.g, French open interval "]0,1[")
///
/// An mrow is never deleted unless it is redundant.
/// 
/// Whitespace handling:
/// Whitespace complicates parsing and also pattern matching (e.g., is it a mixed number which tests for a number preceding a fraction)
/// The first attempt which mostly worked was to shove whitespace into adjacent mi/mn/mtext. That has a problem with distinguish different uses for whitespace
/// The second attempt was to leave it in the parse and make it an mo when appropriate, but there were some cases where it should be prefix and wasn't caught
/// The third attempt (and the current one) is to make it an attribute on adjacent elements.
///   This preserves the data-width attr (with new name) added in the second attempt that helps resolve whether something is tweaking, a real space, or an omission.
///   It adds data-previous-space-width/data-following-space-width with values to indicate with the space was on the left or right (typically it placed on the previous token because that's easier)
/// Parse the children of `mrow` as if they had been written in one mrow (e.g., the cells of a row of a system of equations
/// that intent put into one mrow), so that the operators group them (e.g., `x - 3y = 5` becomes `(x - 3y) = 5`).
/// The children have already been canonicalized. Returns the parsed element (which might not be `mrow`).
pub fn parse_mrow_children(mrow: Element) -> Result<Element> {
	return CanonicalizeContext::new().canonicalize_mrows_in_mrow(mrow);
}

pub fn canonicalize(mathml: Element) -> Result<Element> {
	let context = CanonicalizeContext::new();
	return context.canonicalize(mathml);
}

#[derive(Debug, PartialEq)]
enum FunctionNameCertainty {
	True,
	Maybe,
	False
}


static ELEMENTS_WITH_ONE_CHILD: phf::Set<&str> = phf_set! {
	"math", "msqrt", "merror", "mpadded", "mphantom", "menclose", "mtd", "mscarry"
};

static ELEMENTS_WITH_FIXED_NUMBER_OF_CHILDREN: phf::Set<&str> = phf_set! {
	"mfrac", "mroot", "msub", "msup", "msubsup","munder", "mover", "munderover"
};

/// The children of these elements are a row (an mrow or an inferred mrow), so two of them can be merged into one.
/// Anywhere else, what a child means depends on its position (e.g., scripts, fractions, table rows, and elementary math).
static ELEMENTS_WITH_ROW_OF_CHILDREN: phf::Set<&str> = phf_set! {
	"math", "mrow", "mstyle", "mpadded", "mphantom", "merror", "menclose", "msqrt", "mtd",
};

static EMPTY_ELEMENTS: phf::Set<&str> = phf_set! {
	"mspace", "none", "mprescripts", "mglyph", "malignmark", "maligngroup", "msline",
};

// turns out Roman Numerals tests aren't needed, but we do want to block VII from being a chemical match
// two cases because we don't want to have a match for 'Cl', etc.
static UPPER_ROMAN_NUMERAL: Lazy<Regex> = lazy_regex!(r"^M{0,3}(CM|CD|D?C{0,3})(XC|XL|L?X{0,3})(IX|IV|V?I{0,3})$");
static LOWER_ROMAN_NUMERAL: Lazy<Regex> = lazy_regex!(r"^m{0,3}(cm|cd|d?c{0,3})(xc|xl|l?x{0,3})(ix|iv|v?i{0,3})$");


/// U+066B and U+066C are only used as marks in numbers, so they are recognized in every language
const ARABIC_DECIMAL_SEPARATOR: char = '\u{066B}';
const ARABIC_BLOCK_SEPARATOR: char = '\u{066C}';

/// How numbers are written, based on the preferences "DecimalSeparators", "BlockSeparators", and "DigitGrouping"
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NumberStyle {
	decimal_separators: String,
	block_separators: String,
	grouping: DigitGrouping,
}

impl NumberStyle {
	pub fn from_prefs() -> NumberStyle {
		let pref_manager = crate::prefs::PreferenceManager::get();
		let pref_manager = pref_manager.borrow();
		return NumberStyle {
			decimal_separators: pref_manager.pref_to_string("DecimalSeparators"),
			block_separators: pref_manager.pref_to_string("BlockSeparators"),
			grouping: pref_manager.digit_grouping(),
		};
	}

	/// Returns the number `text` with the marks that the speech rules expect ("DecimalSeparators" and "BlockSeparators").
	/// The marks are only changed if `text` can't be a number in this style but is one in the style that swaps '.' and ','.
	/// For example, if ',' is the decimal mark, "2.5" and "1,234.5" are changed to "2,5" and "1.234,5", but "1.234" isn't changed.
	/// The number of characters doesn't change.
	pub fn normalize(&self, text: &str) -> String {
		if text.contains([ARABIC_DECIMAL_SEPARATOR, ARABIC_BLOCK_SEPARATOR]) {
			// A voice that can say Arabic or Persian digits knows their decimal mark, so it is only changed for other digits.
			let has_ascii_digits = text.contains(|ch: char| ch.is_ascii_digit());
			return text.chars().map(|ch| match ch {
				ARABIC_DECIMAL_SEPARATOR if has_ascii_digits => self.decimal_separators.chars().next().unwrap_or(ch),
				ARABIC_BLOCK_SEPARATOR => self.block_separators.chars().next().unwrap_or(ch),
				_ => ch,
			}).collect();
		}

		let (decimal, block) = match (self.decimal_separators.contains('.'), self.decimal_separators.contains(',')) {
			(true, false) => ('.', ','),
			(false, true) => (',', '.'),
			_ => return text.to_string(),		// both are decimal marks, so there is nothing to change
		};
		let n_decimal = text.matches(decimal).count();
		let n_block = text.matches(block).count();
		let is_other_style = match (n_decimal, n_block) {
			(0, 1) => !text.ends_with(block) && !self.is_digit_groups(text, block),	// "2.5"
			(0, _) => false,
			(1, 0) => false,
			(_, 0) => self.is_digit_groups(text, decimal),							// "1,234,567"
			(_, _) => n_block == 1 && text.rfind(block) > text.rfind(decimal),		// "1,234.5"
		};
		if !is_other_style {
			return text.to_string();
		}
		return text.chars().map(|ch| if ch == decimal {block} else if ch == block {decimal} else {ch}).collect();
	}

	/// True if the number `text` has a decimal mark, even if it is one from another style (see `normalize`)
	fn has_decimal_mark(&self, text: &str) -> bool {
		return self.normalize(text).contains(|ch| ch == ARABIC_DECIMAL_SEPARATOR || self.decimal_separators.contains(ch));
	}

	/// True if `mark` separates `text` into groups of digits: threes, or the groups that `grouping` allows.
	/// The first group can be shorter, but it doesn't start with 0.
	fn is_digit_groups(&self, text: &str, mark: char) -> bool {
		let groups = text.trim_start_matches(['+', '-', '−']).split(mark).collect::<Vec<&str>>();
		if groups.len() < 2 || groups[0].starts_with('0') || !groups.iter().all(|group| group.chars().all(char::is_alphanumeric)) {
			return false;
		}
		let lengths = groups.iter().map(|group| group.chars().count()).collect::<Vec<usize>>();
		let (first, last) = (lengths[0], lengths[lengths.len()-1]);
		let is_groups_of = |size: usize| (1..=size).contains(&first) && lengths[1..].iter().all(|&length| length == size);
		return is_groups_of(3) || match self.grouping {
			DigitGrouping::Threes => false,
			DigitGrouping::Indian => (1..=2).contains(&first) && last == 3 && lengths[1..lengths.len()-1].iter().all(|&length| length == 2),
			// '.' before four digits is almost certainly a decimal mark (e.g., "3.1416") even if '.' should separate groups
			DigitGrouping::Fours => is_groups_of(4) && !(mark == '.' && lengths.len() == 2),
		};
	}

	/// True if `text` is a number whose digits are in groups (see `is_digit_groups`) before an optional decimal mark
	fn is_grouped_number(&self, text: &str) -> bool {
		let is_decimal_mark = |ch| ch == ARABIC_DECIMAL_SEPARATOR || self.decimal_separators.contains(ch);
		let (integer, fraction) = text.split_once(is_decimal_mark).unwrap_or((text, ""));
		let Some(mark) = integer.chars().find(|&ch| ch == ARABIC_BLOCK_SEPARATOR || self.block_separators.contains(ch)) else {
			return false;
		};
		return integer.chars().all(|ch| ch == mark || ch.is_numeric()) && self.is_digit_groups(integer, mark) &&
			   fraction.chars().all(char::is_numeric);
	}
}

struct CanonicalizeContextPatterns {
	style: NumberStyle,
	decimal_separator: Regex,
	block_separator: Regex,
	digit_only_decimal_number: Regex,
	block_3digit_pattern: Regex,
	block_3_5digit_pattern: Regex,
	block_4digit_hex_pattern: Regex,
	block_1digit_pattern: Regex,		// used when converter puts each digit into a single mn
}

impl CanonicalizeContextPatterns {
	fn new(style: NumberStyle) -> CanonicalizeContextPatterns {
		let block_separator_pref = &format!("{}{}", style.block_separators, ARABIC_BLOCK_SEPARATOR);
		let decimal_separator_pref = &format!("{}{}", style.decimal_separators, ARABIC_DECIMAL_SEPARATOR);
		let block_separator = Regex::new(&format!("[{}]", regex::escape(block_separator_pref))).unwrap();
		let decimal_separator = Regex::new(&format!("[{}]", regex::escape(decimal_separator_pref))).unwrap();
		// allows just "." and also matches an empty string, but those are ruled out elsewhere
		let digit_only_decimal_number = Regex::new(&format!(r"^\d*[{}]?\d*$", regex::escape(decimal_separator_pref))).unwrap();
		let block_3digit_pattern = get_number_pattern_regex(block_separator_pref, decimal_separator_pref, 3, 3);
		let block_3_5digit_pattern = get_number_pattern_regex(block_separator_pref, decimal_separator_pref, 3, 5);
		// Note: on en.wikipedia.org/wiki/Decimal_separator, show '3.14159 26535 89793 23846'
		let block_4digit_hex_pattern =  Regex::new(r"^[0-9a-fA-F]{4}([ \u00A0\u202F][0-9a-fA-F]{4})*$").unwrap();
		let block_1digit_pattern =  Regex::new(r"^((\d(\uFFFF\d)?)(\d([, \u00A0\u202F\u066C]\d){2})*)?([\.\u066B](\d(\uFFFF\d)*)?)?$").unwrap();

		return CanonicalizeContextPatterns {
			style,
			block_separator,
			decimal_separator,
			digit_only_decimal_number,
			block_3digit_pattern,
			block_3_5digit_pattern,
			block_4digit_hex_pattern,
			block_1digit_pattern
		};

		
		fn get_number_pattern_regex(block_separator: &str, decimal_separator: &str, n_sep_before: usize, n_sep_after: usize) -> Regex {
			// the following is a generalization of a regex like ^(\d*|\d{1,3}([, ]?\d{3})*)(\.(\d*|(\d{3}[, ])*\d{1,3}))?$
			// that matches something like '1 234.567 8' and '1,234.', but not '1,234.12,34
			return Regex::new(&format!(r"^(\d*|\d{{1,{}}}([{}]?\d{{{}}})*)([{}](\d*|(\d{{{}}}[{}])*\d{{1,{}}}))?$",
							n_sep_before, regex::escape(block_separator), n_sep_before, regex::escape(decimal_separator),
							n_sep_after, regex::escape(block_separator), n_sep_after) ).unwrap();
		}
	}

	/// True if `text` looks like a number ("\u{FFFF}" is between digits that came from adjacent 'mn's)
	fn is_number_text(&self, text: &str) -> bool {
		return self.digit_only_decimal_number.is_match(text) ||
			   self.block_3digit_pattern.is_match(text) ||
			   self.block_3_5digit_pattern.is_match(text) ||
			   self.block_4digit_hex_pattern.is_match(text) ||
			   self.style.is_grouped_number(text) ||
			   ( (text.chars().count() > 5 || self.decimal_separator.is_match(text)) &&
				 self.block_1digit_pattern.is_match(text) );
	}
}

/// Profiling showed that creating new contexts was very time consuming because creating the RegExs is very expensive
/// Profiling set_mathml (which does the canonicalization) spends 65% of the time in Regex::new, of which half of it is spent in this initialization.
struct CanonicalizeContextPatternsCache {
	patterns: Rc<CanonicalizeContextPatterns>,
}

thread_local!{
    static PATTERN_CACHE: RefCell<CanonicalizeContextPatternsCache> = RefCell::new(CanonicalizeContextPatternsCache::new());
}

impl CanonicalizeContextPatternsCache {
	fn new() -> CanonicalizeContextPatternsCache {
		return CanonicalizeContextPatternsCache {
			patterns: Rc::new( CanonicalizeContextPatterns::new(NumberStyle::from_prefs()) ),
		}
	}

	fn get() -> Rc<CanonicalizeContextPatterns> {
		return PATTERN_CACHE.with( |cache| {
			let mut cache = cache.borrow_mut();
			let style = NumberStyle::from_prefs();
			if style != cache.patterns.style {
				// update the cache
				cache.patterns = Rc::new( CanonicalizeContextPatterns::new(style) );
			}
			return cache.patterns.clone();
		})
	}
}

/// The accents and the letters KaTeX splits (they include the ones Temml splits), each written as the letter without the accent followed by the letter with it
const ACCENTED_LETTERS: &[(char, &str)] = &[
	('ˋ', "AÀ EÈ IÌ OÒ UÙ aà eè iì oò uù ÜǛ üǜ NǸ nǹ ĒḔ ēḕ ŌṐ ōṑ WẀ wẁ ÂẦ âầ ĂẰ ăằ ÊỀ êề ÔỒ ôồ YỲ yỳ αὰ εὲ \
		  ηὴ ιὶ οὸ υὺ ωὼ ϊῒ ϋῢ ΥῪ ΩῺ"),
	('ˊ', "AÁ EÉ IÍ OÓ UÚ YÝ aá eé ií oó uú yý CĆ cć LĹ lĺ NŃ nń RŔ rŕ SŚ sś ZŹ zź ÜǗ üǘ GǴ gǵ ÅǺ åǻ ΥΎ ΩΏ \
		  ϊΐ αά εέ ηή ιί ϋΰ οό υύ ωώ ÇḈ çḉ ĒḖ ēḗ ÏḮ ïḯ KḰ kḱ MḾ mḿ ÕṌ õṍ ŌṒ ōṓ PṔ pṕ ŨṸ ũṹ WẂ wẃ ÂẤ âấ ĂẮ \
		  ăắ ÊẾ êế ÔỐ ôố"),
	('ˆ', "AÂ EÊ IÎ OÔ UÛ aâ eê iî oô uû CĈ cĉ GĜ gĝ HĤ hĥ JĴ jĵ SŜ sŝ WŴ wŵ YŶ yŷ ZẐ zẑ"),
	('˜', "AÃ NÑ OÕ aã nñ oõ IĨ iĩ UŨ uũ VṼ vṽ ÂẪ âẫ ĂẴ ăẵ EẼ eẽ ÊỄ êễ ÔỖ ôỗ YỸ yỹ"),
	('¨', "AÄ EË IÏ OÖ UÜ aä eë iï oö uü yÿ YŸ ΥΫ ιϊ υϋ HḦ hḧ ÕṎ õṏ ŪṺ ūṻ WẄ wẅ XẌ xẍ tẗ"),
	('˚', "AÅ aå UŮ uů wẘ yẙ"),
	('¸', "CÇ cç GĢ gģ KĶ kķ LĻ lļ NŅ nņ RŖ rŗ SŞ sş TŢ tţ EȨ eȩ DḐ dḑ HḨ hḩ"),
	('ˉ', "AĀ aā EĒ eē IĪ iī OŌ oō UŪ uū ÜǕ üǖ ÄǞ äǟ ȦǠ ȧǡ ÖȪ öȫ ÕȬ õȭ ȮȰ ȯȱ YȲ yȳ GḠ gḡ αᾱ ιῑ υῡ ΥῩ"),
	('˘', "AĂ aă EĔ eĕ GĞ gğ IĬ iĭ OŎ oŏ UŬ uŭ ȨḜ ȩḝ αᾰ ιῐ υῠ ΥῨ"),
	('˙', "CĊ cċ EĖ eė GĠ gġ Iİ ZŻ zż AȦ aȧ OȮ oȯ BḂ bḃ DḊ dḋ FḞ fḟ HḢ hḣ MṀ mṁ NṄ nṅ PṖ pṗ RṘ rṙ SṠ sṡ ŚṤ \
		  śṥ ŠṦ šṧ TṪ tṫ WẆ wẇ XẊ xẋ YẎ yẏ"),
	('ˇ', "CČ cč DĎ dď EĚ eě LĽ lľ NŇ nň RŘ rř SŠ sš TŤ tť ZŽ zž AǍ aǎ IǏ iǐ OǑ oǒ UǓ uǔ ÜǙ üǚ GǦ gǧ KǨ kǩ \
		  jǰ HȞ hȟ"),
	('˝', "OŐ oő UŰ uű"),
];

/// Put `letter` and `accent` together (e.g., 'e' and 'ˊ' become 'é'). `accent` can be a spacing or a combining character.
/// Returns `None` if there is no such letter in `ACCENTED_LETTERS`.
fn add_accent(letter: char, accent: char) -> Option<char> {
	let accent = match accent {
		'\u{0300}' => 'ˋ',
		'\u{0301}' => 'ˊ',
		'\u{0302}' => 'ˆ',
		'\u{0303}' | '~' => '˜',
		'\u{0304}' => 'ˉ',
		'\u{0306}' => '˘',
		'\u{0307}' => '˙',
		'\u{0308}' => '¨',
		'\u{030A}' => '˚',
		'\u{030B}' => '˝',
		'\u{030C}' => 'ˇ',
		'\u{0327}' => '¸',
		_ => accent,
	};
	let (_, letters) = ACCENTED_LETTERS.iter().find(|(ch, _)| *ch == accent)?;
	return letters.split_ascii_whitespace()
			.find_map(|pair| pair.strip_prefix(letter))
			.and_then(|accented| accented.chars().next());
}

/// Replace the letters in `text` that are followed by combining accents with the single characters for them
/// (Temml writes the "é" of `\text{caf\'e}` as "e" and U+0301). Those that don't have one (e.g., "x̄") are left alone.
fn compose_accented_letters(text: &str) -> String {
	let mut composed = String::with_capacity(text.len());
	for ch in text.chars() {
		if ('\u{0300}'..='\u{0327}').contains(&ch) &&
		   let Some(letter) = composed.chars().next_back().and_then(|letter| add_accent(letter, ch)) {
			composed.pop();
			composed.push(letter);
		} else {
			composed.push(ch);
		}
	}
	return composed;
}

/// The program that generated the MathML, as far as its markers tell (see [`CanonicalizeContext::detect_converter`]).
/// Some cleanups are only safe when the MathML comes from the converter that writes that pattern.
#[derive(Debug, Clone, Copy, PartialEq)]
enum ConversionSoftware {
	Unknown,
	MathJax,
	Temml,
	KaTeX,
}

struct CanonicalizeContext {
	patterns: Rc<CanonicalizeContextPatterns>,
	/// Set at the start of `canonicalize` (see [`CanonicalizeContext::detect_converter`])
	converter: std::cell::Cell<ConversionSoftware>,
	/// Set by `clean_mathml` when it sees an `mstack` or `mlongdiv`, so the elementary math pass only walks the tree if it is needed
	has_elem_math: std::cell::Cell<bool>,
	/// "/" can mean "such that" (e.g., {x / x ∈ ℕ}) -- only in Spanish, Portuguese, and French or when the braille code is CMU
	slash_can_be_such_that: bool,
	/// Set just before canonicalizing an mrow that follows a "{" (e.g., `<mo>{</mo><mrow>x / x ∈ ℕ</mrow><mo>}</mo>`);
	/// read and cleared when that mrow is parsed (see `is_such_that_slash`)
	next_mrow_is_braced: std::cell::Cell<bool>,
}


impl CanonicalizeContext {
	fn new() -> CanonicalizeContext {
		let slash_can_be_such_that = {
			let pref_manager = crate::prefs::PreferenceManager::get();
			let pref_manager = pref_manager.borrow();
			let language = pref_manager.speech_language();     // with "Language: Auto", this is "LanguageAuto"
			language.starts_with("es") || language.starts_with("pt") || language.starts_with("fr") ||
				pref_manager.pref_to_string("BrailleCode") == "CMU"
		};
		return CanonicalizeContext {
			patterns: CanonicalizeContextPatternsCache::get(),
			converter: std::cell::Cell::new(ConversionSoftware::Unknown),
			has_elem_math: std::cell::Cell::new(false),
			slash_can_be_such_that,
			next_mrow_is_braced: std::cell::Cell::new(false),
		};
	}

	fn canonicalize<'a>(&self, mut mathml: Element<'a>) -> Result<Element<'a>> {
		// debug!("MathML before canonicalize:\n{}", mml_to_string(mathml));
	
		if name(mathml) != "math" {
			// debug!("Didn't start with <math> element -- attempting repair");
			let math_element = create_mathml_element(&mathml.document(), "math");
			math_element.set_attribute_value(CHANGED_ATTR, ADDED_ATTR_VALUE);
			math_element.append_child(mathml);
			let root = math_element.document().root();
			root.clear_children();
			root.append_child(math_element);
			mathml = root.children()[0].element().unwrap();
		}
		if CanonicalizeContext::has_tex_annotation(mathml) {
			CanonicalizeContext::repair_function_name_scripts(mathml, 0);
		}
		CanonicalizeContext::assure_mathml(mathml, 0)?;
		self.converter.set(CanonicalizeContext::detect_converter(mathml));
		if matches!(self.converter.get(), ConversionSoftware::KaTeX | ConversionSoftware::Temml) {
			CanonicalizeContext::repair_accented_letters(mathml);
		}
		if self.converter.get() == ConversionSoftware::KaTeX {
			CanonicalizeContext::join_katex_words(mathml);
		}
		let mathml = self.clean_mathml(mathml).unwrap();	// 'math' is never removed
		self.assure_nary_tag_has_one_child(mathml);
		// debug!("Not chemistry -- retry:\n{}", mml_to_string(mathml));
		let mut converted_mathml = self.canonicalize_mrows(mathml)
				.with_context(|| format!("while processing\n{}", mml_to_string(mathml)))?;
		// debug!("canonicalize before canonicalize_mrows:\n{}", mml_to_string(converted_mathml));
		crate::interface::assure_depth(converted_mathml, crate::interface::MAX_CANONICAL_DEPTH)?;		// before anything else is done with it
		if !crate::chemistry::scan_and_mark_chemistry(converted_mathml) {
			self.assure_nary_tag_has_one_child(converted_mathml);
			converted_mathml = self.canonicalize_mrows(mathml)
				.with_context(|| format!("while processing\n{}", mml_to_string(mathml)))?;
		}
		if self.has_elem_math.get() {
			converted_mathml = Self::normalize_elem_math(converted_mathml)?;
		}
		crate::interface::assure_depth(converted_mathml, crate::interface::MAX_CANONICAL_DEPTH)?;		// the second parse and elementary math can add levels
		if mark_likely_unit_leaves(converted_mathml) {
			confirm_likely_units(converted_mathml);
		}
		debug!("\nMathML after canonicalize:\n{}", mml_to_string(converted_mathml));
		return Ok(converted_mathml);
	}

	/// Push property-only `:unit` from a container down to `mi`/`mtext` leaves (not into scripts).
	fn propagate_unit_intent(mathml: Element) {
		let intent_attr = mathml.attribute_value(INTENT_ATTR);
		let Some(intent) = intent_attr.as_deref() else {
			return;
		};
		if is_leaf(mathml) || !intent_is_property_only(intent) || !has_intent(mathml, ":unit") {
			return;
		}
		propagate_unit_intent_into(mathml);

		fn propagate_unit_intent_into(mathml: Element) {
			match as_str!(name(mathml)) {
				"mi" | "mtext" => add_unit_property(mathml),
				"mrow" | "mstyle" | "mpadded" | "mfrac" => {
					for child in mathml.children() {
						propagate_unit_intent_into(as_element(child));
					}
				},
				"msub" | "msup" | "msubsup" | "munder" | "mover" | "munderover" => {
					if let Some(base) = mathml.children().first() {
						propagate_unit_intent_into(as_element(*base));
					}
				},
				_ => {},
			}
		}
	}
		
	/// Make sure there is exactly one child
	fn assure_nary_tag_has_one_child(&self, mathml: Element) {
		let children = mathml.children();
		if !ELEMENTS_WITH_ONE_CHILD.contains(as_str!(name(mathml))) {
			return;
		}

		if children.is_empty() {
			// make sure there is content
			let child = CanonicalizeContext::create_empty_element(&mathml.document());
			mathml.append_child(child);
		} else if children.len() > 1 {
			// wrap the children in an mrow
			let mrow = create_mathml_element(&mathml.document(), "mrow");
			mrow.set_attribute_value(CHANGED_ATTR, ADDED_ATTR_VALUE);
			mrow.append_children(children);
			mathml.replace_children(vec![ChildOfElement::Element(mrow)]);
		}
	}

	/// True if `math` has a TeX annotation (`math/semantics/annotation[@encoding='application/x-tex']`), as KaTeX writes.
	/// This runs before `assure_mathml` has checked the depth, so it doesn't walk the tree (`detect_converter` does).
	fn has_tex_annotation(math: Element) -> bool {
		return math.children().iter()
			.filter_map(|child| child.element())
			.filter(|child| name(*child) == "semantics")
			.flat_map(|semantics| semantics.children())
			.filter_map(|child| child.element())
			.any(|child| name(child) == "annotation" &&
						 child.attribute_value("encoding").is_some_and(|encoding| encoding == "application/x-tex"));
	}

	/// KaTeX writes a function name in a script ("T_{\max}") as an msub or msup with three children: the base, the name,
	/// and U+2061. Put the name and U+2061 into an mrow so that the element is valid MathML.
	/// This runs before `assure_mathml`, so it stops at the depth that `assure_mathml` rejects (with an error) rather than
	/// overflow the stack.
	fn repair_function_name_scripts(mathml: Element, depth: usize) {
		if depth > crate::interface::MAX_DEPTH {
			return;
		}
		let children = mathml.children();
		if matches!(as_str!(name(mathml)), "msub" | "msup") && children.len() == 3 &&
		   let Some(last) = children[2].element() &&
		   name(last) == "mo" && as_str!(as_text(last)) == "\u{2061}" {
			let script = create_mathml_element(&mathml.document(), "mrow");
			script.set_attribute_value(CHANGED_ATTR, ADDED_ATTR_VALUE);
			script.append_children(children[1..].to_vec());
			mathml.replace_children(vec![children[0], ChildOfElement::Element(script)]);
		}
		for child in mathml.children() {
			if let Some(child) = child.element() {
				CanonicalizeContext::repair_function_name_scripts(child, depth + 1);
			}
		}
	}

	/// Return an error if some element is not MathML (only look at first child of <semantics>) or if it has the wrong number of children
	fn assure_mathml(mathml: Element, depth: usize) -> Result<()> {
		if depth > crate::interface::MAX_DEPTH {
			bail!("MathML is too deeply nested to process");
		}
		let n_children = mathml.children().len();
		let element_name = as_str!(name(mathml));
		if is_leaf(mathml) {
			if EMPTY_ELEMENTS.contains(element_name) {
				if n_children != 0 {
					bail!("{} should only have one child:\n{}", element_name, mml_to_string(mathml));
				}
			} else if element_name == "annotation" {
				bail!("'annotation' element is not child of 'semantics' element");
			} else if (n_children == 1 && mathml.children()[0].text().is_some()) || n_children == 0 {  // allow empty children such as mtext
				return Ok( () );
			} else {
				bail!("Not a valid MathML leaf element:\n{}", mml_to_string(mathml));
			};
		}

		if ELEMENTS_WITH_FIXED_NUMBER_OF_CHILDREN.contains(element_name) {
			match element_name {
				"munderover" | "msubsup" => if n_children != 3 {
					bail!("{} should have 3 children:\n{}", element_name, mml_to_string(mathml));
				},
				_ => if n_children != 2 {
					bail!("{} should have 2 children:\n{}", element_name, mml_to_string(mathml));
				},
			}
		} else if matches!(element_name, "mtd" | "mtr" | "mlabeledtr")  {
			let parent_name = name(get_parent(mathml));
			if (element_name == "mtr" || element_name == "mlabeledtr") && parent_name != "mtable" {
				bail!("Illegal MathML: {} is not a child of mtable. Parent is {}", element_name, mml_to_string(get_parent(mathml)));
			} else if element_name == "mtd" && !(parent_name == "mtr" || parent_name == "mlabeledtr") {
				bail!("Illegal MathML: mtd is not a child of {}. Parent is {}", parent_name, mml_to_string(get_parent(mathml)));
			}
		}
		else if element_name == "mmultiscripts" {
			let n_mprescripts = mathml.children().iter()
					.filter(|&&child| name(as_element(child)) == "mprescripts")
					.count();
			if n_mprescripts > 1 {
				bail!("{} has more than one mprescripts:\n{}", element_name, mml_to_string(mathml));
			}
			// expected: base, postscript pairs [, mprescripts, prescript pairs]; <none/> is the way to skip a script
			let i_mprescripts = mathml.children().iter()
					.position(|&child| name(as_element(child)) == "mprescripts")
					.unwrap_or(n_children);
			let n_postscripts = i_mprescripts.saturating_sub(1);
			let n_prescripts = n_children.saturating_sub(i_mprescripts + 1);
			if i_mprescripts == 0 ||	// no base
			   !n_postscripts.is_multiple_of(2) || !n_prescripts.is_multiple_of(2) {
				bail!("{} has the wrong number of children:\n{}", element_name, mml_to_string(mathml));
			}
		} else if element_name == "mlongdiv" {
			if n_children < 3 {
				bail!("{} should have at least 3 children:\n{}", element_name, mml_to_string(mathml));
			}
		} else if element_name == "semantics" {
			let children = mathml.children();
			if children.is_empty() {
				return Ok( () );
			} else {
				let (i_presentation, presentation_element) = get_presentation_element(mathml);
				// make sure only 'annotation' and 'annotation-xml' elements are children of the non-presentation element
				for (i, child) in children.iter().enumerate() {
					if i != i_presentation {
						let child = as_element(*child);
						if name(child)!="annotation" && name(child)!="annotation-xml" {
							bail!("Illegal MathML: {} is child of 'semantic'", name(child));
						}
					}
				}
				return CanonicalizeContext::assure_mathml(presentation_element, depth + 1);
			}
		} else if !IsNode::is_mathml(mathml) {
			if element_name == "annotation-xml" {
				bail!("'annotation-xml' element is not child of 'semantics' element");
			} else {
				bail!("'{}' is not a valid MathML element", element_name);
			}
		}

		// valid MathML element and not a leaf -- check the children
		for child in mathml.children() {
			CanonicalizeContext::assure_mathml( as_element(child), depth + 1)?;
		}
		return Ok( () );
	}

	fn make_empty_element(mathml: Element) -> Element {
		set_mathml_name(mathml, "mtext");
		mathml.clear_children();
		mathml.set_text("\u{00A0}");
		mathml.set_attribute_value("data-changed", "empty_content");
		mathml.set_attribute_value("data-width", "0");
		return mathml;
	}
	
	fn create_empty_element<'a>(doc: &Document<'a>) -> Element<'a> {
		let mtext = create_mathml_element(doc, "mtext");
		mtext.set_text("\u{00A0}");
		mtext.set_attribute_value("data-added", "missing-content");
		mtext.set_attribute_value("data-width", "0");
		return mtext;
	}
	
	fn is_empty_element(el: Element) -> bool {
		return (is_leaf(el) && as_text(el).trim().is_empty()) ||
			   (name(el) == "mrow" && el.children().is_empty() && el.attribute(INTENT_ATTR).is_none());
	}

	/// Temml puts numbers separated by commas without spaces into one `mn` (e.g., "[0,1]" or "x_{1,2}"); MathJax and KaTeX
	/// write separate `mn`s with `<mo>,</mo>` between them. This isn't gated on the converter: Temml usually leaves no
	/// marker (see [`Self::detect_converter`]), and hand-written MathML or other converters might do the same.
	/// If `text` is such a list, not a number with digit-group separators (e.g., "1,000"), return its numbers.
	/// When "," is the decimal separator, `text` is left alone, and so is a number in elementary math.
	/// Two numbers (e.g., "0,1") might be a number with a decimal comma (from another locale), so they are only split
	/// when `is_list_context` (see [`Self::is_number_list_context`]).
	fn split_number_list<'t>(&self, mn: Element, text: &'t str, is_list_context: bool) -> Option<Vec<&'t str>> {
		if !text.contains(',') || self.patterns.decimal_separator.is_match(",") || self.patterns.is_number_text(text) {
			return None;
		}
		let numbers = text.split(',').collect::<Vec<&str>>();
		if (numbers.len() == 2 && !is_list_context) ||
		   !numbers.iter().all(|number| number.chars().any(|ch| ch.is_ascii_digit()) &&
										 self.patterns.digit_only_decimal_number.is_match(number)) {
			return None;
		}
		return if Self::is_in_elem_math(mn) {None} else {Some(numbers)};
	}

	/// True if `el` is inside of an `mstack` or `mlongdiv`
	fn is_in_elem_math(el: Element) -> bool {
		return std::iter::successors(el.parent().and_then(|parent| parent.element()),
									 |el| el.parent().and_then(|parent| parent.element()))
						.any(|el| matches!(as_str!(name(el)), "mstack" | "mlongdiv"));
	}

	/// True if an `mn` with commas in it (see [`Self::split_number_list`]) is likely a list of numbers because of where it is:
	/// in a script (e.g., "x_{1,2}"), next to a comma (e.g., "x = 1,2, ..., 10"), or alone in parentheses or brackets
	/// (e.g., "[0,1]" or "(-3,2)"). `previous` is the element before it (skipping a minus sign) and `next` the one after it.
	fn is_number_list_context(is_script: bool, previous: Option<Element>, next: Option<Element>) -> bool {
		let is_mo = |el: Option<Element>, chars: &str| el.is_some_and(|el| name(el) == "mo" && {
			let text = as_text(el);
			let mut text_chars = as_str!(text).chars();
			matches!((text_chars.next(), text_chars.next()), (Some(ch), None) if chars.contains(ch))
		});
		return is_script || is_mo(previous, ",") || is_mo(next, ",") ||
			   (is_mo(previous, "([{⟨") && is_mo(next, ")]}⟩"));
	}

	/// The `mn`s and commas of a list of numbers (see [`Self::split_number_list`]).
	fn number_list_elements<'a>(doc: &Document<'a>, numbers: &[&str]) -> Vec<Element<'a>> {
		let mut elements = Vec::with_capacity(2*numbers.len());
		for (i, number) in numbers.iter().enumerate() {
			if i > 0 {
				let comma = create_mathml_element(doc, "mo");
				comma.set_text(",");
				elements.push(comma);
			}
			let mn = create_mathml_element(doc, "mn");
			mn.set_text(number);
			elements.push(mn);
		}
		return elements;
	}

	/// Guess which program generated `mathml` from the markers it leaves:
	/// * MathJax puts `data-mjx-...` attributes on elements (e.g., `data-mjx-texclass`)
	/// * Temml puts `class="tml-..."` on some elements (not on every expression) and `class="wbk-..."` on accents
	/// * KaTeX writes no attributes of its own, but it puts the TeX source in `<annotation encoding="application/x-tex">`.
	///   Temml (when asked to) and LaTeXML do that too, so this is a guess: it is KaTeX if no other converter's marker is found.
	fn detect_converter(mathml: Element) -> ConversionSoftware {
		let mut has_tex_annotation = false;
		return match find_markers(mathml, &mut has_tex_annotation) {
			Some(converter) => converter,
			None if has_tex_annotation => ConversionSoftware::KaTeX,
			None => ConversionSoftware::Unknown,
		};

		fn find_markers(element: Element, has_tex_annotation: &mut bool) -> Option<ConversionSoftware> {
			for attr in element.attributes() {
				let attr_name = attr.name();
				let attr_name = as_qname!(attr_name).local_part();
				if attr_name.starts_with("data-mjx-") {
					return Some(ConversionSoftware::MathJax);
				}
				if attr_name == "class" && as_str!(attr.value()).split_whitespace().any(|class| class.starts_with("tml-") || class.starts_with("wbk-")) {
					return Some(ConversionSoftware::Temml);
				}
			}
			if name(element) == "annotation" &&
			   element.attribute_value("encoding").is_some_and(|encoding| encoding == "application/x-tex") {
				*has_tex_annotation = true;
			}
			return element.children().iter()
					.filter_map(|child| child.element())
					.find_map(|child| find_markers(child, has_tex_annotation));
		}
	}

	/// KaTeX splits the accented letters in text into a letter and an accent: `\text{café}` is `<mtext>caf</mtext>` followed by
	/// `<mover accent="true"><mtext>e</mtext><mo>ˊ</mo></mover>`. Letters with two accents ("ấ") are nested `mover`s.
	/// Temml only does this for some accent commands in text (e.g., `\'{\i}` and `\r{A}`).
	/// Put the letter back together and join it with the text next to it so that the word is one `mtext`.
	///
	/// This only looks at an `mtext` base: in math, "é" and `\acute{e}` are the same MathML, and the accent is likely part of the notation.
	/// (`\AA` in math is the same as `\mathring{A}`; see `mark_angstrom_after_number` in `clean_mathml` for its use as a unit.)
	fn repair_accented_letters(mathml: Element) {
		if is_leaf(mathml) {
			return;
		}
		let can_join_children = !ELEMENTS_WITH_FIXED_NUMBER_OF_CHILDREN.contains(as_str!(name(mathml))) && name(mathml) != "mmultiscripts";
		let mut new_children: Vec<Element> = Vec::with_capacity(mathml.children().len());
		let mut is_repaired = false;
		let mut is_previous_repaired = false;	// true if the last new child has an accented letter that was put back together
		for child in mathml.children() {
			let mut child = as_element(child);
			let accented = if name(child) == "mover" {accented_letter(child)} else {None};
			if let Some(letter) = accented {
				child = innermost_base(child);
				child.set_text(&letter.to_string());
				is_repaired = true;
			} else {
				CanonicalizeContext::repair_accented_letters(child);
			}
			if can_join_children && (accented.is_some() || is_previous_repaired) && name(child) == "mtext" &&
			   let Some(&previous) = new_children.last() && name(previous) == "mtext" &&
			   previous.attribute_value("mathvariant") == child.attribute_value("mathvariant") {
				let text = format!("{}{}", as_text(previous), as_text(child));
				previous.set_text(&text);
				is_previous_repaired = true;
			} else {
				new_children.push(child);
				is_previous_repaired = accented.is_some();
			}
		}
		if is_repaired {
			mathml.replace_children(new_children);
		}

		/// The single letter in an `mtext`, or the letter and accent of an `mover` put together
		fn accented_letter(element: Element) -> Option<char> {
			if name(element) == "mtext" {
				let text = compose_accented_letters(as_str!(as_text(element)));
				let mut chars = text.chars();
				return match (chars.next(), chars.next()) {
					(Some('ı'), None) => Some('i'),		// there can be a dotless letter under an accent
					(Some('ȷ'), None) => Some('j'),
					(letter, None) => letter,
					_ => None,
				};
			}
			if name(element) != "mover" || element.attribute(INTENT_ATTR).is_some() {
				return None;
			}
			let [base, accent] = element.children()[..] else {
				return None;
			};
			let accent = as_element(accent);
			if name(accent) != "mo" {
				return None;
			}
			let accent = as_text(accent);
			let mut accent_chars = accent.chars();
			let (Some(accent), None) = (accent_chars.next(), accent_chars.next()) else {
				return None;
			};
			return add_accent(accented_letter(as_element(base))?, accent);
		}

		/// The `mtext` at the bottom of nested `mover`s
		fn innermost_base(element: Element) -> Element {
			return if name(element) == "mover" {innermost_base(as_element(element.children()[0]))} else {element};
		}
	}

	/// KaTeX splits bold and italic text at the spaces: `\textit{two words}` is `<mtext mathvariant="italic">two</mtext>`,
	/// `<mtext>&nbsp;</mtext>`, and `<mtext mathvariant="italic">words</mtext>`. Make it one `mtext`, as the other converters do.
	fn join_katex_words(mathml: Element) {
		if is_leaf(mathml) {
			return;
		}
		let children = mathml.children().into_iter().map(as_element).collect::<Vec<Element>>();
		let can_join_children = !ELEMENTS_WITH_FIXED_NUMBER_OF_CHILDREN.contains(as_str!(name(mathml))) && name(mathml) != "mmultiscripts";
		let mut new_children: Vec<Element> = Vec::with_capacity(children.len());
		let mut i = 0;
		while i < children.len() {
			let child = children[i];
			CanonicalizeContext::join_katex_words(child);
			i += 1;
			while can_join_children && i + 1 < children.len() && is_same_typeform(child, children[i+1]) &&
				  name(children[i]) == "mtext" && !as_text(children[i]).is_empty() &&
				  as_text(children[i]).chars().all(|ch| ch.is_whitespace()) {
				let text = format!("{}{}{}", as_text(child), as_text(children[i]), as_text(children[i+1]));
				child.set_text(&text);
				i += 2;
			}
			new_children.push(child);
		}
		if new_children.len() < children.len() {
			mathml.replace_children(new_children);
		}

		fn is_same_typeform(first: Element, second: Element) -> bool {
			let typeform = first.attribute_value("mathvariant");
			return name(first) == "mtext" && name(second) == "mtext" &&
				   typeform.is_some() && typeform == second.attribute_value("mathvariant");
		}
	}

	/// KaTeX writes `\mathrm{SD}` as an mrow of single letters, each `<mi mathvariant="normal">`. If `children` are such
	/// letters, return the word. Only KaTeX does this, and hand-written MathML might mean separate letters, so the caller
	/// checks that KaTeX generated the MathML.
	fn katex_mathrm_word(children: &[ChildOfElement]) -> Option<String> {
		if children.len() < 2 {
			return None;
		}
		let mut word = String::with_capacity(children.len());
		for child in children {
			let child = as_element(*child);
			if name(child) != "mi" || child.attribute_value("mathvariant").is_none_or(|variant| variant != "normal") {
				return None;
			}
			let text = as_text(child);
			let mut chars = as_str!(text).chars();
			match (chars.next(), chars.next()) {
				(Some(ch), None) if ch.is_alphabetic() => word.push(ch),
				_ => return None,
			}
		}
		return Some(word);
	}

	/// A zero length can have a unit (e.g., Temml writes linethickness="0px" for `\binom`, and other converters
	/// write width="0em" or "0pt"). Change any attribute with such a value to "0" so that the rules can test for zero
	/// (e.g., `@linethickness=0`). Attributes MathCAT adds ("data-...") and ones whose value is text are left alone.
	fn normalize_zero_lengths(mathml: Element) {
		static ZERO_LENGTH: Lazy<Regex> =
			lazy_regex!(r"(?i)^\s*[-+]?(0+\.?0*|\.0+)\s*(em|ex|px|in|cm|mm|q|pt|pc|rem|ch|vw|vh|vmin|vmax|mu|%)\s*$");
		for attr in mathml.attributes() {
			let attr_name_raw = attr.name();
			let attr_name = as_qname!(attr_name_raw).local_part();
			let is_text_attr = matches!(attr_name, "id" | "intent" | "arg" | "alttext" | "class" | "style" | "href" | "xref" | "altimg");
			if !attr_name.starts_with("data-") && !is_text_attr && ZERO_LENGTH.is_match(as_str!(attr.value())) {
				mathml.set_attribute_value(as_qname!(attr_name_raw), "0");
			}
		}
	}

	/// Returns true if `child`, which has nothing in it to speak, is a (blank) column of an elementary math row.
	/// Operators are outside of the digit columns, so in an 'msrow', an empty or invisible operator isn't a column.
	fn is_elem_math_column(parent_name: &str, child: Element) -> bool {
		return match parent_name {
			"mscarries" => !matches!(as_str!(name(child)), "malignmark" | "maligngroup"),
			"msrow" => matches!(as_str!(name(child)), "mrow" | "mn" | "mi" | "mtext" | "mstyle" | "mpadded" | "mphantom") && !has_operator(child),
			_ => false,
		};

		fn has_operator(el: Element) -> bool {
			return name(el) == "mo" || (!is_leaf(el) && el.children().iter().any(|&c| c.element().is_some_and(has_operator)));
		}
	}

	// this should only be called for 2D elements
	fn mark_empty_content(two_d_element: Element) {
		for child in two_d_element.children() {
			let child = as_element(child);
			if CanonicalizeContext::is_empty_element(child) {
				child.set_attribute_value(EMPTY_IN_2D, "true");
			}
		}
	}

	/// Turn leaf into an 'mn' and set attributes appropriately
	fn make_roman_numeral(leaf: Element) {
		assert!(is_leaf(leaf));
		set_mathml_name(leaf, "mn");
		leaf.set_attribute_value("data-roman-numeral", "true");	// mark for easy detection
		let as_number = match as_text(leaf).trim().parse::<RomanNumeral>() {
			Ok(roman) => roman.as_u16().to_string(),
			Err(_) => as_text(leaf).to_string(),
		};
		leaf.set_attribute_value("data-number", &as_number);
	}

	/// most of the time it is ok to merge the mrow with its singleton child, but there are some exceptions:
	///   mrow has 'intent' -- this might reference the child and you aren't allowed to self reference
	///   mrow and child both have an 'arg' with different names -- the merged element can only keep one of them (issue #1257)
	fn is_ok_to_merge_mrow_child(mrow: Element) -> bool {
		assert_eq!(name(mrow), "mrow");
		assert!(mrow.children().len() == 1);
		if mrow.attribute(INTENT_ATTR).is_some() {
			return false;		// could check if child is referenced, but that's a chunk of code
		}
		if let Some(child) = mrow.children()[0].element() {
			return !CanonicalizeContext::have_different_args(mrow, child);
		}
		return true;
	}

	/// true if both elements have an 'arg' and the names differ (merging them would lose one)
	fn have_different_args(mrow: Element, child: Element) -> bool {
		if let Some(mrow_arg) = mrow.attribute_value(ARG_ATTR) &&
		   let Some(child_arg) = child.attribute_value(ARG_ATTR) {
			return mrow_arg != child_arg;
		}
		return false;
	}

	/// "lift" the child up into the mrow so all the links (e.g., siblings) are correct
	fn lift_single_child<'a>(mrow: Element<'a>, child: Element<'a>) -> Element<'a> {
		// The synthesized wrapper can disappear, but its original token must
		// not inherit a marker that chemistry cleanup uses to delete added leaves.
		if is_leaf(child) && mrow.attribute_value(CHANGED_ATTR).as_deref() == Some(ADDED_ATTR_VALUE) {
			mrow.remove_attribute(CHANGED_ATTR);
		}
		mrow.replace_children(child.children());
		set_mathml_name(mrow, as_str!(name(child)));
		return add_attrs(mrow, &child.attributes());
	}

	/// This function does some cleanup of MathML (mostly fixing bad MathML)
	/// Unlike the main canonicalization routine, significant tree changes happen here
	/// Changes to "good" MathML:
	/// 1. mfenced -> mrow, a => mrow
	/// 2. mspace and mtext with only whitespace are canonicalized to a non-breaking space and merged in with 
	///    an adjacent non-mo element unless in a required element position (need to keep for braille)
	/// 
	/// Note: mspace that is potentially part of a number that was split apart is merged into a number as a single space char
	/// 
	/// mstyle, mpadded, and mphantom, malignmark, maligngroup are removed (but children might be kept)
	/// 
	/// Significant changes are made cleaning up empty bases of scripts, looking for chemistry, merging numbers with commas,
	///   "arg trig" functions, pseudo scripts, and others
	/// 
	/// Returns 'None' if the element should not be in the tree.
	fn clean_mathml<'a>(&self, mathml: Element<'a>) -> Option<Element<'a>> {
		// Note: this works bottom-up (clean the children first, then this element)
		static IS_PRIME: Lazy<Regex> = lazy_regex!(r"['′″‴⁗]");

		// Note: including intervening spaces in what is likely a symbol of omission preserves any notion of separate digits (e.g., "_ _ _")
		static IS_UNDERSCORE: Lazy<Regex> = lazy_regex!(r"^[_\u{00A0}]+$");

			
		CanonicalizeContext::normalize_zero_lengths(mathml);

		// begin by cleaning up empty elements
		// debug!("clean_mathml\n{}", mml_to_string(mathml));
		let element_name = as_str!(name(mathml));
		if element_name == "mstack" || element_name == "mlongdiv" {
			self.has_elem_math.set(true);
		}
		let parent_name = if element_name == "math" {
			"math".to_string()
		} else {
			let parent = get_parent(mathml);
			name(parent).to_string()
		};
		let parent_requires_child = ELEMENTS_WITH_FIXED_NUMBER_OF_CHILDREN.contains(&parent_name) ||
										  matches!(parent_name.as_ref(), "mtr" | "mlabeledtr" | "mtable") ||
										  parent_name == "mmultiscripts";
		// `mpadded` inside an elementary row is one column. Do not lift its child out
		// (that would digit-split an `mn` the spec says to keep together).
		let keep_elem_math_wrapper = matches!(
			parent_name.as_str(),
			"msrow" | "mstack" | "msgroup" | "mlongdiv" | "mscarries" | "mscarry"
		);

		// Variation selectors (U+FE0E text style, U+FE0F emoji style) only pick how the previous char is drawn,
		//   so they add nothing to speech or braille (Temml writes "⊕\u{FE0E}"). Remove them before the empty leaf test.
		if is_leaf(mathml) {
			let text = as_text(mathml);
			if text.contains(['\u{FE0E}', '\u{FE0F}']) {
				let stripped = text.replace(['\u{FE0E}', '\u{FE0F}'], "");
				mathml.set_text(&stripped);
			}
		}

		// Letters and combining accents: use the single character for the accented letter so that the rules recognize it
		if element_name == "mtext" {
			let text = as_text(mathml);
			if text.contains(|ch| ('\u{0300}'..='\u{0327}').contains(&ch)) {
				let composed = compose_accented_letters(as_str!(text));
				mathml.set_text(&composed);
			}
		}

		// KaTeX writes "∥" (U+2225, parallel to) for all the double bar delimiters ("\|", "\Vert", "\lVert", "\left\|") as an mi
		//   or as an mo with a fence or stretchy attribute; only "\parallel" is a plain mo. Temml and MathJax write "‖" (U+2016).
		// It does the same with single bars: it writes "∣" (U+2223, divides) for "|", "\vert", "\lvert", "\left|", and "\big|";
		//   only "\mid" is a plain mo. Temml and MathJax write "|".
		if self.converter.get() == ConversionSoftware::KaTeX && is_leaf(mathml) && matches!(as_str!(as_text(mathml)), "∥" | "∣") &&
		   (element_name == "mi" ||
		    (element_name == "mo" && (mathml.attribute("fence").is_some() || mathml.attribute("stretchy").is_some()))) {
			mathml.set_text(if as_text(mathml) == "∥" {"‖"} else {"|"});
		}

		// handle empty leaves -- leaving it empty causes problems with the speech rules
		if is_leaf(mathml) && !EMPTY_ELEMENTS.contains(element_name) && as_text(mathml).is_empty() {
			return if parent_requires_child {Some( CanonicalizeContext::make_empty_element(mathml) )} else {None};
		};
		
		if mathml.children().is_empty() && !EMPTY_ELEMENTS.contains(element_name) {
			if element_name == "mrow" && mathml.attribute(INTENT_ATTR).is_none() {
				return replace_empty_mrow(mathml, &parent_name, parent_requires_child);
			} else {
				// create some content so that speech rules don't require special cases
				let mtext = CanonicalizeContext::create_empty_element(&mathml.document());
				mathml.append_child(mtext);
				// return Some(mathml);
			}
		};

		// Push `:unit` from property-only containers onto mi/mtext leaves before cleaning children
		// (so mi→mo conversion and mi merging see the leaf intent).
		CanonicalizeContext::propagate_unit_intent(mathml);

		if element_name == "menclose" && !keep_elem_math_wrapper && convert_menclose_lines(mathml) {
			return self.clean_mathml(mathml);
		}

		// mhchem's arrows: MathJax 3 builds some out of harpoons and "-"s, MathJax 4 uses private-use chars -- use the real arrow
		// (if there is no "data-latex", recognize the harpoons and "-"s)
		if let Some(arrow) = mathml.attribute_value("data-latex").as_deref().and_then(mhchem_arrow).or_else(|| built_up_equilibrium_arrow(mathml)) &&
		   (element_name == "mo" || element_name == "mover" ||
		    (element_name == "mrow" && mathml.children().len() > 1)) {   // a one-child mrow goes away later
			set_mathml_name(mathml, "mo");
			mathml.set_text(arrow);
			mathml.set_attribute_value("stretchy", "true");
			return Some(mathml);
		}

		match element_name {
			"mn" => {
				let text = as_text(mathml);
				let mut chars = text.chars();
				let first_char = chars.next().unwrap();		// we have already made sure it is non-empty
				if !text.trim().is_empty() && is_roman_number_match(as_str!(text)) {
					// people tend to set them in a non-italic font and software makes that 'mtext'
					CanonicalizeContext::make_roman_numeral(mathml);
				} else if let Some(result) = split_number_and_units(mathml, !keep_elem_math_wrapper) {
					return Some(result);
				} else if matches!(as_str!(text), "-" | "\u{2212}") {
					// just a minus sign -- don't leave an empty 'mn' after it
					set_mathml_name(mathml, "mo");
					mathml.set_text("-");
					return Some(mathml);
				} else if matches!(first_char, '-' | '\u{2212}') {
					let doc = mathml.document();
					let mo = create_mathml_element(&doc, "mo");
					let mn = create_mathml_element(&doc, "mn");
					mo.set_text("-");
					mn.set_text(&text[first_char.len_utf8()..]);
					set_mathml_name(mathml, "mrow");
					mathml.set_attribute_value(CHANGED_ATTR, ADDED_ATTR_VALUE);
					mathml.replace_children([mo,mn]);
				} else if !(parent_name == "mrow" || ELEMENTS_WITH_ONE_CHILD.contains(parent_name.as_str())) &&
						  let Some(numbers) = self.split_number_list(mathml, as_str!(text),
								CanonicalizeContext::is_number_list_context(
									matches!(parent_name.as_str(), "msub" | "msup" | "msubsup" | "mmultiscripts") &&
										!mathml.preceding_siblings().is_empty(),
									None, None)) {
					// e.g., the subscript of "x_{1,2}" (in an mrow, merge_number_blocks() puts the numbers into the mrow)
					let mrow = create_mathml_element(&mathml.document(), "mrow");
					mrow.set_attribute_value(CHANGED_ATTR, ADDED_ATTR_VALUE);
					mrow.append_children(CanonicalizeContext::number_list_elements(&mathml.document(), &numbers));
					return Some(mrow);
				}
				if let Some((idx, last_char)) = text.char_indices().next_back() {
					// look for something like 12°
					if idx > 0 && is_pseudo_script_char(last_char) && !text[..idx].ends_with(is_pseudo_script_char) {
						let doc = mathml.document();
						let mn = create_mathml_element(&doc, "mn");
						let mo = create_mathml_element(&doc, "mo");
						set_text_and_space_attrs(mn, &text[..idx]);
						mo.set_text(last_char.to_string().as_str());
						set_mathml_name(mathml, "msup");
						mathml.set_attribute_value(CHANGED_ATTR, ADDED_ATTR_VALUE);
						mathml.replace_children([mn, mo]);
					}
				}
				return Some(mathml);
			},
			"ms" | "mglyph" => {
				return Some(mathml);
			},
			"mi" => {
				let text = as_text(mathml);
				if !text.trim().is_empty() && is_roman_number_match(as_str!(text)) && is_roman_numeral_number_context(mathml) {
					// people tend to set them in a non-italic font and software makes that 'mtext'
					CanonicalizeContext::make_roman_numeral(mathml);
					return Some(mathml);
			 	}
				if let Some(dash) = canonicalize_dash(as_str!(text)) {		// needs to be before OPERATORS.get due to "--"
					mathml.set_text(dash);
					return Some(mathml);
				} else if text.contains('_') {
					// if left or right are an mo, leave as is. Otherwise convert to an mo.
					let preceding_siblings = mathml.preceding_siblings();
					let following_siblings = mathml.following_siblings();
					if preceding_siblings.is_empty() || following_siblings.is_empty() {
						return Some(mathml);
					}
					if name(as_element(preceding_siblings[preceding_siblings.len()-1])) != "mo" &&
					   name(as_element(following_siblings[0])) != "mo" {
						set_mathml_name(mathml, "mo");
					}
					return Some(mathml);
				} else if OPERATORS.get(as_str!(text)).is_some() {
					// if it is a unit, it might be seconds, minutes, feet, ... not an operator
					if has_intent(mathml, ":unit") {
						return Some(mathml);
					}
					set_mathml_name(mathml, "mo");

					// a child can't be removed if its position matters (e.g., the base of a script or a numerator)
					let parent = get_parent(mathml);
					let parent_name = as_str!(name(parent));
					if ELEMENTS_WITH_FIXED_NUMBER_OF_CHILDREN.contains(parent_name) || parent_name == "mmultiscripts" {
						return Some(mathml);
					}

					// For at least pandoc, ∇ is an 'mi' and it sometimes adds an invisible times -- remove them
					// Before the operator, only an invisible times is removed. A function apply or a separator changes what the
					//   operator means: "f(-x)" isn't "f-x", and the subscript "1,-1" isn't "1-1".
					let op = OPERATORS.get(as_str!(text)).unwrap();
					let preceding_siblings = mathml.preceding_siblings();
					if (op.is_infix() || op.is_postfix()) &&
					   let Some(&preceding) = preceding_siblings.last() &&		// the closest one
					   is_leaf(as_element(preceding)) && as_text(as_element(preceding)) == "\u{2062}" {
						as_element(preceding).remove_from_parent();
					}
					let following_siblings = mathml.following_siblings();
					if (op.is_infix() || op.is_prefix()) &&
					   !following_siblings.is_empty() && CanonicalizeContext::is_invisible_char_element(as_element(following_siblings[0])) {
						as_element(following_siblings[0]).remove_from_parent();
					}
					return Some(mathml);
				} else if let Some(result) = split_apart_pseudo_scripts(mathml) {
						return Some(result);
				} else if let Some(result) = merge_arc_trig(mathml) {
						return Some(result);
				} else if IS_PRIME.is_match(as_str!(text)) {
					let new_text = merge_prime_text(as_str!(text));
					mathml.set_text(&new_text);
					return Some(mathml);
				} else if text == "..." {
					mathml.set_text("…");
					return Some(mathml);
				} else if let Some(result) = split_points(mathml) {
					return Some(result);
				} else if let Some(result) = merge_mi_sequence(mathml) {
					return Some(result);
				} else {
					return Some(mathml);
				};
			},
			"mtext" => {
				// debug!("before merge_arc_trig: {}", mml_to_string(mathml));
				if let Some(result) = merge_arc_trig(mathml) {
					return Some(result);
				} else if let Some(result) = split_points(mathml) {
					return Some(result);
				}

				let text = as_text(mathml);
				if !text.trim().is_empty() && is_roman_number_match(as_str!(text)) && is_roman_numeral_number_context(mathml) {
					// people tend to set them in a non-italic font and software makes that 'mtext'
					CanonicalizeContext::make_roman_numeral(mathml);
					return Some(mathml);
				} else if text.chars().all(|c| c.is_ascii_digit() || matches!(c, '.' | ',' | ' ' | '\u{00A0}')) &&
				          text.chars().any(|c| c.is_ascii_digit()){  // does it look like a number?
					mathml.set_name("mn");
					// a space at the end isn't part of the number (e.g., an item number such as "\text{1. }")
					set_text_and_space_attrs(mathml, as_str!(text));
					return Some(mathml);
				} else if contains_currency(as_str!(text)) && let Some(result) = split_number_and_units(mathml, false) {
					return Some(result);
				} else if convert_abbreviation_mtext(mathml) {
					return Some(mathml);
				}
				// common bug: trig functions, lim, etc., should be mi
				if ["…", "⋯", "∞"].contains(&as_str!(text)) ||
				   crate::definitions::SPEECH_DEFINITIONS.with(|definitions| 
					if let Some(hashset) = definitions.borrow().get_hashset("FunctionNames") {
						hashset.contains(as_str!(text))
					} else {
						false
					}
				) {
					set_mathml_name(mathml, "mi");
					return Some(mathml);
				}

				// allow non-breaking whitespace to stay -- needed by braille
				if IS_WHITESPACE.is_match(as_str!(text)) {
					// normalize to just a single non-breaking space
					mathml.set_attribute_value("data-width", &format!("{:.3}", white_space_em_width(as_str!(text))));
					mathml.set_text("\u{00A0}");
					return Some(mathml);
				} else if text == "-" {
					// a "-" in text (\text{-}) is a hyphen, not a minus (Nemeth 3-44 "4.5 mL-5.3 mL")
					set_mathml_name(mathml, "mo");
					mathml.set_text("\u{2010}");
					return Some(mathml);
				} else if let Some(dash) = canonicalize_dash(as_str!(text)) {
					mathml.set_text(dash);
				} else if OPERATORS.get(as_str!(text)).is_some() {
					set_mathml_name(mathml, "mo");
					return Some(mathml);
				}
				return if parent_requires_child || !text.is_empty() {Some(mathml)} else {None};
			},
			"mo" => {
				// WIRIS editor puts non-breaking whitespace as standalone in 'mo'
				let text = as_str!(as_text(mathml));
				if !text.is_empty() && IS_WHITESPACE.is_match(text) {
					// can't throw it out because it is needed by braille -- change to what it really is
					set_mathml_name(mathml, "mtext");
					mathml.set_attribute_value("data-width", &format!("{:.3}", white_space_em_width(text)));
					mathml.set_text("\u{00A0}");
					mathml.set_attribute_value(CHANGED_ATTR, "data-was-mo");
					return Some(mathml);
				} else {
					// MathJax 4 draws some stretchy arrows with private-use chars: change them to the real arrows
					let real_arrow = match text {
						"\u{E408}" => "\u{1F8D1}",	// mhchem "<=>"
						"\u{E409}" => "\u{1F8D2}",	// mhchem "<=>>"
						"\u{E40A}" => "\u{1F8D3}",	// mhchem "<<=>"
						"\u{E428}" => "⟵",
						"\u{E429}" => "⟶",
						"\u{E42A}" => "⟷",
						"\u{E42B}" => "⇄",		// mhchem "<-->"
						"\u{E42E}" => "↔",		// mhchem "<->"
						"\u{E42C}" => "←",
						"\u{E42D}" => "→",
						_ => "",
					};
					if !real_arrow.is_empty() {
						mathml.set_text(real_arrow);
						return Some(mathml);
					}
					match text {
						"arc" | "arc " | "arc " /* non-breaking space */ => {
							if let Some(result) = merge_arc_trig(mathml) {
								return Some(result);
							}
						},
						"..." => {
							if parent_name != "mover" {
								mathml.set_text("…");
								set_mathml_name(mathml, "mi");
								return Some(mathml);
							}
						},
						"⌢" | "⏜" => {    // lookalikes:  U+2322 (“Frown”), U+23DC (“Top Parenthesis”)
							// arc should be over constructs like AB or ABC 
							if parent_name == "mover" {
								let parent = get_parent(mathml);
								let base = as_element(parent.children()[0]);  // already made sure correct number of children
								if base != mathml &&
								   (is_two_or_three_ascii_capitals(base) || is_mrow_of_two_or_three_cap_identifiers(base)) {
									mathml.set_text("⌒");  // U+2312
								}
							}
							return Some(mathml);
						},
						":" => {
							if is_ratio(mathml) {
								mathml.set_text("∶");	// ratio U+2236
							}
							return Some(mathml);
						},
						"::" =>{mathml.set_text("∷");},
						"?" => {
							// Temml says every "?" is postfix (TeX makes it a closing symbol), but "?" is often an omission
							//   (e.g., "5×3 = ?." or "(1, 2, ?, 4)"). Let its position decide (it is postfix at the end).
							mathml.remove_attribute("form");
						},
						"│" => {mathml.set_text("|");},	// ASCII vertical bar
						"∕" => {mathml.set_text("/");},	// division slash (U+2215) is the same as "/"
						"|" | "||" => if let Some(result) = merge_vertical_bars(mathml) {
							return Some(result);
						} else {
							return Some(mathml);
						},
						_ => (),
					}
				}

				// common bug: trig functions, lim, etc., should be mi
				// same for ellipsis ("…")
				return crate::definitions::SPEECH_DEFINITIONS.with(|definitions| {
					if ["…", "⋯", "∞"].contains(&text) ||
					   definitions.borrow().get_hashset("FunctionNames").unwrap().contains(text) ||
					   (definitions.borrow().get_hashset("GeometryShapes").unwrap().contains(text) &&
					    !is_blank_operator(mathml) &&
						!is_infix_shape(mathml)) {
						set_mathml_name(mathml, "mi");
						return Some(mathml);
					}
					if IS_PRIME.is_match(text) {
						let new_text = merge_prime_text(text);
						mathml.set_text(&new_text);
						return Some(mathml);
					}
					if contains_currency(text) && let Some(result) = split_number_and_units(mathml, false) {
						return Some(result);
					}
					return Some(mathml);
				});
				// note: chemistry test is done later as part of another phase of chemistry cleanup
			},
			"mfenced" => {return self.clean_mathml( convert_mfenced_to_mrow(mathml) )},
			"a" => {
				// convert 'a' into 'mrow'
				set_mathml_name(mathml, "mrow");
				return self.clean_mathml(mathml);
			}
			"mstyle" | "mpadded" => {
				// Throw out mstyle and mpadded -- to do this, we need to avoid mstyle being the arg of clean_mathml
				// FIX: should probably push the attrs down to the children (set in 'self')
				merge_adjacent_similar_mstyles(mathml);
				let children = mathml.children();
				if children.is_empty() {
					return if parent_requires_child {Some( CanonicalizeContext::make_empty_element(mathml) )} else {None};
				} else if children.len() == 1 {
					let is_from_mhchem = element_name == "mpadded" && is_from_mhchem_hack(mathml);
					// the decimal point of elementary math is inherited (MathML 4 calls it decimalcharacter, MathML 3 decimalpoint)
					let inherited_decimal_attrs: Vec<(&str, String)> = ["decimalcharacter", "decimalpoint"].into_iter()
						.filter_map(|attr| mathml.attribute_value(attr).map(|value| (attr, value.to_string())))
						.collect();
					if let Some(new_mathml) = self.clean_mathml( as_element(children[0]) ) {
						// `mpadded` inside an elementary row is one column; do not lift its child out
						// (that would digit-split an `mn` the spec says to keep together).
						if element_name == "mpadded" && keep_elem_math_wrapper {
							mathml.replace_children([new_mathml]);
							return Some(mathml);
						}
						// "lift" the child up so all the links (e.g., siblings) are correct
						mathml.replace_children(new_mathml.children());
						set_mathml_name(mathml, as_str!(name(new_mathml)));
						add_attrs(mathml, &new_mathml.attributes());
						for &(attr, ref value) in &inherited_decimal_attrs {
							mathml.set_attribute_value(attr, value);
						}
						return Some(mathml);
					} else if parent_requires_child {
						// need a placeholder -- make it empty mtext
						let empty = CanonicalizeContext::make_empty_element(mathml);
						if is_from_mhchem {
							empty.set_attribute_value(MHCHEM_MMULTISCRIPTS_HACK, "true");
						}
						return Some(empty);
					} else {
						return None;
					}
				} else {
					// wrap the children in an mrow, but maintain tree siblings by changing mpadded/mstyle to mrow
					set_mathml_name(mathml, "mrow");
					mathml.set_attribute_value(CHANGED_ATTR, ADDED_ATTR_VALUE);
					return self.clean_mathml(mathml);	// now it's an mrow so a different path next time
				}
			},
			"mphantom" | "malignmark" | "maligngroup"=> {
				return if parent_requires_child {Some( CanonicalizeContext::make_empty_element(mathml) )} else {None};
			},
			"mspace" => {
				// need to hold onto space for braille
				set_mathml_name(mathml, "mtext");
				mathml.set_text("\u{00A0}");
				mathml.set_attribute_value(CHANGED_ATTR, "was-mspace");

				// normalize width ems
				let width_raw = mathml.attribute_value("width");
				let width = width_raw.as_deref().unwrap_or("0em");
				let normalized_width = crate::xpath_functions::em_from_value(width);
				mathml.set_attribute_value("data-width", &normalized_width.to_string());
				return Some(mathml);
			},
			"semantics" => {
				// The semantics tag, like the style tag, can mess with pattern matching.
				// However, it may be the case that having the annotations could aid in determining intent, so we want to keep them.
				// The compromise is to move the annotations into an attr named data-annotation[-xml]-<encoding-name>
				// The attribute is put on presentation element root
				let presentation = get_presentation_element(mathml).1;
				// This must be done before the cleaning: it might replace the presentation element, which then looks like an annotation
				let annotations = mathml.children().into_iter().map(as_element).filter(|&child| child != presentation).collect::<Vec<Element>>();
				let new_presentation = if let Some(presentation) = self.clean_mathml(presentation) {
					presentation
				} else {
					// probably shouldn't happen, but just in case
					CanonicalizeContext::create_empty_element(&mathml.document())
				};
				set_annotation_attrs(new_presentation, &annotations);
				return Some(new_presentation);
			},
			_  => {
				let children = mathml.children();
				if element_name == "mrow" {
					// handle special cases of empty mrows and mrows which just one element
					if children.is_empty() && mathml.attribute(INTENT_ATTR).is_none() {
						return if parent_requires_child {Some(mathml)} else {None};
					} else if children.len() == 1 && CanonicalizeContext::is_ok_to_merge_mrow_child(mathml) {
						let is_from_mhchem = is_from_mhchem_hack(mathml);
						let child = as_element(children[0]);
						if mathml.attribute_value("data-mjx-texclass").is_some_and(|class| class == "REL") &&
						   name(child) == "mi" && as_text(child).chars().count() == 1 {
							// MathJax's "\mathrel{R}" -- the letter is used as a relation (Temml and KaTeX make it an mo)
							set_mathml_name(child, "mo");
						}
						if let Some(new_mathml) = self.clean_mathml(child) {
							if CanonicalizeContext::have_different_args(mathml, new_mathml) {
								// cleaning the child can lift an 'arg' up from its descendants (issue #1257)
								mathml.replace_children(vec![new_mathml]);
								return Some(mathml);
							}
							return Some(CanonicalizeContext::lift_single_child(mathml, new_mathml));
						} else if parent_requires_child {
							let empty = CanonicalizeContext::make_empty_element(mathml);
							if is_from_mhchem {
								empty.set_attribute_value(MHCHEM_MMULTISCRIPTS_HACK, "true");
							}
							return Some(empty);
						} else {
							return None;
						}
					}
				}

				// FIX: this should be setting children, not mathml
				let mut mathml = merge_children(mathml);

				// cleaning children can add or delete subsequent children, so we need to constantly update the children (and mathml)
				let mut children = mathml.children();
				let mut i = 0;

				while i < children.len() {
					if let Some(child) = children[i].element() {
						match self.clean_mathml(child) {
							// each child is a column, so if it is removed, what comes before it would be in the wrong column
							None if CanonicalizeContext::is_elem_math_column(element_name, child) => {
								child.clear_children();
								set_mathml_name(child, "none");
								i += 1;
							},
							None => {
								mathml.remove_child(child);
								// don't increment 'i' because there is one less child now and so everything shifted left
							},
							Some(new_child) => {
								// debug!("new_child (i={})\n{}", i, mml_to_string(new_child));
								let new_child_name = name(new_child);
								children = mathml.children();				// clean_mathml(child) may have changed siblings
								// if a preceding sibling was removed, everything shifted left
								i = children.iter().position(|&c| c == ChildOfElement::Element(child)).unwrap_or(i);
								children[i] = ChildOfElement::Element(new_child);
								mathml.replace_children(children);
								if new_child_name == "mi" || new_child_name == "mtext" {
									// can't do this above in 'match' because this changes the tree and
									// lifting single element mrows messes with structure in a conflicting way
									// Note: if clean_chemistry_leaf() made changes, they don't need cleaning because they will be "ok" mi's
									clean_chemistry_leaf(as_element(mathml.children()[i]));
								} else {
									// If the attach call does something, children are inserted *before* child (i.e., into parent)
									// We return the new start at the expense of re-cleaning the script
									// This is needed because anything before the returned element will be lost
									let start_of_change = attach_scripts_to_split_element(new_child);
									if name(start_of_change) == "mrow" {
										start_of_change.remove_attribute(MAYBE_CHEMISTRY);	  // was lifted, and not set -- remove and it will be computed later
									}
									// crate::canonicalize::assure_mathml(get_parent(start_of_change)).unwrap();    // FIX: find a recovery -- we're in deep trouble if this isn't true
									if start_of_change != child {
										// debug!("clean_mathml: start_of_change != mathml -- mathml={}", mml_to_string(mathml));
										// The change might expose something that should be merged (e.g., a prime that was inside of a 'semantics').
										// Then continue from the first child that changed: what comes before it is already clean.
										// Note: don't start over with a recursive call. That is slow and it overflows the stack if a long row
										//   has many changes. Also, cleaning a space again loses its width.
										let old_children = mathml.children();
										mathml = merge_children(mathml);
										children = mathml.children();
										i = (0..children.len())
											.find(|&i| children[i] == ChildOfElement::Element(start_of_change) || old_children.get(i) != Some(&children[i]))
											.unwrap_or(children.len());
										continue;
									}
								}										
								i += 1;
							}
						}
						children = mathml.children();						// 'children' moved above, so need new values
					} else {
						// bad mathml such as '<annotation-xml> </annotation-xml>' -- don't add to new_children
						i += 1;
					}
				}

				// all the children might have been deleted (e.g., they were empty or were mphantoms)
				// treat it like an mrow that was empty to begin with -- the code after this assumes an mrow has a child
				if element_name == "mrow" && children.is_empty() {
					if mathml.attribute(INTENT_ATTR).is_none() {
						return replace_empty_mrow(mathml, &parent_name, parent_requires_child);
					}
					mathml.append_child(CanonicalizeContext::create_empty_element(&mathml.document()));
					return Some(mathml);
				}

				// could have deleted children so only one child remains -- need to lift it
				if element_name == "mrow" && children.len() == 1 && CanonicalizeContext::is_ok_to_merge_mrow_child(mathml) {
					return Some(CanonicalizeContext::lift_single_child(mathml, as_element(children[0])));  // child has already been cleaned, so we can return
				}

				if element_name == "mrow" && self.converter.get() == ConversionSoftware::KaTeX &&
				   let Some(word) = CanonicalizeContext::katex_mathrm_word(&children) {
					set_mathml_name(mathml, "mi");
					mathml.clear_children();
					mathml.set_text(&word);
					mathml.set_attribute_value(CHANGED_ATTR, "was-katex-mathrm");
					return self.clean_mathml(mathml);
				}

				if element_name == "mrow" && convert_abbreviation_mrow(mathml, &children) {
					return Some(mathml);
				}

				if element_name == "mrow" || ELEMENTS_WITH_ONE_CHILD.contains(element_name) {
					move_function_apply_out_of_script_bases(&mut children);
					merge_mathjax_braced_comma(&mut children);
					split_period_from_number(self, &mut children);
					merge_number_blocks(self, mathml, &mut children);
					merge_whitespace(&mut children);
					merge_abbreviations(&mut children);
					merge_cross_or_dot_product_elements(&mut children);
					handle_convert_to_mmultiscripts(&mut children);
					mark_angstrom_after_number(&children);
				} else if element_name == "msub" || element_name == "msup" || 
						  element_name == "msubsup" || element_name == "mmultiscripts"{
					if element_name != "mmultiscripts" {
						// mhchem emits some cases that boil down to a completely empty script -- see test mhchem_beta_decay
						let mut is_empty_script = CanonicalizeContext::is_empty_element(as_element(children[0])) &&
						   								CanonicalizeContext::is_empty_element(as_element(children[1]));
						if element_name == "msubsup" && is_empty_script {
							is_empty_script = CanonicalizeContext::is_empty_element(as_element(children[2]));
						}
						if is_empty_script {
							if parent_requires_child {
								// need a placeholder -- make it empty mtext
								return Some( as_element(children[0]) );	// pick one of the empty elements
							} else {
								return None;
							}
						}
					}
					let mathml = if element_name == "mmultiscripts" {clean_mmultiscripts(mathml).unwrap()} else {mathml};
					if name(mathml) == "mmultiscripts" && mathml.children().len() == 1 && mathml.attribute(INTENT_ATTR).is_none() &&
					   !CanonicalizeContext::have_different_args(mathml, as_element(mathml.children()[0])) {
						// there are no scripts, so it is the same as just the base (which has already been cleaned)
						return Some(CanonicalizeContext::lift_single_child(mathml, as_element(mathml.children()[0])));
					}
					if !is_chemistry_off(mathml) {
						clean_state_in_subscript(mathml);
						let likely_chemistry = likely_adorned_chem_formula(mathml);
						// debug!("likely_chemistry={}, {}", likely_chemistry, mml_to_string(mathml));
						if likely_chemistry >= 0 {
							mathml.set_attribute_value(MAYBE_CHEMISTRY, likely_chemistry.to_string().as_str());
						}
					}

					if element_name == "msubsup" {
						return Some( clean_msubsup(mathml) );
					} else {
						return Some(mathml);
					}
				}

				// An empty (or space) script under or over something adds nothing: Temml's "\xrightarrow{f∘g}" puts an mspace
				//   over the label to give it a minimum width (Nemeth 15-66)
				if (element_name == "munder" || element_name == "mover") && children.len() == 2 &&
				   CanonicalizeContext::is_empty_element(as_element(children[1])) &&
				   !CanonicalizeContext::is_empty_element(as_element(children[0])) {
					return Some(as_element(children[0]));
				}

				mathml.replace_children(children);
				// debug!("clean_mathml: after loop\n{}", mml_to_string(mathml));
				if element_name == "mrow" || ELEMENTS_WITH_ONE_CHILD.contains(element_name) {
					clean_chemistry_mrow(mathml);
				}
				self.assure_nary_tag_has_one_child(mathml);
				if crate::xpath_functions::IsNode::is_2D(mathml) {
					CanonicalizeContext::mark_empty_content(mathml);
				}

				return Some(mathml);				
			}
		}

		/// An empty mrow that doesn't need to be there is removed ('None'). Otherwise, it becomes a 'none' or an (empty) 'mtext'.
		fn replace_empty_mrow<'a>(mrow: Element<'a>, parent_name: &str, parent_requires_child: bool) -> Option<Element<'a>> {
			if parent_name == "mmultiscripts" && !mrow.preceding_siblings().is_empty() {
				// MathML Core dropped "none" in favor of <mrow/>, but MathCAT is written with <none/>
				// Do substitutions for the scripts, not the base
				set_mathml_name(mrow, "none");
				return Some(mrow);
			}
			return if parent_requires_child {Some( CanonicalizeContext::make_empty_element(mrow) )} else {None};
		}

		fn contains_currency(s: &str) -> bool {
			let mut buf = [0u8; 4];
			return s.chars().any(|ch| is_currency_symbol(ch.encode_utf8(&mut buf)));
		}

		/// If the only notations of `menclose` are 'top' and/or 'bottom', change it to a `mover`, `munder`, or `munderover` with a bar
		/// so that there is only one representation of a line over/under something. Returns true if it was changed.
		/// In elementary math, 'bottom' draws a line in a column, so the caller should not call this there.
		fn convert_menclose_lines(menclose: Element) -> bool {
			let Some(notation) = menclose.attribute_value("notation") else {
				return false;
			};
			let mut has_top = false;
			let mut has_bottom = false;
			for value in as_str!(notation).split_ascii_whitespace() {
				match value {
					"top" => has_top = true,
					"bottom" => has_bottom = true,
					_ => return false,
				}
			}
			let new_name = match (has_top, has_bottom) {
				(true, true) => "munderover",
				(true, false) => "mover",
				(false, true) => "munder",
				(false, false) => return false,
			};

			let doc = menclose.document();
			let children = menclose.children();
			let base = if children.len() == 1 {
				as_element(children[0])
			} else {
				let mrow = create_mathml_element(&doc, "mrow");
				mrow.set_attribute_value(CHANGED_ATTR, ADDED_ATTR_VALUE);
				mrow.append_children(children);
				mrow
			};
			let mut new_children = vec![base];
			for _ in 0..(has_top as usize + has_bottom as usize) {
				// not marked as added: an added mo is removed if the mrows are canonicalized again
				let bar = create_mathml_element(&doc, "mo");
				bar.set_text("\u{00AF}");
				new_children.push(bar);
			}
			menclose.replace_children(new_children);
			menclose.remove_attribute("notation");
			set_mathml_name(menclose, new_name);
			return true;
		}

		/// Geometry arc names like AB / ABC: a leaf whose text is 2–3 ASCII capitals.
		fn is_two_or_three_ascii_capitals(base: Element) -> bool {
			if !is_leaf(base) {
				return false;
			}
			let text = as_str!(as_text(base));
			let n = text.chars().count();
			return (n == 2 || n == 3) && text.chars().all(|c| c.is_ascii_uppercase());
		}

		/// `mrow` of 2 or 3 capital `<mi>`s, optionally separated by U+2062 / U+2063 `<mo>`s.
		fn is_mrow_of_two_or_three_cap_identifiers(base: Element) -> bool {
			if name(base) != "mrow" {
				return false;
			}
			let children = base.children();
			if children.is_empty() {
				return false;
			}
			let mut n_mi = 0;
			let mut prev_was_mo = false;
			for (i, child) in children.iter().enumerate() {
				let child = as_element(*child);
				if name(child) == "mi" {
					let text = as_str!(as_text(child));
					if !(text.chars().count() == 1 && text.chars().next().unwrap().is_ascii_uppercase()) {
						return false;
					}
					n_mi += 1;
					prev_was_mo = false;
				} else if name(child) == "mo" {
					if i == 0 || prev_was_mo {
						return false;
					}
					let text = as_str!(as_text(child));
					if text != "\u{2062}" && text != "\u{2063}" {
						return false;
					}
					prev_was_mo = true;
				} else {
					return false;
				}
			}
			return !prev_was_mo && (n_mi == 2 || n_mi == 3);
		}

		/// Returns substitute text if hyphen sequence should be a short or long dash
		fn canonicalize_dash(text: &str)  -> Option<&str> {
			if text == "--"  {
				return Some("—");	// U+2014 (em dash)
			} else if text == "---" || text == "----" {		// use a regexp to catch a longer sequence?
				return Some("―");	// U+2015 (Horizontal bar)
			} else {
				return None;
			}
		}

		fn 	set_annotation_attrs(new_presentation: Element, annotations: &[Element]) {
			for &child in annotations {
				let child_name = name(child);
				let attr_name = match child.attribute_value("encoding").as_deref() {
					Some(encoding_name) => format!("data-{}-{}", child_name, encoding_name.replace('/', "_slash_")),
					None => format!("data-{child_name}"),		// probably shouldn't happen
				};
				let attr_name = attr_name.as_str();
				if child_name == "annotation" {
					new_presentation.set_attribute_value(attr_name, as_str!(as_text(child)));
				} else {
					new_presentation.set_attribute_value(attr_name, &mml_to_string(child));
				}
			}

		}

		/// Hack to try and guess if a colon should be a ratio -- this affects parsing because of different precedences
		/// It also guesses on the spacing after the colon and adds a space attr if it looks like set building or function mapping notation.
		/// These conditions are really not well thought out and are just a first cut -- they do cause the braille tests to pass
		/// If 'intent' is given, it must be intent='ratio'
		/// 2. It must be infix and there is a proportion (∷) mo as a sibling, or
		/// 3. It has a number on each side, and they are all there is, or all there is in an item of a list ("15:9, 10:6")
		/// 
		/// Need to rule out field extensions "[K:F]" and trilinear coordinates "a:b:c" (Nemeth doesn't consider these to be ratios)
		fn is_ratio(mathml: Element) -> bool {
			assert_eq!(name(mathml), "mo");
			let parent = get_parent(mathml);	// must exist
			if name(parent) != "mrow" && name(parent) != "math"{
				return false;
			}

			if let Some(intent_value) = mathml.attribute_value(INTENT_ATTR).as_deref()
				&& (intent_value != "ratio" || !intent_value.starts_with('_')) {
					return false;
				}

			if let Some(value) = mathml.attribute_value("data-mjx-texclass").as_deref()
				&& value ==  "PUNCT" {
					mathml.remove_attribute("data-mjx-texclass");
					mathml.set_attribute_value(SPACE_AFTER, "true");	// signal to at least Nemeth rules that this is punctuation
				}

			// the author says this is a time (e.g., intent=':time' on "9:30"), so ":" is not a ratio
			if has_intent(parent, ":time") {
				return false;
			}

			let preceding = mathml.preceding_siblings();
			let following = mathml.following_siblings();
			if preceding.is_empty() || following.is_empty() {
				return false;
			}
			let preceding_child = as_element( preceding[preceding.len()-1] );
			let following_child = as_element(following[0]);
			let is_item_end = |child: Option<&ChildOfElement>| child.is_none_or(|child| {
				let child = as_element(*child);
				return name(child) == "mo" && as_text(child).trim() == ",";
			});
			if name(preceding_child) == "mn" && is_item_end(preceding.iter().rev().nth(1)) &&
			   name(following_child) == "mn" && is_item_end(following.get(1)) {
				return true;
			}
			// only want one "∷"
			let is_before = is_proportional_before_colon(preceding.iter().rev());
			if let Some(is_before) = is_before
				&& !is_before {
					return false;
				}
			let is_before = is_before.is_some();		// move this to true/false (found/not found)
			let is_after = is_proportional_before_colon(following.iter());
			if let Some(is_after) = is_after
				&& !is_after {
					return false;
				}
			let is_after = is_after.is_some();		// move this to true/false (found/not found)
			return is_before ^ is_after;

			fn is_proportional_before_colon<'a>(siblings: impl Iterator<Item = &'a ChildOfElement<'a>>) -> Option<bool> {
				// unparsed, so we look at relative priorities to make sure the proportional operator is really the next operator
				static PROPORTIONAL_PRIORITY: LazyLock<usize> = LazyLock::new(|| OPERATORS.get("∷").unwrap().priority);
				for sibling in siblings {
					let child = as_element(*sibling);
					if name(child) == "mo" {
						let text = as_str!(as_text(child));
						match text {
							"∷" | "::" => return Some(true),		// "::" might not be canonicalized yet
							"∶" => return Some(false),
							_ => {
								if let Some(op) = OPERATORS.get(text)
									&& op.priority < *PROPORTIONAL_PRIORITY {
										return None;		// no "∷"
									}
							},
						}
					}
				}
				return None;
			}
		}


		/// Returns true if it detects that this is likely coming from mhchem:
		/// v3: msub/msup/msubsup with mpadded width=0/mphantom/mi=A)
		/// v4: msub/msup/msubsup with mrow/mrow/mpadded width=0/mphantom/mi=A)
		/// This should be called with 'mrow' being the outer mrow
		fn is_from_mhchem_hack(mathml: Element) -> bool {
			assert!(name(mathml) == "mrow" || name(mathml) == "mpadded");
			assert_eq!(mathml.children().len(), 1);
			let parent = get_parent(mathml);
			let parent_name = name(parent);
			if !(parent_name == "msub" || parent_name == "msup" || parent_name == "msubsup") {
				return false;
			}

			let mpadded = if name(mathml) == "mrow" {
				let mrow = as_element(mathml.children()[0]);
				if !(name(mrow) == "mrow" && mrow.children().len() == 1) {
					return false;
				}
				let child = as_element(mrow.children()[0]);
				if name(child) != "mpadded" {
					return false;
				}
				child
			} else {
				mathml
			};
			if let Some(width) = mpadded.attribute_value("width").as_deref() {
				if width != "0" {
					return false;
				}
			} else {
				return false;
			}

			if mpadded.children().len() != 1 {
				return false;		// it hasn't been cleaned yet, so it can be empty
			}
			let mphantom = as_element(mpadded.children()[0]);
			if !(name(mphantom) == "mphantom" && mphantom.children().len() == 1) {
				return false;
			}

			let child = as_element(mphantom.children()[0]);
			return name(child) == "mi" && as_text(child) == "A";
		}

		/// 'text' is potentially one of the many Unicode whitespace chars. Estimate the width in ems
		fn white_space_em_width(text: &str) -> f64 {
			assert!(IS_WHITESPACE.is_match(text));
			let mut width = 0.0;
			for ch in text.chars() {
				width += match ch {
					' ' | '\u{00A0}' | '\u{1680}' | ' ' => 0.7,	// space, non-breaking space, Ogham space mark, figure space
					' ' | ' ' => 0.5,						// en quad, en space
					' ' | ' ' => 1.0,						// em quad, em space
					' ' => 1.0/3.0,							// three per em space
					' ' | ' ' => 0.25,						// four per em space, punctuation space (wild guess)
					' ' | ' ' => 3.0/18.0,					// six per em space, thin space
					' ' => 1.0/18.0,						// hair space
					' ' => 0.3,								// narrow no-break space (half a regular space?)
					' ' => 4.0/18.0,						// medium math space
					'　' => 1.5,							// Ideographic Space
					_ => 0.7,								// shouldn't happen
				}
			}
			return width;
		}

		/// An mtext that is an abbreviation with a period ("\text{ c.}") becomes what `\mathrm{c.}` and `\ c.` become:
		/// one mi with the periods in its text. The spaces around it become space attributes, as whitespace elements do.
		/// In elementary math, it stays an mtext: a word (e.g., the units in "3 lb. 12 oz.") has a column of its own.
		/// Returns true if the mtext was changed.
		fn convert_abbreviation_mtext(mtext: Element) -> bool {
			let text = as_str!(as_text(mtext)).to_string();
			let trimmed = text.trim();
			if !is_abbreviation_with_period(trimmed) || has_arg_or_intent(mtext) || CanonicalizeContext::is_in_elem_math(mtext) {
				return false;
			}
			let leading = &text[..text.len() - text.trim_start().len()];
			if !leading.is_empty() && mtext.attribute("data-previous-space-width").is_none() {
				mtext.set_attribute_value("data-previous-space-width", &white_space_em_width(leading).to_string());
			}
			let trailing = &text[text.trim_end().len()..];
			if !trailing.is_empty() && mtext.attribute("data-following-space-width").is_none() {
				mtext.set_attribute_value("data-following-space-width", &white_space_em_width(trailing).to_string());
			}
			mtext.set_text(trimmed);
			set_mathml_name(mtext, "mi");
			return true;
		}

		/// The children of an mrow that are an abbreviation with periods written as letters and periods
		/// (`\mathrm{c.}`, `\mathrm{m.p.h.}`, `\mathrm{yd.}` split into letters by some converters).
		/// Returns the abbreviation's text, the index after its last period, and whether it has two or more periods.
		/// Several one-letter mi's (in a part between periods) must all be upright: in italic they are a product.
		/// Returns None if a letter follows the last period ("m.p.h") or a part isn't letters.
		fn abbreviation_in_children(children: &[ChildOfElement], start: usize) -> Option<(String, usize, bool)> {
			let is_period = |el: Element| matches!(as_str!(name(el)), "mo" | "mi") && as_text(el) == ".";
			let is_letters = |el: Element| name(el) == "mi" && !has_arg_or_intent(el) &&
							as_str!(as_text(el)).chars().all(|ch| ch.is_ascii_alphabetic()) && !as_text(el).is_empty();
			let is_upright = |el: Element| el.attribute_value("mathvariant").as_deref() == Some("normal");
			let mut text = String::new();
			let mut n_periods = 0;
			let mut i = start;
			let has_space_before = |el: Element| el.attribute_value("data-previous-space-width")
											.is_some_and(|width| width.parse::<f64>().unwrap_or(0.0) >= 0.5);
			loop {
				// a part: one mi of letters, or one-letter upright mi's. A space after a period ends the abbreviation.
				let part_start = i;
				if n_periods > 0 && i < children.len() && has_space_before(as_element(children[i])) {
					break;
				}
				while i < children.len() && is_letters(as_element(children[i])) {
					i += 1;
				}
				if i == part_start {
					break;
				}
				if i - part_start > 1 &&
				   !children[part_start..i].iter().all(|child| {
						let child = as_element(*child);
						is_upright(child) && as_text(child).len() == 1
				   }) {
					return None;
				}
				if i == children.len() || !is_period(as_element(children[i])) {
					return None;		// no period, or letters after the last period ("m.p.h")
				}
				for child in &children[part_start..i] {
					text.push_str(as_str!(as_text(as_element(*child))));
				}
				text.push('.');
				n_periods += 1;
				i += 1;
			}
			if n_periods == 0 {
				return None;
			}
			return Some((text, i, n_periods > 1));
		}

		/// True if every letter of the abbreviation at `children[start..end]` is upright: an mi with more than one letter
		/// (and no mathvariant other than "normal"), or one with mathvariant="normal".
		fn is_upright_abbreviation(children: &[ChildOfElement], start: usize, end: usize) -> bool {
			return children[start..end].iter().all(|child| {
				let child = as_element(*child);
				if name(child) != "mi" || as_text(child) == "." {
					return true;
				}
				return match child.attribute_value("mathvariant").as_deref() {
					Some("normal") => true,
					Some(_) => false,
					None => as_text(child).len() > 1,
				};
			});
		}

		/// An mrow whose children are an abbreviation with periods (`\mathrm{c.}`, `\mathrm{yd.}`) becomes one mi with that
		/// text. Its letters must be upright unless it has two or more periods ("m.p.h.") or the mrow is an argument of
		/// a fraction or script (`\frac{w.}{v.}`): otherwise "c." might be a letter followed by a period.
		/// Returns true if the mrow was changed.
		fn convert_abbreviation_mrow(mrow: Element, children: &[ChildOfElement]) -> bool {
			lift_letter_wrappers(children);
			let Some((text, end, is_dotted)) = abbreviation_in_children(children, 0) else {
				return false;
			};
			if end != children.len() {
				return false;
			}
			let is_argument = mrow.parent().and_then(|parent| parent.element())
								.is_some_and(|parent| !matches!(as_str!(name(parent)), "mrow" | "math" | "mstyle" | "mpadded"));
			if !(is_dotted || is_argument || is_upright_abbreviation(children, 0, end)) {
				return false;
			}
			if let Some(width) = as_element(children[end - 1]).attribute_value("data-following-space-width") &&
			   mrow.attribute("data-following-space-width").is_none() {
				mrow.set_attribute_value("data-following-space-width", as_str!(width));
			}
			set_mathml_name(mrow, "mi");
			mrow.clear_children();
			mrow.set_text(&text);
			return true;
		}

		/// Temml writes an upright letter as `<mrow><mi mathvariant="normal">c</mi><mspace/></mrow>`: the mspace is gone
		/// by now, but the mrow isn't lifted until later. Lift the mrows around single letters so that the letters
		/// of an abbreviation are siblings of its periods.
		fn lift_letter_wrappers(children: &[ChildOfElement]) {
			for child in children {
				let child = as_element(*child);
				if name(child) == "mrow" && child.children().len() == 1 &&
				   let Some(letter) = child.children()[0].element() &&
				   name(letter) == "mi" && as_text(letter).len() == 1 &&
				   as_str!(as_text(letter)).chars().all(|ch| ch.is_ascii_alphabetic()) &&
				   CanonicalizeContext::is_ok_to_merge_mrow_child(child) {
					CanonicalizeContext::lift_single_child(child, letter);
				}
			}
		}

		/// Letters and periods in an mrow that are an abbreviation ("1\ c.", "10\ m.p.h.", "2.5\ \mathrm{sq}.\ inch")
		/// become one mi with the periods in its text. A period after a letter usually ends a sentence or is a decimal
		/// point, so spaces have to show it is an abbreviation:
		/// * a space before it, and after it the end of the mrow, a space, or an operator ("1\ c.+1\ c.", 10-25); or
		/// * an upright word followed by a space ("lat.\ 30°", 10-19)
		fn merge_abbreviations(children: &mut Vec<ChildOfElement>) {
			lift_letter_wrappers(children);
			let has_space_before = |el: Element| el.attribute_value("data-previous-space-width")
											.is_some_and(|width| width.parse::<f64>().unwrap_or(0.0) >= 0.5);
			let has_space_after = |el: Element| el.attribute_value("data-following-space-width")
											.is_some_and(|width| width.parse::<f64>().unwrap_or(0.0) >= 0.5);
			let mut i = 0;
			while i < children.len() {
				let Some((text, end, is_dotted)) = abbreviation_in_children(children, i) else {
					i += 1;
					continue;
				};
				let first = as_element(children[i]);
				let last = as_element(children[end - 1]);
				let next = children.get(end).map(|child| as_element(*child));
				let is_space_after = has_space_after(last) || next.is_some_and(has_space_before);
				let is_word = !is_dotted && end - i == 2 && as_text(first).len() > 1 && is_upright_abbreviation(children, i, end);
				let is_after_letter = i > 0 && {
					let previous = as_element(children[i - 1]);
					name(previous) == "mi" && !has_space_before(first)
				};
				let is_abbreviation = !is_after_letter &&
					((has_space_before(first) && (is_space_after || next.is_none_or(|next| name(next) == "mo"))) ||
					 (is_word && is_space_after));
				if !is_abbreviation {
					i += 1;
					continue;
				}
				first.set_text(&text);
				first.remove_attribute("mathvariant");
				if let Some(width) = last.attribute_value("data-following-space-width") &&
				   first.attribute("data-following-space-width").is_none() {
					first.set_attribute_value("data-following-space-width", as_str!(width));
				}
				children.drain(i + 1..end);
				i += 1;
			}
		}

		/// Splits the leaf element into chemical elements if needed
		fn clean_chemistry_leaf(mathml: Element) -> Element {
			if !(is_chemistry_off(mathml) || mathml.attribute(MAYBE_CHEMISTRY).is_some()) {
				assert!(name(mathml)=="mi" || name(mathml)=="mtext");
				// this is a hack -- VII is more likely to be roman numeral than the molecule V I I so prevent that from happening
				// FIX: come up with a less hacky way to prevent chem element misinterpretation
				let raw = as_text(mathml);
				let text = raw.trim();
				// In a superscript or over something, two letters are also a roman numeral: Fe with IV is iron with an oxidation number, not "I" and "V"
				if (text.len() > 2 || (text.len() == 2 && is_above_base(mathml))) && is_roman_number_match(as_str!(text)) {
					return mathml;
				}
				if is_unit(mathml, as_str!(text)) {
					mathml.set_attribute_value(MAYBE_CHEMISTRY, "0");	// neutral: an energy can be part of a reaction
					return mathml;
				}
				if let Some(elements) = convert_leaves_to_chem_elements(mathml) {
					// Empty: the leaf was merged into a following script base and removed.
					if elements.is_empty() {
						return mathml;
					}
					if elements.len() > 1 && has_intent(mathml, ":chemical-formula") {
						// the intent is for all of the elements, but splitting the leaf gave its attributes to the last one
						let formula = create_mathml_element(&mathml.document(), "mrow");
						formula.set_attribute_value(INTENT_ATTR, as_str!(mathml.attribute_value(INTENT_ATTR).unwrap()));
						elements[elements.len()-1].remove_attribute(INTENT_ATTR);
						formula.append_children(&elements);
						return replace_children(mathml, vec![formula]);
					}
					// children are already marked as chemical elements					
					let answer = replace_children(mathml, elements);
					if name(answer) == "mrow" {
						answer.remove_attribute(MAYBE_CHEMISTRY);	  // was lifted, and not set -- remove and it will be computed later
					}
					return answer;
				} else {
					let likely_chemistry = likely_chem_element(mathml);
					if likely_chemistry >= 0 {
						mathml.set_attribute_value(MAYBE_CHEMISTRY, likely_chemistry.to_string().as_str());
					}
				};
			}
			return mathml;

			/// Returns true if the intent says that 'mathml' is a unit or if it is a known unit after a number (e.g., "7.4 MeV" and "572 kJ").
			/// One letter and two letters that can be elements aren't units: "2 Mg" and "2 PF" are more likely to be chemistry.
			fn is_unit(mathml: Element, text: &str) -> bool {
				let can_be_elements = text.len() == 1 || (text.len() == 2 && text.starts_with(|ch: char| ch.is_ascii_uppercase()));
				return has_intent(mathml, ":unit") ||
					   (!can_be_elements && is_known_unit_token_text(text) && is_after_number(mathml));
			}

			/// Returns true if 'mathml' comes after a number; there can be spaces between them
			fn is_after_number(mathml: Element) -> bool {
				return mathml.preceding_siblings().iter().rev()
					.map(|&sibling| as_element(sibling))
					.find(|&sibling| !(name(sibling) == "mspace" || (name(sibling) == "mtext" && as_text(sibling).trim().is_empty())))
					.is_some_and(|sibling| name(sibling) == "mn");
			}

			/// Returns true if 'mathml' (which can have a sign before it, as in "-II") is a superscript or over something
			fn is_above_base(mathml: Element) -> bool {
				let mut script = mathml;
				let preceding = mathml.preceding_siblings();
				if name(get_parent(mathml)) == "mrow" && mathml.following_siblings().is_empty() && preceding.len() == 1 &&
				   is_sign(as_element(preceding[0])) {
					script = get_parent(mathml);
				}
				let position = script.preceding_siblings().len();
				return match as_str!(name(get_parent(script))) {
					"msup" | "mover" => position == 1,
					"msubsup" | "munderover" => position == 2,
					_ => false,
				};

				fn is_sign(mathml: Element) -> bool {
					return name(mathml) == "mo" && matches!(as_text(mathml).trim(), "-" | "\u{2212}" | "+");
				}
			}
		}


		/// looks for letters followed by a pseudo-script such as x', p'q' or cm³ all inside of a single token element
		/// all letters before the pseudo-script are the base: two letters in one token element are one name ("cm")
		fn split_apart_pseudo_scripts<'a>(mi: Element<'a>) -> Option<Element<'a>> {
			static IS_DEGREES_C_OR_F: Lazy<Regex> = lazy_regex!(r"[°º][CF]");

			let text = as_text(mi);
			let text_str = as_str!(text);
			// debug!("split_apart_pseudo_scripts: start text=\"{text}\"");
			if !text_str.chars().any(is_pseudo_script_char) || IS_DEGREES_C_OR_F.is_match(text_str) {
				return None;
			}

			let document = mi.document();
			let mut result: Vec<Element> = vec![];
			let mut base_start = 0;	// byte offset in text_str where the current base starts
			let mut chars = text_str.char_indices().peekable();
			while let Some((i, ch)) = chars.next() {
				// the base is text_str[base_start..i]; it ends in a letter when the previous char is one
				let prev_is_letter = i > base_start && text_str[..i].chars().next_back().is_some_and(|c| c.is_alphabetic());
				if is_pseudo_script_char(ch) && prev_is_letter {
					// a run of pseudo-scripts is one superscript such as <mi>p''</mi>
					let mut script = String::from(ch);
					while let Some(&(_, next)) = chars.peek() &&
					      is_pseudo_script_char(next) {
						script.push(next);
						chars.next();
					}
					let base = create_mathml_element(&document, "mi");
					base.set_text(&text_str[base_start..i]);
					let mo = create_mathml_element(&document, "mo");
					mo.set_text(&script);
					let msup = create_mathml_element(&document, "msup");
					msup.append_child(base);
					msup.append_child(mo);
					result.push(msup);
					base_start = i + script.len();
				}
			}
			if result.is_empty() {
				return None;
			}
			// handle left-over text after the last pseudo-script
			if base_start < text_str.len() {
				let new_mi = create_mathml_element(&document, "mi");
				new_mi.set_text(&text_str[base_start..]);
				result.push(new_mi);
			}
			if result.len() == 1 {
				return Some( result[0] );
			} else {
				return Some( replace_children(mi, result) );
			}
		}

		/// If 'mathml' is a scripted element and has an mrow for a base,
		///   attach any prescripts to the first element in mrow
		///   attach any postscript to the last element in mrow
		/// Return the modified element (which might now be an mrow)
		fn attach_scripts_to_split_element(mathml: Element) -> Element {
			if !IsNode::is_scripted(mathml) {
				return mathml;
			}
			let base = as_element(mathml.children()[0]);
			if name(base) != "mrow" {
				return mathml;
			}
			let base_children = base.children();
			let i_last_base = base_children.len()-1;
			let last_child = as_element(base_children[i_last_base]);
			if last_child.attribute(SPLIT_TOKEN).is_none() {
				return mathml;
			}
			// debug!("attach_scripts_to_split_element -- start: \n{}", mml_to_string(mathml));
			let mut mathml_replacement = Vec::with_capacity(base_children.len());
			if name(mathml) == "mmultiscripts" {
				// pull any prescript (should be at most one prefix pair) into the first child
				let multiscripts_children = mathml.children();
				let n_multiscripts_children = multiscripts_children.len();
				if n_multiscripts_children >= 4 &&
				   name(as_element(multiscripts_children[n_multiscripts_children-3])) == "mprescripts" {		// we have potential chem prescripts
					// create a new mmultiscripts elements with first child as its base mathml's prescripts as the new element's prescripts
					let mut new_mmultiscripts_children = Vec::with_capacity(4);
					new_mmultiscripts_children.push(base_children[0]);
					base.remove_child(as_element(base_children[0]));
					new_mmultiscripts_children.push(multiscripts_children[n_multiscripts_children-3]);
					new_mmultiscripts_children.push(multiscripts_children[n_multiscripts_children-2]);
					new_mmultiscripts_children.push(multiscripts_children[n_multiscripts_children-1]);

					let new_mmultiscripts = create_mathml_element(&base.document(), "mmultiscripts");
					new_mmultiscripts.append_children(new_mmultiscripts_children);
					let likely = likely_adorned_chem_formula(new_mmultiscripts);
					new_mmultiscripts.set_attribute_value(MAYBE_CHEMISTRY, &likely.to_string());
					// debug!("attach_scripts_to_split_element -- new_mmultiscripts: \n{}", mml_to_string(new_mmultiscripts));
					if n_multiscripts_children == 4 {
						// we stripped all the children so only the (modified) base exists
						// create mrow(new_mmultiscripts, mathml[0])
						let children = vec![new_mmultiscripts, base];
						return replace_children(mathml, children);
					}
					mathml_replacement.push(new_mmultiscripts);
				}
			}

			// Add all the middle children of the base to the mrow
			base.children().iter().take(base.children().len()-1).for_each(|&child|  mathml_replacement.push(as_element(child)));

			// create a new script element with last child as its base
			let mut new_mathml_children = mathml.children();
			new_mathml_children[0] = ChildOfElement::Element(base);
			mathml.replace_children(new_mathml_children);
			mathml_replacement.push(mathml);
			// debug!("attach_scripts_to_split_element -- after adjusting ({} replacement children): \n{}", mathml_replacement.len(), mml_to_string(mathml));
			return replace_children(mathml, mathml_replacement);
		}

		/// makes sure the structure is correct and also eliminates <none/> pairs
		/// MathML core changed <none/> to <mrow/>. For now (since MathCAT has lots of "none" tests), <mrow/> => <mtext> => <none/>
		/// (used https://chem.libretexts.org/Courses/Saint_Francis_University/CHEM_113%3A_Human_Chemistry_I_(Muino)/13%3A_Nuclear_Chemistry12/13.04%3A_Nuclear_Decay)
		///
		/// The scripts come in pairs and there is at most one mprescripts (checked in assure_mathml).
		/// This also removes a trailing mprescripts (no prescripts follow it).
		fn clean_mmultiscripts(mathml: Element) -> Option<Element> {
			let mut mathml = mathml;
			let children = mathml.children();
			let n = children.len();
			let has_trailing_mprescripts = name(as_element(children[n-1])) == "mprescripts";
			if has_trailing_mprescripts || has_none_none_script_pair(&children) {
				// need to reset the children
				let mut new_children = Vec::with_capacity(n);
				new_children.push(children[0]);
				// drop none, none script pairs
				let mut i = 1;
				while i < n {
					let child = as_element(children[i]);
					let child_name = name(child);
					if child_name == "mprescripts" {
						new_children.push(children[i]);
						i += 1;
					} else if child_name == "none" && name(as_element(children[i+1])) == "none" {
						i += 2;		// found none, none pair
					} else {
						// copy pair
						new_children.push(children[i]);
						new_children.push(children[i+1]);
						i += 2;
					}
				}
				if let Some(&last) = new_children.last() && name(as_element(last)) == "mprescripts" {
					new_children.pop();
				}
				if new_children.len() == 1 {  // only the base is left
					mathml = as_element(new_children[0]);
				} else {
					mathml.replace_children(new_children);
				}
			}

			return Some(mathml);

			fn has_none_none_script_pair(children: &[ChildOfElement]) -> bool {
				let mut i = 1;
				let n = children.len();
				while i < n {
					let child = as_element(children[i]);
					let child_name = name(child);
					if child_name == "mprescripts" {
						i += 1;
					} else if i+1 < n && child_name == "none" && name(as_element(children[i+1])) == "none" {
						return true;		// found none, none pair
					} else {
						i += 2;
					}
				}
				return false;
			}
		}

		/// converts element if there is an empty subscript or superscript
		fn clean_msubsup(mathml: Element) -> Element {
			let children = mathml.children();
			let subscript = as_element(children[1]);
			let has_subscript = !(name(subscript) == "mtext" && as_text(subscript).trim().is_empty());
			let superscript = as_element(children[2]);
			let has_superscript = !(name(superscript) == "mtext" && as_text(superscript).trim().is_empty());
			if has_subscript && has_superscript {
				return mathml;
			} else if has_subscript {
				set_mathml_name(mathml, "msub");
				let children = vec![children[0], children[1]];
				mathml.replace_children(children);
				return mathml;
			} else if has_superscript {
				set_mathml_name(mathml, "msup");
				let children = vec![children[0], children[2]];
				mathml.replace_children(children);
				return mathml;
			} else {
				return as_element(children[0]);	// no scripts
			}
		}

		/// Set the text of 'leaf' to 'text' without the spaces around it.
		/// The spaces become the attributes that whitespace elements become (see 'merge_whitespace').
		fn set_text_and_space_attrs(leaf: Element, text: &str) {
			let trimmed = text.trim();
			if trimmed.is_empty() {
				leaf.set_text(text);
				return;
			}
			leaf.set_text(trimmed);
			let i_start = text.len() - text.trim_start().len();
			set_space_attr(leaf, "data-previous-space-width", &text[..i_start]);
			set_space_attr(leaf, "data-following-space-width", &text[i_start + trimmed.len()..]);
		}

		/// Record the width of 'space' in the attribute 'attr_name' if there is any space
		fn set_space_attr(el: Element, attr_name: &str, space: &str) {
			if !space.is_empty() {
				el.set_attribute_value(attr_name, white_space_em_width(space).to_string().as_str());
			}
		}

		/// Clean up a leaf that has a number together with its currency symbol or unit. 'leaf' becomes an mrow of the parts.
		/// This is for common cases of bad MathML; it isn't meant to find every amount or unit in some text.
		///
		/// Informally, the entire text must be one of these ('?' means optional; spaces are allowed between the parts):
		/// ```text
		///   currency                              "$" (it just becomes an 'mi')
		///   sign? country? currency amount        "$5", "-$5", "US$5", "$5M"
		///   sign? amount currency                 "5€", "1 €", "5 M€"
		///   sign? digits currency digits          "1€23"
		///   sign? number unit power?              "5 kg", "-5kg", "3 m²"     (only if 'split_units')
		///
		///   sign:     - − + ±   ("−" becomes "-")
		///   country:  one to three capital letters
		///   currency: a key of 'CurrencySymbols' in the speech language's definitions
		///   amount:   a digit (or "." or "," and a digit) and then anything except a currency symbol
		///   number:   starts and ends with a digit and has no letters, except for an exponent: "1,000.5", ".5", "10 000", "1.5e3"
		///   unit:     a unit in the speech language's definitions. It can have a space or a prefix: "fl oz", "ml".
		///             Exceptions: "am", "a.m.", and "p.m." (times), and characters that are superscripts ("°", "′").
		///             The space before it is needed if it might be hex digits, an ordinal, or millions: "3A", "3rd", "5M"
		///   power:    superscript characters: "²", "⁻¹". The unit and power become an 'msup'.
		/// ```
		/// The spaces aren't part of the text of any of the parts: the width of a space is recorded on the part that follows it.
		/// (Spaces at the end are recorded on the last part.)
		///
		/// Returns 'None' (and doesn't change 'leaf') if the text is anything else, including just a number.
		fn split_number_and_units(leaf: Element, split_units: bool) -> Option<Element> {
			if leaf.attribute_value(INTENT_ATTR).as_deref().is_some_and(|intent| !intent_is_property_only(intent)) {
				return None;		// the intent is about the text as a whole
			}
			let leaf_text = as_text(leaf);
			let text = as_str!(leaf_text);
			if is_currency_symbol(text.trim()) {
				set_mathml_name(leaf, "mi");
				return Some(leaf);
			}
			let is_number_char = |ch: char| ch.is_numeric() && !is_pseudo_script_char(ch);	// the "²" in "m²" isn't part of a number
			let mut i_number = text.find(is_number_char)?;
			let (i_last_digit, last_digit) = text.char_indices().rfind(|&(_, ch)| is_number_char(ch))?;
			let i_after = i_last_digit + last_digit.len_utf8();
			if text[..i_number].ends_with(['.', ',']) {
				i_number -= 1;		// ".5"
			}
			let before = &text[..i_number];

			let sign = before.trim_start().chars().next().filter(|ch| matches!(ch, '-' | '\u{2212}' | '+' | '±'));
			let after_sign = match sign {
				None => before,
				Some(sign) => &before.trim_start()[sign.len_utf8()..],
			};
			let (country, symbol_before) = split_country(after_sign);
			let has_currency_before = is_currency_symbol(symbol_before.trim());
			if !symbol_before.trim().is_empty() && !has_currency_before {
				return None;		// letters before a number are more likely a name ("A4")
			}
			// With a currency symbol, everything else is the amount: "$5M" and "5M$" are five million dollars.
			let amount = text[i_number..].trim_end();
			let i_after = if is_currency_symbol(text[i_after..].trim()) {
				i_after
			} else if let Some(amount) = amount.strip_suffix(|ch: char| is_currency_symbol(ch.encode_utf8(&mut [0; 4]))) {
				i_number + amount.trim_end().len()
			} else if has_currency_before {
				i_number + amount.len()
			} else {
				i_after
			};
			let (number, after, cents) = match split_cents(amount) {
				Some(parts) if !has_currency_before => parts,
				_ => (&text[i_number..i_after], &text[i_after..], ""),
			};
			let has_currency_after = is_currency_symbol(after.trim());
			if contains_currency(number) || (!has_currency_before && !has_currency_after && !is_plain_number(number)) {
				return None;
			}
			if !after.trim().is_empty() && !has_currency_after &&
			   (!split_units || !is_unit_after_number(after)) {
				return None;
			}
			if !has_currency_before && after.trim().is_empty() {
				return None;		// just a number
			}

			// Each part starts with the space after the previous part, so the space goes on what follows it.
			// The invisible times is added when the mrow is parsed, so "-$5" is grouped the same as when it is separate elements.
			let doc = leaf.document();
			let mut children: Vec<Element> = Vec::with_capacity(4);
			for (element_name, part, is_unit) in [
				("mo", &before[..before.len() - after_sign.len()], false),
				("mi", country, false),
				("mi", symbol_before.trim_end(), false),
				("mn", &text[before.trim_end().len()..i_number + number.len()], false),
				("mi", after, !has_currency_after),
				("mn", cents, false),
			] {
				let part_text = part.trim();
				if !part_text.is_empty() {
					let child = if is_unit {create_unit(doc, part_text)} else {create_mathml_element(&doc, element_name)};
					if !is_unit {
						child.set_text(if part_text == "\u{2212}" {"-"} else {part_text});
					}
					set_space_attr(child, "data-previous-space-width", &part[..part.len() - part.trim_start().len()]);
					children.push(child);
				}
			}
			set_space_attr(children[children.len()-1], "data-following-space-width", &text[text.trim_end().len()..]);
			set_mathml_name(leaf, "mrow");
			leaf.set_attribute_value(CHANGED_ATTR, ADDED_ATTR_VALUE);
			leaf.replace_children(children);
			return Some(leaf);

			/// "US$" => ("US", "$"). The first part is empty if there is no country or if the speech language has a name for "US$".
			fn split_country(symbol: &str) -> (&str, &str) {
				static COUNTRY: Lazy<Regex> = lazy_regex!(r"^\s*[A-Z]{1,3}");
				if !is_currency_symbol(symbol.trim()) && let Some(country) = COUNTRY.find(symbol) {
					let (country, rest) = symbol.split_at(country.end());
					if is_currency_symbol(rest.trim()) {
						return (country, rest);
					}
				}
				return ("", symbol);
			}

			/// "1€23" => ("1", "€", "23") -- the symbol is where a decimal point would be
			fn split_cents(amount: &str) -> Option<(&str, &str, &str)> {
				static CENTS: Lazy<Regex> = lazy_regex!(r"^(\d+)(\s*\D)(\s*\d+)$");
				let (_, [whole, symbol, cents]) = CENTS.captures(amount)?.extract();
				return if is_currency_symbol(symbol.trim()) {Some((whole, symbol, cents))} else {None};
			}

			/// True if there are no letters (other than an exponent such as "1.5e3") in 'number'
			fn is_plain_number(number: &str) -> bool {
				static EXPONENT: Lazy<Regex> = lazy_regex!(r"^[\d.,]+[eE][-+\u{2212}]?\d+$");
				return !number.chars().any(char::is_alphabetic) || EXPONENT.is_match(number);
			}

			/// Unit names can have spaces in them ("fl oz"). They might be non-breaking spaces.
			/// Degrees Celsius and Fahrenheit are single characters (see 'merge_degrees_C_F').
			fn normalize_unit(text: &str) -> String {
				let text = text.split_whitespace().collect::<Vec<&str>>().join(" ");
				return match text.as_str() {
					"°C" | "° C" | "ºC" => "℃".to_string(),
					"°F" | "° F" | "ºF" => "℉".to_string(),
					_ => text,
				};
			}

			/// "am" is a unit (arcminute), but "5 am" is more likely a time. "5 p.m." is certainly a time.
			fn is_unit(text: &str) -> bool {
				return !matches!(text, "am" | "am." | "a.m." | "p.m.") && is_known_unit_token_text(&normalize_unit(text)) &&
					!text.chars().all(is_pseudo_script_char);		// "°", "′", etc., are superscripts
			}

			/// "m²" => ("m", "²")
			fn split_unit_power(text: &str) -> (&str, &str) {
				let is_power_char = |ch: char| matches!(ch, '²' | '³' | '¹' | '\u{2070}' | '\u{2074}'..='\u{207B}');
				return text.split_at(text.trim_end_matches(is_power_char).len());
			}

			/// 'text' is everything after the number, including the space
			fn is_unit_after_number(text: &str) -> bool {
				let (unit, _) = split_unit_power(text.trim());
				return is_unit(unit) && (text.starts_with(char::is_whitespace) || !is_ambiguous_without_space(unit));
			}

			/// Without a space, letters after a number might be hex digits ("3A", "5cd", "101b"), an ordinal ("3rd"),
			/// or millions ("5M"). Hex digits are either all lower case or all upper case, so "20dB" isn't one.
			fn is_ambiguous_without_space(unit: &str) -> bool {
				let unit = unit.trim_end_matches('.');		// it might be at the end of a sentence
				return matches!(unit, "rd" | "M") ||
					(unit.chars().all(|ch| ch.is_ascii_hexdigit()) &&
					 (unit.chars().all(|ch| ch.is_ascii_lowercase()) || unit.chars().all(|ch| ch.is_ascii_uppercase())));
			}

			/// Create the element for a unit. "m²" becomes a superscript.
			fn create_unit<'a>(doc: Document<'a>, text: &str) -> Element<'a> {
				let (unit, power) = split_unit_power(text);
				let mi = create_mathml_element(&doc, "mi");
				mi.set_text(&normalize_unit(unit));
				add_unit_property(mi);
				if power.is_empty() {
					return mi;
				}
				let mo = create_mathml_element(&doc, "mo");
				mo.set_text(power);
				let msup = create_mathml_element(&doc, "msup");
				msup.append_children([mi, mo]);
				return msup;
			}
		}

		/// Returns true if a sibling of `mathml` can be merged into it (the sibling is deleted) -- see `ELEMENTS_WITH_ROW_OF_CHILDREN`
		fn can_merge_sibling(mathml: Element) -> bool {
			return ELEMENTS_WITH_ROW_OF_CHILDREN.contains(as_str!(name(get_parent(mathml))));
		}

		/// If arg is "arc" (with optional space), merge the following element in if a trig function (sibling is deleted)
		fn merge_arc_trig(leaf: Element) -> Option<Element> {
			assert!(is_leaf(leaf));
			let leaf_text = as_text(leaf);
			if !(leaf_text == "arc" || leaf_text == "arc " || leaf_text == "arc " /* non-breaking space */ ) ||
			   !can_merge_sibling(leaf) {
				return None;
			}

			// allow one space between "arc" and the trig name (e.g., "arc\,cos")
			let following_siblings = leaf.following_siblings();
			let mut following_sibling = as_element(*following_siblings.first()?);
			let mut whitespace = None;
			if name(following_sibling) == "mspace" ||
			   (name(following_sibling) == "mtext" && as_text(following_sibling).trim().is_empty()) {
				whitespace = Some(following_sibling);
				following_sibling = as_element(*following_siblings.get(1)?);
			}
			let following_sibling_name = name(following_sibling);
			if !(following_sibling_name == "mi" || following_sibling_name == "mo" || following_sibling_name == "mtext") {
				return None;
			}
			if has_intent(following_sibling, ":unit") {
				return None;		// "arc sec" is a unit, not the inverse of secant
			}

			return crate::definitions::SPEECH_DEFINITIONS.with(|definitions| {
				// change "arc" "cos" to "arccos" -- we look forward because calling loop stores previous node
				let following_text = as_text(following_sibling);
				if definitions.borrow().get_hashset("TrigFunctionNames").unwrap().contains(as_str!(following_text)) {
					let new_text = "arc".to_string() + as_str!(following_text);
					set_mathml_name(leaf, "mi");
					leaf.set_text(&new_text);
					if let Some(ws) = whitespace {
						ws.remove_from_parent();
					}
					following_sibling.remove_from_parent();
					return Some(leaf);
				}
				return None;
			})
		}

		/// Convert "||" to "‖", if in single element or in repeated 'mo's (but not "|x||y|" or "{x ||x|>0}")
		fn merge_vertical_bars(leaf: Element) -> Option<Element> {
			assert!(is_leaf(leaf));
			let leaf_text = as_text(leaf);
			if leaf_text == "||" {
				leaf.set_text("‖");		// U+2016
				return Some(leaf);
			} else if leaf_text != "|" || !can_merge_sibling(leaf) {
				return None;
			}
			let following_siblings = leaf.following_siblings();
			if following_siblings.is_empty() {
				return None;
			}

			let following_sibling = as_element(following_siblings[0]);
			if name(following_sibling) != "mo" || as_text(following_sibling) != "|" {
				return None
			}

			// have "||" -- if there a single "|" on left, rule out merge
			let preceding_siblings = leaf.preceding_siblings();
			if preceding_siblings.iter().any(|&child| {
				let child = as_element(child);
				return name(child) == "mo" && as_text(child) == "|";
			}) {
				return None;		// found "|" on left
			}

			if following_siblings.len() > 1 {
				let following_siblings = &following_siblings[1..];
				// if there are an odd number of "|"s to the right, rule out the merge
				if !(following_siblings.iter().filter(|&&child| {
					let child = as_element(child);
					return name(child) == "mo" && as_text(child) == "|";
				}).count()).is_multiple_of(2) {
					return None;
				}
			}

			// didn't find any
			leaf.set_text("‖");		// U+2016
			following_sibling.remove_from_parent();
			return Some(leaf);
		}

		/// merge a following mstyle that has the same attrs and values (in any order).
		/// A style applies to each child, so nothing changes if two are merged. That isn't true for 'intent' and 'arg':
		/// they are about the element as a whole, so an mstyle with one of them is never merged.
		fn merge_adjacent_similar_mstyles(mathml: Element) {
			// The comparison is quadratic, so limit it to avoid DOS attacks. Real mstyles have only a few attributes.
			const MAX_ATTRS_TO_COMPARE: usize = 25;

			if !can_merge_sibling(mathml) {
				// FIX: look to see if all of the children (might be more than just the adjacent one) have the same attr and then pull them up to the parent
				return;		// can't remove subsequent child 
			}
			let following_siblings = mathml.following_siblings();
			if following_siblings.is_empty() {
				return;
			}
			let following_element = as_element(following_siblings[0]);
			if name(following_element) != "mstyle" {
				return;
			}
			let attrs = mathml.attributes();
			if attrs.len() > MAX_ATTRS_TO_COMPARE {
				return;
			}
			let are_same = attrs.len() == following_element.attributes().len() &&
				!has_arg_or_intent(mathml) &&
				attrs.iter().all(|attr| following_element.attribute_value(as_qname!(attr.name()))
												.is_some_and(|value| value == attr.value()));
			if are_same {
				mathml.append_children(following_element.children());
				following_element.remove_from_parent();
			}
		}

		fn convert_mfenced_to_mrow(mfenced: Element) -> Element {
			// The '<'/'>' replacements are because WIRIS uses them out instead of the correct chars in its template
			let open_raw = mfenced.attribute_value("open");
			let open = open_raw.as_deref().unwrap_or("(").replace('<', "⟨");
			let close_raw = mfenced.attribute_value("close");
			let close = close_raw.as_deref().unwrap_or(")").replace('>', "⟩");
			// debug!("open={}, close={}", open, close);
			let separators_raw = mfenced.attribute_value("separators");
			let separators: Vec<char> = separators_raw.as_deref().unwrap_or(",").chars().filter(|ch| !ch.is_whitespace()).collect();
			set_mathml_name(mfenced, "mrow");
			mfenced.remove_attribute("open");
			mfenced.remove_attribute("close");
			mfenced.remove_attribute("separators");
			let children = mfenced.children();
			let mut new_children = Vec::with_capacity(2*children.len() + 1);
			if !open.is_empty() {
				new_children.push(ChildOfElement::Element( create_mo(mfenced.document(), &open, MFENCED_ATTR_VALUE)) );
			}
			if !children.is_empty() {
				new_children.push(children[0]);
				for (i, child) in children[1..].iter().enumerate() {
					if let Some(&sep) = separators.get(i).or_else(|| separators.last()) {
            		    new_children.push(ChildOfElement::Element( create_mo(mfenced.document(), &sep.to_string(), MFENCED_ATTR_VALUE)) );
					}
					new_children.push(*child);
				}
			}
			if !close.is_empty() {
				new_children.push(ChildOfElement::Element( create_mo(mfenced.document(), &close, MFENCED_ATTR_VALUE)) );
			}
			mfenced.replace_children(new_children);
			return mfenced;
		}

		fn is_roman_number_match(text: &str) -> bool {
			let text = text.trim();
			return UPPER_ROMAN_NUMERAL.is_match(text) || LOWER_ROMAN_NUMERAL.is_match(text);
		}

		/// Return true if 'element' (which is syntactically a roman numeral) is only inside mrows and
		///  if its length is < 3 chars, then there is another roman numeral near it (separated by an operator).
		/// We want to rule out something like 'm' or 'cm' being a roman numeral.
		/// Note: this function assumes 'mathml' is a Roman Numeral, and optimizes operations based on that.
		/// Note: Nemeth has some rules about roman numerals (capitalization and punctuation after)
		fn is_roman_numeral_number_context(mathml: Element) -> bool {
			assert!(name(mathml)=="mtext" || name(mathml)=="mi");
			// a function name such as Spanish "mcd" (máximo común divisor) is not a number,
			// nor is a name followed by function application (U+2061),
			// nor is a lower case name followed by "(" such as Portuguese "mdc(12, 18)"
			let raw = as_text(mathml);
			let raw_text = raw.trim();
			if crate::definitions::is_function_name(raw_text) {
				return false;
			}
			// Generators wrap "\mathrm{I}" (Temml: <mrow><mi>I</mi><mspace/></mrow>; MathJax: an mrow; Temml: an mpadded),
			//   so the context is around the wrapper
			//   and the "(" might start an mrow (Temml: <mrow><mpadded><mi>mcd</mi></mpadded><mrow><mo>(</mo>...)
			let context = roman_numeral_context(mathml);
			if let Some(next) = context.following_siblings().first() &&
			   let Some(mut next) = next.element() {
				while name(next) == "mrow" && let Some(first) = next.children().first().and_then(|child| child.element()) {
					next = first;
				}
				if name(next) == "mo" {
					let next_text = as_text(next);
					let next_text = next_text.trim();
					if next_text == "\u{2061}" ||
					   (next_text == "(" && !raw_text.bytes().any(|b| b.is_ascii_uppercase())) {
						return false;
					}
				}
			}
			let mut parent = mathml;
			loop {
				let child = parent;
				parent = get_parent(parent);
				let current_name = name(parent);
				if current_name == "math" {
					break;
				} else if current_name == "msup" || current_name == "mmultiscripts" {
					// could be a oxidation state in a Chemical formula
					let children = parent.children();
					// make sure that 'mathml' is a postscript superscript (mhchem's Fe^{III}_2 has the pairs (none, III) and (2, none))
					if current_name == "mmultiscripts" {
						let index = children.iter().position(|c| c.element() == Some(child));
						let before_prescripts = children.iter()
							.position(|c| c.element().is_some_and(|e| name(e) == "mprescripts"))
							.unwrap_or(children.len());
						if !index.is_some_and(|i| i >= 2 && i.is_multiple_of(2) && i < before_prescripts) {
							return false;
						}
					}
					let base = as_element(children[0]);
					if is_chemical_element(base) {
						break;
					} else {
						return false;
					}
				} else if current_name == "semantics" {
					break;			// KaTeX's annotated output: semantics is replaced by its first child later
				} else if !matches!(as_str!(current_name), "mrow" | "mpadded" | "mstyle") {
					return false;	// mpadded and mstyle haven't been removed yet
				}
			}

			let raw = as_text(mathml);
			let text_ns = raw.trim();
			let text = text_ns.as_bytes();	// note: we know it is all ASCII chars
			// if roman numeral is in superscript and we get here, then it had a chemical element base, so we accept it
			// note: you never has a state = I; if two letters, it must be 'II'.
			if text.len() > 2  || 
			   ((name(parent) =="msup" || name(parent) == "mmultiscripts") && text.len()==2 && text==*b"II") {
				return true;
			} else {
				let is_upper_case = text[0].is_ascii_uppercase();	// safe since we know it is a roman numeral
				let mut preceding = context.preceding_siblings();
				let mut following = context.following_siblings();
				if is_upper_case {
					// parentheses right next to the numeral ("(I+II)") give no context, so ignore them for the "no context" test
					while preceding.last().is_some_and(|c| is_paren(*c)) {
						preceding.pop();
					}
					let leading_parens = following.iter().take_while(|c| is_paren(**c)).count();
					following.drain(..leading_parens);
				}
				if preceding.is_empty() && following.is_empty() {
					return false;		// no context and too short to confirm it is a roman numeral
				}
				if preceding.is_empty() {
					return is_roman_numeral_adjacent(following.iter(), is_upper_case);
				}
				if following.is_empty() {
					return is_roman_numeral_adjacent(preceding.iter().rev(), is_upper_case);
				}
				return is_roman_numeral_adjacent(preceding.iter().rev(), is_upper_case) &&
					   is_roman_numeral_adjacent(following.iter(), is_upper_case);
			}

			fn is_paren(child: ChildOfElement) -> bool {
				if let Some(element) = child.element() &&
				   name(element) == "mo" {
					return matches!(as_text(element).trim(), "(" | ")");
				}
				return false;
			}

			/// The outermost wrapper (mrow, mpadded, or mstyle) whose only child (spaces aside) is 'mathml' (or 'mathml' if none)
			fn roman_numeral_context(mathml: Element) -> Element {
				let mut context = mathml;
				while let Some(parent) = context.parent().and_then(|parent| parent.element()) &&
					  matches!(as_str!(name(parent)), "mrow" | "mpadded" | "mstyle") &&
					  parent.children().iter().filter_map(|child| child.element())
							.filter(|child| !is_space_element(*child))
							.all(|child| child == context) {
					context = parent;
				}
				return context;
			}

			/// An mspace, or an mtext that is only whitespace
			fn is_space_element(el: Element) -> bool {
				return name(el) == "mspace" || (name(el) == "mtext" && as_text(el).trim().is_empty());
			}

			/// The text of a sibling that might be a Roman numeral. Siblings after the numeral haven't been cleaned yet,
			///   so look inside a wrapper (an mrow, mpadded, or mstyle; spaces aside) of one mi, or of one-letter mi's
			///   (KaTeX's "\mathrm{II}"). Returns None if it isn't one of those.
			fn roman_numeral_candidate_text(el: Element) -> Option<String> {
				if matches!(as_str!(name(el)), "mi" | "mn" | "mtext") {
					return Some(as_str!(as_text(el)).trim().to_string());
				}
				if !matches!(as_str!(name(el)), "mrow" | "mpadded" | "mstyle") {
					return None;
				}
				let children: Vec<Element> = el.children().iter().filter_map(|child| child.element())
										.filter(|child| !is_space_element(*child)).collect();
				if children.len() == 1 {
					return roman_numeral_candidate_text(children[0]);
				}
				if !children.is_empty() && children.iter().all(|child| name(*child) == "mi" && as_text(*child).len() == 1) {
					return Some(children.iter().map(|child| as_str!(as_text(*child)).to_string()).collect());
				}
				return None;
			}

			/// make sure all the non-mo leaf siblings are roman numerals
			/// 'mo' should only be '+', '-', '=', '<', '≤', '>', '≥' (and, for upper case, '(' and ')') -- unlikely someone is doing anything sophisticated
			fn is_roman_numeral_adjacent<'a, I>(siblings: I, must_be_upper_case: bool) -> bool
					where I: Iterator<Item = &'a ChildOfElement<'a>> {		
				let mut found_match = false;				// guard against no siblings
				let mut last_was_roman_numeral = true;	// started at roman numeral
				// debug!("start is_roman_numeral_adjacent");
				for child in siblings {
					let maybe_roman_numeral = as_element(*child);
					// debug!("maybe_roman_numeral: {}", mml_to_string(maybe_roman_numeral));
					match as_str!(name(maybe_roman_numeral)) {
						"mo" => {
							let text = as_text(maybe_roman_numeral);
							// Parentheses are transparent: they don't change whether the last thing was a numeral, so
							//   "(I+II)+V" works and "I(II)" is still rejected (implicit multiplication).
							// Only upper case: lower case such as "(c+d)" is much more likely to be variables.
							if must_be_upper_case && matches!(text.trim(), "(" | ")") {
								continue;
							}
							if !last_was_roman_numeral {
								debug!("maybe_roman_numeral (mo): not last was roman numeral");
								return false;
							}
							// ",", "." omitted — [c,d] triggers this if "," is present
							// "−" (U+2212): siblings after the numeral haven't been cleaned yet
							if !matches!(as_str!(text), "+" | "-" | "−" | "=" | "<" | "≤" | ">" | "≥") {
								return false;
							}
							last_was_roman_numeral = false;
						},
						"mspace" | "mphantom" => {},
						_ => {
							let Some(text) = roman_numeral_candidate_text(maybe_roman_numeral) else {
								return false;
							};
							if text.is_empty() {
								continue;		// whitespace
							}
							if last_was_roman_numeral {
								return false;		// no implicit multiplication (or whatever)
							}
							if !(( must_be_upper_case && UPPER_ROMAN_NUMERAL.is_match(&text)) ||
								 (!must_be_upper_case && LOWER_ROMAN_NUMERAL.is_match(&text)) ) {
								return false;
							};
							found_match = true;
							last_was_roman_numeral = true;
						}
					}
				}
				return found_match;
			}
		}

		/// Merge adjacent mtext by increasing the width of the first mtext
		/// The resulting merged whitespace is put on the previous child, or if there is one, on the following child
		/// 
		/// Note: this should be called *after* the mo/mtext cleanup (i.e., after the MathML child cleanup loop).
		fn merge_whitespace(children: &mut Vec<ChildOfElement>) {
			if children.is_empty() {
				return;
			}

			let mut i = 0;
			let mut previous_mtext_with_width: Option<Element<'_>> = None;  // prefer to spacing on previous mtext
			let mut whitespace: Option<f64> = None;
			while i < children.len() {
				let child = as_element(children[i]);
				let is_child_whitespace = name(child) == "mtext" && as_text(child) == "\u{00A0}";
				// debug!("merge_whitespace: i={}, whitespace={:?}, mtext set={} {}",
				// 		i, whitespace, previous_mtext_with_width.is_some(), mml_to_string(child));
				if is_child_whitespace {
					// update the running total of whitespace
					let child_width = child.attribute_value("data-width").as_deref().unwrap_or("0")
																					.parse::<f64>().unwrap_or(0.0)	;
					whitespace = match whitespace {
						None => Some(child_width),
						Some(w) => Some(w + child_width),
					};
					if children.len() == 1 {
						i += 1;							// don't remove only child
					} else {
						children.remove(i);		// remove the current child (don't inc 'i')
					}
				} else if let Some(ws) = whitespace {
					// done with sequence of whitespaces
					if let Some(prev_mtext) = previous_mtext_with_width {
						// prefer to set on previous mtext
						prev_mtext.set_attribute_value("data-following-space-width", (ws).to_string().as_str());
						previous_mtext_with_width = None;
					} else {
						// if the space is significant, set it on the current child
						child.set_attribute_value("data-previous-space-width", ws.to_string().as_str());
						if name(child) == "mtext" {
							previous_mtext_with_width = Some(child);
						}
					}
					whitespace = None;
					i += 1;
				} else {
					i += 1;
					previous_mtext_with_width = None;
				}
			}
			// debug!("  after loop: whitespace={:?}, {}", whitespace, mml_to_string(as_element(children[children.len()-1])));
			if let Some(mut ws) = whitespace {
				// last child in mrow is white space -- mark with space *after*
				if children.len() == 1 {
					// only child -- check to see if we need to set the space-width
					let child = as_element(children[0]);
					let child_width = child.attribute_value("data-width").as_deref().unwrap_or("0").parse::<f64>().unwrap_or(0.0);
					if (child_width - ws).abs() > 0.001 {
						ws += child_width;
						child.set_attribute_value("data-following-space-width", ws.to_string().as_str());
					}
				} else {
					let non_space_child = as_element(children[children.len()-1]);
					non_space_child.set_attribute_value("data-following-space-width", ws.to_string().as_str());
				}
			}
		}

		/// KaTeX puts the function application of a scripted function name into the base of the script
		/// (e.g., `\sin^2 x` is `<msup><mrow><mi>sin</mi><mo>⁡</mo></mrow><mn>2</mn></msup><mi>x</mi>`; `\lim\limits` is similar).
		/// It belongs between the scripted name and what follows, as other converters write it, so move it there
		/// (or drop it if nothing follows).
		fn move_function_apply_out_of_script_bases(children: &mut Vec<ChildOfElement>) {
			let mut i = 0;
			while i < children.len() {
				let child = as_element(children[i]);
				i += 1;
				if !matches!(as_str!(name(child)), "msub" | "msup" | "msubsup" | "munder" | "mover" | "munderover") {
					continue;
				}
				let mut script_children = child.children();
				let base = as_element(script_children[0]);
				let base_children = base.children();
				if name(base) != "mrow" || base_children.len() != 2 {
					continue;
				}
				let apply = as_element(base_children[1]);
				if name(apply) != "mo" || as_text(apply) != "\u{2061}" {
					continue;
				}
				script_children[0] = base_children[0];
				child.replace_children(script_children);
				if i < children.len() {
					children.insert(i, ChildOfElement::Element(apply));
					i += 1;
				}
			}
		}

		/// MathJax writes `{,}` (the TeX way to write a comma that is not followed by a space) as
		/// `<mrow data-mjx-texclass="ORD"><mo>,</mo></mrow>`, which becomes an `mo` with that attribute.
		/// After a number, it is a digit-group separator (e.g., "94{,}237"), so it joins the number before it and
		/// the number after it, if there is one (Temml writes "94,237" as one `mn`).
		fn merge_mathjax_braced_comma(children: &mut Vec<ChildOfElement>) {
			let mut i = 1;
			while i < children.len() {
				let child = as_element(children[i]);
				let previous = as_element(children[i-1]);
				if !(name(child) == "mo" && as_text(child) == "," &&
					 child.attribute_value("data-mjx-texclass").is_some_and(|class| class == "ORD") &&
					 name(previous) == "mn" && as_str!(as_text(previous)).ends_with(|ch: char| ch.is_ascii_digit())) {
					i += 1;
					continue;
				}
				let mut number = as_text(previous).to_string() + ",";
				children.remove(i);
				if let Some(next) = children.get(i).map(|&next| as_element(next)) &&
				   name(next) == "mn" && as_str!(as_text(next)).starts_with(|ch: char| ch.is_ascii_digit()) {
					number += as_str!(as_text(next));
					children.remove(i);
				}
				previous.set_text(&number);
			}
		}

		/// `\AA` in math is an "A" with a ring accent in Temml and KaTeX, the same as `\mathring{A}` in all the converters.
		/// MathJax writes an mi with the angstrom sign (U+212B). Right after a number (e.g., "5 Å", "3×10⁻⁸ Å", or "5 Å²"),
		/// these are the unit, so make them an mtext with the angstrom sign and mark it as a unit.
		fn mark_angstrom_after_number(children: &[ChildOfElement]) {
			for pair in children.windows(2) {
				let mut unit = as_element(pair[1]);
				if name(unit) == "msup" {
					unit = as_element(unit.children()[0]);
				}
				if is_number(as_element(pair[0])) && is_angstrom(unit) {
					set_mathml_name(unit, "mtext");
					unit.remove_attribute("accent");
					unit.set_text("\u{212B}");			// this replaces the base and the accent of an mover
					unit.set_attribute_value(INTENT_ATTR, ":unit");
				}
			}

			/// A number that isn't a Roman numeral, or a power of one
			fn is_number(element: Element) -> bool {
				return match as_str!(name(element)) {
					"mn" => element.attribute("data-roman-numeral").is_none(),
					"msup" => is_number(as_element(element.children()[0])),
					_ => false,
				};
			}

			fn is_angstrom(element: Element) -> bool {
				if element.attribute(INTENT_ATTR).is_some() {
					return false;
				}
				if name(element) == "mi" {
					return as_text(element) == "\u{212B}";
				}
				if name(element) != "mover" {
					return false;
				}
				let [base, accent] = element.children()[..] else {
					return false;
				};
				let (mut base, accent) = (as_element(base), as_element(accent));
				if name(base) == "mrow" && base.children().len() == 1 {
					base = as_element(base.children()[0]);
				}
				return is_leaf(base) && as_text(base) == "A" && is_leaf(accent) && as_text(accent) == "˚";
			}
		}

		/// A period that ends a sentence can end up in the number before it (Temml writes "98.6." as `<mn>98.6.</mn>`).
		/// A number can't have two decimal points, so the last one is split off as an `mo`.
		/// A number with only one (e.g., "2.") is left alone: it might be a number with a decimal point.
		fn split_period_from_number(context: &CanonicalizeContext, children: &mut Vec<ChildOfElement>) {
			if !context.patterns.decimal_separator.is_match(".") {
				return;
			}
			let mut i = 0;
			while i < children.len() {
				let child = as_element(children[i]);
				i += 1;
				if name(child) != "mn" {
					continue;
				}
				let text = as_text(child);
				let Some(number) = as_str!(text).strip_suffix('.') else {
					continue;
				};
				if !number.contains('.') || !number.chars().any(|ch| ch.is_ascii_digit()) || !context.patterns.is_number_text(number) {
					continue;
				}
				let number = number.to_string();
				child.set_text(&number);
				let period = create_mo(child.document(), ".", ADDED_ATTR_VALUE);
				children.insert(i, ChildOfElement::Element(period));
				i += 1;
			}
		}

		/// look for potential numbers by looking for sequences with commas, spaces, and decimal points
		fn merge_number_blocks(context: &CanonicalizeContext, parent_mrow: Element, children: &mut Vec<ChildOfElement>) {
			// debug!("parent:\n{}", mml_to_string(parent_mrow));
			// If we find a comma that is not part of a number, don't form a number
			//   (see https://github.com/daisy/MathCAT/issues/271)
			// Unfortunately, we can't do this in the loop below because we might discover the "not part of a number" after a number has been formed
			let do_not_merge_comma = is_comma_not_part_of_a_number(children);
			let mut i = 0;
			while i < children.len() {		// length might change after a merge
				// {
				// 	debug!("merge_number_blocks: top of loop");
				// 	for (i_child, &child) in children[i..].iter().enumerate() {
				// 		let child = as_element(child);
				// 		debug!("child #{}: {}", i+i_child, mml_to_string(child));
				// 	}
				// }
				let child = as_element(children[i]);
				let child_name = name(child);

				// numbers start with an mn or a decimal separator
				if child_name == "mn" || child_name=="mtext"{
					let leaf_child_text = as_text(child);
					// if Roman numeral, don't merge (move on)
					// or if the 'mn' has ',', '.', or space, consider it correctly parsed and move on
					// A space and digits after it continue the number (3-61 "3.14159\:26535" is "3.14159" and "26535").
					let is_continued_by_space = child_name == "mn" && i + 2 < children.len() && {
						let space = as_element(children[i+1]);
						let digits = as_element(children[i+2]);
						name(space) == "mtext" && as_text(space) == "\u{00A0}" &&
						name(digits) == "mn" && as_str!(as_text(digits)).chars().all(|ch| ch.is_ascii_digit())
					};
					if !is_continued_by_space && (
						is_roman_number_match(as_str!(leaf_child_text)) ||
						context.patterns.block_separator.is_match(as_str!(leaf_child_text)) ||
						(leaf_child_text.len() > 1 && context.patterns.decimal_separator.is_match(as_str!(leaf_child_text))) ) {
						// a list of numbers in one mn (e.g., "[0,1]") becomes separate numbers
						let previous = if i > 0 {Some(as_element(children[i-1]))} else {None};
						let previous = match previous {
							Some(minus) if i > 1 && name(minus) == "mo" && matches!(as_str!(as_text(minus)), "-" | "\u{2212}") =>
								Some(as_element(children[i-2])),
							_ => previous,
						};
						let next = children.get(i+1).map(|&next| as_element(next));
						if child_name == "mn" &&
						   let Some(numbers) = context.split_number_list(child, as_str!(leaf_child_text),
														CanonicalizeContext::is_number_list_context(false, previous, next)) {
							let elements = CanonicalizeContext::number_list_elements(&child.document(), &numbers);
							child.set_text(as_str!(as_text(elements[0])));		// keep the attributes of the mn
							let n_new = elements.len() - 1;
							children.splice(i+1..i+1, elements.into_iter().skip(1).map(ChildOfElement::Element));
							i += n_new + 1;
						} else {
							i += 1;
						}
						continue;
					}
				} else if child_name != "mo" ||
						  (do_not_merge_comma && as_text(child) == ",") ||
						  !context.patterns.decimal_separator.is_match(as_str!(as_text(child))) {
					i += 1;
					continue;
				}
					
				// potential start of a number
				let mut end = i + 1;
				let mut has_decimal_separator = false;
				let mut not_a_number = false;
				if i < children.len() {
					// look at the right siblings and pull in the longest sequence of number/separators -- then check it for validity
					for sibling in children[i+1..].iter() {
						let sibling = as_element(*sibling);
						let sibling_name = name(sibling);
						if sibling_name == "mn" {
							let leaf_text = as_text(sibling);
							let is_block_separator = context.patterns.block_separator.is_match(as_str!(leaf_text));
							let is_decimal_separator = context.patterns.decimal_separator.is_match(as_str!(leaf_text));
							if is_roman_number_match(as_str!(leaf_text)) || is_block_separator || is_decimal_separator {
								// consider this mn correctly parsed
								break;
							}
						} else if sibling_name=="mo" || sibling_name=="mtext" {
							// the whole text must be the separator (not "\u{00A0}m", 3-62 "149 600 000 000 m")
							let leaf_text = as_text(sibling);
							let is_one_char = as_str!(leaf_text).chars().count() == 1;
							let is_block_separator = is_one_char && context.patterns.block_separator.is_match(as_str!(leaf_text));
							let is_decimal_separator = is_one_char && context.patterns.decimal_separator.is_match(as_str!(leaf_text));
							if (leaf_text == "," && do_not_merge_comma) ||
							   !(is_block_separator || is_decimal_separator) || 
							   (is_decimal_separator && has_decimal_separator) {
								// not a separator or (it is decimal separator and we've already seen a decimal separator)
								not_a_number = is_decimal_separator && has_decimal_separator;	// e.g., 1.2.3 or 1,2,3
								break;
							}
							has_decimal_separator |= is_decimal_separator;
						} else {
							// not mn, mo, or mtext -- end of a number
							break;
						}
						end += 1;			// increment at end so we can tell the difference between a 'break' and end of loop
					}
				}
				if not_a_number {
					// e.g., 1,2,3,4 -- none of the run is a number, so skip all of it, not just up to the second separator
					//   (otherwise "3,4" would be merged into a number)
					while end < children.len() && is_number_or_separator(context, as_element(children[end])) {
						end += 1;
					}
					i = end;
					continue;	// continue looking in the rest of the mrow
				}
				if ignore_final_punctuation(context, parent_mrow, &children[i..end]) {
					end -= 1;
				};
				// debug!("start={}, end={}", i, end);
				// no need to merge if only one child (also avoids "." being considered a number)
				if end > i + 1 && is_likely_a_number(context, parent_mrow, &children[i..end]) {
					(i, end) = trim_whitespace(children, i, end);
					merge_block(children, i, end);
					// note: start..end has been collapsed, so restart after the collapsed part
				} else {
					i = end;	// start looking at the end of the block we just rejected
				}
				i += 1;
			}
		}

		/// Return true if 'child' is an 'mn' or a block or decimal separator ('mo' or 'mtext')
		fn is_number_or_separator(context: &CanonicalizeContext, child: Element) -> bool {
			let child_name = name(child);
			if child_name == "mn" {
				return true;
			}
			if child_name == "mo" || child_name == "mtext" {
				let text = as_text(child);
				return context.patterns.block_separator.is_match(as_str!(text)) ||
					   context.patterns.decimal_separator.is_match(as_str!(text));
			}
			return false;
		}

		/// Return true if we find a comma that doesn't have an <mn> on both sides
		fn is_comma_not_part_of_a_number(children: &[ChildOfElement])-> bool {
			let n_children = children.len();
			if n_children == 0 {
				return false;
			}
			let mut previous_child = as_element(children[0]);
			for i in 1..n_children {
				let child = as_element(children[i]);
				if name(child) == "mo" && as_text(child) == "," && i+1 < n_children &&
				   (name(previous_child) != "mn" || name(as_element(children[i+1])) != "mn") {
					return true;
				}
				previous_child = child;
			}
			return false;
		}

		/// If we have something like 'shape' ABC, we split the ABC and add IMPLIED_SEPARATOR_HIGH_PRIORITY between them
		/// under some specific conditions (trying to be a little cautious).
		/// The returned (mrow) element reuses the arg so tree siblings links remain correct.
		fn split_points(leaf: Element) -> Option<Element> {
			static IS_UPPERCASE: Lazy<Regex> = lazy_regex!(r"^[A-Z]+$");

			if !IS_UPPERCASE.is_match(as_str!(as_text(leaf))) {
				return None;
			}

			// check to see if there is a bar, arrow, etc over the letters (line-segment, arc, ...)
			let parent = get_parent(leaf);
			if name(parent) == "mover" {
				// look for likely overscripts (basically just rule out some definite 'no's)
				let over = as_element(parent.children()[1]);
				if is_leaf(over) {
					let over_ns = as_text(over);
					let mut over_chars = over_ns.chars();
					let first_char = over_chars.next();
					if first_char.is_some() && over_chars.next().is_none() && !first_char.unwrap().is_alphanumeric(){
						// only one char and it isn't alphanumeric
						return Some( split_element(leaf) );
					}
				}
			}
	
			// check to see if it is preceded by a geometric shape (e.g, ∠ABC)
			let preceding_siblings = leaf.preceding_siblings();
			if !preceding_siblings.is_empty() {
				let preceding_sibling = as_element(preceding_siblings[preceding_siblings.len()-1]);
				let preceding_sibling_name = name(preceding_sibling);
				if preceding_sibling_name == "mi" || preceding_sibling_name == "mo" || preceding_sibling_name == "mtext" {
					let preceding_text = as_text(preceding_sibling);
					return crate::definitions::SPEECH_DEFINITIONS.with(|definitions| {
						let defs = definitions.borrow();
						let prefix_ops = defs.get_hashset("GeometryPrefixOperators").unwrap();
						let shapes = defs.get_hashset("GeometryShapes").unwrap();
						if prefix_ops.contains(as_str!(preceding_text)) || shapes.contains(as_str!(preceding_text)) {
							// split leaf
							return Some( split_element(leaf) );	// always treated as function names
						} else {
							return None;
						}
					})
				}
			}
			return None;

			fn split_element(leaf: Element) -> Element {
				let mut children = Vec::with_capacity(leaf.children().len());
				for ch in as_text(leaf).chars() {
					let new_leaf = create_mathml_element(&leaf.document(), "mi");
					new_leaf.set_text(&ch.to_string());
					children.push(new_leaf);
				}
				set_mathml_name(leaf, "mrow");
				leaf.replace_children(children);
				return leaf;
			}
		}

		/// If we have something like 'V e l o c i t y', merge that into a single <mi>
		/// We only do this for sequences of at least three chars, and also exclude things like consecutive letter (e.g., 'x y z')
		/// The returned (mi) element reuses 'mi'
		fn merge_mi_sequence(mi: Element) -> Option<Element> {
			// The best solution would be to use a dictionary of words, or maybe restricted to words in a formula,
			//   but that would likely miss the words used in slope=run/rise.
			// It would also be really expensive since we would need a dictionary for each language.
			// We shouldn't need to worry about trig names like "cos", but people sometimes forget to use "\cos"
			// Hence, we check against the "FunctionNames" that get read on startup.
			let parent = get_parent(mi);	// not canonicalized into mrows, so parent could be "math"
			let parent_name = name(parent);
			// don't merge if more than one char, or if not in an mrow (or implied on since we haven't normalized yet)
			if as_text(mi).chars().nth(1).is_some() || !(parent_name == "mrow" || parent_name == "math") ||
				has_arg_or_intent(mi) {
				return None;
			}
			let mut text =  as_text(mi).to_string();
			let text_script = Script::from(text.chars().next().unwrap_or('a'));
			let following_siblings = mi.following_siblings();
			let mut last_char_is_scripted = None;
			let mut following_mi_siblings: Vec<Element> = following_siblings.iter()
						.map_while(|&child| {
							let mut child = as_element(child);
							let mut is_ok = false;
							if name(child) == "msub" || name(child) == "msup" {
								// check if the *last* char in the sequence is scripted
								// if so, we need to stop here anyway and deal with it specially
								if !has_arg_or_intent(child) {
									last_char_is_scripted = Some(child);		// need to remember the value -- cleared later if not ok
									child = as_element(child.children()[0]);
									while name(child) == "mrow" && child.children().len() == 1 {
										// the base may be wrapped with mrows
										child = as_element(child.children()[0]);
									}
								}
							}
							if name(child) == "mi" && can_merge_mi_elements(mi, child) {
								let child_ns = as_text(child);
								let mut child_text = child_ns.chars();
								let first_char = child_text.next().unwrap_or('a');
								if child_text.next().is_none() && Script::from(first_char) == text_script {
									text.push(first_char);
									is_ok = true;
								}
							}
							if last_char_is_scripted.is_some() {
								if is_ok {
									is_ok = false;		// don't want to continue
								} else {
									last_char_is_scripted = None;	// reset to None
								}
							}
							if is_ok {Some(child)} else {None}
						})
						.collect();
			if following_mi_siblings.is_empty() {
				return None;
			}
		
			if let Some(last) = last_char_is_scripted {
				// add the last char to the run
				following_mi_siblings.push(last);
			}
			// debug!("merge_mi_sequence: text={}", &text);
			if let Some(answer) = crate::definitions::SPEECH_DEFINITIONS.with(|definitions| {
				let definitions = definitions.borrow();
				let function_names = definitions.get_hashset("FunctionNames").unwrap();
				// UEB seems to think "Sin" (etc) is used for "sin", so we move to lower case
				// function name might be (wrongly) set to italic math alphanumeric chars, including bold italic
				if let Some(ascii_text) = CanonicalizeContext::math_alphanumeric_to_ascii(&text)
					&& function_names.contains(&ascii_text.to_lowercase()) {
						return Some(merge_from_text(mi, &ascii_text, &following_mi_siblings));
					}
				if function_names.contains(&text) {
					return Some(merge_from_text(mi, &text, &following_mi_siblings));
				}
				// unlike "FunctionNames", "KnownWords" might not exist
				if let Some(word_map) = definitions.get_hashset("KnownWords")
					&& word_map.contains(&text) {
						return Some(merge_from_text(mi, &text, &following_mi_siblings));
					}
				return None;
			}) {
				return answer;
			}

			// don't be too aggressive combining mi's when they are short
			if text.chars().count() < 3 {
				return None;
			}
			// If it is a word, it needs a vowel and it must be a letter
			// FIX: this check needs to be internationalized to include accented vowels, other alphabets
			if !text.chars().any(|ch| is_vowel(ch) || !ch.is_ascii_alphabetic()) {
				return None;
			}
		
			// now for some heuristics to rule out a sequence of variables
			// rule out sequences like 'abc' and also 'axy' that are in alphabetical order
			let mut chars = text.chars();
			let mut left = chars.next().unwrap();		// at least 3 chars
			let mut is_in_alphabetical_order = true;
			for ch in chars {
				if (left as u32) >= (ch as u32) {
					is_in_alphabetical_order = false;
					break;									// can't be 'abc', 'axy', etc
				}
				left = ch;
			}
			if is_in_alphabetical_order || text.len() < 4 {
				// If it is in alphabetical order, it's not likely a word
				return None;
			}

			if ends_with_differential(mi, &text) {
				return None;		// e.g., "x y d y" in an integral
			}

			// FIX: should add more heuristics to rule out words
			return merge_from_text(mi, &text, &following_mi_siblings);

			/// Returns true if the letters contain "dx" or if they end with a differential ("dy", "dt", ...) and are in an integral.
			/// Many words end with "d" and another letter ("body", "side"), so the integral is needed; "dx" isn't used in words.
			fn ends_with_differential(mi: Element, text: &str) -> bool {
				return text.contains("dx") || (text.chars().rev().nth(1) == Some('d') && is_in_integral(mi));
			}

			/// Returns true if there is an integral sign before 'mi' and no relational operator (e.g., "=") between them.
			/// The mrows haven't been added yet, so the integral sign normally is a sibling of 'mi' or of one of its ancestors.
			fn is_in_integral(mi: Element) -> bool {
				const MAX_SIBLINGS_TO_CHECK: usize = 100;	// avoid quadratic behavior; real integrands are shorter

				let mut element = mi;
				loop {
					for sibling in element.preceding_siblings().iter().rev().take(MAX_SIBLINGS_TO_CHECK) {
						let mut base = as_element(*sibling);
						while !is_leaf(base) && !base.children().is_empty() &&
							  matches!(as_str!(name(base)), "msub" | "msup" | "msubsup" | "munder" | "mover" | "munderover" | "mrow") {
							base = as_element(base.children()[0]);
						}
						if name(base) == "mo" {
							if as_text(base).chars().all(|ch| matches!(ch, '∫'..='∳' | '⨋'..='⨜')) && !as_text(base).is_empty() {
								return true;
							}
							if is_relational_op(base) {
								return false;
							}
						}
					}
					let parent = get_parent(element);
					if matches!(as_str!(name(parent)), "math" | "mtd") {
						return false;
					}
					element = parent;
				}
			}

			fn is_vowel(ch: char) -> bool {
				matches!(ch,
					'a' | 'e' | 'i' | 'o' | 'u' | 'y' |
					'à' | 'á' | 'â' | 'ã' | 'ä' | 'è' | 'é' | 'ê' | 'ë' | 'ì' | 'í' | 'î' | 'ï' |
					'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ú' | 'Ù' | 'û' | 'ü' | 'ý' | 'ÿ' |
					'ả' | 'ạ' | 'ă' | 'ằ' | 'ẳ' | 'ẵ' | 'ắ' | 'ặ' | 'ầ' | 'ẩ' | 'ẫ' | 'ấ' | 'ậ' | 'ẻ' | 'ẽ' | 'ẹ' | 'ề' | 'ể' | 'ễ' | 'ế' | 'ệ' |
					'ỉ' | 'ĩ' | 'ị' | 'ỏ' | 'ọ' | 'ồ' | 'ổ' | 'ỗ' | 'ố' | 'ộ' | 'ơ' | 'ờ' | 'ở' | 'ỡ' | 'ớ' | 'ợ' |
					'ủ' | 'ũ' | 'ụ' | 'ư' | 'ừ' | 'ử' | 'ữ' | 'ứ' | 'ự' | 'ỳ' | 'ỷ' | 'ỹ' | 'ỵ'
				)
			}

			fn merge_from_text<'a>(mi: Element<'a>, text: &str, following_siblings: &[Element<'a>]) -> Option<Element<'a>> {
				// remove trailing mi's
				let i_last_child = following_siblings.len()-1;
				let last_child = following_siblings[i_last_child];
				if name(last_child) == "mi" {
					following_siblings.iter().for_each(|sibling| sibling.remove_from_parent());
					mi.set_text(text);
					return Some(mi);
				} else {
					// replace the base of the scripted element (the last child) with the run (e.g. 's i n^2' -> {sin}^2)
					mi.remove_from_parent();
					following_siblings[..i_last_child].iter().for_each(|sibling| sibling.remove_from_parent());
					let mut base = as_element(last_child.children()[0]);
					while name(base) == "mrow" && base.children().len() == 1 {
						// the base may be wrapped with mrows
						base = as_element(base.children()[0]);
						base.remove_attribute(SPLIT_TOKEN);
					}
					base.set_text(text);
					return Some(last_child);
				}
			}
		}

		// Check if start..end is a number
		fn is_likely_a_number(context: &CanonicalizeContext, mrow: Element, children: &[ChildOfElement]) -> bool {
			// Note: the children of math_or_mrow aren't valid ('children' represents the current state)
			let end = children.len();
			// {
			// 	let n_preceding_siblings = as_element(children[0]).preceding_siblings().len();
			// 	debug!("is_likely_a_number: start/end={}/{}", n_preceding_siblings, n_preceding_siblings+end);
			// 	for (i, &child) in children.iter().enumerate() {
			// 		let child = as_element(child);
			// 		debug!("child# {}: {}", n_preceding_siblings+i, mml_to_string(child));
			// 	}
			// 	debug!("\n");
			// }

			// gather up the text of the children (all mn, mo, or mtext)
			let mut previous_name_was_mn = false;
			let mut text = "".to_string();
			for &child in children {
				let child = as_element(child);
				let child_name = name(child);
				if previous_name_was_mn && child_name == "mn" {
					text.push('\u{FFFF}');			// FIX: this should come from the separator string
				}
				text.push_str(as_str!(as_text(child)));
				previous_name_was_mn = child_name == "mn";
			}

			let text = text.trim();	// could be space got merged into an mn (e.g., braille::UEB::iceb::expr_3_1_6)
			if !text.chars().any(|ch| ch.is_alphanumeric()) {
				return false;		// e.g., the "." and the space after it in "2.5 sq. inch" -- an abbreviation's period, not a number
			}
			// debug!("  text='{}', decimal num={}, 3 digit match={}, 3-5 match={}, 1 digit={}", &text,
			// 		context.patterns.digit_only_decimal_number.is_match(text),
			// 		context.patterns.block_3digit_pattern.is_match(text),
			// 		context.patterns.block_3_5digit_pattern.is_match(text),
			// 		context.patterns.block_1digit_pattern.is_match(text));
			if !context.patterns.is_number_text(text) {
				return false;
			}

			// ??? might want to rule out "sequences" like '100, 200, 300' and '100, 103, 106' (if constant difference, then a sequence)

			// If surrounded by fences, and commas are used, leave as is (e.g, "{1,234}")
			if !text.contains(',') {
				return true;		// not comma separated
			}

			// Comma-separated short values in subscripts are almost always index lists (e.g. D_{1,3}).
			// Longer groups (e.g. 1,234) are thousands/decimals and should still merge.
			// FIX: this could be extended to mmultiscripts, but that's a lot of work for little gain.
			// parent_mrow may be <math> (no parent) when merge_number_blocks runs on the root.
			if let Some(container) = mrow.parent().and_then(|n| n.element()) {
				let container_name = as_str!(name(container));
				if matches!(container_name, "msub" | "msubsup")
					&& mrow.preceding_siblings().len() == 1
					&& text.split(',')
						.all(|part| {
							let digits = part.chars().filter(|c| c.is_ascii_digit()).count();
							digits > 0 && digits <= 2
						}) {
					return false;
				}
			}

			// We have already checked for whitespace as separators, so it must be a comma. Just check the fences.
			// This is not yet in canonical form, so the fences may be siblings or siblings of the parent 
			let preceding_siblings = as_element(children[0]).preceding_siblings();
			let following_siblings = as_element(children[end-1]).following_siblings();
			
			
			let (first_child, last_child) = if preceding_siblings.is_empty() && following_siblings.is_empty() {
				// number spans all children, look to parent for fences
				let preceding_children = mrow.preceding_siblings();
				let following_children = mrow.following_siblings();
				if preceding_children.is_empty() || following_children.is_empty() {
					return true;	// doesn't have left or right fence
				}
				(preceding_children[preceding_children.len()-1], following_children[0])
			} else if preceding_siblings.is_empty() || following_siblings.is_empty() {
				return true; // can't be fences around it
			} else {
				(preceding_siblings[preceding_siblings.len()-1], following_siblings[0])
			};
			let first_child = as_element(first_child);
			let last_child = as_element(last_child);
			return !(name(first_child) == "mo" && is_fence(first_child) &&
				     name(last_child) == "mo" && is_fence(last_child) );
		}

		// fn count_decimal_pts(context: &CanonicalizeContext, children: &[ChildOfElement], start: usize, end: usize) -> usize {
		// 	let mut n_decimal_pt = 0;
		// 	for &child_as_element in children.iter().take(end).skip(start) {
		// 		let child = as_element(child_as_element);
		// 		if context.patterns.decimal_separator.is_match(as_text(child))  {
		// 			n_decimal_pt += 1;
		// 		}
		// 	}
		// 	return n_decimal_pt;
		// }

		/// This is a special case heuristic so try and determine if a terminating punctuation should be a decimal separator
		/// Often math expressions end with punctuations for typographic reasons, so we try to figure that out here.
		/// 'children' is a subset of 'mrow'
		fn ignore_final_punctuation(context: &CanonicalizeContext, mrow: Element, children: &[ChildOfElement]) -> bool {
			let last_child = children[children.len()-1];
			if mrow.children()[mrow.children().len()-1] != last_child {
				return false;		// not at end
			}
			let parent = mrow.parent().unwrap().element();
			if let Some(math) = parent
				&& name(math) != "math" {
					return false;			// mrow inside something else -- not at end
				}

			let last_child = as_element(last_child);
			// debug!("ignore_final_punctuation: last child={}", mml_to_string(last_child));
			if name(last_child) != "mo" {
				return false;	// last was not "mo", so can't be a period
			}

			if !context.patterns.decimal_separator.is_match(as_str!(as_text(last_child))) {
				return false;
			}

			// debug!("ignore_final_punctuation: #preceding={}", as_element(children[0]).preceding_siblings().len());
			// look to preceding siblings and see if an of the mn's have a decimal separator
			return !as_element(children[0]).preceding_siblings().iter()
					.any(|&child| {
						let child = as_element(child);
						name(child) == "mn" && context.patterns.decimal_separator.is_match(as_str!(as_text(child)))
					});
		}

		/// Trim off any children that are whitespace on either side
		fn trim_whitespace(children: &mut [ChildOfElement], start: usize, end: usize) -> (usize, usize) {
			let mut real_start = start;
			#[allow(clippy::needless_range_loop)]  // I don't like enumerate/take/skip here
			for i in start..end {
				let child = as_element(children[i]);
				if !as_text(child).trim().is_empty() {
					real_start = i;
					break;
				}
			}

			let mut real_end = end;
			for i in (start..end).rev() {
				let child = as_element(children[i]);
				if !as_text(child).trim().is_empty() {
					real_end = i+1;
					break;
				}
			}
			return (real_start, real_end);
		}

		/// Merge the number block from start..end
		fn merge_block(children: &mut Vec<ChildOfElement>, start: usize, end: usize) {

			// debug!("merge_block: merging {}..{}", start, end);
			let mut mn_text = String::with_capacity(4*(end-start)-1);		// true size less than #3 digit blocks + separator
			for &child_as_element in children.iter().take(end).skip(start) {
				let child = as_element(child_as_element);
				mn_text.push_str(as_str!(as_text(child)));
			}
			let child = as_element(children[start]);
			set_mathml_name(child, "mn");
			child.set_text(&mn_text);

			children.drain(start+1..end);
		}

		
		/// merge  ° C or  ° F into a single <mi> with the text '℃' or '℉' -- prevents '°' from becoming a superscript
		#[allow(non_snake_case)]
		fn merge_degrees_C_F<'a>(mrow: Element<'a>) -> Element<'a> {
			let mut degree_child = None;
			for child in mrow.children() {
				let child = as_element(child);
				if is_leaf(child) {
					match as_str!(as_text(child)) {
						"°" => {
							degree_child = Some(child);
						},
						"°C" => {
							child.set_text("℃");
							degree_child = None;
						},
						"°F" => {
							child.set_text("℉");
							degree_child = None;
						},
						text  => {
							if let Some(degree_child) = degree_child
								&& (text == "C" || text == "F") {
									// merge the degree child with the current child
									degree_child.set_text(if text == "C" { "℃" } else { "℉" });
									child.remove_from_parent();
								}
								// merge the degree child with the current child
							degree_child = None;	
						},
					}
				}
			}
			return mrow;
		}


		/// Merge "∃" and "!" into the prefix operator "∃!" (there exists a unique). Otherwise, the "!" would be a factorial.
		/// The "!" can be the base of a script ("∃!ₓ"), in which case the merged operator is the base.
		fn merge_exists_unique<'a>(mrow: Element<'a>) -> Element<'a> {
			let is_mergeable = |leaf: Element, text: &str| {
				return matches!(as_str!(name(leaf)), "mi" | "mo") && as_text(leaf) == text && !has_arg_or_intent(leaf);
			};

			let children = mrow.children();
			for pair in children.windows(2) {
				let (exists, next) = (as_element(pair[0]), as_element(pair[1]));
				if !is_mergeable(exists, "∃") {
					continue;
				}
				let is_scripted = matches!(as_str!(name(next)), "msub" | "msup" | "msubsup") && !next.children().is_empty() &&
								  !has_arg_or_intent(next);		// an intent on the script doesn't include the "∃"
				let factorial = if is_scripted {as_element(next.children()[0])} else {next};
				if !is_mergeable(factorial, "!") {
					continue;
				}
				let (merged, removed) = if is_scripted {(factorial, exists)} else {(exists, factorial)};
				set_mathml_name(merged, "mo");
				merged.set_text("∃!");
				merged.remove_attribute("form");		// Temml says every "!" is postfix
				removed.remove_from_parent();
			}
			return mrow;
		}


		/// merge consecutive leaves containing any of the 'chars' into the first leaf -- probably used for omission with('_')
		fn merge_chars<'a>(mrow: Element<'a>, pattern: &Regex) -> Element<'a> {
			let mut first_child = None;
			let mut new_text = "".to_string();
			for child in mrow.children() {
				let child = as_element(child);
				if is_leaf(child) {
					let text = as_text(child);
					if pattern.is_match(as_str!(text)) {
						if new_text.is_empty() {
							// potential start of a string
							first_child = Some(child);
							new_text = as_text(child).to_string();
						} else {
							// merge chars
							new_text.push_str(as_str!(text));
							child.remove_from_parent();
						}
					} else if new_text.len() > 1 {
						// end of a run
						first_child.unwrap().set_text(&new_text);
						new_text.clear();
					} else {
						new_text.clear();	// just one entry -- no need to set the text
					}
				} else if new_text.len() > 1{
					// end of a run
					first_child.unwrap().set_text(&new_text);
					new_text.clear();
				} else {
					new_text.clear();  		// just one entry -- no need to set the text
				}
			}
			if new_text.len() > 1{
				// end of a run
				first_child.unwrap().set_text(&new_text);
			}
			return mrow;
		}

		/// curl and divergence are handled as two character operators
		/// if found, merge them into their own (new) mrow that has an intent on it
		/// we can have '∇' or '𝛁', or those as vectors (inside an mover)
		fn merge_cross_or_dot_product_elements(children: &mut Vec<ChildOfElement>) {
			if children.is_empty() {
				return;
			}
			let mut i = 0;
			let mut is_previous_nabla = false;
			while i < children.len() - 1 {
				let child = as_element(children[i]);
				if is_previous_nabla {
					if is_leaf(child) {
						let text = as_text(child);
						if text == "⋅" || text == "·"|| text == "×" {
							let nabla_child = as_element(children[i-1]);
							let nabla_text = as_text( get_possible_embellished_node(nabla_child) );
							let new_mrow = create_mathml_element(&child.document(), "mrow");
							new_mrow.set_attribute_value(ACT_AS_OPERATOR, as_str!(nabla_text));
							new_mrow.append_child(nabla_child);
							new_mrow.append_child(child);
							children[i-1] = ChildOfElement::Element(new_mrow);
							children.remove(i);
						}
					}
					is_previous_nabla = false;
				} else {
					let potential_nabla = if name(child) == "mover" {as_element(child.children()[0])} else {child};
					if is_leaf(potential_nabla) {
						let text = as_text(potential_nabla);
						if text == "∇" || text == "𝛁" {
							is_previous_nabla = true;
						}
					}
				}
				i += 1;
			}
		}

		/// Merge the children of an 'mrow' (or of an element with an implied 'mrow') that belong together: dots, primes, etc.
		fn merge_children(mathml: Element) -> Element {
			let element_name = name(mathml);
			if element_name == "mrow" ||
			   (mathml.children().len() > 1 && ELEMENTS_WITH_ONE_CHILD.contains(as_str!(element_name))) {
				let merged = merge_dots(mathml);	// FIX -- switch to passing in children
				let merged = merge_primes(merged);
				let merged = merge_degrees_C_F(merged);
				let merged = merge_exists_unique(merged);
				let merged = merge_chars(merged, &IS_UNDERSCORE);
				return handle_pseudo_scripts(merged);
			}
			return mathml;
		}

		fn merge_dots(mrow: Element) -> Element {
			// merge consecutive <mo>s containing '.' into ellipsis
			let children = mrow.children();
			let mut i = 0;
			let mut n_dots = 0;		// number of consecutive mo's containing dots
			while i < children.len() {
				let child = as_element(children[i]);
				if name(child) == "mo" {
					let text = as_text(child);
					if text == "." {
						n_dots += 1;
						if n_dots == 3 {
							let first_child = as_element(children[i-2]);
							first_child.set_text("…");
							as_element(children[i-1]).remove_from_parent();
							child.remove_from_parent();
							n_dots = 0;
						}
					} else {
						n_dots = 0;
					}
				} else {
					n_dots = 0;
				}
				i += 1;
			}
			return mrow;
		}

		fn merge_primes(mrow: Element) -> Element {
			// merge consecutive <mo>s containing primes (in various forms)
			let mut children = mrow.children();
			let mut i = 0;
			let mut n_primes = 0;		// number of consecutive mo's containing primes
			while i < children.len() {
				let child = as_element(children[i]);
				if name(child) == "mo" {
					let text = as_text(child);
					// FIX: should we be more restrictive and change (apostrophe) only in a superscript?
					if IS_PRIME.is_match(as_str!(text)) {
						n_primes += 1;
					} else if n_primes > 0 {
						merge_prime_elements(&mut children, i - n_primes, i);
						n_primes = 0;
					}
				} else if n_primes > 0 {
					merge_prime_elements(&mut children, i - n_primes, i);
					n_primes = 0;
				}
				i += 1;
			}
			if n_primes > 0 {
				merge_prime_elements(&mut children, i - n_primes, i);
			}
			return mrow;
		}

		fn merge_prime_elements(children: &mut [ChildOfElement], start: usize, end: usize) {
			// not very efficient since this is probably causing an array shift each time (array is probably not big though)
			let first_child = as_element(children[start]);
			let mut new_text = String::with_capacity(end+3-start);	// one per element plus a little extra
			new_text.push_str(as_str!(as_text(first_child)));
			for &child_as_element in children.iter().take(end).skip(start+1) {
				let child = as_element(child_as_element);
				let text = as_text(child); 		// only in this function because it is an <mo>
				new_text.push_str(as_str!(text));
				child.remove_from_parent();
			}
			first_child.set_text(&merge_prime_text(&new_text));
		}
	
		fn merge_prime_text(text: &str) -> String {
			// merge together single primes into double primes, etc.
			let mut n_primes = 0;
			for ch in text.chars() {
				match ch {
					'\'' | '′' => n_primes += 1,
					'″' => n_primes += 2,
					'‴' => n_primes += 3,
					'⁗' => n_primes += 4,
					_ => {
						eprintln!("merge_prime_text: unexpected char '{ch}' found in prime text '{text}'");
						return text.to_string();
					}
				}
			}
			// it would be very rare to have more than a quadruple prime, so the inefficiency in the won't likely happen
			let mut result = String::with_capacity(n_primes);	// likely 4x too big, but string is short-lived and small
			for _ in 0..n_primes/4 {
				result.push('⁗');
			}
			match n_primes % 4 {
				1 => result.push('′'),
				2 => result.push('″'),
				3 => result.push('‴'),
				_ => ()	// can't happen
			}
			return result;
		}

		// from https://www.w3.org/TR/MathML3/chapter7.html#chars.pseudo-scripts
		fn is_pseudo_script_char(ch: char) -> bool {
			matches!(ch,
				'\"' | '\'' | '*' | '`' | 'ª' | '°' | '²' | '³' | '´' | '¹' | 'º' |
				'\u{2018}' | '\u{2019}' | '\u{201A}' | '\u{201B}' | '\u{201C}' | '\u{201D}' | '\u{201E}' | '\u{201F}' |
				'\u{2032}' | '\u{2033}' | '\u{2034}' | '\u{2035}' | '\u{2036}' | '\u{2037}' | '\u{2057}' |
				'\u{2070}' | '\u{2071}' | '\u{2074}'..='\u{207F}'
			)
		}
		fn handle_pseudo_scripts(mrow: Element) -> Element {
	
			assert!(name(mrow) == "mrow" || ELEMENTS_WITH_ONE_CHILD.contains(as_str!(name(mrow))), "non-mrow passed to handle_pseudo_scripts: {}", mml_to_string(mrow));
			// a pseudo-script can be in its own mrow or in an mi or mn such as <mrow><mo>°</mo></mrow> or <mi>³</mi> (the children are cleaned only after this)
			// FIX: this repeats part of the cleaning of the children -- refactor so the children are cleaned before looking for pseudo-scripts
			for child in mrow.children().into_iter().map(as_element) {
				if name(child) == "mrow" && child.children().len() == 1 && CanonicalizeContext::is_ok_to_merge_mrow_child(child) {
					let grandchild = as_element(child.children()[0]);
					if is_pseudo_script(grandchild) {
						CanonicalizeContext::lift_single_child(child, grandchild);
					}
				// same conditions as the conversion of an mi to an mo in clean_mathml, also used for an mn
				} else if matches!(as_str!(name(child)), "mi" | "mn") && as_text(child).chars().all(is_pseudo_script_char) && OPERATORS.get(as_str!(as_text(child))).is_some() &&
						  !has_intent(child, ":unit") {
					set_mathml_name(child, "mo");
				}
			}
			let mut children = mrow.children();
			// check to see if mrow of all pseudo scripts
			if children.iter().all(|&child| {
				is_pseudo_script(as_element(child))
			}) {
				// Don't recurse on the parent mrow: the caller is cleaning its children, so returning
				// the parent would insert it into itself (creating a cycle and an infinite loop).
				return mrow;
			}

			let mut i = 1;
			let mut found = false;
			while i < children.len() {
				let child = as_element(children[i]);
				if is_pseudo_script(child) {
					let msup = create_mathml_element(&child.document(), "msup");
					msup.set_attribute_value(CHANGED_ATTR, ADDED_ATTR_VALUE);
					msup.append_child(children[i-1]);
					msup.append_child(child);
					children[i-1] = ChildOfElement::Element(msup);
					children.remove(i);
					found = true;
				} else {
					i += 1;
				}
			}
			if found {
				mrow.replace_children(children)
			}
			return mrow;

			fn is_pseudo_script(child: Element) -> bool {
				// an author intent on the "mo" says how to read it, so it is not turned into a script (e.g., intent='minutes')
				if name(child) == "mo" && child.attribute(INTENT_ATTR).is_none() {
					let text = as_text(child);
					if let Some(ch) = single_char(as_str!(text))
						&& is_pseudo_script_char(ch) {
							// quotation marks: an opening one is never a script, nor is the closing one that matches it
							//   (Nemeth 8-26 "(—“.2”)"), but a closing one alone might be a prime or inches (12”)
							if matches!(ch, '\u{201C}' | '\u{2018}' | '\u{201B}' | '\u{201F}' | '\u{201E}' | '\u{201A}') {
								return false;
							}
							let opening = match ch {
								'\u{201D}' => Some('\u{201C}'),
								'\u{2019}' => Some('\u{2018}'),
								_ => None,
							};
							if let Some(opening) = opening &&
							   child.preceding_siblings().iter().any(|&sibling| as_element(sibling).children().len() == 1 &&
										name(as_element(sibling)) == "mo" && single_char(as_str!(as_text(as_element(sibling)))) == Some(opening)) {
								return false;
							}
							// don't script a pseudo-script
							let preceding_siblings = child.preceding_siblings();
							if !preceding_siblings.is_empty() {
								let preceding_sibling = as_element(preceding_siblings[preceding_siblings.len()-1]);
								if name(preceding_sibling) == "mo" &&
								   let Some(ch) = single_char(as_str!(as_text(preceding_sibling)))
										&& is_pseudo_script_char(ch) {
											return false;
										}
							}
							if text == "*" {
								// could be infix "*" -- this is a weak check to see if what follows is potentially an operand
								let following_siblings = child.following_siblings();
								if  following_siblings.is_empty() {
									return true;
								}
								let following_sibling = as_element(following_siblings[0]);
								return name(following_sibling) == "mo" && !["(", "[", "{"].contains(&as_str!(as_text(following_sibling)));
							} else {
								return true;
							}
						}
				}
				return false;

				/// An efficient method to get the char from a string if it is just one char or fail
				fn single_char(text: &str) -> Option<char> {
					let mut chars = text.chars();
					let ch = chars.next();
					if ch.is_none() || chars.next().is_some() {
						return None;		// not one character
					} else {
						return ch;
					}
				}
			}

		}

		fn handle_convert_to_mmultiscripts(children: &mut Vec<ChildOfElement>) {
			if children.len() == 1 {
				return;		// can't convert to mmultiscripts if there is nothing to attach an empty base to
			}
  			let mut i = 0;
			// convert_to_mmultiscripts changes 'children', so can't cache length
			while i < children.len() {
				let child = as_element(children[i]);
				let child_name = name(child);
				if (child_name == "msub" || child_name == "msup" || child_name == "msubsup") && CanonicalizeContext::is_empty_element(as_element(child.children()[0])) {
					i = convert_to_mmultiscripts(children, i);
				} else {
					i += 1;
				}
			}
		}


		/// Converts the script element with an empty base to mmultiscripts by sucking the base from the following or preceding element.
		/// The following element is preferred so that these become prescripts (common usage is from TeX), but if the preceding element
		///   has a closer mi/mtext, it is used.
		/// mhchem has some ugly output (at least in MathJax) and that's where using the following element makes sense (usually)
		///   because an empty base (mpadded width=0) is used for the scripts. A hacky attribute indicates this case.
		fn convert_to_mmultiscripts(mrow_children: &mut Vec<ChildOfElement>, i: usize) -> usize {
			// this is a bit messy/confusing because we might scan forwards or backwards and this affects whether
			// we are scanning for prescripts or postscripts
			// the generic name "primary_scripts" means prescripts if going forward or postscripts if going backwards
			// if we are going forward and hit a sub/superscript with a base, then those scripts become postscripts ("other_scripts")
			// if we are going backwards, we never add prescripts

			// let parent = get_parent(as_element(mrow_children[i]));
			// debug!("convert_to_mmultiscripts (i={}) -- PARENT:\n{}", i, mml_to_string(parent));

			let i_base = choose_base_of_mmultiscripts(mrow_children, i);
			let mut base = as_element(mrow_children[i_base]);
			// debug!("convert_to_mmultiscripts -- base\n{}", mml_to_string(base));
			let base_name = name(base);
			let mut prescripts = vec![];
			let mut postscripts = vec![];
			let mut i_postscript = i_base + 1;

			if (base_name == "msub" || base_name == "msup" || base_name == "msubsup") &&
			   !CanonicalizeContext::is_empty_element(as_element(base.children()[0])) {
				// if the base is a script element, then we want the base of that to be the base of the mmultiscripts
				let mut base_children = base.children();
				let script_base = as_element(base.children()[0]);
				base_children[0] = ChildOfElement::Element(CanonicalizeContext::create_empty_element(&base.document()));
				base.replace_children(base_children);
				add_to_scripts(base, &mut postscripts);
				base = script_base;
			}

			let mut has_chemistry_prescript = false;	// chemical elements don't have both prescripts (nuclear chem) and postscripts
			if i_base > i {
				// we have prescripts -- gather them up
				let mut i_prescript = i;
				while i_prescript < i_base {
					let script = as_element(mrow_children[i_prescript]);
					// kind of ugly -- this duplicates the first part of add_to_scripts
					let script_name = name(script);
					if script_name == "msub" || script_name == "msup" || script_name == "msubsup" {
						let base = as_element(script.children()[0]);
						has_chemistry_prescript |= base.attribute(MHCHEM_MMULTISCRIPTS_HACK).is_some();
					}
					if !add_to_scripts(script, &mut prescripts) {
						break;
					}
					i_prescript += 1;
				}
			}

			if !has_chemistry_prescript {
				// gather up the postscripts (if any)
				while i_postscript < mrow_children.len() {
					let script = as_element(mrow_children[i_postscript]);
					// debug!("script: {}", mml_to_string(script));
					// if name(script) == "msub" && i_postscript+1 < mrow_children.len() {
					// 	let superscript = as_element(mrow_children[i_postscript+1]);
					// 	if name(superscript) == "msup" && CanonicalizeContext::is_empty_element(as_element(superscript.children()[0])) {
					// 		set_mathml_name(script, "msubsup");
					// 		script.append_child(superscript.children()[1]);
					// 		i_postscript += 1;
					// 	}
					// }
					// debug!("adding postscript\n{}", mml_to_string(script));
					if !add_to_scripts(script, &mut postscripts) {
						break;
					}
					i_postscript += 1;
				}
			}

			let i_multiscript = if i_base < i {i_base} else {i};
			let script = create_mathml_element(&base.document(), "mmultiscripts");
			let mut num_children = 1 + postscripts.len();
			if !prescripts.is_empty() {
				num_children += 1 + prescripts.len();
			}
			let mut new_children = Vec::with_capacity(num_children);
			new_children.push(ChildOfElement::Element(base));
			new_children.append(&mut postscripts);
			if !prescripts.is_empty() {
				new_children.push( ChildOfElement::Element( create_mathml_element(&script.document(), "mprescripts") ) );
				new_children.append(&mut prescripts);
			}

			script.replace_children(new_children);
			let lifted_base = as_element(mrow_children[i_multiscript]);
			add_attrs(script, &lifted_base.attributes());
			script.remove_attribute("data-split");		// doesn't make sense on mmultiscripts
			script.remove_attribute("mathvariant");		// doesn't make sense on mmultiscripts
			mrow_children[i_multiscript] = ChildOfElement::Element(script);
			mrow_children.drain(i_multiscript+1..i_postscript);	// remove children after the first

			let likely_chemistry = likely_adorned_chem_formula(script);
			if likely_chemistry >= 0 {
				script.set_attribute_value(MAYBE_CHEMISTRY, likely_chemistry.to_string().as_str());
			}

			// debug!("convert_to_mmultiscripts -- converted script:\n{}", mml_to_string(script));
			// debug!("convert_to_mmultiscripts (at end) -- #children={}", mrow_children.len());
			return i_multiscript + 1;		// child to start on next
		}

		fn add_to_scripts<'a>(el: Element<'a>, scripts: &mut Vec<ChildOfElement<'a>>) -> bool {
			let script_name = name(el);
			if !(script_name == "msub" || script_name == "msup" || script_name == "msubsup") {
				return false;
			}
			let base = as_element(el.children()[0]);
			if !CanonicalizeContext::is_empty_element(base) { // prescript that really should be a postscript
				// debug!("add_to_scripts: not empty base:\n{}", mml_to_string(base));
				return false;
			}
			if script_name == "msub" {
				add_pair(scripts, Some(el.children()[1]), None);
			} else if script_name == "msup" {
				add_pair(scripts, None, Some(el.children()[1]));
			} else { // msubsup
				add_pair(scripts, Some(el.children()[1]), Some(el.children()[2]));
			};
			return true;
		}

		fn add_pair<'v, 'a:'v>(script_vec: &'v mut Vec<ChildOfElement<'a>>, subscript: Option<ChildOfElement<'a>>, superscript: Option<ChildOfElement<'a>>) {
			let child_of_element = if let Some(subscript) = subscript {subscript} else {superscript.unwrap()};
			let doc = as_element(child_of_element).document();
			let subscript = if let Some(subscript)= subscript {
				if CanonicalizeContext::is_empty_element(as_element(subscript)) {
					ChildOfElement::Element(create_mathml_element(&doc, "none"))
				} else {
					subscript
				}
			} else {
				ChildOfElement::Element(create_mathml_element(&doc, "none"))
			};
			let superscript = if let Some(superscript) = superscript {
				if CanonicalizeContext::is_empty_element(as_element(superscript)) {
					ChildOfElement::Element(create_mathml_element(&doc, "none"))
				} else {
					superscript
				}
			} else {
				ChildOfElement::Element(create_mathml_element(&doc, "none"))
			};
			script_vec.push(subscript);
			script_vec.push(superscript);
		}

		/// Find the closest likely base to the 'i'th child, preferring the next one over the preceding one, but want the closest.
		///
		/// Note: because the base might be (...), 'mrow_children might be changed so that they are grouped into an mrow.
		fn choose_base_of_mmultiscripts(mrow_children: &mut Vec<ChildOfElement>, i: usize) -> usize {
			// We already know there are no empty scripts to the left (because we find first empty base from left to right).
			// However, there may be some empty bases before we get to real base on the right.
			let script_element_base = as_element(as_element(mrow_children[i]).children()[0]);
			let mut likely_postscript = script_element_base.attribute(MHCHEM_MMULTISCRIPTS_HACK).is_some() && i > 0;
			if likely_postscript {
				let base_of_postscript = as_element(mrow_children[i-1]);
				if name(base_of_postscript) != "mi" || likely_chem_element(base_of_postscript) < 0 {
					likely_postscript = false;	// base for potential postscript doesn't look reasonable -- consider it a prescript
				}
			}
			if i+1 < mrow_children.len() && !likely_postscript && is_child_simple_base(mrow_children[i+1]) {
				return i+1;
			}
			if i > 0 {
				if let Some(i_start) = is_grouped_base(&mrow_children[..i]) {
					assert!(i_start < i-1);	// should be at least two children (open and close)
					// create a new mrow, add the grouped children to it, then drain all but the first of them from the original mrow vec.
					// stick the mrow into the first of them -- this is the base
					let new_mrow = create_mathml_element(&as_element(mrow_children[0]).document(), "mrow");
					new_mrow.set_attribute_value(CHANGED_ATTR, ADDED_ATTR_VALUE);
					for &child in &mrow_children[i_start..i] {
						new_mrow.append_child(child);
					}
					mrow_children.drain(i_start+1..i);
					mrow_children[i_start] = ChildOfElement::Element(new_mrow);
					return i_start;
				}
				if is_child_simple_base(mrow_children[i-1]) {
					return i-1;
				}
			}

			// base very likely after multiple scripts to the right
			for (i_base, &child) in mrow_children.iter().enumerate().skip(i+1) {
				if is_child_simple_base(child) {
						return i_base;
				} else {
					let child = as_element(child);
					let child_name = name(child);
					if !(child_name == "msub" || child_name == "msup" || child_name == "msubsup") {
						break;
					}
				}
			}
			// didn't find any good candidates for a base -- pick something valid
			assert!(mrow_children.len() > i);
			return i;
			
			
			fn is_child_simple_base(child: ChildOfElement) -> bool {
				let mut child = as_element(child);
				let child_name = name(child);
				if child_name == "msub" || child_name == "msup" || child_name == "msubsup" {
					child = as_element(child.children()[0]);
				}
				// Temml writes "\mathrm{C}" as an mrow with the letter and an empty mspace (Nemeth 10-58 "20 °C")
				if name(child) == "mrow" {
					let non_empty: Vec<Element> = child.children().into_iter()
						.map(as_element)
						.filter(|&grandchild| !CanonicalizeContext::is_empty_element(grandchild) &&
								  !(name(grandchild) == "mtext" && as_text(grandchild) == "\u{00A0}" &&
								    grandchild.attribute_value("data-width").is_none_or(|width| width.parse::<f64>().unwrap_or(0.0) == 0.0)))
						.collect();
					if non_empty.len() == 1 {
						child = non_empty[0];
					}
				}

				return is_leaf(child) && !CanonicalizeContext::is_empty_element(child);  // a little overly general (but hopefully doesn't matter)
			}

			/// Return the index of the matched open paren/bracket if the last element is a closed paren/bracket
			fn is_grouped_base(mrow_children: &[ChildOfElement]) -> Option<usize> {
				// FIX: this really belongs in canonicalization pass, not the clean pass
				let i_last = mrow_children.len()-1;
				let last_child = get_possible_embellished_node(as_element(mrow_children[i_last]));
				if name(last_child) == "mo" &&
				   CanonicalizeContext::find_operator(None, last_child, None, None, None).is_right_fence() {
					for i_child in (0..i_last).rev() {
						let child = get_possible_embellished_node(as_element(mrow_children[i_child]));
						if name(child) == "mo" &&
						   CanonicalizeContext::find_operator(None, child, None, None, None).is_left_fence() {
							// FIX: should make sure left and right match. Should also count for nested parens
							return Some(i_child);
						}
					}
				}
				return None;
			}
		}
	}

	fn canonicalize_mrows<'a>(&self, mathml: Element<'a>) -> Result<Element<'a>> {
		let tag_name = as_str!(name(mathml));
		set_mathml_name(mathml, tag_name);	// add namespace
		match tag_name {
			"mi" | "ms" | "mtext" | "mspace"  => {
				self.canonicalize_plane1(mathml);
				let text = as_text(mathml);
				if (text == "Σ" || text == "Π") && IsNode::is_modified(get_parent(mathml)) {
					// remap Greek chars to proper char
					mathml.set_text(if text == "Σ" { "∑" } else { "∏" });
				}
				return Ok( mathml ); },
			"mo" => {
				self.canonicalize_plane1(mathml);
				self.canonicalize_mo_text(mathml);
				return Ok( mathml );
			},
			"mn" => {
				self.canonicalize_plane1(mathml);
				return Ok( mathml );
			},
			"mrow" => {
				return self.canonicalize_mrows_in_mrow(mathml);
			},
			_ => {
				// recursively try to make mrows in other structures (eg, num/denom in fraction)
				let mut new_children = Vec::with_capacity(mathml.children().len());
				for child in mathml.children() {
					match child {
						ChildOfElement::Element(e) => {
							new_children.push( ChildOfElement::Element(self.canonicalize_mrows(e)? ));
						},
						ChildOfElement::Text(t) => {
							if mathml.children().len() != 1 {
								bail!("Text '{}' found with more than one child in element '{}'", t.text(), tag_name);
							}
							return Ok( mathml );
						},
						_ => bail!("Should have been an element or text in '{}'", tag_name),
					}
				}
				mathml.replace_children(new_children);
				return Ok( mathml );
			},
		}
	}
		
	fn potentially_lift_script<'a>(&self, mrow: Element<'a>) -> Element<'a> {
		if name(mrow) != "mrow" {
			return mrow;
		}
		let mut mrow_children = mrow.children();
		let first_child = as_element(mrow_children[0]);
		let last_child = as_element(mrow_children[mrow_children.len()-1]);
		let last_child_name = name(last_child);

		if name(first_child) == "mo" && is_fence(first_child) &&
		   (last_child_name == "msub" || last_child_name == "msup" || last_child_name == "msubsup") {
			let base = as_element(last_child.children()[0]);
			if !(name(base) == "mo" && is_fence(base)) {
				return mrow;	// not a case we are interested in
			}
			// else drop through
		} else {
			return mrow; // not a case we are interested in
		}

		let script = last_child;	// better name now that we know what it is
		// the chemistry score was for the script on the close fence (e.g., MathJax's "(CO_3)_2") -- remove it so that
		//   it is computed again for the new base
		script.remove_attribute(MAYBE_CHEMISTRY);
		let mut script_children = script.children();
		let close_fence = script_children[0];
		let mrow_children_len = mrow_children.len();		  // rust complains about a borrow after move if we don't store this first
		mrow_children[mrow_children_len-1] = close_fence;		  // make the mrow hold the fences
		mrow.replace_children(mrow_children);
		// make the mrow the child of the script
		script_children[0] = ChildOfElement::Element(mrow);
		script.replace_children(script_children);
		return script;
	}

	/// Map names to start of Unicode alphanumeric blocks (Roman, digits, Greek)
	/// Don't do this for function names -- for function names, map them back to ASCII
	fn canonicalize_plane1<'a>(&self, mi: Element<'a>) -> Element<'a> {
		// if the character shouldn't be mapped, use 0 -- don't use 'A' as ASCII and Greek aren't contiguous
		static MATH_VARIANTS: phf::Map<&str, [u32; 3]> = phf_map! {
			// "normal" -- nothing to do
			"italic" => [0, 0, 0x1D6E2],
			"bold" => [0x1D400, 0x1D7CE, 0x1D6A8],
			"bold-italic" => [0x1D468, 0x1D7CE, 0x1D71C],
			"double-struck" => [0x1D538, 0x1D7D8, 0],
			"bold-fraktur" => [0x1D56C, 0, 0x1D6A8],
			"script" => [0x1D49C, 0, 0],
			"bold-script" => [0x1D4D0, 0, 0x1D6A8],
			"fraktur" => [0x1D504, 0, 0],
			"sans-serif" => [0x1D5A0, 0x1D7E2, 0],
			"bold-sans-serif" => [0x1D5D4, 0x1D7EC, 0x1D756],
			"sans-serif-italic" => [0x1D608, 0x1D7E2, 0],
			"sans-serif-bold-italic" => [0x1D63C, 0x1D7EC, 0x1D790],
			"monospace" => [0x1D670, 0x1D7F6, 0],
		};

		return crate::definitions::SPEECH_DEFINITIONS.with(|defs| {
			// names that are always function names (e.g, "sin" and "log")
			let defs = defs.borrow();
			let names = match defs.get_hashset("FunctionNames") {
				Some(hs) => hs,
				None => return mi,  // happens in some canonicalize tests but not in real use
			};


			let mi_text = as_str!(as_text(mi));
			let variant_raw = mi.attribute_value("mathvariant");
			let variant = variant_raw.as_deref();

			if names.contains(mi_text) {
				return mi;		// avoid mapping mathvariant for function names
			}
			// function name might be (wrongly) set to italic math alphanumeric chars, including bold italic
			if let Some(ascii_text) = CanonicalizeContext::math_alphanumeric_to_ascii(mi_text)
				&& names.contains(&ascii_text) {
					mi.set_text(&ascii_text);
					return mi
				}

			if variant.is_none() {
				return mi;
			}

			let new_text = match MATH_VARIANTS.get(variant.unwrap()) {
				None => mi_text.to_string(),
				Some(start) => shift_text(mi_text, start),
			};
			// mi.remove_attribute("mathvariant");  // leave attr -- for Nemeth, there are italic digits etc that don't have Unicode points
			mi.set_text(&new_text);
			return mi;
		});

		fn shift_text(old_text: &str, char_mapping: &[u32; 3]) -> String {
			// if there is no block for something, use 'a', 'A', 0 as that will be a no-op
			struct Offsets {
				ch: u32,
				table: usize, 
			}
			static SHIFT_AMOUNTS: phf::Map<char, Offsets> = phf_map! {
				'A' => Offsets{ ch: 0, table: 0},
				'B' => Offsets{ ch: 1, table: 0},
				'C' => Offsets{ ch: 2, table: 0},
				'D' => Offsets{ ch: 3, table: 0},
				'E' => Offsets{ ch: 4, table: 0},
				'F' => Offsets{ ch: 5, table: 0},
				'G' => Offsets{ ch: 6, table: 0},
				'H' => Offsets{ ch: 7, table: 0},
				'I' => Offsets{ ch: 8, table: 0},
				'J' => Offsets{ ch: 9, table: 0},
				'K' => Offsets{ ch: 10, table: 0},
				'L' => Offsets{ ch: 11, table: 0},
				'M' => Offsets{ ch: 12, table: 0},
				'N' => Offsets{ ch: 13, table: 0},
				'O' => Offsets{ ch: 14, table: 0},
				'P' => Offsets{ ch: 15, table: 0},
				'Q' => Offsets{ ch: 16, table: 0},
				'R' => Offsets{ ch: 17, table: 0},
				'S' => Offsets{ ch: 18, table: 0},
				'T' => Offsets{ ch: 19, table: 0},
				'U' => Offsets{ ch: 20, table: 0},
				'V' => Offsets{ ch: 21, table: 0},
				'W' => Offsets{ ch: 22, table: 0},
				'X' => Offsets{ ch: 23, table: 0},
				'Y' => Offsets{ ch: 24, table: 0},
				'Z' => Offsets{ ch: 25, table: 0},
				'a' => Offsets{ ch: 26, table: 0},
				'b' => Offsets{ ch: 27, table: 0},
				'c' => Offsets{ ch: 28, table: 0},
				'd' => Offsets{ ch: 29, table: 0},
				'e' => Offsets{ ch: 30, table: 0},
				'f' => Offsets{ ch: 31, table: 0},
				'g' => Offsets{ ch: 32, table: 0},
				'h' => Offsets{ ch: 33, table: 0},
				'i' => Offsets{ ch: 34, table: 0},
				'j' => Offsets{ ch: 35, table: 0},
				'k' => Offsets{ ch: 36, table: 0},
				'l' => Offsets{ ch: 37, table: 0},
				'm' => Offsets{ ch: 38, table: 0},
				'n' => Offsets{ ch: 39, table: 0},
				'o' => Offsets{ ch: 40, table: 0},
				'p' => Offsets{ ch: 41, table: 0},
				'q' => Offsets{ ch: 42, table: 0},
				'r' => Offsets{ ch: 43, table: 0},
				's' => Offsets{ ch: 44, table: 0},
				't' => Offsets{ ch: 45, table: 0},
				'u' => Offsets{ ch: 46, table: 0},
				'v' => Offsets{ ch: 47, table: 0},
				'w' => Offsets{ ch: 48, table: 0},
				'x' => Offsets{ ch: 49, table: 0},
				'y' => Offsets{ ch: 50, table: 0},
				'z' => Offsets{ ch: 51, table: 0},
				'0' => Offsets{ ch: 0, table: 1},
				'1' => Offsets{ ch: 1, table: 1},
				'2' => Offsets{ ch: 2, table: 1},
				'3' => Offsets{ ch: 3, table: 1},
				'4' => Offsets{ ch: 4, table: 1},
				'5' => Offsets{ ch: 5, table: 1},
				'6' => Offsets{ ch: 6, table: 1},
				'7' => Offsets{ ch: 7, table: 1},
				'8' => Offsets{ ch: 8, table: 1},
				'9' => Offsets{ ch: 9, table: 1},
				'Α' => Offsets{ ch: 0, table: 2},
				'Β' => Offsets{ ch: 1, table: 2},
				'Γ' => Offsets{ ch: 2, table: 2},
				'Δ' => Offsets{ ch: 3, table: 2},
				'Ε' => Offsets{ ch: 4, table: 2},
				'Ζ' => Offsets{ ch: 5, table: 2},
				'Η' => Offsets{ ch: 6, table: 2},
				'Θ' => Offsets{ ch: 7, table: 2},
				'Ι' => Offsets{ ch: 8, table: 2},
				'Κ' => Offsets{ ch: 9, table: 2},
				'Λ' => Offsets{ ch: 10, table: 2},
				'Μ' => Offsets{ ch: 11, table: 2},
				'Ν' => Offsets{ ch: 12, table: 2},
				'Ξ' => Offsets{ ch: 13, table: 2},
				'Ο' => Offsets{ ch: 14, table: 2},
				'Π' => Offsets{ ch: 15, table: 2},
				'Ρ' => Offsets{ ch: 16, table: 2},
				'ϴ' => Offsets{ ch: 17, table: 2},
				'Σ' => Offsets{ ch: 18, table: 2},
				'Τ' => Offsets{ ch: 19, table: 2},
				'Υ' => Offsets{ ch: 20, table: 2},
				'Φ' => Offsets{ ch: 21, table: 2},
				'Χ' => Offsets{ ch: 22, table: 2},
				'Ψ' => Offsets{ ch: 23, table: 2},
				'Ω' => Offsets{ ch: 24, table: 2},
				'∇' => Offsets{ ch: 25, table: 2},								
				'α' => Offsets{ ch: 26, table: 2},
				'β' => Offsets{ ch: 27, table: 2},
				'γ' => Offsets{ ch: 28, table: 2},
				'δ' => Offsets{ ch: 29, table: 2},
				'ε' => Offsets{ ch: 30, table: 2},
				'ζ' => Offsets{ ch: 31, table: 2},
				'η' => Offsets{ ch: 32, table: 2},
				'θ' => Offsets{ ch: 33, table: 2},
				'ι' => Offsets{ ch: 34, table: 2},
				'κ' => Offsets{ ch: 35, table: 2},
				'λ' => Offsets{ ch: 36, table: 2},
				'μ' => Offsets{ ch: 37, table: 2},
				'ν' => Offsets{ ch: 38, table: 2},
				'ξ' => Offsets{ ch: 39, table: 2},
				'ο' => Offsets{ ch: 40, table: 2},
				'π' => Offsets{ ch: 41, table: 2},
				'ρ' => Offsets{ ch: 42, table: 2},
				'ς' => Offsets{ ch: 43, table: 2},
				'σ' => Offsets{ ch: 44, table: 2},
				'τ' => Offsets{ ch: 45, table: 2},
				'υ' => Offsets{ ch: 46, table: 2},
				'φ' => Offsets{ ch: 47, table: 2},
				'χ' => Offsets{ ch: 48, table: 2},
				'ψ' => Offsets{ ch: 49, table: 2},
				'ω' => Offsets{ ch: 50, table: 2},
				'∂' => Offsets{ ch: 51, table: 2},
				'ϵ' => Offsets{ ch: 52, table: 2},
				'ϑ' => Offsets{ ch: 53, table: 2},
				'ϰ' => Offsets{ ch: 54, table: 2},
				'ϕ' => Offsets{ ch: 55, table: 2},
				'ϱ' => Offsets{ ch: 56, table: 2},
				'ϖ' => Offsets{ ch: 57, table: 2},
			};
			let mut new_text = String::new();
			for ch in old_text.chars() {
				new_text.push(
					match SHIFT_AMOUNTS.get(&ch) {
						None => {
							// there are two digamma chars only in the bold mapping. Handled here
							if char_mapping[2] == 0x1D6A8 {
								match ch {
									'Ϝ' => '𝟊',
									'ϝ' => '𝟋',
									_   => ch,
								}
							} else {
								ch
							}
						},
						Some(offsets) => {
							let start_of_mapping = char_mapping[offsets.table];
							if start_of_mapping == 0 {ch} else {shift_char(start_of_mapping + offsets.ch)}
						}
					}
				)
			}
			return new_text;

			fn shift_char(ch: u32) -> char {
				// there are "holes" in the math alphanumerics due to legacy issues
				// this table maps the holes to their legacy location
				static EXCEPTIONS: phf::Map<u32, u32> = phf_map! {
					0x1D455u32 => 0x210Eu32,
					0x1D49Du32 => 0x212Cu32,
					0x1D4A0u32 => 0x2130u32,
					0x1D4A1u32 => 0x2131u32,
					0x1D4A3u32 => 0x210Bu32,
					0x1D4A4u32 => 0x2110u32,
					0x1D4A7u32 => 0x2112u32,
					0x1D4A8u32 => 0x2133u32,
					0x1D4ADu32 => 0x211Bu32,
					0x1D4BAu32 => 0x212Fu32,
					0x1D4BCu32 => 0x210Au32,
					0x1D4C4u32 => 0x2134u32,
					0x1D506u32 => 0x212Du32,
					0x1D50Bu32 => 0x210Cu32,
					0x1D50Cu32 => 0x2111u32,
					0x1D515u32 => 0x211Cu32,
					0x1D51Du32 => 0x2128u32,
					0x1D53Au32 => 0x2102u32,
					0x1D53Fu32 => 0x210Du32,
					0x1D545u32 => 0x2115u32,
					0x1D547u32 => 0x2119u32,
					0x1D548u32 => 0x211Au32,
					0x1D549u32 => 0x211Du32,
					0x1D551u32 => 0x2124u32,
				};
								
				return unsafe { char::from_u32_unchecked(		// safe because the values are a char or from the table above
					match EXCEPTIONS.get(&ch) {
						None => ch,
						Some(exception_value) => *exception_value,
					}
				) }
			}
		}
	}

	fn math_alphanumeric_to_ascii(input: &str) -> Option<String> {
		let mut result = String::with_capacity(input.len());

		for c in input.chars() {
			let converted = match c {
				// Standard ASCII
				'a'..='z' | 'A'..='Z' => c,
				
				// Mathematical Bold (A-Z: U+1D400, a-z: U+1D41A)
				'\u{1D400}'..='\u{1D419}' => ((c as u32 - 0x1D400) as u8 + b'A') as char,
				'\u{1D41A}'..='\u{1D433}' => ((c as u32 - 0x1D41A) as u8 + b'a') as char,
				
				// Mathematical Italic (A-Z: U+1D434, a-z: U+1D44E)
				// Note: 'h' is missing from this range (U+210E)
				'\u{1D434}'..='\u{1D44D}' => ((c as u32 - 0x1D434) as u8 + b'A') as char,
				'\u{1D44E}'..='\u{1D467}' => ((c as u32 - 0x1D44E) as u8 + b'a') as char,
				
				// Mathematical Bold Italic (A-Z: U+1D468, a-z: U+1D482)
				'\u{1D468}'..='\u{1D481}' => ((c as u32 - 0x1D468) as u8 + b'A') as char,
				'\u{1D482}'..='\u{1D49B}' => ((c as u32 - 0x1D482) as u8 + b'a') as char,

				// Mathematical Sans-Serif (A-Z: U+1D5A0, a-z: U+1D5BA)
				'\u{1D5A0}'..='\u{1D5B9}' => ((c as u32 - 0x1D5A0) as u8 + b'A') as char,
				'\u{1D5BA}'..='\u{1D5D3}' => ((c as u32 - 0x1D5BA) as u8 + b'a') as char,

				// If a character isn't a letter (or supported math letter), return None
				_ => return None,
			};
			result.push(converted);
		}

		Some(result)
	}

	fn canonicalize_mo_text(&self, mo: Element) {
		// lazy_static! {    (NOTE: std::sync::LazyLock is now used instead)
		// 	static ref IS_LIKELY_SCALAR_VARIABLE: Regex = Regex::new("[a-eh-z]").unwrap();
		// }
		
		let mo_text_ns = as_text(mo);
		let mut mo_text = as_str!(mo_text_ns);
		let composed = compose_negations(mo_text);
		if let Some(composed) = &composed {
			mo_text = composed.as_str();
		}
		let parent = get_parent(mo);
		let parent_name = name(parent);
		let is_base = mo.preceding_siblings().is_empty();
		if !is_base && (parent_name == "mover" || parent_name == "munder" || parent_name == "munderover") {
			// canonicalize various diacritics for munder, mover, munderover
			mo_text = match mo_text {
				"_" | "\u{02C9}"| "\u{0304}"| "\u{0305}"| "\u{332}" | "\u{2212}" |
				"\u{2010}" | "\u{2011}" | "\u{2012}" | "\u{2013}" | "\u{2014}" | "\u{2015}" | "\u{203e}" => "\u{00AF}",
				"\u{02BC}" => "`",
				"\u{02DC}" | "\u{223C}" => "~",		// use ASCII for diacriticals
				"\u{02C6}"| "\u{0302}" => "^",
				"\u{0307}" => "\u{02D9}",	// Nemeth distinguishes this from "." -- \u{02D9} is generated for over dots by most converters
				"\u{0308}" => "¨",
				// combining arrows/harpoons (KaTeX and math-core generate U+20D7 for \vec) -> the spacing versions the rules use
				"\u{20D0}" => "\u{21BC}",
				"\u{20D1}" => "\u{21C0}",
				"\u{20D6}" => "\u{2190}",
				"\u{20D7}" => "\u{2192}",
				"\u{20E1}" => "\u{2194}",
				_ => mo_text,
			}
			// FIX: MathType generates the wrong version of union and intersection ops (binary instead of unary)
		} else if !is_base && (parent_name == "msup" || parent_name == "msubsup") {
			mo_text = match mo_text {
				"\u{00BA}"| "\u{2092}"| "\u{20D8}"| "\u{2218}" | "\u{25E6}" | "\u{02DA}" => "\u{00B0}",		// circle-like objects -> degree
				_ => mo_text,
			};
		} else {
			mo_text = match mo_text {
				"\u{02C9}"| "\u{0304}"| "\u{0305}" => "\u{00AF}",
				"\u{02DC}" | "~"  => "\u{223C}",		// for base, use version with prefix and infix
				"\u{01C1}" => "\u{2016}", // U+2016 is "‖"
				"!!" => "\u{203C}", // U+203C is "‼" (double factorial)

				_ => mo_text,
			};
		};
		if mo_text == "\u{2212}" {
			mo_text = "-";
		}
		mo.set_text(mo_text);
	}
	
		
	// Find the operator associated with the 'mo_node'
	// This is complicated by potentially needing to distinguish between the
	//   prefix, infix, or postfix version of the operator.
	// To figure out prefix, we need to look at the node on the left; for postfix, we need to look to the left
	// If the node of the left has been parsed, then this works.
	// For example, suppose we want to determine if the "+" in 'x < n!+1' is prefix or infix.
	//   If we simply looked left without parsing, we'd see an operator and choose prefix unless we could figure out that
	//   that "!" was postfix.  But if it had been parsed, we'd see an mrow (operand) and tree "+" as infix (as it should).
	// The same problem applies on the right for postfix operators, but a problem is rare for those
	//   e.g., n!!n -- ((n!)!)*n or (n!)*(!n)  -- the latter doesn't make semantic sense though
	// FIX:  the above ignores mspace and other nodes that need to be skipped to determine the right node to determine airity
	// FIX:  the postfix problem above should be addressed
	fn find_operator<'a>(context: Option<&CanonicalizeContext>, mo_node: Element<'a>, previous_operator: Option<&'static OperatorInfo>,
						previous_node: Option<Element<'a>>, next_node: Option<Element<'a>>) -> &'static OperatorInfo {
		// get the unicode value and return the OpKeyword associated with it
		assert!( name(mo_node) == "mo");
	
		// if a form has been given, that takes precedence
		let form_raw = mo_node.attribute_value("form");
		let form = form_raw.as_deref();
		let op_type =  match form {
			None => match context {
				None => OperatorTypes::POSTFIX,		// what compute_type_from_position returns when the other args to this are all None
				Some(context) => compute_type_from_position(context, previous_operator, previous_node, next_node),
			},
			Some(form) => match form.to_lowercase().as_str() {
				"prefix" => OperatorTypes::PREFIX,
				"postfix" => OperatorTypes::POSTFIX,
				_ => OperatorTypes::INFIX,
			}
		};	
	
		let found_op_info = if mo_node.attribute_value(CHEMICAL_BOND).is_some() {
			Some(&IMPLIED_CHEMICAL_BOND)
		} else {
			OPERATORS.get(as_str!(as_text(mo_node)))
		};
		if found_op_info.is_none() {
			// no known operator -- return the unknown operator with the correct "fix" type
			return op_not_in_operator_dictionary(op_type);
		}
	
		let found_op_info = found_op_info.unwrap();
		let matching_op_info = find_operator_info(found_op_info, op_type, form.is_some());
		if ptr_eq(matching_op_info, &ILLEGAL_OPERATOR_INFO) {
			return op_not_in_operator_dictionary(op_type);
		} else {
			return matching_op_info;
		}

	
		fn compute_type_from_position<'a>(context: &CanonicalizeContext, previous_operator: Option<&'static OperatorInfo>, previous_node: Option<Element<'a>>, next_node: Option<Element<'a>>) -> OperatorTypes {
			// based on choices, pick one that fits the context
			// if there isn't an obvious one, we have parsed the left, but not the right, so discount that
		
			// Trig functions have some special syntax
			// We need to treat '-' as prefix for things like "sin -2x"
			// Need to be careful because (sin - cos)(x) needs an infix '-'
			// Return either the prefix or infix version of the operator
			if next_node.is_some() &&
			   context.is_function_name(get_possible_embellished_node(next_node.unwrap()), None) == FunctionNameCertainty::True {
				return OperatorTypes::INFIX;
			}
			if previous_node.is_some() &&
			   context.is_function_name(get_possible_embellished_node(previous_node.unwrap()), None) == FunctionNameCertainty::True {
				return OperatorTypes::PREFIX;
			}
		
			// after that special case, start with the obvious cases...
			let operand_on_left = previous_operator.is_none() || previous_operator.unwrap().is_postfix();	// operand or postfix operator
			let operand_on_right = next_node.is_some() && name(get_possible_embellished_node(next_node.unwrap())) !="mo";			// FIX:  could improve by checking if it is a prefix op
		
			if operand_on_left && operand_on_right {
				return OperatorTypes::INFIX;	// infix
			} else if !operand_on_left && operand_on_right {
				return OperatorTypes::PREFIX;	// prefix
			} else if operand_on_left && !operand_on_right {
				return OperatorTypes::POSTFIX;	// postfix
			} else {
				// either two operators in a row or right hand side not parsed so we don't really know what is right (same is true above)
				// since there is nothing good to return, assume right is an operand after parsing (thus infix case)
				return OperatorTypes::INFIX;
			}
		}

		fn find_operator_info(op_info: &OperatorInfo, op_type: OperatorTypes, from_form_attr: bool) -> &OperatorInfo {
			if op_info.is_operator_type(op_type) {
				return op_info;
			} else if let Some(next_op_info) = op_info.next {
				if next_op_info.is_operator_type(op_type) {
					return next_op_info;
				} else if let Some(last_op_info) = next_op_info.next
					&& last_op_info.is_operator_type(op_type) {
						return last_op_info;
					}
			}

			// didn't find op_info that matches -- if type is not forced, then return first value (any is probably ok) 
			return if from_form_attr {&ILLEGAL_OPERATOR_INFO} else {op_info};
		}
	
		fn op_not_in_operator_dictionary(op_type: OperatorTypes) -> &'static OperatorInfo {
			return match op_type {
				OperatorTypes::PREFIX => &DEFAULT_OPERATOR_INFO_PREFIX,
				OperatorTypes::POSTFIX => &DEFAULT_OPERATOR_INFO_POSTFIX,
				_ => &DEFAULT_OPERATOR_INFO_INFIX,	// should only be infix
			};
		}
	}
	
	fn n_vertical_bars_on_right(&self, remaining_children: &[ChildOfElement], vert_bar_ch: &str) -> usize {
		// return the number of children that match 'vert_bar_op' not counting the first element
		let mut n = 0;
		for child_of_element in remaining_children {
			let child = as_element(*child_of_element);
			if name(child) == "mo" {
				let operator_str = as_text(child);
				if operator_str == vert_bar_ch {
					n += 1;
				}
			}
		}
		return n;
	}
	
	
	/// Opening and closing brackets that `find_unmatched_bracket` and `is_such_that_slash` keep track of.
	const OPEN_BRACKETS: [&'static str; 6] = ["(", "[", "{", "⟨", "⌊", "⌈"];
	const CLOSE_BRACKETS: [&'static str; 6] = [")", "]", "}", "⟩", "⌋", "⌉"];

	/// Looks from `children[from]` (not included) to the left (`look_left`) or right for the unmatched `bracket`
	/// (an opening bracket on the left, a closing one on the right), skipping over bracketed groups.
	/// Returns `Some(Some(index))` if found, `Some(None)` if the end of the row is reached, and
	/// `None` at a different unmatched bracket or at one of `stops` (outside brackets).
	fn find_unmatched_bracket(children: &[ChildOfElement], from: usize, look_left: bool, bracket: &str, stops: &[&str]) -> Option<Option<usize>> {
		// looking left, a closing bracket starts a group and an opening bracket ends one; looking right, the other way around
		let (group_starts, group_ends) = if look_left {
			(&Self::CLOSE_BRACKETS, &Self::OPEN_BRACKETS)
		} else {
			(&Self::OPEN_BRACKETS, &Self::CLOSE_BRACKETS)
		};
		let n_to_check = if look_left {from} else {children.len() - from - 1};
		let mut depth = 0;
		for k in 0..n_to_check {
			let i = if look_left {from - 1 - k} else {from + 1 + k};
			let child = as_element(children[i]);
			if name(child) != "mo" {
				continue;
			}
			let text = as_str!(as_text(child));
			if group_starts.contains(&text) {
				depth += 1;
			} else if group_ends.contains(&text) {
				if depth == 0 {
					return if text == bracket {Some(Some(i))} else {None};
				}
				depth -= 1;
			} else if depth == 0 && stops.contains(&text) {
				return None;
			}
		}
		return Some(None);
	}

	/// Returns true if the "∣" (U+2223, LaTeX's \mid) at `children[i_bar]` means "such that":
	/// it is the first separator at the top level of a set ("{x ∣ x > 0}", "{n ∈ ℕ ∣ 3 ∣ n}").
	/// It isn't if a ":", "|", or "∣" comes before it at the top level (e.g., "{d ∈ ℕ : d ∣ n}").
	///
	/// `children` before `i_bar` have been canonicalized; those after it have not.
	/// `is_braced` is true if the row is the contents of "{...}" (the "{" is not in `children`).
	fn is_such_that_mid(children: &[ChildOfElement], i_bar: usize, is_braced: bool) -> bool {
		let found_open = match Self::find_unmatched_bracket(children, i_bar, true, "{", &[":", "∣"]) {
			Some(Some(_)) => true,
			Some(None) if is_braced => false,
			_ => return false,
		};
		// a "|" (other than |x| absolute value bars) before the "∣" is the "such that"
		let n_bars_before = children[..i_bar].iter()
			.filter(|&&child| {let child = as_element(child); name(child) == "mo" && as_text(child) == "|"})
			.count();
		if n_bars_before % 2 == 1 {
			return false;
		}
		// if the "{" is in this row, the matching "}" must be too
		return !found_open || matches!(Self::find_unmatched_bracket(children, i_bar, false, "}", &[]), Some(Some(_)));
	}

	/// Returns true if the "∣" (U+2223, LaTeX's \mid) at `children[i_bar]` is the only top-level bar in "P(...)"
	/// (conditional probability, "P(A ∣ B)").
	/// `row` is the mrow being parsed: for "P\left(A ∣ B\right)" the "(" is the row's first child and the "P" comes before the row.
	/// `children` before `i_bar` have been canonicalized; those after it have not.
	fn is_given_mid(row: Element, children: &[ChildOfElement], i_bar: usize) -> bool {
		// the "(" and its ")" must be found with no other "∣" between them ("|" is allowed for absolute values)
		let Some(Some(i_open)) = Self::find_unmatched_bracket(children, i_bar, true, "(", &["∣"]) else {
			return false;
		};
		if !matches!(Self::find_unmatched_bracket(children, i_bar, false, ")", &["∣"]), Some(Some(_))) {
			return false;
		}
		// what comes before the "(" (skipping an invisible function apply or times) must be "P"
		let is_invisible_op = |el: Element| name(el) == "mo" && matches!(as_str!(as_text(el)), "\u{2061}" | "\u{2062}");
		let before = if i_open > 0 {
			children[..i_open].iter().rev().map(|&child| as_element(child)).find(|&el| !is_invisible_op(el))
		} else {
			row.preceding_siblings().into_iter().rev().map(as_element).find(|&el| !is_invisible_op(el))
		};
		return before.is_some_and(|el| name(el) == "mi" && as_text(el) == "P");
	}

	/// Returns true if the "/" at `children[i_slash]` means "such that" (common in Spanish, Portuguese, and French), as in
	///   {x / x ∈ ℕ, x < 5} or {x ∈ ℝ / x > 0}.
	/// The imperfect/hack test is:
	/// 1. between the opening "{" and the "/" is a variable (mi, possibly scripted) or a variable followed by ∈, ∉, ⊂, or ⊆ and an operand
	/// 2. after the "/" (and before the matching "}") there is a relation (=, <, ≤, ∈, ...)
	///    and no ":" or "|" separator comes before it (e.g., {x/2 : x ∈ ℤ} is division)
	///
	/// `children` before `i_slash` have been canonicalized; those after it have not.
	/// `is_braced` is true if the row is the contents of "{...}" (the "{" is not in `children`); then the row's start and end act as the braces.
	/// 
	/// Fix: this is a lot of code for a small usage, but we need to change the precedence so that it parses with a reasonable structure. 
	fn is_such_that_slash(&self, children: &[ChildOfElement], i_slash: usize, is_braced: bool) -> bool {
		if !self.slash_can_be_such_that {
			return false;
		}

		// left side: find the "{" and check what is between it and the "/"
		let i_open = children[..i_slash].iter().rposition(|&child| {
			let child = as_element(child);
			return name(child) == "mo" && as_text(child) == "{";
		});
		let i_start = match i_open {
			Some(i) => i + 1,
			None => if is_braced {0} else {return false},
		};
		let between: Vec<Element> = children[i_start..i_slash].iter().map(|&child| as_element(child)).collect();
		let is_ok_left_side = match between.len() {
			1 => is_variable(between[0]),
			3 => is_variable(between[0]) &&
				 name(between[1]) == "mo" && matches!(as_str!(as_text(between[1])), "∈" | "∉" | "⊂" | "⊆") &&
				 name(between[2]) != "mo",
			_ => false,
		};
		if !is_ok_left_side {
			return false;
		}

		// right side: look for a relation before the matching "}"
		let mut depth = 0;			// nesting of fences
		let mut in_abs_value = false;	// inside a "|...|" pair at depth 0
		let mut previous_is_operator = true;	// the "/" is an operator
		for &child in &children[i_slash+1..] {
			let child = as_element(child);
			if name(child) != "mo" {
				previous_is_operator = false;
				continue;
			}
			let text = as_str!(as_text(child));
			if Self::OPEN_BRACKETS.contains(&text) {
				depth += 1;
			} else if Self::CLOSE_BRACKETS.contains(&text) {
				if depth == 0 {
					return false;		// matching "}" (or something unbalanced) without seeing a relation
				}
				depth -= 1;
			} else if depth == 0 && text == "|" {
				if in_abs_value {
					in_abs_value = false;		// closing bar
				} else if previous_is_operator {
					in_abs_value = true;		// opening bar (e.g., {x / |x| < 1})
				} else {
					return false;		// "|" used as "such that" (e.g., {x/2 | x ∈ ℤ})
				}
			} else if depth == 0 && !in_abs_value {
				if text == ":" {
					return false;		// ":" used as "such that"
				}
				if is_relation(text) {
					return true;
				}
			}
			previous_is_operator = true;
		}
		return false;

		fn is_variable(el: Element) -> bool {
			let el = if matches!(as_str!(name(el)), "msub" | "msup" | "msubsup") {as_element(el.children()[0])} else {el};
			return name(el) == "mi";
		}

		fn is_relation(text: &str) -> bool {
			// relations have priority 260 (=, <, ≤, ...) and 240 (∈, ⊂, ...)
			return match OPERATORS.get(text) {
				None => false,
				Some(op) => (240..=260).contains(&op.priority),
			};
		}
	}

	fn determine_vertical_bar_op<'a>(&self, original_op: &'static OperatorInfo, mo_node: Element<'a>, 
				next_child: Option<Element<'a>>,
				parse_stack: &'a mut Vec<StackInfo>,
				n_vertical_bars_on_right: usize) -> &'static OperatorInfo {
		// if in a prefix location, it is a left fence
		// note:  if there is an operator on the top of the stack, it wants an operand (otherwise it would have been reduced)
		let operator_str = as_text(mo_node);
		let found_op_info = OPERATORS.get(as_str!(operator_str));
		if found_op_info.is_none() {
			return original_op;
		}
		let op = found_op_info.unwrap();
		if !AMBIGUOUS_OPERATORS.contains(as_str!(operator_str)) {
			// debug!("   op is not ambiguous");
			return original_op;
		};
	
		let operator_versions = OperatorVersions::new(op);
		if let Some(prefix) = operator_versions.prefix &&
		   (top(parse_stack).last_child_in_mrow().is_none() || !top(parse_stack).is_operand) {
			// debug!("   is prefix");
			return prefix;
		}
		
		// We have either a right fence or an infix operand at the top of the stack
		// If this is already parsed, we'd look to the right to see if there is an operand after this child.
		// But it isn't parsed and there might be a prefix operator which will eventually become an operand, so it is tricky.
		// It is even trickier because we might have an implicit times, so we can't really tell
		// For example:  |x|y|z| which can be '|x| y |z|' or '|x |y| z|', or even | (x|y)|z |'
		// We can't really know what is intended (without @intent).
		// It seems like the case where it could be paired with a matching vertical bar as what most people would choose, so we favor that.
	
		// If there is a matching open vertical bar, it is either at the top of the stack or the entry just below the top

		let has_left_match = if let Some(op_prefix) = operator_versions.prefix {
			if ptr_eq(top(parse_stack).op_pair.op, op_prefix) { 	// match at top of stack? (empty matching bars)
				true
			} else if parse_stack.len() > 2 {
				// matching op is below top (operand between matching bars) -- pop, peek, push
				let old_top = parse_stack.pop().unwrap();		
				let top_op = top(parse_stack).op_pair.op;																	// can only access top, so we need to pop off top and push back later
				parse_stack.push(old_top);
				ptr_eq(top_op, op_prefix)
			} else {
				false
			}
		} else {
			false
		};
		if let Some(postfix) =operator_versions.postfix && (next_child.is_none() || has_left_match) {
			// last child in row (must be a close) or we have a left match
			// debug!("   is postfix");
			return postfix;
		} else if next_child.is_none() {
			// operand on left, so prefer infix version
			return if let Some(infix) = operator_versions.infix {infix} else {op};
		}
	
		let next_child = next_child.unwrap();
		if let Some(prefix) = operator_versions.prefix && (n_vertical_bars_on_right & 0x1 != 0) {
			// 	("   is prefix");
			return prefix;		// odd number of vertical bars remain, so consider this the start of a pair
		}
	
		let next_child = get_possible_embellished_node(next_child);
		let next_child_op = if name(next_child) != "mo" {
				None
			} else {
				let next_next_children = next_child.following_siblings();
				let next_next_child = if next_next_children.is_empty() { None } else { Some( as_element(next_next_children[0]) )};
				Some( CanonicalizeContext::find_operator(Some(self), next_child, operator_versions.infix,
									top(parse_stack).last_child_in_mrow(), next_next_child) )
			};
												  
		// If the next child is a prefix op or a left fence, it will reduce to an operand, so don't consider it an operator
		if next_child_op.is_some() && !next_child_op.unwrap().is_left_fence() && !next_child_op.unwrap().is_prefix() {
			if let Some(postfix) =operator_versions.postfix {
				// debug!("   is postfix");
				return postfix;	
			}
		} else if let Some(infix) = operator_versions.infix {
			// debug!("   is infix");
			return infix;	
		}
	
		// nothing good to match
		return op;
	}


	/// Decides whether a parenthesized infix of function expressions is a function call.
	///
	/// Returns `None` unless `node` is a `(...)` / `[...]` group whose interior is
	/// `operand (infix operand)+` with every operand a function expression (a known or likely
	/// function name, a script whose base is one, or a nested such group), or the `)` / `]`
	/// that closed that group. Examples: `(f∘g)`, `(f+g)`, `(sin^2+cos^2)`.
	///
	/// When it is such a head:
	/// - `True` if a following sibling starts with `(` or `[` (after skipping empty `mtext`),
	///   so `(f∘g)(x)` is function application;
	/// - `False` if there are no following siblings or no following paren/bracket, so
	///   `(f∘g)-x` keeps an infix minus and `(f∘g) x` stays times;
	/// - chemistry may still force `False` / `Maybe` via `is_likely_chemical_state`.
	fn composed_function_certainty<'a>(&self, node: Element<'a>, right_siblings: Option<&[ChildOfElement<'a>]>) -> Option<FunctionNameCertainty> {
		if !self.is_composed_function_head(node) {
			return None;
		}
		let Some(right_siblings) = right_siblings else {
			return Some(FunctionNameCertainty::False);
		};
		let non_whitespace = right_siblings.iter().enumerate()
			.find(|&(_, child)| {
				let child = as_element(*child);
				return name(child) != "mtext" || !as_text(child).trim().is_empty();
			});
		let right_siblings = if let Some((i, _)) = non_whitespace { &right_siblings[i..] } else { right_siblings };
		if right_siblings.is_empty() {
			return Some(FunctionNameCertainty::False);
		}

		let first_child = as_element(right_siblings[0]);
		let chem_state_certainty = self.is_likely_chemical_state(node, first_child);
		if chem_state_certainty != FunctionNameCertainty::True {
			return Some(chem_state_certainty);
		}
		if name(first_child) == "mrow" &&
		   !first_child.children().is_empty() {
			let open = as_element(first_child.children()[0]);
			if name(open) == "mo" &&
			   (as_text(open) == "(" || as_text(open) == "[") {
				return Some(self.is_function_name(node, Some(&first_child.children())));
			}
		}
		if right_siblings.len() < 2 {
			return Some(FunctionNameCertainty::False);
		}
		let first_sibling = as_element(right_siblings[0]);
		if name(first_sibling) != "mo" ||
		   (as_text(first_sibling) != "(" &&
		    as_text(first_sibling) != "[") {
			return Some(FunctionNameCertainty::False);
		}
		return Some(FunctionNameCertainty::True);
	}

	/// The node is a parenthesized infix of function expressions, or the `)` / `]` that closed one.
	fn is_composed_function_head(&self, node: Element) -> bool {
		let base = get_possible_embellished_node(node);
		if let Some(interior) = bracketed_function_interior(base) &&
		   self.is_infix_of_functions(&interior) {
			return true;
		}
		if is_close_paren_or_bracket(node) {
			let parent = get_parent(node);
			if let Some(interior) = bracketed_function_interior(parent) &&
			   self.is_infix_of_functions(&interior) {
				return true;
			}
		}
		return false;
	}

	/// A function name, a script whose base is one, or an infix of those.
	fn is_function_expression(&self, node: Element) -> bool {
		let base = get_possible_embellished_node(node);
		let node_name = name(base);
		if node_name == "mi" || node_name == "mtext" {
			return is_function_leaf(base);
		}
		if node_name != "mrow" {
			return false;
		}
		let children = base.children();
		if children.len() == 1 {
			return self.is_function_expression(as_element(children[0]));
		}
		if let Some(interior) = bracketed_function_interior(base) {
			return self.is_infix_of_functions(&interior);
		}
		return self.is_infix_of_functions(&children);

		/// Names that count as functions without looking at what follows them.
		fn is_function_leaf(node: Element) -> bool {
			let text_ns = as_text(node);
			let text = text_ns.trim();
			if text.is_empty() || has_intent(node, ":unit") {
				return false;
			}
			return crate::definitions::SPEECH_DEFINITIONS.with(|defs| {
				let defs = defs.borrow();
				let names = defs.get_hashset("FunctionNames").unwrap();
				if names.contains(&text.to_ascii_lowercase()) {
					return true;
				}
				let shapes = defs.get_hashset("GeometryShapes").unwrap();
				if shapes.contains(text) {
					return true;
				}
				let likely_names = defs.get_hashset("LikelyFunctionNames").unwrap();
				if likely_names.contains(text) {
					return true;
				}
				let mut chars = text.chars();
				let first_char = chars.next().unwrap();
				return chars.next().is_some() && first_char.is_uppercase();
			});
		}
	}

	/// `operand (infix-mo operand)+`, unwrapping a single nested `mrow` from the paren parser.
	fn is_infix_of_functions(&self, children: &[ChildOfElement]) -> bool {
		if children.len() == 1 {
			let only = as_element(children[0]);
			if name(only) == "mrow" {
				return self.is_infix_of_functions(&only.children());
			}
			// the quotient of two functions, e.g. "(g/f)(x)" written with mfrac
			if name(only) == "mfrac" {
				let parts = only.children();
				return self.is_function_expression(as_element(parts[0])) &&
				       self.is_function_expression(as_element(parts[1]));
			}
			return false;
		}
		if children.len() < 3 || children.len().is_multiple_of(2) {
			return false;
		}
		let mut i = 0;
		while i < children.len() {
			if !self.is_function_expression(as_element(children[i])) {
				return false;
			}
			i += 1;
			if i == children.len() {
				return true;
			}
			if !mo_has_infix_form(as_element(children[i])) {
				return false;
			}
			i += 1;
		}
		return false;
	}

	// return FunctionNameCertainty::False or Maybe if 'node' is a chemical element and is followed by a state (solid, liquid, ...)
	//  in other words, we are certain this can't be a function since it looks like it is or might be chemistry
	fn is_likely_chemical_state<'a>(&self, node: Element<'a>, right_sibling: Element<'a>) -> FunctionNameCertainty {
		assert_eq!(name(get_parent(node)), "mrow"); // should be here because we are parsing an mrow
	
		// debug!("   in is_likely_chemical_state: '{}'?",element_summary(node));
		let node_chem_raw = node.attribute_value(MAYBE_CHEMISTRY);
		let node_chem_likelihood = node_chem_raw.as_deref();
		if node.attribute(MAYBE_CHEMISTRY).is_none() {
			return FunctionNameCertainty::True;
		}

		if name(right_sibling) == "mrow" {		// clean_chemistry_mrow made sure any state-like structure is an mrow
			let state_likelihood = likely_chem_state(right_sibling);
			if state_likelihood > 0 {
				right_sibling.set_attribute_value(MAYBE_CHEMISTRY, state_likelihood.to_string().as_str());
				// at this point, we know both node and right_sibling are positive, so we have at least a maybe
				if state_likelihood + node_chem_likelihood.unwrap().parse::<i32>().unwrap() > 2 {
					return FunctionNameCertainty::False;
				} else {
					return FunctionNameCertainty::Maybe
				}
			}
		}

		return FunctionNameCertainty::True;
	}
	
	// Try to figure out whether an <mi> is a function name or not.
	// There are two important cases depending upon whether parens/brackets are used or not.
	// E.g, sin x and f(x)
	// 1. If parens follow the name, then we use a more inclusive set of heuristics as it is more likely a function
	// The heuristics used are:
	//   - it is on the list of known function names (e.g., "sin" and "log")
	//   - it is on the list of likely function names (e.g, f, g, h)
	//   - multi-char names that begin with a capital letter (e.g, "Tr")
	//   - there is a single token inside the parens (why else would someone use parens), any name (e.g, a(x))
	//	 - if there are multiple comma-separated args
	//   - if the name doesn't appear inside the parens (e.g., n(n+1))
	//   - GeometryShapes also always returns True (△ABC, etc)
	//   - a parenthesized infix of function expressions followed by parens (e.g., (f∘g)(x), (sin^2+cos^2)(θ))
	//  FIX: a postfix prime on a complex function head, e.g. (f^2/g)'(x), is still not recognized
	//
	// 2. If there are no parens, then only names on the known function list are used (e.g., "sin x")
	//
	// If the name if followed by parens but doesn't fit into the above categories, we return a "maybe"
	fn is_function_name<'a>(&self, node: Element<'a>, right_siblings: Option<&[ChildOfElement<'a>]>) -> FunctionNameCertainty {
		let base_of_name = get_possible_embellished_node(node);
		if has_blank_intent(base_of_name) {
			return FunctionNameCertainty::False;	// a blank stands for something left out (e.g., an operator)
		}
		if has_intent(base_of_name, ":unit") {
			return FunctionNameCertainty::False;	// "min" and "sec" are also function names
		}

		// actually only 'mi' should be legal here, but some systems used 'mtext' for multi-char variables
		let node_name = name(base_of_name);
		if node_name != "mi" && node_name != "mtext" {
			// Parenthesized compositions such as (f∘g) are rare; only look once a plain name is ruled out.
			if let Some(certainty) = self.composed_function_certainty(node, right_siblings) {
				return certainty;
			}
			return FunctionNameCertainty::False;
		}
		// whitespace is sometimes added to the mi since braille needs it, so do a trim here to get function name
		let base_name_ns = as_text(base_of_name);
		let base_name = base_name_ns.trim();
		if base_name.is_empty() {
			return FunctionNameCertainty::False;
		}
		// debug!("    is_function_name({}), {} following nodes", base_name, if right_siblings.is_none() {"No".to_string()} else {right_siblings.unwrap().len().to_string()});
		return crate::definitions::SPEECH_DEFINITIONS.with(|defs| {
			// names that are always function names (e.g, "sin" and "log")
			let defs = defs.borrow();
			let names = defs.get_hashset("FunctionNames").unwrap();
			// UEB seems to think "Sin" (etc) is used for "sin", so we move to lower case
			if names.contains(&base_name.to_ascii_lowercase()) {
				// debug!("     ...is in FunctionNames");
				return FunctionNameCertainty::True;	// always treated as function names
			}

			// We include shapes as function names so that △ABC makes sense since △ and
			//   the other shapes are not in the operator dictionary
			let shapes = defs.get_hashset("GeometryShapes").unwrap();
			if shapes.contains(base_name) {
				return FunctionNameCertainty::True;	// always treated as function names
			}
	
			if right_siblings.is_none() {
				return FunctionNameCertainty::False;	// only accept known names, which is tested above
			}

			// make sure that what follows starts and ends with parens/brackets
			assert_eq!(name(get_parent(node)), "mrow");
			let right_siblings = right_siblings.unwrap();
			let non_whitespace = right_siblings.iter().enumerate()
						.find(|&(_, child)| {
							let child = as_element(*child);
							name(child) != "mtext" || !as_text(child).trim().is_empty()
						});
			let right_siblings = if let Some( (i, _) ) = non_whitespace {&right_siblings[i..]} else {right_siblings};
			if right_siblings.is_empty() {
				// debug!("     ...right siblings not None, but zero of them");
				return FunctionNameCertainty::False;
			}

			let first_child = as_element(right_siblings[0]);
					
			// clean_chemistry wrapped up a state in an mrow and this is assumed by is_likely_chemical_state()
			let chem_state_certainty = self.is_likely_chemical_state(node, first_child);
			if chem_state_certainty != FunctionNameCertainty::True {
				// debug!("      ...is_likely_chemical_state says it is a function ={:?}", chem_state_certainty);
				return chem_state_certainty;
			}

			if name(first_child) == "mrow" && is_left_paren(as_element(first_child.children()[0])) {
				// debug!("     ...trying again after expanding mrow");
				return self.is_function_name(node, Some(&first_child.children()));
			}

			if right_siblings.len() < 2 {
				// debug!("     ...not enough right siblings");
				return FunctionNameCertainty::False;	// can't be (...)
			}

			// at least two siblings are this point -- check that they are parens/brackets
			// we can only check the open paren/bracket because the right side is unparsed and we don't know the close location
			let first_sibling = as_element(right_siblings[0]);
			if name(first_sibling) != "mo"  || !is_left_paren(first_sibling) {  // '(' or '['
				// debug!("     ...first sibling is not '(' or '['");
				return FunctionNameCertainty::False;
			}
	
			let likely_names = defs.get_hashset("LikelyFunctionNames").unwrap();
			if likely_names.contains(base_name) {
				return FunctionNameCertainty::True;	// don't bother checking contents of parens, consider these as function names
			}
	
			if is_single_arg(as_str!(as_text(first_sibling)), &right_siblings[1..]) {
				// debug!("      ...is single arg");
				return FunctionNameCertainty::True;	// if there is only a single arg, why else would you use parens?
			};

			if is_comma_arg(as_str!(as_text(first_sibling)), &right_siblings[1..]) {
				// debug!("      ...is comma arg");
				return FunctionNameCertainty::True;	// if there is only a single arg, why else would you use parens?
			};
	
			// FIX: should really make sure all the args are marked as MAYBE_CHEMISTRY, but we don't know the matching close paren/bracket
			if node.attribute(MAYBE_CHEMISTRY).is_some() &&
			   as_element(right_siblings[1]).attribute(MAYBE_CHEMISTRY).is_some() {
				return FunctionNameCertainty::False;
			}
	
			// Names like "Tr" are likely function names, single letter names like "M" or "J" are iffy
			// This needs to be after the chemical state check above to rule out Cl(g), etc
			// This would be better if it were part of 'likely_names' as "[A-Za-z]+", but reg exprs don't work in HashSets.
			// FIX: create our own struct and write appropriate traits for it and then it could work
			let mut chars = base_name.chars();
			let first_char = chars.next().unwrap();		// we know there is at least one byte in it, hence one char
			if chars.next().is_some() && first_char.is_uppercase() {
				// debug!("      ...is uppercase name");
				return FunctionNameCertainty::True;
			}

			// debug!("      ...didn't match options to be a function");
			// debug!("Right siblings:\n{}  ", right_siblings.iter().map(|&child| mml_to_string(as_element(child))).collect::<Vec<String>>().join("\n  "));
			return if is_name_inside_parens(base_name, right_siblings) {FunctionNameCertainty::False} else {FunctionNameCertainty::Maybe};
		});
	
		fn is_single_arg(open: &str, following_nodes: &[ChildOfElement]) -> bool {
			// following_nodes are nodes after "("
			if following_nodes.is_empty() {
				return true;		// "a(" might or might not be a function call -- treat as "is" because we can't see more 
			}
	
			let first_child = as_element(following_nodes[0]);
			if is_matching_right_paren(open, first_child) {
				return true;		// no-arg case "a()"
			}
	
			// could be really picky and restrict to checking for only mi/mn
			// that might make more sense in stranger cases, but mfrac, msqrt, etc., probably shouldn't have parens if times 
			return following_nodes.len() > 1 && 
					name(first_child) != "mrow" &&
					is_matching_right_paren(open, as_element(following_nodes[1]));
		}
	
		fn is_comma_arg(open: &str, following_nodes: &[ChildOfElement]) -> bool {
			// following_nodes are nodes after "("
			if following_nodes.len() == 1 {
				return false;
			}

			let first_child = as_element(following_nodes[1]);
			if name(first_child) == "mrow" {
				return is_comma_arg(open, &first_child.children()[..]);
			}

			// FIX: this loop is very simplistic and could be improved to count parens, etc., to make sure "," is at top-level
			for child in following_nodes {
				let child = as_element(*child);
				if name(child) == "mo" {
					if as_text(child) == "," {
						return true;
					}
					if is_matching_right_paren(open, child) {
						return false;
					}
				}
			}
			
			return false;
		}
	
		fn is_left_paren(node: Element) -> bool {
			if name(node) != "mo" {
				return false;
			}
			let text = as_text(node);
			return text == "(" || text == "[";
		}
	
		fn is_matching_right_paren(open: &str, node: Element) -> bool {
			if name(node) != "mo" {
				return false;
			}
			let text = as_text(node);
			// debug!("         is_matching_right_paren: open={}, close={}", open, text);
			return (open == "(" && text == ")") || (open == "[" && text == "]");
		}

		/// Returns true if the name of the potential function is inside the parens. In that case, it is very unlikely to be a function call
		/// For example, "n(n+1)"
		fn is_name_inside_parens(function_name: &str, right_siblings: &[ChildOfElement]) -> bool {
			// the first child of right_siblings is either '(' or '['
			// right_siblings may extend well beyond the closing parens, so we first break this into finding the contents
			// then we search the contents for the name
			match find_contents(right_siblings) {
				None => return false,
				Some(contents) => return is_name_inside_contents(function_name, contents),
			}
			

			fn find_contents<'a>(right_siblings: &'a[ChildOfElement<'a>]) -> Option<&'a[ChildOfElement<'a>]> {
				let open_text = as_text(as_element(right_siblings[0]));
				let close_text = if open_text == "("  { ")" } else { "]" };
				let mut nesting_level = 1;
				let mut i = 1;
				while i < right_siblings.len() {
					let child = as_element(right_siblings[i]);
					if name(child) == "mo" {
						let op_text = as_text(child);
						if op_text == open_text {
							nesting_level += 1;
						} else if op_text == close_text {
							if nesting_level == 1 {
								return Some(&right_siblings[1..i]);
							} 
							nesting_level -= 1;
						}
					}
					i += 1;
				}
				return None;	// didn't find matching paren
			}

			fn is_name_inside_contents(function_name: &str, contents: &[ChildOfElement]) -> bool {
				for child in contents {
					// in an intent tree, an element that isn't a MathML leaf can have text in it (e.g., intent='identity-matrix' on an 'mi')
					let Some(child) = child.element() else { continue; };
					// debug!("is_name_inside_contents: child={}", mml_to_string(child));
					if is_leaf(child) {
						let text = as_text(child);
						if (name(child) == "mi" || name(child) == "mtext") && text == function_name {
							return true;
						}
					} else if is_name_inside_contents(function_name, &child.children()) {
						return true;
					}
				}
				return false;
			}
		}
	}
	
	fn is_mixed_fraction<'a>(&self, integer_part: Element<'a>, fraction_children: &[ChildOfElement<'a>]) -> Result<bool> {
		// do some simple disqualifying checks on the fraction part
		if fraction_children.is_empty() {
			return Ok( false );
		}
		let right_child = as_element(fraction_children[0]);
		let right_child_name = name(right_child);
		if ! (right_child_name == "mfrac" ||
			 (right_child_name == "mrow" && right_child.children().len() == 3) ||
		     (right_child_name == "mn" && fraction_children.len() >= 3) ) {
			return Ok( false );
		};

		let patterns = &self.patterns;
		if !is_integer_part_ok(integer_part, patterns) {
			return Ok( false );
		}
		
		if right_child_name == "mfrac" {
			return Ok( is_mfrac_ok(right_child, patterns) );
		}

		return is_linear_fraction(self, fraction_children);


		fn is_int(integer_part: Element, patterns: &CanonicalizeContextPatterns) -> bool {
			return name(integer_part) == "mn"  && !patterns.style.has_decimal_mark(as_str!(as_text(integer_part)));
		}

		fn is_shape(element: Element) -> bool {
			return is_leaf(element) && crate::definitions::SPEECH_DEFINITIONS.with(|definitions| {
				return definitions.borrow().get_hashset("GeometryShapes").unwrap().contains(as_text(element).trim());
			});
		}

		fn is_integer_part_ok(integer_part: Element, patterns: &CanonicalizeContextPatterns) -> bool {
			// integer part must be either 'n' or '-n' (in an mrow)
			let integer_part_name = name(integer_part);
			if integer_part_name == "mrow" {
				let children = integer_part.children();
				if children.len() == 2 &&
				   name(as_element(children[0])) == "mo" &&
				   as_text(as_element(children[0])) == "-" {
					let integer_part = as_element(children[1]);
					return is_int(integer_part, patterns);
				}
				return false;
			};
		
			return is_int(integer_part, patterns);
		}

		fn is_mfrac_ok(fraction_part: Element, patterns: &CanonicalizeContextPatterns) -> bool {
			// fraction_part needs to have integer numerator and denominator (already tested it is a frac)
			// One of them can be a shape that stands for an omitted number ("6 △/3")
			let fraction_children = fraction_part.children();
			if fraction_children.len() != 2 {
				return false;
			}
			let numerator = as_element(fraction_children[0]);
			let denominator = as_element(fraction_children[1]);
			return (is_int(numerator, patterns) && (is_int(denominator, patterns) || is_shape(denominator))) ||
				   (is_shape(numerator) && is_int(denominator, patterns));
		}

		fn is_linear_fraction(canonicalize: &CanonicalizeContext, fraction_children: &[ChildOfElement]) -> Result<bool> {
			// two possibilities
			// 1. '3 / 4' is in an mrow
			// 2. '3 / 4' are three separate elements
			let first_child = as_element(fraction_children[0]);
			if name(first_child) == "mrow" {
				if first_child.children().len() != 3 {
					return Ok( false );
				}
				return is_linear_fraction(canonicalize, &first_child.children())
			}
			
			
			// the length has been checked
			assert!(fraction_children.len() >= 3);
			
			let patterns = &canonicalize.patterns;
			if !is_int(first_child, patterns) {
				return Ok( false );
			}
			let slash_part = as_element(fraction_children[1]);
			if name(slash_part) != "mo" {
				return Ok( false );
			}
			let slash_part = canonicalize.canonicalize_mrows(slash_part)?;
			if as_text(slash_part) == "/" {
				let denom = as_element(fraction_children[2]);
				if name(denom) != "mn" {
					return Ok( false );
				}
				let denom = canonicalize.canonicalize_mrows(denom)?;
				return Ok( is_int(denom, patterns) );
			}
			return Ok( false );
		}
	}

	/// implied comma when two numbers are adjacent and are in a script position
	fn is_implied_comma<'a>(&self, prev: Element<'a>, current: Element<'a>, mrow: Element<'a>) -> bool {
		if name(prev) != "mn" || name(current) != "mn" {
			return false;
		}

		assert_eq!(name(mrow), "mrow");
		let container = get_parent(mrow);
		let name = name(container);

		// test for script position is that it is not the base and hence has a preceding sibling
		return (name == "msub" || name == "msubsup" || name == "msup") && !mrow.preceding_siblings().is_empty();
	}

	/// implied separator when two capital letters are adjacent or two chemical elements
	fn is_implied_chemical_bond<'a>(&self, prev: Element<'a>, current: Element<'a>) -> bool {
		// debug!("is_implied_chemical_bond: previous: {:?}", prev.preceding_siblings());
		// debug!("is_implied_chemical_bond: following: {:?}", prev.following_siblings());
		if prev.attribute(MAYBE_CHEMISTRY).is_none() || current.attribute(MAYBE_CHEMISTRY).is_none() {
			return false;
		}
		// ABC example where B and C are chemical elements is why we need to scan further than just checking B and C
		// look for an mi/mtext with @MAYBE_CHEMISTRY until we get to something that can't have it
		for child in prev.preceding_siblings() {
			if !is_valid_chemistry(as_element(child)) {
				return false;
			}
		}
		for child in current.following_siblings() {
			if !is_valid_chemistry(as_element(child)) {
				return false;
			}
		}
		return true;		// sequence of all MAYBE_CHEMISTRY

		fn is_valid_chemistry(child: Element) -> bool {
			let child = get_possible_embellished_node(child);
			return child.attribute(MAYBE_CHEMISTRY).is_some() || (name(child) != "mi" && name(child) != "mtext");
		}
	}

	/// implied separator when two capital letters are adjacent or two chemical elements
	/// also for adjacent omission chars
	fn is_implied_separator<'a>(&self, prev: Element<'a>, current: Element<'a>) -> bool {
		if name(prev) != "mi" || name(current) != "mi" {
			return false;
		}

		// trim because whitespace might have gotten stuffed into the <mi>s
		let prev_ns = as_text(prev);
		let prev_text = prev_ns.trim();
		let current_ns = as_text(current);
		let current_text = current_ns.trim();
		return prev_text.len() == 1 && current_text.len() == 1 &&
			   ((is_cap(prev_text) && is_cap(current_text)) ||
			    (prev_text=="_" && current_text=="_"));


		fn is_cap(str: &str) -> bool {
			assert_eq!(str.len(), 1);
			return str.chars().next().unwrap().is_ascii_uppercase();
		}
	}
	
	fn is_invisible_char_element(mathml: Element) -> bool {
		if !is_leaf(mathml) {
			return false
		}
		let text = as_text(mathml);
		if text.len() != 3 {   // speed hack: invisible chars are three UTF-8 chars
			return false;
		} 
		let ch = text.chars().next().unwrap();
		return ('\u{2061}'..='\u{2064}').contains(&ch);
	}

	// Add the current operator if it's not n-ary to the stack
	// 'current_child' and it the operator to the stack.
	fn shift_stack<'s, 'a:'s, 'op:'a>(
				&self, parse_stack: &'s mut Vec<StackInfo<'a, 'op>>,
				current_child: Element<'a>, 
				current_op: OperatorPair<'op>) -> (Element<'a>, OperatorPair<'op>) {
		let mut new_current_child = current_child;
		let mut new_current_op = current_op.clone();
		let previous_op = top(parse_stack).op_pair.clone();
		// debug!(" shift_stack: mrow len={}", top(parse_stack).mrow.children().len().to_string());
		// debug!(" shift_stack: shift on '{}'; ops: prev '{}/{}', cur '{}/{}'",
		// 		element_summary(current_child),show_invisible_op_char(previous_op.ch), previous_op.op.priority,
		// 		show_invisible_op_char(current_op.ch), current_op.op.priority);
		if !current_op.op.is_nary(previous_op.op) {
			// grab operand on top of stack (if there is one) and make it part of the new mrow since current op has higher precedence
			// if operators are the same and are binary, then this push makes them act as left associative
			let mut top_of_stack = parse_stack.pop().unwrap();
			if top_of_stack.mrow.children().is_empty() || (!top_of_stack.is_operand && !current_op.op.is_right_fence()) {
				// "bad" syntax - no operand on left -- don't grab operand (there is none)
				//   just start a new mrow beginning with operator
				// FIX -- check this shouldn't happen:  parse_stack.push(top_of_stack);
				parse_stack.push( top_of_stack );		// put top back on
				parse_stack.push( StackInfo::new(current_child.document()) );
			} else if current_op.op.is_right_fence() {
				// likely, but not necessarily, there is a left fence to start the mrow
				// this is like the postfix case except we grab the entire mrow, push on the close, and make that the mrow
				// note:  the code does these operations on the stack for consistency, but it could be optimized without push/popping the stack
				let mrow = top_of_stack.mrow;
				top_of_stack.add_child_to_mrow(current_child, current_op);
				// debug!("shift_stack: after adding right fence to mrow:\n{}", mml_to_string(mrow));
				new_current_op = OperatorPair::new();							// treat matched brackets as operand
				new_current_child = mrow;
				let children = mrow.children();
				let base_of_first_child = get_possible_embellished_node(as_element(children[0]));
				// debug!("looking for left fence: len={}, {:#?}", children.len(), CanonicalizeContext::find_operator(Some(self), base_of_first_child, None, Some(as_element(children[0])), Some(mrow)));
				// a left fence always causes a push, so there wasn't one if nothing is left on the stack
				if parse_stack.is_empty() ||
				   children.len() == 2 &&
				   (name(base_of_first_child) != "mo" ||
				    !CanonicalizeContext::find_operator(Some(self), base_of_first_child, None,
														Some(as_element(children[0])), Some(mrow)).is_left_fence()) {
					// the mrow did *not* start with an open (hence no push)
					// since parser really wants balanced parens to keep stack state right, we do a push here
					parse_stack.push( StackInfo::new(mrow.document()) );
				} else {
					// the mrow started with some open fence (which caused a push) -- add the close, pop, and push on the "operand"
					new_current_child = self.potentially_lift_script(mrow)
				}
			} else if current_op.op.is_postfix() {
				// grab the left operand and start a new mrow with it and the operator -- put those back on the stack
				// note:  the code does these operations on the stack for consistency, but it could be optimized without push/popping the stack
				let previous_child = top_of_stack.remove_last_operand_from_mrow();					// remove operand from mrow
				parse_stack.push(top_of_stack);
				let mut new_top_of_stack = StackInfo::with_op(&current_child.document(), previous_child, current_op.clone()); // begin new mrow with operand
				new_top_of_stack.add_child_to_mrow(current_child, current_op);	// add on operator
				new_current_child = new_top_of_stack.mrow;								// grab for pushing on old mrow
				new_current_op = OperatorPair::new();								// treat "reduced" postfix operator & operand as an operand
				// debug!("shift_stack: after adding postfix to mrow has len: {}", new_current_child.children().len().to_string());
			} else {
				// normal infix op case -- grab the left operand and start a new mrow with it and the operator
				let previous_child = top_of_stack.remove_last_operand_from_mrow();
				parse_stack.push(top_of_stack);
				parse_stack.push( StackInfo::with_op(&current_child.document(),previous_child, current_op) );
			}
		}
		return (new_current_child, new_current_op);
	}
	
	
	fn reduce_stack<'s, 'a:'s, 'op:'a>(&self, parse_stack: &'s mut Vec<StackInfo<'a, 'op>>, current_priority: usize) {
		let mut prev_priority = top(parse_stack).priority();
		// debug!(" reduce_stack: stack len={}, priority: prev={}, cur={}", parse_stack.len(), prev_priority, current_priority);
		while current_priority < prev_priority {					// pop off operators until we are back to the right level
			if parse_stack.len() == 1 {
				break;			// something went wrong -- break before popping too much
			}
			prev_priority = self.reduce_stack_one_time(parse_stack);
		};
	}

	fn reduce_stack_one_time<'s, 'a:'s, 'op:'a>(&self, parse_stack: &'s mut Vec<StackInfo<'a, 'op>>) -> usize {
		let mut top_of_stack = parse_stack.pop().unwrap();
		// debug!(" ..popped len={} op:'{}/{}', operand: {}",
		// 		top_of_stack.mrow.children().len(),
		// 		show_invisible_op_char(top_of_stack.op_pair.ch), top_of_stack.op_pair.op.priority,
		// 		top_of_stack.is_operand);
		let mut mrow = top_of_stack.mrow;
		if mrow.children().len() == 1 && CanonicalizeContext::is_ok_to_merge_mrow_child(mrow) {
			// should have added at least operator and operand, but input might not be well-formed
			// in this case, unwrap the mrow and expose the single child for pushing onto stack
			let single_child = top_of_stack.remove_last_operand_from_mrow();
			mrow = single_child;
		}

		let mut top_of_stack = parse_stack.pop().unwrap();
		top_of_stack.add_child_to_mrow(mrow, OperatorPair::new());	// mrow on top is "parsed" -- now add it to previous
		let prev_priority = top_of_stack.priority();
		parse_stack.push(top_of_stack);
		return prev_priority;
	}
	
	fn is_trig_arg<'a, 'op:'a>(&self, previous_child: Element<'a>, current_child: Element<'a>, parse_stack: &mut Vec<StackInfo<'a, 'op>>) -> bool {
		// We have operand-operand and know we want multiplication at this point. 
		// Check for special case where we want multiplication to bind more tightly than function app (e.g, sin 2x, sin -2xy)
		// We only want to do this for simple args
		// debug!("  is_trig_arg: prev {}, current {}, Stack:", element_summary(previous_child), element_summary(current_child));
		// parse_stack.iter().for_each(|stack_info| debug!("    {}", stack_info));
		if !IsNode::is_simple(current_child) {
			return false;
		}
		// This only matters if we are not inside of parens
		if IsBracketed::is_bracketed(previous_child, "(", ")", false, false) ||
		   IsBracketed::is_bracketed(previous_child, "[", "]", false, false) {
			return false;
		}
	
		// Use lower priority multiplication if current_child is a function (e.g. "cos" in "sin x cos 3y")
		// if !is_trig(current_child) {
		if self.is_function_name(current_child, None) == FunctionNameCertainty::True {
			return false;
		}
		// Three cases:
		// 1. First operand-operand (e.g, sin 2x, where 'current_child' is 'x') -- top of stack is mrow('sin' f_apply '2')
		// 2. Another First operand-operand (e.g, sin -2x, where 'current_child' is 'x') -- top of stack is mrow('-' '2'), next is mrow('sin', f_apply)
		// 3. Subsequent operand-operand (e.g, sin 2xy, where 'current_child' is 'y') -- top of stack is mrow('2' 'times' 'x')
		//    Note: IMPLIED_TIMES_HIGH_PRIORITY is only present if we have a trig function
		let op_on_top = &top(parse_stack).op_pair;
		if ptr_eq(op_on_top.op, *INVISIBLE_FUNCTION_APPLICATION) {
			let function_element = as_element(top(parse_stack).mrow.children()[0]);
			return is_trig(function_element);
		}
		if ptr_eq(op_on_top.op, *PREFIX_MINUS) {
			if parse_stack.len() < 2 {
				return false;
			}
			let next_stack_info = &parse_stack[parse_stack.len()-2];
			if !ptr_eq(next_stack_info.op_pair.op, *INVISIBLE_FUNCTION_APPLICATION) {
				return false;
			}
			let function_element = as_element(next_stack_info.mrow.children()[0]);
			if is_trig(function_element) {
				// want '- 2' to be an mrow; don't want '- 2 x ...' to be the mrow (IMPLIED_TIMES_HIGH_PRIORITY is an internal hack)
				self.reduce_stack_one_time(parse_stack);
				return true;
			}
			return false;
		}
		return ptr_eq(op_on_top.op, &IMPLIED_TIMES_HIGH_PRIORITY);

		fn is_trig(node: Element) -> bool {
			let base_of_name = get_possible_embellished_node(node);
	
			// actually only 'mi' should be legal here, but some systems used 'mtext' for multi-char variables
			let node_name = name(base_of_name);
			if node_name != "mi" && node_name != "mtext" {
				return false;
			}
			// whitespace is sometimes added to the mi since braille needs it, so do a trim here to get function name
			let base_name_ns = as_text(base_of_name);
			let base_name = base_name_ns.trim();
			if base_name.is_empty() {
				return false;
			}
			return crate::definitions::SPEECH_DEFINITIONS.with(|defs| {
				// names that are always function names (e.g, "sin" and "log")
				let defs = defs.borrow();
				let names = defs.get_hashset("TrigFunctionNames").unwrap();
				// UEB seems to think "Sin" (etc) is used for "sin", so we move to lower case
				return names.contains(&base_name.to_ascii_lowercase());
			});
		}
	}
	
	
	/*
		canonicalize_mrows_in_mrow is a simple(ish) operator precedence parser.
		It works by keeping a stack of 'StackInfo':
		'StackInfo' has three parts:
		1. the mrow being build
		2. info about the operator in the mrow being build
		3. bool to say whether the last thing is an operator or an operand
	
		When the op priority increases (eg, have "=" and get "+"), we push on
		1. a new mrow -- if the operator has a left operand, we remove the last node in the mrow and it becomes
		   the first (only so far) child of the new mrow
		2. the operator info
	
		When the op priority decreases, we do the following loop until the this new priority > priority on top of stack
		1. pop the StackInfo
		2. add the StackInfo's mrow  as the last child to the new top of the stack
		We also do this when we hit the end of the mrow (we can treat this case as if we have a negative precedence)
	
		+/- are treated as nary operators and don't push/pop in those cases.
		consecutive operands such as nary times are also considered n-ary operators and don't push/pop in those cases.
	*/
	fn canonicalize_mrows_in_mrow<'a>(&self, mrow: Element<'a>) -> Result<Element<'a>> {
		let is_ok_to_merge_child = mrow.children().len() != 1 || CanonicalizeContext::is_ok_to_merge_mrow_child(mrow);
		let mut saved_mrow_attrs = mrow.attributes();	
		assert_eq!(name(mrow), "mrow");
	
		// FIX: don't touch/canonicalize
		// 1. if intent is given -- anything intent references
		// 2. if the mrow starts or ends with a fence, don't merge into parent (parse children only) -- allows for "]a,b["
		let mut parse_stack = vec![StackInfo::new(mrow.document())];
		let mut children = mrow.children();
		let num_children = children.len();
		let is_braced = self.next_mrow_is_braced.replace(false);
	
		for i_child in 0..num_children {
			// debug!("\nDealing with child #{}: {}", i_child, mml_to_string(as_element(children[i_child])));
			if i_child > 0 && name(as_element(children[i_child])) == "mrow" {
				let previous_child = as_element(children[i_child-1]);
				if name(previous_child) == "mo" && as_text(previous_child) == "{" {
					self.next_mrow_is_braced.set(true);		// used for "/" as "such that"
				}
			}
			let mut current_child = self.canonicalize_mrows(as_element(children[i_child]))?;
			children[i_child] = ChildOfElement::Element( current_child );
			let base_of_child = get_possible_embellished_node(current_child);
			if base_of_child.attribute(FUNCTION_LIKELIHOOD_ATTR).is_some() && !top(&parse_stack).is_operand {
				// An earlier parse changed this space to an 'mo' because it followed an operand. It doesn't follow one now
				// (e.g., an mrow was removed because it isn't chemistry), so it is an operand itself.
				base_of_child.remove_attribute(FUNCTION_LIKELIHOOD_ATTR);
				set_mathml_name(base_of_child, "mtext");
			}
			let acts_as_ch = current_child.attribute_value(ACT_AS_OPERATOR);
			let mut current_op = OperatorPair::new();
			// figure what the current operator is -- it either comes from the 'mo' (if we have an 'mo') or it is implied
			if (name(base_of_child) == "mo" &&
			    !( base_of_child.children().is_empty() || as_text(base_of_child) == "\u{00A0}" )) || // shouldn't have empty mo node, but...
			   acts_as_ch.is_some() {
				let previous_op = if top(&parse_stack).is_operand {None} else {Some( top(&parse_stack).op_pair.op )};
				let next_node = if i_child + 1 < num_children {Some(as_element(children[i_child+1]))} else {None};
				if let Some(acts_as_ch) = acts_as_ch {
					// ∇× (etc) hack, including ∇ being a vector (maybe eventually others)
					let temp_mo = create_mathml_element(&current_child.document(), "mo");
					temp_mo.set_text(as_str!(acts_as_ch));
					current_op = OperatorPair{
						ch: acts_as_ch,
						op: CanonicalizeContext::find_operator(Some(self), temp_mo, previous_op,
								top(&parse_stack).last_child_in_mrow(), next_node),
								_phantom: PhantomData,
					};
				} else {
					current_op = OperatorPair{
						ch: as_text(base_of_child),
						op: CanonicalizeContext::find_operator(Some(self), base_of_child, previous_op,
								top(&parse_stack).last_child_in_mrow(), next_node),
								_phantom: PhantomData,
					};
		
					// deal with vertical bars which might be infix, open, or close fences
					// note: mrow shrinks as we iterate through it (removing children from it)
					current_op.op = self.determine_vertical_bar_op(
						current_op.op,
						base_of_child,
						next_node,
						&mut parse_stack,
						self.n_vertical_bars_on_right(&children[i_child+1..], as_str!(current_op.ch))
					);

					// "/" can mean "such that" in some languages, and LaTeX writes \mid as "∣" (divides): the first one in a set
					// ("{n ∈ ℕ ∣ 3 ∣ n}") is "such that", and in "P(A ∣ B)" it is "given". They then have the low priority of "|"
					// (so "P(|X| > 1 ∣ Y)" parses).
					let is_slash = as_str!(current_op.ch) == "/";
					let is_mid = as_str!(current_op.ch) == "∣";
					if (is_slash && self.is_such_that_slash(&children, i_child, is_braced)) ||
					   (is_mid && Self::is_such_that_mid(&children, i_child, is_braced)) {
						current_op.op = *SUCH_THAT_SLASH;
						base_of_child.set_attribute_value(SUCH_THAT_ATTR, "true");
					} else if is_mid && Self::is_given_mid(mrow, &children, i_child) {
						current_op.op = *SUCH_THAT_SLASH;
					}
				}
			} else {
				let previous_child = top(&parse_stack).last_child_in_mrow();
				if let Some(previous_child) = previous_child {
					let base_of_previous_child = get_possible_embellished_node(previous_child);
					let acts_as_ch = previous_child.attribute_value(ACT_AS_OPERATOR);
					if name(base_of_previous_child) != "mo" && acts_as_ch.is_none() {
						let likely_function_name = self.is_function_name(previous_child, Some(&children[i_child..]));
						if name(base_of_child) == "mtext" && as_text(base_of_child) == "\u{00A0}" {
							base_of_child.set_attribute_value(FUNCTION_LIKELIHOOD_ATTR, &(likely_function_name == FunctionNameCertainty::True).to_string());
							base_of_child.remove_attribute("data-was-mo");
							set_mathml_name(base_of_child, "mo");
							let mut top_of_stack = parse_stack.pop().unwrap();
							top_of_stack.add_child_to_mrow(current_child, OperatorPair{ ch: op_ch("\u{00A0}"), op: *INVISIBLE_FUNCTION_APPLICATION, _phantom: PhantomData });		// whitespace -- make part of mrow to keep out of parse
							parse_stack.push(top_of_stack);
							continue;
						}
						// consecutive operands -- add an invisible operator as appropriate
						current_op = if likely_function_name == FunctionNameCertainty::True {
									OperatorPair{ ch: op_ch("\u{2061}"), op: *INVISIBLE_FUNCTION_APPLICATION, _phantom: PhantomData }
								} else if self.is_mixed_fraction(previous_child, &children[i_child..])? {
									OperatorPair{ ch: op_ch("\u{2064}"), op: *IMPLIED_INVISIBLE_PLUS, _phantom: PhantomData }
								} else if self.is_implied_comma(previous_child, current_child, mrow) {
									OperatorPair{ ch: op_ch("\u{2063}"), op: *IMPLIED_INVISIBLE_COMMA, _phantom: PhantomData }
								} else if self.is_implied_chemical_bond(previous_child, current_child) {
									OperatorPair{ ch: op_ch("\u{2063}"), op: &IMPLIED_CHEMICAL_BOND, _phantom: PhantomData }
								} else if self.is_implied_separator(previous_child, current_child) {
									OperatorPair{ ch: op_ch("\u{2063}"), op: &IMPLIED_SEPARATOR_HIGH_PRIORITY, _phantom: PhantomData }
								} else if is_currency_times_pair(base_of_previous_child, base_of_child) {
									// Bind currency to the number tighter than `/` (`($ ⁢ 5) / l`, `(5 ⁢ €) / l`).
									OperatorPair{ ch: op_ch("\u{2062}"), op: &IMPLIED_TIMES_CURRENCY, _phantom: PhantomData }
								} else if self.is_trig_arg(base_of_previous_child, base_of_child, &mut parse_stack) {
									OperatorPair{ ch: op_ch("\u{2062}"), op: &IMPLIED_TIMES_HIGH_PRIORITY, _phantom: PhantomData }
								} else {
									OperatorPair{ ch: op_ch("\u{2062}"), op: *IMPLIED_TIMES, _phantom: PhantomData }
								};
						if let Some(attr_val) = base_of_child.attribute_value(CHANGED_ATTR).as_deref()
							&& attr_val == "data-was-mo" {
								// it really should be an operator
								base_of_child.remove_attribute(CHANGED_ATTR);
								set_mathml_name(base_of_child, "mo");
							}
						if name(base_of_child) == "mo" {
							current_op.ch = as_text(base_of_child);
							// debug!("  Found whitespace op '{}'/{}", show_invisible_op_char(current_op.ch), current_op.op.priority);
						} else {
							let implied_mo = create_mo(current_child.document(), as_str!(current_op.ch), ADDED_ATTR_VALUE);
							if likely_function_name == FunctionNameCertainty::Maybe {
								implied_mo.set_attribute_value("data-function-guess", "true");
							}
							// debug!("  Found implicit op {}/{} [{:?}]", show_invisible_op_char(current_op.ch), current_op.op.priority, likely_function_name);
							self.reduce_stack(&mut parse_stack, current_op.op.priority);		
							let shift_result = self.shift_stack(&mut parse_stack, implied_mo, current_op.clone());
							// ignore shift_result.0 which is just 'implied_mo'
							assert_eq!(implied_mo, shift_result.0);
							assert!( ptr_eq(current_op.op, shift_result.1.op) );
							let mut top_of_stack = parse_stack.pop().unwrap();
							top_of_stack.add_child_to_mrow(implied_mo, current_op);
							parse_stack.push(top_of_stack);
							current_op = OperatorPair::new();	
						}
					}
				}
			}
	
			if !ptr_eq(current_op.op, &ILLEGAL_OPERATOR_INFO) {
				if current_op.op.is_left_fence() || current_op.op.is_prefix() {
					if top(&parse_stack).is_operand {
						// will end up with duplicate operands -- need to choose operator associated with prev child
						// we use the original input here because in this case, we need to look to the right of the ()s to deal with chemical states
						let likely_function_name = self.is_function_name(as_element(children[i_child-1]), Some(&children[i_child..]));
						let implied_operator = if likely_function_name== FunctionNameCertainty::True {
								OperatorPair{ ch: op_ch("\u{2061}"), op: *INVISIBLE_FUNCTION_APPLICATION, _phantom: PhantomData }
							} else {
								OperatorPair{ ch: op_ch("\u{2062}"), op: *IMPLIED_TIMES, _phantom: PhantomData }
							};
						// debug!("  adding implied {}", if ptr_eq(implied_operator.op,*IMPLIED_TIMES) {"times"} else {"function apply"});
	
						let implied_mo = create_mo(current_child.document(), as_str!(implied_operator.ch), ADDED_ATTR_VALUE);
						if likely_function_name == FunctionNameCertainty::Maybe {
							implied_mo.set_attribute_value("data-function-guess", "true");
						}
						self.reduce_stack(&mut parse_stack, implied_operator.op.priority);						let shift_result = self.shift_stack(&mut parse_stack, implied_mo, implied_operator.clone());
						// ignore shift_result.0 which is just 'implied_mo'
						assert_eq!(implied_mo, shift_result.0);
						assert!( ptr_eq(implied_operator.op, shift_result.1.op) );
						let mut top_of_stack = parse_stack.pop().unwrap();
						top_of_stack.add_child_to_mrow(implied_mo, implied_operator);
						parse_stack.push(top_of_stack);
					}
					// starting a new mrow
					parse_stack.push( StackInfo::new(current_child.document()) );
				} else {
					// One of infix, postfix, or right fence -- all should have a left operand
					// pop the stack if it is lower precedence (it forms an mrow)
					
					// hack to get linear mixed fractions to parse correctly
					if current_op.ch == "/" && top(&parse_stack).op_pair.ch == "\u{2064}" {
							current_op.op = &IMPLIED_PLUS_SLASH_HIGH_PRIORITY;
					}
					self.reduce_stack(&mut parse_stack, current_op.op.priority);
					// push new operator on stack (already handled n-ary case)
					let shift_result = self.shift_stack(&mut parse_stack, current_child, current_op);
					current_child = shift_result.0;
					current_op = shift_result.1;
				}
			}
			let mut top_of_stack = parse_stack.pop().unwrap();
			top_of_stack.add_child_to_mrow(current_child, current_op);
			parse_stack.push(top_of_stack);
		}
	
		// Reached the end -- force reduction of what's left on the stack
		self.reduce_stack(&mut parse_stack, LEFT_FENCEPOST.priority);
	
		// We essentially have 'terminator( mrow terminator)'
		//   in other words, we have an extra mrow with one child due to the initial start -- remove it
		let mut top_of_stack = parse_stack.pop().unwrap();
		if !parse_stack.is_empty() {
			bail!("Unbalanced fences:\n{}", mml_to_string(mrow));
		}
	
		let mut parsed_mrow = top_of_stack.mrow;
		assert_eq!( name(top_of_stack.mrow), "mrow");
		if parsed_mrow.children().len() == 1 && is_ok_to_merge_child {
			parsed_mrow = top_of_stack.remove_last_operand_from_mrow();
			// was synthesized, but is really the original top level mrow
			if parsed_mrow.attribute(MATHML_FROM_NAME_ATTR).is_some() {
				// in an intent tree, the child keeps the name of the element it came from (e.g., 'mi' if it is a leaf)
				saved_mrow_attrs.retain(|attr| as_qname!(attr.name()).local_part() != MATHML_FROM_NAME_ATTR);
			}
		}
	
		parsed_mrow.remove_attribute(CHANGED_ATTR);
		return Ok( add_attrs(parsed_mrow, &saved_mrow_attrs) );
	}	
}

// ---------------- useful utility functions --------------------
fn top<'s, 'a:'s, 'op:'a>(vec: &'s[StackInfo<'a, 'op>]) -> &'s StackInfo<'a, 'op> {
	return &vec[vec.len()-1];
}
// Replace the attrs of 'mathml' with 'attrs' and keep the global attrs of 'mathml' (i.e, lift 'attrs' to 'mathml' for replacing children)
pub fn add_attrs<'a>(mathml: Element<'a>, attrs: &[Attribute]) -> Element<'a> {
	static GLOBAL_ATTRS: phf::Set<&str> = phf_set! {
		"class", "dir", "displaystyle", "id", "mathbackground", "mathcolor", "mathsize",
		"mathvariant", "nonce", "scriptlevel", "style", "tabindex",
		"intent", "arg",
	};
	
	// debug!(   "Adding back {} attr(s) to {}", attrs.len(), name(mathml));
	// remove non-global attrs
	for attr in mathml.attributes() {
		let attr_name_raw = attr.name();
		let attr_name = as_qname!(attr_name_raw).local_part();
		if !( attr_name.starts_with("data-") || GLOBAL_ATTRS.contains(attr_name) ||
		      attr_name.starts_with("on") ) {			// allows too much - cheapo way to allow event handlers like "onchange"
			mathml.remove_attribute(as_qname!(attr_name_raw));
		}
	}

	// add in 'attrs'
	for attr in attrs {
		mathml.set_attribute_value(as_qname!(attr.name()), as_str!(attr.value()));
	}
	return mathml;
}

pub fn name(node: Element<'_>) -> NameStr<'_> {
	return node.local_name();
}

/// The child of a non-leaf element must be an element
// Note: can't use references as that results in 'returning use of local variable'
pub fn as_element(child: ChildOfElement) -> Element {
	return match child {
		ChildOfElement::Element(e) => e,
		_ => {
			panic!("as_element: internal error -- found non-element child (text? '{:?}')", child.text());
		},
	};
}

/// The child of a leaf element must be text (previously trimmed)
/// Note: trim() combines all the Text children into a single string
pub fn as_text(leaf_child: Element<'_>) -> NameStr<'_> {
	assert!(is_leaf(leaf_child));
	let children = leaf_child.children();
	if children.is_empty() {
		cfg_if::cfg_if! {
			if #[cfg(feature = "no-unsafe")] {
				return sxd_document_no_unsafe::InternedString::from_str("");
			} else {
				return "";
			}
		}
	}
	assert!(children.len() == 1);
	return match children[0] {
		ChildOfElement::Text(t) => t.text(),
		_ => panic!("as_text: internal error -- found non-text child of leaf element"),
	}
}

/// Returns the parent of the argument.
/// Warning: this assumes the parent exists
pub fn get_parent(mathml: Element) -> Element {
	return mathml.parent().unwrap().element().unwrap();
}

#[allow(dead_code)] // for debugging
pub fn element_summary(mathml: Element) -> String {
	return format!("{}<{}>", name(mathml),
	              if is_leaf(mathml) {show_invisible_op_char(as_str!(as_text(mathml))).to_string()}
				  else 
				  					 {mathml.children().len().to_string()});
}

fn create_mo<'a, 'd:'a>(doc: Document<'d>, ch: &'a str, attr_value: &str) -> Element<'d> {
	let implied_mo = create_mathml_element(&doc, "mo");
	implied_mo.set_attribute_value(CHANGED_ATTR, attr_value);
	let mo_text = doc.create_text(ch);
	implied_mo.append_child(mo_text);
	return implied_mo;
}

/// Children between a matching `()` or `[]` pair, when `node` is that `mrow`.
fn bracketed_function_interior<'a>(node: Element<'a>) -> Option<Vec<ChildOfElement<'a>>> {
	if name(node) != "mrow" {
		return None;
	}
	let children = node.children();
	if children.len() < 3 {
		return None;
	}
	let open = as_element(children[0]);
	let close = as_element(children[children.len() - 1]);
	if name(open) != "mo" ||
	   name(close) != "mo" {
		return None;
	}
	let open_text = as_text(open);
	let close_text = as_text(close);
	if (open_text == "(" &&
	    close_text == ")") ||
	   (open_text == "[" &&
	    close_text == "]") {
		return Some(children[1..children.len() - 1].to_vec());
	}
	return None;
}

fn is_close_paren_or_bracket(node: Element) -> bool {
	if name(node) != "mo" {
		return false;
	}
	let text = as_text(node);
	return text == ")" || text == "]";
}

/// True when some operator-dictionary form of this `mo` is infix.
/// An unknown `mo` is treated as infix, matching the parser's default.
fn mo_has_infix_form(mo: Element) -> bool {
	if name(mo) != "mo" {
		return false;
	}
	let text_ns = as_text(mo);
	let text = as_str!(text_ns);
	if text.is_empty() {
		return false;
	}
	let Some(op_info) = OPERATORS.get(text) else {
		return true;
	};
	let mut op_info = op_info;
	loop {
		if op_info.is_infix() {
			return true;
		}
		let Some(next) = op_info.next.as_ref() else {
			return false;
		};
		op_info = next;
	}
}

/// Follow the base (first child) of each nested script to the innermost base node.
///
/// For example, in `(xᵢ)²`, the base of the superscript is `xᵢ`, and the base
/// of that subscript is `x`. This function returns the original `<mi>x</mi>` node.
///
/// For an embellished operator such as `+₄`, it returns the core operator
/// `<mo>+</mo>`. A node with no script wrapping it is returned directly.
///
/// In the intent tree, a node made from a script might not have a base: ∇² by itself is `<laplacian data-from-mathml='msup'/>`,
/// and `intent="name"` on a script makes a leaf. Such a node is returned directly.
pub fn get_possible_embellished_node(node: Element) -> Element {
	let mut node = node;
	while IsNode::is_modified(node) &&
		  let Some(base) = node.children().first().and_then(|child| child.element()) {
		node = base;
	}
	return node;
}


/// Elementary math (`mstack` and `mlongdiv`): the rows are turned into a grid with one cell per column, laid out the way they
/// are drawn (see [`CanonicalizeContext::build_mstack_grid`] and [`CanonicalizeContext::grid_layout`]). `msgroup` is
/// flattened away, so every child of the container is a row (`msrow`, `mscarries`, or `msline`), except for the divisor of a
/// long division and its result when that is beside the stack.
///
/// The main attributes that are added for speech and navigation are:
/// - on the container: `data-decimalpoint`; `data-operator` (the operator of the problem, e.g., "+"); `data-longdiv-layout`
///   (see [`LongDivLayout`]); `data-not-place-value` when the columns aren't place values; and `stackalign="right"` (the
///   original value is kept in `data-stackalign`).
/// - on each row: `data-decimalpoint`; `data-position` (its shift, including the shifts of `msgroup`); and for a row with
///   digits, `data-row-digits` (its digits, as they are read).
/// - on each cell: `data-col` (which column it is in) and, if the columns are place values, `data-col-name` (what the column
///   is called, e.g., "1" for the tens column or "operator"); `data-number` (on the last digit of each number: its digits);
///   `data-separator` (a block separator such as a comma); `data-blank` (a blank cell); and in an `mstack`,
///   `data-not-in-arrangement` (a cell after the arrangement, such as "= 15" after the answer).
/// - on a row that has nothing in it: `data-blank`.
impl CanonicalizeContext {
	/// Most columns in the grid of an `mstack` or `mlongdiv`. Every row is padded to the width of the grid, so without a limit,
	/// a short expression (e.g., an `msrow` with position="1000000") can use all of the memory, which ends the program.
	const MAX_ELEM_MATH_COLUMNS: usize = 100;

	/// Most rows in the grid of an `mstack` or `mlongdiv`, including lines and carries.
	const MAX_ELEM_MATH_ROWS: usize = 100;

	/// Most cells in all of the grids of an expression, including the cells that pad the rows.
	/// Without it, an expression that has many `mstack`s could still use all of the memory.
	const MAX_ELEM_MATH_CELLS: usize = 10_000;

	/// An error is returned if a grid has more than `MAX_ELEM_MATH_COLUMNS` columns or `MAX_ELEM_MATH_ROWS` rows,
	/// or if all of the grids together have more than `MAX_ELEM_MATH_CELLS` cells.
	fn normalize_elem_math(mathml: Element) -> Result<Element> {
		let mut n_cells = 0;
		Self::normalize_elem_math_recursive(mathml, &mut n_cells)?;
		return Ok(mathml);
	}

	/// `n_cells` is the number of cells in the grids that have been built so far.
	fn normalize_elem_math_recursive(mathml: Element, n_cells: &mut usize) -> Result<()> {
		for child in mathml.children() {
			if let ChildOfElement::Element(child) = child {
				Self::normalize_elem_math_recursive(child, n_cells)?;
			}
		}
		let element_name = name(mathml);
		if element_name == "mstack" || element_name == "mlongdiv" {
			let decimal_pt = Self::elem_math_decimal_point(mathml);
			Self::normalize_elem_math_container(mathml, &decimal_pt)?;
			// the size of each grid is limited, so it is safe to check this after the grid is built
			*n_cells += mathml_element_children(mathml).into_iter()
				.map(|row| mathml_element_children(row).len()).sum::<usize>();
			if *n_cells > Self::MAX_ELEM_MATH_CELLS {
				bail!("Elementary math has more than {} cells", Self::MAX_ELEM_MATH_CELLS);
			}
		}
		return Ok( () );
	}

	/// The decimal point of an `mstack` or `mlongdiv`: MathML 4's `decimalcharacter` or MathML 3's `decimalpoint`, on the
	/// container or inherited from an ancestor (e.g., `math`, or an `mstyle` whose attributes were moved to its child when it
	/// was removed). The nearest one wins, and on the same element, `decimalcharacter` wins. The default is ".".
	fn elem_math_decimal_point(container: Element) -> String {
		let mut element = Some(container);
		while let Some(el) = element {
			for attr in ["decimalcharacter", "decimalpoint"] {
				if let Some(value) = el.attribute_value(attr).map(|value| value.trim().to_string()) && !value.is_empty() {
					return value;
				}
			}
			if name(el) == "math" {
				break;
			}
			element = el.parent().and_then(|parent| parent.element());
		}
		return ".".to_string();
	}

	/// Annotate an `mstack` or `mlongdiv` and turn its rows into a grid (see the comment on this `impl`).
	fn normalize_elem_math_container(container: Element, decimal_pt: &str) -> Result<()> {
		// Set container's decimal point metadata for future speech/braille logic
		container.set_attribute_value("data-decimalpoint", decimal_pt);

		// If the container has a operator ("+", "-", "*"), store its kind in an attribute for easy access
		if let Some(op) = Self::detect_stack_operator(container) {
			container.set_attribute_value("data-operator", &op.to_string());
		}

		// `mstack` grids every child. `mlongdiv` grids the dividend and the rows under it, and its result when that is drawn
		// on top of the stack; the divisor stays as written.
		if name(container) == "mstack" {
			return Self::build_mstack_grid(container, decimal_pt);
		}
		return Self::build_mlongdiv_grid(container, decimal_pt);
	}

	/// Determines the row's absolute position for mstack processing from its attributes or the given start position.
	fn elem_math_row_position(row: Element, start_position: i32) -> i32 {
		if let Some(pos) = row.attribute_value("data-position") && let Ok(p) = pos.parse::<i32>() {
			return p;
		}
		if let Some(pos) = row.attribute_value("position") && let Ok(p) = pos.parse::<i32>() {
			return start_position.saturating_add(p);
		}
		return start_position
	}

	fn set_data_position(row: Element, position: i32) {
		row.set_attribute_value("data-position", &position.to_string());
	}

	/// True if `number` (the text of an `mn` in a row of elementary math) is part of a bigger number, so that its block
	/// separators are where that number's are. For example, in a multiplication, "24,68" is 24,680 without its 0, so it is
	/// read "24 68". The number has a comma that isn't the decimal mark, and either its row is shifted (`row_position` isn't
	/// 0), or the row is after a line in an `mstack` and the blocks are too short for thousands (e.g., "24,68" or "370,2").
	fn is_block_separated_partial(number: &str, decimal_pt: &str, row_position: i32, is_after_line: bool) -> bool {
		if !number.contains(',') || decimal_pt.starts_with(',') {
			return false;
		}
		if row_position != 0 {
			return true;
		}
		if !is_after_line {
			return false;
		}
		let blocks: Vec<&str> = number.split(',').map(|block| block.trim()).collect();
		return blocks.len() == 2 && ((blocks[0].len() <= 2 && blocks[1].len() <= 2) || blocks[1].len() <= 1);
	}



	/// A repeating decimal is an `mstack` with two rows: a number and what marks its repeating digits, which is a line over or
	/// under the number (`msline`) or a row of dots over its first and last repeating digits (an `msrow` that starts and ends
	/// with a dot, or just a dot). Returns the index in `children` of the number and how many repeating digits are marked.
	/// (Whether it really is a repeating decimal is known once the number is split into digits: see [`Self::build_mstack_grid`].)
	fn repeating_decimal(children: &[ChildOfElement]) -> Option<(usize, usize)> {
		let rows: Vec<(usize, Element)> = children.iter().enumerate()
			.filter_map(|(i, child)| child.element().map(|el| (i, el)))
			.collect();
		let &[(i0, r0), (i1, r1)] = rows.as_slice() else {
			return None;
		};
		let (number_index, number, marks) = if name(r1) == "msline" { (i0, r0, r1) } else { (i1, r1, r0) };
		if !is_number(number) {
			return None;
		}
		let is_dot = |el: Element| name(el) == "mo" && as_text(el) == ".";
		let n_repeating = match as_str!(name(marks)) {
			"msline" => Self::msline_length(marks),
			"mo" if is_dot(marks) => 1,
			"msrow" => {
				let dots = mathml_element_children(marks);
				if dots.first().is_some_and(|&dot| is_dot(dot)) && dots.last().is_some_and(|&dot| is_dot(dot)) { dots.len() } else { 0 }
			},
			_ => 0,
		};
		return if n_repeating == 0 { None } else { Some((number_index, n_repeating)) };

		/// An `mn`, or an `msrow` with one `mn` in it
		fn is_number(row: Element) -> bool {
			return name(row) == "mn" ||
				(name(row) == "msrow" && mathml_element_children(row).iter().filter(|&&el| name(el) == "mn").count() == 1);
		}
	}

	/// Marks the kind of the last carry of an <mscarries> ("data-elem-carry-terminator": "mscarry" or "none"), if it is one of those.
	/// (Its carries get their columns when the grid is padded, like the cells of the other rows.)
	fn mark_carry_terminator(mscarries: Element) {
		let children = mathml_element_children(mscarries);
		if let Some(last) = children.last() {
			if name(*last) == "mscarry" {
				mscarries.set_attribute_value("data-elem-carry-terminator", "mscarry");
			} else if name(*last) == "none" {
				mscarries.set_attribute_value("data-elem-carry-terminator", "none");
			}
		}
	}

	/// Build a uniform-width column grid for `<mstack>`, and for the dividend and later rows of `<mlongdiv>`.
	///
	/// The grid is laid out the way the rows are drawn (see [`Self::grid_layout`]), so that speech and navigation describe
	/// what is seen, and the canonicalized MathML is drawn the same as the original.
	///
	/// After this call:
	/// - Every direct child of `<mstack>` is `<msrow>`, `<mscarries>`, or `<msline>`.
	/// - Each direct `<mn>` child of an `<msrow>` is digit-split: every digit char becomes its own `<mn>` cell.
	///   (`<mstyle>` is unwrapped earlier, so an `<mn>` inside it is split too.
	///   A single-child `<mrow>` without `intent` is already replaced by its child.)
	///   Anything else — `<mo>`, `<mscarry>`, `<menclose>`, `<mtext>`, `<mi>`, `<mrow>`, `<mpadded>`,
	///   `<mfrac>`, scripts, `<msqrt>` — is one column and keeps its content. The same is true of every
	///   child of `<mscarries>`: a carry such as `<mn>12</mn>` is one column, not the digits 1 and 2.
	///   The decimal mark and the block separators that are drawn (e.g., the comma in "2,327") are cells of their own;
	///   a space used as a block separator is a `<none/>` cell (see [`Self::grid_split_digit_chars`]).
	/// - Padding `<none/>` cells are inserted so every row with digits and every `<mscarries>` spans the same column range.
	/// - Every cell of those rows has `@data-col` (its column; columns increase to the left). When the columns are place values
	///   (always for `stackalign="decimalpoint"`, the default), each cell also has `@data-col-name`: "0" = ones column,
	///   "-1" = decimal point, "-2" = tenths, …, "operator", or "separator" (see [`DATA_COL_NAME_ATTR`]).
	///   Otherwise the container has `data-not-place-value="true"` and the columns are only numbered.
	/// - The container is right-aligned and the padded rows don't have a `position` (see `set_export_alignment` in [`Self::collect_and_pad_grid_rows`]).
	///
	/// Id assignment for newly-created elements (`data-id-added="true"` is set in each case):
	/// - A synthetic `<msrow>` wrapping `<mn>…</mn>` inherits the mn's id.
	/// - Digit cells split from `<mn id="X">…</mn>` get ids `X-1`, `X-2`, … (the decimal mark is numbered like a digit), and
	///   separator cells get ids `X-sep1`, `X-sep2`, …
	/// - Padding `<none/>` cells get ids `{rowId}-none-{c}` where `c` is the col (negatives use `_2` for -2 etc).
	///
	/// A repeating decimal (see [`Self::repeating_decimal`]) has `data-repeating-digits` on the `mstack` (how many digits
	/// repeat) if its number is only digits and the marks cover some of them (but not all).
	fn build_mstack_grid(container: Element, decimal_pt: &str) -> Result<()> {
		let raw_children = container.children().to_vec();
		let repeating = Self::repeating_decimal(&raw_children);
		let grid_rows = Self::collect_and_pad_grid_rows(container, &raw_children, decimal_pt, repeating.map(|(row, _)| row))?;
		Self::replace_with_grid(container, &[], &grid_rows);
		if let Some((_, n_repeating)) = repeating &&
		   let Some(number) = grid_rows.iter().find(|row| row.attribute_value("data-repeating-decimal").is_some()) {
			let cells = mathml_element_children(*number);
			if cells.iter().all(|&cell| name(cell) == "mn") && n_repeating < cells.len() {
				container.set_attribute_value("data-repeating-digits", &n_repeating.to_string());
			}
		}
		return Ok( () );
	}

	/// Grid the dividend and the rows under it. When the result is drawn on top of the stack (e.g., the US style), it is a row
	/// of the grid too. The divisor and a result that is beside the stack (the first two children) stay as written.
	fn build_mlongdiv_grid(container: Element, decimal_pt: &str) -> Result<()> {
		let raw_children = container.children().to_vec();
		let leading_count = 2.min(raw_children.len());
		let layout = LongDivLayout::of(container);
		container.set_attribute_value(DATA_LONGDIV_LAYOUT_ATTR, layout.as_str());
		for (i, child) in raw_children.iter().take(2).enumerate() {
			if let Some(part) = child.element() && let Some(separator) = layout.separator_before(i) {
				part.set_attribute_value(DATA_LONGDIV_SEPARATOR_ATTR, separator);
			}
		}
		// When the result is drawn on top of the stack, it is a row of the grid (like the dividend, an `mn` becomes a digit-split
		// `msrow` that keeps its id), so its digits and separators are in the columns of the grid.
		// Otherwise, it is beside the stack and, like the divisor, it isn't split into cells.
		let is_result_in_stack = leading_count == 2 && matches!(layout, LongDivLayout::ResultOnTop{..}) &&
			raw_children[1].element().is_some_and(|result| matches!(as_str!(name(result)), "mn" | "msrow"));
		let leading_count = if is_result_in_stack {1} else {leading_count};
		let grid_rows = Self::collect_and_pad_grid_rows(container, &raw_children[leading_count..], decimal_pt, None)?;
		// the divisor and a result beside the stack aren't split into cells, but they are read the same way as the other rows
		for leading in &raw_children[..leading_count] {
			if let Some(row) = leading.element() && name(row) == "msrow" {
				Self::annotate_elem_math_numbers(row);
			}
		}
		Self::replace_with_grid(container, &raw_children[..leading_count], &grid_rows);
		return Ok( () );
	}

	/// Flatten, digit-split, and pad `children` into one column grid.
	/// `repeat_digit_row` is an index into `children` whose digits are a repeating decimal, when there is one.
	fn collect_and_pad_grid_rows<'a>(
		container: Element<'a>,
		children: &[ChildOfElement<'a>],
		decimal_pt: &str,
		repeat_digit_row: Option<usize>,
	) -> Result<Vec<Element<'a>>> {
		let mut grid_rows: Vec<Element> = Vec::new();
		for (i, child) in children.iter().enumerate() {
			if let ChildOfElement::Element(row) = child {
				let split_repeating = repeat_digit_row == Some(i);
				Self::grid_collect_rows(*row, 0, decimal_pt, split_repeating, &mut grid_rows);
			}
		}
		if grid_rows.len() > Self::MAX_ELEM_MATH_ROWS {
			bail!("Elementary math has more than {} rows", Self::MAX_ELEM_MATH_ROWS);
		}
		// This is checked before the layout so that huge values aren't used there
		if grid_rows.iter().any(|&row| Self::is_too_wide_for_grid(row)) {
			bail!("Elementary math has more than {} columns", Self::MAX_ELEM_MATH_COLUMNS);
		}
		// whether a row of an mstack is after a line, for working out how its numbers are read (see is_block_separated_partial)
		let is_mstack = name(container) == "mstack";
		let mut is_after_line = false;
		for &row in &grid_rows {
			match as_str!(name(row)) {
				"msrow" => {
					Self::grid_split_msrow_digits(row, decimal_pt, is_after_line);
					Self::annotate_elem_math_numbers(row);
				},
				"mscarries" => {
					row.set_attribute_value("data-decimalpoint", decimal_pt);
					Self::mark_carry_terminator(row);
				},
				"msline" => is_after_line = is_mstack,
				_ => {}
			}
		}
		mark_blanks(&grid_rows);
		let dec_ch = decimal_pt.chars().next().unwrap_or('.');
		let layout = Self::grid_layout(&grid_rows, StackAlign::of(container), dec_ch);
		let Some((left_col, right_col)) = layout.extent else {
			return Ok(grid_rows);		// no row is padded (e.g., there are only lines)
		};
		if left_col.abs_diff(right_col) as usize >= Self::MAX_ELEM_MATH_COLUMNS {
			bail!("Elementary math has more than {} columns", Self::MAX_ELEM_MATH_COLUMNS);
		}
		for (&row, cols) in grid_rows.iter().zip(&layout.row_cols) {
			if Self::is_padded_grid_row(row) {
				assign_columns_and_pad(row, cols, left_col, right_col);
			}
		}
		if is_mstack {
			mark_not_in_arrangement(&grid_rows, &layout.row_cols);
		}
		// A word in the arrangement (e.g., the units in "3 lb. 12 oz.") takes a column of its own, so the columns aren't place
		// values; they are called by their numbers (a word after the arrangement, such as in "= 15 apples", doesn't matter).
		let has_words = grid_rows.iter()
			.flat_map(|&row| mathml_element_children(row))
			.any(|cell| name(cell) == "mtext" && cell.attribute_value(DATA_BLANK_ATTR).is_none() &&
						cell.attribute_value(DATA_NOT_IN_ARRANGEMENT_ATTR).is_none());
		if layout.is_place_value && !has_words {
			name_columns(&grid_rows);
		}
		mark_crossouts(&grid_rows);
		set_export_alignment(container, &grid_rows, &layout);
		return Ok(grid_rows);

		/// Mark what is blank in the rows of the grid (`data-blank`; see [`DATA_BLANK_ATTR`]): a cell whose text is only spaces
		/// (e.g., `<none/>` or an `mtext` with a no-break space), but not a block separator (e.g., the space in "2 327"),
		/// and a row that has nothing in it (only blank cells, and for an `msrow`, operators).
		/// (The blank cells that pad the rows are marked when they are added.)
		fn mark_blanks(grid_rows: &[Element]) {
			for &row in grid_rows {
				let is_msrow = match as_str!(name(row)) {
					"msrow" => true,
					"mscarries" => false,
					_ => continue,
				};
				let mut is_row_blank = true;
				for cell in mathml_element_children(row) {
					if cell.attribute_value(DATA_SEPARATOR_ATTR).is_none() && is_only_spaces(cell) {
						cell.set_attribute_value(DATA_BLANK_ATTR, "empty");
					} else if !(is_msrow && name(cell) == "mo") {
						is_row_blank = false;
					}
				}
				if is_row_blank {
					row.set_attribute_value(DATA_BLANK_ATTR, "empty");
				}
			}
			return;

			fn is_only_spaces(element: Element) -> bool {
				return element.children().iter().all(|child| match child {
					ChildOfElement::Element(child) => is_only_spaces(*child),
					ChildOfElement::Text(text) => text.text().chars().all(|ch| matches!(ch, ' ' | '\u{00A0}' | '\u{202F}')),
					_ => true,
				});
			}
		}

		/// Rebuild a row's cells so it occupies every column from `left_col` to `right_col`, padding with `<none/>`.
		/// `cols` has the column of each of the row's cells.
		fn assign_columns_and_pad(row: Element, cols: &[i32], left_col: i32, right_col: i32) {
			let row_id = row.attribute_value("id").map(|s| s.to_string());
			let doc = row.document();
			let original_children = mathml_element_children(row);
			let mut col_to_cell: std::collections::HashMap<i32, Element> =
				cols.iter().copied().zip(original_children.iter().copied()).collect();
			let mut new_cells: Vec<Element> = Vec::new();
			for col in (right_col..=left_col).rev() {
				let cell = col_to_cell.remove(&col).unwrap_or_else(|| {
					let none = create_mathml_element(&doc, "none");
					none.set_attribute_value(CHANGED_ATTR, ADDED_ATTR_VALUE);
					none.set_attribute_value(DATA_BLANK_ATTR, "padding");
					if let Some(ref id) = row_id {
						let col_str = if col < 0 { format!("_{}", -col) } else { col.to_string() };
						none.set_attribute_value("id", &format!("{}-none-{}", id, col_str));
						none.set_attribute_value("data-id-added", "true");
					}
					return none;
				});
				cell.set_attribute_value(DATA_COL_ATTR, &col.to_string());
				new_cells.push(cell);
			}
			for child in &original_children {
				row.remove_child(*child);
			}
			for cell in &new_cells {
				row.append_child(*cell);
			}
			return;
		}

		/// Name the columns of a grid whose columns are place values (`data-col-name` on each cell; see [`DATA_COL_NAME_ATTR`]):
		/// - a column with a fraction but no digit is "fraction" (e.g., the fractions of mixed numbers line up in a column of
		///   their own: see [`CanonicalizeContext::grid_decimal_anchor`]).
		/// - a column with an operator but no digit (or decimal point) is "operator": it isn't a place-value column. An operator
		///   next to a shorter number is in a digit column.
		/// - a column with block separators (e.g., the comma in "2,327") but no digit is "separator". An operator can be in a
		///   separator column (it is next to a number that is shorter than the one above it).
		/// - the other columns are named by their place values, which don't count the separator columns. The ones column is 0
		///   and the decimal point is -1, so the separators are left of 0 or right of -1.
		fn name_columns(grid_rows: &[Element]) {
			let cells: Vec<(Element, i32)> = grid_rows.iter()
				.filter(|&&row| CanonicalizeContext::is_padded_grid_row(row))
				.flat_map(|&row| row.children().into_iter().filter_map(|child| child.element()))
				.filter_map(|cell| {
					let col = cell.attribute_value(DATA_COL_ATTR).and_then(|col| as_str!(col).parse::<i32>().ok())?;
					return Some((cell, col));
				})
				.collect();
			let cols_with = |is_kind: &dyn Fn(Element) -> bool| -> std::collections::HashSet<i32> {
				return cells.iter().filter(|&&(cell, _)| is_kind(cell)).map(|&(_, col)| col).collect();
			};
			let is_separator = |cell: Element| cell.attribute_value(DATA_SEPARATOR_ATTR).is_some();
			let mn_cols = cols_with(&|cell| name(cell) == "mn");		// digits, decimal points, and comma (etc.) separators
			let digit_cols = cols_with(&|cell| name(cell) == "mn" && !is_separator(cell));
			let fraction_cols: std::collections::HashSet<i32> = cols_with(&|cell| name(cell) == "mfrac").difference(&mn_cols).copied().collect();
			let operator_cols: std::collections::HashSet<i32> = cols_with(&|cell| name(cell) == "mo").difference(&mn_cols).copied().collect();
			let separator_cols: std::collections::HashSet<i32> = cols_with(&is_separator).difference(&digit_cols).copied().collect();
			let place = |col: i32| -> i32 {
				return if col >= 0 {
					col - separator_cols.iter().filter(|&&sep| sep >= 0 && sep < col).count() as i32
				} else {
					col + separator_cols.iter().filter(|&&sep| sep < 0 && sep > col).count() as i32
				};
			};
			for &(cell, col) in &cells {
				let col_name = if fraction_cols.contains(&col) {
					"fraction".to_string()
				} else if operator_cols.contains(&col) {
					"operator".to_string()
				} else if separator_cols.contains(&col) {
					"separator".to_string()
				} else {
					place(col).to_string()
				};
				cell.set_attribute_value(DATA_COL_NAME_ATTR, &col_name);
			}
			return;
		}

		/// Mark the digits that are crossed out, and the carries that cross them out (`data-crossout`), as the W3C polyfill draws
		/// them: a carry crosses out the cell below it (in the next row) if it has a `crossout` other than "none". An `mscarry`
		/// can have its own `crossout`; otherwise (including a carry that isn't in an `mscarry`, such as `<none/>`), the carry has
		/// the `crossout` of its `mscarries`. The blanks that pad the row of carries don't cross anything out.
		fn mark_crossouts(grid_rows: &[Element]) {
			for (carries, row) in grid_rows.iter().zip(grid_rows.iter().skip(1)) {
				if name(*carries) != "mscarries" || name(*row) != "msrow" {
					continue;
				}
				let row_crossout = carries.attribute_value("crossout").map(|crossout| crossout.trim().to_string()).unwrap_or_default();
				for carry in mathml_element_children(*carries) {
					if carry.attribute_value(CHANGED_ATTR).is_some_and(|changed| changed == ADDED_ATTR_VALUE) {
						continue;		// padding
					}
					let crossout = match carry.attribute_value("crossout") {
						Some(crossout) if name(carry) == "mscarry" => crossout.trim().to_string(),
						_ => row_crossout.clone(),
					};
					if crossout.is_empty() || crossout == "none" {
						continue;
					}
					let Some(col) = carry.attribute_value(DATA_COL_ATTR).map(|col| col.to_string()) else {
						continue;
					};
					if let Some(digit) = mathml_element_children(*row).into_iter()
							.find(|cell| cell.attribute_value(DATA_COL_ATTR).is_some_and(|cell_col| cell_col == col)) {
						carry.set_attribute_value(DATA_CROSSOUT_ATTR, &crossout);
						digit.set_attribute_value(DATA_CROSSOUT_ATTR, &crossout);
					}
				}
			}
			return;
		}

		/// Mark the cells of the rows of an `mstack` that aren't part of the arrangement (`data-not-in-arrangement`), such as
		/// "= 15" after the answer "14 3/3" (Nemeth Code Example 25-18). Only a row below a line can have them:
		/// - if the nearest line above the row has a length, the cells right of the line's right end;
		/// - otherwise (the line spans the whole stack), the first comparison in the row (e.g., "=") and the cells after it.
		///
		/// `row_cols` has the columns of each row's cells, and for a line with a length, the columns it spans.
		fn mark_not_in_arrangement(grid_rows: &[Element], row_cols: &[Vec<i32>]) {
			// the nearest line above: None if there isn't one; Some(None) if it spans the stack; Some(Some(col)) if it ends at col
			let mut line_end: Option<Option<i32>> = None;
			for (&row, cols) in grid_rows.iter().zip(row_cols) {
				match as_str!(name(row)) {
					"msline" => line_end = Some(cols.iter().copied().min()),	// the columns decrease to the right
					"msrow" => {
						let Some(line_end) = line_end else {
							continue;
						};
						let mut is_outside = false;
						for cell in mathml_element_children(row) {
							if !is_outside {
								is_outside = match line_end {
									Some(end) => cell.attribute_value(DATA_COL_ATTR)
										.and_then(|col| col.trim().parse::<i32>().ok())
										.is_some_and(|col| col < end),
									None => name(cell) == "mo" && is_relational_op(cell),
								};
							}
							if is_outside {
								cell.set_attribute_value(DATA_NOT_IN_ARRANGEMENT_ATTR, "true");
							}
						}
					},
					_ => {},
				}
			}
			return;
		}

		/// Make the canonicalized MathML draw the grid the way it is laid out.
		/// The padded rows all have the same width, so the container is right-aligned and those rows lose `position`
		/// (the grid already has the shifts; `data-position` keeps the value for the speech rules).
		/// Everything else that is lined up with the grid gets the `position` that puts it in the same place, measured from the
		/// right edge of the grid (a positive value moves left):
		/// - a line with a length (a line without a length spans the stack, so it is left alone);
		/// - a row without digits (`data-grid-skip`), which isn't padded.
		///
		/// The original `stackalign` is kept in `data-stackalign`, for the speech rules.
		fn set_export_alignment(container: Element, grid_rows: &[Element], layout: &GridLayout) {
			let Some((_, right_col)) = layout.extent else {
				return;
			};
			let original_align = container.attribute_value("stackalign").map(|align| align.trim().to_string());
			if let Some(align) = original_align && align != "right" {
				container.set_attribute_value("data-stackalign", &align);
			}
			container.set_attribute_value("stackalign", "right");
			if !layout.is_place_value {
				container.set_attribute_value("data-not-place-value", "true");
			}
			for (&row, cols) in grid_rows.iter().zip(&layout.row_cols) {
				if CanonicalizeContext::is_padded_grid_row(row) {
					row.remove_attribute("position");
				} else if let Some(&rightmost) = cols.iter().min() {		// a line without a length doesn't have columns
					set_position(row, rightmost - right_col);
				}
			}
			return;
		}

		fn set_position(row: Element, position: i32) {
			if position == 0 {
				row.remove_attribute("position");
			} else {
				row.set_attribute_value("position", &position.to_string());
			}
			return;
		}
	}

	/// True if `row` is shifted by more columns than are allowed, or is a line that is longer than that.
	fn is_too_wide_for_grid(row: Element) -> bool {
		return Self::elem_math_row_position(row, 0).unsigned_abs() as usize > Self::MAX_ELEM_MATH_COLUMNS ||
			(name(row) == "msline" && Self::msline_length(row) > Self::MAX_ELEM_MATH_COLUMNS);
	}

	/// The number of columns the `msline` spans, or 0 if it doesn't have a (legal) length.
	fn msline_length(msline: Element) -> usize {
		return msline.attribute_value("length").and_then(|length| length.trim().parse::<usize>().ok()).unwrap_or(0);
	}

	/// Record the numbers in a row of elementary math, for the speech rules:
	/// - `data-row-digits` on the row: all of its digits as one string (e.g., "1.23"; block separators such as commas aren't
	///   included). If a number in the row was written with
	///   block separators, it is already set to the text for speaking them (e.g., "24 68"; see [`Self::grid_split_msrow_digits`]).
	/// - `data-number` on the last digit of each number (digits that aren't separated by another cell): the digits of that
	///   number, or the row's digits if the number is all of the row's digits.
	fn annotate_elem_math_numbers(row: Element) {
		let cells = mathml_element_children(row);
		// the cells of a number: its digits, its decimal point, and its block separators (a space is a `none`)
		let is_number_cell = |cell: Element| name(cell) == "mn" || cell.attribute_value(DATA_SEPARATOR_ATTR).is_some();
		let n_digits = cells.iter().filter(|&&cell| is_number_cell(cell)).count();
		if n_digits == 0 {
			return;
		}
		let row_digits = match row.attribute_value(DATA_ROW_DIGITS_ATTR) {
			Some(text) => as_str!(text).to_string(),
			None => cells.iter().filter(|&&cell| name(cell) == "mn" && cell.attribute_value(DATA_SEPARATOR_ATTR).is_none())
						.map(|&cell| as_text(cell).trim().to_string()).collect(),
		};
		row.set_attribute_value(DATA_ROW_DIGITS_ATTR, &row_digits);
		let mut number: Vec<Element> = Vec::new();
		for (i, &cell) in cells.iter().enumerate() {
			if !is_number_cell(cell) {
				number.clear();
				continue;
			}
			number.push(cell);
			let is_last_digit = cells.get(i + 1).is_none_or(|&next| !is_number_cell(next));
			if is_last_digit {
				let digits = if number.len() == n_digits {
					row_digits.clone()
				} else {
					number.iter().filter(|&&digit| digit.attribute_value(DATA_SEPARATOR_ATTR).is_none())
						.map(|&digit| as_text(digit).trim().to_string()).collect()
				};
				cell.set_attribute_value(DATA_NUMBER_ATTR, &digits);
				number.clear();
			}
		}
		return;
	}

	/// The rows of the grid that are padded so they span every column: rows with digits, and carries.
	/// Lines and rows without digits (`data-grid-skip`) aren't padded.
	fn is_padded_grid_row(row: Element) -> bool {
		return match as_str!(name(row)) {
			"mscarries" => true,
			"msrow" => row.attribute_value("data-grid-skip").is_none(),
			_ => false,
		};
	}

	fn replace_with_grid(container: Element, leading: &[ChildOfElement], grid_rows: &[Element]) {
		let mut new_children: Vec<ChildOfElement> = leading.to_vec();
		new_children.extend(grid_rows.iter().copied().map(ChildOfElement::Element));
		container.replace_children(new_children);
		return;
	}

	/// Flatten `<msgroup>` shifts and wrap bare row-like children in `<msrow>`,
	/// appending each resulting row in order to `out`.
	fn grid_collect_rows<'a>(
		row: Element<'a>,
		start_position: i32,
		decimal_pt: &str,
		split_repeating: bool,
		out: &mut Vec<Element<'a>>,
	) {
		if name(row) == "msgroup" {
			let shift = row.attribute_value("shift").and_then(|s| s.parse::<i32>().ok()).unwrap_or(0);
			let group_position = Self::elem_math_row_position(row, start_position);
			let children = mathml_element_children(row);
			for (i, child) in children.into_iter().enumerate() {
				row.remove_child(child);
				let child_pos = group_position.saturating_add((i as i32).saturating_mul(shift));
				let split_rep = if i == 0 { split_repeating } else { false };
				Self::grid_collect_rows(child, child_pos, decimal_pt, split_rep, out);
			}
			return;
		}

		let row_position = Self::elem_math_row_position(row, start_position);
		Self::set_data_position(row, row_position);

		let target = match as_str!(name(row)) {
			"msrow" | "msline" | "mscarries" => row,
			_ => Self::grid_wrap_bare_in_msrow(row, row_position, decimal_pt),
		};

		if split_repeating && name(target) == "msrow" {
			target.set_attribute_value("data-repeating-decimal", "true");
		}

		out.push(target);
	}

	/// Wrap a bare (non-row) child in a synthetic `<msrow>`. The new row inherits the bare child's id
	/// (so digit-split cells later derive ids `X-1`, `X-2`, … from the original `X`).
	fn grid_wrap_bare_in_msrow<'a>(child: Element<'a>, position: i32, decimal_pt: &str) -> Element<'a> {
		let doc = child.document();
		let msrow = create_mathml_element(&doc, "msrow");
		msrow.set_attribute_value(CHANGED_ATTR, ADDED_ATTR_VALUE);
		msrow.set_attribute_value("data-decimalpoint", decimal_pt);
		Self::set_data_position(msrow, position);

		if let Some(id) = child.attribute_value("id") {
			msrow.set_attribute_value("id", as_str!(id));
			msrow.set_attribute_value("data-id-added", "true");
			child.remove_attribute("id");
		}

		if let Some(parent) = child.parent() && let Some(parent_el) = parent.element() {
			parent_el.remove_child(child);
		}
		msrow.append_child(child);
		return msrow;
	}

	/// Replace every `<mn>` child of an `<msrow>` with a sequence of single-character `<mn>` cells (see
	/// [`Self::grid_split_digit_chars`]): the digits, the decimal mark, and the block separators that are drawn (e.g., the
	/// comma in "2,327", which gets `data-separator`). The digits and the decimal mark get ids `{base}-1`, `{base}-2`, …,
	/// and the separators get `{base}-sep1`, `{base}-sep2`, …, where `base` is the source `<mn>`'s id, falling back to the
	/// row's id. A single-character `<mn>` that has an id keeps it.
	/// `is_after_line` is true if the row is after a line in an `mstack` (see [`Self::is_block_separated_partial`]).
	fn grid_split_msrow_digits(msrow: Element, decimal_pt: &str, is_after_line: bool) {
		msrow.set_attribute_value("data-decimalpoint", decimal_pt);

		// "No-digit" rows — e.g. the dots row of a repeating-decimal `<mo>.</mo><none/>…<mo>.</mo>` —
		// carry positional information for other speech rules and must NOT be padded by the grid
		// (the rules count the row's children to derive `NonRepeatEnd`).
		// A row with a fraction (e.g., "+ 3/4" in a sum of fractions) is in the grid so that its fraction lines up.
		let has_any_mn = msrow.children().iter().any(|c| {
			matches!(c, ChildOfElement::Element(el) if name(*el) == "mn" || name(*el) == "mfrac")
		});
		if !has_any_mn {
			msrow.set_attribute_value("data-grid-skip", "true");
			return;
		}

		let split_repeating = msrow.attribute_value("data-repeating-decimal").is_some();
		let row_id = msrow.attribute_value("id").map(|s| s.to_string());
		let doc = msrow.document();
		let block_separators = crate::prefs::PreferenceManager::get().borrow().pref_to_string("BlockSeparators");

		let original_children = mathml_element_children(msrow);

		// Determine row-level speech form for source <mn>s: block-separated parts get spaces
		// (e.g. "24,68" → "24 68"), plain numbers concatenate (e.g. "1,234" → "1234").
		let row_position = Self::elem_math_row_position(msrow, 0);
		let mut block_parts_speech: Vec<String> = Vec::new();
		let mut block_parts_speech_used = false;

		for child in &original_children {
			if name(*child) != "mn" { continue; }
			let trimmed = as_text(*child).trim().to_string();
			if Self::is_block_separated_partial(&trimmed, decimal_pt, row_position, is_after_line) {
				block_parts_speech_used = true;
				let display: String = trimmed.chars().map(|c| match c {
					',' | '\u{00A0}' | '\u{202F}' => ' ',
					_ => c,
				}).collect();
				if !display.is_empty() { block_parts_speech.push(display); }
			} else {
				// Plain digits — strip block separators so concatenation matches "1234"-style speech.
				let plain: String = trimmed.chars().filter(|c| !matches!(c, ',' | '\u{00A0}' | '\u{202F}' | ' ')).collect();
				if !plain.is_empty() { block_parts_speech.push(plain); }
			}
		}

		if block_parts_speech_used {
			msrow.set_attribute_value(DATA_ROW_DIGITS_ATTR, &block_parts_speech.join(" "));
		}

		// Replace each direct <mn> with its per-character cells, in document order.
		// Other children (mscarry, menclose, mtext, mi, mrow, …) stay as one cell, in place.
		let mut rebuilt: Vec<Element> = Vec::new();
		// the cells of the mn elements that don't have an id are numbered with the row's id, across the row
		let (mut n_row_digits, mut n_row_separators) = (0, 0);
		for child in &original_children {
			if name(*child) != "mn" {
				rebuilt.push(*child);
				continue;
			}
			let text = as_text(*child);
			let mn_id = child.attribute_value("id").map(|s| s.to_string());
			let base_id = mn_id.clone().or_else(|| row_id.clone());
			let cells = Self::grid_split_digit_chars(as_str!(text), &block_separators);
			let is_separator: Vec<bool> = cells.iter()
				.map(|ch| Self::is_block_separator(ch, as_str!(text), decimal_pt, &block_separators))
				.collect();
			let part_count = is_separator.iter().filter(|&&is_separator| !is_separator).count();
			// the digits (and the decimal mark) are numbered as they were before separators were kept, so their ids don't change
			let (mut n_digits, mut n_separators) = if mn_id.is_some() {(0, 0)} else {(n_row_digits, n_row_separators)};
			for (ch, &is_separator) in cells.iter().zip(&is_separator) {
				// a space that separates blocks of digits is a blank cell (a cell that is only a space isn't drawn by the
				// W3C polyfill, so it would misalign the drawing)
				let is_space = ch.trim().is_empty();
				let cell = create_mathml_element(&doc, if is_space {"none"} else {"mn"});
				cell.set_attribute_value(CHANGED_ATTR, ADDED_ATTR_VALUE);
				if !is_space {
					cell.set_text(ch);
				}
				if is_separator {
					cell.set_attribute_value(DATA_SEPARATOR_ATTR, "true");
					n_separators += 1;
				} else {
					n_digits += 1;
				}
				if split_repeating {
					cell.set_attribute_value("data-repeating-decimal-digit", "true");
				}
				if let Some(ref base) = base_id {
					// Single-cell mn that already has its own id keeps that id.
					let derived = if is_separator {
						format!("{}-sep{}", base, n_separators)
					} else if part_count <= 1 && mn_id.is_some() {
						base.clone()
					} else {
						format!("{}-{}", base, n_digits)
					};
					cell.set_attribute_value("id", &derived);
					cell.set_attribute_value("data-id-added", "true");
				}
				rebuilt.push(cell);
			}
			if mn_id.is_none() {
				(n_row_digits, n_row_separators) = (n_digits, n_separators);
			}
		}
		for child in &original_children {
			msrow.remove_child(*child);
		}
		for cell in &rebuilt {
			msrow.append_child(*cell);
		}

	}

	/// Split an mn's text into per-character cell strings.
	/// Digits, the decimal mark, and block separators (e.g., the comma in "2,327" or the space in "2 327") each become a
	/// cell, as they are drawn in their own columns. A run of spaces is one cell; spaces that aren't block separators (see
	/// the `BlockSeparators` pref) are dropped.
	fn grid_split_digit_chars(text: &str, block_separators: &str) -> Vec<String> {
		let mut out: Vec<String> = Vec::new();
		for ch in text.trim().chars() {
			if ch.is_whitespace() {
				if block_separators.contains(ch) && !out.last().is_some_and(|last| last.trim().is_empty()) {
					out.push(ch.to_string());
				}
			} else {
				out.push(ch.to_string());
			}
		}
		return out;
	}

	/// True if `ch` (a character of the number `number`) is a block separator, such as the comma in "2,327" or the space
	/// in "2 327": it is in `block_separators` (the `BlockSeparators` pref) and isn't the decimal mark.
	/// A comma or period that isn't the decimal mark is also a separator, because the decimal mark can be set locally
	/// (e.g., `decimalpoint=','` on an `mstyle`), which the pref doesn't know about. A period is a separator only if the
	/// number has the decimal mark (e.g., "1.234,5"); otherwise it is just a character of the number.
	fn is_block_separator(ch: &str, number: &str, decimal_pt: &str, block_separators: &str) -> bool {
		let dec_ch = decimal_pt.chars().next().unwrap_or('.');
		let Some(sep_ch) = ch.chars().next() else {
			return false;
		};
		if sep_ch == dec_ch || !(block_separators.contains(sep_ch) || sep_ch == ',' || sep_ch == '.') {
			return false;
		}
		return sep_ch != '.' || number.contains(dec_ch);
	}

	/// Work out the column of every cell, as the rows are drawn (MathML "Elementary Math"; the W3C polyfill does the same):
	/// - `stackalign` lines the rows up: on their decimal points (the default), flush right, flush left, or on their
	///   middle columns ("center"; for an even number of columns, the one right of the middle).
	/// - `position` (with the shifts of `msgroup`, which are in `data-position`) moves a row that many columns left
	///   (right if negative).
	/// - Every cell is one column: digits, the decimal point, operators, and blanks. An operator is next to its number.
	/// - If there isn't a decimal point, the implied one is just after the first number (MathML 3.6.8.2), so anything after
	///   the number (an operator as in "45+", or a blank) is right of it. A row is shifted with `position` or `shift`.
	/// - A fraction (e.g., in a mixed number) is treated as if an implied decimal point is in front of it, so that fractions
	///   line up whether or not they have a whole number in front of them (this isn't in the MathML spec). The fraction is
	///   in the column where the decimal point would be, which is named "fraction" (see `name_columns`).
	/// - A line with a length is placed like a number with that many digits.
	/// - Carries apply to the columns of the following row. For "decimalpoint" and "right", they are placed like a number
	///   (the last carry is just left of the decimal point). For "left" and "center", the last carry is over the last cell
	///   of the following row, as the polyfill does it.
	///
	/// If the rows with digits are drawn the same as they would be with "decimalpoint" (e.g., right-aligned whole numbers),
	/// the columns are numbered as place values. Otherwise, they aren't place values.
	fn grid_layout(rows: &[Element], align: StackAlign, dec_ch: char) -> GridLayout {
		let mut row_cols = Self::grid_cols_for_alignment(rows, align, dec_ch);
		let mut is_place_value = true;
		if align != StackAlign::DecimalPoint {
			// Blanks right after a number stand for digits that aren't written (e.g., the blank after "-24" in a long division
			// whose rows are padded instead of shifted), so for this, they are part of the number.
			let decimal_cols = Self::grid_cols_for_alignment_with(rows, StackAlign::DecimalPoint, dec_ch, true);
			// how far each digit row cell is from where it would be with decimal alignment
			let offsets: Vec<i32> = rows.iter().zip(row_cols.iter().zip(&decimal_cols))
				.filter(|(row, _)| name(**row) == "msrow" && Self::is_padded_grid_row(**row))
				.flat_map(|(_, (cols, dec_cols))| cols.iter().zip(dec_cols).map(|(col, dec_col)| col - dec_col))
				.collect();
			let offset = offsets.first().copied().unwrap_or(0);
			if offsets.iter().all(|&other| other == offset) {
				for cols in row_cols.iter_mut() {
					cols.iter_mut().for_each(|col| *col -= offset);
				}
			} else {
				is_place_value = false;
			}
		}
		let extent = Self::grid_extent(rows, &row_cols, is_place_value);
		return GridLayout { row_cols, is_place_value, extent };
	}

	/// The columns of the cells of each row for `align` (see [`Self::grid_layout`]).
	/// A line has a column for each column it spans (none if it doesn't have a length).
	fn grid_cols_for_alignment(rows: &[Element], align: StackAlign, dec_ch: char) -> Vec<Vec<i32>> {
		return Self::grid_cols_for_alignment_with(rows, align, dec_ch, false);
	}

	/// [`Self::grid_cols_for_alignment`], where `blanks_after_number_are_digits` says whether blanks right after the first
	/// number of a row are part of it (see [`Self::grid_decimal_anchor`]).
	fn grid_cols_for_alignment_with(rows: &[Element], align: StackAlign, dec_ch: char, blanks_after_number_are_digits: bool) -> Vec<Vec<i32>> {
		let mut row_cols: Vec<Vec<i32>> = rows.iter().map(|&row| {
			let position = Self::elem_math_row_position(row, 0);
			return match as_str!(name(row)) {
				"msline" => {
					let length = Self::msline_length(row);
					Self::grid_cols(length, align.anchor(length, length), position)
				},
				"mscarries" => Vec::new(),		// done below because they can depend on the following row
				_ => {
					let cells: Vec<DrawnCell> = mathml_element_children(row).into_iter().map(DrawnCell::of).collect();
					let decimal_anchor = Self::grid_decimal_anchor(&cells, dec_ch, blanks_after_number_are_digits);
					Self::grid_cols(cells.len(), align.anchor(cells.len(), decimal_anchor), position)
				},
			};
		}).collect();
		for (i, &row) in rows.iter().enumerate() {
			if name(row) != "mscarries" {
				continue;
			}
			let n = mathml_element_children(row).len();
			// for "left" and "center", the last carry is over the last cell of the following row (without its position)
			let mut following_row_end = 0;
			if matches!(align, StackAlign::Left | StackAlign::Center) &&
			   let Some(j) = (i + 1..rows.len()).find(|&j| name(rows[j]) == "msrow") &&
			   let Some(&last) = row_cols[j].last() {
				following_row_end = last - Self::elem_math_row_position(rows[j], 0);
			}
			row_cols[i] = Self::grid_cols(n, n as i32, Self::elem_math_row_position(row, 0) + following_row_end);
		}
		return row_cols;
	}

	/// The columns of `n` cells when `anchor` of them are left of where the row lines up, and the row has `position`.
	/// The cell just left of that point is in column `position`.
	fn grid_cols(n: usize, anchor: i32, position: i32) -> Vec<i32> {
		return (0..n as i32).map(|i| position + anchor - 1 - i).collect();
	}

	/// The number of cells left of a row's decimal point: the first cell that is the decimal point, or if there isn't one,
	/// the implied decimal point, which is just after the first number (the digits of a number are separate cells).
	/// Blanks and operators before the number are left of it. This is the same as the W3C polyfill.
	/// If `blanks_after_number_are_digits`, blanks (`none`) right after the number are part of it.
	fn grid_decimal_anchor(cells: &[DrawnCell], dec_ch: char, blanks_after_number_are_digits: bool) -> usize {
		let dec_pt = dec_ch.to_string();
		let mut found_number = false;
		for (i, cell) in cells.iter().enumerate() {
			let is_digit = cell.is_mn || (found_number && blanks_after_number_are_digits && cell.is_none);
			// a fraction has an implied decimal point in front of it (it lines up with the fractions of mixed numbers)
			if cell.text == dec_pt || (found_number && !is_digit) || cell.is_mfrac {
				return i;
			}
			found_number |= cell.is_mn;
		}
		return cells.len();
	}

	/// The leftmost and rightmost columns of the padded rows, or `None` if no row is padded.
	/// With place-value columns, the grid includes the ones column (if there are digits left of it) and the decimal point
	/// column (if there are digits right of it).
	/// The padded rows also reach the right edge of the lines and the rows without digits, so that those aren't right of the
	/// grid (a negative `position` doesn't work with every alignment in the W3C polyfill).
	fn grid_extent(rows: &[Element], row_cols: &[Vec<i32>], is_place_value: bool) -> Option<(i32, i32)> {
		let (mut left, mut right) = rows.iter().zip(row_cols)
			.filter(|(row, _)| Self::is_padded_grid_row(**row))
			.flat_map(|(_, cols)| cols.iter().copied())
			.fold(None, |extent: Option<(i32, i32)>, col| match extent {
				None => Some((col, col)),
				Some((left, right)) => Some((left.max(col), right.min(col))),
			})?;
		if is_place_value {
			if left >= 0 {
				right = right.min(0);
			}
			if right <= -2 {
				left = left.max(-1);
			}
		}
		right = rows.iter().zip(row_cols)
			.filter(|(row, _)| !Self::is_padded_grid_row(**row))
			.flat_map(|(_, cols)| cols.iter().copied())
			.fold(right, i32::min);
		return Some((left, right));
	}

	/// The operator of the problem (e.g., '+'): the first `+`, `-`, `−`, or `×` that is a child of an `msrow` in `el`.
	fn detect_stack_operator(el: Element) -> Option<char> {
		if name(el) == "msrow" {
			for mo_child in el.children() {
				if let ChildOfElement::Element(mo) = mo_child && name(mo) == "mo" {
					let text = as_text(mo);
					if let Some(ch) = text.chars().next() && matches!(ch, '+' | '-' | '−' | '×') {
						return Some(ch);
					}
				}
			}
		}
		for child in el.children() {
			if let ChildOfElement::Element(child) = child &&
			   let Some(op) = Self::detect_stack_operator(child) {
					return Some(op);
			}
		}
		return None
	}
}

/// How the parts of an `mlongdiv` are drawn, which depends upon its `longdivstyle`.
/// The parts are its children: the divisor (child 0), the result (child 1), the dividend (child 2), and the rows under the dividend.
/// This is the only place that knows about the styles; it is used to build the grid and for navigation.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LongDivLayout {
	/// The result is drawn as a row of the stack, above the dividend. The divisor is beside the dividend, on the left
	/// ("lefttop", the default, and "stackedleftlinetop") or on the right ("righttop").
	ResultOnTop { is_divisor_left: bool },
	/// The divisor is beside the dividend, and the result is below the divisor, beside the first row under the dividend:
	/// on the left ("stackedleftleft"; the divisor and result are right-aligned) or on the right ("stackedrightright",
	/// "mediumstackedrightright", and "shortstackedrightright"; they are left-aligned).
	ResultBesideStack { is_left: bool },
	/// The divisor and the result are on the dividend's line, in the order divisor, dividend, result ("left/\right" and
	/// "left)(right") or dividend, divisor, result (":right=right").
	OneLine { is_divisor_first: bool },
}

impl LongDivLayout {
	pub fn of(mlongdiv: Element) -> LongDivLayout {
		let style = mlongdiv.attribute_value("longdivstyle").map(|style| style.trim().to_string()).unwrap_or_default();
		return match style.as_str() {
			"righttop" => LongDivLayout::ResultOnTop { is_divisor_left: false },
			"stackedleftleft" => LongDivLayout::ResultBesideStack { is_left: true },
			"stackedrightright" | "mediumstackedrightright" | "shortstackedrightright" => LongDivLayout::ResultBesideStack { is_left: false },
			"left/\\right" | "left)(right" => LongDivLayout::OneLine { is_divisor_first: true },
			":right=right" => LongDivLayout::OneLine { is_divisor_first: false },
			_ => LongDivLayout::ResultOnTop { is_divisor_left: true },	// "lefttop" (the default) and "stackedleftlinetop"
		};
	}

	/// The symbol that is drawn just before the child `index` of `mlongdiv` (left of it on its line), if it stands for words
	/// (see `data-longdiv-separator`): in ":right=right" (dividend : divisor = result), ":" before the divisor and "=" before
	/// the result. The delimiters of the other styles (e.g., ")" in "left)(right") are only notation, so they aren't included.
	pub fn separator_before(self, index: usize) -> Option<&'static str> {
		return match (self, index) {
			(LongDivLayout::OneLine { is_divisor_first: false }, 0) => Some(":"),
			(LongDivLayout::OneLine { is_divisor_first: false }, 1) => Some("="),
			_ => None,
		};
	}

	/// The value of `data-longdiv-layout` (for the rules): "result-on-top", "result-left" or "result-right" (beside the stack),
	/// or "one-line".
	pub fn as_str(self) -> &'static str {
		return match self {
			LongDivLayout::ResultOnTop { .. } => "result-on-top",
			LongDivLayout::ResultBesideStack { is_left: true } => "result-left",
			LongDivLayout::ResultBesideStack { is_left: false } => "result-right",
			LongDivLayout::OneLine { .. } => "one-line",
		};
	}
}

/// How the rows of an `mstack` or `mlongdiv` are lined up (`stackalign`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum StackAlign {
	DecimalPoint,
	Right,
	Left,
	Center,
}

impl StackAlign {
	fn of(container: Element) -> StackAlign {
		let align = container.attribute_value("stackalign").map(|align| align.trim().to_ascii_lowercase()).unwrap_or_default();
		return match align.as_str() {
			"right" => StackAlign::Right,
			"left" => StackAlign::Left,
			"center" => StackAlign::Center,
			_ => StackAlign::DecimalPoint,
		};
	}

	/// The number of cells of a row of `n` cells that are left of where the row lines up with the other rows.
	/// `decimal_anchor` is that number for "decimalpoint". For "center", the middle cell (or the one right of the middle) lines up.
	fn anchor(self, n: usize, decimal_anchor: usize) -> i32 {
		return match self {
			StackAlign::DecimalPoint => decimal_anchor as i32,
			StackAlign::Right => n as i32,
			StackAlign::Left => 0,
			StackAlign::Center => (n / 2) as i32 + 1,
		};
	}
}

/// Where the cells of the rows of an elementary math grid are drawn (see [`CanonicalizeContext::grid_layout`]).
struct GridLayout {
	/// For each row, the column of each of its cells (for a line with a length, the columns it spans)
	row_cols: Vec<Vec<i32>>,
	/// The columns are place values (0 = ones, -1 = decimal point, -2 = tenths, ...)
	is_place_value: bool,
	/// The leftmost and rightmost columns of the padded rows (`None` if no row is padded)
	extent: Option<(i32, i32)>,
}

/// A cell of a row of elementary math, as needed to work out where the row is drawn.
struct DrawnCell {
	is_mn: bool,
	is_none: bool,
	is_mfrac: bool,
	text: String,		// the text of a token element ("" otherwise)
}

impl DrawnCell {
	fn of(cell: Element) -> DrawnCell {
		let text = if is_leaf(cell) {as_text(cell).trim().to_string()} else {String::new()};
		// a block separator is part of its number, even if it is a `none` (a space)
		let is_mn = name(cell) == "mn" || cell.attribute_value(DATA_SEPARATOR_ATTR).is_some();
		return DrawnCell { is_mn, is_none: name(cell) == "none" && !is_mn, is_mfrac: name(cell) == "mfrac", text };
	}
}

#[allow(dead_code)] // for debugging with println
fn show_invisible_op_char(ch: &str) -> &str {
	return match ch.chars().next().unwrap() {
		'\u{2061}' => "&#x2061;",
		'\u{2062}' => "&#x2062;",
		'\u{2063}' => "&#x2063;",
		'\u{2064}' => "&#x2064;",
		'\u{E000}' => "&#xE000;",
		_ 		   => ch
	};
}


#[cfg(test)]
mod canonicalize_tests {
	use crate::errors::Result;
	use crate::{are_strs_canonically_equal_result, are_strs_canonically_equal_with_locale, are_strs_canonically_equal_in_language};

#[allow(unused_imports)]
	use super::super::init_logger;
	use super::super::abs_rules_dir_path;
    use super::*;
    use sxd_document_no_unsafe::parser;


    /// MathML digit-splits only an `mn` that is a direct child of `msrow` (and of `mstyle`, which is unwrapped).
    /// A carry, and any other wrapper, keeps its content in one column.
    #[test]
    fn elem_math_does_not_digit_split_non_msrow_content() {
        use crate::interface::{get_element, set_preference, set_rules_dir, trim_element};
        set_rules_dir(abs_rules_dir_path()).unwrap();
        set_preference("Language", "en").unwrap();
        crate::speech::SPEECH_RULES.with(|rules| rules.borrow_mut().read_files()).unwrap();

        // `<mn>12</mn>` inside `mscarry`, and a bare carry `<mn>12</mn>`, each stay one column.
        check(r#"<math><mstack>
            <mscarries><mscarry><mn>12</mn></mscarry><mn>12</mn></mscarries>
            <mn>345</mn>
        </mstack></math>"#, |mathml| {
            assert_eq!(mn_texts_whose_parent_is(mathml, "mscarry"), vec!["12".to_string()]);
            assert_eq!(mn_texts_whose_parent_is(mathml, "mscarries"), vec!["12".to_string()]);
        });
        // `menclose` carry and an operator-plus-digit `mscarry` are not split into digit cells.
        check(r#"<math><mstack>
            <mscarries>
                <menclose notation='bottom'><mn>10</mn></menclose>
                <mscarry><mo>+</mo><mn>2</mn></mscarry>
            </mscarries>
            <mn>52</mn>
        </mstack></math>"#, |mathml| {
            assert_eq!(all_mn_texts(mathml), vec!["10".to_string(), "2".to_string(), "5".to_string(), "2".to_string()]);
        });
        // A single-child mrow is already replaced by its child, so its mn is split.
        // A multi-child mrow is one column. A direct mn, and an mn inside mstyle, are split.
        // mpadded, msqrt, and menclose stay whole.
        check(r#"<math><mstack><msrow>
            <mn>56</mn>
            <mrow><mn>12</mn></mrow>
            <mtext>ab</mtext>
            <mi>xy</mi>
            <mpadded><mn>34</mn></mpadded>
            <msqrt><mn>70</mn></msqrt>
            <menclose><mn>10</mn></menclose>
            <mrow><mn>3</mn><mo>+</mo><mn>4</mn></mrow>
            <mstyle><mn>89</mn></mstyle>
        </msrow></mstack></math>"#, |mathml| {
            assert_eq!(mn_texts_whose_parent_is(mathml, "mrow"), vec!["3".to_string(), "4".to_string()]);
            assert_eq!(mn_texts_whose_parent_is(mathml, "mpadded"), vec!["34".to_string()]);
            assert_eq!(mn_texts_whose_parent_is(mathml, "msqrt"), vec!["70".to_string()]);
            assert_eq!(mn_texts_whose_parent_is(mathml, "menclose"), vec!["10".to_string()]);
            let row_digits = mn_texts_whose_parent_is(mathml, "msrow");
            assert_eq!(row_digits, vec![
                "5".to_string(), "6".to_string(),
                "1".to_string(), "2".to_string(),
                "8".to_string(), "9".to_string(),
            ]);
            assert!(leaf_text_in_order(mathml, &["5", "6", "1", "2", "ab", "xy", "34", "70", "10", "3", "+", "4", "8", "9"]));
        });

        fn check(expr: &str, f: impl FnOnce(Element)) {
            let package = parser::parse(expr).expect("parse");
            let mathml = get_element(&package);
            trim_element(mathml, false);
            let mathml = canonicalize(mathml).expect("canonicalize");
            f(mathml);
        }

        fn all_mn_texts(el: Element) -> Vec<String> {
            let mut out = Vec::new();
            walk(el, &mut out);
            return out;

            fn walk(el: Element, out: &mut Vec<String>) {
                if name(el) == "mn" {
                    out.push(as_text(el).trim().to_string());
                }
                for child in el.children() {
                    if let Some(child) = child.element() {
                        walk(child, out);
                    }
                }
            }
        }

        fn mn_texts_whose_parent_is(el: Element, parent_name: &str) -> Vec<String> {
            let mut out = Vec::new();
            walk(el, parent_name, &mut out);
            return out;

            fn walk(el: Element, parent_name: &str, out: &mut Vec<String>) {
                if name(el) == "mn" && name(get_parent(el)) == parent_name {
                    out.push(as_text(el).trim().to_string());
                }
                for child in el.children() {
                    if let Some(child) = child.element() {
                        walk(child, parent_name, out);
                    }
                }
            }
        }

        fn leaf_text_in_order(el: Element, expected: &[&str]) -> bool {
            let mut found = Vec::new();
            collect(el, &mut found);
            return found == expected;

            fn collect(el: Element, found: &mut Vec<String>) {
                if is_leaf(el) && !as_text(el).trim().is_empty() {
                    found.push(as_text(el).trim().to_string());
                    return;
                }
                for child in el.children() {
                    if let Some(child) = child.element() {
                        collect(child, found);
                    }
                }
            }
        }
    }

    /// The position of a row moves all of its columns (including the decimal point), and the decimal point counts as a column.
    /// The columns are: 0 = ones, -1 = decimal point, -2 = tenths.
    #[test]
    fn elem_math_row_position_columns() {
        // positive positions
        assert_eq!("1@0 .@-1 5@-2", columns(".", "1.234", "<mn>1.5</mn>"));
        assert_eq!("1@1 .@0 5@-1", columns(".", "1.234", "<msrow position='1'><mn>1.5</mn></msrow>"));
        assert_eq!("1@2 .@1 5@0", columns(".", "1.234", "<msrow position='2'><mn>1.5</mn></msrow>"));
        assert_eq!("2@3 4@2 6@1", columns(".", "1.234", "<msrow position='1'><mn>246</mn></msrow>"));
        // negative positions
        assert_eq!("9@-1", columns(".", "1.234", "<msrow position='-1'><mn>9</mn></msrow>"));
        assert_eq!("9@-2", columns(".", "1.234", "<msrow position='-2'><mn>9</mn></msrow>"));
        assert_eq!("1@-2 2@-3", columns(".", "1.234", "<msrow position='-3'><mn>12</mn></msrow>"));
        assert_eq!("1@-1 .@-2 5@-3", columns(".", "1.234", "<msrow position='-1'><mn>1.5</mn></msrow>"));
        assert_eq!("9@-2", columns(".", "123", "<msrow position='-2'><mn>9</mn></msrow>"));     // no decimal point in either row
        assert_eq!("1@0 2@-2", columns(".", "1.5", "<mscarries position='-2'><mn>1</mn><none/><mn>2</mn></mscarries>"));
        // a decimal point can be something other than '.'
        assert_eq!("1@0 ,@-1 5@-2", columns(",", "1,234", "<mn>1,5</mn>"));
        assert_eq!("1@3 .@separator 2@2 3@1 4@0 ,@-1 5@-2", columns(",", "1,234", "<mn>1.234,5</mn>"));
        assert_eq!("9@-2", columns(",", "1,234", "<msrow position='-2'><mn>9</mn></msrow>"));

        fn columns(decimal_pt: &str, first_row: &str, row: &str) -> String {
            let expr = format!("<math><mstack decimalpoint='{decimal_pt}'><mn>{first_row}</mn>{row}</mstack></math>");
            let package = parser::parse(&expr).unwrap();
            let mathml = canonicalize(crate::interface::get_element(&package)).unwrap();
            let mstack = as_element(mathml.children()[0]);
            return as_element(mstack.children()[1]).children().iter().map(|&cell| as_element(cell))
                .filter(|&cell| name(cell) != "none")
                .map(|cell| format!("{}@{}", as_text(cell), col_label(cell).unwrap()))
                .collect::<Vec<String>>().join(" ");
        }
    }

    /// Canonicalize `expr` and describe its mstack/mlongdiv: its `stackalign`, then each child as `name:position:data-position`
    /// ('-' if the attribute isn't there).
    fn elem_math_alignment(expr: &str) -> String {
        // this forces initialization (definitions are needed for 'mo')
        crate::interface::set_rules_dir(abs_rules_dir_path()).unwrap();
        crate::interface::set_preference("Language", "en").unwrap();
        crate::speech::SPEECH_RULES.with(|rules| rules.borrow_mut().read_files()).unwrap();
        let package = parser::parse(expr).unwrap();
        let mathml = canonicalize(crate::interface::get_element(&package)).unwrap();
        let container = as_element(mathml.children()[0]);
        let mut parts = vec![format!("stackalign={}", attr_or_dash(container, "stackalign"))];
        for &row in container.children().iter() {
            let row = as_element(row);
            parts.push(format!("{}:{}:{}", name(row),
                attr_or_dash(row, "position"), attr_or_dash(row, "data-position")));
        }
        return parts.join(" ");
    }

    /// Canonicalize `expr` and list, for each row of its mstack, the cells that are marked as not part of the arrangement
    /// (the rows are separated by " | "; a line is "-").
    fn elem_math_not_in_arrangement(expr: &str) -> String {
        crate::interface::set_rules_dir(abs_rules_dir_path()).unwrap();
        crate::interface::set_preference("Language", "en").unwrap();
        crate::speech::SPEECH_RULES.with(|rules| rules.borrow_mut().read_files()).unwrap();
        let package = parser::parse(expr).unwrap();
        let mathml = canonicalize(crate::interface::get_element(&package)).unwrap();
        let container = as_element(mathml.children()[0]);
        let rows: Vec<String> = container.children().iter()
            .map(|&row| {
                let row = as_element(row);
                if name(row) == "msline" {
                    return "-".to_string();
                }
                return row.children().iter()
                    .map(|&cell| as_element(cell))
                    .filter(|cell| cell.attribute_value(DATA_NOT_IN_ARRANGEMENT_ATTR).is_some())
                    .map(|cell| if is_leaf(cell) {as_text(cell).to_string()} else {name(cell).to_string()})
                    .collect::<Vec<String>>()
                    .join(" ");
            })
            .collect();
        return rows.join(" | ");
    }

    /// A line with a length ends the arrangement: in a row below it, the cells right of its right end aren't part of it
    /// (Nemeth Code Example 25-18: "= 15" follows the answer "14 3/3").
    #[test]
    fn elem_math_not_in_arrangement_right_of_line() {
        let expr = concat!("<math><mstack stackalign='left'>",
                "<msrow><none/><mn>10</mn><mfrac><mn>2</mn><mn>3</mn></mfrac></msrow>",
                "<msrow><mo>+</mo><none/><mn>4</mn><mfrac><mn>1</mn><mn>3</mn></mfrac></msrow>",
                "<msline length='4'/>",
                "<msrow><none/><mn>14</mn><mfrac><mn>3</mn><mn>3</mn></mfrac><mo>=</mo><mn>15</mn></msrow>",
            "</mstack></math>");
        assert_eq!(elem_math_not_in_arrangement(expr), " |  | - | = 1 5");
    }

    /// A line without a length spans the stack, so a comparison and what follows it in a row below the line isn't part of
    /// the arrangement. That is so even if the line has a position.
    #[test]
    fn elem_math_not_in_arrangement_after_comparison() {
        let expr = "<math><mstack><mn>12</mn><msrow><mo>+</mo><mn>3</mn></msrow><msline/><msrow><mn>15</mn><mo>=</mo><mn>15</mn></msrow></mstack></math>";
        assert_eq!(elem_math_not_in_arrangement(expr), " |  | - | = 1 5");
        let expr = "<math><mstack><mn>12</mn><msrow><mo>+</mo><mn>3</mn></msrow><msline position='1'/><mn>15</mn></mstack></math>";
        assert_eq!(elem_math_not_in_arrangement(expr), " |  | - | ");
    }

    /// Only rows below a line can have cells that aren't part of the arrangement (e.g., equations lined up on their "=").
    #[test]
    fn elem_math_not_in_arrangement_needs_line() {
        let expr = "<math><mstack><msrow><mn>2</mn><mo>=</mo><mn>2</mn></msrow><msrow><mn>3</mn><mo>=</mo><mn>3</mn></msrow></mstack></math>";
        assert_eq!(elem_math_not_in_arrangement(expr), " | ");
    }

    /// The value of the attribute, or "-" if it isn't there.
    fn attr_or_dash(element: Element, attr: &str) -> String {
        return element.attribute_value(attr).map(|value| value.to_string()).unwrap_or_else(|| "-".to_string());
    }

    /// Once rows are in the grid, the grid has their shifts, so `position` is removed from them (`data-position` keeps
    /// the value) and the container is right-aligned. Otherwise a renderer would shift and decimal-align the rows again.
    /// A line with a length gets the `position` that puts it in the same place when measured from the right edge of the grid.
    #[test]
    fn elem_math_grid_alignment_longdiv_msgroup_shift() {
        // 276 / 12 = 23, with the rows of each step in an msgroup that shifts each step one column to the right
        let expr = concat!("<math><mlongdiv longdivstyle='lefttop'><mn>12</mn><mn>23</mn><mn>276</mn>",
                "<msgroup position='1' shift='-1'>",
                    "<msgroup><mn>24</mn><msline length='2'/></msgroup>",
                    "<msgroup><mn>36</mn><mn>36</mn><msline length='2'/><mn>0</mn></msgroup>",
                "</msgroup>",
            "</mlongdiv></math>");
        // there are no columns to the right of the ones column, so a line's position is its position in the msgroups
        assert_eq!(elem_math_alignment(expr),
            "stackalign=right mn:-:- msrow:-:0 msrow:-:0 msrow:-:1 msline:1:1 msrow:-:0 msrow:-:0 msline:-:0 msrow:-:0");
    }

    /// Long division where `msrow` and `msline` have a `position`. The digits right of the ones column (the decimal point,
    /// tenths, and hundredths columns) are to the right of the ones column, so a line under the tenths digit moves left of
    /// the right edge of the grid by one column.
    #[test]
    fn elem_math_grid_alignment_longdiv_msrow_position() {
        // 0.75 / 3 = 0.25
        let expr = concat!("<math><mlongdiv longdivstyle='lefttop'><mn>3</mn><mn>0.25</mn><mn>0.75</mn>",
                "<msrow position='-2'><mn>6</mn></msrow><msline length='1' position='-2'/>",
                "<msrow position='-3'><mn>15</mn></msrow><msline length='2' position='-3'/>",
                "<msrow position='-3'><mn>0</mn></msrow>",
            "</mlongdiv></math>");
        assert_eq!(elem_math_alignment(expr),
            "stackalign=right mn:-:- msrow:-:0 msrow:-:0 msrow:-:-2 msline:1:-2 msrow:-:-3 msline:-:-3 msrow:-:-3");
    }

    /// The partial products of a multiplication are shifted with an msgroup. Lines without a length span the row and are left alone.
    #[test]
    fn elem_math_grid_alignment_multiplication() {
        let expr = concat!("<math><mstack><mn>123</mn><msrow><mo>×</mo><mn>45</mn></msrow><msline/>",
                "<msgroup shift='1'><mn>615</mn><msrow position='0'><mn>492</mn></msrow></msgroup><msline/>",
                "<mn>5535</mn>",
            "</mstack></math>");
        assert_eq!(elem_math_alignment(expr),
            "stackalign=right msrow:-:0 msrow:-:0 msline:-:0 msrow:-:0 msrow:-:1 msline:-:0 msrow:-:0");
    }

    /// Whole numbers and decimals: the whole numbers are padded on the right (the decimal point and tenths columns),
    /// so every row has the same width and right-aligning them keeps the decimal points lined up.
    #[test]
    fn elem_math_grid_alignment_whole_and_decimal() {
        let expr = "<math><mstack><mn>12</mn><msrow><mo>+</mo><mn>1.5</mn></msrow><msline/><mn>13.5</mn></mstack></math>";
        assert_eq!(elem_math_alignment(expr), "stackalign=right msrow:-:0 msrow:-:0 msline:-:0 msrow:-:0");
        let package = parser::parse(expr).unwrap();
        let mathml = canonicalize(crate::interface::get_element(&package)).unwrap();
        let mstack = as_element(mathml.children()[0]);
        let width = mstack.children().iter().map(|&row| as_element(row)).filter(|&row| name(row) == "msrow")
            .map(|row| row.children().len()).max().unwrap_or(0);
        for &row in mstack.children().iter() {
            let row = as_element(row);
            if name(row) == "msrow" {
                assert_eq!(row.children().len(), width, "every row is padded to the same width: {}", mml_to_string(row));
                let last = as_element(*row.children().last().unwrap());
                assert_eq!(attr_or_dash(last, DATA_COL_NAME_ATTR), "-2", "the last column is the tenths: {}", mml_to_string(row));
            }
        }
    }

    /// A line with a length under a shifted row: the "3" is in the tens column, and the line is under it.
    /// The decimal point, tenths, and hundredths columns are right of the ones column, so the line moves 3 + 1 columns left of the right edge.
    #[test]
    fn elem_math_grid_alignment_line_with_length() {
        let expr = "<math><mstack><mn>1.25</mn><msrow position='1'><mn>3</mn></msrow><msline length='1' position='1'/></mstack></math>";
        assert_eq!(elem_math_alignment(expr), "stackalign=right msrow:-:0 msrow:-:1 msline:4:1");
        // a line without a length spans the row, so its position doesn't matter and it is left alone
        let expr = "<math><mstack><mn>1.25</mn><msrow position='1'><mn>3</mn></msrow><msline position='1'/></mstack></math>";
        assert_eq!(elem_math_alignment(expr), "stackalign=right msrow:-:0 msrow:-:1 msline:1:1");
    }

    /// How a test shows the column of a cell of an elementary math grid: what the column is called (`data-col-name`) when the
    /// columns are place values, otherwise its number (`data-col`). `None` if the cell isn't in the grid.
    fn col_label(cell: Element) -> Option<String> {
        return cell.attribute_value(DATA_COL_NAME_ATTR).or_else(|| cell.attribute_value(DATA_COL_ATTR)).map(|col| col.to_string());
    }

    /// Canonicalize `expr` and describe its mstack/mlongdiv as it is laid out: "stackalign/data-stackalign", "place" or "not-place",
    /// then each child as its name (with ":p<position>" if it has a position) followed by its cells as `text@column`, where
    /// the column is shown as [`col_label`] shows it ("_" for a blank cell; no "@column" if the cell isn't in the grid).
    fn elem_math_grid(expr: &str) -> String {
        crate::interface::set_rules_dir(abs_rules_dir_path()).unwrap();
        crate::interface::set_preference("Language", "en").unwrap();
        crate::speech::SPEECH_RULES.with(|rules| rules.borrow_mut().read_files()).unwrap();
        let package = parser::parse(expr).unwrap();
        let mathml = canonicalize(crate::interface::get_element(&package)).unwrap();
        let container = as_element(mathml.children()[0]);
        let place = if container.attribute_value("data-not-place-value").is_some() {"not-place"} else {"place"};
        let mut parts = vec![format!("{}/{} {}", attr_or_dash(container, "stackalign"), attr_or_dash(container, "data-stackalign"), place)];
        for &row in container.children().iter() {
            let row = as_element(row);
            let mut row_text = name(row).to_string();
            if let Some(position) = row.attribute_value("position") {
                row_text += &format!(":p{}", position);
            }
            if is_leaf(row) {
                row_text += &format!(" {}", as_text(row));
            } else {
                for &cell in row.children().iter() {
                    let cell = as_element(cell);
                    let text = if name(cell) == "none" {"_".to_string()} else if is_leaf(cell) {as_text(cell).to_string()} else {name(cell).to_string()};
                    match col_label(cell) {
                        Some(col) => row_text += &format!(" {}@{}", text, col),
                        None => row_text += &format!(" {}", text),
                    }
                }
            }
            parts.push(row_text);
        }
        return parts.join(" | ");
    }

    /// 1204.5 + 3.125 = 1207.625 with each `stackalign`. Each cell's column is where it is drawn, so the columns are only
    /// place values when the decimal points line up. The rows are padded to the same width and right-aligned, which draws them
    /// the same way as the original; the original alignment is kept in `data-stackalign`.
    #[test]
    fn elem_math_grid_layout_stackalign_with_decimals() {
        let rows = "<mn>1204.5</mn><msrow><mo>+</mo><mn>3.125</mn></msrow><msline/><mn>1207.625</mn>";
        // decimal points line up; the "+" is next to the "3"
        assert_eq!(elem_math_grid(&format!("<math><mstack>{rows}</mstack></math>")), concat!("right/- place",
            " | msrow 1@3 2@2 0@1 4@0 .@-1 5@-2 _@-3 _@-4 | msrow _@3 _@2 +@1 3@0 .@-1 1@-2 2@-3 5@-4 | msline",
            " | msrow 1@3 2@2 0@1 7@0 .@-1 6@-2 2@-3 5@-4"));
        // right edges line up
        assert_eq!(elem_math_grid(&format!("<math><mstack stackalign='right'>{rows}</mstack></math>")), concat!("right/- not-place",
            " | msrow _@7 _@6 1@5 2@4 0@3 4@2 .@1 5@0 | msrow _@7 _@6 +@5 3@4 .@3 1@2 2@1 5@0 | msline",
            " | msrow 1@7 2@6 0@5 7@4 .@3 6@2 2@1 5@0"));
        // left edges line up
        assert_eq!(elem_math_grid(&format!("<math><mstack stackalign='left'>{rows}</mstack></math>")), concat!("right/left not-place",
            " | msrow 1@-1 2@-2 0@-3 4@-4 .@-5 5@-6 _@-7 _@-8 | msrow +@-1 3@-2 .@-3 1@-4 2@-5 5@-6 _@-7 _@-8 | msline",
            " | msrow 1@-1 2@-2 0@-3 7@-4 .@-5 6@-6 2@-7 5@-8"));
        // the middle columns line up (for an even number of columns, the one right of the middle)
        assert_eq!(elem_math_grid(&format!("<math><mstack stackalign='center'>{rows}</mstack></math>")), concat!("right/center not-place",
            " | msrow _@4 1@3 2@2 0@1 4@0 .@-1 5@-2 _@-3 | msrow _@4 +@3 3@2 .@1 1@0 2@-1 5@-2 _@-3 | msline",
            " | msrow 1@4 2@3 0@2 7@1 .@0 6@-1 2@-2 5@-3"));
    }

    /// Right-aligned whole numbers are drawn the same as decimal-aligned ones, so their columns are place values.
    /// A left-aligned stack whose rows line up on their decimal points has place values too.
    #[test]
    fn elem_math_grid_layout_place_values_for_other_alignments() {
        assert_eq!(elem_math_grid("<math><mstack stackalign='right'><mn>123</mn><msrow><mo>+</mo><mn>45</mn></msrow><msline/><mn>168</mn></mstack></math>"),
            "right/- place | msrow 1@2 2@1 3@0 | msrow +@2 4@1 5@0 | msline | msrow 1@2 6@1 8@0");
        assert_eq!(elem_math_grid("<math><mstack stackalign='left'><mn>12</mn><msrow><mo>+</mo><mn>1.5</mn></msrow></mstack></math>"),
            "right/left place | msrow 1@1 2@0 _@-1 _@-2 | msrow +@1 1@0 .@-1 5@-2");
        // the carries are over the last cells of the following row
        assert_eq!(elem_math_grid("<math><mstack stackalign='left'><mscarries><mn>1</mn><none/></mscarries><mn>58</mn><msrow><mo>+</mo><mn>7</mn></msrow></mstack></math>"),
            "right/left place | mscarries 1@1 _@0 | msrow 5@1 8@0 | msrow +@1 7@0");
    }

    /// An operator is drawn next to its number, so with a shorter number it is in a digit column.
    /// A blank cell puts it to the left of the other numbers.
    #[test]
    fn elem_math_grid_layout_operator_next_to_number() {
        assert_eq!(elem_math_grid("<math><mstack><mn>83</mn><msrow><mo>+</mo><mn>5</mn></msrow></mstack></math>"),
            "right/- place | msrow 8@1 3@0 | msrow +@1 5@0");
        assert_eq!(elem_math_grid("<math><mstack><mn>83</mn><msrow><mo>+</mo><none/><mn>5</mn></msrow></mstack></math>"),
            "right/- place | msrow _@operator 8@1 3@0 | msrow +@operator _@1 5@0");
    }

    /// The implied decimal point is just after the first number, so an operator or a blank after the number is right of it
    /// (in the decimal point column). A row is shifted left with `position`.
    #[test]
    fn elem_math_grid_layout_trailing_operator() {
        assert_eq!(elem_math_grid("<math><mstack><mn>123</mn><msrow><mn>456</mn><mo>+</mo></msrow><msline/><mn>579</mn></mstack></math>"),
            "right/- place | msrow 1@2 2@1 3@0 _@operator | msrow 4@2 5@1 6@0 +@operator | msline | msrow 5@2 7@1 9@0 _@operator");
        assert_eq!(elem_math_grid("<math><mstack><mn>1.25</mn><msrow><mn>456</mn><mo>+</mo></msrow></mstack></math>"),
            "right/- place | msrow _@2 _@1 1@0 .@-1 2@-2 5@-3 | msrow 4@2 5@1 6@0 +@-1 _@-2 _@-3");
        assert_eq!(elem_math_grid("<math><mstack><mn>123</mn><msrow><mn>12</mn><none/></msrow></mstack></math>"),
            "right/- place | msrow 1@2 2@1 3@0 _@-1 | msrow _@2 1@1 2@0 _@-1");
        assert_eq!(elem_math_grid("<math><mstack><mn>123</mn><msrow position='1'><mn>12</mn></msrow></mstack></math>"),
            "right/- place | msrow 1@2 2@1 3@0 | msrow 1@2 2@1 _@0");
    }

    /// In the US style of long division, the result is drawn as a row of the stack, so it is a row of the grid (an `mn` is split
    /// into cells like the dividend) and it is padded like the other rows.
    /// A style that puts the result beside the divisor doesn't line it up with the grid.
    #[test]
    fn elem_math_grid_layout_longdiv_result() {
        assert_eq!(elem_math_grid("<math><mlongdiv><mn>12</mn><mn>2.5</mn><mn>30</mn></mlongdiv></math>"),
            "right/- place | mn 12 | msrow _@1 2@0 .@-1 5@-2 | msrow 3@1 0@0 _@-1 _@-2");
        assert_eq!(elem_math_grid("<math><mlongdiv><mn>3</mn><msrow><mn>2.5</mn></msrow><mn>7.50</mn></mlongdiv></math>"),
            "right/- place | mn 3 | msrow 2@0 .@-1 5@-2 _@-3 | msrow 7@0 .@-1 5@-2 0@-3");
        // a result that ends left of the right edge of the grid is padded, so it is drawn in place without a position
        assert_eq!(elem_math_grid("<math><mlongdiv><mn>4</mn><mn>3</mn><mn>12.5</mn></mlongdiv></math>"),
            "right/- place | mn 4 | msrow _@1 3@0 _@-1 _@-2 | msrow 1@1 2@0 .@-1 5@-2");
        assert_eq!(elem_math_grid("<math><mlongdiv longdivstyle='stackedrightright'><mn>12</mn><mn>2.5</mn><mn>30</mn></mlongdiv></math>"),
            "right/- place | mn 12 | mn 2.5 | msrow 3@1 0@0");
    }

    /// A long division whose rows are padded with blanks instead of shifted (e.g., "-24" followed by a blank, which stands
    /// for the 0 of 240) draws the same with stackalign="right" as the shifted form does with "decimalpoint", so the columns
    /// are place values.
    #[test]
    fn elem_math_grid_padded_rows_are_place_values() {
        assert_eq!(elem_math_grid("<math><mlongdiv longdivstyle=':right=right' stackalign='right'><mn>12</mn><mn>23</mn>\
                <msrow><none/><mn>2</mn><mn>7</mn><mn>6</mn></msrow><msrow><mo>-</mo><mn>2</mn><mn>4</mn><none/></msrow><msline/>\
                <msrow><none/><none/><mn>3</mn><mn>6</mn></msrow></mlongdiv></math>"),
            "right/- place | mn 12 | mn 23 | msrow _@operator 2@2 7@1 6@0 | msrow -@operator 2@2 4@1 _@0 | msline | msrow _@operator _@2 3@1 6@0");
    }

    /// The grid can have 100 columns. Anything wider is an error: padding every row to a huge width used all of the memory.
    #[test]
    fn elem_math_width_is_limited() -> Result<()> {
        use crate::interface::{set_mathml, set_rules_dir};
        set_rules_dir(abs_rules_dir_path())?;
        let digits = |n: usize| format!("<mn>{}</mn>", "1".repeat(n));
        let position = |n: i64| format!("<mn>5</mn><msrow position='{n}'><mn>2</mn></msrow>");
        let shift = |n: i64| format!("<msgroup shift='{n}'><mn>5</mn><mn>2</mn><mn>3</mn></msgroup>");
        let line = |n: i64| format!("<mn>5</mn><msline length='{n}'/>");

        // the digit in position 99 is in the 100th column
        for ok in [digits(100), position(99), position(-99), shift(49), line(100)] {
            set_mathml(format!("<math><mstack>{ok}</mstack></math>"))?;
        }
        let mut too_wide = vec![digits(101), position(100), position(-100), shift(50), line(101)];
        for n in [1_000_000, i32::MAX as i64, i32::MIN as i64] {
            too_wide.extend([position(n), shift(n), line(n.abs())]);
        }
        for rows in too_wide {
            for mathml in [format!("<math><mstack>{rows}</mstack></math>"),
                           format!("<math><mlongdiv><mn>3</mn><mn>4</mn>{rows}</mlongdiv></math>")] {
                let error = set_mathml(&mathml).expect_err(&mathml);
                assert!(error.to_string().contains("more than 100 columns"), "{error} for {mathml}");
            }
        }
        return Ok( () );
    }

    /// The grid can have 100 rows, including lines and the rows in an `msgroup`. More than that is an error.
    #[test]
    fn elem_math_height_is_limited() -> Result<()> {
        use crate::interface::{set_mathml, set_rules_dir};
        set_rules_dir(abs_rules_dir_path())?;
        let numbers = |n: usize| "<mn>1</mn>".repeat(n);
        let with_line = |n: usize| format!("{}<msline/>", numbers(n - 1));
        let group = |n: usize| format!("<mn>1</mn><msgroup>{}</msgroup>", numbers(n - 1));

        for rows in [&numbers as &dyn Fn(usize) -> String, &with_line, &group] {
            // the first two children of an mlongdiv are the divisor and the result; here, neither is a row of the grid
            let mstack = |n: usize| format!("<math><mstack>{}</mstack></math>", rows(n));
            let mlongdiv = |n: usize| format!("<math><mlongdiv longdivstyle='stackedrightright'><mn>1</mn><mn>1</mn>{}</mlongdiv></math>", rows(n));
            for mathml in [&mstack as &dyn Fn(usize) -> String, &mlongdiv] {
                set_mathml(mathml(100))?;
                let error = set_mathml(mathml(101)).expect_err("101 rows");
                assert!(error.to_string().contains("more than 100 rows"), "{error}");
            }
        }
        return Ok( () );
    }

    /// All of the grids in an expression can have a total of 10,000 cells, including padding. More than that is an error.
    #[test]
    fn elem_math_cells_are_limited() -> Result<()> {
        use crate::interface::{set_mathml, set_rules_dir};
        set_rules_dir(abs_rules_dir_path())?;
        // only the first row has a digit in every column; the others are padded
        let mstack = |n: usize| format!("<mstack><mn>{}</mn>{}</mstack>", "1".repeat(n), "<mn>1</mn>".repeat(n - 1));
        let one_cell = "<mstack><mn>1</mn></mstack>";
        for stacks in [mstack(100), mstack(50).repeat(4)] {
            set_mathml(format!("<math>{stacks}</math>"))?;
            for mathml in [format!("<math>{stacks}{one_cell}</math>"), format!("<math><msqrt>{one_cell}</msqrt><mo>+</mo>{stacks}</math>")] {
                let error = set_mathml(mathml).expect_err("10,001 cells");
                assert!(error.to_string().contains("more than 10000 cells"), "{error}");
            }
        }
        return Ok( () );
    }

    /// The decimal point is MathML 4's `decimalcharacter` or MathML 3's `decimalpoint`, on the stack or inherited from an
    /// `mstyle` or `math`. With a comma as the decimal point, the commas line up.
    #[test]
    fn elem_math_grid_decimal_point_is_inherited() {
        let grid = "right/- place | msrow _@1 1@0 ,@-1 5@-2 _@-3 | msrow 1@1 2@0 ,@-1 2@-2 5@-3";
        assert_eq!(elem_math_grid("<math><mstyle decimalcharacter=','><mstack><mn>1,5</mn><mn>12,25</mn></mstack></mstyle></math>"), grid);
        assert_eq!(elem_math_grid("<math decimalpoint=','><mstack><mn>1,5</mn><mn>12,25</mn></mstack></math>"), grid);
        assert_eq!(elem_math_grid("<math><mstack decimalcharacter=','><mn>1,5</mn><mn>12,25</mn></mstack></math>"), grid);
    }

    /// A comma in a number is drawn in its own column, so the grid keeps it as a cell. The comma's column is the "separator"
    /// column, and it isn't counted, so the digit columns keep their place values (the 2 in 2,327 is in the thousands column, 3).
    /// When the decimal mark is a comma, a period in a number that has the decimal mark is a separator (e.g., 1.234,5).
    #[test]
    fn elem_math_grid_layout_keeps_commas() {
        assert_eq!(elem_math_grid("<math><mstack><mn>2,327</mn><msrow><mo>-</mo><mn>999</mn></msrow></mstack></math>"),
            "right/- place | msrow 2@3 ,@separator 3@2 2@1 7@0 | msrow _@3 -@separator 9@2 9@1 9@0");
        assert_eq!(elem_math_grid("<math><mstyle decimalpoint=','><mstack><mn>1.234,5</mn><mn>12,25</mn></mstack></mstyle></math>"),
            "right/- place | msrow 1@3 .@separator 2@2 3@1 4@0 ,@-1 5@-2 _@-3 | msrow _@3 _@separator _@2 1@1 2@0 ,@-1 2@-2 5@-3");
    }

    /// Which column a cell is in (`data-col`) is separate from what the column is called (`data-col-name`): in "2,327", the
    /// comma has a column of its own (so the 2 is in column 4), but the 2 is in the thousands column ("3").
    /// When the columns aren't place values, a cell has a column but its column doesn't have a name.
    #[test]
    fn elem_math_column_and_column_name() {
        fn columns(expr: &str) -> Vec<(String, String)> {
            crate::interface::set_rules_dir(abs_rules_dir_path()).unwrap();
            crate::interface::set_preference("Language", "en").unwrap();
            crate::speech::SPEECH_RULES.with(|rules| rules.borrow_mut().read_files()).unwrap();
            let package = parser::parse(expr).unwrap();
            let mathml = canonicalize(crate::interface::get_element(&package)).unwrap();
            let row = as_element(as_element(mathml.children()[0]).children()[0]);
            return row.children().iter().map(|&cell| as_element(cell))
                .map(|cell| (attr_or_dash(cell, DATA_COL_ATTR), attr_or_dash(cell, DATA_COL_NAME_ATTR)))
                .collect();
        }
        let pair = |col: &str, col_name: &str| (col.to_string(), col_name.to_string());
        assert_eq!(columns("<math><mstack><mn>2,327</mn><msrow><mo>+</mo><mn>45</mn></msrow></mstack></math>"),
                   vec![pair("4", "3"), pair("3", "separator"), pair("2", "2"), pair("1", "1"), pair("0", "0")]);
        // right-aligned numbers whose decimal points don't line up
        assert_eq!(columns("<math><mstack stackalign='right'><mn>1.5</mn><mn>2.25</mn></mstack></math>"),
                   vec![pair("3", "-"), pair("2", "-"), pair("1", "-"), pair("0", "-")]);
        // the fractions of mixed numbers are in the "fraction" column (where a decimal point would be)
        assert_eq!(columns("<math><mstack><msrow><mn>1</mn><mfrac><mn>7</mn><mn>8</mn></mfrac></msrow>\
                            <msrow><mo>+</mo><mn>6</mn><mfrac><mn>4</mn><mn>7</mn></mfrac></msrow></mstack></math>"),
                   vec![pair("1", "operator"), pair("0", "0"), pair("-1", "fraction")]);
        // a word (e.g., a unit) takes a column, so the columns aren't place values (Nemeth Code Example 25-7)
        assert_eq!(columns("<math><mstack><msrow><mn>3</mn><mtext>lb.</mtext></msrow>\
                            <msrow><mo>+</mo><mn>1</mn><mtext>lb.</mtext></msrow></mstack></math>"),
                   vec![pair("1", "-"), pair("0", "-"), pair("-1", "-")]);
        // ... but a word after the arrangement doesn't change that
        assert_eq!(columns("<math><mstack><mn>12</mn><msrow><mo>+</mo><mn>3</mn></msrow><msline/>\
                            <msrow><mn>15</mn><mo>=</mo><mtext>fifteen</mtext></msrow></mstack></math>"),
                   vec![pair("1", "1"), pair("0", "0"), pair("-1", "operator"), pair("-2", "-2")]);
    }

    /// Blank cells are marked with `data-blank`: "padding" for the cells that are added so every row has a cell in each
    /// column, "empty" for the others (however they are written). A space between blocks of digits isn't blank.
    /// A row that only has an operator has nothing in it, so it is blank too.
    #[test]
    fn elem_math_blank_cells() {
        crate::interface::set_rules_dir(abs_rules_dir_path()).unwrap();
        crate::interface::set_preference("Language", "en").unwrap();
        crate::speech::SPEECH_RULES.with(|rules| rules.borrow_mut().read_files()).unwrap();
        let expr = "<math><mstack><mn>2\u{A0}327</mn><msrow><mo>+</mo><none/><mtext>\u{A0}</mtext><mn>5</mn></msrow>\
                    <msrow><mo>+</mo></msrow></mstack></math>";
        let package = parser::parse(expr).unwrap();
        let mathml = canonicalize(crate::interface::get_element(&package)).unwrap();
        let rows: Vec<Element> = as_element(mathml.children()[0]).children().iter().map(|&row| as_element(row)).collect();
        let blanks = |row: Element| -> Vec<String> {
            return row.children().iter().map(|&cell| attr_or_dash(as_element(cell), DATA_BLANK_ATTR)).collect();
        };
        assert_eq!(blanks(rows[0]), vec!["-", "-", "-", "-", "-"]);        // 2 327: the space is a separator
        assert_eq!(blanks(rows[1]), vec!["padding", "-", "empty", "empty", "-"]);
        assert_eq!(attr_or_dash(rows[1], DATA_BLANK_ATTR), "-");
        assert_eq!(attr_or_dash(rows[2], DATA_BLANK_ATTR), "empty");
    }

    /// A space between blocks of digits (it is in the BlockSeparators pref) is a separator like a comma, but it is a `none`
    /// (a cell that is only a space isn't drawn). The number is still one number (data-number is on its last digit).
    #[test]
    fn elem_math_grid_layout_keeps_spaces() {
        assert_eq!(elem_math_grid("<math><mstack><mn>435\u{A0}639</mn><msrow><mo>+</mo><mn>2\u{A0}345</mn></msrow></mstack></math>"),
            "right/- place | msrow 4@5 3@4 5@3 _@separator 6@2 3@1 9@0 | msrow _@5 +@4 2@3 _@separator 3@2 4@1 5@0");
        let package = parser::parse("<math><mstack><mn>435\u{A0}639</mn></mstack></math>").unwrap();
        let mathml = canonicalize(crate::interface::get_element(&package)).unwrap();
        let row = as_element(as_element(mathml.children()[0]).children()[0]);
        let cells: Vec<Element> = row.children().iter().map(|&cell| as_element(cell)).collect();
        assert_eq!(name(cells[3]), "none");
        assert_eq!(cells[3].attribute_value("data-separator").as_deref(), Some("true"));
        assert_eq!(cells[6].attribute_value("data-number").as_deref(), Some("435639"));
    }

    /// A row without digits isn't padded (and the grid isn't padded out to it on the left). It gets the `position` that puts it in the
    /// same place measured from the right edge of the grid,
    /// including the shift from an `msgroup`.
    #[test]
    fn elem_math_grid_layout_row_without_digits() {
        assert_eq!(elem_math_grid("<math><mstack><mn>1.25</mn><msrow position='1'><mo>*</mo></msrow></mstack></math>"),
            "right/- place | msrow 1@0 .@-1 2@-2 5@-3 | msrow:p4 *");
        assert_eq!(elem_math_grid("<math><mstack><msgroup shift='1'><mn>12</mn><msrow><mo>*</mo></msrow></msgroup></mstack></math>"),
            "right/- place | msrow 1@1 2@0 | msrow:p1 *");
        // repeating decimal dots over the 1 and the 7
        assert_eq!(elem_math_grid("<math><mstack stackalign='right'><msrow><mo>.</mo><none/><none/><none/><none/><mo>.</mo></msrow><mn>0.142857</mn></mstack></math>"),
            "right/- place | msrow . _ _ _ _ . | msrow 0@0 .@-1 1@-2 4@-3 2@-4 8@-5 5@-6 7@-7");
    }

    /// There is a column for the decimal point between the ones and the tenths, even if there are no decimal points.
    #[test]
    fn elem_math_decimal_point_column() {
        let expr = "<math><mstack><mn>123</mn><msrow position='-2'><mn>9</mn></msrow></mstack></math>";
        let package = parser::parse(expr).unwrap();
        let mathml = canonicalize(crate::interface::get_element(&package)).unwrap();
        for row in as_element(mathml.children()[0]).children() {
            let columns = as_element(row).children().iter()
                .map(|&cell| col_label(as_element(cell)).unwrap())
                .collect::<Vec<String>>();
            assert_eq!(vec!["2", "1", "0", "-1", "-2"], columns);
        }
    }

    /// The mlongdiv dividend and the rows under it use the same digit grid as mstack. So does the result when it is drawn on top
    /// of the stack (as in this style). The divisor stays whole.
    #[test]
    fn elem_math_mlongdiv_dividend_is_grid() {
        use crate::interface::{get_element, trim_element};
        let expr = r#"<math><mlongdiv longdivstyle='lefttop'>
            <mn>3</mn>
            <mn>14</mn>
            <mn>42</mn>
            <msrow><mn>3</mn></msrow>
            <msline/>
            <msrow><mn>12</mn></msrow>
        </mlongdiv></math>"#;
        let package = parser::parse(expr).expect("parse");
        let mathml = get_element(&package);
        trim_element(mathml, false);
        let mathml = canonicalize(mathml).expect("canonicalize");
        let mlongdiv = as_element(mathml.children()[0]);
        assert_eq!(name(mlongdiv), "mlongdiv");
        let children = mathml_element_children(mlongdiv);
        let names: Vec<String> = children.iter().map(|c| name(*c).to_string()).collect();
        assert_eq!(names, vec!["mn", "msrow", "msrow", "msrow", "msline", "msrow"]);
        assert_eq!(as_text(children[0]), "3");
        assert!(col_label(children[0]).is_none());
        let result_digits: Vec<(String, Option<String>)> = children[1].children().iter().filter_map(|c| {
            let el = c.element()?;
            if name(el) != "mn" { return None; }
            return Some((as_text(el).trim().to_string(), col_label(el)));
        }).collect();
        assert_eq!(result_digits, vec![("1".to_string(), Some("1".to_string())), ("4".to_string(), Some("0".to_string()))]);
        let dividend_digits: Vec<(String, Option<String>)> = children[2].children().iter().filter_map(|c| {
            let el = c.element()?;
            if name(el) != "mn" { return None; }
            return Some((as_text(el).trim().to_string(), col_label(el)));
        }).collect();
        assert_eq!(dividend_digits, vec![
            ("4".to_string(), Some("1".to_string())),
            ("2".to_string(), Some("0".to_string())),
        ]);
    }

    #[test]
    fn canonical_same() -> Result<()> {
        let target_str = "<math><mrow><mo>-</mo><mi>a</mi></mrow></math>";
        are_strs_canonically_equal_result(target_str, target_str, &[])
    }

    /// Sets a preference and restores the previous value when dropped, including on panic.
    struct RestorePreference {
        name: &'static str,
        previous: String,
    }

    impl RestorePreference {
        fn set(name: &'static str, value: &str) -> Result<Self> {
            let previous = crate::interface::get_preference(name)?;
            crate::interface::set_preference(name, value)?;
            return Ok(RestorePreference { name, previous });
        }
    }

    impl Drop for RestorePreference {
        fn drop(&mut self) {
            let _ = crate::interface::set_preference(self.name, &self.previous);
            return;
        }
    }

    #[test]
    fn mstyle_split_function_preserves_content() -> Result<()> {
        // A style wrapper must preserve a split function name when its mi children merge.
        crate::interface::set_rules_dir(abs_rules_dir_path())?;
        let _restore_language = RestorePreference::set("Language", "ru")?;
        let canonical = crate::interface::set_mathml("<math><mi>a</mi><mo>=</mo><mstyle mathvariant='normal'><mi>R</mi><mi>e</mi></mstyle><mspace width='0.28em'/><mi>z</mi><mo>,</mo><mi>b</mi><mo>=</mo><mstyle mathvariant='normal'><mi>I</mi><mi>m</mi></mstyle><mspace width='0.28em'/><mi>z</mi></math>")?;
        assert!(canonical.contains(">Re</mi>"), "{canonical}");
        assert!(canonical.contains(">Im</mi>"), "{canonical}");
        return Ok(());
    }

    #[test]
    fn mpadded_split_function_preserves_content() -> Result<()> {
        // mpadded follows the same wrapper cleanup path; chemistry rollback must keep both names.
        crate::interface::set_rules_dir(abs_rules_dir_path())?;
        let _restore_language = RestorePreference::set("Language", "ru")?;
        let canonical = crate::interface::set_mathml("<math><mi>a</mi><mo>=</mo><mpadded><mi>R</mi><mi>e</mi></mpadded><mi>z</mi><mo>,</mo><mi>b</mi><mo>=</mo><mpadded><mi>I</mi><mi>m</mi></mpadded><mi>z</mi></math>")?;
        assert!(canonical.contains(">Re</mi>"), "{canonical}");
        assert!(canonical.contains(">Im</mi>"), "{canonical}");
        return Ok(());
    }

	#[test]
    fn plane1_common() -> Result<()> {
        let test_str = "<math>
				<mi mathvariant='normal'>sin</mi> <mo>,</mo>		<!-- shouldn't change -->
				<mi mathvariant='italic'>bB4</mi> <mo>,</mo>		<!-- shouldn't change -->
				<mi mathvariant='bold'>a</mi> <mo>,</mo>			<!-- single char id tests -->
				<mi mathvariant='bold'>Z</mi> <mo>,</mo>
				<mn mathvariant='bold'>19=&#x1D7D7;</mn> <mo>,</mo>	<!-- '=' and plane1 shouldn't change -->
				<mn mathvariant='double-struck'>024689</mn> <mo>,</mo>	<!-- '=' and plane1 shouldn't change -->
				<mi mathvariant='double-struck'>yzCHNPQRZ</mi> <mo>,</mo>
				<mi mathvariant='fraktur'>0yACHIRZ</mi> <mo>,</mo>	<!-- 0 stays as ASCII -->
				<mi mathvariant='bold-fraktur'>nC</mi> <mo>,</mo>
				<mi mathvariant='script'>ABEFHILMRegow</mi> <mo>,</mo>
				<msup>
					<mi mathvariant='bold-script'>fG</mi>
					<mo mathvariant='bold-script'>*</mo>				<!-- '*' shouldn't change -->
				</msup>
			</math>";
        let target_str = "<math>
			<mrow data-changed='added'>
				<mi mathvariant='normal'>sin</mi>
				<mo >,</mo>
				<mi mathvariant='italic'>bB4</mi>
				<mo>,</mo>
				<mi mathvariant='bold'>𝐚</mi>
				<mo>,</mo>
				<mi mathvariant='bold'>𝐙</mi>
				<mo>,</mo>
				<mn mathvariant='bold'>𝟏𝟗=𝟗</mn>
				<mo>,</mo>
				<mn mathvariant='double-struck'>𝟘𝟚𝟜𝟞𝟠𝟡</mn>
				<mo>,</mo>
				<mi mathvariant='double-struck'>𝕪𝕫ℂℍℕℙℚℝℤ</mi>
				<mo>,</mo>
				<mi mathvariant='fraktur'>0𝔶𝔄ℭℌℑℜℨ</mi>
				<mo>,</mo>
				<mi mathvariant='bold-fraktur'>𝖓𝕮</mi>
				<mo>,</mo>
				<mi mathvariant='script'>𝒜ℬℰℱℋℐℒℳℛℯℊℴ𝓌</mi>
				<mo>,</mo>
				<msup>
					<mi mathvariant='bold-script'>𝓯𝓖</mi>
					<mo mathvariant='bold-script'>*</mo>				<!-- '*' shouldn't change -->
				</msup>
			</mrow>
		</math>";
		are_strs_canonically_equal_result(test_str, target_str, &[])
	}
	
	#[test]
    fn plane1_font_styles() -> Result<()> {
        let test_str = "<math>
				<mi mathvariant='sans-serif'>aA09=</mi> <mo>,</mo>			<!-- '=' shouldn't change -->
				<mi mathvariant='bold-sans-serif'>zZ09</mi> <mo>,</mo>	
				<mi mathvariant='sans-serif-italic'>azAZ09</mi> <mo>,</mo>	<!-- italic digits don't exist: revert to sans-serif -->
				<mi mathvariant='sans-serif-bold-italic'>AZaz09</mi> <mo>,</mo>	<!--  italic digits don't exist: revert to just bold -->
				<mi mathvariant='monospace'>aA09</mi>
			</math>";
        let target_str = "<math>
				<mrow data-changed='added'>
					<mi mathvariant='sans-serif'>𝖺𝖠𝟢𝟫=</mi>
					<mo>,</mo>
					<mi mathvariant='bold-sans-serif'>𝘇𝗭𝟬𝟵</mi>
					<mo>,</mo>
					<mi mathvariant='sans-serif-italic'>𝘢𝘻𝘈𝘡𝟢𝟫</mi>
					<mo>,</mo>
					<mi mathvariant='sans-serif-bold-italic'>𝘼𝙕𝙖𝙯𝟬𝟵</mi>
					<mo>,</mo>
					<mi mathvariant='monospace'>𝚊𝙰𝟶𝟿</mi>
				</mrow>
			</math>";
		are_strs_canonically_equal_result(test_str, target_str, &[])
	}
	
	#[test]
    fn plane1_greek() -> Result<()> {
        let test_str = "<math>
				<mi mathvariant='normal'>ΑΩαω∇∂ϵ=</mi> <mo>,</mo>		<!-- shouldn't change -->
				<mi mathvariant='italic'>ϴΑΩαω∇∂ϵ</mi> <mo>,</mo>
				<mi mathvariant='bold'>ΑΩαωϝϜ</mi> <mo>,</mo>	
				<mi mathvariant='double-struck'>Σβ∇</mi> <mo>,</mo>		<!-- shouldn't change -->
				<mi mathvariant='fraktur'>ΞΦλϱ</mi> <mo>,</mo>			<!-- shouldn't change -->
				<mi mathvariant='bold-fraktur'>ψΓ</mi> <mo>,</mo>		<!-- map to bold -->
				<mi mathvariant='script'>μΨ</mi> <mo>,</mo>				<!-- shouldn't change -->
				<mi mathvariant='bold-script'>Σπ</mi>					<!-- map to bold -->
			</math>";
        let target_str = "<math>
				<mrow data-changed='added'>
					<mi mathvariant='normal'>ΑΩαω∇∂ϵ=</mi>
					<mo>,</mo>
					<mi mathvariant='italic'>𝛳𝛢𝛺𝛼𝜔𝛻𝜕𝜖</mi>
					<mo>,</mo>
					<mi mathvariant='bold'>𝚨𝛀𝛂𝛚𝟋𝟊</mi>
					<mo>,</mo>
					<mi mathvariant='double-struck'>Σβ∇</mi>
					<mo>,</mo>
					<mi mathvariant='fraktur'>ΞΦλϱ</mi>
					<mo>,</mo>
					<mi mathvariant='bold-fraktur'>𝛙𝚪</mi>
					<mo>,</mo>
					<mi mathvariant='script'>μΨ</mi>
					<mo>,</mo>
					<mi mathvariant='bold-script'>𝚺𝛑</mi>
				</mrow>
			</math>";
		are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
	fn greek_sum_in_munderover() -> Result<()> {
		let test_str = "<math>
			<munderover>
				<mrow><mi>Σ</mi></mrow>
				<mrow><mi>i</mi><mo>=</mo><mn>0</mn></mrow>
				<mi>n</mi>
			</munderover>
			<msub><mi>x</mi><mi>i</mi></msub>
		</math>";
		let target_str = "<math>
			<mrow data-changed='added'>
				<munderover>
					<mi>∑</mi>
					<mrow><mi>i</mi><mo>=</mo><mn>0</mn></mrow>
					<mi>n</mi>
				</munderover>
				<mo data-changed='added'>&#x2062;</mo>
				<msub><mi>x</mi><mi>i</mi></msub>
			</mrow>
		</math>";
		are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
	fn greek_product_in_msubsup() -> Result<()> {
		let test_str = "<math>
			<msubsup>
				<mrow><mi>Π</mi></mrow>
				<mrow><mi>i</mi><mo>=</mo><mn>0</mn></mrow>
				<mi>n</mi>
			</msubsup>
		</math>";
		let target_str = "<math>
			<msubsup>
				<mi>∏</mi>
				<mrow><mi>i</mi><mo>=</mo><mn>0</mn></mrow>
				<mi>n</mi>
			</msubsup>
		</math>";
		are_strs_canonically_equal_result(test_str, target_str, &[])
	}
	
	#[test]
    fn plane1_greek_font_styles() -> Result<()> {
        let test_str = "<math>
				<mi mathvariant='sans-serif'>ΑΩαω∇∂ϵ=</mi> <mo>,</mo>			<!-- '=' shouldn't change -->
				<mi mathvariant='bold-sans-serif'>ϴ0ΑΩαω∇∂ϵ</mi> <mo>,</mo>	
				<mi mathvariant='sans-serif-italic'>aΑΩαω∇∂ϵ</mi> <mo>,</mo>	<!-- italic digits don't exist: revert to sans-serif -->
				<mi mathvariant='sans-serif-bold-italic'>ZΑΩαωϰϕϱϖ</mi> <mo>,</mo>	<!--  italic digits don't exist: revert to just bold -->
				<mi mathvariant='monospace'>zΑΩαω∇∂</mi>
			</math>";
        let target_str = "<math>
				<mrow data-changed='added'>
					<mi mathvariant='sans-serif'>ΑΩαω∇∂ϵ=</mi>
					<mo>,</mo>
					<mi mathvariant='bold-sans-serif'>𝝧𝟬𝝖𝝮𝝰𝞈𝝯𝞉𝞊</mi>
					<mo>,</mo>
					<mi mathvariant='sans-serif-italic'>𝘢ΑΩαω∇∂ϵ</mi>
					<mo>,</mo>
					<mi mathvariant='sans-serif-bold-italic'>𝙕𝞐𝞨𝞪𝟂𝟆𝟇𝟈𝟉</mi>
					<mo>,</mo>
					<mi mathvariant='monospace'>𝚣ΑΩαω∇∂</mi>
				</mrow>
			</math>";
		are_strs_canonically_equal_result(test_str, target_str, &[])
	}

    #[test]
    fn short_and_long_dash() -> Result<()> {
        let test_str = "<math><mi>x</mi> <mo>=</mo> <mi>--</mi><mo>+</mo><mtext>----</mtext></math>";
        let target_str = "<math>
			<mrow data-changed='added'>
			<mi>x</mi>
			<mo>=</mo>
			<mrow data-changed='added'>
				<mi>—</mi>
				<mo>+</mo>
				<mtext>―</mtext>
			</mrow>
			</mrow>
		</math>";
		are_strs_canonically_equal_result(test_str, target_str, &[])
    }

    #[test]
    fn illegal_mathml_element() {
		use crate::interface::*;
        let test_str = "<math><foo><mi>f</mi></foo></math>";
        let package1 = &parser::parse(test_str).expect("Failed to parse test input");
		let mathml = get_element(package1);
		trim_element(mathml, false);
		assert!(canonicalize(mathml).is_err());
    }

    #[test]
    fn illegal_mtd_element() {
		use crate::interface::*;
        let test_str = "<math>
			<mtable>
				<mtr>
					<mtd>
					<mtext></mtext>
					</mtd>
					<mrow>
					<mi>E</mi>
					<mo>=</mo>
					<mrow>
					<mtd>
						<mi>m</mi>
						<mo>⁢<!--INVISIBLE TIMES--></mo>
						<msup>
						<mi>c</mi>
						<mn>2</mn>
						</msup>
						</mtd></mrow>
					</mrow>
					
				</mtr>
			</mtable>
		</math>";
        let package1 = &parser::parse(test_str).expect("Failed to parse test input");
		let mathml = get_element(package1);
		trim_element(mathml, false);
		assert!(canonicalize(mathml).is_err());
    }


    #[test]
    fn a_to_mrow() -> Result<()> {
        let test_str = "<math>
			<a href='https://www.example.com'>
				<mo>(</mo>
				<a href='#its_relative'>
					<mi>x</mi>
					<mo>,</mo>
					<mi>y</mi>
				</a>
				<mo>)</mo>
			</a>
			</math>
";
        let target_str = " <math>
			<mrow href='https://www.example.com'>
				<mo>(</mo>
				<mrow href='#its_relative'>
				<mi>x</mi>
				<mo>,</mo>
				<mi>y</mi>
				</mrow>
				<mo>)</mo>
			</mrow>
		</math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
    }

    #[test]
    fn mfenced_no_children() -> Result<()> {
        let test_str = "<math><mi>f</mi><mfenced><mrow/></mfenced></math>";
        let target_str = "<math>
			<mrow data-changed='added'>
				<mi>f</mi>
				<mo data-changed='added'>&#x2061;</mo>
				<mrow>
					<mo data-changed='from_mfenced'>(</mo>
					<mo data-changed='from_mfenced'>)</mo>
				</mrow>
			</mrow>
		</math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
    }

    #[test]
    fn mfenced_one_child() -> Result<()> {
        let test_str = "<math><mi>f</mi><mfenced open='[' close=']'><mi>x</mi></mfenced></math>";
        let target_str = " <math>
			<mrow data-changed='added'>
			<mi>f</mi>
			<mo data-changed='added'>&#x2061;</mo>
			<mrow>
				<mo data-changed='from_mfenced'>[</mo>
				<mi>x</mi>
				<mo data-changed='from_mfenced'>]</mo>
			</mrow>
			</mrow>
		</math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
    }

    #[test]
    fn mfenced_no_attrs() -> Result<()> {
        let test_str = "<math><mi>f</mi><mfenced><mrow><mi>x</mi><mo>,</mo><mi>y</mi><mo>,</mo><mi>z</mi></mrow></mfenced></math>";
        let target_str = " <math>
			<mrow data-changed='added'>
			<mi>f</mi>
			<mo data-changed='added'>&#x2061;</mo>
			<mrow>
				<mo data-changed='from_mfenced'>(</mo>
				<mrow>
				<mi>x</mi>
				<mo>,</mo>
				<mi>y</mi>
				<mo>,</mo>
				<mi>z</mi>
				</mrow>
				<mo data-changed='from_mfenced'>)</mo>
			</mrow>
			</mrow>
		</math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
    }

    #[test]
    fn mfenced_with_separators() -> Result<()> {
        let test_str = "<math><mi>f</mi><mfenced separators=',;'><mi>x</mi><mi>y</mi><mi>z</mi><mi>a</mi></mfenced></math>";
        let target_str = "<math>
			<mrow data-changed='added'>
			<mi>f</mi>
			<mo data-changed='added'>&#x2061;</mo>
			<mrow>
				<mo data-changed='from_mfenced'>(</mo>
				<mrow data-changed='added'>
				<mrow data-changed='added'>
					<mi>x</mi>
					<mo data-changed='from_mfenced'>,</mo>
					<mi>y</mi>
				</mrow>
				<mo data-changed='from_mfenced'>;</mo>
				<mi>z</mi>
				<mo data-changed='from_mfenced'>;</mo>
				<mi>a</mi>
				</mrow>
				<mo data-changed='from_mfenced'>)</mo>
			</mrow>
			</mrow>
		</math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
    }

    #[test]
    fn mfenced_empty_separators() -> Result<()> {
        let test_str = "<math><mfenced separators=''><mn>5</mn><mo>+</mo><mn>3</mn></mfenced></math>";
        let target_str = "<math>
			<mrow>
				<mo data-changed='from_mfenced'>(</mo>
				<mrow data-changed='added'>
					<mn>5</mn>
					<mo>+</mo>
					<mn>3</mn>
				</mrow>
				<mo data-changed='from_mfenced'>)</mo>
			</mrow>
		</math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
    }

    #[test]
    fn mfenced_repeat_last_separator() -> Result<()> {
        let test_str = "<math><mfenced separators=';'><mi>x</mi><mi>y</mi><mi>z</mi></mfenced></math>";
        let target_str = "<math>
			<mrow>
				<mo data-changed='from_mfenced'>(</mo>
				<mrow data-changed='added'>
					<mi>x</mi>
					<mo data-changed='from_mfenced'>;</mo>
					<mi>y</mi>
					<mo data-changed='from_mfenced'>;</mo>
					<mi>z</mi>
				</mrow>
				<mo data-changed='from_mfenced'>)</mo>
			</mrow>
		</math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
    }

    #[test]
    fn mfenced_separators_with_whitespace() -> Result<()> {
        let test_str = "<math><mfenced separators='; ,'><mi>x</mi><mi>y</mi><mi>z</mi></mfenced></math>";
        let target_str = "<math>
			<mrow>
				<mo data-changed='from_mfenced'>(</mo>
				<mrow data-changed='added'>
					<mi>x</mi>
					<mo data-changed='from_mfenced'>;</mo>
					<mrow data-changed='added'>
						<mi>y</mi>
						<mo data-changed='from_mfenced'>,</mo>
						<mi>z</mi>
					</mrow>
				</mrow>
				<mo data-changed='from_mfenced'>)</mo>
			</mrow>
		</math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
    }

    #[test]
    fn mfenced_too_many_separators() -> Result<()> {
        let test_str = "<math><mfenced separators=';,'><mi>x</mi><mi>y</mi></mfenced></math>";
        let target_str = "<math>
			<mrow>
				<mo data-changed='from_mfenced'>(</mo>
				<mrow data-changed='added'>
					<mi>x</mi>
					<mo data-changed='from_mfenced'>;</mo>
					<mi>y</mi>
				</mrow>
				<mo data-changed='from_mfenced'>)</mo>
			</mrow>
		</math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
    }

    #[test]
    fn mfenced_default_separator() -> Result<()> {
        let test_str = "<math><mfenced><mi>x</mi><mi>y</mi></mfenced></math>";
        let target_str = "<math>
			<mrow>
				<mo data-changed='from_mfenced'>(</mo>
				<mrow data-changed='added'>
					<mi>x</mi>
					<mo data-changed='from_mfenced'>,</mo>
					<mi>y</mi>
				</mrow>
				<mo data-changed='from_mfenced'>)</mo>
			</mrow>
		</math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
    }

    #[test]
    fn mfenced_whitespace_only_separators() -> Result<()> {
        let test_str = "<math><mfenced separators=' '><mn>5</mn><mo>+</mo><mn>3</mn></mfenced></math>";
        let target_str = "<math>
			<mrow>
				<mo data-changed='from_mfenced'>(</mo>
				<mrow data-changed='added'>
					<mn>5</mn>
					<mo>+</mo>
					<mn>3</mn>
				</mrow>
				<mo data-changed='from_mfenced'>)</mo>
			</mrow>
		</math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
    }

    #[test]
    fn canonical_one_element_mrow_around_mrow() -> Result<()> {
        let test_str = "<math><mrow><mrow><mo>-</mo><mi>a</mi></mrow></mrow></math>";
        let target_str = "<math><mrow><mo>-</mo><mi>a</mi></mrow></math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
    }

    #[test]
    fn canonical_mtext_in_mtd_477() -> Result<()> {
		// make sure mtext doesn't go away
        let test_str = r#"<math>
			<mtable>
				<mtr>
					<mtd>
						<mstyle scriptlevel="0">
							<mspace width="2em"/>
						</mstyle>
						<mstyle scriptlevel="0">
							<mspace width="1em"/>
						</mstyle>
					</mtd>
				</mtr>
			</mtable>
		</math>"#;
        let target_str = r#"   <math>
			<mtable>
				<mtr>
				<mtd>
					<mtext data-width='1' data-following-space-width='4' scriptlevel='0' data-changed='added'> </mtext>
				</mtd>
				</mtr>
			</mtable>
		</math>"#;
        are_strs_canonically_equal_result(test_str, target_str, &[])
    }

    #[test]
    fn canonical_mtext_in_mtr() -> Result<()> {
		// make sure mtext doesn't go away
        let test_str = "<math> <mtable> <mtr> <mtext> </mtext> </mtr> <mtr> <mtext> </mtext> </mtr> </mtable> </math>";
        let target_str = "   <math>
			<mtable>
				<mtr>
					<mtext data-changed='empty_content' data-width='0' data-empty-in-2D='true'> </mtext>
				</mtr>
				<mtr>
					<mtext data-changed='empty_content' data-width='0' data-empty-in-2D='true'> </mtext>
				</mtr>
			</mtable>
		</math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
    }

    #[test]
    fn canonical_mtext_in_mtable() -> Result<()> {
		// make sure mtext doesn't go away
        let test_str = r"<math> <mtable> <mtr> <mtd> <mi>L</mi> </mtd> <mtd> <mrow> <mi>&lt;mi/&gt;</mi> <mo>=</mo> 
		        <mrow> <mo>[</mo> <mtable> <mtext> </mtext> </mtable> <mo>]</mo> </mrow> </mrow> </mtd> </mtr> </mtable> </math>";
        let target_str = r"<math>
			<mtable>
			<mtr>
				<mtd>
				<mi>L</mi>
				</mtd>
				<mtd>
				<mrow>
					<mi>&lt;mi/&gt;</mi>
					<mo>=</mo>
					<mrow>
					<mo>[</mo>
					<mtable>
						<mtext data-changed='empty_content' data-width='0' data-empty-in-2D='true'> </mtext>
					</mtable>
					<mo>]</mo>
					</mrow>
				</mrow>
				</mtd>
			</mtr>
			</mtable>
		</math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
    }

    #[test]
    fn mrow_with_intent_and_single_child() -> Result<()> {
		use crate::interface::*;
		use sxd_document_no_unsafe::parser;
		use crate::canonicalize::canonicalize;
		// this forces initialization
		crate::interface::set_rules_dir(abs_rules_dir_path()).unwrap();
		crate::speech::SPEECH_RULES.with(|_| true);

		// we don't want to remove the mrow because the intent on the mi would reference itself
        let test = "<math><mrow intent='log($x)'><mi arg='x'>X</mi></mrow></math>";	

		let package1 = &parser::parse(test).expect("Failed to parse test input");
		let mathml = get_element(package1);
		trim_element(mathml, false);
		let mathml_test = canonicalize(mathml).unwrap();
		let first_child = as_element( mathml_test.children()[0] );
		assert_eq!(name(first_child), "mrow");
		assert_eq!(first_child.children().len(), 1);
		let mi = as_element(first_child.children()[0]);
		assert_eq!(name(mi), "mi");
		Ok(())
    }

    /// The first parse makes "b =" an mrow, so the empty base of the arrow follows an operand and becomes an operator.
    /// It isn't chemistry, so that mrow is removed before the second parse, and the base must be an operand again (this was a crash).
    #[test]
    fn empty_base_after_removed_mrow() -> Result<()> {
        let target_str = "<math><mrow data-changed='added'>
				<mi>b</mi><mo>=</mo>
				<mrow data-changed='added'>
					<mover><mtext data-changed='empty_content' data-width='0' data-empty-in-2D='true'>&#xA0;</mtext><mo>→</mo></mover>
					<mo data-changed='added'>&#x2062;</mo>
					<mi>a</mi>
				</mrow>
			</mrow></math>";
        are_strs_canonically_equal_result("<math><mi>b</mi><mo>=</mo><mover><mrow/><mo>→</mo></mover><mi>a</mi></math>", target_str, &[])?;
        return are_strs_canonically_equal_result(
            "<math><mstyle><mi>b</mi><mo>=</mo></mstyle><mover><mrow/><mo>→</mo></mover><mi>a</mi></math>", target_str, &[]);
    }

    /// "||" becomes "‖", but not if each "|" is a script or part of a fraction: that removed a required child (a crash).
    #[test]
    fn vertical_bars_not_merged_outside_row() -> Result<()> {
        for test_str in [
            "<math><msubsup><mi>x</mi><mo>|</mo><mo>|</mo></msubsup></math>",
            "<math><mfrac><mo>|</mo><mo>|</mo></mfrac></math>",
            "<math><mmultiscripts><mi>x</mi><mo>|</mo><mo>|</mo><mprescripts/><mo>|</mo><mo>|</mo></mmultiscripts></math>",
        ] {
            are_strs_canonically_equal_result(test_str, test_str, &[])?;
        }
        return Ok(());
    }

    /// "arc" and a trig name are only merged if they are next to each other in a row. In a script or fraction, this was a crash.
    #[test]
    fn arc_trig_not_merged_outside_row() -> Result<()> {
        for test_str in [
            "<math><msup><mi>arc</mi><mi>sin</mi></msup></math>",
            "<math><mfrac><mi>arc</mi><mi>sin</mi></mfrac></math>",
        ] {
            are_strs_canonically_equal_result(test_str, test_str, &[])?;
        }
        return are_strs_canonically_equal_result("<math><msqrt><mi>arc</mi><mi>sin</mi></msqrt></math>",
                                                 "<math><msqrt><mi>arcsin</mi></msqrt></math>", &[]);
    }

    /// Two scripts that are both in an mstyle must stay two scripts. With the empty scripts, this was a crash;
    /// without them, the scripts were lost. The result is the same as without the mstyles.
    #[test]
    fn mstyle_scripts_not_merged() -> Result<()> {
        let target_str = "<math><mmultiscripts data-chem-formula='6'>
				<mi data-chem-element='1'>C</mi><mprescripts/><mn>6</mn><mn>12</mn>
			</mmultiscripts></math>";
        are_strs_canonically_equal_result("<math><mmultiscripts><mi>C</mi><mprescripts/><mn>6</mn><mn>12</mn></mmultiscripts></math>",
                                          target_str, &[])?;
        for empty_scripts in ["<none/><none/>", ""] {
            let test_str = format!("<math><mmultiscripts><mi>C</mi>{empty_scripts}<mprescripts/>
					<mstyle><mn>6</mn></mstyle><mstyle><mn>12</mn></mstyle>
				</mmultiscripts></math>");
            are_strs_canonically_equal_result(&test_str, target_str, &[])?;
        }
        return Ok(());
    }

    /// Adjacent mstyles are only merged if their attributes are the same. If one had more attributes than the other,
    /// they were merged and the extra attributes (e.g., bold or an id) were lost.
    #[test]
    fn mstyles_with_different_attrs_not_merged() -> Result<()> {
        for (attrs1, attrs2) in [
            ("", "mathvariant='bold'"),
            ("mathvariant='bold'", ""),
            ("mathcolor='red'", "mathcolor='red' mathvariant='bold'"),
            ("mathcolor='red'", "mathcolor='blue'"),
            ("", "id='k'"),
        ] {
            let test_str = format!("<math><mstyle {attrs1}><mi>a</mi></mstyle><mstyle {attrs2}><mi>b</mi></mstyle></math>");
            let target_str = format!("<math><mrow data-changed='added'><mi {attrs1}>{}</mi><mo data-changed='added'>&#x2062;</mo><mi {attrs2}>{}</mi></mrow></math>",
                                     if attrs1.contains("bold") {"𝐚"} else {"a"}, if attrs2.contains("bold") {"𝐛"} else {"b"});
            are_strs_canonically_equal_result(&test_str, &target_str, &[])?;
        }
        // the same attributes in a different order are still merged
        return are_strs_canonically_equal_result(
            "<math><mstyle mathcolor='red' mathsize='big'><mn>1</mn></mstyle><mstyle mathsize='big' mathcolor='red'><mo>.</mo><mn>5</mn></mstyle></math>",
            "<math><mn mathcolor='red' mathsize='big' data-changed='added'>1.5</mn></math>", &[]);
    }

    /// mstyles with more than 25 attributes are not merged, even if they are the same: comparing them could be used for a DOS attack.
    #[test]
    fn mstyles_with_many_attrs_not_merged() -> Result<()> {
        crate::interface::set_rules_dir(crate::abs_rules_dir_path())?;
        for (n_attrs, n_elements) in [(25, 1), (26, 2)] {
            let attrs = (0..n_attrs).map(|i| format!("data-a{i}='x'")).collect::<Vec<_>>().join(" ");
            let test_str = format!("<math><mstyle {attrs}><mi>x</mi></mstyle><mstyle {attrs}><mi>y</mi></mstyle></math>");
            let canonical = crate::interface::set_mathml(&test_str)?;
            assert_eq!(canonical.matches("data-a0='x'").count(), n_elements, "{canonical}");
        }
        return Ok(());
    }

    /// An intent is for one element, so two mstyles that have the same intent are still two things. One of them was lost.
    #[test]
    fn mstyles_with_intent_not_merged() -> Result<()> {
        crate::interface::set_rules_dir(crate::abs_rules_dir_path())?;
        for (intent, arg) in [("foo", ""), ("foo($x)", "arg='x'")] {
            let test_str = format!("<math><mstyle intent='{intent}'><mi {arg}>a</mi></mstyle><mstyle intent='{intent}'><mi {arg}>b</mi></mstyle></math>");
            let canonical = crate::interface::set_mathml(&test_str)?;
            assert_eq!(canonical.matches("intent=").count(), 2, "{canonical}");
        }
        let canonical = crate::interface::set_mathml("<math><mrow intent='foo($x)'><mstyle arg='x'><mi>a</mi></mstyle><mstyle arg='x'><mi>b</mi></mstyle></mrow></math>")?;
        assert_eq!(canonical.matches("arg=").count(), 2, "{canonical}");
        return Ok(());
    }

    /// An mmultiscripts with only a base is the same as the base. If the base looked like chemistry, this was a crash.
    #[test]
    fn mmultiscripts_with_only_base() -> Result<()> {
        are_strs_canonically_equal_result("<math><mmultiscripts><mi>x</mi></mmultiscripts></math>", "<math><mi>x</mi></math>", &[])?;
        let target_str = "<math><mrow data-chem-formula='7'>
				<mi data-chem-element='3'>Na</mi><mo data-changed='added' data-chem-formula-op='0'>&#x2063;</mo>
				<mi data-split='true' data-chem-element='3'>Cl</mi>
			</mrow></math>";
        are_strs_canonically_equal_result("<math><mmultiscripts><mi>NaCl</mi></mmultiscripts></math>", target_str, &[])?;
        let test_str = "<math><mmultiscripts intent='salt'><mi>NaCl</mi></mmultiscripts></math>";
        return are_strs_canonically_equal_result(test_str, test_str, &[]);
    }

    /// The check for mhchem's empty base looked for the contents of an mpadded that was empty (this was a crash).
    #[test]
    fn empty_mpadded_in_base() -> Result<()> {
        let test_str = "<math><msup><mrow><mrow><mpadded width='0'/></mrow></mrow><mn>2</mn></msup></math>";
        let target_str = "<math><msup><mtext data-added='missing-content' data-width='0.700'>&#xA0;</mtext><mn>2</mn></msup></math>";
        return are_strs_canonically_equal_result(test_str, target_str, &[]);
    }

    /// An empty table in the base of a script isn't chemistry (looking for its rows was a crash).
    #[test]
    fn empty_table_in_base() -> Result<()> {
        let target_str = "<math><msup>
				<mtable><mtext data-added='missing-content' data-width='0.700' data-empty-in-2D='true'>&#xA0;</mtext></mtable>
				<mn>2</mn>
			</msup></math>";
        return are_strs_canonically_equal_result("<math><msup><mtable/><mn>2</mn></msup></math>", target_str, &[]);
    }

    /// An annotation is only used as the presentation MathML if it has exactly one element in it (otherwise, this was a crash).
    #[test]
    fn unusable_presentation_annotation() -> Result<()> {
        for annotation in [
            "<annotation-xml encoding='MathML-Presentation'><mi>y</mi><mo>+</mo><mn>1</mn></annotation-xml>",
            "<annotation-xml encoding='MathML-Presentation'></annotation-xml>",
            "<annotation encoding='MathML-Presentation'>y</annotation>",
        ] {
            let test = parser::parse(&format!("<math><semantics><mi>x</mi>{annotation}</semantics></math>"))?;
            let mathml = canonicalize(crate::interface::get_element(&test))?;
            let presentation = as_element(mathml.children()[0]);
            assert_eq!((as_str!(name(presentation)), as_str!(as_text(presentation))), ("mi", "x"), "{annotation}");
        }
        return Ok(());
    }

    /// When all of the children of an mrow are removed, the mrow is treated like one that was empty to begin with.
    /// In a place where a child is required, it becomes a placeholder (this was a crash).
    #[test]
    fn mrow_children_all_removed_from_base() -> Result<()> {
        let test_str = "<math><msup><mrow><mi/><mi/></mrow><mn>2</mn></msup></math>";
        let target_str = "<math><msup>
				<mtext data-changed='empty_content' data-width='0'>&#xA0;</mtext>
				<mn>2</mn>
			</msup></math>";
        return are_strs_canonically_equal_result(test_str, target_str, &[]);
    }

    /// MathJax's output for "T_{\phantom{i}\phantom{j}}^{ij}" (this was a crash): there is nothing left in the subscript.
    #[test]
    fn mrow_children_all_removed_from_subscript() -> Result<()> {
        let test_str = "<math><msubsup><mi>T</mi>
				<mrow><mrow><mphantom><mi>i</mi></mphantom></mrow><mrow><mphantom><mi>j</mi></mphantom></mrow></mrow>
				<mrow><mi>i</mi><mi>j</mi></mrow>
			</msubsup></math>";
        let target_str = "<math><msup><mi>T</mi>
				<mrow><mi>i</mi><mo data-changed='added'>&#x2062;</mo><mi>j</mi></mrow>
			</msup></math>";
        return are_strs_canonically_equal_result(test_str, target_str, &[]);
    }

    /// In a row, an mrow whose children are all removed is removed too (these were crashes when looking for function calls).
    #[test]
    fn mrow_children_all_removed_in_row() -> Result<()> {
        are_strs_canonically_equal_result("<math><mi>x</mi><mrow><mrow></mrow><mrow></mrow></mrow></math>",
										  "<math><mi>x</mi></math>", &[])?;
        let test_str = "<math><mi>a</mi><mo>(</mo><mi>x</mi><mrow><mi/><mi/></mrow><mo>)</mo></math>";
        let target_str = "<math><mrow data-changed='added'>
				<mi>a</mi><mo data-changed='added'>&#x2061;</mo>
				<mrow data-changed='added'><mo>(</mo><mi>x</mi><mo>)</mo></mrow>
			</mrow></math>";
        return are_strs_canonically_equal_result(test_str, target_str, &[]);
    }

    /// An mrow with an intent is kept when its children are all removed, and it gets some content (this was a crash).
    #[test]
    fn mrow_with_intent_children_all_removed() -> Result<()> {
        let test_str = "<math><mi>x</mi><mrow intent='blank'><mphantom><mi>y</mi></mphantom></mrow></math>";
        let target_str = "<math><mrow data-changed='added'>
				<mi>x</mi><mo data-changed='added'>&#x2062;</mo>
				<mrow intent='blank'><mtext data-added='missing-content' data-width='0'>&#xA0;</mtext></mrow>
			</mrow></math>";
        return are_strs_canonically_equal_result(test_str, target_str, &[]);
    }

    /// Something under an empty base is added to the row without an operator. An unmatched ")" after it was a crash.
    /// The row before the ")" must be its own mrow, the same as in "a+b)".
    #[test]
    fn unmatched_right_fence_after_empty_base() -> Result<()> {
        let test_str = "<math><mi>a</mi><munder><mrow/><mi>x</mi></munder><mo>)</mo></math>";
        let target_str = "<math><mrow data-changed='added'>
				<mrow data-changed='added'>
					<mi>a</mi>
					<munder>
						<mo data-changed='empty_content' data-width='0' data-empty-in-2D='true' data-function-likelihood='false'>&#xA0;</mo>
						<mi>x</mi>
					</munder>
				</mrow>
				<mo>)</mo>
			</mrow></math>";
        return are_strs_canonically_equal_result(test_str, target_str, &[]);
    }

    /// The same as `unmatched_right_fence_after_empty_base`, but there is more after the fence. All of it must be kept.
    #[test]
    fn unmatched_right_fence_in_middle_after_empty_base() -> Result<()> {
        let test_str = "<math><mi>a</mi><mover><mrow/><mi>x</mi></mover><mo>]</mo><mo>+</mo><mi>b</mi></math>";
        let target_str = "<math><mrow data-changed='added'>
				<mrow data-changed='added'>
					<mrow data-changed='added'>
						<mi>a</mi>
						<mover>
							<mo data-changed='empty_content' data-width='0' data-empty-in-2D='true' data-function-likelihood='false'>&#xA0;</mo>
							<mi>x</mi>
						</mover>
					</mrow>
					<mo>]</mo>
				</mrow>
				<mo>+</mo>
				<mi>b</mi>
			</mrow></math>";
        return are_strs_canonically_equal_result(test_str, target_str, &[]);
    }

    #[test]
    fn empty_mrow_with_intent() -> Result<()> {
		// we don't want to remove the mrow because the intent on the mi would reference itself
		use crate::interface::*;
		use sxd_document_no_unsafe::parser;
		use crate::canonicalize::canonicalize;
		// this forces initialization
		crate::interface::set_rules_dir(abs_rules_dir_path()).unwrap();
		crate::speech::SPEECH_RULES.with(|_| true);

		// we don't want to remove the mrow because the intent needs to stick around
        let test = "<math><mrow intent='log(x)'/></math>";

		let package1 = &parser::parse(test).expect("Failed to parse test input");
		let mathml = get_element(package1);
		trim_element(mathml, false);
		let mathml_test = canonicalize(mathml).unwrap();
		let first_child = as_element( mathml_test.children()[0] );
		assert_eq!(name(first_child), "mrow");
		assert_eq!(first_child.children().len(), 1);
		let mtext = as_element(first_child.children()[0]);
		assert_eq!(name(mtext), "mtext");
		Ok(())
    }

    #[test]
    fn mn_with_negative_sign() -> Result<()> {
        let test_str = "<math><mfrac>
				<mrow><mn>-1</mn></mrow>
				<mn>−987</mn>
				</mfrac></math>";
        let target_str = "<math><mfrac>
			<mrow data-changed='added'><mo>-</mo><mn>1</mn></mrow>
			<mrow data-changed='added'><mo>-</mo><mn>987</mn></mrow>
			</mfrac></math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
    }

    #[test]
    fn mn_with_degree_sign() -> Result<()> {
        let test_str = "<math> <mrow> <mi>cos</mi> <mo>⁡</mo> <mrow> <mo>(</mo> <mn>150°</mn> <mo>)</mo> </mrow> </mrow> </math>";
        let target_str = "<math>
			<mrow>
				<mi>cos</mi> <mo>&#x2061;</mo>
				<mrow>
					<mo>(</mo>
					<msup data-changed='added'> <mn>150</mn> <mo>°</mo> </msup>
					<mo>)</mo>
				</mrow>
			</mrow>
		</math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
    }

    #[test]
    fn canonical_one_element_mrow_around_mo() -> Result<()> {
        let test_str = "<math><mrow><mrow><mo>-</mo></mrow><mi>a</mi></mrow></math>";
        let target_str = "<math><mrow><mo>-</mo><mi>a</mi></mrow></math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
    }

    #[test]
    fn canonical_flat_to_times_and_plus() -> Result<()> {
        let test_str = "<math><mi>c</mi><mo>+</mo><mi>x</mi><mi>y</mi></math>";
        let target_str = "<math>
		<mrow data-changed='added'><mi>c</mi><mo>+</mo>
		  <mrow data-changed='added'><mi>x</mi><mo data-changed='added'>&#x2062;</mo><mi>y</mi></mrow>
		</mrow></math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
    }

    #[test]
    fn canonical_prefix_and_infix() -> Result<()> {
        let test_str = "<math><mrow><mo>-</mo><mi>a</mi><mo>-</mo><mi>b</mi></mrow></math>";
        let target_str = "<math>
		<mrow>
		  <mrow data-changed='added'>
			<mo>-</mo>
			<mi>a</mi>
		  </mrow>
		  <mo>-</mo>
		  <mi>b</mi>
		</mrow>
	   </math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
    }


    #[test]
    fn canonical_prefix_implied_times_prefix() -> Result<()> {
        let test_str = "<math><mrow><mo>∂</mo><mi>x</mi><mo>∂</mo><mi>y</mi></mrow></math>";
        let target_str = "<math>
			<mrow>
			<mrow data-changed='added'><mo>∂</mo><mi>x</mi></mrow>
			<mo data-changed='added'>&#x2062;</mo>
			<mrow data-changed='added'><mo>∂</mo><mi>y</mi></mrow>
			</mrow>
		</math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
    }

    #[test]
    fn function_with_single_arg() -> Result<()> {
        let test_str = "<math><mrow>
			<mi>sin</mi><mo>(</mo><mi>x</mi><mo>)</mo>
			<mo>+</mo>
			<mi>f</mi><mo>(</mo><mi>x</mi><mo>)</mo>
			<mo>+</mo>
			<mi>t</mi><mrow><mo>(</mo><mi>x</mi><mo>)</mo></mrow>
		</mrow></math>";
        let target_str = "<math>
		<mrow>
		  <mrow data-changed='added'>
			<mi>sin</mi>
			<mo data-changed='added'>&#x2061;</mo>
			<mrow data-changed='added'>
			  <mo>(</mo>
			  <mi>x</mi>
			  <mo>)</mo>
			</mrow>
		  </mrow>
		  <mo>+</mo>
		  <mrow data-changed='added'>
			<mi>f</mi>
			<mo data-changed='added'>&#x2061;</mo>
			<mrow data-changed='added'>
			  <mo>(</mo>
			  <mi>x</mi>
			  <mo>)</mo>
			</mrow>
		  </mrow>
		  <mo>+</mo>
		  <mrow data-changed='added'>
			<mi>t</mi>
			<mo data-changed='added'>&#x2061;</mo>
			<mrow>
			  <mo>(</mo>
			  <mi>x</mi>
			  <mo>)</mo>
			</mrow>
		  </mrow>
		</mrow>
	   </math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
    }

	#[test]
	fn maybe_function() -> Result<()> {
		let test_str = "<math>
				<mrow>
					<mi>P</mi>
					<mo>(</mo>
					<mi>A</mi>
					<mo>∩</mo>
					<mi>B</mi>
					<mo>)</mo>
				</mrow>
			</math>";
		let target_str = "<math>
				<mrow>
				<mi>P</mi>
				<mo data-function-guess='true' data-changed='added'>&#x2062;</mo>
				<mrow data-changed='added'>
					<mo>(</mo>
					<mrow data-changed='added'>
					<mi>A</mi>
					<mo>∩</mo>
					<mi>B</mi>
					</mrow>
					<mo>)</mo>
				</mrow>
				</mrow>
			</math>";
		are_strs_canonically_equal_result(test_str, target_str, &[])
	}

    #[test]
    fn function_with_multiple_args() -> Result<()> {
        let test_str = "<math>
		<mi>sin</mi><mo>(</mo><mi>x</mi><mo>+</mo><mi>y</mi><mo>)</mo>
			<mo>+</mo>
		 <mi>f</mi><mo>(</mo><mi>x</mi><mo>+</mo><mi>y</mi><mo>)</mo>
			<mo>+</mo>
		 <mi>t</mi><mo>(</mo><mi>x</mi><mo>+</mo><mi>y</mi><mo>)</mo>
			<mo>+</mo>
		 <mi>w</mi><mo>(</mo><mi>x</mi><mo>,</mo><mi>y</mi><mo>)</mo>
		</math>";
        let target_str = " <math>
		<mrow data-changed='added'>
		<mrow data-changed='added'>
		  <mi>sin</mi>
		  <mo data-changed='added'>&#x2061;</mo>
		  <mrow data-changed='added'>
			<mo>(</mo>
			<mrow data-changed='added'>
			  <mi>x</mi>
			  <mo>+</mo>
			  <mi>y</mi>
			</mrow>
			<mo>)</mo>
		  </mrow>
		</mrow>
		<mo>+</mo>
		<mrow data-changed='added'>
		  <mi>f</mi>
		  <mo data-changed='added'>&#x2061;</mo>
		  <mrow data-changed='added'>
			<mo>(</mo>
			<mrow data-changed='added'>
			  <mi>x</mi>
			  <mo>+</mo>
			  <mi>y</mi>
			</mrow>
			<mo>)</mo>
		  </mrow>
		</mrow>
		<mo>+</mo>
		<mrow data-changed='added'>
		  <mi>t</mi>
		  <mo data-changed='added' data-function-guess='true'>&#x2062;</mo>
		  <mrow data-changed='added'>
			<mo>(</mo>
			<mrow data-changed='added'>
			  <mi>x</mi>
			  <mo>+</mo>
			  <mi>y</mi>
			</mrow>
			<mo>)</mo>
		  </mrow>
		</mrow>
		<mo>+</mo>
		<mrow data-changed='added'>
		  <mi>w</mi>
		  <mo data-changed='added'>&#x2061;</mo>
		  <mrow data-changed='added'>
			<mo>(</mo>
			<mrow data-changed='added'>
			  <mi>x</mi>
			  <mo>,</mo>
			  <mi>y</mi>
			</mrow>
			<mo>)</mo>
		  </mrow>
		</mrow>
	  </mrow>
      </math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
    }

    #[test]
    fn function_with_no_args() -> Result<()> {
        let test_str = "<math><mrow>
		<mi>sin</mi><mi>x</mi>
			<mo>+</mo>
		 <mi>f</mi><mi>x</mi>
			<mo>+</mo>
		 <mi>t</mi><mi>x</mi>
		</mrow></math>";
        let target_str = " <math>
		<mrow>
		  <mrow data-changed='added'>
			<mi>sin</mi>
			<mo data-changed='added'>&#x2061;</mo>
			<mi>x</mi>
		  </mrow>
		  <mo>+</mo>
		  <mrow data-changed='added'>
			<mi>f</mi>
			<mo data-changed='added'>&#x2062;</mo>
			<mi>x</mi>
		  </mrow>
		  <mo>+</mo>
		  <mrow data-changed='added'>
			<mi>t</mi>
			<mo data-changed='added'>&#x2062;</mo>
			<mi>x</mi>
		  </mrow>
		</mrow>
	   </math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])

	}


    #[test]
    fn function_call_vs_implied_times() -> Result<()> {
        let test_str = "<math><mi>f</mi><mo>(</mo><mi>x</mi><mo>)</mo><mi>y</mi></math>";
        let target_str = "<math>
			<mrow data-changed='added'>
				<mrow data-changed='added'>
					<mi>f</mi>
					<mo data-changed='added'>&#x2061;</mo>
					<mrow data-changed='added'> <mo>(</mo> <mi>x</mi> <mo>)</mo> </mrow>
				</mrow>
			<mo data-changed='added'>&#x2062;</mo>
			<mi>y</mi>		</mrow>
	   </math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
    }

    #[test]
    fn implied_plus() -> Result<()> {
        let test_str = "<math><mrow>
    <mn>2</mn><mfrac><mn>3</mn><mn>4</mn></mfrac>
    </mrow></math>";
        let target_str = "<math>
			<mrow>
				<mn>2</mn>
				<mo data-changed='added'>&#x2064;</mo>
				<mfrac>
					<mn>3</mn>
					<mn>4</mn>
				</mfrac>
			</mrow>
		</math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
    }

    #[test]
    fn implied_plus_linear() -> Result<()> {
        let test_str = "<math><mrow>
			<mn>2</mn><mspace width='0.278em'></mspace><mn>3</mn><mo>/</mo><mn>4</mn>
			</mrow></math>";
        let target_str = "<math>
			<mrow>
				<mn>2</mn>
				<mo data-changed='added'>&#x2064;</mo>
				<mrow data-changed='added'>>
					<mn data-previous-space-width='0.278'>3</mn>
					<mo>/</mo>
					<mn>4</mn>
				</mrow>
			</mrow>
		</math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
    }

    #[test]
    fn implied_plus_linear2() -> Result<()> {
        let test_str = "<math><mrow>
			<mn>2</mn><mrow><mn>3</mn><mo>/</mo><mn>4</mn></mrow>
			</mrow></math>";
        let target_str = "<math>
			<mrow>
				<mn>2</mn>
				<mo data-changed='added'>&#x2064;</mo>
				<mrow>
					<mn>3</mn>
					<mo>/</mo>
					<mn>4</mn>
				</mrow>
			</mrow>
		</math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
    }

    /// A decimal comma keeps a number and fraction from being a mixed number, the same as a decimal point does.
    #[test]
    fn no_implied_plus_with_decimal_comma() -> Result<()> {
        for (number, numerator, denominator) in [("2", "1,5", "2"), ("2", "1", "2,5"), ("2,5", "3", "4")] {
            let test_str = format!("<math><mn>{number}</mn><mfrac><mn>{numerator}</mn><mn>{denominator}</mn></mfrac></math>");
            let target_str = format!("<math><mrow data-changed='added'>
                    <mn>{number}</mn><mo data-changed='added'>&#x2062;</mo><mfrac><mn>{numerator}</mn><mn>{denominator}</mn></mfrac>
                </mrow></math>");
            are_strs_canonically_equal_with_locale(&test_str, &target_str, &[], ". ", ",")?;
        }
        return Ok(());
    }

    /// When "," is the decimal mark, "." is between groups of digits, so "1.234" is an integer that can start a mixed number.
    #[test]
    fn implied_plus_with_digit_groups_and_decimal_comma() -> Result<()> {
        let test_str = "<math><mn>1.234</mn><mfrac><mn>1</mn><mn>2</mn></mfrac></math>";
        let target_str = "<math><mrow data-changed='added'>
                <mn>1.234</mn><mo data-changed='added'>&#x2064;</mo><mfrac><mn>1</mn><mn>2</mn></mfrac>
            </mrow></math>";
        return are_strs_canonically_equal_with_locale(test_str, target_str, &[], ". ", ",");
    }

    /// Numbers are changed to the marks in the preferences only if they can't be numbers in that style.
    #[test]
    fn normalize_number_marks() {
        let style = |decimal: &str, block: &str, grouping| NumberStyle {
            decimal_separators: decimal.to_string(), block_separators: block.to_string(), grouping
        };
        let point = style(".", ", ", DigitGrouping::Threes);
        let comma = style(",", ". ", DigitGrouping::Threes);
        let indian = style(".", ", ", DigitGrouping::Indian);
        let fours = style(".", ", ", DigitGrouping::Fours);
        let fours_comma = style(",", ". ", DigitGrouping::Fours);
        let both = style(".,", " ", DigitGrouping::Threes);
        for (style, text, expected) in [
            (&point, "2.5", "2.5"), (&point, "2,5", "2.5"), (&point, "1,234", "1,234"), (&point, "0,123", "0.123"),
            (&point, "1.234,5", "1,234.5"), (&point, "1.234.567", "1,234,567"), (&point, "1,2345", "1.2345"), (&point, "2,", "2,"),
            (&comma, "2.5", "2,5"), (&comma, "1.234", "1.234"), (&comma, "1,234.5", "1.234,5"), (&comma, "1,234", "1,234"),
            (&comma, "12,34,567", "12,34,567"),
            (&indian, "12,34,567.8", "12,34,567.8"), (&indian, "12.34.567", "12,34,567"), (&indian, "1,2345", "1.2345"),
            (&fours, "1,2345", "1,2345"), (&fours, "12,3456", "12,3456"), (&fours, "2,5", "2.5"), (&fours, "3.1416", "3.1416"),
            (&fours_comma, "3.1416", "3,1416"), (&fours_comma, "1.2345.6789", "1.2345.6789"),
            (&both, "2,5", "2,5"), (&both, "1,234.5", "1,234.5"),
            // Arabic marks: the decimal mark is left for a voice that can say the digits
            (&point, "1٬234٫5", "1,234.5"), (&comma, "1٬234٫5", "1.234,5"), (&point, "۱٬۲۳۴٫۵", "۱,۲۳۴٫۵"),
        ] {
            assert_eq!(style.normalize(text), expected, "'{text}' in {style:?}");
        }
    }

    /// Digit groups split into several elements are put back together if the language uses that size of group.
    #[test]
    fn merge_digit_groups_for_language() -> Result<()> {
        let indian = "<math><mn>12</mn><mo>,</mo><mn>34</mn><mo>,</mo><mn>567</mn><mo>.</mo><mn>8</mn></math>";
        let fours = "<math><mn>1</mn><mo>,</mo><mn>2345</mn><mo>,</mo><mn>6789</mn></math>";
        for language in ["hi", "ta", "en-in"] {
            are_strs_canonically_equal_in_language(indian, "<math><mn>12,34,567.8</mn></math>", &[], language)?;
        }
        for language in ["zh", "ja", "ko"] {
            are_strs_canonically_equal_in_language(fours, "<math><mn>1,2345,6789</mn></math>", &[], language)?;
        }
        // these are still lists in English and in the languages of the other style
        let indian_list = "<math><mrow data-changed='added'><mn>12</mn><mo>,</mo><mn>34</mn><mo>,</mo><mn>567</mn></mrow></math>";
        let fours_list = "<math><mrow data-changed='added'><mn>1</mn><mo>,</mo><mn>2345</mn><mo>,</mo><mn>6789</mn></mrow></math>";
        for language in ["en", "zh"] {
            are_strs_canonically_equal_in_language("<math><mn>12</mn><mo>,</mo><mn>34</mn><mo>,</mo><mn>567</mn></math>", indian_list, &[], language)?;
        }
        for language in ["en", "hi"] {
            are_strs_canonically_equal_in_language(fours, fours_list, &[], language)?;
        }
        return Ok(());
    }

    /// The Arabic decimal and group marks are part of a number in every language.
    #[test]
    fn merge_arabic_marks() -> Result<()> {
        for language in ["fa", "en"] {
            are_strs_canonically_equal_in_language(
                "<math><mn>۱</mn><mo>٬</mo><mn>۲۳۴</mn><mo>٫</mo><mn>۵</mn></math>", "<math><mn>۱٬۲۳۴٫۵</mn></math>", &[], language)?;
        }
        return are_strs_canonically_equal_with_locale(
            "<math><mn>3</mn><mo>٫</mo><mn>14</mn></math>", "<math><mn>3٫14</mn></math>", &[], ". ", ",");
    }

    /// A number with an Arabic decimal mark is not part of a mixed number.
    #[test]
    fn no_implied_plus_with_arabic_decimal() -> Result<()> {
        let test_str = "<math><mn>۲</mn><mfrac><mn>۱٫۵</mn><mn>۲</mn></mfrac></math>";
        let target_str = "<math><mrow data-changed='added'>
                <mn>۲</mn><mo data-changed='added'>&#x2062;</mo><mfrac><mn>۱٫۵</mn><mn>۲</mn></mfrac>
            </mrow></math>";
        return are_strs_canonically_equal_result(test_str, target_str, &[]);
    }

    #[test]
    fn no_implied_plus_before_parens() -> Result<()> {
        let test_str = "<math><mn>2</mn><mn>3</mn><mo>(</mo><mi>y</mi><mo>)</mo><mo>+</mo><mi>x</mi></math>";
        let target_str = "<math>
			<mrow data-changed='added'>
				<mrow data-changed='added'>
					<mn>2</mn>
					<mo data-changed='added'>&#x2062;</mo>
					<mn>3</mn>
					<mo data-changed='added'>&#x2062;</mo>
					<mrow data-changed='added'><mo>(</mo><mi>y</mi><mo>)</mo></mrow>
				</mrow>
				<mo>+</mo>
				<mi>x</mi>
			</mrow>
		</math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
    }

    #[test]
    fn implied_comma() -> Result<()> {
        let test_str = "<math><msub><mi>b</mi><mrow><mn>1</mn><mn>2</mn></mrow></msub></math>";
        let target_str = "<math>
			 <msub><mi>b</mi><mrow><mn>1</mn><mo data-changed='added'>&#x2063;</mo><mn>2</mn></mrow></msub>
		</math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
    }

    #[test]
    fn no_implied_comma() -> Result<()> {
        let test_str = "<math><mfrac><mi>b</mi><mrow><mn>1</mn><mn>2</mn></mrow></mfrac></math>";
        let target_str = "<math>
			 <mfrac><mi>b</mi><mrow><mn>1</mn><mo data-changed='added'>&#x2062;</mo><mn>2</mn></mrow></mfrac>
		</math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
    }

    #[test]
    fn vertical_bars() -> Result<()> {
        let test_str = "<math>
		<mo>|</mo> <mi>x</mi> <mo>|</mo><mo>+</mo><mo>|</mo>
		 <mi>a</mi><mo>+</mo><mn>1</mn> <mo>|</mo>
	  </math>";
	  let target_str = " <math>
	  <mrow data-changed='added'>
		<mrow data-changed='added'>
		  <mo>|</mo>
		  <mi>x</mi>
		  <mo>|</mo>
		</mrow>
		<mo>+</mo>
		<mrow data-changed='added'>
		  <mo>|</mo>
		  <mrow data-changed='added'>
			<mi>a</mi>
			<mo>+</mo>
			<mn>1</mn>
		  </mrow>
		  <mo>|</mo>
		</mrow>
	  </mrow>
	 </math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
    }


    #[test]
    fn vertical_bars_nested() -> Result<()> {
        let test_str = "<math><mo>|</mo><mi>x</mi><mo>|</mo><mi>y</mi><mo>|</mo><mi>z</mi><mo>|</mo></math>";
	  let target_str = "<math>
	  <mrow data-changed='added'>
		<mrow data-changed='added'>
			<mo>|</mo>
			<mi>x</mi>
			<mo>|</mo>
		</mrow>
		<mo data-changed='added'>&#x2062;</mo>
		<mi>y</mi>
		<mo data-changed='added'>&#x2062;</mo>
		<mrow data-changed='added'>
			<mo>|</mo>
			<mi>z</mi>
			<mo>|</mo>
		</mrow>
	  </mrow>
	 </math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
    }

    #[test]
    fn double_vertical_bars() -> Result<()> {
    	let test_str = "<math><mrow><mo>||</mo><mi>x</mi><mo>||</mo><mo>||</mo><mi>y</mi><mo>||</mo></mrow></math>";
		let target_str = "<math>
			<mrow>
				<mrow data-changed='added'><mo>‖</mo><mi>x</mi><mo>‖</mo></mrow>
				<mo data-changed='added'>&#x2062;</mo>
				<mrow data-changed='added'><mo>‖</mo><mi>y</mi><mo>‖</mo></mrow>
			</mrow>
		</math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
    }

    #[test]
    fn double_vertical_bars_mo() -> Result<()> {
    	let test_str = "<math><mo>|</mo><mo>|</mo><mi>a</mi><mo>|</mo><mo>|</mo></math>";
		let target_str = "<math><mrow data-changed='added'><mo>‖</mo><mi>a</mi><mo>‖</mo></mrow></math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
    }

    #[test]
    fn no_double_vertical_bars_mo() -> Result<()> {
    	let test_str = "<math><mo>|</mo><mi>x</mi><mo>|</mo><mo>|</mo><mi>y</mi><mo>|</mo></math>";
				let target_str = "<math>  <mrow data-changed='added'>
				<mrow data-changed='added'><mo>|</mo><mi>x</mi><mo>|</mo></mrow>
				<mo data-changed='added'>&#x2062;</mo>
				<mrow data-changed='added'><mo>|</mo><mi>y</mi><mo>|</mo></mrow>
			</mrow> </math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
    }

    #[test]
    fn vertical_bar_such_that() -> Result<()> {
        let test_str = "<math>
				<mo>{</mo><mi>x</mi><mo>|</mo><mi>x</mi><mo>&#x2208;</mo><mi>S</mi><mo>}</mo>
            </math>";
        let target_str = "<math>
		<mrow data-changed='added'>
		  <mo>{</mo>
		  <mrow data-changed='added'>
			<mi>x</mi>
			<mo>|</mo>
			<mrow data-changed='added'>
			  <mi>x</mi>
			  <mo>∈</mo>
			  <mi>S</mi>
			</mrow>
		  </mrow>
		  <mo>}</mo>
		</mrow>
	   </math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
    }

	#[test]
    fn mid_set_builder() -> Result<()> {
        // LaTeX's \mid ("∣") in a set builder is "such that": it gets the priority of "|" and is marked data-such-that
        // (the character isn't changed, so braille and LaTeX output keep "∣"); a second "∣" is still "divides"
        let test_str = "<math><mo>{</mo><mi>n</mi><mo>∈</mo><mi>ℕ</mi><mo>∣</mo><mn>3</mn><mo>∣</mo><mi>n</mi><mo>}</mo></math>";
        let target_str = "<math>
			<mrow data-changed='added'>
			  <mo>{</mo>
			  <mrow data-changed='added'>
				<mrow data-changed='added'><mi>n</mi><mo>∈</mo><mi>ℕ</mi></mrow>
				<mo data-such-that='true'>∣</mo>
				<mrow data-changed='added'><mn>3</mn><mo>∣</mo><mi>n</mi></mrow>
			  </mrow>
			  <mo>}</mo>
			</mrow>
		  </math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
    }

	#[test]
    fn mid_conditional_probability() -> Result<()> {
        // "∣" in P(A ∣ B) is not changed: the speech rules for "∣" say "given" there (as for "|")
        let test_str = "<math><mi>P</mi><mo>(</mo><mi>A</mi><mo>∣</mo><mi>B</mi><mo>)</mo></math>";
        let target_str = "<math>
			<mrow data-changed='added'>
			  <mi>P</mi>
			  <mo data-changed='added' data-function-guess='true'>&#x2062;</mo>
			  <mrow data-changed='added'>
				<mo>(</mo>
				<mrow data-changed='added'><mi>A</mi><mo>∣</mo><mi>B</mi></mrow>
				<mo>)</mo>
			  </mrow>
			</mrow>
		  </math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
    }

	#[test]
    fn mid_conditional_probability_abs() -> Result<()> {
        // in P(...), "∣" gets the low priority of "|" ("given"), so "|X| > 1" is grouped before it
        let test_str = "<math><mi>P</mi><mo>(</mo><mo>|</mo><mi>X</mi><mo>|</mo><mo>&gt;</mo><mn>1</mn><mo>∣</mo><mi>Y</mi><mo>)</mo></math>";
        let target_str = "<math>
			<mrow data-changed='added'>
			  <mi>P</mi>
			  <mo data-changed='added' data-function-guess='true'>&#x2062;</mo>
			  <mrow data-changed='added'>
				<mo>(</mo>
				<mrow data-changed='added'>
				  <mrow data-changed='added'>
					<mrow data-changed='added'><mo>|</mo><mi>X</mi><mo>|</mo></mrow>
					<mo>&gt;</mo>
					<mn>1</mn>
				  </mrow>
				  <mo>∣</mo>
				  <mi>Y</mi>
				</mrow>
				<mo>)</mo>
			  </mrow>
			</mrow>
		  </math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
    }

	#[test]
    fn mid_divides_kept() -> Result<()> {
        // not in braces: "∣" is unchanged and not marked as "such that"
        let test_str = "<math><mi>f</mi><mo>(</mo><mi>a</mi><mo>∣</mo><mi>b</mi><mo>)</mo></math>";
        let target_str = "<math>
			<mrow data-changed='added'>
			  <mi>f</mi>
			  <mo data-changed='added'>&#x2061;</mo>
			  <mrow data-changed='added'>
				<mo>(</mo>
				<mrow data-changed='added'><mi>a</mi><mo>∣</mo><mi>b</mi></mrow>
				<mo>)</mo>
			  </mrow>
			</mrow>
		  </math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
    }

    	#[test]
    fn mid_set_builder_nested_mrow() -> Result<()> {
        // the contents of the braces are already in an mrow (e.g., from an editor): still "such that"
        let test_str = "<math><mrow><mo>{</mo><mrow><mi>n</mi><mo>∈</mo><mi>ℕ</mi><mo>∣</mo><mi>n</mi><mo>&lt;</mo><mn>5</mn></mrow><mo>}</mo></mrow></math>";
        let target_str = "<math>
			<mrow>
			  <mo>{</mo>
			  <mrow>
				<mrow data-changed='added'><mi>n</mi><mo>∈</mo><mi>ℕ</mi></mrow>
				<mo data-such-that='true'>∣</mo>
				<mrow data-changed='added'><mi>n</mi><mo>&lt;</mo><mn>5</mn></mrow>
			  </mrow>
			  <mo>}</mo>
			</mrow>
		  </math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
    }

	#[test]
    fn mid_set_builder_after_colon() -> Result<()> {
        // ":" is the "such that", so the "∣" is "divides"
        let test_str = "<math><mo>{</mo><mi>d</mi><mo>∈</mo><mi>ℕ</mi><mo>:</mo><mi>d</mi><mo>∣</mo><mi>n</mi><mo>}</mo></math>";
        let target_str = "<math>
			<mrow data-changed='added'>
			  <mo>{</mo>
			  <mrow data-changed='added'>
				<mrow data-changed='added'><mi>d</mi><mo>∈</mo><mi>ℕ</mi></mrow>
				<mo>:</mo>
				<mrow data-changed='added'><mi>d</mi><mo>∣</mo><mi>n</mi></mrow>
			  </mrow>
			  <mo>}</mo>
			</mrow>
		  </math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
    }

    #[test]
    fn division_slash_is_slash() -> Result<()> {
        // The division slash (∕, U+2215) is canonicalized to "/"
        let test_str = "<math><mi>a</mi><mo>&#x2215;</mo><mi>b</mi></math>";
        let target_str = "<math><mrow data-changed='added'><mi>a</mi><mo>/</mo><mi>b</mi></mrow></math>";
        return are_strs_canonically_equal_result(test_str, target_str, &[]);
    }

    #[test]
    fn slash_such_that_spanish() -> Result<()> {
        // In Spanish, "/" after the variable at the start of a set means "such that":
        //   it gets the priority of "|" (so "x ∈ ℕ" is its right operand) and is marked with data-such-that
        let test_str = "<math>
				<mo>{</mo><mi>x</mi><mo>/</mo><mi>x</mi><mo>&#x2208;</mo><mi>&#x2115;</mi><mo>}</mo>
            </math>";
        let target_str = "<math>
		<mrow data-changed='added'>
		  <mo>{</mo>
		  <mrow data-changed='added'>
			<mi>x</mi>
			<mo data-such-that='true'>/</mo>
			<mrow data-changed='added'>
			  <mi>x</mi>
			  <mo>∈</mo>
			  <mi>ℕ</mi>
			</mrow>
		  </mrow>
		  <mo>}</mo>
		</mrow>
	   </math>";
        return are_strs_canonically_equal_in_language(test_str, target_str, &[], "es");
    }

    #[test]
    fn slash_such_that_with_domain_french() -> Result<()> {
        // In French, "/" after "x ∈ ℝ" at the start of a set also means "such that"
        let test_str = "<math>
				<mo>{</mo><mi>x</mi><mo>&#x2208;</mo><mi>&#x211D;</mi><mo>/</mo><mi>x</mi><mo>&gt;</mo><mn>0</mn><mo>}</mo>
            </math>";
        let target_str = "<math>
		<mrow data-changed='added'>
		  <mo>{</mo>
		  <mrow data-changed='added'>
			<mrow data-changed='added'>
			  <mi>x</mi>
			  <mo>∈</mo>
			  <mi>ℝ</mi>
			</mrow>
			<mo data-such-that='true'>/</mo>
			<mrow data-changed='added'>
			  <mi>x</mi>
			  <mo>&gt;</mo>
			  <mn>0</mn>
			</mrow>
		  </mrow>
		  <mo>}</mo>
		</mrow>
	   </math>";
        return are_strs_canonically_equal_in_language(test_str, target_str, &[], "fr");
    }

    #[test]
    fn slash_such_that_language_auto() {
        // With "Language: Auto", the language that decides whether "/" can mean "such that" is "LanguageAuto"
        assert!(has_such_that("es"));
        assert!(has_such_that("fr"));
        assert!(!has_such_that("en"));

        fn has_such_that(language_auto: &str) -> bool {
            use crate::interface::{set_preference, get_element, trim_element};
            crate::interface::set_rules_dir(abs_rules_dir_path()).unwrap();
            set_preference("Language", "en").unwrap();
            set_preference("Language", "Auto").unwrap();
            set_preference("LanguageAuto", language_auto).unwrap();
            crate::speech::SPEECH_RULES.with(|rules| rules.borrow_mut().read_files().unwrap());
            let package = parser::parse("<math><mo>{</mo><mi>x</mi><mo>/</mo><mi>x</mi><mo>&#x2208;</mo><mi>&#x2115;</mi><mo>}</mo></math>").unwrap();
            let mathml = get_element(&package);
            trim_element(mathml, false);
            let mathml = canonicalize(mathml).unwrap();
            return crate::pretty_print::mml_to_string(mathml).contains("data-such-that");
        }
    }

    #[test]
    fn slash_such_that_not_in_english() -> Result<()> {
        // In English, "/" is always division, even in a set
        let test_str = "<math>
				<mo>{</mo><mi>x</mi><mo>/</mo><mi>x</mi><mo>&#x2208;</mo><mi>&#x2115;</mi><mo>}</mo>
            </math>";
        let target_str = "<math>
		<mrow data-changed='added'>
		  <mo>{</mo>
		  <mrow data-changed='added'>
			<mrow data-changed='added'>
			  <mi>x</mi>
			  <mo>/</mo>
			  <mi>x</mi>
			</mrow>
			<mo>∈</mo>
			<mi>ℕ</mi>
		  </mrow>
		  <mo>}</mo>
		</mrow>
	   </math>";
        return are_strs_canonically_equal_in_language(test_str, target_str, &[], "en");
    }

    #[test]
    fn slash_division_in_set_spanish() -> Result<()> {
        // In Spanish, "/" in {a/b, c} is division: there is no relation after it
        let test_str = "<math>
				<mo>{</mo><mi>a</mi><mo>/</mo><mi>b</mi><mo>,</mo><mi>c</mi><mo>}</mo>
            </math>";
        let target_str = "<math>
		<mrow data-changed='added'>
		  <mo>{</mo>
		  <mrow data-changed='added'>
			<mrow data-changed='added'>
			  <mi>a</mi>
			  <mo>/</mo>
			  <mi>b</mi>
			</mrow>
			<mo>,</mo>
			<mi>c</mi>
		  </mrow>
		  <mo>}</mo>
		</mrow>
	   </math>";
        return are_strs_canonically_equal_in_language(test_str, target_str, &[], "es");
    }

    #[test]
    fn slash_division_before_colon_spanish() -> Result<()> {
        // In Spanish, "/" in {x/2 : x ∈ ℤ} is division: ":" is the "such that", and it comes before the relation
        let test_str = "<math>
				<mo>{</mo><mi>x</mi><mo>/</mo><mn>2</mn><mo>:</mo><mi>x</mi><mo>&#x2208;</mo><mi>&#x2124;</mi><mo>}</mo>
            </math>";
        let target_str = "<math>
		<mrow data-changed='added'>
		  <mo>{</mo>
		  <mrow data-changed='added'>
			<mrow data-changed='added'>
			  <mi>x</mi>
			  <mo>/</mo>
			  <mn>2</mn>
			</mrow>
			<mo>:</mo>
			<mrow data-changed='added'>
			  <mi>x</mi>
			  <mo>∈</mo>
			  <mi>ℤ</mi>
			</mrow>
		  </mrow>
		  <mo>}</mo>
		</mrow>
	   </math>";
        return are_strs_canonically_equal_in_language(test_str, target_str, &[], "es");
    }

    #[test]
    fn slash_division_before_vertical_bar_spanish() -> Result<()> {
        // In Spanish, "/" in {x/2 | x ∈ ℤ} is division: "|" is the "such that", and it comes before the relation
        let test_str = "<math>
				<mo>{</mo><mi>x</mi><mo>/</mo><mn>2</mn><mo>|</mo><mi>x</mi><mo>&#x2208;</mo><mi>&#x2124;</mi><mo>}</mo>
            </math>";
        let target_str = "<math>
		<mrow data-changed='added'>
		  <mo>{</mo>
		  <mrow data-changed='added'>
			<mrow data-changed='added'>
			  <mi>x</mi>
			  <mo>/</mo>
			  <mn>2</mn>
			</mrow>
			<mo>|</mo>
			<mrow data-changed='added'>
			  <mi>x</mi>
			  <mo>∈</mo>
			  <mi>ℤ</mi>
			</mrow>
		  </mrow>
		  <mo>}</mo>
		</mrow>
	   </math>";
        return are_strs_canonically_equal_in_language(test_str, target_str, &[], "es");
    }

    #[test]
    fn slash_such_that_with_absolute_value_spanish() -> Result<()> {
        // In Spanish, "|x|" after the "/" is an absolute value, not a "such that" bar, so the "/" is still "such that"
        let test_str = "<math>
				<mo>{</mo><mi>x</mi><mo>/</mo><mo>|</mo><mi>x</mi><mo>|</mo><mo>&lt;</mo><mn>1</mn><mo>}</mo>
            </math>";
        let target_str = "<math>
		<mrow data-changed='added'>
		  <mo>{</mo>
		  <mrow data-changed='added'>
			<mi>x</mi>
			<mo data-such-that='true'>/</mo>
			<mrow data-changed='added'>
			  <mrow data-changed='added'>
				<mo>|</mo>
				<mi>x</mi>
				<mo>|</mo>
			  </mrow>
			  <mo>&lt;</mo>
			  <mn>1</mn>
			</mrow>
		  </mrow>
		  <mo>}</mo>
		</mrow>
	   </math>";
        return are_strs_canonically_equal_in_language(test_str, target_str, &[], "es");
    }

    #[test]
	#[ignore]  // need to figure out a test for this ("|" should have a precedence around ":" since that is an alternative notation for "such that", but "∣" is higher precedence)
    fn vertical_bar_divides() -> Result<()> {
        let test_str = "<math>
				<mi>x</mi><mo>+</mo><mi>y</mi> <mo>|</mo><mn>12</mn>
            </math>";
        let target_str = "<math>
				<mrow data-changed='added'>
				<mrow data-changed='added'>
					<mi>x</mi>
					<mo>+</mo>
					<mi>y</mi>
				</mrow>
				<mo>∣<!--divides--></mo>
				<mn>12</mn>
				</mrow>
			</math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
    }


    #[test]
    fn trig_mo() -> Result<()> {
        let test_str = "<math><mo>sin</mo><mi>x</mi>
				<mo>+</mo><mo>cos</mo><mi>y</mi>
				<mo>+</mo><munder><mo>lim</mo><mi>D</mi></munder><mi>y</mi>
			</math>";
        let target_str = "<math>
		<mrow data-changed='added'>
		  <mrow data-changed='added'>
			<mi>sin</mi>
			<mo data-changed='added'>&#x2061;</mo>
			<mi>x</mi>
		  </mrow>
		  <mo>+</mo>
		  <mrow data-changed='added'>
			<mi>cos</mi>
			<mo data-changed='added'>&#x2061;</mo>
			<mi>y</mi>
		  </mrow>
		  <mo>+</mo>
		  <mrow data-changed='added'>
			<munder>
			  <mi>lim</mi>
			  <mi>D</mi>
			</munder>
			<mo data-changed='added'>&#x2061;</mo>
			<mi>y</mi>
		  </mrow>
		</mrow>
	   </math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
    }

    #[test]
    fn trig_mtext() -> Result<()> {
        let test_str = "<math><mtext>sin</mtext><mi>x</mi>
				<mo>+</mo><mtext>cos</mtext><mi>y</mi>
				<mo>+</mo><munder><mtext>lim</mtext><mi>D</mi></munder><mi>y</mi>
			</math>";
        let target_str = "<math>
		<mrow data-changed='added'>
		  <mrow data-changed='added'>
			<mi>sin</mi>
			<mo data-changed='added'>&#x2061;</mo>
			<mi>x</mi>
		  </mrow>
		  <mo>+</mo>
		  <mrow data-changed='added'>
			<mi>cos</mi>
			<mo data-changed='added'>&#x2061;</mo>
			<mi>y</mi>
		  </mrow>
		  <mo>+</mo>
		  <mrow data-changed='added'>
			<munder>
			  <mi>lim</mi>
			  <mi>D</mi>
			</munder>
			<mo data-changed='added'>&#x2061;</mo>
			<mi>y</mi>
		  </mrow>
		</mrow>
	   </math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
    }
	
    #[test]
    fn trig_negative_args() -> Result<()> {
        let test_str = "<math><mi>sin</mi><mo>-</mo><mn>2</mn><mi>π</mi><mi>x</mi></math>";
        let target_str = "<math>
		<mrow data-changed='added'>
		  <mi>sin</mi>
		  <mo data-changed='added'>&#x2061;</mo>
		  <mrow data-changed='added'>
			<mrow data-changed='added'>
			  <mo>-</mo>
			  <mn>2</mn>
			</mrow>
			<mo data-changed='added'>&#x2062;</mo>
			<mi>π</mi>
			<mo data-changed='added'>&#x2062;</mo>
			<mi>x</mi>
		  </mrow>
		</mrow>
	   </math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
    }
	
    #[test]
    fn not_trig_negative_args() -> Result<()> {
		// this is here to make sure that only trig functions get the special treatment
        let test_str = "<math><mi>ker</mi><mo>-</mo><mn>2</mn><mi>π</mi><mi>x</mi></math>";
        let target_str = "<math>
			<mrow data-changed='added'>
					<mrow data-changed='added'>
					<mi>ker</mi>
					<mo data-changed='added'>&#x2061;</mo>
					<mrow data-changed='added'>
						<mo>-</mo>
						<mn>2</mn>
					</mrow>
					</mrow>
				<mo data-changed='added'>&#x2062;</mo>
				<mi>π</mi>
				<mo data-changed='added'>&#x2062;</mo>
				<mi>x</mi>
			</mrow>
		</math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
    }

    #[test]
    fn trig_args() -> Result<()> {
        let test_str = "<math><mi>sin</mi><mn>2</mn><mi>π</mi><mi>x</mi></math>";
        let target_str = "<math>
		<mrow data-changed='added'>
		  <mi>sin</mi>
		  <mo data-changed='added'>&#x2061;</mo>
		  <mrow data-changed='added'>
			<mn>2</mn>
			<mo data-changed='added'>&#x2062;</mo>
			<mi>π</mi>
			<mo data-changed='added'>&#x2062;</mo>
			<mi>x</mi>
		  </mrow>
		</mrow>
	   </math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
    }

    #[test]
    fn not_trig_args() -> Result<()> {
		// this is here to make sure that only trig functions get the special treatment
        let test_str = "<math><mi>ker</mi><mn>2</mn><mi>π</mi><mi>x</mi></math>";
        let target_str = "<math>
		<mrow data-changed='added'>
			<mrow data-changed='added'>
				<mi>ker</mi>
				<mo data-changed='added'>&#x2061;</mo>
				<mn>2</mn>
			</mrow>
			<mo data-changed='added'>&#x2062;</mo>
			<mi>π</mi>
			<mo data-changed='added'>&#x2062;</mo>
			<mi>x</mi>
		</mrow>
	   </math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
    }

    #[test]
    fn trig_trig() -> Result<()> {
        let test_str = "<math><mi>sin</mi><mi>x</mi><mi>cos</mi><mi>y</mi></math>";
        let target_str = "<math>
		<mrow data-changed='added'>
			<mrow data-changed='added'>
				<mi>sin</mi>
				<mo data-changed='added'>&#x2061;</mo>
				<mi>x</mi>
			</mrow>
			<mo data-changed='added'>&#x2062;</mo>
			<mrow data-changed='added'>
				<mi>cos</mi>
				<mo data-changed='added'>&#x2061;</mo>
				<mi>y</mi>
			</mrow>
		</mrow>
		</math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
    }

    #[test]
    fn invisible_mi_removes_only_closest_invisible() -> Result<()> {
        // an 'mi' that is an operator removes an invisible char next to it, not the one at the start of the row
        let with_mi = "<math><mo>&#x2063;</mo><mi>x</mi><mi>&#x2063;</mi><mo>+</mo><mi>a</mi></math>";
        let target = "<math><mrow data-changed='added'><mo>&#x2063;</mo><mi>x</mi><mo>&#x2063;</mo><mrow data-changed='added'><mo>+</mo><mi>a</mi></mrow></mrow></math>";
        are_strs_canonically_equal_result(with_mi, target, &[])?;
        // used to panic
        let with_mi = "<math><mo>&#x2063;</mo><mi>x</mi><mi>&#x2063;</mi></math>";
        let target = "<math><mrow data-changed='added'><mo>&#x2063;</mo><mi>x</mi><mo>&#x2063;</mo></mrow></math>";
        are_strs_canonically_equal_result(with_mi, target, &[])
    }

    #[test]
    fn invisible_before_mi_operator_keeps_next_sibling() -> Result<()> {
        // when the invisible times is removed, what follows shifts left: 'b' and the 'mstyle' must not be lost or skipped
        let test_str = "<math><mi>a</mi><mo>&#x2062;</mo><mi>-</mi><mi>b</mi></math>";
        let target_str = "<math><mrow data-changed='added'><mi>a</mi><mo>-</mo><mi>b</mi></mrow></math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])?;
        let test_str = "<math><mi>a</mi><mo>&#x2062;</mo><mi>=</mi><mo>(</mo><mi>b</mi><mo>)</mo><mstyle><mi>y</mi><mo>+</mo><mi>z</mi></mstyle></math>";
        let target_str = "<math><mrow data-changed='added'><mi>a</mi><mo>=</mo><mrow data-changed='added'><mrow data-changed='added'><mo>(</mo><mi>b</mi><mo>)</mo></mrow><mo data-changed='added'>&#x2062;</mo><mrow data-changed='added'><mi>y</mi><mo>+</mo><mi>z</mi></mrow></mrow></mrow></math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
    }

    #[test]
    fn invisible_char_in_fixed_position_is_kept() -> Result<()> {
        // the numerator can't be removed (used to panic)
        let test_str = "<math><mfrac><mo>&#x2062;</mo><mi>+</mi></mfrac></math>";
        let target_str = "<math><mfrac><mo>&#x2062;</mo><mo>+</mo></mfrac></math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
    }

    /// All of the children of an 'mmultiscripts' have a fixed position, so none of them can be removed
    #[test]
    fn invisible_char_in_mmultiscripts_is_kept() -> Result<()> {
        let test_str = "<math><mmultiscripts><mi>x</mi><mo>&#x2062;</mo><mi>+</mi></mmultiscripts></math>";
        let target_str = "<math><mmultiscripts><mi>x</mi><mo>&#x2062;</mo><mo>+</mo></mmultiscripts></math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])?;
        let test_str = "<math><mmultiscripts><mi>x</mi><mprescripts/><mo>&#x2062;</mo><mi>+</mi></mmultiscripts></math>";
        let target_str = "<math><mmultiscripts><mi>x</mi><mprescripts/><mo>&#x2062;</mo><mo>+</mo></mmultiscripts></math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
    }

    /// "f(-x)" must not become "f-x" when the "-" is in an 'mi'
    #[test]
    fn function_apply_before_mi_operator_is_kept() -> Result<()> {
        let test_str = "<math><mi>f</mi><mo>&#x2061;</mo><mi>-</mi><mi>x</mi></math>";
        let target_str = "<math><mrow data-changed='added'><mi>f</mi><mo>&#x2061;</mo><mrow data-changed='added'><mo>-</mo><mi>x</mi></mrow></mrow></math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
    }

    /// The subscript "1,-1" (with an invisible comma) must not become "1-1" when the "-" is in an 'mi'
    #[test]
    fn invisible_separator_before_mi_operator_is_kept() -> Result<()> {
        let test_str = "<math><msub><mi>a</mi><mrow><mn>1</mn><mo>&#x2063;</mo><mi>-</mi><mn>1</mn></mrow></msub></math>";
        let target_str = "<math><msub><mi>a</mi><mrow><mn>1</mn><mo>&#x2063;</mo><mrow data-changed='added'><mo>-</mo><mn>1</mn></mrow></mrow></msub></math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
    }

    #[test]
    fn trig_function_composition() -> Result<()> {
        let test_str = "<math><mo>(</mo><mi>sin</mi><mo>-</mo><mi>cos</mi><mo>)</mo><mi>x</mi></math>";
        let target_str = "<math>
		<mrow data-changed='added'>
		  <mrow data-changed='added'>
			<mo>(</mo>
			<mrow data-changed='added'>
			  <mi>sin</mi>
			  <mo>-</mo>
			  <mi>cos</mi>
			</mrow>
			<mo>)</mo>
		  </mrow>
		  <mo data-changed='added'>&#x2062;</mo>
		  <mi>x</mi>
		</mrow>
	   </math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
    }

	/// `(f∘g)(x)` and a longer chain are function application, not times.
	#[test]
	fn function_composition_application() -> Result<()> {
		let test_str = "<math><mo>(</mo><mi>f</mi><mo>∘</mo><mi>g</mi><mo>)</mo><mo>(</mo><mi>x</mi><mo>)</mo></math>";
		let target_str = "<math>
		<mrow data-changed='added'>
		  <mrow data-changed='added'>
			<mo>(</mo>
			<mrow data-changed='added'>
			  <mi>f</mi>
			  <mo>∘</mo>
			  <mi>g</mi>
			</mrow>
			<mo>)</mo>
		  </mrow>
		  <mo data-changed='added'>&#x2061;</mo>
		  <mrow data-changed='added'>
			<mo>(</mo>
			<mi>x</mi>
			<mo>)</mo>
		  </mrow>
		</mrow>
	   </math>";
		are_strs_canonically_equal_result(test_str, target_str, &[])?;

		// Repeated ∘ stays one flat mrow and is still a function head.
		let test_str = "<math><mo>(</mo><mi>f</mi><mo>∘</mo><mi>g</mi><mo>∘</mo><mi>h</mi><mo>)</mo><mo>(</mo><mi>x</mi><mo>)</mo></math>";
		let target_str = "<math>
		<mrow data-changed='added'>
		  <mrow data-changed='added'>
			<mo>(</mo>
			<mrow data-changed='added'>
			  <mi>f</mi>
			  <mo>∘</mo>
			  <mi>g</mi>
			  <mo>∘</mo>
			  <mi>h</mi>
			</mrow>
			<mo>)</mo>
		  </mrow>
		  <mo data-changed='added'>&#x2061;</mo>
		  <mrow data-changed='added'>
			<mo>(</mo>
			<mi>x</mi>
			<mo>)</mo>
		  </mrow>
		</mrow>
	   </math>";
		return are_strs_canonically_equal_result(test_str, target_str, &[]);
	}

	/// A sum of function names, and function names that are bases of `msup`, applied to a parenthesized argument.
	#[test]
	fn function_composition_sums_and_superscripts() -> Result<()> {
		let test_str = "<math><mo>(</mo><mi>f</mi><mo>+</mo><mi>g</mi><mo>)</mo><mo>(</mo><mi>x</mi><mo>+</mo><mn>1</mn><mo>)</mo></math>";
		let target_str = "<math>
		<mrow data-changed='added'>
		  <mrow data-changed='added'>
			<mo>(</mo>
			<mrow data-changed='added'>
			  <mi>f</mi>
			  <mo>+</mo>
			  <mi>g</mi>
			</mrow>
			<mo>)</mo>
		  </mrow>
		  <mo data-changed='added'>&#x2061;</mo>
		  <mrow data-changed='added'>
			<mo>(</mo>
			<mrow data-changed='added'>
			  <mi>x</mi>
			  <mo>+</mo>
			  <mn>1</mn>
			</mrow>
			<mo>)</mo>
		  </mrow>
		</mrow>
	   </math>";
		are_strs_canonically_equal_result(test_str, target_str, &[])?;

		let test_str = "<math><mo>(</mo><msup><mi>f</mi><mn>2</mn></msup><mo>∘</mo><msup><mi>g</mi><mn>3</mn></msup><mo>)</mo><mo>(</mo><mi>x</mi><mo>)</mo></math>";
		let target_str = "<math>
		<mrow data-changed='added'>
		  <mrow data-changed='added'>
			<mo>(</mo>
			<mrow data-changed='added'>
			  <msup><mi>f</mi><mn>2</mn></msup>
			  <mo>∘</mo>
			  <msup><mi>g</mi><mn>3</mn></msup>
			</mrow>
			<mo>)</mo>
		  </mrow>
		  <mo data-changed='added'>&#x2061;</mo>
		  <mrow data-changed='added'>
			<mo>(</mo>
			<mi>x</mi>
			<mo>)</mo>
		  </mrow>
		</mrow>
	   </math>";
		are_strs_canonically_equal_result(test_str, target_str, &[])?;

		// sin and cos are known function names; each square is an msup base.
		let test_str = "<math><mo>(</mo><msup><mi>sin</mi><mn>2</mn></msup><mo>+</mo><msup><mi>cos</mi><mn>2</mn></msup><mo>)</mo><mo>(</mo><mi>θ</mi><mo>)</mo></math>";
		let target_str = "<math>
		<mrow data-changed='added'>
		  <mrow data-changed='added'>
			<mo>(</mo>
			<mrow data-changed='added'>
			  <msup><mi>sin</mi><mn>2</mn></msup>
			  <mo>+</mo>
			  <msup><mi>cos</mi><mn>2</mn></msup>
			</mrow>
			<mo>)</mo>
		  </mrow>
		  <mo data-changed='added'>&#x2061;</mo>
		  <mrow data-changed='added'>
			<mo>(</mo>
			<mi>θ</mi>
			<mo>)</mo>
		  </mrow>
		</mrow>
	   </math>";
		return are_strs_canonically_equal_result(test_str, target_str, &[]);
	}

	/// An explicit U+2061 is left as the function application; a second one is not inserted.
	#[test]
	fn function_composition_explicit_apply() -> Result<()> {
		let test_str = "<math><mo>(</mo><mi>f</mi><mo>∘</mo><mi>g</mi><mo>)</mo><mo>&#x2061;</mo><mo>(</mo><mi>x</mi><mo>)</mo></math>";
		let target_str = "<math>
		<mrow data-changed='added'>
		  <mrow data-changed='added'>
			<mo>(</mo>
			<mrow data-changed='added'>
			  <mi>f</mi>
			  <mo>∘</mo>
			  <mi>g</mi>
			</mrow>
			<mo>)</mo>
		  </mrow>
		  <mo>&#x2061;</mo>
		  <mrow data-changed='added'>
			<mo>(</mo>
			<mi>x</mi>
			<mo>)</mo>
		  </mrow>
		</mrow>
	   </math>";
		return are_strs_canonically_equal_result(test_str, target_str, &[]);
	}

	/// The quotient of two functions written with mfrac, applied to an argument: "(g/f)(x)".
	/// A fraction of names that are not functions stays invisible times.
	#[test]
	fn function_quotient_application() -> Result<()> {
		let test_str = "<math><mrow><mo>(</mo><mfrac><mi>g</mi><mi>f</mi></mfrac><mo>)</mo></mrow><mrow><mo>(</mo><mi>x</mi><mo>)</mo></mrow></math>";
		let target_str = "<math>
		<mrow data-changed='added'>
		  <mrow>
			<mo>(</mo>
			<mfrac><mi>g</mi><mi>f</mi></mfrac>
			<mo>)</mo>
		  </mrow>
		  <mo data-changed='added'>&#x2061;</mo>
		  <mrow>
			<mo>(</mo>
			<mi>x</mi>
			<mo>)</mo>
		  </mrow>
		</mrow>
	   </math>";
		are_strs_canonically_equal_result(test_str, target_str, &[])?;

		let test_str = "<math><mrow><mo>(</mo><mfrac><mi>a</mi><mi>b</mi></mfrac><mo>)</mo></mrow><mrow><mo>(</mo><mi>x</mi><mo>)</mo></mrow></math>";
		let target_str = "<math>
		<mrow data-changed='added'>
		  <mrow>
			<mo>(</mo>
			<mfrac><mi>a</mi><mi>b</mi></mfrac>
			<mo>)</mo>
		  </mrow>
		  <mo data-changed='added'>&#x2062;</mo>
		  <mrow>
			<mo>(</mo>
			<mi>x</mi>
			<mo>)</mo>
		  </mrow>
		</mrow>
	   </math>";
		return are_strs_canonically_equal_result(test_str, target_str, &[]);
	}

	/// Names that are not functions, and a composition with no following parens, stay invisible times.
	#[test]
	fn function_composition_not_applied() -> Result<()> {
		let test_str = "<math><mo>(</mo><mi>a</mi><mo>+</mo><mi>b</mi><mo>)</mo><mo>(</mo><mi>x</mi><mo>)</mo></math>";
		let target_str = "<math>
		<mrow data-changed='added'>
		  <mrow data-changed='added'>
			<mo>(</mo>
			<mrow data-changed='added'>
			  <mi>a</mi>
			  <mo>+</mo>
			  <mi>b</mi>
			</mrow>
			<mo>)</mo>
		  </mrow>
		  <mo data-changed='added'>&#x2062;</mo>
		  <mrow data-changed='added'>
			<mo>(</mo>
			<mi>x</mi>
			<mo>)</mo>
		  </mrow>
		</mrow>
	   </math>";
		are_strs_canonically_equal_result(test_str, target_str, &[])?;

		let test_str = "<math><mo>(</mo><mi>f</mi><mo>∘</mo><mi>g</mi><mo>)</mo><mi>x</mi></math>";
		let target_str = "<math>
		<mrow data-changed='added'>
		  <mrow data-changed='added'>
			<mo>(</mo>
			<mrow data-changed='added'>
			  <mi>f</mi>
			  <mo>∘</mo>
			  <mi>g</mi>
			</mrow>
			<mo>)</mo>
		  </mrow>
		  <mo data-changed='added'>&#x2062;</mo>
		  <mi>x</mi>
		</mrow>
	   </math>";
		return are_strs_canonically_equal_result(test_str, target_str, &[]);
	}

	
	#[test]
    fn currency_in_leaf_prefix() -> Result<()> {
        let test_str = "<math><mn>$8.54</mn></math>";
        let target_str = "<math>
			<mrow data-changed='added'>
			<mi>$</mi>
			<mo data-changed='added'>&#x2062;</mo>
			<mn>8.54</mn>
			</mrow>
		</math>";
		are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
    fn currency_in_leaf_postfix() -> Result<()> {
        let test_str = "<math><mn>188,23€</mn></math>";
        let target_str = " <math>
			<mrow data-changed='added'>
				<mn>188,23</mn>
				<mo data-changed='added'>&#x2062;</mo>
				<mi intent=':unit'>€</mi>
			</mrow>
		</math>";
   are_strs_canonically_equal_with_locale(test_str, target_str, &[], ".", ",")
}

	#[test]
    fn currency_in_leaf_infix() -> Result<()> {
        let test_str = "<math><mn>1€23</mn></math>";
        let target_str = " <math>
			<mrow data-changed='added'>
				<mn>1</mn>
				<mo data-changed='added'>&#x2062;</mo>
				<mi>€</mi>
				<mo data-changed='added'>&#x2062;</mo>
				<mn>23</mn>
			</mrow>
		</math>";
   are_strs_canonically_equal_with_locale(test_str, target_str, &[], ".", ",")
}

	/// Returns an error if the two expressions don't have the same canonical form.
	/// Used to check that a number and unit in one 'mn' is the same as the number, space, and unit in separate elements.
	fn assert_same_canonical_form(test_str: &str, separate_elements: &str) -> Result<()> {
		crate::interface::set_rules_dir(abs_rules_dir_path())?;
		crate::speech::SPEECH_RULES.with(|rules| rules.borrow_mut().read_files())?;
        let package = &parser::parse(separate_elements).expect("Failed to parse test input");
		let mathml = crate::interface::get_element(package);
		crate::interface::trim_element(mathml, false);
        let target_str = mml_to_string(canonicalize(mathml)?);
		return are_strs_canonically_equal_result(test_str, &target_str, &[]);
	}

	/// The space between a number and a currency symbol isn't part of the 'mn' or 'mi': its width goes on what follows it.
	#[test]
    fn currency_with_space_in_leaf() -> Result<()> {
        let test_str = "<math><mn>1 €</mn></math>";
        let target_str = "<math>
			<mrow data-changed='added'>
				<mn>1</mn>
				<mo data-changed='added'>&#x2062;</mo>
				<mi data-previous-space-width='0.7'>€</mi>
			</mrow>
		</math>";
		are_strs_canonically_equal_result(test_str, target_str, &["intent"])?;
		are_strs_canonically_equal_result("<math><mn>1&#xA0;€</mn></math>", target_str, &["intent"])?;
        let target_str = "<math>
			<mrow data-changed='added'>
				<mi>$</mi>
				<mo data-changed='added'>&#x2062;</mo>
				<mn data-previous-space-width='0.7'>5</mn>
			</mrow>
		</math>";
		return are_strs_canonically_equal_result("<math><mn>$ 5</mn></math>", target_str, &["intent"]);
	}

	/// A unit is split from the number with or without a space, and is marked as a unit.
	#[test]
    fn unit_in_mn() -> Result<()> {
        let target_str = "<math>
			<mrow data-changed='added'>
				<mn>5</mn>
				<mo data-changed='added'>&#x2062;</mo>
				<mi intent=':unit' data-previous-space-width='0.7'>kg</mi>
			</mrow>
		</math>";
		are_strs_canonically_equal_result("<math><mn>5 kg</mn></math>", target_str, &[])?;
        let target_str = "<math>
			<mrow data-changed='added'>
				<mn>5</mn>
				<mo data-changed='added'>&#x2062;</mo>
				<mi intent=':unit'>kg</mi>
			</mrow>
		</math>";
		return are_strs_canonically_equal_result("<math><mn>5kg</mn></math>", target_str, &[]);
	}

	/// Signs, scripts, degrees, and units with spaces in their names: same result as when they are separate elements.
	#[test]
    fn unit_in_mn_same_as_separate_elements() -> Result<()> {
		assert_same_canonical_form("<math><mn>-5 kg</mn></math>",
			"<math><mo>-</mo><mn>5</mn><mtext>&#xA0;</mtext><mi intent=':unit'>kg</mi></math>")?;
		assert_same_canonical_form("<math><mn>−$5</mn></math>",
			"<math><mo>-</mo><mi>$</mi><mn>5</mn></math>")?;
		assert_same_canonical_form("<math><mn>12 °C</mn></math>",
			"<math><mn>12</mn><mtext>&#xA0;</mtext><mi intent=':unit'>°C</mi></math>")?;
		assert_same_canonical_form("<math><mn>5 fl oz</mn></math>",
			"<math><mn>5</mn><mtext>&#xA0;</mtext><mi intent=':unit'>fl oz</mi></math>")?;
		assert_same_canonical_form("<math><mn>5 m²</mn></math>",
			"<math><mn>5</mn><mtext>&#xA0;</mtext><msup><mi intent=':unit'>m</mi><mo>²</mo></msup></math>")?;
		assert_same_canonical_form("<math><mn>-$5M</mn></math>",
			"<math><mo>-</mo><mi>$</mi><mn>5M</mn></math>")?;
		assert_same_canonical_form("<math><mn>5M€</mn></math>",
			"<math><mn>5M</mn><mi>€</mi></math>")?;
		assert_same_canonical_form("<math><mn>US$5</mn></math>",
			"<math><mi>US</mi><mi>$</mi><mn>5</mn></math>")?;
		assert_same_canonical_form("<math><mtext>-US$ 5</mtext></math>",
			"<math><mo>-</mo><mi>US</mi><mi>$</mi><mtext>&#xA0;</mtext><mn>5</mn></math>")?;
		return assert_same_canonical_form("<math><mi>x</mi><mo>=</mo><mn>5 N</mn><mo>+</mo><mn>3 N</mn></math>",
			"<math><mi>x</mi><mo>=</mo><mn>5</mn><mtext>&#xA0;</mtext><mi intent=':unit'>N</mi>
				<mo>+</mo><mn>3</mn><mtext>&#xA0;</mtext><mi intent=':unit'>N</mi></math>");
	}

	/// Letters in an 'mn' that might be hex digits, an ordinal, millions, a time, or a name aren't split off as units.
	#[test]
    fn mn_with_letters_that_are_not_units() -> Result<()> {
		for text in ["3A", "5cd", "101b", "1B4D", "3rd", "5M", "A4", "kg 5", "0x1F", "10 000", "5 apples", "5 am", "5am", "5 a.m.", "5 p.m.", "3rd.", "3A."] {
			let expr = format!("<math><mn>{text}</mn></math>");
			are_strs_canonically_equal_result(&expr, &expr, &[])?;
		}
		return Ok(());
	}

	#[test]
    fn mtext_whitespace_string() -> Result<()> {
        let test_str = "<math><mi>t</mi><mtext>&#x00A0;&#x205F;</mtext></math>";
        let target_str = "<math><mi data-following-space-width='0.922'>t</mi></math>";
		are_strs_canonically_equal_result(test_str, target_str, &[])
	}
	
	#[test]
    fn mtext_whitespace_string_before() -> Result<()> {
        let test_str = "<math><mtext>&#x00A0;&#x205F;</mtext><mi>t</mi></math>";
        let target_str = "<math><mi data-previous-space-width='0.922'>t</mi></math>";
		are_strs_canonically_equal_result(test_str, target_str, &[])
	}
	
	#[test]
    fn mtext_whitespace_1() -> Result<()> {
        let test_str = "<math><mi>t</mi><mtext>&#x00A0;&#x205F;</mtext>
				<mrow><mo>(</mo><mi>x</mi><mo>+</mo><mi>y</mi><mo>)</mo></mrow></math>";
        let target_str = " <math>
		<mrow data-changed='added'>
		  <mi>t</mi>
		  <mo data-changed='added' data-function-guess='true'>&#x2062;</mo>
		  <mrow data-previous-space-width='0.922'>
			<mo>(</mo>
			<mrow data-changed='added'>
			  <mi>x</mi>
			  <mo>+</mo>
			  <mi>y</mi>
			</mrow>
			<mo>)</mo>
		  </mrow>
		</mrow>
	   </math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}
	
	#[test]
    fn mtext_whitespace_2() -> Result<()> {
        let test_str = "<math><mi>f</mi><mtext>&#x00A0;&#x205F;</mtext>
				<mrow><mo>(</mo><mi>x</mi><mo>+</mo><mi>y</mi><mo>)</mo></mrow></math>";
        let target_str = " <math>
		<mrow data-changed='added'>
		  <mi>f</mi>
		  <mo data-changed='added'>&#x2061;</mo>
		  <mrow  data-previous-space-width='0.922'>
			<mo>(</mo>
			<mrow data-changed='added'>
			  <mi>x</mi>
			  <mo>+</mo>
			  <mi>y</mi>
			</mrow>
			<mo>)</mo>
		  </mrow>
		</mrow>
	   </math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
    fn remove_mtext_whitespace_3() -> Result<()> {
        let test_str = "<math><mi>t</mi>
				<mrow><mtext>&#x2009;</mtext><mo>(</mo><mi>x</mi><mo>+</mo><mi>y</mi><mo>)</mo></mrow></math>";
        let target_str = "<math>
		<mrow data-changed='added'>
		  <mi>t</mi>
		  <mo data-changed='added' data-function-guess='true'>&#x2062;</mo>
		  <mrow>
			<mo data-previous-space-width='0.167'>(</mo>
			<mrow data-changed='added'>
			  <mi>x</mi>
			  <mo>+</mo>
			  <mi>y</mi>
			</mrow>
			<mo>)</mo>
		  </mrow>
		</mrow>
	   </math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
    fn do_not_remove_any_whitespace() -> Result<()> {
        let test_str = "<math><mfrac>
					<mrow><mspace width='3em'/></mrow>
					<mtext>&#x2009;</mtext>
				</mfrac></math>";
        let target_str = " <math>
			<mfrac>
				<mtext width='3em' data-changed='was-mspace' data-width='3' data-empty-in-2D='true'> </mtext>
				<mtext data-width='0.167' data-empty-in-2D='true'> </mtext>
			</mfrac>
	   </math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
    fn remove_mo_whitespace() -> Result<()> {
        let test_str = "<math><mi>cos</mi><mo>&#xA0;</mo><mi>x</mi></math>";
        let target_str = "<math>
				<mrow data-changed='added'>
					<mi>cos</mi>
					<mo data-changed='added'>&#x2061;</mo>
					<mi data-previous-space-width='0.7'>x</mi>
				</mrow>
	  		</math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
    fn do_not_remove_some_whitespace() -> Result<()> {
        let test_str = "<math><mroot>
					<mrow><mi>b</mi><mphantom><mi>y</mi></mphantom></mrow>
					<mtext>&#x2009;</mtext>
				</mroot></math>";
        let target_str = "<math><mroot>
				<mi>b</mi>
				<mtext data-empty-in-2D='true' data-width='0.167'>&#xA0;</mtext>
			</mroot></math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
    fn remove_all_extra_elements() -> Result<()> {
        let test_str = "<math><msqrt>
					<mstyle> <mi>b</mi> </mstyle>
					<mphantom><mi>y</mi></mphantom>
					<mtext>&#x2009;</mtext>
					<mspace width='3em'/>
				</msqrt></math>";
        let target_str = "<math><msqrt>
				<mi data-following-space-width='3.167'>b</mi>
			</msqrt></math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
    fn empty_content() -> Result<()> {
        let test_str = "<math></math>";
        let target_str = " <math><mtext data-added='missing-content' data-width='0.700'> </mtext></math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
    fn empty_content_after_cleanup() -> Result<()> {
        let test_str = "<math><mrow><mphantom><mn>1</mn></mphantom></mrow></math>";
        let target_str = " <math><mtext data-added='missing-content' data-width='0'> </mtext></math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
    fn empty_content_fix_num_children() -> Result<()> {
        let test_str = "  <math><mfrac><menclose notation='box'><mrow/></menclose><mrow/></mfrac></math>";
        let target_str = "<math>
		<mfrac>
		  <menclose notation='box'>
			<mtext data-added='missing-content' data-empty-in-2D='true' data-width='0'> </mtext>
		  </menclose>
		  <mtext data-changed='empty_content' data-empty-in-2D='true' data-width='0'> </mtext>
		</mfrac>
	   </math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}


	#[test]
    fn clean_semantics() -> Result<()> {
		// this comes from LateXML
        let test_str = "<math>
				<semantics>
					<mrow><mi>z</mi></mrow>
					<annotation-xml encoding='MathML-Content'>
						<ci>𝑧</ci>
					</annotation-xml>
					<annotation encoding='application/x-tex'>z</annotation>
					<annotation encoding='application/x-llamapun'>italic_z</annotation>
				</semantics>
			</math>";
		// the annotation-xml value is very touchy and must exactly match what mml-to-string() generates for the test to pass
		let target_str = " <math>
		<mi data-annotation-xml-MathML-Content=' &lt;annotation-xml encoding=&apos;MathML-Content&apos;&gt;
  &lt;ci&gt;𝑧&lt;/ci&gt;
 &lt;/annotation-xml&gt;
' data-annotation-application_slash_x-tex='z' data-annotation-application_slash_x-llamapun='italic_z'>z</mi>
	   </math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
    fn clean_up_mi_operator() -> Result<()> {
        let test_str = "<math><mrow><mi>∠</mi><mi>A</mi><mi>B</mi><mi>C</mi></mrow></math>";
        let target_str = " <math>
				<mrow>
				<mo>∠</mo>
				<mrow data-changed='added'>
					<mi>A</mi>
					<mo data-changed='added'>&#x2063;</mo>
					<mi>B</mi>
					<mo data-changed='added'>&#x2063;</mo>
					<mi>C</mi>
				</mrow>
				</mrow>
			</math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}


	#[test]
    fn clean_up_arc() -> Result<()> {
        let test_str = "<math><mtext>arc&#xA0;</mtext><mi>cos</mi><mi>x</mi></math>";
        let target_str = "<math>
			<mrow data-changed='added'>
			<mi>arccos</mi>
			<mo data-changed='added'>&#x2061;</mo>
			<mi>x</mi>
			</mrow>
		</math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
    fn colon_in_time_not_ratio() -> Result<()> {
        // with intent=':time', "9:30" is a time, so ":" is not changed to the ratio "∶"
        let test_str = "<math><mrow intent=':time'><mn>9</mn><mo>:</mo><mn>30</mn></mrow></math>";
        let target_str = "<math><mrow intent=':time'><mn>9</mn><mo>:</mo><mn>30</mn></mrow></math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
    }

	#[test]
    fn colon_ratio() -> Result<()> {
        let test_str = "<math><mn>9</mn><mo>:</mo><mn>30</mn></math>";
        let target_str = "<math><mrow data-changed='added'><mn>9</mn><mo>∶</mo><mn>30</mn></mrow></math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
    }

	#[test]
    fn colon_ratio_in_list() -> Result<()> {
        // Each item of the list is a ratio. In trilinear coordinates ("1:2:3"), a colon has more than one number next to it.
        let test_str = "<math><mn>15</mn><mo>:</mo><mn>9</mn><mo>,</mo><mn>10</mn><mo>:</mo><mn>6</mn></math>";
        let target_str = "<math><mrow><mrow><mn>15</mn><mo>∶</mo><mn>9</mn></mrow><mo>,</mo>
			<mrow><mn>10</mn><mo>∶</mo><mn>6</mn></mrow></mrow></math>";
        are_strs_canonically_equal_result(test_str, target_str, &["data-changed"])?;
        let test_str = "<math><mn>1</mn><mo>:</mo><mn>2</mn><mo>:</mo><mn>3</mn></math>";
        let target_str = "<math><mrow><mn>1</mn><mo>:</mo><mn>2</mn><mo>:</mo><mn>3</mn></mrow></math>";
        return are_strs_canonically_equal_result(test_str, target_str, &["data-changed"]);
    }

	#[test]
    fn clean_up_arc_nospace() -> Result<()> {
        let test_str = "<math><mtext>arc</mtext><mi>cos</mi><mi>x</mi></math>";
        let target_str = "<math>
			<mrow data-changed='added'>
			<mi>arccos</mi>
			<mo data-changed='added'>&#x2061;</mo>
			<mi>x</mi>
			</mrow>
		</math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
    fn clean_up_arc_mspace() -> Result<()> {
        // "arc\,cos": the space between "arc" and the trig name is dropped
        let test_str = "<math><mi>arc</mi><mspace width='0.167em'/><mi>cos</mi><mspace width='0.167em'/><mi>x</mi></math>";
        let target_str = "<math><mrow data-changed='added'><mi>arccos</mi><mo data-changed='added'>&#x2061;</mo><mi data-previous-space-width='0.167'>x</mi></mrow></math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
    fn clean_up_arc_mspace_not_trig() -> Result<()> {
        // nothing is merged (and the space stays) if the next element is not a trig function
        let test_str = "<math><mi>arc</mi><mspace width='0.167em'/><mi>AB</mi></math>";
        let target_str = "<math><mrow data-changed='added'><mi>arc</mi><mo data-changed='added'>&#x2061;</mo><mi data-previous-space-width='0.167'>AB</mi></mrow></math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
    fn clean_up_arc_lookalike_mrow() -> Result<()> {
        // Frown over two capital identifiers is rewritten to the arc operator (U+2312)
        let test_str = "<math><mover><mrow><mi>A</mi><mi>B</mi><mi>C</mi></mrow><mo>&#x2322;</mo></mover></math>";
        let target_str = "<math>
			<mover>
			<mrow>
			<mi>A</mi>
			<mo data-changed='added'>&#x2063;</mo>
			<mi>B</mi>
			<mo data-changed='added'>&#x2063;</mo>
			<mi>C</mi>
			</mrow>
			<mo>⌒</mo>
			</mover>
		</math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
    fn clean_up_arc_lookalike_mrow_invisible_sep() -> Result<()> {
        // Same rewrite when the capital identifiers are already separated by U+2063
        let test_str = "<math><mover><mrow><mi>B</mi><mo>&#x2063;</mo><mi>C</mi></mrow><mo>&#x2322;</mo></mover></math>";
        let target_str = "<math>
			<mover>
			<mrow>
			<mi>B</mi>
			<mo>&#x2063;</mo>
			<mi>C</mi>
			</mrow>
			<mo>⌒</mo>
			</mover>
		</math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
    fn clean_up_arc_lookalike_mtext() -> Result<()> {
        // Frown over a 2-letter capital mtext is rewritten to the arc operator (U+2312)
        let test_str = "<math><mover><mtext>BC</mtext><mo>&#x2322;</mo></mover></math>";
        let target_str = "<math>
			<mover>
			<mrow>
			<mi>B</mi>
			<mo data-changed='added'>&#x2063;</mo>
			<mi>C</mi>
			</mrow>
			<mo>⌒</mo>
			</mover>
		</math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
    fn clean_up_arc_lookalike_not_letters() -> Result<()> {
        // Frown over a single lowercase identifier is left as a frown, not an arc
        let test_str = "<math><mover><mi>z</mi><mo>&#x2322;</mo></mover></math>";
        let target_str = "<math>
			<mover>
			<mi>z</mi>
			<mo>⌢</mo>
			</mover>
		</math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
    fn roman_numeral() -> Result<()> {
        let test_str = "<math><mrow><mtext>XLVIII</mtext> <mo>+</mo><mn>mmxxvi</mn></mrow></math>";
		// turns out there is no need to mark them as Roman Numerals -- thought that was need for braille
        let target_str = "<math><mrow>
			<mn data-roman-numeral='true' data-number='48'>XLVIII</mn> <mo>+</mo><mn data-roman-numeral='true' data-number='2026'>mmxxvi</mn>
			</mrow></math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
    fn roman_numeral_multi_letter_mi() -> Result<()> {
        let test_str = "<math>
            <mi>IX</mi>
            <mo>+</mo>
            <mi>VIII</mi>
            <mo>=</mo>
            <mi>XVII</mi>
        </math>";
        let target_str = "<math><mrow data-changed='added'>
			<mrow data-changed='added'>
				<mn data-roman-numeral='true' data-number='9'>IX</mn>
				<mo>+</mo>
				<mn data-roman-numeral='true' data-number='8'>VIII</mn>
			</mrow>
			<mo>=</mo>
			<mn data-roman-numeral='true' data-number='17'>XVII</mn>
			</mrow></math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
    fn roman_like_function_name_is_not_number() -> Result<()> {
        // "mdc(12, 18)" (Portuguese gcd) is a function call, not 1600 times (12, 18)
        let test_str = "<math><mi>mdc</mi><mo>(</mo><mn>12</mn><mo>,</mo><mn>18</mn><mo>)</mo></math>";
        let target_str = "<math>
			<mrow data-changed='added'>
				<mi>mdc</mi>
				<mo data-changed='added'>&#x2061;</mo>
				<mrow data-changed='added'>
					<mo>(</mo>
					<mrow data-changed='added'><mn>12</mn><mo>,</mo><mn>18</mn></mrow>
					<mo>)</mo>
				</mrow>
			</mrow>
		</math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
    fn roman_like_function_name_with_function_apply_is_not_number() -> Result<()> {
        // "mdc" (Portuguese gcd) is not in FunctionNames, but the explicit function application (U+2061)
        // after it shows that it is a function, not the roman numeral MDC (1600)
        let test_str = "<math><mi>mdc</mi><mo>&#x2061;</mo><mo>(</mo><mn>12</mn><mo>,</mo><mn>18</mn><mo>)</mo></math>";
        let target_str = "<math>
			<mrow data-changed='added'>
				<mi>mdc</mi>
				<mo>&#x2061;</mo>
				<mrow data-changed='added'>
					<mo>(</mo>
					<mrow data-changed='added'><mn>12</mn><mo>,</mo><mn>18</mn></mrow>
					<mo>)</mo>
				</mrow>
			</mrow>
		</math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
    fn roman_like_known_function_name_is_not_number() -> Result<()> {
        // "div" is in FunctionNames and is also syntactically a roman numeral (D + IV);
        // it is a function even though there is no U+2061 after it
        let test_str = "<math><mi>div</mi><mo>(</mo><mi>F</mi><mo>)</mo></math>";
        let target_str = "<math>
			<mrow data-changed='added'>
				<mi>div</mi>
				<mo data-changed='added'>&#x2061;</mo>
				<mrow data-changed='added'>
					<mo>(</mo>
					<mi>F</mi>
					<mo>)</mo>
				</mrow>
			</mrow>
		</math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
    fn roman_numeral_upper_case_before_paren_is_number() -> Result<()> {
        // an upper case name before "(" is still a roman numeral (e.g., "XIV(2)"), unlike lower case "mdc(12, 18)"
        let test_str = "<math><mi>XIV</mi><mo>(</mo><mn>2</mn><mo>)</mo></math>";
        let target_str = "<math>
			<mrow data-changed='added'>
				<mn data-roman-numeral='true' data-number='14'>XIV</mn>
				<mo data-changed='added'>&#x2062;</mo>
				<mrow data-changed='added'>
					<mo>(</mo>
					<mn>2</mn>
					<mo>)</mo>
				</mrow>
			</mrow>
		</math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
    fn roman_numeral_upper_case_sum_in_parens_is_number() -> Result<()> {
        // upper case numerals separated by operators are still numerals when some are inside parentheses
        let test_str = "<math><mo>(</mo><mi>I</mi><mo>+</mo><mi>II</mi><mo>)</mo><mo>+</mo><mi>V</mi></math>";
        let target_str = "<math>
			<mrow data-changed='added'>
				<mrow data-changed='added'>
					<mo>(</mo>
					<mrow data-changed='added'>
						<mn data-roman-numeral='true' data-number='1'>I</mn>
						<mo>+</mo>
						<mn data-roman-numeral='true' data-number='2'>II</mn>
					</mrow>
					<mo>)</mo>
				</mrow>
				<mo>+</mo>
				<mn data-roman-numeral='true' data-number='5'>V</mn>
			</mrow>
		</math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
    fn roman_numeral_upper_case_followed_by_paren_numeral_is_not_number() -> Result<()> {
        // parentheses don't allow implicit multiplication between numerals: "I(II)" is not two roman numerals
        // (it is treated as a function application of "I" instead)
        let test_str = "<math><mi>I</mi><mo>(</mo><mi>II</mi><mo>)</mo></math>";
        let target_str = "<math>
			<mrow data-changed='added'>
				<mi>I</mi>
				<mo data-changed='added'>&#x2061;</mo>
				<mrow data-changed='added'>
					<mo>(</mo>
					<mi>II</mi>
					<mo>)</mo>
				</mrow>
			</mrow>
		</math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
    fn roman_numeral_lower_case_sum_in_parens_is_not_number() -> Result<()> {
        // lower case letters in parentheses such as "(c+d)" are much more likely to be variables
        let test_str = "<math><mo>(</mo><mi>c</mi><mo>+</mo><mi>d</mi><mo>)</mo></math>";
        let target_str = "<math>
			<mrow data-changed='added'>
				<mo>(</mo>
				<mrow data-changed='added'>
					<mi>c</mi>
					<mo>+</mo>
					<mi>d</mi>
				</mrow>
				<mo>)</mo>
			</mrow>
		</math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
    fn roman_numeral_lower_case_sum_is_number() -> Result<()> {
        // lower case numerals with no "(" or U+2061 after them are still roman numerals
        let test_str = "<math><mi>xiv</mi><mo>+</mo><mi>vi</mi></math>";
        let target_str = "<math>
			<mrow data-changed='added'>
				<mn data-roman-numeral='true' data-number='14'>xiv</mn>
				<mo>+</mo>
				<mn data-roman-numeral='true' data-number='6'>vi</mn>
			</mrow>
		</math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
    fn roman_like_single_letter_mi_is_not_number() -> Result<()> {
        // Regression test for https://github.com/daisy/MathCAT/issues/528
        let test_str = "<math>
            <mi>C</mi>
            <mo>=</mo>
            <mi>D</mi>
        </math>";
        let target_str = " <math>
			<mrow data-changed='added'>
				<mn data-roman-numeral='true' data-number='100'>C</mn>
				<mo>=</mo>
				<mn data-roman-numeral='true' data-number='500'>D</mn>
			</mrow>
		</math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
    fn roman_like_letter_with_nbsp_is_not_number() -> Result<()> {
        let test_str = "<math><mi>C&#xA0;</mi></math>";
        let target_str = "<math><mi>C&#xA0;</mi></math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
    fn quotation_marks_are_not_pseudo_scripts() -> Result<()> {
        // An opening quotation mark, and the closing one that matches it, are punctuation, not scripts like a prime.
        let test_str = "<math><mo>&#x201C;</mo><mn>3</mn><mo>&#x201D;</mo></math>";
        let target_str = "<math><mrow data-changed='added'>
			<mo>&#x201C;</mo>
			<mn>3</mn>
			<mo>&#x201D;</mo>
			</mrow></math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
    fn katex_function_name_in_script() -> Result<()> {
        // KaTeX writes "T_{\max}" as an msub with three children; the name and U+2061 become the subscript.
        let test_str = r#"<math><semantics><msub><mi>T</mi><mi>max</mi><mo>&#x2061;</mo></msub>
				<annotation encoding="application/x-tex">T_{\max}</annotation></semantics></math>"#;
        let target_str = "<math><msub>
			<mi>T</mi>
			<mrow data-changed='added'><mi>max</mi><mo>&#x2061;</mo></mrow>
			</msub></math>";
        are_strs_canonically_equal_result(test_str, target_str, &["data-annotation-application_slash_x-tex"])
	}

	#[test]
    fn function_name_in_script_not_from_katex() -> Result<()> {
        // Only KaTeX's msub with three children is repaired: from anything else, it is invalid MathML.
        let test_str = "<math><msub><mi>T</mi><mi>max</mi><mo>&#x2061;</mo></msub></math>";
        crate::interface::set_rules_dir(abs_rules_dir_path())?;
        assert!(crate::interface::set_mathml(test_str).is_err());
        return Ok(());
	}

	#[test]
    fn unit_in_mtext_with_space() -> Result<()> {
        // "60\text{ min}": the unit is found even with the space before it; the space becomes an attribute so that
        // speech can look the unit up.
        let test_str = "<math><mn>60</mn><mtext>&#xA0;min</mtext></math>";
        let target_str = "<math><mrow data-changed='added'>
			<mn>60</mn>
			<mo data-changed='added'>&#x2062;</mo>
			<mtext intent=':unit' data-previous-space-width='0.7'>min</mtext>
			</mrow></math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
    fn abbreviation_in_mtext() -> Result<()> {
        // "1\text{ c.}": an abbreviation with a period in an mtext becomes an mi with the period in its text,
        // and the space before it becomes an attribute.
        let test_str = "<math><mn>1</mn><mtext>&#xA0;c.</mtext></math>";
        let target_str = "<math><mrow>
			<mn>1</mn>
			<mo>&#x2062;</mo>
			<mi data-previous-space-width='0.7'>c.</mi>
			</mrow></math>";
        are_strs_canonically_equal_result(test_str, target_str, &["data-changed"])
	}

	#[test]
    fn abbreviation_word_in_mtext_is_unit() -> Result<()> {
        // "2\text{ yd.}^2": a word with a period is an abbreviation if it is a unit without the period; it is marked as a unit.
        let test_str = "<math><mn>2</mn><msup><mtext>&#xA0;yd.</mtext><mn>2</mn></msup></math>";
        let target_str = "<math><mrow>
			<mn>2</mn>
			<mo>&#x2062;</mo>
			<msup><mi intent=':unit' data-previous-space-width='0.7'>yd.</mi><mn>2</mn></msup>
			</mrow></math>";
        are_strs_canonically_equal_result(test_str, target_str, &["data-changed"])
	}

	#[test]
    fn word_with_period_in_mtext_is_not_abbreviation() -> Result<()> {
        // "\text{sets.}": a word with a period that isn't a unit probably ends a sentence, so it stays an mtext.
        let test_str = "<math><mtext>sets.</mtext></math>";
        let target_str = "<math><mtext>sets.</mtext></math>";
        are_strs_canonically_equal_result(test_str, target_str, &["data-changed"])
	}

	#[test]
    fn abbreviation_from_temml_mathrm() -> Result<()> {
        // "1\ \mathrm{c.}" from Temml: the letter is in an mrow with an mspace, and the period is an mi.
        // The group becomes one mi, as "\text{ c.}" does.
        let test_str = r#"<math><mrow><mn>1</mn><mtext>&#xA0;</mtext><mrow><mrow><mi mathvariant="normal">c</mi><mspace></mspace></mrow><mi>.</mi></mrow></mrow></math>"#;
        let target_str = "<math><mrow>
			<mn>1</mn>
			<mo>&#x2062;</mo>
			<mi data-previous-space-width='0.7'>c.</mi>
			</mrow></math>";
        are_strs_canonically_equal_result(test_str, target_str, &["data-changed", "data-following-space-width"])
	}

	#[test]
    fn abbreviation_from_split_upright_letters() -> Result<()> {
        // "2\ \mathrm{yd.}" from KaTeX: the upright letters are separate mi's. They and the period become one mi.
        let test_str = r#"<math><mrow><mn>2</mn><mtext>&#xA0;</mtext><mrow><mi mathvariant="normal">y</mi><mi mathvariant="normal">d</mi><mi mathvariant="normal">.</mi></mrow></mrow></math>"#;
        let target_str = "<math><mrow>
			<mn>2</mn>
			<mo>&#x2062;</mo>
			<mi intent=':unit' data-previous-space-width='0.7'>yd.</mi>
			</mrow></math>";
        are_strs_canonically_equal_result(test_str, target_str, &["data-changed"])
	}

	#[test]
    fn dotted_abbreviation_after_space() -> Result<()> {
        // "10\ m.p.h.": letters and periods after a space and at the end of the math are one abbreviation (a unit).
        let test_str = "<math><mn>10</mn><mtext>&#xA0;</mtext><mi>m</mi><mo>.</mo><mi>p</mi><mo>.</mo><mi>h</mi><mo>.</mo></math>";
        let target_str = "<math><mrow>
			<mn>10</mn>
			<mo>&#x2062;</mo>
			<mi intent=':unit' data-previous-space-width='0.7'>m.p.h.</mi>
			</mrow></math>";
        are_strs_canonically_equal_result(test_str, target_str, &["data-changed"])
	}

	#[test]
    fn letter_period_after_space_before_operator() -> Result<()> {
        // "1\ c.+1\ c.": a letter after a space with a period followed by an operator is an abbreviation.
        let test_str = "<math><mn>1</mn><mtext>&#xA0;</mtext><mi>c</mi><mo>.</mo><mo>+</mo><mn>1</mn><mtext>&#xA0;</mtext><mi>c</mi><mo>.</mo></math>";
        let target_str = "<math><mrow>
			<mrow><mn>1</mn><mo>&#x2062;</mo><mi data-previous-space-width='0.7'>c.</mi></mrow>
			<mo>+</mo>
			<mrow><mn>1</mn><mo>&#x2062;</mo><mi data-previous-space-width='0.7'>c.</mi></mrow>
			</mrow></math>";
        are_strs_canonically_equal_result(test_str, target_str, &["data-changed"])
	}

	#[test]
    fn upright_word_period_before_space() -> Result<()> {
        // "\mathrm{lat}.\ 30": an upright word followed by a period and a space is an abbreviation.
        let test_str = "<math><mi>lat</mi><mo>.</mo><mtext>&#xA0;</mtext><mn>30</mn></math>";
        let target_str = "<math><mrow>
			<mi>lat.</mi>
			<mo>&#x2062;</mo>
			<mn data-previous-space-width='0.7'>30</mn>
			</mrow></math>";
        are_strs_canonically_equal_result(test_str, target_str, &["data-changed"])
	}

	#[test]
    fn letter_period_without_space_is_not_abbreviation() -> Result<()> {
        // "a = c." and "x = c.d": with no space before the letter, the period ends a sentence or is an operator.
        let test_str = "<math><mi>a</mi><mo>=</mo><mi>c</mi><mo>.</mo></math>";
        let target_str = "<math><mrow>
			<mrow><mi>a</mi><mo>=</mo><mi>c</mi></mrow>
			<mo>.</mo>
			</mrow></math>";
        are_strs_canonically_equal_result(test_str, target_str, &["data-changed"])?;
        let test_str = "<math><mi>x</mi><mo>=</mo><mtext>&#xA0;</mtext><mi>c</mi><mo>.</mo><mi>d</mi></math>";
        let target_str = "<math><mrow>
			<mi>x</mi><mo>=</mo>
			<mrow><mi data-previous-space-width='0.7'>c</mi><mo>.</mo><mi>d</mi></mrow>
			</mrow></math>";
        are_strs_canonically_equal_result(test_str, target_str, &["data-changed"])
	}

	#[test]
    fn italic_letters_with_period_are_not_abbreviation() -> Result<()> {
        // "{xy.}": italic letters in a group are a product; the period isn't part of an abbreviation.
        let test_str = "<math><mn>2</mn><mtext>&#xA0;</mtext><mrow><mi>x</mi><mi>y</mi><mo>.</mo></mrow></math>";
        let target_str = "<math><mrow>
			<mn>2</mn>
			<mo>&#x2062;</mo>
			<mrow data-previous-space-width='0.7'><mrow><mi>x</mi><mo>&#x2062;</mo><mi>y</mi></mrow><mo>.</mo></mrow>
			</mrow></math>";
        are_strs_canonically_equal_result(test_str, target_str, &["data-changed"])
	}

	#[test]
    fn decimal_number_grouped_by_space() -> Result<()> {
        // "3.14159\:26535" (Nemeth 3-61): digits after a space continue a number that has a decimal point.
        let test_str = r#"<math><mi>π</mi><mo>=</mo><mn>3.14159</mn><mspace width="0.2222em"></mspace><mn>26535</mn></math>"#;
        let target_str = "<math><mrow><mi>π</mi><mo>=</mo><mn>3.14159&#xA0;26535</mn></mrow></math>";
        are_strs_canonically_equal_result(test_str, target_str, &["data-changed"])
	}

	#[test]
    fn number_grouped_by_space_before_unit() -> Result<()> {
        // "149\:600\text{ m}" (Nemeth 3-62): the text after the number starts with a space, but it isn't a separator,
        // so the groups are still one number.
        let test_str = r#"<math><mn>149</mn><mspace width="0.2222em"></mspace><mn>600</mn><mtext>&#xA0;m</mtext></math>"#;
        let target_str = "<math><mrow>
			<mn>149&#xA0;600</mn>
			<mo>&#x2062;</mo>
			<mtext intent=':unit' data-previous-space-width='0.7'>m</mtext>
			</mrow></math>";
        are_strs_canonically_equal_result(test_str, target_str, &["data-changed"])
	}

	#[test]
    fn roman_numerals_in_temml_wrappers() -> Result<()> {
        // "(\mathrm{I}+\mathrm{II})+\mathrm{V}" from Temml (Nemeth 3-97): the numerals are in mrows with an mspace and in an
        // mpadded. They are still Roman numerals (not iodine and vanadium).
        let test_str = r#"<math><mo>(</mo><mrow><mi mathvariant="normal">I</mi><mspace></mspace></mrow><mo>+</mo>
				<mpadded lspace="0"><mi>II</mi></mpadded><mo>)</mo><mo>+</mo><mrow><mi mathvariant="normal">V</mi><mspace></mspace></mrow></math>"#;
        let target_str = "<math><mrow>
			<mrow><mo>(</mo>
				<mrow>
					<mn mathvariant='normal' data-roman-numeral='true' data-number='1'>I</mn>
					<mo>+</mo>
					<mn data-roman-numeral='true' data-number='2'>II</mn>
				</mrow>
				<mo>)</mo>
			</mrow>
			<mo>+</mo>
			<mn mathvariant='normal' data-roman-numeral='true' data-number='5'>V</mn>
			</mrow></math>";
        are_strs_canonically_equal_result(test_str, target_str, &["data-changed"])
	}

	#[test]
    fn roman_numerals_with_minus_sign() -> Result<()> {
        // The minus sign (U+2212) is evidence for Roman numerals, like "-". Otherwise, "IX" and "VI" are chemical elements.
        let test_str = "<math><mi>IX</mi><mo>−</mo><mi>VI</mi></math>";
        let target_str = "<math><mrow><mn data-number='9' data-roman-numeral='true'>IX</mn><mo>-</mo>
			<mn data-number='6' data-roman-numeral='true'>VI</mn></mrow></math>";
        return are_strs_canonically_equal_result(test_str, target_str, &["data-changed"]);
    }

	#[test]
    fn katex_angstrom() -> Result<()> {
        // KaTeX writes "\text{Å}" as an "A" with a ring accent. That is only repaired if it is from KaTeX.
        let test_str = r#"<math><semantics><mrow><mn>1</mn><mover accent="true"><mtext>A</mtext><mo>˚</mo></mover></mrow>
				<annotation encoding="application/x-tex">1\text{Å}</annotation></semantics></math>"#;
        let target_str = "<math><mrow><mn>1</mn><mo>&#x2062;</mo><mtext intent=':unit'>Å</mtext></mrow></math>";
        are_strs_canonically_equal_result(test_str, target_str, &["data-changed", "data-annotation-application_slash_x-tex"])?;
        let test_str = "<math><mover accent='true'><mtext>A</mtext><mo>˚</mo></mover></math>";
        let target_str = "<math><mover accent='true'><mi>A</mi><mo>˚</mo></mover></math>";
        return are_strs_canonically_equal_result(test_str, target_str, &[]);
    }

	#[test]
    fn katex_accented_letters_in_words() -> Result<()> {
        // "\text{naïve café}": KaTeX splits off each accented letter (a dotless i is under the accent). It should be one mtext again.
        let test_str = r#"<math><semantics><mrow><mtext>na</mtext><mover accent="true"><mtext>ı</mtext><mo>¨</mo></mover>
				<mtext>ve&#xA0;caf</mtext><mover accent="true"><mtext>e</mtext><mo>ˊ</mo></mover></mrow>
				<annotation encoding="application/x-tex">\text{naïve café}</annotation></semantics></math>"#;
        let target_str = "<math><mtext>naïve&#xA0;café</mtext></math>";
        return are_strs_canonically_equal_result(test_str, target_str, &["data-changed", "data-annotation-application_slash_x-tex"]);
    }

	#[test]
    fn katex_letter_with_two_accents() -> Result<()> {
        // "x_{\text{ấ}}": a letter with two accents is nested movers in KaTeX. It is a script, so there is nothing to join it with.
        let test_str = r#"<math><semantics><mrow><msub><mi>x</mi><mover accent="true">
				<mover accent="true"><mtext>a</mtext><mo>ˆ</mo></mover><mo>ˊ</mo></mover></msub></mrow>
				<annotation encoding="application/x-tex">x_{\text{ấ}}</annotation></semantics></math>"#;
        let target_str = "<math><msub><mi>x</mi><mtext>ấ</mtext></msub></math>";
        return are_strs_canonically_equal_result(test_str, target_str, &["data-changed", "data-annotation-application_slash_x-tex"]);
    }

	#[test]
    fn temml_accented_letters_in_words() -> Result<()> {
        // "\text{na\"{\i}ve \r{A}}" from Temml: it only marks the accent with a class. The words should be one mtext.
        let test_str = r#"<math><mrow><mtext>na</mtext><mover><mtext>ı</mtext>
				<mo stretchy="false" class="wbk-acc" style="math-depth:0;">¨</mo></mover><mtext>ve&#xA0;</mtext>
				<mover><mtext>A</mtext><mo stretchy="false" class="wbk-acc" style="math-depth:0;">˚</mo></mover></mrow></math>"#;
        let target_str = "<math><mtext>naïve&#xA0;Å</mtext></math>";
        return are_strs_canonically_equal_result(test_str, target_str, &["data-changed"]);
    }

	#[test]
    fn ring_accent_after_number_is_angstrom() -> Result<()> {
        // "5\,\AA" from Temml and KaTeX is the same as "5\,\mathring{A}": after a number, it is the unit
        let test_str = "<math><mrow><mn>5</mn><mspace width='0.1667em'/><mover accent='true'><mi>A</mi><mo>˚</mo></mover></mrow></math>";
        let target_str = "<math><mrow><mn>5</mn><mo>&#x2062;</mo><mtext data-previous-space-width='0.1667' intent=':unit'>&#x212B;</mtext></mrow></math>";
        return are_strs_canonically_equal_result(test_str, target_str, &["data-changed"]);
    }

	#[test]
    fn angstrom_sign_after_number_is_unit() -> Result<()> {
        // "5\AA" from MathJax uses the angstrom sign. It should be the same as "\AA" from the other converters.
        let test_str = "<math><mrow><mn>5</mn><mi>&#x212B;</mi></mrow></math>";
        let target_str = "<math><mrow><mn>5</mn><mo>&#x2062;</mo><mtext intent=':unit'>&#x212B;</mtext></mrow></math>";
        return are_strs_canonically_equal_result(test_str, target_str, &["data-changed"]);
    }

	#[test]
    fn combining_accents_in_text() -> Result<()> {
        // "\text{caf\'e}" from Temml is an "e" followed by a combining accent. There is no single character for "x̄", so it is unchanged.
        let test_str = "<math><mrow><mtext>cafe&#x301;</mtext><mo>=</mo><mtext>ax&#x304;</mtext></mrow></math>";
        let target_str = "<math><mrow><mtext>café</mtext><mo>=</mo><mtext>ax&#x304;</mtext></mrow></math>";
        return are_strs_canonically_equal_result(test_str, target_str, &["data-changed"]);
    }

	#[test]
    fn ring_accent_after_power_of_ten_is_angstrom() -> Result<()> {
        // "10^3 \AA^2": the number can be a power, and the unit can have an exponent
        let test_str = "<math><mrow><msup><mn>10</mn><mn>3</mn></msup>
				<msup><mover accent='true'><mi>A</mi><mo>˚</mo></mover><mn>2</mn></msup></mrow></math>";
        let target_str = "<math><mrow><msup><mn>10</mn><mn>3</mn></msup><mo>&#x2062;</mo>
				<msup><mtext intent=':unit'>&#x212B;</mtext><mn>2</mn></msup></mrow></math>";
        return are_strs_canonically_equal_result(test_str, target_str, &["data-changed"]);
    }

	#[test]
    fn ring_accent_not_after_number_is_kept() -> Result<()> {
        // "x\mathring{A}": without a number before it, the ring is an accent (e.g., the interior of the set A)
        let test_str = "<math><mrow><mi>x</mi><mover accent='true'><mi>A</mi><mo>˚</mo></mover></mrow></math>";
        let target_str = "<math><mrow><mi>x</mi><mo>&#x2062;</mo><mover accent='true'><mi>A</mi><mo>˚</mo></mover></mrow></math>";
        return are_strs_canonically_equal_result(test_str, target_str, &["data-changed"]);
    }

	#[test]
    fn katex_accents_in_math_are_kept() -> Result<()> {
        // "\acute{e}\text{\'{ab}}": an accent on a math letter or on more than one letter isn't an accented letter in a word
        let test_str = r#"<math><semantics><mrow><mover accent="true"><mi>e</mi><mo>ˊ</mo></mover>
				<mover accent="true"><mtext>ab</mtext><mo>ˊ</mo></mover></mrow>
				<annotation encoding="application/x-tex">\acute{e}\text{\'{ab}}</annotation></semantics></math>"#;
        let target_str = "<math><mrow><mover accent='true'><mi>e</mi><mo>ˊ</mo></mover><mo>&#x2062;</mo>
				<mover accent='true'><mtext>ab</mtext><mo>ˊ</mo></mover></mrow></math>";
        return are_strs_canonically_equal_result(test_str, target_str, &["data-changed", "data-annotation-application_slash_x-tex"]);
    }

	#[test]
    fn roman_numerals_from_katex() -> Result<()> {
        // "\mathrm{I}+\mathrm{II}" from KaTeX: the numerals are inside semantics, and "II" is split into upright letters.
        let test_str = r#"<math><semantics><mrow><mi mathvariant="normal">I</mi><mo>+</mo>
				<mrow><mi mathvariant="normal">I</mi><mi mathvariant="normal">I</mi></mrow></mrow>
				<annotation encoding="application/x-tex">\mathrm{I}+\mathrm{II}</annotation></semantics></math>"#;
        let target_str = "<math><mrow>
			<mn mathvariant='normal' data-roman-numeral='true' data-number='1'>I</mn>
			<mo>+</mo>
			<mn data-roman-numeral='true' data-number='2'>II</mn>
			</mrow></math>";
        are_strs_canonically_equal_result(test_str, target_str, &["data-changed", "data-annotation-application_slash_x-tex"])
	}

	#[test]
    fn function_name_in_temml_wrapper_is_not_roman_numeral() -> Result<()> {
        // "\mathrm{mcd}(12,18)" from Temml: "mcd" is in an mpadded, so the "(" that rules out a Roman numeral
        //   follows the wrapper, not the mi, and it starts an mrow.
        let test_str = "<math><mrow><mpadded lspace='0'><mi>mcd</mi></mpadded>
				<mrow><mo>(</mo><mn>12</mn><mo>,</mo><mn>18</mn><mo>)</mo></mrow></mrow></math>";
        let target_str = "<math><mrow><mi>mcd</mi><mo data-function-guess='true'>&#x2062;</mo>
			<mrow><mo>(</mo><mrow><mn>12</mn><mo>,</mo><mn>18</mn></mrow><mo>)</mo></mrow>
			</mrow></math>";
        are_strs_canonically_equal_result(test_str, target_str, &["data-changed"])
	}

	#[test]
    fn katex_single_bar_delimiters() -> Result<()> {
        // KaTeX writes "∣" (divides) for "|" (an mi) and "\left|" (an mo with fence); they are vertical bars ("|"),
        //   as Temml and MathJax write them. A plain mo is "\mid" and stays "∣".
        let test_str = r#"<math><semantics><mrow>
				<mi mathvariant="normal">∣</mi><mi>x</mi><mi mathvariant="normal">∣</mi><mo>+</mo>
				<mo fence="true">∣</mo><mi>y</mi><mo fence="true">∣</mo><mo>+</mo>
				<mi>a</mi><mo>∣</mo><mi>b</mi></mrow>
				<annotation encoding="application/x-tex">|x|+\left|y\right|+a\mid b</annotation></semantics></math>"#;
        let target_str = "<math><mrow>
			<mrow>
				<mrow><mo>|</mo><mi>x</mi><mo>|</mo></mrow>
				<mo>+</mo>
				<mrow><mo>|</mo><mi>y</mi><mo>|</mo></mrow>
				<mo>+</mo>
				<mi>a</mi>
			</mrow>
			<mo>∣</mo>
			<mi>b</mi>
			</mrow></math>";
        are_strs_canonically_equal_result(test_str, target_str, &["data-changed", "data-annotation-application_slash_x-tex", "mathvariant", "fence"])
	}

	#[test]
    fn katex_double_bar_delimiters() -> Result<()> {
        // KaTeX writes "∥" (parallel to) for "\|" (an mi) and "\left\|" (an mo with fence); they are double bars ("‖"),
        //   as Temml and MathJax write them. A plain mo is "\parallel" and stays "∥".
        let test_str = r#"<math><semantics><mrow>
				<mi mathvariant="normal">∥</mi><mi>x</mi><mi mathvariant="normal">∥</mi><mo>+</mo>
				<mo fence="true">∥</mo><mi>y</mi><mo fence="true">∥</mo><mo>+</mo>
				<mi>a</mi><mo>∥</mo><mi>b</mi></mrow>
				<annotation encoding="application/x-tex">\|x\|+\left\|y\right\|+a\parallel b</annotation></semantics></math>"#;
        let target_str = "<math><mrow>
			<mrow>
				<mrow><mo>‖</mo><mi>x</mi><mo>‖</mo></mrow>
				<mo>+</mo>
				<mrow><mo>‖</mo><mi>y</mi><mo>‖</mo></mrow>
				<mo>+</mo>
				<mi>a</mi>
			</mrow>
			<mo>∥</mo>
			<mi>b</mi>
			</mrow></math>";
        are_strs_canonically_equal_result(test_str, target_str, &["data-changed", "data-annotation-application_slash_x-tex", "mathvariant", "fence"])
	}

	#[test]
    fn space_over_base_is_removed() -> Result<()> {
        // Temml's "X\xrightarrow{f\circ g}Y" puts an mspace over the label to give it a minimum width.
        // An empty or space script adds nothing, so only the base is kept.
        let test_str = "<math><mi>X</mi><mover><mo stretchy='true'>→</mo>
				<mover><mrow><mi>f</mi><mo>∘</mo><mi>g</mi></mrow><mspace width='3.5em'></mspace></mover></mover><mi>Y</mi></math>";
        let target_str = "<math><mrow><mi>X</mi>
			<mover><mo stretchy='true'>→</mo><mrow><mi>f</mi><mo>∘</mo><mi>g</mi></mrow></mover>
			<mi>Y</mi></mrow></math>";
        are_strs_canonically_equal_result(test_str, target_str, &["data-changed"])
	}

	#[test]
    fn hyphen_in_text() -> Result<()> {
        // "4.5\text{ mL}\text{-}5.3\text{ mL}" (Nemeth 3-44): a "-" in text is a hyphen (U+2010), not a minus.
        let test_str = "<math><mn>4.5</mn><mtext>&#xA0;mL</mtext><mtext>-</mtext><mn>5.3</mn><mtext>&#xA0;mL</mtext></math>";
        let target_str = "<math><mrow>
			<mrow><mn>4.5</mn><mo>&#x2062;</mo><mtext intent=':unit' data-previous-space-width='0.7'>mL</mtext></mrow>
			<mo>&#x2010;</mo>
			<mrow><mn>5.3</mn><mo>&#x2062;</mo><mtext intent=':unit' data-previous-space-width='0.7'>mL</mtext></mrow>
			</mrow></math>";
        are_strs_canonically_equal_result(test_str, target_str, &["data-changed"])
	}

	#[test]
    fn variation_selectors_removed() -> Result<()> {
        // Variation selectors (U+FE0E, U+FE0F) only choose text or emoji style, so they are removed from leaves
        // (Temml writes "⊕&#xFE0E;"). A leaf that is only a variation selector goes away.
        let test_str = "<math><mrow><mi>x</mi><mo>&#x2295;&#xFE0E;</mo><mi>y</mi><mtext>&#xFE0F;</mtext></mrow></math>";
        let target_str = "<math><mrow><mi>x</mi><mo>&#x2295;</mo><mi>y</mi></mrow></math>";
        are_strs_canonically_equal_result(test_str, target_str, &["data-changed"])
	}

	#[test]
    fn empty_base_script_before_upright_letter() -> Result<()> {
        // "20\ {}^\circ\mathrm{C}" from Temml: the degree sign after the space is a prescript of the C
        // (Temml's mrow of the letter and an empty mspace is a simple base), not a script on the 20.
        let test_str = "<math><mn>20</mn><mtext>&#xA0;</mtext><msup><mrow></mrow><mo>&#x2218;</mo></msup>
				<mrow><mi mathvariant='normal'>C</mi><mspace></mspace></mrow></math>";
        let target_str = "<math><mrow data-changed='added'>
			<mn>20</mn>
			<mo data-changed='added'>&#x2062;</mo>
			<mmultiscripts data-previous-space-width='0.7'>
				<mi mathvariant='normal'>C</mi>
				<mprescripts></mprescripts>
				<none></none>
				<mo>&#x2218;</mo>
			</mmultiscripts>
			</mrow></math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
    fn roman_like_letter_with_nbsp_after_number() -> Result<()> {
        let test_str = "<math><mn>2</mn><mi>C&#xA0;</mi></math>";
        let target_str = "<math><mrow data-changed='added'>
			<mn>2</mn>
			<mo data-changed='added'>&#x2062;</mo>
			<mi>C&#xA0;</mi>
			</mrow></math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
    fn roman_numeral_with_nbsp() -> Result<()> {
        let test_str = "<math><mi>XII&#xA0;</mi></math>";
        let target_str = "<math><mn data-roman-numeral='true' data-number='12'>XII&#xA0;</mn></math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
    fn roman_numeral_with_leading_nbsp() -> Result<()> {
        let test_str = "<math><mi>&#xA0;XII</mi></math>";
        let target_str = "<math><mn data-roman-numeral='true' data-number='12'>&#xA0;XII</mn></math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
    fn roman_numeral_context_with_nbsp() -> Result<()> {
        let test_str = "<math><mi>C&#xA0;</mi><mo>+</mo><mi>X</mi></math>";
        let target_str = "<math><mrow data-changed='added'>
			<mn data-roman-numeral='true' data-number='100'>C&#xA0;</mn>
			<mo>+</mo>
			<mn data-roman-numeral='true' data-number='10'>X</mn>
			</mrow></math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}
	
	#[test]
    fn roman_numeral_context() -> Result<()> {
        let test_str = "<math><mi>vi</mi><mo>-</mo><mi mathvariant='normal'>i</mi><mo>=</mo><mtext>v</mtext></math>";
        let target_str = "<math>
			<mrow data-changed='added'>
				<mrow data-changed='added'>
				<mn data-roman-numeral='true' data-number='6'>vi</mn>
				<mo>-</mo>
				<mn mathvariant='normal' data-roman-numeral='true' data-number='1'>i</mn>
				</mrow>
				<mo>=</mo>
				<mn data-roman-numeral='true' data-number='5'>v</mn>
			</mrow>
		</math>";
        return are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
    fn not_roman_numeral() -> Result<()> {
        let test_str = "<math><mtext>cm</mtext></math>";
		// shouldn't change
        let target_str = "<math><mtext>cm</mtext></math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
    fn digit_block_binary() -> Result<()> {
        let test_str = "<math><mo>(</mo><mn>0110</mn><mspace width=\"thickmathspace\"></mspace><mn>1110</mn><mspace width=\"thickmathspace\"></mspace><mn>0110</mn><mo>)</mo></math>";
        let target_str = " <math>
				<mrow data-changed='added'>
				<mo>(</mo>
				<mn>0110\u{00A0}1110\u{00A0}0110</mn>
				<mo>)</mo>
				</mrow>
			</math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
    fn digit_block_decimal() -> Result<()> {
        let test_str = "<math><mn>8</mn><mo>,</mo><mn>123</mn><mo>,</mo><mn>456</mn><mo>+</mo>
								    <mn>4</mn><mo>.</mo><mn>32</mn></math>";
        let target_str = " <math>
				<mrow data-changed='added'>
				<mn>8,123,456</mn>
				<mo>+</mo>
				<mn>4.32</mn>
				</mrow>
			</math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}
	#[test]
    fn digit_block_comma() -> Result<()> {
        let test_str = "<math><mn>8</mn><mo>.</mo><mn>123</mn><mo>.</mo><mn>456</mn><mo>+</mo>
								    <mn>4</mn><mo>,</mo><mn>32</mn></math>";
        let target_str = " <math>
				<mrow data-changed='added'>
				<mn>8.123.456</mn>
				<mo>+</mo>
				<mn>4,32</mn>
				</mrow>
			</math>";
        are_strs_canonically_equal_with_locale(test_str, target_str, &[], ".", ", ")
	}

	#[test]
	fn digit_block_int() -> Result<()> {
        let test_str = "<math><mn>12</mn><mo>,</mo><mn>345</mn><mo>+</mo>
								    <mn>1</mn><mo>,</mo><mn>000</mn></math>";
        let target_str = " <math>
				<mrow data-changed='added'>
				<mn>12,345</mn>
				<mo>+</mo>
				<mn>1,000</mn>
				</mrow>
			</math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
	fn digit_block_non_ascii_int() -> Result<()> {
        let test_str = "<math><mn>𝟏𝟐</mn><mo>,</mo><mn>3𝟰𝟻</mn><mo>+</mo>
								    <mn>𝟙</mn><mo>,</mo><mn>𝟬𝟬𝟬</mn></math>";
        let target_str = " <math>
				<mrow data-changed='added'>
				<mn>𝟏𝟐,3𝟰𝟻</mn>
				<mo>+</mo>
				<mn>𝟙,𝟬𝟬𝟬</mn>
				</mrow>
			</math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
	fn digit_block_int_dots() -> Result<()> {
        let test_str = "<math><mn>12</mn><mo>.</mo><mn>345</mn><mo>+</mo>
								    <mn>1</mn><mo>.</mo><mn>000</mn></math>";
        let target_str = " <math>
				<mrow data-changed='added'>
				<mn>12.345</mn>
				<mo>+</mo>
				<mn>1.000</mn>
				</mrow>
			</math>";
        are_strs_canonically_equal_with_locale(test_str, target_str, &[], ".", ", ")
	}

	#[test]
    fn digit_block_decimal_pt() -> Result<()> {
        let test_str = "<math><mn>8</mn><mo>,</mo><mn>123</mn><mo>.</mo>
								<mo>+</mo><mn>4</mn><mo>.</mo>
								<mo>+</mo><mo>.</mo><mn>01</mn></math>";
        let target_str = " <math>
				<mrow data-changed='added'>
				<mn>8,123.</mn>
				<mo>+</mo>
				<mn>4.</mn>
				<mo>+</mo>
				<mn>.01</mn>
				</mrow>
			</math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
    fn number_with_decimal_pt() -> Result<()> {
		// this is output from WIRIS for "12.3"
        let test_str = "<math><mn>12</mn><mo>.</mo><mn>3</mn></math>";
        let target_str = "<math><mn>12.3</mn></math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
    fn number_with_comma_decimal_pt() -> Result<()> {
		// this is output from WIRIS for "12.3"
        let test_str = "<math><mn>12</mn><mo>,</mo><mn>3</mn></math>";
        let target_str = "<math><mn>12,3</mn></math>";
        are_strs_canonically_equal_with_locale(test_str, target_str, &[], ".", ", ")
	}

	#[test]
    fn addition_with_decimal_point_at_end() -> Result<()> {
		// in this case, the trailing "." is probably a decimal point" -- testing special case combine the "."
		// this comes from WIRIS
        let test_str = "<math><mn>1</mn><mo>.</mo><mn>3</mn><mo>+</mo><mn>2</mn><mo>.</mo></math>";
        let target_str = "<math><mrow data-changed='added'><mn>1.3</mn><mo>+</mo><mn>2.</mn></mrow></math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
    fn addition_with_decimal_point_at_end_and_comma_decimal_separator() -> Result<()> {
		// in this case, the trailing "." is probably a decimal point" -- testing special case combine the "."
		// this comes from WIRIS
        let test_str = "<math><mn>1</mn><mo>,</mo><mn>3</mn><mo>+</mo><mn>2</mn><mo>,</mo></math>";
        let target_str = "<math><mrow data-changed='added'><mn>1,3</mn><mo>+</mo><mn>2,</mn></mrow></math>";
        are_strs_canonically_equal_with_locale(test_str, target_str, &[], ".", ", ")
	}

	#[test]
    fn sequence_with_period() -> Result<()> {
		// in this case, we don't want "5." -- testing special case to avoid combining the period.
        let test_str = "<math><mn>1</mn><mo>,</mo><mn>3</mn><mo>,</mo><mn>5</mn><mo>.</mo></math>";
        let target_str = "<math><mrow data-changed='added'>
				<mrow data-changed='added'><mn>1</mn><mo>,</mo><mn>3</mn><mo>,</mo><mn>5</mn></mrow><mo>.</mo>
			</mrow></math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
    fn addition_decimal_pt() -> Result<()> {
        let test_str = "<math><mo>.</mo><mn>4</mn><mo>=</mo><mn>0</mn><mo>.</mo><mn>4</mn></math>";
        let target_str = "<math><mrow data-changed='added'><mn>.4</mn><mo>=</mo><mn>0.4</mn></mrow></math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
    fn fraction_decimal_pt() -> Result<()> {
        let test_str = "<math><mfrac><mrow><mn>1</mn><mo>.</mo></mrow><mrow><mn>2</mn><mo>.</mo></mrow></mfrac></math>";
        let target_str = "<math><mfrac><mn>1.</mn><mn>2.</mn></mfrac></math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
    fn fraction_decimal_pt_no_split() -> Result<()> {
		// don't split off the '.'
        let test_str = "<math><mfrac><mn>1.</mn><mn>2.</mn></mfrac></math>";
        let target_str = "<math><mfrac><mn>1.</mn><mn>2.</mn></mfrac></math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
    fn not_digit_block_parens() -> Result<()> {
        let test_str = "<math><mo>(</mo><mn>451</mn><mo>,</mo><mn>231</mn><mo>)</mo></math>";
        let target_str = " <math> <mrow data-changed='added'>
				<mo>(</mo>
				<mrow data-changed='added'>
				<mn>451</mn> <mo>,</mo> <mn>231</mn>
				</mrow>
				<mo>)</mo>
			</mrow></math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
    fn not_digit_block_parens_mrow() -> Result<()> {
        let test_str = "<math><mo>(</mo><mrow><mn>451</mn><mo>,</mo><mn>231</mn></mrow><mo>)</mo></math>";
        let target_str = " <math> <mrow data-changed='added'>
				<mo>(</mo>
				<mrow>
				<mn>451</mn> <mo>,</mo> <mn>231</mn>
				</mrow>
				<mo>)</mo>
			</mrow></math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
    fn not_digit_block_decimal() -> Result<()> {
		let test_str = "<math><mn>8</mn><mo>,</mo><mn>49</mn><mo>,</mo><mn>456</mn><mo>+</mo>
								    <mn>4</mn><mtext> </mtext><mn>32</mn><mo>+</mo>
									<mn>1</mn><mo>,</mo><mn>234</mn><mo>,</mo><mn>56</mn></math>";
        let target_str = "<math>
				<mrow data-changed='added'>
				<mn>8</mn>
				<mo>,</mo>
				<mn>49</mn>
				<mo>,</mo>
				<mrow data-changed='added'>
					<mn>456</mn>
					<mo>+</mo>
					<mrow data-changed='added'>
					<mn>4</mn>
					<mo data-changed='added'>&#x2062;</mo>
					<mn>32</mn>
					</mrow>
					<mo>+</mo>
					<mn>1</mn>
				</mrow>
				<mo>,</mo>
				<mn>234</mn>
				<mo>,</mo>
				<mn>56</mn>
				</mrow>
			</math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
    fn not_digit_block_ellipsis() -> Result<()> {
        let test_str = "<math><mrow><mn>8</mn><mo>,</mo><mn>123</mn><mo>,</mo><mn>456</mn><mo>,</mo>
								    <mi>…</mi></mrow></math>";
        let target_str = "<math>
		<mrow>
		  <mn>8</mn>
		  <mo>,</mo>
		  <mn>123</mn>
		  <mo>,</mo>
		  <mn>456</mn>
		  <mo>,</mo>
		  <mi>…</mi>
		</mrow>
	   </math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
    fn not_digit_block_negative_numbers_euro() -> Result<()> {
        let test_str = "<math><mrow>
			<mo>-</mo><mn>1</mn><mo>,</mo>
			<mo>-</mo><mn>2</mn><mo>,</mo>
			<mo>-</mo><mn>3</mn><mo>,</mo>
			<mo>&#x2026;</mo>
		</mrow></math>";
        let target_str = "<math><mrow>
				<mrow data-changed='added'>
					<mo>-</mo>
					<mn>1</mn>
				</mrow>
				<mo>,</mo>
				<mrow data-changed='added'>
					<mo>-</mo>
					<mn>2</mn>
				</mrow>
				<mo>,</mo>
				<mrow data-changed='added'>
					<mo>-</mo>
					<mn>3</mn>
				</mrow>
				<mo>,</mo>
				<mi>…</mi>
			</mrow></math>";
    	are_strs_canonically_equal_with_locale(test_str, target_str, &[], " .", ",")
	}

	#[test]
    fn negated_sign_is_composed() -> Result<()> {
        // A sign followed by U+0338 becomes the negated character when Unicode has one ("=" -> "≠", "→" -> "↛").
        let test_str = "<math><mi>x</mi><mo>=&#x338;</mo><mi>y</mi><mo>→&#x338;</mo><mi>z</mi></math>";
        let target_str = "<math><mrow data-changed='added'>
			<mi>x</mi><mo>≠</mo>
			<mrow data-changed='added'><mi>y</mi><mo>↛</mo><mi>z</mi></mrow>
			</mrow></math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
    fn ellipsis() -> Result<()> {
        let test_str = "<math><mn>5</mn><mo>,</mo><mo>.</mo><mo>.</mo><mo>.</mo><mo>,</mo><mn>8</mn><mo>,</mo>
				<mn>9</mn><mo>,</mo><mo>.</mo><mo>.</mo><mo>.</mo><mo>,</mo><mn>11</mn><mo>,</mo>
				<mn>5</mn><mo>,</mo><mo>.</mo><mo>.</mo><mo>,</mo><mn>8</mn>
			</math>";
        let target_str = "<math><mrow data-changed='added'>
			<mn>5</mn><mo>,</mo><mi>…</mi><mo>,</mo><mn>8</mn><mo>,</mo>
			<mn>9</mn><mo>,</mo><mi>…</mi><mo>,</mo><mn>11</mn><mo>,</mo>
			<mn>5</mn><mo>,</mo><mrow data-changed='added'><mo>.</mo><mo>.</mo></mrow>
			<mo>,</mo><mn>8</mn></mrow></math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
    fn ellipsis_in_one_mo() -> Result<()> {
        let test_str = "<math><mn>3</mn><mo>+</mo><mo>...</mo><mo>=</mo><mn>5</mn></math>";
        let target_str = "<math><mrow data-changed='added'>
			<mrow data-changed='added'><mn>3</mn><mo>+</mo><mi>…</mi></mrow>
			<mo>=</mo><mn>5</mn></mrow></math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
    fn ellipsis_in_mover() -> Result<()> {
        let test_str = "<math><mover><mi>x</mi><mo>…</mo></mover></math>";
        let target_str = "<math><mover><mi>x</mi><mi>…</mi></mover></math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
    fn three_dots_in_mover() -> Result<()> {
        let test_str = "<math><mover><mi>x</mi><mo>...</mo></mover></math>";
        let target_str = "<math><mover><mi>x</mi><mo>...</mo></mover></math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
    fn ellipsis_in_munder() -> Result<()> {
        let test_str = "<math><munder><mi>x</mi><mo>…</mo></munder></math>";
        let target_str = "<math><munder><mi>x</mi><mi>…</mi></munder></math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
    fn three_dots_in_munder() -> Result<()> {
        let test_str = "<math><munder><mi>x</mi><mo>...</mo></munder></math>";
        let target_str = "<math><munder><mi>x</mi><mi>…</mi></munder></math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}


	#[test]
    fn no_merge_271() -> Result<()> {
        let test_str = "<math><mrow><mo>{</mo>
				<mrow><mn>2</mn><mo>,</mo><mn>4</mn><mo>,</mo><mn>6</mn></mrow>
			<mo>}</mo></mrow></math>";
        let target_str = "<math><mrow><mo>{</mo>
				<mrow><mn>2</mn><mo>,</mo><mn>4</mn><mo>,</mo><mn>6</mn></mrow>
			<mo>}</mo></mrow></math>";
    	are_strs_canonically_equal_with_locale(test_str, target_str, &[], " .", ",")
	}

	#[test]
    fn not_digit_block_271() -> Result<()> {
        let test_str = "<math><mrow>
				<mi>…</mi><mo>,</mo>
				<mo>-</mo><mn>2</mn><mo>,</mo>
				<mo>-</mo><mn>1</mn><mo>,</mo>
				<mn>0</mn>
			</mrow></math>";
        let target_str = "<math> <mrow>
			<mi>…</mi>
			<mo>,</mo>
			<mrow data-changed='added'><mo>-</mo><mn>2</mn></mrow>
			<mo>,</mo>
			<mrow data-changed='added'><mo>-</mo><mn>1</mn></mrow>
			<mo>,</mo>
			<mn>0</mn>
			</mrow></math>";
    	are_strs_canonically_equal_with_locale(test_str, target_str, &[], " .", ",")
	}

	#[test]
	fn comma_list_of_four_numbers_with_decimal_comma() -> Result<()> {
		// With "," as the decimal separator, 1,2,3,4 has too many commas to be a number, so it is a list.
		// None of it should become a number -- before, "3,4" (after the second comma) was merged into one.
		let test_str = "<math><mn>1</mn><mo>,</mo><mn>2</mn><mo>,</mo><mn>3</mn><mo>,</mo><mn>4</mn></math>";
		let target_str = "<math><mrow data-changed='added'>
			<mn>1</mn><mo>,</mo><mn>2</mn><mo>,</mo><mn>3</mn><mo>,</mo><mn>4</mn>
			</mrow></math>";
		are_strs_canonically_equal_with_locale(test_str, target_str, &[], " .", ",")
	}

	#[test]
    fn merge_decimal_in_list_271() -> Result<()> {
        let test_str = "<math><mi>x</mi><mo>,</mo><mn>2</mn><mo>.</mo><mn>5</mn><mi>g</mi><mo>,</mo><mn>3</mn></math>";
        let target_str = "<math> <mrow data-changed='added'>
				<mi>x</mi>
				<mo>,</mo>
				<mrow data-changed='added'> <mn>2.5</mn> <mo data-changed='added'>&#x2062;</mo> <mi>g</mi> </mrow>
				<mo>,</mo>
				<mn>3</mn>
			</mrow> </math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
    fn primes_common() -> Result<()> {
        let test_str = "<math><msup><mn>5</mn><mo>'</mo></msup>
							<msup><mn>5</mn><mo>''</mo></msup>
							<msup><mn>8</mn><mrow><mo>'</mo><mo>'</mo></mrow></msup></math>";
        let target_str = "<math>
				<mrow data-changed='added'>
				<msup>
					<mn>5</mn>
					<mo>′</mo>
				</msup>
				<mo data-changed='added'>&#x2062;</mo>
				<msup>
					<mn>5</mn>
					<mo>″</mo>
				</msup>
				<mo data-changed='added'>&#x2062;</mo>
				<msup>
					<mn>8</mn>
					<mo>″</mo>
				</msup>
				</mrow>
			</math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
    fn prime_with_intent_not_script() -> Result<()> {
        // an author intent on the prime says how to read it, so it is not made a superscript
        let test_str = "<math><mrow intent='_minutes:postfix($m)'><mn arg='m'>30</mn><mo intent='minutes'>′</mo></mrow></math>";
        let target_str = "<math><mrow intent='_minutes:postfix($m)'><mn arg='m'>30</mn><mo intent='minutes'>′</mo></mrow></math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
    }

	#[test]
    fn primes_uncommon() -> Result<()> {
        let test_str = "<math><msup><mn>5</mn><mo>''′</mo></msup>
							<msup><mn>5</mn><mo>''''</mo></msup>
							<msup><mn>8</mn><mrow><mo>′</mo><mo>⁗</mo></mrow></msup></math>";
        let target_str = " <math>
				<mrow data-changed='added'>
				<msup>
					<mn>5</mn>
					<mo>‴</mo>
				</msup>
				<mo data-changed='added'>&#x2062;</mo>
				<msup>
					<mn>5</mn>
					<mo>⁗</mo>
				</msup>
				<mo data-changed='added'>&#x2062;</mo>
				<msup>
					<mn>8</mn>
					<mo>⁗′</mo>
				</msup>
				</mrow>
			</math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
    fn merge_mi_test() -> Result<()> {
        let test_str = "<math>
			<mi>c</mi><mi>o</mi><mi>s</mi><mo>=</mo>
			<mi>w</mi><mi>x</mi><mi>y</mi><mi>z</mi><mo>+</mo>
			<mi>n</mi><mi>a</mi><mi>x</mi><mo>+</mo>
  			<mi>i</mi><mi>ω</mi><mi>t</mi><mo>+</mo>
			<mi>f</mi><mi>l</mi><mi>o</mi><mi>w</mi><mo>+</mo>
			<mi>m</mi><mi>a</mi><mi>x</mi>
		</math> 
	";
        let target_str = "<math>
		<mrow data-changed='added'>
			<mi>cos</mi>
			<mo>=</mo>
			<mrow data-changed='added'>
				<mrow data-changed='added'>
					<mi>w</mi>
					<mo data-changed='added'>&#x2062;</mo>
					<mi>x</mi>
					<mo data-changed='added'>&#x2062;</mo>
					<mi>y</mi>
					<mo data-changed='added'>&#x2062;</mo>
					<mi>z</mi>
				</mrow>
				<mo>+</mo>
				<mrow data-changed='added'>
					<mi>n</mi>
					<mo data-changed='added'>&#x2062;</mo>
					<mi>a</mi>
					<mo data-changed='added'>&#x2062;</mo>
					<mi>x</mi>
				</mrow>
				<mo>+</mo>
				<mrow data-changed='added'>
					<mi>i</mi>
					<mo data-changed='added'>&#x2062;</mo>
					<mi>ω</mi>
					<mo data-changed='added'>&#x2062;</mo>
					<mi>t</mi>
				</mrow>
				<mo>+</mo>
				<mi>flow</mi>
				<mo>+</mo>
				<mi>max</mi>
			</mrow>
			</mrow>
		</math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	/// The letters of an integrand and its differential are variables, not a word ("xydy").
	#[test]
    fn dont_merge_differentials() -> Result<()> {
        let test_str = "<math><mo>∫</mo><mi>x</mi><mi>y</mi><mi>d</mi><mi>y</mi></math>";
        let target_str = "<math>
			<mrow data-changed='added'>
				<mo>∫</mo>
				<mrow data-changed='added'>
					<mi>x</mi>
					<mo data-changed='added'>&#x2062;</mo>
					<mi>y</mi>
					<mo data-changed='added'>&#x2062;</mo>
					<mi>d</mi>
					<mo data-changed='added'>&#x2062;</mo>
					<mi>y</mi>
				</mrow>
			</mrow>
		</math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])?;

		// "dx" is enough: no integral is needed
        let test_str = "<math><mi>d</mi><mi>A</mi><mo>=</mo><mi>d</mi><mi>x</mi><mi>d</mi><mi>y</mi></math>";
        let target_str = "<math>
			<mrow data-changed='added'>
				<mrow data-changed='added'>
					<mi>d</mi>
					<mo data-changed='added'>&#x2062;</mo>
					<mi>A</mi>
				</mrow>
				<mo>=</mo>
				<mrow data-changed='added'>
					<mi>d</mi>
					<mo data-changed='added'>&#x2062;</mo>
					<mi>x</mi>
					<mo data-changed='added'>&#x2062;</mo>
					<mi>d</mi>
					<mo data-changed='added'>&#x2062;</mo>
					<mi>y</mi>
				</mrow>
			</mrow>
		</math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	/// Words that end like a differential ("side") are still merged if they aren't in an integral, e.g., after its "=".
	#[test]
    fn merge_words_that_end_like_differentials() -> Result<()> {
        let test_str = "<math><mo>∫</mo><mi>v</mi><mi>d</mi><mi>t</mi><mo>=</mo>
			<mi>s</mi><mi>i</mi><mi>d</mi><mi>e</mi></math>";
        let target_str = "<math>
			<mrow data-changed='added'>
				<mrow data-changed='added'>
					<mo>∫</mo>
					<mrow data-changed='added'>
						<mi>v</mi>
						<mo data-changed='added'>&#x2062;</mo>
						<mi>d</mi>
						<mo data-changed='added'>&#x2062;</mo>
						<mi>t</mi>
					</mrow>
				</mrow>
				<mo>=</mo>
				<mi>side</mi>
			</mrow>
		</math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
    fn merge_mi_with_script_test() -> Result<()> {
        let test_str = "<math>
			<mi>c</mi><mi>o</mi><msup><mi>s</mi><mn>2</mn></msup><mi>y</mi><mo>=</mo>
			<mi>l</mi><mi>o</mi><msup><mi>g</mi><mn>2</mn></msup><mi>y</mi><mo>+</mo>
			<mi>d</mi><mi>a</mi><msup><mi>g</mi><mn>2</mn></msup>
		</math>";
        let target_str = "<math>
				<mrow data-changed='added'>
					<mrow data-changed='added'>
						<msup>
							<mi>cos</mi>
							<mn>2</mn>
						</msup>
						<mo data-changed='added'>&#x2061;</mo>
						<mi>y</mi>
					</mrow>
					<mo>=</mo>
					<mrow data-changed='added'>
						<mrow data-changed='added'>
							<msup>
								<mi>log</mi>
								<mn>2</mn>
							</msup>
							<mo data-changed='added'>&#x2061;</mo>
							<mi>y</mi>
						</mrow>
						<mo>+</mo>
						<mrow data-changed='added'>
							<mi>d</mi>
							<mo data-changed='added'>&#x2062;</mo>
							<mi>a</mi>
							<mo data-changed='added'>&#x2062;</mo>
							<msup>
								<mi>g</mi>
								<mn>2</mn>
							</msup>
						</mrow>
					</mrow>
				</mrow>
			</math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
    fn merge_mi_with_script_bug_333_test() -> Result<()> {
        let test_str = "<math>
			<mi>l</mi><mi>o</mi><msub><mrow><mi>g</mi></mrow><mrow><mn>2</mn></mrow></msub><mo>=</mo>
			<mi>l</mi><mi>i</mi><msub><mrow><mi>m</mi></mrow><mrow><mi>n</mi><mo>→</mo><mi>∞</mi></mrow></msub>
		</math> 
	";
        let target_str = " <math>
				<mrow data-changed='added'>
				<msub>
					<mi>log</mi>
					<mn>2</mn>
				</msub>
				<mo>=</mo>
				<msub>
					<mi>lim</mi>
					<mrow>
					<mi>n</mi>
					<mo>→</mo>
					<mi>∞</mi>
					</mrow>
				</msub>
				</mrow>
			</math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
    fn merge_mi_bug_545() -> Result<()> {
        let test_str = "<math><mi>S</mi><mi>I</mi><msup><mi>N</mi><mrow><mo>-</mo><mn>1</mn></mrow></msup></math>";
        let target_str = "<math><msup><mi mathvariant='normal'>SIN</mi><mrow><mo>-</mo><mn>1</mn></mrow></msup></math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
	fn exists_unique() -> Result<()> {
		// "∃!" (there exists a unique) is written as two elements. They are merged into one prefix operator, so the "!"
		//   isn't a factorial, even if it is marked as postfix (Temml). A "!" after the variable is still a factorial.
		let test_str = "<math><mi>∃</mi><mo form='postfix'>!</mo><mi>n</mi><mo>∈</mo><mi>A</mi></math>";
		let target_str = "<math><mrow><mo>∃!</mo><mrow><mi>n</mi><mo>∈</mo><mi>A</mi></mrow></mrow></math>";
		are_strs_canonically_equal_result(test_str, target_str, &["data-changed"])?;
		let test_str = "<math><mo>∃</mo><mi>n</mi><mo>!</mo></math>";
		let target_str = "<math><mrow><mo>∃</mo><mrow><mi>n</mi><mo>!</mo></mrow></mrow></math>";
		return are_strs_canonically_equal_result(test_str, target_str, &["data-changed"]);
	}

	#[test]
	fn exists_unique_with_script() -> Result<()> {
		// The "!" is the base of the script. The merged operator replaces it.
		let test_str = "<math><mo>∃</mo><msub><mo>!</mo><mi>x</mi></msub><mi>P</mi></math>";
		let target_str = "<math><mrow><msub><mo>∃!</mo><mi>x</mi></msub><mi>P</mi></mrow></math>";
		return are_strs_canonically_equal_result(test_str, target_str, &["data-changed"]);
	}

	#[test]
	fn exists_unique_skips_intent() -> Result<()> {
		// An intent on either part must stay on its own element, so they aren't merged.
		let test_str = "<math><mo>∃</mo><mo intent='bang'>!</mo><mi>x</mi></math>";
		let target_str = "<math><mrow><mo>∃</mo><mrow><mo intent='bang'>!</mo><mi>x</mi></mrow></mrow></math>";
		are_strs_canonically_equal_result(test_str, target_str, &["data-changed"])?;
		// The same is true for an intent on a script whose base is "!": it doesn't include the "∃".
		let test_str = "<math><mo>∃</mo><msub intent='bang'><mo>!</mo><mi>x</mi></msub><mi>P</mi></math>";
		let target_str = "<math><mrow><mo>∃</mo><mrow><msub intent='bang'><mo>!</mo><mi>x</mi></msub><mi>P</mi></mrow></mrow></math>";
		return are_strs_canonically_equal_result(test_str, target_str, &["data-changed"]);
	}

	#[test]
	fn merge_mi_skips_arg_and_intent() -> Result<()> {
		// An mi with arg/intent must stay its own node, so "c o s" is not merged into "cos".
		let test_str = "<math>
			<mi>c</mi><mi arg='x'>o</mi><mi>s</mi><mo>=</mo>
			<mi intent=':unit'>m</mi><mi>a</mi><mi>x</mi>
		</math>";
		let target_str = "<math>
			<mrow data-changed='added'>
				<mrow data-changed='added'>
					<mi>c</mi>
					<mo data-changed='added'>&#x2062;</mo>
					<mi arg='x'>o</mi>
					<mo data-changed='added'>&#x2062;</mo>
					<mi>s</mi>
				</mrow>
				<mo>=</mo>
				<mrow data-changed='added'>
					<mi intent=':unit'>m</mi>
					<mo data-changed='added'>&#x2062;</mo>
					<mi>a</mi>
					<mo data-changed='added'>&#x2062;</mo>
					<mi>x</mi>
				</mrow>
			</mrow>
		</math>";
		are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
	fn unit_intent_propagates_to_leaves() -> Result<()> {
		// Property-only :unit on an mrow is pushed to mi leaves, including script bases.
		// Containers are not marked here; that happens on the intent tree.
		let test_str = "<math>
			<mrow intent=':unit'>
				<mi>W</mi>
				<mo>/</mo>
				<msup>
					<mi>m</mi>
					<mn>2</mn>
				</msup>
			</mrow>
		</math>";
		let target_str = "<math>
			<mrow intent=':unit'>
				<mi intent=':unit'>W</mi>
				<mo>/</mo>
				<msup>
					<mi intent=':unit'>m</mi>
					<mn>2</mn>
				</msup>
			</mrow>
		</math>";
		are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
	fn has_intent_concept_name_and_property() -> Result<()> {
		// A value with a leading ":" is a property; without one it is the concept name. The match is exact, and the
		// arguments of the intent don't count.
		let has = |intent: &str, value: &str| {
			let package = sxd_document_no_unsafe::Package::new();
			let el = create_mathml_element(&package.as_document(), "mi");
			el.set_attribute_value(INTENT_ATTR, intent);
			return has_intent(el, value);
		};
		assert!(has(":unit", ":unit"));
		assert!(has(" :other : unit ", ":unit"));
		assert!(has("minute:unit", ":unit"));
		assert!(has("minute:unit", "minute"));
		assert!(has("power:unit($x, 2)", ":unit"));
		assert!(has("blank", "blank"));
		assert!(!has("blank", ":blank"));
		assert!(!has(":blank", "blank"));
		assert!(!has(":units", ":unit"));
		assert!(!has("power($x:unit, 2)", ":unit"));
		let package = sxd_document_no_unsafe::Package::new();
		assert!(!has_intent(create_mathml_element(&package.as_document(), "mi"), ":unit"));
		return Ok(());
	}

	#[test]
	fn unit_is_not_function_name() -> Result<()> {
		// "min" and "sec" are function names, but not when they are marked as units: they are multiplied by the number
		// before them, with or without a script, and don't take what follows as an argument.
		let test_str = "<math>
			<mn>5</mn><mi intent=':unit'>min</mi><mo>+</mo><mn>3</mn><msup><mi intent=':unit'>sec</mi><mn>2</mn></msup><mo>-</mo><mi>x</mi>
		</math>";
		let target_str = "<math>
			<mrow data-changed='added'>
				<mrow data-changed='added'>
					<mn>5</mn><mo data-changed='added'>&#x2062;</mo><mi intent=':unit'>min</mi>
				</mrow>
				<mo>+</mo>
				<mrow data-changed='added'>
					<mn>3</mn><mo data-changed='added'>&#x2062;</mo>
					<msup><mi intent=':unit'>sec</mi><mn>2</mn></msup>
				</mrow>
				<mo>-</mo>
				<mi>x</mi>
			</mrow>
		</math>";
		are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
	fn unit_intent_propagates_to_juxtaposed_mis() -> Result<()> {
		// Juxtaposed unit letters stay separate (intent blocks merge) with invisible times.
		let test_str = "<math>
			<mrow intent=':unit'>
				<mi>W</mi>
				<mi>h</mi>
			</mrow>
		</math>";
		let target_str = "<math>
			<mrow intent=':unit'>
				<mi intent=':unit'>W</mi>
				<mo data-changed='added'>&#x2062;</mo>
				<mi intent=':unit'>h</mi>
			</mrow>
		</math>";
		are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	/// "N" and the base of the next script look like "Na", so they are merged, but this isn't chemistry.
	/// When that is undone, the "N" must go back in front of the script, not into its base.
	#[test]
	fn chem_element_merged_into_script_is_unmerged() -> Result<()> {
		for (script, expected_script) in [
			("<msup><mi>a</mi><mn>2</mn></msup>", "<msup><mi>a</mi><mn>2</mn></msup>"),
			("<msub><mi>a</mi><mi>n</mi></msub>", "<msub><mi>a</mi><mi>n</mi></msub>"),
			("<mover><mi>a</mi><mo>−</mo></mover>", "<mover><mi>a</mi><mo>¯</mo></mover>"),
		] {
			let test_str = format!("<math><mi>N</mi>{script}</math>");
			let target_str = format!("<math><mrow data-changed='added'><mi>N</mi><mo data-changed='added'>&#x2062;</mo>{expected_script}</mrow></math>");
			are_strs_canonically_equal_result(&test_str, &target_str, &[])?;
			// the row has only the script in it while the letters are merged
			let test_str = format!("<math><mfrac><mrow><mi>N</mi>{script}</mrow><mn>2</mn></mfrac></math>");
			let target_str = format!("<math><mfrac><mrow><mi>N</mi><mo data-changed='added'>&#x2062;</mo>{expected_script}</mrow><mn>2</mn></mfrac></math>");
			are_strs_canonically_equal_result(&test_str, &target_str, &[])?;
		}
		// here both letters are in the base, so they must stay there
		let test_str = "<math><msup><mrow><mi>N</mi><mi>a</mi></mrow><mn>2</mn></msup></math>";
		let target_str = "<math><msup><mrow><mi>N</mi><mo data-changed='added'>&#x2062;</mo><mi>a</mi></mrow><mn>2</mn></msup></math>";
		return are_strs_canonically_equal_result(test_str, target_str, &[]);
	}

	#[test]
	fn merge_chem_element_skips_arg_and_intent() -> Result<()> {
		// "N"+"a" would normally become Na; arg/intent must block that merge.
		let test_str = "<math>
			<mi>N</mi><mi arg='a'>a</mi><mo>+</mo>
			<mi intent=':chemical-element'>C</mi><mi>l</mi>
		</math>";
		let target_str = "<math>
			<mrow data-changed='added'>
				<mrow data-changed='added'>
					<mi>N</mi>
					<mo data-changed='added'>&#x2062;</mo>
					<mi arg='a'>a</mi>
				</mrow>
				<mo>+</mo>
				<mrow data-changed='added'>
					<mi intent=':chemical-element'>C</mi>
					<mo data-changed='added'>&#x2062;</mo>
					<mi>l</mi>
				</mrow>
			</mrow>
		</math>";
		are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
    fn parent_bug_94() -> Result<()> {
		// This is a test to make sure the crash in the bug report doesn't happen.
		// Note: in the bug, they behavior they would like is a single mn with content "0.02"
		// However, TeX input "1 2 3" will produce three consecutive <mn>s, so merging <mn>s isn't good in general
		// This test 
        let test_str = "	<math>
			<mrow>
				<msqrt>
					<mrow>
						<mstyle mathvariant='bold' mathsize='normal'><mn>0</mn></mstyle>
						<mstyle mathvariant='bold' mathsize='normal'><mo>.</mo><mn>0</mn><mn>2</mn></mstyle>
					</mrow>
				</msqrt>
			</mrow>
		</math>
		";
    	let target_str = "<math>
			<msqrt>
				<mn mathsize='normal' mathvariant='bold' data-changed='added'>0.02</mn>
			</msqrt>
		</math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
	fn mstyle_merge_bug_272() -> Result<()> {
        let test_str = r#"<math>
			<msup>
				<mstyle mathvariant="bold" mathsize="normal">
					<mn>6</mn>
				</mstyle>
				<mstyle mathvariant="bold" mathsize="normal">
					<mn>9</mn>
				</mstyle>
			</msup>
		</math>"#;
    	let target_str = "<math>
			<msup>
			<mn mathsize='normal' mathvariant='bold'>𝟔</mn>
			<mn mathsize='normal' mathvariant='bold'>𝟗</mn>
			</msup>
		</math>";
		are_strs_canonically_equal_result(test_str, target_str, &[])
	}


	#[test]
	fn munder_mspace_bug_296() -> Result<()> {
		// this was a "typo" bug that should have looking embellished base
        let test_str = r#"<math>
			<mrow><mn>5</mn><mfrac><mn>9</mn><mrow><mn>10</mn></mrow></mfrac>
				<munder accentunder="true"><mspace width="2.7em" /><mo stretchy="true">_</mo></munder>
				</mrow></math>"#;
    	let target_str = "<math><mrow>
				<mrow data-changed='added'>
					<mn>5</mn>
					<mo data-changed='added'>&#x2064;</mo>
					<mfrac> <mn>9</mn><mn>10</mn> </mfrac>
				</mrow>
				<munder accentunder='true'>
					<mo width='2.7em' data-changed='was-mspace' data-width='2.7' data-empty-in-2D='true' data-function-likelihood='false'> </mo>
					<mo stretchy='true'>¯</mo>
				</munder>
			</mrow></math>";
		are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
	fn zero_lengths_with_units() -> Result<()> {
		// A zero length with a unit becomes "0": a nonzero length and a text attribute don't change.
		let test_str = r#"<math><mo lspace="0em" rspace="0.5em" alttext="0px">+</mo></math>"#;
		let target_str = "<math><mo lspace='0' rspace='0.5em' alttext='0px'>+</mo></math>";
		are_strs_canonically_equal_result(test_str, target_str, &["data-changed"])
	}

	#[test]
	fn zero_linethickness_with_unit() -> Result<()> {
		// Temml writes linethickness="0px" for \binom: it becomes "0" so that the rules see a binomial coefficient.
		let test_str = r#"<math><mo>(</mo><mfrac linethickness="0px"><mi>n</mi><mi>k</mi></mfrac><mo>)</mo></math>"#;
		let target_str = "<math><mrow><mo>(</mo><mfrac linethickness='0'><mi>n</mi><mi>k</mi></mfrac><mo>)</mo></mrow></math>";
		are_strs_canonically_equal_result(test_str, target_str, &["data-changed"])
	}

	#[test]
	fn number_list_in_one_mn_is_split() -> Result<()> {
		// Temml puts "0,1" (no space after the comma) into one mn: in brackets, it is a list of two numbers.
		let test_str = r#"<math><mo>[</mo><mn>0,1</mn><mo>]</mo></math>"#;
		let target_str = "<math><mrow><mo>[</mo><mrow><mn>0</mn><mo>,</mo><mn>1</mn></mrow><mo>]</mo></mrow></math>";
		are_strs_canonically_equal_result(test_str, target_str, &["data-changed"])
	}

	#[test]
	fn long_number_list_in_one_mn_is_split() -> Result<()> {
		// "1,2,3" can't be a number, wherever it is.
		let test_str = r#"<math><mn>1,2,3</mn></math>"#;
		let target_str = "<math><mrow><mn>1</mn><mo>,</mo><mn>2</mn><mo>,</mo><mn>3</mn></mrow></math>";
		are_strs_canonically_equal_result(test_str, target_str, &["data-changed"])
	}

	#[test]
	fn number_with_commas_is_not_split() -> Result<()> {
		// Digit groups ("1,000") make a number, and "0,1" outside of a list might be a number with a decimal comma.
		let test_str = r#"<math><mn>1,000</mn><mo>+</mo><mn>0,1</mn></math>"#;
		let target_str = "<math><mrow><mn>1,000</mn><mo>+</mo><mn>0,1</mn></mrow></math>";
		are_strs_canonically_equal_result(test_str, target_str, &["data-changed"])
	}

	#[test]
	fn postfix_question_mark_is_omission() -> Result<()> {
		// Temml says every "?" is postfix, but here it is an omission after "=", not punctuation that ends "5 =".
		//   Without the form attribute, the "?" is part of what is on the right of "=".
		let test_str = r#"<math><mn>5</mn><mo>=</mo><mo form="postfix">?</mo><mo>.</mo></math>"#;
		let target_str = "<math><mrow><mn>5</mn><mo>=</mo><mrow><mo>?</mo><mo>.</mo></mrow></mrow></math>";
		are_strs_canonically_equal_result(test_str, target_str, &["data-changed"])
	}

	#[test]
	fn function_apply_in_script_base() -> Result<()> {
		// KaTeX puts the function application of "\sin^2 x" into the base of the msup: it is moved to after the msup.
		let test_str = r#"<math><msup><mrow><mi>sin</mi><mo>&#x2061;</mo></mrow><mn>2</mn></msup><mi>x</mi></math>"#;
		let target_str = "<math><mrow><msup><mi>sin</mi><mn>2</mn></msup><mo>&#x2061;</mo><mi>x</mi></mrow></math>";
		are_strs_canonically_equal_result(test_str, target_str, &["data-changed"])
	}

	#[test]
	fn katex_mathrm_word() -> Result<()> {
		// KaTeX writes "\mathrm{SD}" as separate upright letters in an mrow: from KaTeX (the TeX annotation and no
		// other converter's markers), they are one word.
		let test_str = r#"<math><semantics><mrow><mrow><mi mathvariant="normal">S</mi><mi mathvariant="normal">D</mi></mrow>
				<mo>=</mo><mn>2</mn></mrow><annotation encoding="application/x-tex">\mathrm{SD}=2</annotation></semantics></math>"#;
		let target_str = "<math><mrow><mi>SD</mi><mo>=</mo><mn>2</mn></mrow></math>";
		are_strs_canonically_equal_result(test_str, target_str, &["data-changed", "data-annotation-application_slash_x-tex"])
	}

	#[test]
	fn upright_letters_not_from_katex() -> Result<()> {
		// Without KaTeX's markers, an mrow of upright letters might be separate letters, so they are left alone.
		let test_str = r#"<math><mrow><mi mathvariant="normal">S</mi><mi mathvariant="normal">D</mi></mrow><mo>=</mo><mn>2</mn></math>"#;
		let target_str = "<math><mrow>
				<mrow><mi mathvariant='normal'>S</mi><mo>&#x2063;</mo><mi mathvariant='normal'>D</mi></mrow>
				<mo>=</mo><mn>2</mn></mrow></math>";
		are_strs_canonically_equal_result(test_str, target_str, &["data-changed"])
	}

	#[test]
	fn mathjax_braced_comma_in_number() -> Result<()> {
		// MathJax writes "94{,}237" with the comma in an mrow marked as ORD: it is a digit-group separator.
		let test_str = r#"<math><mn>94</mn><mrow data-mjx-texclass="ORD"><mo>,</mo></mrow><mn>237</mn></math>"#;
		let target_str = "<math><mn>94,237</mn></math>";
		are_strs_canonically_equal_result(test_str, target_str, &["data-changed"])
	}

	#[test]
	fn period_after_number_is_split_off() -> Result<()> {
		// Temml puts the period that ends a sentence into the number ("98.6."): a number can't have two decimal points.
		let test_str = r#"<math><mn>98.6.</mn></math>"#;
		let target_str = "<math><mrow><mn>98.6</mn><mo>.</mo></mrow></math>";
		are_strs_canonically_equal_result(test_str, target_str, &["data-changed"])
	}

	#[test]
	fn parse_scripted_open_paren_439() -> Result<()> {
		// this was a "typo" bug that should have looking embellished base
        let test_str = r#"<math><mrow><msub><mo>(</mo><mn>2</mn></msub><mo>)</mo></mrow></math>"#;
    	let target_str = "<math><mrow><msub><mo>(</mo><mn>2</mn></msub><mo>)</mo></mrow></math>";
		are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	/// mhchem builds "<=>", "<=>>", "<<=>" out of harpoons and "-"s. They become one character that is a relation, whatever
	/// elements the pieces are in (see issue #60) and whether or not there is a "data-latex".
	#[test]
	fn mhchem_built_up_equilibrium_arrows() -> Result<()> {
		let with_arrow = |arrow: &str| format!("<math><mrow><mn>3</mn><mi>x</mi>{arrow}<mn>2</mn><mi>y</mi></mrow></math>");
		let is_canonicalized_to = |built_up: &str, arrow: &str| {
			let target = format!("<math><mrow>
						<mrow data-changed='added'><mn>3</mn><mo data-changed='added'>&#x2062;</mo><mi>x</mi></mrow>
						<mo stretchy='true'>{arrow}</mo>
						<mrow data-changed='added'><mn>2</mn><mo data-changed='added'>&#x2062;</mo><mi>y</mi></mrow></mrow></math>");
			return are_strs_canonically_equal_result(&with_arrow(built_up), &target, &[]);
		};
		is_canonicalized_to("<mover><mrow><mo>↽</mo><mo>−</mo></mrow><mrow><mo>−</mo><mo>⇀</mo></mrow></mover>", "\u{1F8D1}")?;
		is_canonicalized_to("<mover><mo>↽</mo><mrow><mo>-</mo><mo>⇀</mo></mrow></mover>", "\u{1F8D2}")?;
		// the short harpoon has a hidden "-"
		is_canonicalized_to("<mover><mrow><mo>↽</mo><mo>-</mo></mrow>
				<mrow><mpadded width='0'><mphantom><mo>-</mo></mphantom></mpadded><mo>⇀</mo></mrow></mover>", "\u{1F8D3}")?;
		// other wrappers, with negative spaces between the pieces
		is_canonicalized_to("<mrow><mover><mpadded height='0' depth='0'><mo>↽</mo><mspace width='-0.167em'/><mo>−</mo></mpadded>
				<mstyle displaystyle='false'><mo>−</mo><mspace width='-0.167em'/><mo>⇀</mo></mstyle></mover></mrow>", "\u{1F8D1}")?;
		return Ok( () );
	}

	/// A harpoon with something else over it isn't mhchem's equilibrium arrow, so it isn't changed.
	#[test]
	fn harpoon_with_label_is_not_equilibrium_arrow() -> Result<()> {
		let test_str = "<math><mrow><mi>x</mi><mover><mo>↽</mo><mi>k</mi></mover><mi>y</mi></mrow></math>";
		return are_strs_canonically_equal_result(test_str, test_str, &[]);
	}

	#[test]
	fn combining_arrows_1065() -> Result<()> {
		// KaTeX and math-core use combining arrows (e.g., U+20D7 for \vec) as the accent of mover/munder.
		// They should become the spacing arrows that the speech and braille rules look for.
		are_strs_canonically_equal_result(
			"<math><mover accent='true'><mi>F</mi><mo stretchy='false'>\u{20D7}</mo></mover></math>",
			"<math><mover accent='true'><mi>F</mi><mo stretchy='false'>\u{2192}</mo></mover></math>", &[])?;
		are_strs_canonically_equal_result(
			"<math><mover accent='true'><mi>F</mi><mo>\u{20D6}</mo></mover></math>",
			"<math><mover accent='true'><mi>F</mi><mo>\u{2190}</mo></mover></math>", &[])?;
		are_strs_canonically_equal_result(
			"<math><mover accent='true'><mi>F</mi><mo>\u{20E1}</mo></mover></math>",
			"<math><mover accent='true'><mi>F</mi><mo>\u{2194}</mo></mover></math>", &[])?;
		are_strs_canonically_equal_result(
			"<math><mover accent='true'><mi>F</mi><mo>\u{20D0}</mo></mover></math>",
			"<math><mover accent='true'><mi>F</mi><mo>\u{21BC}</mo></mover></math>", &[])?;
		are_strs_canonically_equal_result(
			"<math><mover accent='true'><mi>F</mi><mo>\u{20D1}</mo></mover></math>",
			"<math><mover accent='true'><mi>F</mi><mo>\u{21C0}</mo></mover></math>", &[])?;
		are_strs_canonically_equal_result(
			"<math><munder accentunder='true'><mi>F</mi><mo>\u{20D7}</mo></munder></math>",
			"<math><munder accentunder='true'><mi>F</mi><mo>\u{2192}</mo></munder></math>", &[])
	}

	#[test]
    fn lift_script() -> Result<()> {
        let test_str = "<math xmlns='http://www.w3.org/1998/Math/MathML' >
		<mrow>
		  <mstyle scriptlevel='0' displaystyle='true'>
			<mrow>
			  <msqrt>
				<munder>
				  <mo>∑<!-- ∑ --></mo>
				  <mrow>
					<mn>0</mn>
					<mo>≤<!-- ≤ --></mo>
					<mi>k</mi>
					<mo>≤<!-- ≤ --></mo>
					<mi>n</mi>
				  </mrow>
				</munder>
				<mrow>
				  <mo stretchy='false'>|</mo>
				</mrow>
				<msub>
				  <mi>a</mi>
				  <mrow>
					<mi>k</mi>
				  </mrow>
				</msub>
				<msup>
				  <mrow>
					<mo stretchy='false'>|</mo>
				  </mrow>
				  <mrow>
					<mn>2</mn>
				  </mrow>
				</msup>
			  </msqrt>
			</mrow>
		  </mstyle>
		</mrow>
	  </math>";
        let target_str = "<math>
		<msqrt scriptlevel='0' displaystyle='true'>
		  <mrow data-changed='added'>
			<munder>
			  <mo>∑</mo>
			  <mrow>
				<mn>0</mn>
				<mo>≤</mo>
				<mi>k</mi>
				<mo>≤</mo>
				<mi>n</mi>
			  </mrow>
			</munder>
			<msup>
			  <mrow data-changed='added'>
				<mo stretchy='false'>|</mo>
				<msub>
				  <mi>a</mi>
				  <mi>k</mi>
				</msub>
				<mo stretchy='false'>|</mo>
			  </mrow>
			  <mn>2</mn>
			</msup>
		  </mrow>
		</msqrt>
	   </math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
    fn pseudo_scripts() -> Result<()> {
        let test_str = "<math><mrow>
				<mi>cos</mi><mn>30</mn><mo>°</mo>
				<mi>sin</mi><mn>60</mn><mo>′</mo>
				</mrow></math>";
        let target_str = "<math>
		<mrow>
		  <mrow data-changed='added'>
			<mi>cos</mi>
			<mo data-changed='added'>&#x2061;</mo>
			<msup data-changed='added'><mn>30</mn><mo>°</mo></msup>
		  </mrow>
		  <mo data-changed='added'>&#x2062;</mo>
		  <mrow data-changed='added'>
			<mi>sin</mi>
			<mo data-changed='added'>&#x2061;</mo>
			<msup data-changed='added'><mn>60</mn><mo>′</mo></msup>
		  </mrow>
		</mrow>
	   </math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	/// A pseudo-script in its own mrow is still a superscript: `30<mrow>°</mrow>` is `msup(30, °)`.
	#[test]
	fn pseudo_scripts_in_mrow() -> Result<()> {
		let test_str = "<math><mrow><mn>30</mn><mrow><mo>°</mo></mrow><mo>+</mo><mn>1</mn></mrow></math>";
		let target_str = "<math><mrow><msup data-changed='added'><mn>30</mn><mo>°</mo></msup><mo>+</mo><mn>1</mn></mrow></math>";
		return are_strs_canonically_equal_result(test_str, target_str, &[]);
	}

	/// A pseudo-script in an mi or mn is a superscript like in an mo: `x<mi>³</mi>` is `msup(x, ³)`; a lone `<mn>³</mn>` stays as is.
	#[test]
	fn pseudo_scripts_mi_or_mn_as_mo() -> Result<()> {
		let test_str = "<math><mrow><mi>x</mi><mi>³</mi><mo>+</mo><mn>1</mn></mrow></math>";
		let target_str = "<math><mrow><msup data-changed='added'><mi>x</mi><mo>³</mo></msup><mo>+</mo><mn>1</mn></mrow></math>";
		are_strs_canonically_equal_result(test_str, target_str, &[])?;
		let mn_str = "<math><mrow><mn>10</mn><mn>³</mn></mrow></math>";
		let mn_target = "<math><msup data-changed='added'><mn>10</mn><mo>³</mo></msup></math>";
		are_strs_canonically_equal_result(mn_str, mn_target, &[])?;
		let lone_str = "<math><mn>³</mn></math>";
		return are_strs_canonically_equal_result(lone_str, lone_str, &[]);
	}

	/// A lone pseudo-script in an mi has nothing to split and is kept with its attributes (used to crash, issue #959).
	#[test]
	fn pseudo_scripts_lone_char_in_mi() -> Result<()> {
		let test_str = "<math><mrow><mn>1</mn><mi mathvariant='normal'>º</mi></mrow></math>";
		let target_str = "<math><mrow><mn>1</mn><mo data-changed='added'>&#x2062;</mo><mi mathvariant='normal'>º</mi></mrow></math>";
		return are_strs_canonically_equal_result(test_str, target_str, &[]);
	}

	/// The Unicode superscripts block (U+2070) are pseudo-scripts too: `x<mo>⁴</mo>` is `msup(x, ⁴)`.
	#[test]
	fn pseudo_scripts_unicode_superscripts() -> Result<()> {
		let test_str = "<math><mrow><mi>x</mi><mo>⁴</mo></mrow></math>";
		let target_str = "<math><msup data-changed='added'><mi>x</mi><mo>⁴</mo></msup></math>";
		return are_strs_canonically_equal_result(test_str, target_str, &[]);
	}

	/// Currency and its number bind before `/`: prefix `$5/l` and postfix `5€/l`.
	#[test]
	fn currency_amount_binds_before_solidus() -> Result<()> {
		let prefix = "<math><mrow><mi>$</mi><mn>5</mn><mo>/</mo><mi mathvariant='normal'>gal</mi></mrow></math>";
		let prefix_target = "<math><mrow>
			<mrow data-changed='added'>
				<mi>$</mi>
				<mo data-changed='added'>&#x2062;</mo>
				<mn>5</mn>
			</mrow>
			<mo>/</mo>
			<mi mathvariant='normal' intent=':unit'>gal</mi>
		</mrow></math>";
		are_strs_canonically_equal_result(prefix, prefix_target, &[])?;

		let postfix = "<math><mrow><mn>5</mn><mi>€</mi><mo>/</mo><mi mathvariant='normal'>l</mi></mrow></math>";
		let postfix_target = "<math><mrow>
			<mrow data-changed='added'>
				<mn>5</mn>
				<mo data-changed='added'>&#x2062;</mo>
				<mi intent=':unit'>€</mi>
			</mrow>
			<mo>/</mo>
			<mi mathvariant='normal' intent=':unit'>l</mi>
		</mrow></math>";
		return are_strs_canonically_equal_result(postfix, postfix_target, &[]);
	}

	#[test]
	fn pseudo_scripts_asterisk() -> Result<()> {
		let infix = "<math><mrow><mi>a</mi><mo>*</mo><mi>b</mi></mrow></math>";
		let infix_target = "<math><mrow><mi>a</mi><mo>*</mo><mi>b</mi></mrow></math>";
		are_strs_canonically_equal_result(infix, infix_target, &[])?;
		let postfix = "<math><mrow><mi>a</mi><mo>*</mo><mo>+</mo><mi>b</mi></mrow></math>";
		let postfix_target = "<math><mrow><msup data-changed='added'><mi>a</mi><mo>*</mo></msup><mo>+</mo><mi>b</mi></mrow></math>";
		return are_strs_canonically_equal_result(postfix, postfix_target, &[]);
	}

	#[test]
    fn pseudo_scripts_in_mi() -> Result<()> {
        let test_str = "<math><mrow><mi>p'</mi><mo>=</mo><mi>µ°C</mi></mrow></math>";
		// RHS is a known unit after '='; likely→confirm sets intent=':unit'.
        let target_str = "<math><mrow><msup><mi>p</mi><mo>′</mo></msup><mo>=</mo><mi intent=':unit'>µ°C</mi></mrow></math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])?;
		let double_prime = "<math><mi>p''</mi></math>";
		let double_prime_target = "<math><msup><mi>p</mi><mo>″</mo></msup></math>";
		are_strs_canonically_equal_result(double_prime, double_prime_target, &[])?;
		let primes = "<math><mi>p'q'</mi></math>";
		let primes_target = "<math><mrow data-changed='added'>
			<msup><mi>p</mi><mo>′</mo></msup><mo data-changed='added'>&#x2062;</mo><msup><mi>q</mi><mo>′</mo></msup>
		</mrow></math>";
		are_strs_canonically_equal_result(primes, primes_target, &[])?;
		let unit = "<math><mi>cm³</mi></math>";
		let unit_target = "<math><msup><mi>cm</mi><mo>³</mo></msup></math>";
		return are_strs_canonically_equal_result(unit, unit_target, &[]);
	}

	#[test]
    fn prescript_only() -> Result<()> {
        let test_str = "<math><msub><mtext/><mn>92</mn></msub><mi>U</mi></math>";
        // 92 is the atomic number of uranium, so this is chemistry
        let target_str = "<math><mmultiscripts data-chem-formula='6'><mi data-chem-element='1'>U</mi><mprescripts/> <mn>92</mn><none/> </mmultiscripts></math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
    fn pre_and_postscript_only() -> Result<()> {
        let test_str = "<math>
			<msub><mrow/><mn>0</mn></msub>
			<msub><mi>F</mi><mn>1</mn></msub>
			<mo stretchy='false'>(</mo>
			<mi>a</mi><mo>,</mo><mi>b</mi><mo>;</mo><mi>c</mi><mo>;</mo><mi>z</mi>
			<mo stretchy='false'>)</mo>
		</math>";
			let target_str = " <math>
			<mrow data-changed='added'>
			<mmultiscripts>
				<mi>F</mi>
				<mn>1</mn>
				<none></none>
				<mprescripts></mprescripts>
				<mn>0</mn>
				<none></none>
			</mmultiscripts>
			<mo data-changed='added'>&#x2061;</mo>
			<mrow data-changed='added'>
				<mo stretchy='false'>(</mo>
				<mrow data-changed='added'>
				<mrow data-changed='added'>
					<mi>a</mi>
					<mo>,</mo>
					<mi>b</mi>
				</mrow>
				<mo>;</mo>
				<mi>c</mi>
				<mo>;</mo>
				<mi>z</mi>
				</mrow>
				<mo stretchy='false'>)</mo>
			</mrow>
			</mrow>
		</math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
    fn pointless_nones_in_mmultiscripts() -> Result<()> {
        let test_str = "<math><mmultiscripts>
				<mtext>C</mtext>
				<none />
				<none />
				<mprescripts />
				<mn>6</mn>
				<mn>14</mn>
			</mmultiscripts></math>";
        let target_str = "<math>
		<mmultiscripts data-chem-formula='6'>
		<mtext data-chem-element='1'>C</mtext>
		<mprescripts></mprescripts>
		<mn>6</mn>
		<mn>14</mn>
		</mmultiscripts>
		</math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
    fn empty_mmultiscripts_485() -> Result<()> {
        let test_str = "<math><mmultiscripts>   </mmultiscripts></math>";
        let target_str = ""; // shouldn't get to the point of comparing because the input is illegal.
        let err = are_strs_canonically_equal_result(test_str, target_str, &[])
            .expect_err("empty mmultiscripts should be rejected");
        assert!(
            err.to_string().contains("mmultiscripts has the wrong number of children:\n <mmultiscripts></mmultiscripts>"),
            "unexpected error message: {err}"
        );
        Ok(())
	}

	#[test]
    fn empty_mmultiscripts_544() -> Result<()> {
        let test_str = "<math><mmultiscripts><mrow/><mprescripts></mprescripts><mrow/><mrow/></mmultiscripts></math>";
        let target_str = "<math> <mtext data-changed='empty_content' data-width='0'> </mtext></math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
    fn empty_mrows_in_mmultiscripts_306() -> Result<()> {
        let test_str = "<math display='block'>
			<mmultiscripts intent='_permutation:prefix(_of,$k,_from,$n)'>
				<mi>P</mi>
				<mi arg='k'>k</mi>
				<mrow/>
				<mprescripts/>
				<mrow/>
				<mi arg='n'>n</mi>
			</mmultiscripts>
		</math>";
        let target_str = "<math display='block'>
			<mmultiscripts intent='_permutation:prefix(_of,$k,_from,$n)'>
				<mi>P</mi>
				<mi arg='k'>k</mi>
				<none></none>
				<mprescripts></mprescripts>
				<none></none>
				<mi arg='n'>n</mi>
			</mmultiscripts>
		</math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}


	#[test]
    fn unpaired_scripts_in_mmultiscripts() -> Result<()> {
        // a script without a partner (sub or super?) is rejected; <none/> is the way to skip one
        let test_str = "<math><mmultiscripts><mi>C</mi><mi>k</mi><mprescripts/><mi>n</mi></mmultiscripts></math>";
        let target_str = ""; // shouldn't get to the point of comparing because the input is illegal.
        let err = are_strs_canonically_equal_result(test_str, target_str, &[])
            .expect_err("mmultiscripts with unpaired scripts should be rejected");
        assert!(
            err.to_string().contains("mmultiscripts has the wrong number of children:"),
            "unexpected error message: {err}"
        );
        return Ok(());
	}

	#[test]
    fn duplicate_mprescripts_in_mmultiscripts() -> Result<()> {
        let test_str = "<math><mmultiscripts><mi>C</mi><mi>k</mi><none/><mprescripts/><mprescripts/><mi>n</mi><none/></mmultiscripts></math>";
        let target_str = ""; // shouldn't get to the point of comparing because the input is illegal.
        let err = are_strs_canonically_equal_result(test_str, target_str, &[])
            .expect_err("mmultiscripts with two mprescripts should be rejected");
        assert!(
            err.to_string().contains("mmultiscripts has more than one mprescripts:"),
            "unexpected error message: {err}"
        );
        return Ok(());
	}

	#[test]
    fn tensor() -> Result<()> {
        let test_str = "<math>
				<msub><mi>R</mi><mi>i</mi></msub>
				<msup><mrow/><mi>j</mi></msup>
				<msub><mrow/><mi>k</mi></msub>
				<msub><mrow/><mi>l</mi></msub>
			</math>";
		let target_str = "<math>
			<mmultiscripts>
				<mi> R </mi>
				<mi> i </mi>
				<none/>
				<none/>
				<mi> j </mi>
				<mi> k </mi>
				<none/>
				<mi> l </mi>
				<none/>
			</mmultiscripts>
		</math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}


	#[test]
    fn test_nonascii_function_name() -> Result<()> {
        let test_str = r#"<math>
				<mi mathvariant="bold-italic">x</mi>
				<mo>=</mo>
				<mn>2</mn>
				<mrow>
				<mi>𝒔𝒊𝒏</mi>
				<mo>&#x2061;</mo>
				<mrow><mi mathvariant="bold-italic">t</mi></mrow>
				</mrow>
				<mo>-</mo>
				<mn>1</mn>
			</math>"#;
		let target_str = r#"<math>
			<mrow data-changed='added'>
			<mi mathvariant='bold-italic'>𝒙</mi>
			<mo>=</mo>
			<mrow data-changed='added'>
				<mrow data-changed='added'>
				<mn>2</mn>
				<mo data-changed='added'>&#x2062;</mo>
				<mrow>
					<mi>sin</mi>
					<mo>&#x2061;</mo>
					<mi mathvariant='bold-italic'>𝒕</mi>
				</mrow>
				</mrow>
				<mo>-</mo>
				<mn>1</mn>
			</mrow>
			</mrow>
		</math>"#;
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
    fn test_nonascii_function_name_as_chars() -> Result<()> {
        let test_str = r#"<math display="block">
			<mi>&#x1D499;</mi>
			<mo>=</mo>
			<mrow>
				<mrow>
					<mi>&#x1D484;</mi>
					<mi>&#x1D490;</mi>
					<mi>&#x1D494;</mi>
				</mrow>
				<mo>&#x2061;</mo>
				<mrow>
					<mi>&#x1D495;</mi>
				</mrow>
			</mrow>
			<mo>+</mo>
			<mn>&#x1D7D0;</mn>
		</math>"#;
		let target_str = r#"<math display='block'>
			<mrow data-changed='added'>
				<mi>𝒙</mi>
				<mo>=</mo>
				<mrow data-changed='added'>
					<mrow>
					<mi>cos</mi>
					<mo>&#x2061;</mo>
					<mi>𝒕</mi>
					</mrow>
					<mo>+</mo>
					<mn>𝟐</mn>
				</mrow>
			</mrow>
		</math>"#;
        are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	#[test]
	fn subscript_short_comma_list_not_merged_but_thousands_are() -> Result<()> {
		// With comma as decimal separator, short subscript lists like D_{1,3} are indexes, not decimals.
		let test_str = "<math><msub><mi>D</mi><mrow><mn>1</mn><mo>,</mo><mn>3</mn></mrow></msub></math>";
		let target_str = "<math><msub><mi>D</mi><mrow><mn>1</mn><mo>,</mo><mn>3</mn></mrow></msub></math>";
		are_strs_canonically_equal_with_locale(test_str, target_str, &[], ".", ",")?;

		// Longer groups in a subscript are still merged (thousands / long decimals), e.g. a_{1,234}.
		let test_str = "<math><msub><mi>a</mi><mrow><mn>1</mn><mo>,</mo><mn>234</mn></mrow></msub></math>";
		let target_str = "<math><msub><mi>a</mi><mn>1,234</mn></msub></math>";
		are_strs_canonically_equal_with_locale(test_str, target_str, &[], ".", ",")?;

		// Same thousands case with comma as a block separator.
		let test_str = "<math><msub><mi>a</mi><mrow><mn>1</mn><mo>,</mo><mn>234</mn></mrow></msub></math>";
		let target_str = "<math><msub><mi>a</mi><mn>1,234</mn></msub></math>";
		are_strs_canonically_equal_result(test_str, target_str, &[])
	}

	/// Parentheses that only group a unit numerator or denominator are marked, and the `mo` nodes stay.
	#[test]
	fn unit_grouping_parens_marked() -> Result<()> {
		use crate::interface::{get_element, set_preference, set_rules_dir, trim_element};
		set_rules_dir(abs_rules_dir_path())?;
		set_preference("Language", "en")?;
		crate::speech::SPEECH_RULES.with(|rules| rules.borrow_mut().read_files())?;
		assert_marked(r#"<math>
			<mn>5</mn>
			<mi intent=":unit">J</mi>
			<mo>/</mo>
			<mo>(</mo>
			<mi intent=":unit">kg</mi>
			<mo>·</mo>
			<mi intent=":unit">K</mi>
			<mo>)</mo>
		</math>"#, 2, true);
		assert_marked(r#"<math>
			<mo>(</mo>
			<mi intent=":unit">N</mi>
			<mo>·</mo>
			<mi intent=":unit">m</mi>
			<mo>)</mo>
			<mo>/</mo>
			<mi intent=":unit">s</mi>
		</math>"#, 2, true);
		assert_marked(r#"<math>
			<mo>(</mo><mi intent=":unit">N</mi><mo>·</mo><mi intent=":unit">m</mi><mo>)</mo>
			<mo>/</mo>
			<mo>(</mo><mi intent=":unit">kg</mi><mo>·</mo><mi intent=":unit">K</mi><mo>)</mo>
		</math>"#, 4, true);
		assert_marked(r#"<math>
			<mo>(</mo><mi>x</mi><mo>+</mo><mn>1</mn><mo>)</mo>
			<mo>/</mo>
			<mn>2</mn>
		</math>"#, 0, true);
		// Superscripts sit between the letters and the parenthesis group, so the gate looks one level further.
		assert_marked(r#"<math>
			<mo>(</mo>
			<msup><mi intent=":unit">m</mi><mn>2</mn></msup>
			<mo>·</mo>
			<msup><mi intent=":unit">s</mi><mn>2</mn></msup>
			<mo>)</mo>
			<mo>/</mo>
			<mi intent=":unit">J</mi>
		</math>"#, 2, true);
		return Ok(());

		fn assert_marked(expr: &str, n_marked: usize, paren_remains: bool) {
			let package = parser::parse(expr).expect("parse");
			let mathml = get_element(&package);
			trim_element(mathml, false);
			let mathml = canonicalize(mathml).expect("canonicalize");
			assert_eq!(count_attr(mathml, UNIT_GROUPING_ATTR), n_marked, "{}", crate::pretty_print::mml_to_string(mathml));
			assert_eq!(tree_has_open_paren(mathml), paren_remains);
		}

		fn count_attr(el: Element, attr: &str) -> usize {
			let mut n = if el.attribute(attr).is_some() { 1 } else { 0 };
			for child in el.children() {
				if let Some(child) = child.element() {
					n += count_attr(child, attr);
				}
			}
			return n;
		}

		fn tree_has_open_paren(el: Element) -> bool {
			if name(el) == "mo" && as_str!(as_text(el)) == "(" {
				return true;
			}
			for child in el.children() {
				if let Some(child) = child.element() &&
				   tree_has_open_paren(child) {
					return true;
				}
			}
			return false;
		}
	}

	#[test]
    fn menclose_top_and_bottom_lines() -> Result<()> {
		// A menclose with only a line on the top and/or bottom is the same as a mover/munder/munderover with a bar.
        let test_str = "<math><menclose notation='top'><mi>x</mi></menclose></math>";
        let target_str = "<math><mover><mi>x</mi><mo>¯</mo></mover></math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])?;
        let test_str = "<math><menclose notation=' bottom '><mi>x</mi><mo>+</mo><mi>y</mi></menclose></math>";
        let target_str = "<math><munder><mrow data-changed='added'><mi>x</mi><mo>+</mo><mi>y</mi></mrow><mo>¯</mo></munder></math>";
        are_strs_canonically_equal_result(test_str, target_str, &[])?;
        let test_str = "<math><menclose notation='bottom top'><mfrac><mn>3</mn><mn>2</mn></mfrac></menclose></math>";
        let target_str = "<math><munderover><mfrac><mn>3</mn><mn>2</mn></mfrac><mo>¯</mo><mo>¯</mo></munderover></math>";
        return are_strs_canonically_equal_result(test_str, target_str, &[]);
	}

	#[test]
    fn menclose_nested_top_lines() -> Result<()> {
		// A line inside of a line (a double bar) becomes nested movers.
        let test_str = "<math><menclose notation='top'><menclose notation='top'><mi>x</mi></menclose></menclose></math>";
        let target_str = "<math><mover><mover><mi>x</mi><mo>¯</mo></mover><mo>¯</mo></mover></math>";
        return are_strs_canonically_equal_result(test_str, target_str, &[]);
	}

	#[test]
    fn menclose_lines_with_other_notations_not_changed() -> Result<()> {
		// With any other notation (e.g., the actuarial symbol "top right"), it is still a menclose.
        let test_str = "<math><menclose notation='top right'><mi>n</mi></menclose><menclose notation='topline'><mi>x</mi></menclose></math>";
        let target_str = "<math><mrow data-changed='added'>
			<menclose notation='top right'><mi>n</mi></menclose>
			<mo data-changed='added'>&#x2062;</mo>
			<menclose notation='topline'><mi>x</mi></menclose>
		</mrow></math>";
        return are_strs_canonically_equal_result(test_str, target_str, &[]);
	}

	#[test]
    fn menclose_bottom_line_in_elementary_math_not_changed() -> Result<()> {
		// In elementary math, the line is part of a column's content, so it is still a menclose.
        let test_str = "<math><mstack><mscarries><menclose notation='bottom'><mn>1</mn></menclose><none/></mscarries><mn>52</mn></mstack></math>";
        let package = parser::parse(test_str).expect("parse");
        let mathml = crate::interface::get_element(&package);
        crate::interface::trim_element(mathml, false);
        let result = mml_to_string(canonicalize(mathml)?);
        assert!(result.contains("<menclose") && !result.contains("<munder"), "{}", result);
        return Ok(());
	}

	/// Different relations with the same priority share one mrow: "x<y=z" has the structure of "x=y=z".
	#[test]
    fn relations_are_nary() -> Result<()> {
        let test_str = "<math><mi>x</mi><mo>&lt;</mo><mi>y</mi><mo>+</mo><mn>1</mn><mo>=</mo><mi>z</mi><mo>≈</mo><mn>3</mn></math>";
        let target_str = "<math>
			<mrow data-changed='added'>
				<mi>x</mi>
				<mo>&lt;</mo>
				<mrow data-changed='added'><mi>y</mi><mo>+</mo><mn>1</mn></mrow>
				<mo>=</mo>
				<mi>z</mi>
				<mo>≈</mo>
				<mn>3</mn>
			</mrow>
		</math>";
		return are_strs_canonically_equal_result(test_str, target_str, &[]);
	}

	/// "∈", "⊂", etc., share one mrow with each other.
	#[test]
    fn set_relations_are_nary() -> Result<()> {
        let test_str = "<math><mi>x</mi><mo>∈</mo><mi>A</mi><mo>⊂</mo><mi>B</mi><mo>⊆</mo><mi>C</mi></math>";
        let target_str = "<math>
			<mrow data-changed='added'>
				<mi>x</mi><mo>∈</mo><mi>A</mi><mo>⊂</mo><mi>B</mi><mo>⊆</mo><mi>C</mi>
			</mrow>
		</math>";
		return are_strs_canonically_equal_result(test_str, target_str, &[]);
	}

	/// "∈" has a lower priority than "=", so they still nest.
	#[test]
    fn relations_with_different_priorities_nest() -> Result<()> {
        let test_str = "<math><mi>x</mi><mo>∈</mo><mi>A</mi><mo>=</mo><mi>B</mi></math>";
        let target_str = "<math>
			<mrow data-changed='added'>
				<mi>x</mi>
				<mo>∈</mo>
				<mrow data-changed='added'><mi>A</mi><mo>=</mo><mi>B</mi></mrow>
			</mrow>
		</math>";
		return are_strs_canonically_equal_result(test_str, target_str, &[]);
	}

	/// The operator dictionary gives "∥" the priority of "=", but bars are often fences, so they don't share an mrow
	/// with other relations.
	#[test]
    fn vertical_bar_is_not_nary_with_relations() -> Result<()> {
        let test_str = "<math><mi>a</mi><mo>∥</mo><mi>b</mi><mo>=</mo><mi>c</mi></math>";
        let target_str = "<math>
			<mrow data-changed='added'>
				<mi>a</mi>
				<mo>∥</mo>
				<mrow data-changed='added'><mi>b</mi><mo>=</mo><mi>c</mi></mrow>
			</mrow>
		</math>";
		return are_strs_canonically_equal_result(test_str, target_str, &[]);
	}

	/// A prime is moved into a script, which changes the row. Cleaning used to start over after each change, so a long row
	/// took time proportional to the cube of its length, and it was recursive, so the stack overflowed.
	#[test]
    fn many_changes_in_a_row() -> Result<()> {
		let n = 1000;
		let test_str = format!("<math>{}<mi>y</mi></math>", "<mi>x'</mi><mo>+</mo>".repeat(n));
		let target_str = format!("<math><mrow>{}<mi>y</mi></mrow></math>", "<msup><mi>x</mi><mo>′</mo></msup><mo>+</mo>".repeat(n));
		return are_strs_canonically_equal_result(&test_str, &target_str, &[CHANGED_ATTR]);
	}

	/// The prime is only next to "x" after the 'semantics' is replaced by what is in it, so the row has to be merged again.
	#[test]
    fn merge_after_a_change_in_a_row() -> Result<()> {
		let test_str = "<math><mi>x</mi><semantics><mo>′</mo></semantics><mo>+</mo><mi>y</mi></math>";
		let target_str = "<math><mrow><msup><mi>x</mi><mo>′</mo></msup><mo>+</mo><mi>y</mi></mrow></math>";
		return are_strs_canonically_equal_result(test_str, target_str, &[CHANGED_ATTR]);
	}

	/// An 'mn' that is only a minus sign is an operator. It used to leave an empty 'mn' next to the "-".
	#[test]
    fn minus_sign_alone_in_mn() -> Result<()> {
		let test_str = "<math><mi>x</mi><mn>−</mn><mn>5</mn></math>";
		let target_str = "<math><mrow><mi>x</mi><mo>-</mo><mn>5</mn></mrow></math>";
		return are_strs_canonically_equal_result(test_str, target_str, &[CHANGED_ATTR]);
	}

	/// The annotation is kept as an attribute, but not the presentation element, even if cleaning replaces it (here, the
	/// 'mrow' with one child is replaced by the child). For nested 'semantics', that made attributes that grew at each level.
	#[test]
    fn presentation_element_is_not_an_annotation() -> Result<()> {
		let test_str = "<math><semantics><semantics><mrow><mi>x</mi></mrow><annotation encoding='application/x-tex'>x</annotation></semantics></semantics></math>";
		let target_str = "<math><mi data-annotation-application_slash_x-tex='x'>x</mi></math>";
		return are_strs_canonically_equal_result(test_str, target_str, &[]);
	}
}
