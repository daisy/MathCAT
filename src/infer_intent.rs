//! Use heuristics to infer the intent.
//! For example, an `mfrac` with `linethickness=0` would be a binomial
//! The inference is added to the MathML
//!
//! The implementation of the module is on hold until the MathML committee figures out how it wants to do this.
#![allow(clippy::needless_return)]

use sxd_document_no_unsafe::dom::{Element, Document, ChildOfElement};
use sxd_document_no_unsafe::{as_str, as_qname, QName};
use crate::prefs::PreferenceManager;
use crate::speech::SpeechRulesWithContext;
use crate::canonicalize::{as_element, as_text, name, create_mathml_element, get_possible_embellished_node, mathml_element_children, set_mathml_name, INTENT_ATTR, MATHML_FROM_NAME_ATTR};
use crate::errors::*;
use std::borrow::Cow;
use std::fmt;
use std::collections::{HashMap, HashSet};
use crate::navigate::ID_OFFSET;
use crate::pretty_print::mml_to_string;
use crate::xpath_functions::{is_leaf, is_leaf_name, is_mathml_name};
use lazy_regex::{lazy_regex, Lazy};
use regex::Regex;
use phf::phf_set;
#[allow(unused_imports)]
use log::{debug, error, warn};


const IMPLICIT_FUNCTION_NAME: &str = "apply-function";

pub fn infer_intent<'r, 'c, 's:'c, 'm:'c>(rules_with_context: &'r mut SpeechRulesWithContext<'c,'s,'m>, mathml: Element<'c>) -> Result<Element<'m>> {
    return with_original_element(mathml, || infer_intent_from_original(rules_with_context, mathml));
}

fn infer_intent_from_original<'r, 'c, 's:'c, 'm:'c>(rules_with_context: &'r mut SpeechRulesWithContext<'c,'s,'m>, mathml: Element<'c>) -> Result<Element<'m>> {
    match catch_errors_building_intent(rules_with_context, mathml) {
        Ok(intent) => return Ok(ensure_math_root(mathml, intent, rules_with_context.get_document())),
        Err(e) => {
            // lookup what we should do for error recovery
            let intent_preference = rules_with_context.get_rules().pref_manager.borrow().pref_to_string("IntentErrorRecovery");
            if intent_preference == "Error" {
                return Err(e);
            } else {
                let saved_intent_attr = mathml.attribute_value(INTENT_ATTR).unwrap();
                mathml.remove_attribute(INTENT_ATTR);
                // can't call intent_from_mathml() because we have already borrowed_mut -- we call a more internal version
                let intent_tree =  match rules_with_context.match_pattern::<Element<'m>>(mathml)
                                            .context("Pattern match/replacement failure!") {
                    Err(e) => Err(e),
                    Ok(intent) => {
                        intent.set_attribute_value(INTENT_ATTR, as_str!(saved_intent_attr)); //  so attr can be potentially be viewed later
                        Ok(ensure_math_root(mathml, intent, rules_with_context.get_document()))
                    },
                };
                mathml.set_attribute_value(INTENT_ATTR, as_str!(saved_intent_attr));
                return intent_tree;
            }
        }
    }

    fn catch_errors_building_intent<'r, 'c, 's:'c, 'm:'c>(rules_with_context: &'r mut SpeechRulesWithContext<'c,'s,'m>, mathml: Element<'c>) -> Result<Element<'m>> {
        if let Some(intent_str) = mathml.attribute_value(INTENT_ATTR) {
            // debug!("Before intent: {}", crate::pretty_print::mml_to_string(mathml));
            let mut lex_state = LexState::init(intent_str.trim())?;
            let result = build_intent(rules_with_context, &mut lex_state, mathml)
                        .with_context(|| format!("occurs before '{}' in intent attribute value '{}'", lex_state.remaining_str, intent_str))?;
            if lex_state.token != Token::None {
                bail!("Error in intent value: extra unparsed intent '{}' in intent attribute value '{}'", lex_state.remaining_str, intent_str);
            }
            assert!(lex_state.remaining_str.is_empty());
            // debug!("Resulting intent:\n{}", crate::pretty_print::mml_to_string(result));
            return Ok(result);
        }
        bail!("Internal error: infer_intent() called on MathML with no intent arg:\n{}", mml_to_string(mathml));
    }
}

/// Intent rules keep a `<math>` parent (see intent.yaml). When `@intent` is on `<math>` itself,
/// `build_intent` may return a bare concept root; wrap it so navigation still has a math ancestor.
fn ensure_math_root<'c, 'm>(source: Element<'c>, intent: Element<'m>, doc: Document<'m>) -> Element<'m> {
    if name(source) != "math" ||
        name(intent) == "math" {
        return intent;
    }
    if intent.attribute_value(MATHML_FROM_NAME_ATTR).as_deref() == Some("math") {
        intent.remove_attribute(MATHML_FROM_NAME_ATTR);
    }
    let math = create_mathml_element(&doc, "math");
    math.set_attribute_value(MATHML_FROM_NAME_ATTR, "math");
    if let Some(id) = source.attribute_value("id") {
        math.set_attribute_value("id", as_str!(id));
    }
    math.append_child(intent);
    return math;
}

const OVERLAY_NAME_ATTR: &str = "data-intent-overlay-name";
const OVERLAY_TEXT_ATTR: &str = "data-intent-overlay-text";

/// Elements rewritten by [`overlay_intents`]; dropping this clears the overlay.
pub struct IntentOverlay<'a>(Vec<Element<'a>>);

impl Drop for IntentOverlay<'_> {
    fn drop(&mut self) {
        for &element in &self.0 {
            clear_intent_overlay(element);
        }
    }
}

/// While the Intent rules run, overlay every element that has an `intent` (other than a property-only one)
/// with the form its intent gives it, so that inference rules inspecting that element see the intent.
/// A rule that expected the presentation form no longer matches; a rule that matches the intent form does.
/// * leaf with a literal/concept head: same tag, text is the head (e.g., `<mo intent='∶'>:</mo>` looks like `<mo>∶</mo>`)
/// * leaf with a number head: `<mn>number</mn>`
/// * non-leaf: renamed to the concept head (children kept); number and `$ref` heads get names no rule matches
///
/// The element the intent is on is shown in its original form while its own intent is processed (see [`infer_intent`]).
pub fn overlay_intents(mathml: Element<'_>) -> IntentOverlay<'_> {
    let mut overlaid = Vec::new();
    add_overlays(mathml, &mut overlaid);
    return IntentOverlay(overlaid);

    fn add_overlays<'a>(mathml: Element<'a>, overlaid: &mut Vec<Element<'a>>) {
        if overlay_element(mathml) {
            overlaid.push(mathml);
        }
        for child in mathml.children() {
            if let Some(child) = child.element() {
                add_overlays(child, overlaid);
            }
        }
    }
}

/// Run `f` with `mathml` in its original (no overlay) form, then overlay it again.
fn with_original_element<T>(mathml: Element, f: impl FnOnce() -> Result<T>) -> Result<T> {
    let was_overlaid = clear_intent_overlay(mathml);
    let result = f();
    if was_overlaid {
        overlay_element(mathml);
    }
    return result;
}

/// Returns true if `mathml` was changed
fn overlay_element(mathml: Element) -> bool {
    if mathml.attribute_value(OVERLAY_NAME_ATTR).is_some() ||
       mathml.attribute_value(OVERLAY_TEXT_ATTR).is_some() {
        return false;
    }
    let Some(intent_attr) = mathml.attribute_value(INTENT_ATTR) else { return false; };
    let intent_str = as_str!(intent_attr).to_string();
    let Ok(lex_state) = LexState::init(&intent_str) else { return false; };
    let head = lex_state.token;
    if !matches!(head, Token::ConceptOrLiteral(_) | Token::Number(_) | Token::ArgRef(_)) {
        return false;       // property-only (or illegal) -- the element is what was written
    }

    let mathml_name = as_str!(name(mathml)).to_string();
    let (new_name, new_text) = if is_leaf(mathml) {
        match head {
            Token::Number(number) => ("mn", number),
            Token::ConceptOrLiteral(word) | Token::ArgRef(word) => (mathml_name.as_str(), word),
            _ => unreachable!(),
        }
    } else {
        let new_name = match head {
            Token::ConceptOrLiteral(word) if !is_leaf_name(word) => word,
            Token::ConceptOrLiteral(_) => "intent-concept",
            Token::Number(_) => "intent-number",
            _ => "intent-ref",
        };
        (new_name, "")
    };

    let mut changed = false;
    if is_leaf(mathml) && as_str!(as_text(mathml)) != new_text {
        mathml.set_attribute_value(OVERLAY_TEXT_ATTR, as_str!(as_text(mathml)));
        mathml.set_text(new_text);
        changed = true;
    }
    if new_name != mathml_name {
        mathml.set_attribute_value(OVERLAY_NAME_ATTR, &mathml_name);
        set_local_name(mathml, new_name);
        changed = true;
    }
    return changed;
}

/// Returns true if `mathml` was changed
fn clear_intent_overlay(mathml: Element) -> bool {
    let mut changed = false;
    if let Some(text) = mathml.attribute_value(OVERLAY_TEXT_ATTR) {
        let text = as_str!(text).to_string();
        mathml.remove_attribute(OVERLAY_TEXT_ATTR);
        mathml.set_text(&text);
        changed = true;
    }
    if let Some(original_name) = mathml.attribute_value(OVERLAY_NAME_ATTR) {
        let original_name = as_str!(original_name).to_string();
        mathml.remove_attribute(OVERLAY_NAME_ATTR);
        set_local_name(mathml, &original_name);
        changed = true;
    }
    return changed;
}

fn set_local_name(element: Element, new_name: &str) {
    let raw_name = element.name();
    let namespace = as_qname!(raw_name).namespace_uri().map(|ns| ns.to_string());
    element.set_name(QName::with_namespace_uri(namespace.as_deref(), new_name));
}


static UNIT_JOINING_OPERATORS: phf::Set<&str> = phf_set! {
    "\u{2062}", "·", "⋅", "∙", "×", "/", "∕",
};

/// Add `:unit:` to intent nodes built from units: a `power`/`indexed-by` whose base is a unit,
/// a `fraction` whose parts are all units, and an `mrow` of units joined by multiplication/division operators.
/// Returns true if `intent` is (now) marked as a unit.
///
/// This runs bottom-up on the finished intent tree so that explicit (`intent=':unit'`) and
/// canonicalize-inferred unit leaves produce the same tree.
pub fn mark_unit_containers(intent: Element) -> bool {
    let children = mathml_element_children(intent);
    let child_is_unit: Vec<bool> = children.iter().map(|&child| mark_unit_containers(child)).collect();
    let raw_properties = intent.attribute_value(INTENT_PROPERTY);
    let properties = raw_properties.as_deref().unwrap_or_default();
    if properties.contains(":unit:") {
        return true;
    }
    let is_unit = match as_str!(name(intent)) {
        "power" | "indexed-by" => child_is_unit.first() == Some(&true),
        "fraction" => !child_is_unit.is_empty() && child_is_unit.iter().all(|&is_unit| is_unit),
        "mrow" => child_is_unit.iter().any(|&is_unit| is_unit) &&
                  children.iter().zip(&child_is_unit).all(|(&child, &is_unit)|
                      is_unit || (name(child) == "mo" && UNIT_JOINING_OPERATORS.contains(as_str!(as_text(child))))
                  ),
        _ => false,
    };
    if is_unit {
        let properties = if properties.is_empty() {":"} else {properties};
        intent.set_attribute_value(INTENT_PROPERTY, &simplify_fixity_properties(&(properties.to_string() + "unit:")));
    }
    return is_unit;
}

/// The intent rules put the cells of each row of a system of equations (or of lines) into one mrow (see
/// `consolidate-mtd-entries` in Intent/general.yaml), so the row is one equation. This parses that mrow as if the cells had
/// been written in one mrow so that navigation moves through the structure of the equation (e.g., `x - 3y = 5` is
/// `(x - 3y) = 5`). The mrows that the parsing adds get the id of the row's mrow (which is the row's id).
/// (The cells of a row of a piecewise function are the value and the condition, which are each already parsed.)
/// Systems of equations (and lines) are only found at the top level of the math or in an mrow, not in a fraction, script, etc.
/// (`intent` is usually `math`, but intent can be found for part of the MathML, so it can be anything, including a table.)
///
/// `mathml` is the MathML that `intent` was made from. It is needed because an operator with an intent
/// (e.g., `<mo intent="_by">⋅</mo>`) is not an `mo` in `intent`, but it must still be parsed as the operator that was written.
pub fn parse_equation_rows(intent: Element, mathml: Element) -> Result<()> {
    match as_str!(name(intent)) {
        "math" | "mrow" => {
            for child in intent.children() {
                if let Some(child) = child.element() {
                    parse_equation_rows(child, mathml)?;
                }
            }
        },
        "system-of-equations" | "lines" => {
            let mut operators = HashMap::new();
            find_operators(mathml, &mut operators);
            for row in intent.children() {
                if let Some(row) = row.element() &&
                   let Some(row_id) = row.attribute_value("id") &&
                   let Some(mtd) = row.children().first().and_then(|mtd| mtd.element()) &&
                   let Some(mrow) = mtd.children().first().and_then(|mrow| mrow.element()) &&
                   name(row) == "mtr" && name(mtd) == "mtd" && name(mrow) == "mrow" &&
                   mrow.attribute_value("id").is_some_and(|id| id == row_id) {
                    parse_equation_row(mrow, mtd, &operators)?;
                }
            }
        },
        _ => (),
    }
    return Ok(());

    /// Add the id and the text of every operator in `mathml`, including those with scripts or accents (e.g., "=" with "def" above it).
    fn find_operators(mathml: Element, operators: &mut HashMap<String, String>) {
        let base = get_possible_embellished_node(mathml);
        if name(base) == "mo" && let Some(id) = mathml.attribute_value("id") {
            operators.insert(id.to_string(), as_text(base).to_string());
        }
        for child in mathml.children() {
            if let Some(child) = child.element() {
                find_operators(child, operators);
            }
        }
    }
}

/// Parse `intent`, the mrow (in `mtd`) that holds the cells of a row of a system of equations or of lines (see `parse_equation_rows`).
/// `operators` has the ids and the text of the operators in the MathML.
fn parse_equation_row(intent: Element, mtd: Element, operators: &HashMap<String, String>) -> Result<()> {
    if intent.children().len() < 2 {
        return Ok(());
    }
    let id = intent.attribute_value("id").map(|id| id.to_string()).unwrap_or_default();
    let attrs = intent.attributes();
    // A cell was parsed by itself, so a cell such as "= y + 1" is an mrow that starts with an operator. Its children are
    // parsed along with the other cells (an mrow with an intent property is kept because it is a unit, e.g., absolute value).
    // If the parsing makes the same mrow again (e.g., "3y" in its own cell), it gets the cell's id (and other attributes) back.
    let mut children = Vec::with_capacity(intent.children().len());
    let mut cells: Vec<(Vec<Element>, Element)> = vec![];
    for child in intent.children() {
        match child.element() {
            Some(cell) if name(cell) == "mrow" && cell.attribute_value(INTENT_PROPERTY).is_none() => {
                cells.push((mathml_element_children(cell), cell));
                children.extend(cell.children());
            },
            _ => children.push(child),
        }
    }
    intent.replace_children(children);
    // While parsing, an operator that its intent changed to something else is replaced by the operator that was written.
    let mut replaced_operators = vec![];
    replace_changed_operators(intent, operators, &mut replaced_operators);
    let parsed = crate::canonicalize::parse_mrow_children(intent)?;
    for (operator, element) in replaced_operators {
        if let Some(parent) = operator.parent().and_then(|parent| parent.element()) {
            replace_child(parent, operator, element);
        }
    }
    if parsed != intent {
        mtd.replace_children(vec![ChildOfElement::Element(parsed)]);
    }
    if name(parsed) == "mrow" {
        for attr in attrs.iter() {
            parsed.set_attribute_value(as_qname!(attr.name()), as_str!(attr.value()));
        }
    }
    add_missing_ids(parsed, &id, &cells);
    return Ok(());

    /// The parsing also parses the mrows inside of `element`, so the operators in them are replaced too.
    fn replace_changed_operators<'a>(element: Element<'a>, operators: &HashMap<String, String>, replaced: &mut Vec<(Element<'a>, Element<'a>)>) {
        for child in mathml_element_children(element) {
            if name(element) == "mrow" &&
               name(get_possible_embellished_node(child)) != "mo" &&
               let Some(text) = child.attribute_value("id").and_then(|id| operators.get(as_str!(id))) {
                let operator = create_mathml_element(&element.document(), "mo");
                operator.set_text(text);
                replace_child(element, child, operator);
                replaced.push((operator, child));
            } else {
                replace_changed_operators(child, operators, replaced);
            }
        }
    }

    fn replace_child<'a>(parent: Element<'a>, old: Element<'a>, new: Element<'a>) {
        let children = parent.children().into_iter()
            .map(|child| if child.element() == Some(old) {ChildOfElement::Element(new)} else {child})
            .collect::<Vec<_>>();
        parent.replace_children(children);
    }

    fn add_missing_ids(element: Element, id: &str, cells: &[(Vec<Element>, Element)]) {
        if element.attribute_value("id").is_none() {
            let children = mathml_element_children(element);
            if let Some((_, cell)) = cells.iter().find(|(cell_children, _)| *cell_children == children) {
                for attr in cell.attributes() {
                    element.set_attribute_value(as_qname!(attr.name()), as_str!(attr.value()));
                }
            }
            if element.attribute_value("id").is_none() {
                element.set_attribute_value("id", id);      // `set_id_offsets` tells them apart
            }
        }
        for child in element.children() {
            if let Some(child) = child.element() {
                add_missing_ids(child, id, cells);
            }
        }
    }
}

static FIXITIES: phf::Set<&str> = phf_set! {
    "function", "infix", "prefix", "postfix", "silent", "nofix", "other",
};

/// Eliminate all but the last fixity property
pub fn simplify_fixity_properties(properties: &str) -> String {
    let parts: Vec<&str> = properties.split(':').collect();
    // debug!("simplify_fixity_properties {} parts from input: '{}'", parts.len(), properties);
    let mut fixity_property = "";
    let mut answer = ":".to_string();
    for part in parts {
        if FIXITIES.contains(part) {
            fixity_property = part;
        } else if !part.is_empty() {
            answer.push_str(part);
            answer.push(':');
        }
    }
    if !fixity_property.is_empty() {
        answer.push_str(fixity_property);
        answer.push(':');
    }
    return answer;
}

/// Given the intent add the fixity property for the intent if it isn't given (and one exists)
fn add_fixity(intent: Element) {
    let raw_properties = intent.attribute_value(INTENT_PROPERTY);
    let properties = raw_properties.as_deref().unwrap_or_default();
    if properties.split(":").all(|property| !FIXITIES.contains(property)) {
        let intent_name = name(intent);
        crate::definitions::SPEECH_DEFINITIONS.with(|definitions| {
            let definitions = definitions.borrow();
            // debug!("    add_fixity: intent_name: {}, ", intent_name);
            if let Some(definition) = definitions.get_hashmap("IntentMappings").unwrap().get(concept_from_name(as_str!(intent_name))) {
                let n_args = count_arguments(intent);
                let mut fixities = definition.split("||").filter_map(|entry| entry.split_once('=')).map(|(fixity, _)| fixity.trim());
                // The first fixity that is right for the number of arguments (e.g., "minus" is infix in "minus($a,$b)" and prefix
                // in "minus($a)"). If none is, the first one is used: "line" is a prefix that has two arguments.
                // The exception is `nofix`, which has no place for arguments (authors should not write :nofix).
                let fixity = fixities.clone().find(|fixity| is_fixity_for_count(fixity, n_args))
                                .or_else(|| fixities.next().filter(|&fixity| fixity != "nofix"));
                if let Some(fixity) = fixity {
                    let new_properties = (if properties.is_empty() {":"} else {properties}).to_string() + fixity + ":";
                    intent.set_attribute_value(INTENT_PROPERTY, &new_properties);
                    // debug!("Added fixity: new value '{}'", intent.attribute_value(INTENT_PROPERTY).unwrap());
                }
            }
        });
    }

    fn is_fixity_for_count(fixity: &str, n_args: usize) -> bool {
        return match fixity {
            "nofix" => n_args == 0,
            "prefix" | "postfix" => n_args == 1,
            "infix" => n_args >= 2,
            _ => n_args >= 1,
        };
    }
}


/// Intent can make nodes that are not in the MathML (e.g., `indexed-by` in `power(indexed-by(v, 0), 2)` for `v₀²`).
/// In the intent tree (not the caller's MathML, where ids stay unique), a node that intent makes has the same id as
/// the node it came from, so every id in the intent tree is the id of an element in the MathML.
/// All but the first such node (in document order) get `data-id-offset` (1, 2, ...) to tell them apart.
/// (The intent tree is internal; `get_navigation_mathml` removes the duplicate ids from the part of it that it returns.)
/// A node that already has an offset keeps it, so this can be called again after nodes are added
/// (see `add_fixity_children`): the new nodes get offsets after the ones already used.
pub fn set_id_offsets(root: Element) {
    let mut elements = Vec::new();
    collect_elements_with_ids(root, &mut elements);
    let mut max_offsets: HashMap<String, usize> = HashMap::new();
    for element in &elements {
        let offset = element.attribute_value(ID_OFFSET).and_then(|offset| offset.parse::<usize>().ok()).unwrap_or_default();
        let max_offset = max_offsets.entry(element.attribute_value("id").unwrap().to_string()).or_default();
        *max_offset = (*max_offset).max(offset);
    }
    let mut ids_seen: HashSet<String> = HashSet::new();
    for element in elements {
        if element.attribute_value(ID_OFFSET).is_some() {
            continue;
        }
        let id = element.attribute_value("id").unwrap().to_string();
        if ids_seen.contains(&id) {
            let max_offset = max_offsets.get_mut(&id).unwrap();
            *max_offset += 1;
            element.set_attribute_value(ID_OFFSET, &max_offset.to_string());
        } else {
            ids_seen.insert(id);
        }
    }

    fn collect_elements_with_ids<'a>(element: Element<'a>, elements: &mut Vec<Element<'a>>) {
        if element.attribute_value("id").is_some() {
            elements.push(element);
        }
        for child in element.children() {
            if let Some(child) = child.element() {
                collect_elements_with_ids(child, elements);
            }
        }
    }
}

/// Add nodes to `intent` (a copy of the intent tree used for navigation) that navigation can stop on for the operator of an intent:
/// * a child of `intent` that has an `intent` attribute gets a node for its intent's name, placed according to its fixity.
///   The node has the id of the node it is for (`set_id_offsets` gives it an offset).
/// * a prefix intent that dropped the operator before its operand (e.g., minus:prefix(13) for `<mo>−</mo><mn>13</mn>`)
///   gets a node for its name (e.g., "negative") with the operator's id, so the operator can be reached.
///
/// `mathml` is the MathML that the intent tree was made from.
pub fn add_fixity_children<'a>(intent: Element<'a>, mathml: Element) -> Element<'a> {
    let children = intent.children();
    if children.is_empty() || (children.len() == 1 && children[0].element().is_none()) {
        return intent;
    }

    for child in children {
        let child = as_element(child);
        if child.attribute_value(INTENT_ATTR).is_some() {
            add_fixity_child(child);
        }
    }
    add_dropped_prefix_operators(intent, mathml, &mut None);
    set_id_offsets(intent);
    return intent;

    /// Add the operator nodes for the prefix intents in `intent` (and its descendants) that dropped their operator.
    /// `leading_operators` is made from `mathml` when it is first needed (most math has no prefix intents):
    /// see `find_leading_operators`.
    fn add_dropped_prefix_operators(intent: Element, mathml: Element, leading_operators: &mut Option<HashMap<String, String>>) {
        for child in intent.children() {
            if let Some(child) = child.element() {
                add_dropped_prefix_operators(child, mathml, leading_operators);
            }
        }
        // a node that intent made (it has an offset) did not come from an mrow that has the operator
        if intent.attribute_value(ID_OFFSET).is_some() ||
           !intent.children().iter().any(|child| child.element().is_some()) {
            return;
        }
        let raw_properties = intent.attribute_value(INTENT_PROPERTY);
        let fixity = raw_properties.as_deref().unwrap_or_default()
                        .rsplit(':').find(|&property| FIXITIES.contains(property)).unwrap_or_default();
        if fixity != "prefix" {
            return;
        }
        if let Some(id) = intent.attribute_value("id") &&
           let Some(operator_id) = leading_operators.get_or_insert_with(|| find_leading_operators(mathml)).get(as_str!(id)) &&
           // if the operator was kept, it is under `intent`: an intent's arguments come from inside the element it is for
           find_element_by_id(intent, operator_id).is_none() {
            let mut children = intent.children();
            children.insert(0, create_operator_element(as_str!(name(intent)), fixity, operator_id, &intent.document()));
            intent.replace_children(children);
        }
    }

    /// A map from the id of each `mrow` in `mathml` that starts with an `mo` to the id of that `mo`
    /// (for the first such `mrow` in document order if an id is used more than once).
    /// Only these can be the source of a prefix intent that dropped its operator, so the map is small and is about as
    /// quick to make as one search of the tree.
    fn find_leading_operators(mathml: Element) -> HashMap<String, String> {
        let mut leading_operators = HashMap::new();
        add_leading_operators(mathml, &mut leading_operators);
        return leading_operators;

        fn add_leading_operators(element: Element, leading_operators: &mut HashMap<String, String>) {
            if name(element) == "mrow" &&
               let Some(id) = element.attribute_value("id") &&
               let Some(operator) = element.children().first().and_then(|child| child.element()) &&
               name(operator) == "mo" &&
               let Some(operator_id) = operator.attribute_value("id") {
                leading_operators.entry(id.to_string()).or_insert_with(|| operator_id.to_string());
            }
            for child in element.children() {
                if let Some(child) = child.element() {
                    add_leading_operators(child, leading_operators);
                }
            }
        }
    }

    fn find_element_by_id<'e>(element: Element<'e>, id: &str) -> Option<Element<'e>> {
        if element.attribute_value("id").is_some_and(|element_id| element_id == id) {
            return Some(element);
        }
        return element.children().iter()
                .filter_map(|child| child.element())
                .find_map(|child| find_element_by_id(child, id));
    }

    fn add_fixity_child(mathml: Element) -> Element {        
        let mut children = mathml.children();
        if children.is_empty() {
            return mathml;
        }
        // we also exclude fixity on mtable because they mess up the counts (see 'en::mtable::unknown_mtable_property')
        if mathml.attribute_value(MATHML_FROM_NAME_ATTR).as_deref().unwrap_or_default() == "mtable" {
            return mathml;
        }
        let doc = mathml.document();
        let raw_properties = mathml.attribute_value(INTENT_PROPERTY);
        let properties = raw_properties.as_deref().unwrap_or_default();
        let fixity = properties.rsplit(':').find(|&property| FIXITIES.contains(property)).unwrap_or_default();
        let intent_name = as_str!(name(mathml));
        // debug!("add_fixity_child:  fixity '{}', intent_name '{}'", fixity, intent_name);
    
        let raw_op_id = mathml.attribute_value("id");
        let op_name_id = raw_op_id.as_deref().unwrap_or("new-id");
        match fixity {
            "infix" => {
                let mut new_children = Vec::with_capacity(2*children.len()-1);
                new_children.push(children[0]);
                for &child in children.iter().skip(1) {
                    new_children.push(create_operator_element(intent_name, fixity, op_name_id, &doc));
                    new_children.push(child);
                }
                mathml.replace_children(new_children);
            },
            "prefix" => { 
                children.insert(0, create_operator_element(intent_name, fixity, op_name_id, &doc));                       
                mathml.replace_children(children);
            },
            "postfix" => { 
                children.push( create_operator_element(intent_name, fixity, op_name_id, &doc));                       
                mathml.replace_children(children);
            },
            "nofix" => {
                if children.len() == 1 {
                    // Fix type error: can't assign ChildOfElement to children[0] (which is an Element)
                    // Instead, replace the only child with the operator child using replace_children
                    children[0] = create_operator_element(intent_name, fixity, op_name_id, &doc);
         
                }
            },
            "silent" => {
                // children remain the same -- nothing to do
            },
            "other" => {
                // a special case -- will be handled with specific rules (e.g., intervals need to add "from" and "to", not a single word)
            },
            _ => {  // "function" is the default
                // build a function like notation function-name U+2061 <mrow> children </mrow>
                let mut new_children = Vec::with_capacity(3);
                let function_name = create_operator_element(intent_name, "function", op_name_id, &doc);
                new_children.push(function_name);
                let invisible_apply_function = create_operator_element("mo", "infix", op_name_id, &doc);
                invisible_apply_function.element().unwrap().set_text("\u{2061}");
                new_children.push(invisible_apply_function);
                let mrow_wrapper = create_mathml_element(&doc, "mrow");
                mrow_wrapper.set_attribute_value("id", op_name_id);
                mrow_wrapper.append_children(children);
                new_children.push(ChildOfElement::Element(mrow_wrapper));
                mathml.replace_children(new_children);
                if fixity.is_empty() {
                    mathml.set_attribute_value(INTENT_PROPERTY, ":function:");
                }
            },
        }
        return mathml;
    }

    /// An element for navigation to stop on for the operator of `intent_name`. It has the id `id`.
    fn create_operator_element<'a>(intent_name: &str, fixity: &str, id: &str, doc: &Document<'a>) -> ChildOfElement<'a> {
        let intent_name = intent_speech_for_name(intent_name, &PreferenceManager::get().borrow().pref_to_string("NavMode"), fixity);
        let element = create_mathml_element(doc, &intent_name);
        element.set_attribute_value("id", id);
        element.set_attribute_value(MATHML_FROM_NAME_ATTR, "mo");
        return ChildOfElement::Element(element);
    }
}

// -------------------------------------------------------------------------------------------------
// IntentMappings parsing
//
// A mapping value is `fixity=<body> [|| fixity2=<body2> ...]`. Each `<body>` is parsed by
// `parse_fixity_mapping` into a `FixityMapping` (resolved for the current verbosity). Two forms
// are supported:
//   * Standard:    `[open;] name [;close]  [: glue]*`
//                  `|` inside any piece selects terse|medium|verbose. The `:`-separated glue
//                  options describe how arguments are joined (arity templates or a binary word).
//   * Ratio-style: `name : glue | name2 : glue2 | ...`
//                  each `|`-alternative is a whole `name : glue` pair and verbosity picks one.
// All the query functions below operate on the parsed `FixityMapping`, so the delimiter rules
// live in exactly one place.
// -------------------------------------------------------------------------------------------------

/// A fixity mapping (`fixity=...` text) parsed and resolved for one verbosity level.
struct FixityMapping {
    /// Bracketing phrase spoken before the arguments (only present for an `open; name; close` form).
    open: String,
    /// The main spoken name/phrase.
    name: String,
    /// Bracketing phrase spoken after the arguments.
    close: String,
    /// Argument-glue options (the `:`-separated parts after the name). An arity template has one
    /// entry per supported arity (comma-separated glue words); a binary separator is a single entry
    /// with no comma; a plain function has none.
    glue: Vec<String>,
}

pub fn intent_speech_for_name(intent_name: &str, verbosity: &str, fixity: &str) -> String {
    match fixity_mapping(intent_name, fixity, verbosity) {
        Some(mapping) => mapping.name,
        None => intent_name.replace(['_', '-'], " ").trim().to_string(),
    }
}

/// Bracketing phrase for an intent's `open; name; close` speech form. `at_start` selects the
/// opening phrase, otherwise the closing one. Empty when the mapping has no bracketing or the
/// fixity is not found.
pub fn intent_bracketing_word(intent_name: &str, fixity: &str, verbosity: &str, at_start: bool) -> String {
    match fixity_mapping(intent_name, fixity, verbosity) {
        Some(mapping) => if at_start { mapping.open } else { mapping.close },
        None => String::new(),
    }
}

/// Look up `intent_name`'s body for `fixity` and parse it, resolving `|` variants for `verbosity`.
fn fixity_mapping(intent_name: &str, fixity: &str, verbosity: &str) -> Option<FixityMapping> {
    crate::definitions::SPEECH_DEFINITIONS.with(|definitions| {
        let definitions = definitions.borrow();
        let mappings = definitions.get_hashmap("IntentMappings").unwrap();
        let pattern = mappings.get(concept_from_name(intent_name))?;
        let body = pattern.split("||").find(|entry| entry.trim().starts_with(fixity))?;
        let (_, after_eq) = body.split_once('=')?;
        Some(parse_fixity_mapping(after_eq.trim(), verbosity))
    })
}

fn parse_fixity_mapping(after_eq: &str, verbosity: &str) -> FixityMapping {
    // Ratio-style: `name : glue | name2 : glue2 | ...` — verbosity picks one (name, glue) pair.
    if let Some((name, glue)) = ratio_style_pair(after_eq, verbosity) {
        return FixityMapping { open: String::new(), name, close: String::new(), glue: vec![glue] };
    }

    // Standard: the name/bracketing part (before the first `:`), then argument-glue options.
    let mut sections = after_eq.split(':');
    let (open, name, close) = split_bracketing(sections.next().unwrap_or_default());
    let glue = sections
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|option| pick_verbosity(option, verbosity))
        .collect();
    FixityMapping {
        open: pick_verbosity(open, verbosity),
        name: pick_verbosity(name, verbosity),
        close: pick_verbosity(close, verbosity),
        glue,
    }
}

/// Split the name portion into `(open, name, close)` on `;`. Bracketing words are only present
/// when there are exactly three parts; otherwise the second part (if any) is the name.
fn split_bracketing(speech_part: &str) -> (&str, &str, &str) {
    let parts: Vec<&str> = speech_part.split(';').collect();
    match parts.len() {
        1 => ("", parts[0], ""),
        3 => (parts[0], parts[1], parts[2]),
        _ => ("", parts.get(1).copied().unwrap_or_default(), ""),
    }
}

/// The index into a `|`-separated option (or ratio-style pair list) for `verbosity`, clamped to
/// the number of available forms: terse=0, medium=1, verbose=2.
fn verbosity_index(verbosity: &str, len: usize) -> usize {
    match verbosity {
        _ if len <= 1 => 0,
        "Terse" => 0,
        "Medium" => 1.min(len - 1),
        _ => 2.min(len - 1),
    }
}

/// Selects the form for `verbosity` from a `|`-separated option, e.g. `sin | sine` or `to | to`.
fn pick_verbosity(option: &str, verbosity: &str) -> String {
    let forms: Vec<&str> = option.split('|').map(str::trim).filter(|s| !s.is_empty()).collect();
    match forms.as_slice() {
        [] => String::new(),
        _ => forms[verbosity_index(verbosity, forms.len())].to_string(),
    }
}

/// Ratio-style mapping: `name : glue | name2 : glue2 | ...`. Returns the (name, glue) pair for
/// `verbosity`, or `None` if the text is not a set of `name : glue` alternatives.
fn ratio_style_pair(after_eq: &str, verbosity: &str) -> Option<(String, String)> {
    let alternatives: Vec<&str> = after_eq.split('|').map(str::trim).filter(|s| !s.is_empty()).collect();
    if alternatives.len() < 2 {
        return None;
    }
    let pairs: Vec<(&str, &str)> = alternatives.iter()
        .map(|alternative| {
            let (name, glue) = alternative.split_once(':')?;
            let glue = glue.trim();
            (!glue.is_empty() && !glue.contains(':')).then_some((name.trim(), glue))
        })
        .collect::<Option<_>>()?;
    let (name, glue) = pairs[verbosity_index(verbosity, pairs.len())];
    Some((name.to_string(), glue.to_string()))
}

fn get_verbosity_pref() -> String {
    PreferenceManager::get().borrow().pref_to_string("Verbosity")
}

/// A binary separator is a single glue option with no comma (e.g. `integer part: divided by`).
fn binary_separator(mapping: &FixityMapping) -> Option<&str> {
    match mapping.glue.as_slice() {
        [only] if !only.contains(',') => Some(only),
        _ => None,
    }
}

/// True when the glue is an arity template (multiple options, or one option with comma-separated
/// glue words) rather than a binary separator or a plain function.
fn is_arity_mode(mapping: &FixityMapping) -> bool {
    return binary_separator(mapping).is_none() &&
        (mapping.glue.len() > 1 || mapping.glue.iter().any(|option| option.contains(',')));
}

/// The glue words for an exact arity match: the option with `arg_count - 1` comma-separated words.
fn arity_glue(mapping: &FixityMapping, arg_count: usize) -> Option<Vec<&str>> {
    if arg_count == 0 || binary_separator(mapping).is_some() {
        return None;
    }
    let want = arg_count - 1;
    mapping.glue.iter().find_map(|option| {
        let words: Vec<&str> = option.split(',').map(str::trim).filter(|s| !s.is_empty()).collect();
        (words.len() == want).then_some(words)
    })
}


/// Whether the function intent matches an arity-template pattern for the current argument count.
pub fn intent_function_has_arity_match(intent_name: &str, fixity: &str, arg_count: usize) -> bool {
    let verbosity = get_verbosity_pref();
    let Some(mapping) = fixity_mapping(intent_name, fixity, &verbosity) else { return false; };
    is_arity_mode(&mapping) && arity_glue(&mapping, arg_count).is_some()
}

/// Returns the glue word immediately before a specific argument when using an arity template.
pub fn intent_function_glue_before(intent_name: &str, fixity: &str, arg_index: usize, arg_count: usize) -> String {
    let verbosity = get_verbosity_pref();
    let Some(mapping) = fixity_mapping(intent_name, fixity, &verbosity) else { return String::new(); };
    if !is_arity_mode(&mapping) {
        return String::new();
    }
    if arg_index == arg_count {
        return function_application_word();       // last argument is preceded by "of"
    }
    match arity_glue(&mapping, arg_count) {
        Some(words) if (1..arg_count).contains(&arg_index) => words[arg_index - 1].to_string(),
        _ => String::new(),
    }
}

/// Returns the separator used between arguments when not using an arity-template path.
pub fn intent_function_arg_separator(intent_name: &str, fixity: &str, arg_count: usize) -> String {
    let verbosity = get_verbosity_pref();
    let Some(mapping) = fixity_mapping(intent_name, fixity, &verbosity) else { return ",".to_string(); };
    if is_arity_mode(&mapping) {
        // On an exact arity match the glue words are inserted individually (no separator).
        return if arity_glue(&mapping, arg_count).is_some() { String::new() } else { ",".to_string() };
    }
    if arg_count == 2 &&
        let Some(separator) = binary_separator(&mapping) &&
        !separator.eq_ignore_ascii_case("comma") {
        return separator.to_string();
    }
    ",".to_string()
}

/// Returns true when the function-intent should use the arity-template word order instead of
/// a generic `of`/separator pattern.
pub fn intent_function_use_arity_path(intent_name: &str, fixity: &str, arg_count: usize) -> bool {
    intent_function_has_arity_match(intent_name, fixity, arg_count)
}

/// The word inserted before a function's final argument (e.g. English "of"), from definitions.
fn function_application_word() -> String {
    crate::definitions::SPEECH_DEFINITIONS.with(|definitions| {
        let definitions = definitions.borrow();
        definitions.get_vec("FunctionApplicationWord")
            .and_then(|words| words.first().cloned())
            .unwrap_or_default()
    })
}



// intent             := self-property-list | expression
// self-property-list := property+ S    
// expression         := S ( term property* | application ) S 
// term               := concept-or-literal | number | reference 
// concept-or-literal := NCName
// number             := '-'? \d+ ( '.' \d+ )?
// reference          := '$' NCName
// application        := expression '(' arguments? S ')'
// arguments          := expression ( ',' expression )*
// property           := S ':' NCName
// S                  := [ \t\n\r]*

// The practical restrictions of NCName are that it cannot contain several symbol characters like
//  !, ", #, $, %, &, ', (, ), *, +, ,, /, :, ;, <, =, >, ?, @, [, \, ], ^, `, {, |, }, ~, and whitespace characters
//  Furthermore an NCName cannot begin with a number, dot or minus character although they can appear later in an NCName.
// NC_NAME defined in www.w3.org/TR/REC-xml/#sec-common-syn, but is complicated
//   We follow NC_NAME for the basic latin block, but then allow everything
static CONCEPT_OR_LITERAL: Lazy<Regex> = lazy_regex!(r#"^[^\s\u{0}-\u{40}\[\\\]^`\u{7B}-\u{BF}][^\s\u{0}-\u{2C}/:;<=>?@\[\\\]^`\u{7B}-\u{BF}]*"#);     // NC_NAME but simpler
static PROPERTY: Lazy<Regex> = lazy_regex!(r#"^:[^\s\u{0}-\u{40}\[\\\]^`\u{7B}-\u{BF}][^\s\u{0}-\u{2C}/:;<=>?@\[\\\]^`\u{7B}-\u{BF}]*"#);    // : NC_NAME
static ARG_REF: Lazy<Regex> = lazy_regex!(r#"^\$[^\s\u{0}-\u{40}\[\\\]^`\u{7B}-\u{BF}][^\s\u{0}-\u{2C}/:;<=>?@\[\\\]^`\u{7B}-\u{BF}]*"#);   // $ NC_NAME
static NUMBER: Lazy<Regex> = lazy_regex!(r#"^-?[0-9]+(\.[0-9]+)?"#);

static TERMINALS_AS_U8: [u8; 3] = *b"(,)";
// static TERMINALS: [char; 3] = ['(', ',',')'];

// 'i -- "i" for the lifetime of the INTENT_ATTR string
#[derive(Debug, PartialEq, Eq, Clone)]
enum Token<'i> {
    Terminal(&'i str),  // "(", ",", ")"
    Property(&'i str),
    ArgRef(&'i str),
    ConceptOrLiteral(&'i str),
    Number(&'i str),
    None,               // out of characters
}

impl fmt::Display for Token<'_> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        return write!(f, "{}",
            match self {
                Token::Terminal(str) => format!("Terminal('{str}')"),
                Token::Property(str) => format!("Property({str})"),
                Token::ArgRef(str) => format!("ArgRef({str})"),
                Token::ConceptOrLiteral(str) => format!("Literal({str})"),
                Token::Number(str) => format!("Number({str})"),
                Token::None => "None".to_string(),
            }
        );
    }
}

impl Token<'_> {
    fn is_terminal(&self, terminal: &str) -> bool {
        if let Token::Terminal(value) = *self {
            return value == terminal;
        } else {
            return false;
        }
    }

    fn as_str(&self) -> &str {
        return match self {
            Token::Terminal(str) => str,
            Token::Property(str) => str,
            Token::ArgRef(str) => str,
            Token::ConceptOrLiteral(str) => str,
            Token::Number(str) => str,
            Token::None => "",
        }
    }
}

struct LexState<'i> {
    token: Token<'i>,
    remaining_str: &'i str,     // always trimmed
}

impl fmt::Display for LexState<'_> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        return writeln!(f, "token: {}, remaining: '{}'", self.token, self.remaining_str);
    }
}

impl<'i> LexState<'i> {
    fn init(str: &'i str) -> Result<LexState<'i>> {
        let mut lex_state = LexState {  token: Token::None, remaining_str: str.trim() };
        lex_state.get_next()?;
        return Ok(lex_state);
    }

    // helper function for LexState -- do not call outside of the impl
    fn set_token(&mut self, str: &'i str) -> Result<()> {
        // Note: 'str' is already trimmed
        if str.is_empty() {
            self.token = Token::None;
        } else if TERMINALS_AS_U8.contains(&str.as_bytes()[0]) {
            self.token = Token::Terminal(str);
        } else if let Some(matched_property) = PROPERTY.find(str) {
            self.token = Token::Property(matched_property.as_str());
        } else if let Some(matched_arg_ref) = ARG_REF.find(str) {
            self.token = Token::ArgRef(matched_arg_ref.as_str());
        } else if  let Some(matched_literal) = CONCEPT_OR_LITERAL.find(str) {
            self.token = Token::ConceptOrLiteral(matched_literal.as_str());
        } else if  let Some(matched_number) = NUMBER.find(str) {
            self.token = Token::Number(matched_number.as_str());
        } else {
            bail!("Illegal 'intent' syntax: {}", str);
        }
        return Ok( () );
    }

    fn get_next(&mut self) -> Result<&Token<'_>> {
        if self.remaining_str.is_empty() {
            self.token = Token::None;
        } else if TERMINALS_AS_U8.contains(&self.remaining_str.as_bytes()[0]) {
            self.token = Token::Terminal(&self.remaining_str[..1]);
            self.remaining_str = self.remaining_str[1..].trim_start();
        } else {
            self.set_token(self.remaining_str)?;
            self.remaining_str = self.remaining_str[self.token.as_str().len()..].trim_start();
}    
        return Ok(&self.token);
    }

    fn is_terminal(&self, terminal: &str) -> bool {
        return self.token.is_terminal(terminal);
    }
}

/// Counts a node built for the intent tree. It is an error to build more than `intent_nodes_limit` of them:
///   that means some part of the expression is repeated many times (e.g., a nested intent such as `_($a,$a)`),
///   and building the tree could take time exponential in the size of the MathML.
pub fn count_intent_node(rules_with_context: &mut SpeechRulesWithContext) -> Result<()> {
    rules_with_context.intent_nodes_built += 1;
    if rules_with_context.intent_nodes_built > rules_with_context.intent_nodes_limit {
        bail!("The intent tree is too large to build (over {} nodes): part of the math is probably repeated many times.",
              rules_with_context.intent_nodes_limit);
    }
    return Ok(());
}

fn build_intent<'b, 'r, 'c, 's:'c, 'm:'c>(rules_with_context: &'r mut SpeechRulesWithContext<'c,'s,'m>,
                                         lex_state: &mut LexState<'b>,
                                         mathml: Element<'c>) -> Result<Element<'m>> {
    // intent             := self-property-list | expression
    // self-property-list := property+ S    
    // expression         := S ( term property* | application ) S 
    // term               := concept-or-literal | number | reference 
    // concept-or-literal := NCName
    // number             := '-'? \d+ ( '.' \d+ )?
    // reference          := '$' NCName
    // application        := expression '(' arguments? S ')'
    //
    // When we flatten intent we have this implementation looking for Tokens or '(' [for application]
    // Essentially, the grammar we deal with here is:
    // intent := property+ | (concept-or-literal | number | reference) property* '('?
    // debug!("  start build_intent: state: {}", lex_state);
    count_intent_node(rules_with_context)?;
    let doc = rules_with_context.get_document();
    let mut intent;
    let mut is_concept = false;
    // debug!("    build_intent: start mathml name={}", name(mathml));
    match lex_state.token {
        Token::Property(_) => {
            // We only have a property -- we want to keep this tag/element
            // There are two paths:
            // 1. If there is a function call, then the children are dealt with there
            // 2. If there is *no* function call, then the children are kept, which means we return to pattern matching
            //    Note: to avoid infinite loop, we need to remove the 'intent' so we don't end up back here; we put it back later
            let properties = get_properties(lex_state)?;    // advance state to see if funcall
            if lex_state.is_terminal("(") {
                intent = create_mathml_element(&doc, as_str!(name(mathml)));
                intent.set_attribute_value(INTENT_PROPERTY, &properties);
                intent.set_attribute_value(MATHML_FROM_NAME_ATTR, as_str!(name(mathml)));
                intent.set_attribute_value("id", as_str!(mathml.attribute_value("id")
                      .ok_or_else(|| anyhow!("no id on intent function name"))?));
            } else {
                let saved_intent = mathml.attribute_value(INTENT_ATTR).unwrap();
                mathml.remove_attribute(INTENT_ATTR);
                mathml.set_attribute_value(INTENT_PROPERTY, &properties);   // needs to be set before the pattern match
                intent = rules_with_context.match_pattern::<Element<'m>>(mathml)?;
                // debug!("Intent after pattern match:\n{}", mml_to_string(intent));
                mathml.set_attribute_value(INTENT_ATTR, as_str!(saved_intent));
            }
            add_fixity(intent);
            return Ok(intent);      // if we start with properties, then there can only be properties
        },
        Token::ConceptOrLiteral(word) | Token::Number(word) => {
            let concept_name = name_for_concept(word);
            let concept_name = concept_name.as_ref();
            let (leaf_name, leaf_text) = if let Token::Number(_) = lex_state.token {
                ("mn", word)
            } else if matches!(lex_state.token, Token::ConceptOrLiteral(_)) &&
                is_concept_name(lex_state.remaining_str) {
                is_concept = true;
                (concept_name, if is_leaf(mathml) { as_str!(as_text(mathml)) } else { "" })
            } else {
                ("mi", word)
            };
            intent = create_mathml_element(&doc, leaf_name);
            // if the str is part of a larger intent and not the head (e.g., "a" in "f($x, a)", but not the "f" in it), then it is "made up"
            // debug!("    Token::ConceptOrLiteral, word={}, leaf_name={}", word, leaf_name);
            let mathml_name = name(mathml);
            let raw_intent_attr = mathml.attribute_value(INTENT_ATTR);
            intent.set_attribute_value(MATHML_FROM_NAME_ATTR, 
                if word == raw_intent_attr.as_deref().unwrap_or_default() {as_str!(mathml_name)} else {leaf_name});
            intent.set_text(leaf_text);       // '-' and '_' get removed by the rules.
            lex_state.get_next()?;
            if let Token::Property(_) = lex_state.token {
                let properties = get_properties(lex_state)?;
                intent.set_attribute_value(INTENT_PROPERTY, &properties);
            }
            // The node gets the id of the element the intent is on, even if the intent makes several nodes
            // (e.g., "f" and "b" in "f($a, b)"). `set_id_offsets` tells them apart.
            if let Some(id) = mathml.attribute_value("id") {
                intent.set_attribute_value("id", as_str!(id));
            }
            // With no arguments, the intent is a leaf even when it comes from an mrow (e.g., intent='g' on an mrow).
            // Saying it came from an mrow makes code that walks into mrows find its text child instead of an element (issue #1255).
            if !lex_state.is_terminal("(") &&
               !is_leaf_name(intent.attribute_value(MATHML_FROM_NAME_ATTR).as_deref().unwrap_or_default()) {
                intent.set_attribute_value(MATHML_FROM_NAME_ATTR, "mi");
            }
        },
        Token::ArgRef(word) => {
            intent = match find_arg(rules_with_context, &word[1..], mathml, true, false)? {
                Some(e) => {
                    lex_state.get_next()?;
                    e
                },
                None => bail!("intent arg '{}' not found", word),
            };
            if let Token::Property(_) = lex_state.token {
                let properties = get_properties(lex_state)?;
                intent.set_attribute_value(INTENT_PROPERTY, &properties);
            }
        },
        _ => bail!("Illegal 'intent' syntax: found {}", lex_state.token),
    };
    let is_function = lex_state.is_terminal("(");
    if is_function {
        intent = build_function(intent, rules_with_context, lex_state, mathml)?;
        // Arg refs like `$op($arg)` resolve `op`'s intent as a leaf first (so `nofix=` may
        // already be set). Once arguments are attached, drop `:nofix:` so `add_fixity`
        // / the default function path can apply (e.g. `probability` → "probability of x").
        clear_nofix_property(intent);
    }
    // debug!("    end build_intent: state: {}     piece:\n{}", lex_state, mml_to_string(intent));
    if is_concept || is_function {      // otherwise, it's a number or an arg, which has its own MathML or intent
        rename_if_wrong_argument_count(intent);
    }
    add_fixity(intent);
    return Ok(intent);
}

/// The name of the node for `concept` in the intent tree. If it is also the name of a MathML element (e.g., "cn" in "cn($u)",
/// which is a Jacobi elliptic function), a "_" is added so that the node isn't taken for that element. The "_" isn't spoken.
fn name_for_concept(concept: &str) -> Cow<'_, str> {
    // "a" is a likely name, and nothing treats it differently
    if concept != "a" && is_mathml_name(concept) {
        return Cow::Owned(format!("{concept}_"));
    }
    return Cow::Borrowed(concept);
}

/// The concept that a node of the intent tree is named for (see `name_for_concept` and `rename_if_wrong_argument_count`)
fn concept_from_name(node_name: &str) -> &str {
    return node_name.strip_suffix('_')
        .filter(|&concept| is_mathml_name(concept) || crate::definitions::in_speech_definitions("IntentArgumentCounts", concept))
        .unwrap_or(node_name);
}

/// The speech rules for some intents need a certain number of arguments (see `IntentArgumentCounts` in definitions.yaml).
/// With fewer, a rule fails and there is no speech at all; with more, the others aren't spoken.
/// If an author gave the wrong number, add "_" to the name so that those rules don't match. The "_" isn't spoken.
fn rename_if_wrong_argument_count(intent: Element) {
    let intent_name = name(intent).to_string();
    // in "$f($a,$b)", the "_" might have been added to `f` before it had arguments
    let concept = intent_name.strip_suffix('_').unwrap_or(&intent_name);
    let is_right = crate::definitions::SPEECH_DEFINITIONS.with(|definitions| {
        let definitions = definitions.borrow();
        let counts = definitions.get_hashmap("IntentArgumentCounts")?.get(concept)?;
        return Some(counts.split('|').any(|count| is_right_count(intent, count.trim())));
    });
    match is_right {
        Some(true) => set_mathml_name(intent, concept),
        Some(false) => set_mathml_name(intent, &format!("{concept}_")),
        None => (),     // not in the table: any number is ok
    }

    fn is_right_count(intent: Element, count: &str) -> bool {
        let n_args = count_arguments(intent);
        return match count {
            "leaf" => intent.children().iter().any(|child| child.text().is_some_and(|text| !text.text().is_empty())),
            "rows" => n_args > 0 && intent.children().iter().all(|&row| matches!(as_str!(name(as_element(row))), "mtr" | "mlabeledtr")),
            _ => match count.strip_suffix('+') {
                Some(min) => min.parse::<usize>().is_ok_and(|min| n_args >= min),
                None => count.parse() == Ok(n_args),
            },
        };
    }
}

/// The number of arguments of a node in the intent tree (a leaf only has text)
fn count_arguments(intent: Element) -> usize {
    return intent.children().iter().filter(|child| child.element().is_some()).count();
}

/// Remove `:nofix:` from `data-intent-property` (used after a leaf concept becomes a function head).
fn clear_nofix_property(intent: Element) {
    let Some(raw) = intent.attribute_value(INTENT_PROPERTY) else { return; };
    if !raw.split(':').any(|p| p == "nofix") {
        return;
    }
    let mut cleaned = String::from(":");
    for part in raw.split(':') {
        if !part.is_empty() && part != "nofix" {
            cleaned.push_str(part);
            cleaned.push(':');
        }
    }
    if cleaned == ":" {
        intent.remove_attribute(INTENT_PROPERTY);
    } else {
        intent.set_attribute_value(INTENT_PROPERTY, &cleaned);
    }
}

fn is_concept_name(s: &str) -> bool {
    let mut chars = s.chars();
    
    if let Some(':') = chars.next() {
        // Use find to consume all ASCII letters. 
        // The first character that FAILS the condition is returned by find.
        match chars.by_ref().find(|c| !c.is_ascii_alphabetic()) {
            // If find returns None, it means the rest of the string was entirely letters
            None => true, 
            // If it found a non-letter, that character IS the "next char" to check
            Some(next_c) => matches!(next_c, '(' | ',' | ')'),
        }
    } else {
        // Reset iterator if it doesn't start with ':'
        let mut chars = s.chars();
        match chars.next() {
            None => true,
            Some(c) => matches!(c, '(' | ',' | ')'),
        }
    }
}

pub const INTENT_PROPERTY: &str = "data-intent-property";

/// Get all the properties, stopping we don't have any more
/// Returns the string of the properties terminated with an additional ":"
fn get_properties(lex_state: &mut LexState) -> Result<String> {
    // return the 'hint' leaving the state
    assert!(matches!(lex_state.token, Token::Property(str) if str.starts_with(':')));
    let mut properties = String::with_capacity(60);
    properties.push_str(lex_state.token.as_str());
    loop {
        let token = lex_state.get_next()?;
        if let Token::Property(property) = token {
            properties.push_str(property);
        } else {
            properties.push(':');
            // debug!("      get_properties: returns {}", properties);
            return Ok(simplify_fixity_properties(&properties));
        }
    }
}

/// Maximum depth of the function calls in intents, to prevent stack overflow. It includes the calls that an argument is
/// inside of: "f(g($a))" is two deep, and so is "f($a)" if the intent of the 'a' argument is "g(x)".
const MAX_INTENT_DEPTH: usize = 32;

/// Build a function 'f(...)' where '...' can be empty
///
/// Also handles nested functions like f(...)(...)
/// 
/// Start state: at '('
/// 
/// End state: after ')'
fn build_function<'b, 'r, 'c, 's:'c, 'm:'c>(
            function_name: Element<'m>,
            rules_with_context: &'r mut SpeechRulesWithContext<'c,'s,'m>,
            lex_state: &mut LexState<'b>,
            mathml: Element<'c>) -> Result<Element<'m>> {
    // debug!("  start build_function: name: {}, state: {}", name(function_name), lex_state);
    // application := intent '(' arguments? S ')'  where 'function_name' is 'intent'
    assert!(lex_state.is_terminal("("));
    let mut function = function_name;
    function.set_attribute_value(MATHML_FROM_NAME_ATTR, as_str!(name(mathml)));
    while lex_state.is_terminal("(") {
        lex_state.get_next()?;
        if lex_state.is_terminal(")") {
            // grammar requires at least one argument
            bail!("Illegal 'intent' syntax: missing argument for intent name '{}'", name(function_name));
        }
        if rules_with_context.intent_depth >= MAX_INTENT_DEPTH {
            bail!("Intent is too deeply nested to process");
        }
        rules_with_context.intent_depth += 1;
        let children = build_arguments(rules_with_context, lex_state, mathml);
        rules_with_context.intent_depth -= 1;       // also if there was an error because the error might be recovered from
        let children = children?;
        function = lift_function_name(rules_with_context.get_document(), function, children);

        if !lex_state.is_terminal(")") {
            bail!("Illegal 'intent' syntax: missing ')' for intent name '{}'", name(function_name));
        }
        lex_state.get_next()?;
    }

    // A nested head such as (f∘g)(x) is wrapped in a new apply-function that otherwise has no id.
    // Navigation records @id, so the wrapper keeps the source element's id.
    if function.attribute_value("id").is_none() &&
        let Some(id) = mathml.attribute_value("id") {
        function.set_attribute_value("id", as_str!(id));
    }

    // debug!("  end build_function/# children: {}, #state: {}  ..[bfa] function name: {}",
    //     function.children().len(), lex_state, mml_to_string(function));
    return Ok(function);
}

// process all the args of a function
// Start state: after '('
// End state: on ')'
fn build_arguments<'b, 'r, 'c, 's:'c, 'm:'c>(
            rules_with_context: &'r mut SpeechRulesWithContext<'c,'s,'m>,
            lex_state: &mut LexState<'b>,
            mathml: Element<'c>) -> Result<Vec<Element<'m>>> {
    // arguments := intent ( ',' intent )*' 
    // debug!("    start build_args state: {}", lex_state);

    // there is at least one arg
    let mut children = Vec::with_capacity(lex_state.remaining_str.len()/3 + 1);   // conservative estimate ('3' - "$x,");
    children.push( build_intent(rules_with_context, lex_state, mathml)? );   // arg before ','
    // debug!("  build_args: # children {};  state: {}", children.len(), lex_state);

    while lex_state.is_terminal(",") {
        lex_state.get_next()?;
        children.push( build_intent(rules_with_context, lex_state, mathml)? );   // arg before ','
        // debug!("    build_args, # children {};  state: {}", children.len(), lex_state);
    }

    // debug!("    end build_args, # children {};  state: {}", children.len(), lex_state);
    return Ok(children);
}

/// lift the children up to LITERAL_NAME
fn lift_function_name<'m>(doc: Document<'m>, function_name: Element<'m>, children: Vec<Element<'m>>) -> Element<'m> {
    // debug!("    lift_function_name: {} ({} children)", name(function_name), children.len());
    // debug!("    lift_function_name: {}", mml_to_string(function_name));
    if matches!(as_str!(name(function_name)), "mi" | "mn") ||
       (is_leaf(function_name) && !as_text(function_name).is_empty()) {   // e.g., an 'mtext' in "$f($x)"
        // simple/normal case of f(x,y)
        // don't want to say that this is a leaf -- doing so messes up because it potentially has children
        set_mathml_name(function_name, &name_for_concept(as_str!(as_text(function_name))));
        function_name.set_text("");
        function_name.replace_children(children);
        if name(function_name).find(|ch: char| ch!='_' && ch!='-').is_none() {
            let properties = function_name.attribute_value(INTENT_PROPERTY).as_deref().unwrap_or(":").to_owned();
            function_name.set_attribute_value(INTENT_PROPERTY, &(properties + "silent:"));
        }
        return function_name;
    } else if function_name.children().is_empty() ||
              (function_name.children().len() == 1 && matches!(function_name.children()[0], ChildOfElement::Text(_))) {
        // "...  :property(...)" -- no function name
        function_name.replace_children(children);
        return function_name;
    } else {
        // more complicated case of nested name: f(x)(y,z)
        // create an apply_function(f(x), y, z)
        let result = create_mathml_element(&doc, IMPLICIT_FUNCTION_NAME);
        result.set_attribute_value(MATHML_FROM_NAME_ATTR, "mrow");
        result.append_child(function_name);
        result.append_children(children);
        return result;
    }
}


/// look for @arg=name in mathml
/// if 'check_intent', then look at an @intent for this element (typically false for non-recursive calls)
fn find_arg<'r, 'c, 's:'c, 'm:'c>(
    rules_with_context: &'r mut SpeechRulesWithContext<'c,'s,'m>,
    name: &str,
    mathml: Element<'c>,
    skip_self: bool,
    no_check_inside: bool) -> Result<Option<Element<'m>>> {
    // debug!("Looking for '{}' in\n{}", name, mml_to_string(mathml));
    if !skip_self &&
        let Some(arg_val) = mathml.attribute_value("arg") {
            // debug!("looking for '{}', found arg='{}'", name, arg_val);
            if name == arg_val {
                // check to see if this mathml has an intent value -- if so the value is the value of its intent value
                if let Some(intent_str) = mathml.attribute_value(INTENT_ATTR) {
                    return with_original_element(mathml, || {
                        let mut lex_state = LexState::init(intent_str.trim())?;
                        return Ok( Some( build_intent(rules_with_context, &mut lex_state, mathml)? ) );
                    });
                } else {
                    return Ok( Some( rules_with_context.match_pattern::<Element<'m>>(mathml)? ) );
                }
            } else if no_check_inside {
                return Ok(None);       // don't look inside 'arg'
            }
        }

    if no_check_inside && mathml.attribute_value(INTENT_ATTR).is_some() {
        return Ok(None);           // don't look inside 'intent'
    }

    if is_leaf(mathml){
        return Ok(None);
    }

    for child in mathml.children() {
        let child = as_element(child);
        if let Some(element) = find_arg(rules_with_context, name, child, false, true)? {
            return Ok( Some(element) );
        }
    }

    return Ok(None);               // not present
}

#[cfg(test)]
mod tests {
    #[allow(unused_imports)]
    use crate::init_logger;
    use crate::errors::Result;
    #[allow(unused_imports)]
    use log::debug;
    use sxd_document_no_unsafe::parser;
    use std::panic::{catch_unwind, AssertUnwindSafe};


    fn test_intent(mathml: &str, target: &str, intent_error_recovery: &str) -> bool {
		use crate::interface::*;
        use crate::pretty_print::mml_to_string;
		// this forces initialization
        init_panic_handler();
        let result = catch_unwind(AssertUnwindSafe(|| {
            crate::interface::set_rules_dir(super::super::abs_rules_dir_path()).unwrap();
            set_preference("Language", "en").unwrap();
            set_preference("IntentErrorRecovery", intent_error_recovery).unwrap();
            set_preference("SpeechStyle", "SimpleSpeak").unwrap();      // avoids possibility of "LiteralSpeak"
            let package1 = &parser::parse(mathml).expect("Failed to parse test input");
            let mathml = get_element(package1);
            trim_element(mathml, false);
            // debug!("test:\n{}", mml_to_string(mathml));
            
            let package2 = &parser::parse(target).expect("Failed to parse target input");
            let target = get_element(package2);
            trim_element(target,true);
            // debug!("target:\n{}", mml_to_string(target));

            match crate::speech::intent_from_mathml(mathml, package2.as_document()) {
                Ok(_result) => {
                    // debug!("result:\n{}", mml_to_string(_result));
                    Ok(())
                },
                Err(e) => {
                    panic!("Error in intent: {}\nMathML: {}", e, mml_to_string(mathml));
                }
            }
        }));
        match crate::interface::report_any_panic(result) {
            Ok(_) => true,
            Err(e) => {
                eprintln!("{}", e);
                false
            }
        }
    }

    /// `set_id_offsets`: the first element with an id has no offset; the later ones with the same id get 1, 2, ...
    /// in document order. An element that already has an offset keeps it, and the new ones get offsets after the
    /// largest one, so it can be run again after nodes are added (as navigation does).
    #[test]
    fn set_id_offsets_numbers_duplicate_ids() -> Result<()> {
        let package = parser::parse("<math id='m'><a id='x'/><b id='y'/><c id='x'><d id='x' data-id-offset='2'/></c><e id='x'/></math>")
                        .expect("Failed to parse test input");
        let math = crate::interface::get_element(&package);
        super::set_id_offsets(math);
        let offsets = math.children().iter()
                        .flat_map(|child| {
                            let child = child.element().unwrap();
                            let mut elements = vec![child];
                            elements.extend(child.children().iter().filter_map(|grandchild| grandchild.element()));
                            elements
                        })
                        .map(|element| format!("{}:{}", super::name(element), element.attribute_value(super::ID_OFFSET).as_deref().unwrap_or("-")))
                        .collect::<Vec<String>>();
        assert_eq!(offsets, ["a:-", "b:-", "c:3", "d:2", "e:4"]);
        assert!(math.attribute_value(super::ID_OFFSET).is_none());
        return Ok(());
    }

    #[test]
    fn infer_binomial() -> Result<()> {
        let mathml = "<mrow intent='binomial($n, $m)'>
                <mo>(</mo>
                <mfrac linethickness='0'> <mn arg='n'>7</mn> <mn arg='m'>3</mn> </mfrac>
                <mo>)</mo>
            </mrow>";
        let intent = "<binomial data-from-mathml='mrow' data-intent-property=':infix:'> <mn data-from-mathml='mn' arg='n'>7</mn> <mn data-from-mathml='mn' arg='m'>3</mn>  </binomial>";
        assert!(test_intent(mathml, intent, "Error"));
        return Ok(());
    }

    #[test]
    fn infer_binomial_intent_arg() -> Result<()> {
        let mathml = "<msubsup intent='$op($n,$m)'>
                <mi arg='op' intent='binomial'>C</mi>
                <mi arg='n'>n</mi>
                <mi arg='m'>m</mi>
            </msubsup>";
        let intent = "<binomial data-from-mathml='msubsup' data-intent-property=':infix:'> <mi data-from-mathml='mi' arg='n'>n</mi> <mi data-from-mathml='mi' arg='m'>m</mi></binomial>";
        assert!(test_intent(mathml, intent, "Error"));
        return Ok(());
    }

    #[test]
    fn parse_intent_mapping_forms() -> Result<()> {
        use super::{parse_fixity_mapping, ratio_style_pair, pick_verbosity, binary_separator, is_arity_mode, arity_glue};

        // Ratio-style: verbosity selects a whole `name : glue` pair; glue acts as a binary separator.
        let ratio = "ratio : to | the ratio : to | the ratio : to";
        assert_eq!(ratio_style_pair(ratio, "Terse"), Some(("ratio".to_string(), "to".to_string())));
        assert_eq!(ratio_style_pair(ratio, "Medium"), Some(("the ratio".to_string(), "to".to_string())));
        let ratio_terse = parse_fixity_mapping(ratio, "Terse");
        assert_eq!(ratio_terse.name, "ratio");
        assert_eq!(binary_separator(&ratio_terse), Some("to"));
        assert!(!is_arity_mode(&ratio_terse));
        assert_eq!(arity_glue(&ratio_terse, 2), None);

        // `|` selects terse/medium/verbose within one piece.
        assert_eq!(pick_verbosity("sin | sine", "Terse"), "sin");
        assert_eq!(pick_verbosity("sin | sine", "Medium"), "sine");

        // Arity template: `:`-separated glue options, `,`-separated glue words imply arity.
        let sum = parse_fixity_mapping("sum: over: from,to", "Medium");
        assert_eq!(sum.name, "sum");
        assert_eq!(sum.glue, vec!["over".to_string(), "from,to".to_string()]);
        assert!(is_arity_mode(&sum));
        assert_eq!(arity_glue(&sum, 3), Some(vec!["from", "to"]));
        assert_eq!(arity_glue(&sum, 1), None);       // no zero-word option -> falls back to "of"

        // Binary separator: a single non-comma glue option.
        let quotient = parse_fixity_mapping("integer part: divided by", "Medium");
        assert_eq!(quotient.name, "integer part");
        assert_eq!(binary_separator(&quotient), Some("divided by"));
        assert!(!is_arity_mode(&quotient));

        // Bracketing: `open; name; close`, with `|` verbosity inside the name.
        let norm = parse_fixity_mapping("; norm| norm| norm; end norm", "Verbose");
        assert_eq!((norm.open.as_str(), norm.name.as_str(), norm.close.as_str()), ("", "norm", "end norm"));
        Ok(())
    }

    #[test]
    fn silent_underscore() -> Result<()> {
        let mathml = "<mrow><mi intent='__-'>silent</mi><mo>+</mo><mi>e</mi></mrow>";
        let intent = "<mrow data-from-mathml='mrow'>
                                <mi data-from-mathml='mi'>__-</mi>
                                <mo data-from-mathml='mo'>+</mo>
                                <mi data-from-mathml='mi'>e</mi>
                            </mrow>";
        assert!(test_intent(mathml, intent, "Error"));
        return Ok(());
    }


    #[test]
    fn silent_underscore_function() -> Result<()> {
        let mathml = "<mrow intent='__-_(speak, this)'></mrow>";
        let intent = "<__-_ data-from-mathml='mrow' data-intent-property=':silent:'>
                                <mi data-from-mathml='mi'>speak</mi>
                                <mi data-from-mathml='mi'>this</mi>
                            </__-_>";
        assert!(test_intent(mathml, intent, "Error"));
        return Ok(());
    }

    #[test]
    fn nofix_intent_trivial() -> Result<()> {
        // Authors write bare concept names; IntentMappings `nofix=` supplies the leaf fixity.
        let mathml = "<mi intent='set-of-integers'>ℤ</mi>";
        let intent = "<set-of-integers data-from-mathml='mi' data-intent-property=':nofix:'>ℤ</set-of-integers>";
        assert!(test_intent(mathml, intent, "Error"));
        return Ok(());
    }


    #[test]
    fn nofix_intent_args() -> Result<()> {
        let mathml = "<mi intent='foo:nofix(first, second)'>foo content</mi>";
        let intent = r#"<foo id='Mfo9mib6-0-literal-0' data-intent-property=':nofix:' data-from-mathml='mi'>
                <first data-from-mathml='first' id='Mfo9mib6-0-literal-1'>ℤ</first>
                <second data-from-mathml='second' id='Mfo9mib6-0-literal-2'>ℤ</second>
            </foo>"#;
        assert!(test_intent(mathml, intent, "Error"));
        return Ok(());
    }

    #[test]
    fn intent_multiple_properties() -> Result<()> {
        let mathml = "<mrow intent='foo:silent:int(bar:positive-int:int, $a:foo:bar:foo-bar, $b:number)'>
                <mi arg='a'>a</mi>
                <mo arg='p' intent='plus'>+</mo>
                <mi arg='b' intent=':negative-int:int'>b</mi>
            </mrow>";
        let intent = "<foo data-intent-property=':int:silent:' data-from-mathml='mrow'>
                                <mi data-from-mathml='mi' data-intent-property=':positive-int:int:'>bar</mi>
                                <mi data-from-mathml='mi' arg='a' data-intent-property=':foo:bar:foo-bar:'>a</mi>
                                <mi data-from-mathml='mi' arg='b' data-intent-property=':number:'>b</mi>
                            </foo>";
        assert!(test_intent(mathml, intent, "Error"));
        return Ok(());
    }
    #[test]
    fn intent_nest_no_arg_call() -> Result<()> {
        let mathml = "<mrow intent='foo(bar())'>
                <mi arg='a'>a</mi>
                <mo arg='p' intent='plus'>+</mo>
                <mi arg='b'>b</mi>
                <mo arg='f' intent='factorial'>!</mo>
            </mrow>";
        let intent = "<foo><bar></bar></foo>";
        assert!(!test_intent(mathml, intent, "Error"));
        return Ok(());
    }

    #[test]
    fn intent_hints() -> Result<()> {
        let mathml = "<mrow intent='foo:silent(bar:postfix(3))'>
                <mi arg='a'>a</mi>
                <mo arg='p' intent='plus'>+</mo>
                <mi arg='b'>b</mi>
                <mo arg='f' intent='factorial'>!</mo>
            </mrow>";
        let intent = "<foo data-intent-property=':silent:' data-from-mathml='mrow'>
                                <bar data-intent-property=':postfix:' data-from-mathml='mrow'>
                                    <mn data-from-mathml='mn'>3</mn>
                                </bar>
                            </foo>";
        assert!(test_intent(mathml, intent, "Error"));
        return Ok(());
    }
    
    #[test]
    fn intent_hints_and_type() -> Result<()> {
        let mathml = "<mrow intent='foo:is-foolish:function($b)'>
                <mi arg='a'>a</mi>
                <mo arg='p' intent='plus'>+</mo>
                <mi intent='b:int' arg='b'>b</mi>
                <mo arg='f' intent='factorial'>!</mo>
            </mrow>";
        let intent = "<foo data-intent-property=':is-foolish:function:' data-from-mathml='mrow'>
                                <mi data-intent-property=':int:' data-from-mathml='mi'>b</mi>
                            </foo>";
        assert!(test_intent(mathml, intent, "Error"));
        return Ok(());
    }

    #[test]
    fn intent_in_intent_first_arg() -> Result<()> {
        let mathml = "<mrow intent='p(f(b), a)'>
                <mi arg='a'>a</mi>
                <mo arg='p' intent='plus'>+</mo>
                <mi arg='b'>b</mi>
                <mo arg='f' intent='factorial'>!</mo>
            </mrow>";
        let intent = "<p data-from-mathml='mrow'>
                                <f data-from-mathml='mrow'>
                                    <mi data-from-mathml='mi'>b</mi>
                                </f>
                                <mi data-from-mathml='mi'>a</mi>
                            </p>";
        assert!(test_intent(mathml, intent, "Error"));
        return Ok(());
    }

    #[test]
    fn intent_in_intent_second_arg() -> Result<()> {
        let mathml = "<mrow intent='$p(a,$f(b))'>
                <mi arg='a'>a</mi>
                <mo arg='p' intent='plus'>+</mo>
                <mi arg='b'>b</mi>
                <mo arg='f' intent='factorial'>!</mo>
            </mrow>";
        let intent = "<plus data-from-mathml='mrow' data-intent-property=':infix:'>
                                <mi data-from-mathml='mi'>a</mi>
                                <factorial data-from-mathml='mrow'>
                                    <mi data-from-mathml='mi'>b</mi>
                                </factorial>
                            </plus>";
        assert!(test_intent(mathml, intent, "Error"));
        return Ok(());
    }

    #[test]
    fn intent_with_whitespace() -> Result<()> {
        let mathml = "<mrow intent='  $arrow    ( $a ,  $b,$c )  '>
                <mi arg='a'>A</mi>
                <mover>
                    <mo movablelimits='false' arg='arrow' intent='map'>⟶</mo>
                    <mo arg='U2245' intent='congruence'>≅</mo>
                </mover>
                <mi arg='b'>B</mi>
                <mi arg='c'>C</mi>
            </mrow>";
        let intent = "<map data-from-mathml='mrow'> <mi data-from-mathml='mi' arg='a'>A</mi> <mi data-from-mathml='mi' arg='b'>B</mi> <mi data-from-mathml='mi' arg='c'>C</mi> </map>";
        assert!(test_intent(mathml, intent, "Error"));
        return Ok(());
    }

    #[test]
    fn intent_template_at_toplevel() -> Result<()> {
        let mathml = "<msup intent='$H $n'>
            <mi arg='H' mathvariant='normal'>H</mi>
            <mn arg='n'>2</mn>
            </msup>";
        let intent = "<mrow><mi arg='H' mathvariant='normal'>H</mi><mn arg='n'>2</mn></mrow>";
        assert!(!test_intent(mathml, intent, "Error"));
        return Ok(());
    }

    #[test]
    fn intent_with_nested_indirect_head() -> Result<()> {
        let mathml = "<mrow intent='$op($a,$b)'>
                <mi arg='a'>A</mi>
                <mover arg='op' intent='$ra($cong)'>
                    <mo movablelimits='false' arg='ra' intent='map'>⟶</mo>
                    <mo arg='cong' intent='congruence'>≅</mo>
                </mover>
                <mi arg='b'>B</mi>
            </mrow>";
        let intent = "<apply-function data-from-mathml='mrow'>
                                <map data-from-mathml='mrow'>
                                    <mi data-from-mathml='mo'>congruence</mi>
                                </map>
                                <mi data-from-mathml='mi' arg='a'>A</mi>
                                <mi data-from-mathml='mi' arg='b'>B</mi>
                            </apply-function>";
        assert!(test_intent(mathml, intent, "Error"));
        return Ok(());
    }

    #[test]
    fn intent_with_literals() -> Result<()> {
        let mathml = "<mrow intent='vector(1, 0.0, 0.1, -23, -0.1234, last)'>
                <mi>x</mi>
            </mrow>";
        let intent = "<vector data-from-mathml='mrow' data-intent-property=':function:'>
                                <mn data-from-mathml='mn'>1</mn>
                                <mn data-from-mathml='mn'>0.0</mn>
                                <mn data-from-mathml='mn'>0.1</mn>
                                <mn data-from-mathml='mn'>-23</mn>
                                <mn data-from-mathml='mn'>-0.1234</mn>
                                <mi data-from-mathml='mi'>last</mi>
                            </vector>";
        assert!(test_intent(mathml, intent, "Error"));
        return Ok(());
    }

    #[test]
    fn intent_with_template_literals() -> Result<()> {
        let mathml = "<mrow intent='1 0.0 0.1 -23 -0.1234 last'>
                <mi>x</mi>
            </mrow>";
        let intent = "<mrow><mn>1</mn><mn>0.</mn><mn>.1</mn><mn>-23</mn><mn>-.1234</mn><mi>last</mi></mrow>";
        assert!(!test_intent(mathml, intent, "Error"));
        return Ok(());
    }

    #[test]
    fn intent_with_nested_head() -> Result<()> {
        let mathml = "<mrow intent='$ra($cong)($a,$b)'>
                <mi arg='a'>A</mi>
                <mover>
                    <mo movablelimits='false' arg='ra' intent='map'>⟶</mo>
                    <mo arg='cong' intent='congruence'>≅</mo>
                </mover>
                <mi arg='b'>B</mi>
            </mrow>";
        let intent = "<apply-function data-from-mathml='mrow'>
                                <map data-from-mathml='mrow'>
                                    <mi data-from-mathml='mo'>congruence</mi>
                                </map>
                                <mi data-from-mathml='mi' arg='a'>A</mi>
                                <mi data-from-mathml='mi' arg='b'>B</mi>
                            </apply-function>";
        assert!(test_intent(mathml, intent, "Error"));
        return Ok(());
    }


    #[test]
    fn intent_with_nested_head_and_hints() -> Result<()> {
        let mathml = "<mrow intent='pre:prefix(in:infix($a, x))(post:postfix($b))'>
                <mi arg='a'>A</mi>
                <mover>
                    <mo intent='map'>⟶</mo>
                    <mo intent='congruence'>≅</mo>
                </mover>
                <mi arg='b'>B</mi>
            </mrow>";
        let intent = "<apply-function data-from-mathml='mrow'>
                <pre data-intent-property=':prefix:' data-from-mathml='mrow'>
                    <in data-intent-property=':infix:' data-from-mathml='mrow'>
                        <mi data-from-mathml='mi' arg='a'>A</mi>
                        <mi data-from-mathml='mi'>x</mi>
                    </in>
                </pre>
                <post data-intent-property=':postfix:' data-from-mathml='mrow'>
                    <mi data-from-mathml='mi' arg='b'>B</mi>
                </post>
            </apply-function>";
        assert!(test_intent(mathml, intent, "Error"));
        return Ok(());
    }


    #[test]
    fn intent_double_indirect_head() -> Result<()> {
        let mathml = "<mrow intent='$m:prefix($c)($a,$b)'>
                <mi arg='a'>A</mi>
                <mover>
                    <mo movablelimits='false' arg='m' intent='map'>⟶</mo>
                    <mo arg='c' intent='congruence'>≅</mo>
                </mover>
                <mi arg='b'>B</mi>
            </mrow>";
        let intent = "<apply-function data-from-mathml='mrow'>
                                <map data-intent-property=':prefix:' data-from-mathml='mrow'>
                                    <mi data-from-mathml='mo'>congruence</mi>
                                </map>
                                <mi data-from-mathml='mi' arg='a'>A</mi>
                                <mi data-from-mathml='mi' arg='b'>B</mi>
                            </apply-function>";
        assert!(test_intent(mathml, intent, "Error"));
        return Ok(());
    }

    #[test]
    fn intent_missing_open() -> Result<()> {
        let mathml = "<mrow intent='$p $a,$f($b))'>
                <mi arg='a'>a</mi>
                <mo arg='p' intent='plus'>+</mo>
                <mi arg='b'>b</mi>
                <mo arg='f' intent='factorial'>!</mo>
            </mrow>";
        let intent = "<plus> <mi arg='a'>a</mi> <factorial><mi arg='b'>b</mi></factorial> </plus>";
        assert!(!test_intent(mathml, intent, "Error"));
        return Ok(());
    }

    #[test]
    fn intent_no_comma() -> Result<()> {
        let mathml = "<mrow intent='$p($a $f($b))'>
                <mi arg='a'>a</mi>
                <mo arg='p' intent='plus'>+</mo>
                <mi arg='b'>b</mi>
                <mo arg='f' intent='factorial'>!</mo>
            </mrow>";
        let intent = "<plus>
                <mrow>
                    <mi arg='a'>a</mi>
                    <factorial> <mi arg='b'>b</mi> </factorial>
                </mrow>
            </plus>";
        assert!(!test_intent(mathml, intent, "Error"));
        return Ok(());
    }

    #[test]
    fn intent_no_arg() -> Result<()> {
        let mathml = "<mrow intent='factorial()'>
                <mi arg='a'>a</mi>
                <mo arg='p' intent='plus'>+</mo>
                <mi arg='b'>b</mi>
                <mo arg='f' intent='factorial'>!</mo>
            </mrow>";
        let target = "<factorial></factorial>";
        assert!(!test_intent(mathml, target, "Error"));
        return Ok(());
    }

    #[test]
    fn intent_illegal_no_arg() -> Result<()> {
        let mathml = "<mrow intent='factorial()'>
                <mi arg='a'>a</mi>
                <mo arg='p' intent='plus'>+</mo>
                <mi arg='b'>b</mi>
                <mo arg='f' intent='factorial'>!</mo>
            </mrow>";
        let target = "<factorial></factorial>";
        assert!(!test_intent(mathml, target, "Error"));
        return Ok(());
    }

    #[test]
    fn intent_illegal_no_arg_ignore() -> Result<()> {
        let mathml = "<mrow intent='factorial()'>
                <mi arg='a'>a</mi>
                <mo arg='p' intent='plus'>+</mo>
                <mi arg='b'>b</mi>
                <mo arg='f' intent='factorial'>!</mo>
            </mrow>";
        let target = "<mrow data-from-mathml='mrow' intent='factorial()'>
                                <mi data-from-mathml='mi' arg='a'>a</mi>
                                <mi data-from-mathml='mo'>plus</mi>
                                <mi data-from-mathml='mi' arg='b'>b</mi>
                                <mi data-from-mathml='mo'>factorial</mi>
                            </mrow>";
        assert!(test_intent(mathml, target, "IgnoreIntent"));
        return Ok(());
    }

    #[test]
    fn intent_illegal_self_ref() -> Result<()> {
        let mathml = "<mrow intent='foo:is-foolish:function($b)'>
                <mi intent='$b:int' arg='b'>b</mi>
            </mrow>";
        let target = "<foo data-intent-property=':function:' data-intent-type='is-foolish'><mi data-intent-type='int'>b</mi></foo>";
        assert!(!test_intent(mathml, target, "Error"));
        return Ok(());
    }

    #[test]
    fn infer_missing_second_arg() -> Result<()> {
        let mathml = "<mrow intent='binomial($n,)'>
                <mo>(</mo>
                <mfrac linethickness='0'> <mn arg='n'>7</mn> <mn arg='m'>3</mn> </mfrac>
                <mo>)</mo>
            </mrow>";
        let target = "<binomial data-intent-property='binomial($n,)'> \n
                             <mn data-from-mathml='mn' arg='n'>7</mn> <mn data-from-mathml='mn' arg='m'>3</mn>  </binomial>";
        assert!(!test_intent(mathml, target, "Error"));
        return Ok(());
    }

    #[test]
    fn infer_missing_second_arg_ignore() -> Result<()> {
        let mathml = "<mrow intent='binomial($n,)'>
                <mo>(</mo>
                <mfrac linethickness='0'> <mn arg='n'>7</mn> <mn arg='m'>3</mn> </mfrac>
                <mo>)</mo>
            </mrow>";
        let target = "<mrow data-from-mathml='mrow' intent='binomial($n,)'>
                <mo data-from-mathml='mo'>(</mo>
                <fraction data-from-mathml='mfrac' linethickness='0'> <mn data-from-mathml='mn' arg='n'>7</mn> <mn data-from-mathml='mn' arg='m'>3</mn> </fraction>
                <mo data-from-mathml='mo'>)</mo>
            </mrow>";
            assert!(test_intent(mathml, target, "IgnoreIntent"));
        return Ok(());
    }   

    #[test]
    fn plane1_char_in_concept_name() -> Result<()> {
        let mathml = "<math><mrow><mo intent='🐇'>&#x1F407;</mo><mi>X</mi></mrow></math>";
        let intent = "<math data-from-mathml='math'>
                                <mrow data-from-mathml='mrow'>
                                    <mi data-from-mathml='mo'>🐇</mi>
                                    <mi data-from-mathml='mi'>X</mi>
                                </mrow>
                            </math>";
        assert!(test_intent(mathml, intent, "Error"));
        return Ok(());
    }

    // Intent on <math> must keep a <math> wrapper so navigation has a math ancestor.
    #[test]
    fn math_intent_keeps_math_wrapper() -> Result<()> {
        use crate::interface::{get_element, init_panic_handler, report_any_panic, set_preference, set_rules_dir, trim_element};
        use crate::pretty_print::mml_to_string;
        init_panic_handler();
        let result = catch_unwind(AssertUnwindSafe(|| {
            set_rules_dir(super::super::abs_rules_dir_path()).unwrap();
            set_preference("Language", "en").unwrap();
            set_preference("IntentErrorRecovery", "Error").unwrap();
            set_preference("SpeechStyle", "SimpleSpeak").unwrap();
            let mathml_str = "<math id='math' intent='wibble($x,$y)'>
                    <mi id='x' arg='x'>x</mi><mo>+</mo><mi id='y' arg='y'>y</mi>
                </math>";
            let package = parser::parse(mathml_str).expect("Failed to parse test input");
            let mathml = get_element(&package);
            trim_element(mathml, false);
            let result = crate::speech::intent_from_mathml(mathml, package.as_document())
                .expect("intent_from_mathml failed");
            assert_eq!(super::name(result), "math", "{}", mml_to_string(result));
            assert_eq!(result.attribute_value("id").as_deref(), Some("math"), "{}", mml_to_string(result));
            assert_eq!(result.attribute_value(super::MATHML_FROM_NAME_ATTR).as_deref(), Some("math"));
            assert_eq!(result.children().len(), 1, "{}", mml_to_string(result));
            let concept = super::as_element(result.children()[0]);
            assert_eq!(super::name(concept), "wibble", "{}", mml_to_string(result));
            assert_ne!(concept.attribute_value(super::MATHML_FROM_NAME_ATTR).as_deref(), Some("math"));
            assert_eq!(concept.children().len(), 2, "{}", mml_to_string(result));
            let x = super::as_element(concept.children()[0]);
            let y = super::as_element(concept.children()[1]);
            assert_eq!(super::name(x), "mi");
            assert_eq!(x.attribute_value("id").as_deref(), Some("x"));
            assert_eq!(super::name(y), "mi");
            assert_eq!(y.attribute_value("id").as_deref(), Some("y"));
            return Ok(());
        }));
        return report_any_panic(result);
    }

    /// Every intent that has speech in definitions.yaml must be spoken with any number of arguments, and all of the arguments must be
    /// spoken. In every language, this is also checked for the intents that have rules of their own (`IntentArgumentCounts`)
    /// and for some that have rules only in some languages.
    #[test]
    fn all_arguments_are_spoken() -> Result<()> {
        use crate::interface::*;
        const RULES_IN_SOME_LANGUAGES: [&str; 14] = ["arc", "curl", "divergence", "gradient", "imaginary-part", "line-segment", "logarithm",
            "measure-of-angle", "minus", "modulo", "point", "real-part", "repeating-decimal", "vector"];
        // unusual letters, so that they aren't in the words that are spoken
        const ARGS: [&str; 4] = ["θ", "ψ", "ξ", "ζ"];

        set_rules_dir(crate::abs_rules_dir_path())?;
        // "zz" is for tests and has few rules
        let languages = get_supported_languages()?.into_iter().filter(|language| language != "zz" && !language.starts_with("zz-"));
        // each thread has its own preferences and rules
        let threads = languages.map(|language| std::thread::spawn(move || check_language(&language))).collect::<Vec<_>>();
        for thread in threads {
            thread.join().unwrap()?;
        }
        return Ok(());

        fn check_language(language: &str) -> Result<()> {
            set_rules_dir(crate::abs_rules_dir_path())?;
            set_preference("Language", language)?;
            for style in ["ClearSpeak", "SimpleSpeak"] {
                set_preference("SpeechStyle", style)?;
                let letters = ARGS.map(|letter| {
                    set_mathml(format!("<math><mi>{letter}</mi></math>")).unwrap();
                    return get_spoken_text().unwrap();
                });
                let mut intents = crate::definitions::SPEECH_DEFINITIONS.with(|definitions| {
                    let definitions = definitions.borrow();
                    let mut names: Vec<String> = definitions.get_hashmap("IntentArgumentCounts").unwrap().keys().cloned().collect();
                    if language == "en" {
                        names.extend(definitions.get_hashmap("IntentMappings").unwrap().keys().cloned());
                    }
                    return names;
                });
                intents.extend(RULES_IN_SOME_LANGUAGES.map(|name| name.to_string()));
                for intent in intents {
                    speak(language, style, &format!("<math><mi intent='{intent}'>x</mi></math>"))?;
                    for n_args in 1..=ARGS.len() {
                        let args = (0..n_args).map(|i| format!("$a{i}")).collect::<Vec<_>>().join(",");
                        let children = (0..n_args).map(|i| format!("<mi arg='a{i}'>{}</mi>", ARGS[i])).collect::<String>();
                        let speech = speak(language, style, &format!("<math><mrow intent='{intent}({args})'>{children}</mrow></math>"))?;
                        for letter in &letters[..n_args] {
                            assert!(speech.contains(letter.as_str()), "{language}/{style}: '{letter}' is not in '{intent}({args})': '{speech}'");
                        }
                    }
                }
            }
            return Ok(());
        }

        fn speak(language: &str, style: &str, mathml: &str) -> Result<String> {
            set_mathml(mathml)?;
            return Ok(get_spoken_text().unwrap_or_else(|e| panic!("{language}/{style}: {mathml}: {}", errors_to_string(&e))));
        }
    }
}
