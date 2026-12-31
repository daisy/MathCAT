#![allow(clippy::needless_return)]

// Chemistry detection overview
// ============================
//
// Terms
// -----
// chemical formula -- a molecule (one or more elements with bonds), including state.
// chemical equation -- chemistry-specific notation with concentration, arrows, "=", "+", etc.,
//    and (mostly) chemical formulas as operands. Exceptions: equilibrium constant, numbers, identifiers.
//    Equations are required to be an mrow (FIX?: adorned mrow?). If any child rules an equation out,
//    the whole mrow is ruled out. Formula and equation are distinguished because some ops (e.g. "=")
//    appear in both.
//
// Pipeline (chicken-and-egg with structure)
// -----------------------------------------
// Reliable detection wants good structure, but fixing structure (bonds vs equality, split/merge
// element tokens) needs to know it is chemistry. Approach:
//   During clean_mathml (bottom-up):
//     1. mi/mtext: known chem element / abbreviation / nuclear symbol → MAYBE_CHEMISTRY
//     2. msub/msup/msubsup/mmultiscripts: chem-looking base + chem-looking scripts → MAYBE_CHEMISTRY
//     3. mrows ("show me" before rewriting, since chemistry is uncommon):
//        Pass 1: split long mi/mtext into elements; mark bond-like ops next to MAYBE_CHEMISTRY
//        Pass 2: consecutive marked run → score; keep/restructure if chemistry, else clear marks
//   After canonicalize, scan_and_mark_chemistry promotes MAYBE_* to data-chem-formula /
//   data-chem-equation (or undoes temporary changes for a second parse).
//
// Forced chemistry (skip / override heuristics)
// ---------------------------------------------
// * Preference Chemistry != "Off", or intent :chemical-formula / :chemical-equation
// * MathJax mhchem: data-latex starting with control word \ce (not e.g. \centering) is treated like
//   intent=":chemical-equation" (set on the node and lifted to math). Skipped under LiteralSpeak
//   or ancestor/self intent :literal (canonicalize must not chem-rewrite literal markup).
//
// Scoring model
// -------------
// Likelihoods are integers. CHEMISTRY_THRESHOLD (5) accepts; NOT_CHEMISTRY (-10000) vetoes;
// partial negatives (e.g. -3, -4) can accumulate. Consecutive positive formula children get a bonus.
//
// Element recognition
// -------------------
// * Periodic-table symbols (correct capitalization) via elements_rs
// * Abbreviations Me, Et, R, Ph, X (Ac stays actinium, not acetyl)
// * Scores: 1-letter italic 1, mathvariant=normal 2, 2-letter 3; nuclear e/p/n/α/β/γ score 0
// * Token repair: split multi-element leaves ("NaCl"); merge adjacent single letters ("N""a")
//
// Formula heuristics (likely_chem_formula / adorned / operators)
// -------------------------------------------------------------
// * Subscripts: integers (weak +); states s/l/g/aq/eau (+2); n / 2n-like weaker (-)
// * Superscripts: charges (+/-/·), roman oxidation states, primes on R, digits+charge
// * mmultiscripts / nuclides: mass/atomic-number ranges vs Z; particles (¹₀n, ⁰₋₁e, ...); Lewis-dot prescripts
// * Bonds/ops: - (or a longer dash) ⋅ : = ═ ∷ ≡ ::: ≣ :::: ⋮; (=)/(≡) only if neighbor elements allow double/triple bonds
//   (CH₂ special-case for C=); ( ) [ ] and invisible ops are neutral
// * Bracketed molecule groups: bonus if parent is scripted (multiplicity)
// * Short known 1–2 letter formulae from a whitelist can bump to threshold
// * Element order (IUPAC-inspired, is_order_ok): reject noble gases in compounds; allow if structural
//   (repeated element), ends with H (e.g. OH), contains C+H+O, Hill/alphabetical, or electronegativity order
//
// Equation heuristics (likely_chem_equation / sanity check)
// --------------------------------------------------------
// * Ops: + = - · ℃ ° ‡ ∆ ×; reaction/equilibrium/resonance arrows (incl. Unicode 17 and MathJax PUA)
// * Arrows may be under/over-scripted (canonicalization has changed mhchem's built-up ↽/⇀ arrows to real ones)
// * Equilibrium constant K / K_… and following mfrac get credit
// * States (g)/(aq)/… and concentrations [formula] in equation context
// * Sanity: non-empty chem elements; for LHS op RHS with =/arrow, element sets should match unless
//   both sides have nuclear-style prescripts (decay)
//
// Accept / reject
// ---------------
// Accept when forced (\ce / chem intent) or likelihood ≥ threshold (formula preferred over equation
// if both fit). Otherwise clear MAYBE marks and undo split/merge/added nodes if needed.
//
// After it is accepted
// --------------------
// * With an intent, what wasn't scored as chemistry is marked too: elements, formulas with scripts, "+", and arrows
// * mark_dative_bonds (only with an intent), mark_electron_configurations, and mark_specifications mark notation that is written
//   differently in some braille codes (e.g., CMU), so that the rules don't have to deal with all the ways to write it in MathML

use sxd_document_no_unsafe::dom::{Element, Document, ChildOfElement};
#[allow(unused_imports)]
use sxd_document_no_unsafe::{as_str, as_qname};
use crate::canonicalize::*;
use crate::canonicalize::NameStr;
use crate::pretty_print::mml_to_string;
use crate::xpath_functions::{is_leaf, IsNode};
use lazy_regex::{lazy_regex, Lazy};
use regex::Regex;
use crate::xpath_functions::IsBracketed;
use phf::{phf_map, phf_set};
use std::convert::TryInto;
#[allow(unused_imports)]
use log::{error, debug};
use std::collections::HashSet;
use std::cmp::Ordering;
use crate::errors::*;
use elements_rs::{
    AtomicNumber, Electronegativity, Element as PeriodicElement, ElementCategory,
    ElementClassification,
};


pub static NOT_CHEMISTRY: i32 = -10000;  // should overwhelm any positive signal
static NOT_CHEMISTRY_THRESHOLD: i32 = -10000/2;  // value for testing -- that way some can be added to NOT_CHEMISTRY and still meet the test
static CHEMISTRY_THRESHOLD: i32 = 5;   // if this changes, change CHEMISTRY_THRESHOLD_STR


/// this might be chemistry -- should only exist during canonicalization
pub static MAYBE_CHEMISTRY: &str = "data-maybe-chemistry";

/// Marks a table whose cells have been scanned for chemistry -- only exists while scanning (see `likely_chem_table`)
static CHEM_TABLE_SCANNED: &str = "data-chem-table-scanned";
thread_local! {
    /// true if `likely_chem_table` has marked a table since the marks were last removed
    static IS_CHEM_TABLE_SCANNED_MARKED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// true if `likely_chem_table` removed what the chemistry parse added to a cell, so the cell needs to be parsed again
    static IS_CHEM_TABLE_CELL_CHANGED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Attr flag to indicate chemical equation
static CHEM_EQUATION: &str = "data-chem-equation";
/// Attr flag to indicate chemical formula
static CHEM_FORMULA: &str = "data-chem-formula";
/// Attr flag to indicate chemical element
static CHEM_ELEMENT: &str = "data-chem-element";
static CHEM_FORMULA_OPERATOR: &str = "data-chem-formula-op";
static CHEM_EQUATION_OPERATOR: &str = "data-chem-equation-op";
static CHEM_STATE: &str = "data-chem-state";
/// Marks an orbital: "atomic" for a sublevel with its number of electrons and/or its orbital (the "p" part of "2p²"), or
/// "molecular" for a Greek letter with scripts ("σ*"). If scripts are nested, only the outermost element is marked.
/// The letter for the sublevel is marked with "sublevel" (a roman "s" after a number isn't seconds).
static CHEM_ORBITAL: &str = "data-chem-orbital";
/// Marks what separates two sublevels in an electron configuration: "," or ";", or if it is a space, what is after the space.
static CHEM_ORBITAL_SEPARATOR: &str = "data-chem-orbital-separator";
/// Marks the electrons in an orbital that are drawn as arrows in a box or on a line: "empty", "up", "down", "paired", or "parallel".
static CHEM_SPIN: &str = "data-chem-spin";
/// Marks a word in parentheses after a formula, such as "(diluted)". The value is the abbreviation if it is a state of matter, otherwise "true".
static CHEM_SPECIFICATION: &str = "data-chem-specification";

/// mark a new chem element that happened due to splitting a leaf
pub static SPLIT_TOKEN: &str = "data-split";

/// mark a new chem element that happened due to merging two leaves
static MERGED_TOKEN: &str = "data-merged";
// Also set if the first letter was in front of a script and was merged into its base ("C", "u^2+"). It is needed to undo the merge.
static MERGED_INTO_SCRIPT: &str = "data-merged-into-script";

/// these can be in the base of an under/over script
fn is_chem_equation_arrow(ch: char) -> bool {
    matches!(ch,
        // reaction arrows
        '→' | '➔' | '←' | '⟶' | '⟵' | '⤻' | '⇒' | '⇐' | '⟹' | '⟸' |
        // equilibrium
        '⇋' | '⇌' | '⇄' | '⇆' | '⥂' | '⥄' | '⥃' |
        // mesomerism / resonance (left-right)
        '↔' | '⟷' | '⇔' | '⟺' |
        // vertical / other chem arrows
        '↑' | '↓' | '↿' | '↾' | '⇃' | '⇂' | '⥮' | '⥯' | '⇷' | '⇸' | '⤉' | '⤈' |
        '\u{1f8d0}' | '\u{1f8d1}' | '\u{1f8d2}' | '\u{1f8d3}' | '\u{1f8d4}' | '\u{1f8d5}' | // new Unicode equilibrium arrows
        '\u{1f8d6}' | '\u{1f8d7}'   // Unicode 17 arrows for unsuccessful reactions (through X, with double slash)
        // (canonicalization changes MathJax 4's private-use arrows to real ones)
    )
}

/// If `latex` is one of mhchem's arrows (MathJax 3's `\longrightleftharpoons`, MathJax 4's `\mhchemlongrightleftharpoons`, ...),
/// possibly inside `\mathrel{...}`, return the Unicode arrow for it.
/// MathJax 3 builds the equilibrium arrows out of harpoons and "-"s, and MathJax 4 uses private-use chars for the arrows.
pub fn mhchem_arrow(latex: &str) -> Option<&'static str> {
    let mut macro_name = latex.trim();
    if let Some(inner) = macro_name.strip_prefix(r"\mathrel{").and_then(|rest| rest.strip_suffix('}')) {
        macro_name = inner.trim();
    }
    let is_mhchem_name = macro_name.starts_with(r"\mhchem");
    let macro_name = macro_name.strip_prefix(r"\mhchem").or_else(|| macro_name.strip_prefix('\\'))?;
    let arrow = match macro_name {
        "longrightleftharpoons" => "\u{1F8D1}",   // mhchem "<=>"
        "longRightleftharpoons" => "\u{1F8D2}",   // mhchem "<=>>"
        "longLeftrightharpoons" => "\u{1F8D3}",   // mhchem "<<=>"
        // the rest are only mhchem's when they have its prefix
        "longrightarrow" if is_mhchem_name => "⟶",
        "longleftarrow" if is_mhchem_name => "⟵",
        "longleftrightarrow" if is_mhchem_name => "⟷",
        "longleftrightarrows" if is_mhchem_name => "⇄",
        "rightarrow" if is_mhchem_name => "→",
        "leftarrow" if is_mhchem_name => "←",
        "leftrightarrow" if is_mhchem_name => "↔",
        _ => return None,
    };
    return Some(arrow);
}

/// If `mathml` is an equilibrium arrow that mhchem built out of harpoons and "-"s (a mover), return the Unicode arrow for it.
/// The pieces can be inside of any number of mrows, mpaddeds, mstyles, etc., and have (negative) spaces between them.
/// See github.com/daisy/MathCAT/issues/60 for what mhchem generates.
pub fn built_up_equilibrium_arrow(mathml: Element) -> Option<&'static str> {
    if name(mathml) != "mover" || mathml.attribute("intent").is_some() {
        return None;
    }
    let children = mathml.children();
    if children.len() != 2 {
        return None;
    }
    let mut lower = String::new();
    add_leaf_text(as_element(children[0]), &mut lower);
    if !lower.starts_with('↽') {
        return None;
    }
    let mut upper = String::new();
    add_leaf_text(as_element(children[1]), &mut upper);
    return match (lower.as_str(), upper.as_str()) {
        ("↽-", "-⇀") => Some("\u{1F8D1}"),   // "<=>"
        ("↽",  "-⇀") => Some("\u{1F8D2}"),   // "<=>>"
        ("↽-", "⇀")  => Some("\u{1F8D3}"),   // "<<=>"
        ("↽",  "⇀")  => Some("⇌"),
        _ => None,
    };

    /// Add the text of the leaves without spaces, and with a minus sign as "-".
    /// Stops once there is too much text for an arrow, so big expressions aren't traversed.
    fn add_leaf_text(mathml: Element, text: &mut String) {
        const MAX_LEN: usize = 8;   // bytes; the longest one is "↽-"
        if name(mathml) == "mphantom" || text.len() > MAX_LEN {
            return;     // (mhchem's "<<=>" has a hidden "-" next to the short harpoon)
        }
        if is_leaf(mathml) {
            text.extend(as_text(mathml).chars().filter(|ch| !ch.is_whitespace()).map(|ch| if ch == '−' {'-'} else {ch}));
        } else {
            for child in mathml.children() {
                add_leaf_text(as_element(child), text);
            }
        }
    }
}

/// Returns true if the intent of `mathml` or one of its ancestors has `property` (with its ":", see [`has_intent`]).
fn has_inherited_property(mathml: Element, property: &str) -> bool {
    let mut current = mathml;
    loop {
        if has_intent(current, property) {
            return true;
        }
        // chem might not be temp node without a 'math' parent
        if name(current) == "math" || current.parent().is_none() {
            break;
        }
        current = get_parent(current);
    }
    return false;
}

/// MathJax stores the TeX source in `data-latex`. mhchem's `\ce` is a control word, so the next
/// character must not continue the name (`\centering` is not chemistry).
fn latex_starts_with_mhchem_ce(latex: &str) -> bool {
    let Some(rest) = latex.trim_start().strip_prefix(r"\ce") else {
        return false;
    };
    return rest.chars().next().is_none_or(|ch| !ch.is_ascii_alphabetic());
}

/// `:literal` intent and LiteralSpeak both mean "read what is written", so `\ce` must not force chemistry.
fn literal_suppresses_chemical_equation(mathml: Element) -> bool {
    let pref_manager = crate::prefs::PreferenceManager::get();
    if pref_manager.borrow().pref_to_string("SpeechStyle") == "LiteralSpeak" {
        return true;
    }
    return has_inherited_property(mathml, ":literal");
}

/// A `data-latex` value that starts with `\ce` is the same as `intent=":chemical-equation"`.
/// The attribute is usually on `math`, it could be on a descendant.
/// When this element has no intent yet, the chemical-equation intent is recorded so later
/// speech and braille see the same markup an author would have written.
/// Intent is also set on the `math` root (if it has none) so `scan_and_mark_chemistry` sees it
/// without a separate tree walk -- this is called from the chemistry-marking path.
/// Returns true when `\ce` applies.
fn mhchem_ce_as_chemical_equation(mathml: Element) -> bool {
    let latex_attr = mathml.attribute_value("data-latex");
    let Some(latex) = latex_attr.as_deref() else {
        return false;
    };
    if !latex_starts_with_mhchem_ce(latex) ||
       literal_suppresses_chemical_equation(mathml) {
        return false;
    }
    if mathml.attribute_value(INTENT_ATTR).is_none() {
        mathml.set_attribute_value(INTENT_ATTR, ":chemical-equation");
    }
    // Lift to math so the post-canonicalize scan treats the whole expression as chemistry.
    let mut current = mathml;
    while name(current) != "math" && current.parent().is_some() {
        current = get_parent(current);
    }
    if name(current) == "math" &&
       current.attribute_value(INTENT_ATTR).is_none() {
        current.set_attribute_value(INTENT_ATTR, ":chemical-equation");
    }
    return true;
}

pub fn is_chemistry_off(mathml: Element) -> bool {
    // Also applies mhchem `\ce` → `:chemical-equation` when present on this element.
    if has_intent(mathml, ":chemical-formula") ||
       has_intent(mathml, ":chemical-equation") ||
       mhchem_ce_as_chemical_equation(mathml) {
        return false;
    }
    let pref_manager = crate::prefs::PreferenceManager::get();
    return pref_manager.borrow().pref_to_string("Chemistry") == "Off";
}

pub fn clean_chemistry_mrow(mathml: Element) {
    if is_chemistry_off(mathml) {
        return;
    }
    // debug!("clean_chemistry_mrow:\n{}", mml_to_string(mathml));
    let mut children = mathml.children().iter()
                .map(|child| as_element(*child))
                .collect::<Vec<Element>>();
    if let Some(new_children) = clean_mrow_children_restructure_pass(&children) {
        mathml.replace_children(&new_children);
        children = new_children;
    }
    // If the intent says that this is a formula, a bond is a bond even if what is next to it isn't scored as chemistry
    if !has_inherited_property(mathml, ":chemical-formula") {
        clean_mrow_children_mark_pass(&children);
    }
}

/// Do some aggressive structural changes and if they make this look like a chemistry formula, mark it as one else remove other marks
/// Note: the element is replaced with a new restructured element if it is marked as chemistry
///        Pass 1:
///        a) for any run of mi/mtext that can be re-split into chem elements, split them and mark them if it is at least 3 chars long.
///           Also split "(g)", etc., when in mi/mtext
///        b) if there are any potential chem formula operators (e.g., "=" and ":") and the previous node is marked MAYBE_CHEMISTRY,
///           mark this as MAYBE_CHEMISTRY
fn clean_mrow_children_restructure_pass<'a>(old_children: &[Element<'a>]) -> Option<Vec<Element<'a>>> {
    let mut changed = false;
    let mut new_children = Vec::with_capacity(2*old_children.len());
    let mut i = 0;
    while i < old_children.len() {
        if let Some(paren_mrow_aq) = clean_aq_state(old_children, i) {
            new_children.push(paren_mrow_aq);
            i += 4;                                 // skipping "( a q )"
            changed = true;
            continue;
        } else {
            let child = old_children[i];
            let child_name = name(child);
            if  child_name == "mi" ||
                (child_name == "mtext" && (as_text(child).len() < 4 || parenthesized_state(as_str!(as_text(child))).is_some())) {
                // break mi/mtext that is done as "(g)", etc. Even if it isn't 'g', 'l', etc., it probably shouldn't be an mi/text.
                let text = as_text(child);
                if text.starts_with('(') && text.ends_with(')') {
                    let doc = child.document();
                    let state = create_mathml_element(&doc, "mi");
                    state.set_text(&text[1..text.len()-1]);
                    let open = create_mathml_element(&doc, "mo");
                    open.set_text("(");
                    let close = create_mathml_element(&doc, "mo");
                    close.set_text(")");
                    let mrow = create_mathml_element(&doc, "mrow");
                    mrow.append_children(&[open,state,close]);
                    new_children.push(mrow);
                    i += 1;
                    changed = true;
                    continue;
                }
            } else if i + 2 < old_children.len() {
                // wrap with an mrow if we are not already an 'mrow'
                let parent = get_parent(child); // safe since 'math' is always at root
                if !(name(parent) == "mrow" && i == 0 && old_children.len() == 3) &&
                    let Some(paren_mrow) = make_mrow(old_children[i..i+3].try_into().unwrap()) {
                        // debug!("make_mrow added mrow");
                        new_children.push(paren_mrow);
                        i += 3;
                        changed = true;
                        continue;
                    }
            }
            if child_name == "mo" {
                let likely_chemistry_op = likely_chem_formula_operator(child);
                // debug!("clean_mrow_children_restructure_pass -- in mo: likely {}, {}", likely_chemistry_op, mml_to_string(child));
                if likely_chemistry_op >= 0 {
                    // if possible chemistry to left and right, then override text for operator lookup
                    // note: on the right, we haven't set chem flag for operators yet, so we skip them
                    let preceding = child.preceding_siblings();
                    let following = child.following_siblings();
                    let is_in_formula = has_inherited_property(child, ":chemical-formula");
                    // 'i' is used because "(R)" isn't in 'preceding' after it has been wrapped with an mrow (see above)
                    if (is_in_formula && i > 0) ||
                       ( !preceding.is_empty() && preceding.iter().all(|&child| {
                            let child = as_element(child);
                            name(child)=="mn" || is_marked_or_labeled_arrow(child)}) &&
                         !following.is_empty() && following.iter().all(|&child| {
                            let child = as_element(child);
                            name(child)=="mo" || name(child)=="mn" || is_marked_or_labeled_arrow(child)
                         })) {
                        // "=", etc., should be treated as high priority separators
                        // debug!("clean_mrow_children_restructure: child = {}", mml_to_string(child));
                        // A fence isn't a bond: as one, it is parsed as an infix operator, and "(s)" and "(OH)" aren't bracketed properly.
                        // Without the intent, that is what keeps expressions such as "I(II)" from being scored as chemistry.
                        let is_fence = matches!(as_str!(as_text(child)), "(" | ")" | "[" | "]");
                        if !(is_fence && is_chemistry_intent(child)) && !is_minus_sign(child) {
                            child.set_attribute_value(CHEMICAL_BOND, "true");
                        }
                        child.set_attribute_value(CHEM_FORMULA_OPERATOR, &likely_chemistry_op.to_string());
                        child.set_attribute_value(MAYBE_CHEMISTRY, &likely_chemistry_op.to_string());
                    }
                } else if !(as_text(child) == "+" && child.preceding_siblings().is_empty() && has_inherited_property(child, ":chemical-formula")) {
                    // need to mark MAYBE_CHEMISTRY for CHEMICAL_BOND tests (but a "+" at the start of a formula is a charge)
                    likely_chem_equation_operator(child);
                }
            }
            i += 1;
            new_children.push(child);
        }
    }

    return if changed {Some(new_children)} else {None};
    

    /// Returns true if `child` is a dash that is subtraction or a charge and not a bond: it is in a script ("n-1", "2-") or
    /// a number follows it ("2H₂O - 57 kJ").
    fn is_minus_sign(child: Element) -> bool {
        return is_dash(as_str!(as_text(child))) &&
               (is_in_script(child) || child.following_siblings().first().is_some_and(|&next| name(as_element(next)) == "mn"));
    }

    /// Returns true if `mathml` is in a script. What is over or under an arrow doesn't count because it can be a formula.
    fn is_in_script(mathml: Element) -> bool {
        let mut current = mathml;
        while name(current) != "math" && current.parent().is_some() {
            let parent = get_parent(current);
            if matches!(as_str!(name(parent)), "msub" | "msup" | "msubsup" | "mmultiscripts" | "munder" | "mover" | "munderover") &&
               !current.preceding_siblings().is_empty() && !is_labeled_equation_arrow(parent) {
                return true;
            }
            current = parent;
        }
        return false;
    }

    /// Returns true if `child` is marked as possible chemistry or is a reaction arrow with something over or under it (those aren't marked yet)
    fn is_marked_or_labeled_arrow(child: Element) -> bool {
        return child.attribute(MAYBE_CHEMISTRY).is_some() || is_labeled_equation_arrow(child);
    }

    /// if it looks like we have ChemFormula ( a q ), merge the 'a' and 'q' together into an 'mi'
    /// if not already true, structure '( aq )' into a single mrow (might be other elements on either side)
    /// returns the last char matched
    fn clean_aq_state<'a>(children: &[Element<'a>], i: usize) -> Option<Element<'a>> {
        if i+3 >= children.len() || (i > 0 && children[i-1].attribute(MAYBE_CHEMISTRY).is_none()) {
            return None;       // can't be '( a q )' -- not enough elements left or not Chem Formula on left
        }
        
        // this is a little sloppy in that we allow matching text in any leaf element, but we can use the same function
        // "(ac)" is the Spanish/Portuguese abbreviation for "aqueous"
        if is_text(children[i], "(") &&
           is_text(children[i+1], "a") && (is_text(children[i+2], "q") || is_text(children[i+2], "c")) &&
           is_text(children[i+3], ")") {
            let mi = create_mathml_element(&children[i].document(), "mi");
            mi.set_text(if is_text(children[i+2], "q") {"aq"} else {"ac"});
            return make_mrow([children[i], mi, children[i+3]]);
        }
        return None;
    }

    fn is_text(node: Element, target: &str) -> bool {
        return is_leaf(node) && as_text(node) == target;
    }

    /// Converts  "( child )" to mrow with those elements as children.
    /// This is to make ascertaining whether this is a chemical state easier, but it is correct even if not a chemical state.
    fn make_mrow(children: [Element; 3]) -> Option<Element> {
        // this is a little sloppy in that we allow matching text in any leaf element, but we can use the same function
        if is_text(children[0], "(") &&
           is_text(children[2], ")") {
			let mrow = create_mathml_element(&children[0].document(), "mrow");
			mrow.set_attribute_value(CHANGED_ATTR, ADDED_ATTR_VALUE);
			mrow.append_children(children);
            return Some(mrow);
        }
        return None;
    }
}

/// Pass 2: (assuming something was marked in pass 1)
/// a) find the first marked child and then the last consecutive marked child and trim any mo's from the ends
/// b) evaluate the likelihood that the sequence is chemistry
fn clean_mrow_children_mark_pass(children: &[Element]) {
    let mut start = None;
    for i in 0..children.len() {
        let child = children[i];
        if child.attribute(MAYBE_CHEMISTRY).is_some()  {
            if start.is_none() {
                if name(child) == "mo" {
                    // debug!(" start.is_none(): removing MAYBE_CHEMISTRY on {}", as_text(child));
                    child.remove_attribute(MAYBE_CHEMISTRY);
                    child.remove_attribute(CHEM_FORMULA_OPERATOR);
                    child.remove_attribute(CHEM_EQUATION_OPERATOR);
                    child.remove_attribute(CHEMICAL_BOND);
                    child.remove_attribute(CHEM_STATE);
                    
                } else {
                    start = Some(i);
                }
            }
        } else if let Some(seq_start) = start &&
                  remove_operators_at_end_of_sequence(children, seq_start, i) {
            start = None;
        }
    }

    if let Some(seq_start) = start {
        remove_operators_at_end_of_sequence(children, seq_start, children.len());
    }
    return;


    fn remove_operators_at_end_of_sequence(children: &[Element], start: usize, end: usize) -> bool {
        // debug!("  looking for ops at end of {}..{}, last is:{}", start, end, mml_to_string(children[end-1]));
        for stop in (start..end).rev() {
            let end_child = children[stop];
            if name(end_child) == "mo" {
                end_child.remove_attribute(MAYBE_CHEMISTRY);
            } else {
                return true;
            }
        }
        return false
}
}


/// Very little software gets the token elements for chemistry right.
/// Sometimes multiple elements are in a single token (e.g. "NaCl") and sometimes
/// a single element is spread across multiple tokens (e.g. "N", "a").
/// 
/// Here we attempt one or the other repair, but not both on the assumption there is 
/// consistency in the error.
/// 
/// Returns a Vec of the chemical elements or None. If a merge happened, the tree is altered.
pub fn convert_leaves_to_chem_elements(mathml: Element) -> Option<Vec<Element>> {
    // gather up all the consecutive mi/mtext
    if !(name(mathml) == "mi" || name(mathml) == "mtext") {
        return None;       // do nothing
    }

    // we play games with the string to avoid allocation...
    let token_string = as_text(mathml);
    if !token_string.is_ascii() {
        return None;    // chemical elements are ASCII
    }
    let doc = mathml.document();
    if token_string.len() > 1 {   // safe because all chars are ASCII
        return split_string_chem_element(&doc, mathml);
    }   
    let parent = get_parent(mathml);
    let parent_name = name(parent);
    if !(parent_name == "mrow" || parent_name == "math") {  // not canonicalized yet
        return None;    // only try to merge if in an mrow
    }
    let answer = merge_tokens_chem_element(&doc, mathml, &mathml.following_siblings());
    return answer;


    fn merge_tokens_chem_element<'a>(doc: &Document<'a>, leaf: Element<'a>, following_siblings: &[ChildOfElement<'a>]) -> Option<Vec<Element<'a>>> {
        if following_siblings.is_empty() {
            return None;
        }
        let second_element = as_element(following_siblings[0]);
        // Adjacent letter, or the base of a following script (C + u^{2+} → Cu^{2+}).
        let (merge_target, script_base) = if name(second_element) == "mi" || name(second_element) == "mtext" {
            (second_element, false)
        } else {
            let base = single_letter_script_base(second_element)?;
            (base, true)
        };
        if !can_merge_mi_elements(leaf, merge_target) {
            return None;
        }
        let merge_target_text = as_text(merge_target);
        if merge_target_text.len() != 1 || !merge_target_text.as_bytes()[0].is_ascii_lowercase() {
            return None;        // the second letter of an element is lowercase: never merge "P" and "V"
        }
        let token_string = as_text(leaf);
        let chem_token_string = vec![token_string.as_bytes()[0], merge_target_text.as_bytes()[0]];
        if let Some(chem_element) = get_chem_element(doc, &chem_token_string, 2) {
            let merged_text = as_text(chem_element).to_string();
            let maybe = chem_element.attribute_value(MAYBE_CHEMISTRY).as_deref().unwrap().to_string();
            if script_base {
                // Keep the script; fold the leading letter into its base.
                set_mathml_name(merge_target, "mi");
                merge_target.set_text(&merged_text);
                merge_target.remove_attribute("mathvariant");
                merge_target.set_attribute_value(MAYBE_CHEMISTRY, &maybe);
                merge_target.set_attribute_value(MERGED_TOKEN, "true");
                merge_target.set_attribute_value(MERGED_INTO_SCRIPT, "true");
                leaf.remove_from_parent();
                return Some(vec![]);
            }
            chem_element.set_text(&merged_text);
            chem_element.set_attribute_value(MAYBE_CHEMISTRY, &maybe);
            chem_element.set_attribute_value(MERGED_TOKEN, "true");
            second_element.remove_from_parent();
            return Some(vec![chem_element]);
        }
        return None;
    }

    /// Base of msup/msub/msubsup/mmultiscripts when it is a single ASCII letter.
    /// The base of mover/munder/munderover isn't used: something over just the second letter isn't over the whole symbol.
    fn single_letter_script_base(element: Element<'_>) -> Option<Element<'_>> {
        let tag = as_str!(name(element));
        if tag != "msup" && tag != "msub" && tag != "msubsup" && tag != "mmultiscripts" {
            return None;
        }
        let children = element.children();
        if children.is_empty() {
            return None;
        }
        let base = as_element(children[0]);
        let base_name = name(base);
        if base_name != "mi" && base_name != "mtext" {
            return None;
        }
        let text = as_text(base);
        if text.len() != 1 || !text.is_ascii() {
            return None;
        }
        return Some(base);
    }

    /// split the string which has been checked to be all ASCII chars
    fn split_string_chem_element<'a>(doc: &Document<'a>, leaf: Element<'a>) -> Option<Vec<Element<'a>>> {
        let raw_text = as_text(leaf);
        let token_string = raw_text.as_bytes();
        let token_len = token_string.len();
        let mut j = 0;
        let mut new_children = Vec::with_capacity(token_string.len());
        while j < token_len {
            // try elements of length 2 and 1, preferring longer elements (e.g., prefer "Na" over "N")
            if let Some(chem_element) = get_chem_element(doc, &token_string[j..], 2) {
                new_children.push(chem_element);
                j += 2;
                continue;
            } else if let Some(chem_element) = get_chem_element(doc, &token_string[j..], 1) {
                new_children.push(chem_element);
                j += 1;
                continue;
            }
            return None;    // didn't find a valid chem element
        }
        if new_children.len() <= 1 {
            return None;
        }
        add_attrs(new_children[new_children.len()-1], &leaf.attributes());
        new_children[new_children.len()-1].set_attribute_value(SPLIT_TOKEN, "true");
        // debug!("split_string_chem_element: {} -> {}", String::from_utf8(token_string.to_vec()).unwrap(), new_children.len());
        return Some(new_children);
    }

    /// Returns element or None
    fn get_chem_element<'a>(doc: &Document<'a>, bytes_str: &[u8], n: usize) -> Option<Element<'a>> {
        use std::str;
        let len = bytes_str.len();
        if n > len {
            return None;    // can't be an chemical letter
        }
        match str::from_utf8(&bytes_str[..n]) {
            Ok(chem_element) => {
                if is_known_chemical_symbol(chem_element) {
                    return Some(new_chemical_element(doc, chem_element));
                }
                return None;
            }
            Err(_) => return None,
        }
    }

    fn new_chemical_element<'a>(doc: &Document<'a>, chem_element_str: &str) -> Element<'a> {
        let result = create_mathml_element(doc, "mi");
        result.set_text(chem_element_str);
        result.set_attribute_value(MAYBE_CHEMISTRY, if chem_element_str.len() == 1 {"1"} else {"3"});
        if chem_element_str.len() == 1 {
            result.set_attribute_value("mathvariant", "normal");
        }
        return result;
    }
}

/// Looks at the children of the element and uses heuristics to decide whether this is a chemical equation/formula
/// If it is, it is marked with either data-chem-equation or data-chem-formula
/// This function assumes proper structure
/// 
/// Returns true if not chemistry -- added attrs, mrows, and leaves are removed in preparation for a second parse
pub fn scan_and_mark_chemistry(mathml: Element) -> bool {
    IS_CHEM_TABLE_CELL_CHANGED.with(|is_changed| is_changed.set(false));
    let result = scan_and_mark_chemistry_without_cleanup(mathml);
    remove_chem_table_scanned_marks(mathml);
    // a table cell that isn't chemistry had the chemistry parse undone, so it needs a second parse (issue #527)
    let is_table_cell_changed = IS_CHEM_TABLE_CELL_CHANGED.with(|is_changed| is_changed.replace(false));
    return result && !is_table_cell_changed;
}

fn scan_and_mark_chemistry_without_cleanup(mathml: Element) -> bool {
    // `\ce` was turned into `:chemical-equation` during cleaning via `is_chemistry_off` /
    // `mhchem_ce_as_chemical_equation` (including lifting intent onto `math`).
    let child = as_element(mathml.children()[0]);
    if is_chemistry_off(mathml) {
        mark_formulas_in_expression(child, false);   // as for `math`, the intent overrides the preference
        return true;
    }

    // debug!("scan_and_mark_chemistry:\n{}", mml_to_string(child));
    assert_eq!(name(mathml), "math");
    // The intent can be on the one child of `math`, which is all of the expression (the LaTeX parser's `\ce` puts it there)
    let is_formula = has_intent(mathml, ":chemical-formula") || has_intent(child, ":chemical-formula");
    let is_equation = has_intent(mathml, ":chemical-equation") || has_intent(child, ":chemical-equation");
    let is_chemistry = is_formula || is_equation;

    if is_chemistry || is_chemistry_sanity_check(mathml) {
        assert_eq!(mathml.children().len(), 1);
        let likelihood = likely_chem_formula(child);
        if likelihood >= CHEMISTRY_THRESHOLD || is_formula {
            child.set_attribute_value(MAYBE_CHEMISTRY, std::cmp::max(CHEMISTRY_THRESHOLD, likelihood).to_string().as_str());
            set_marked_chemistry_attr(child, CHEM_FORMULA);
        }

        if child.attribute(CHEM_FORMULA).is_none() {
            // can't be both an equation and a formula...
            let likelihood = likely_chem_equation(child);
            if is_chemistry || likelihood >= CHEMISTRY_THRESHOLD || is_equation {
                child.set_attribute_value(MAYBE_CHEMISTRY, std::cmp::max(CHEMISTRY_THRESHOLD, likelihood).to_string().as_str());
                set_marked_chemistry_attr(child, CHEM_EQUATION);
            }
        }
        if is_formula || child.attribute(CHEM_FORMULA).is_some() {
            mark_remaining_elements(child, is_formula);
        } else if is_equation {
            mark_remaining_equation_parts(child);
            remove_maybe_chemistry(child);
        }
        if is_formula || is_equation {
            mark_dative_bonds(child, is_formula);
        }
        if child.attribute(CHEM_FORMULA).is_some() || child.attribute(CHEM_EQUATION).is_some() {
            mark_electron_configurations(child);
            mark_specifications(child);
        }
    }
    let is_other = child.attribute(CHEM_FORMULA).is_none() && child.attribute(CHEM_EQUATION).is_none();
    let is_scored = is_other && has_maybe_chemistry(child);
    if is_scored {
        likely_chem_formula(child);     // scores all of the parts (they weren't if the sanity check failed)
    }
    mark_formulas_in_expression(child, is_scored);
    // debug!("...after marking:\n{}", mml_to_string(child));

    if !is_formula && is_other {
        if !has_maybe_chemistry(mathml) {
            return true;    // quick check avoids needing a second parse due to removing added elements
        }
        return !is_changed_after_unmarking_chemistry(mathml);
    } else {
        return true;
    }
}

/// Marks the parts of an expression that are chemistry no matter what is around them if they aren't already marked:
/// * the intent says that the part is a formula
/// * if `is_scored` is true, an element with its atomic number (e.g., the elements in "²⁰₉F → ²⁰₁₀Ne + ⁰₋₁e + ν̄":
///   the antineutrino keeps the whole reaction from being recognized)
/// * if `is_scored` is true, a part that scores as a formula and is separated from the rest of the expression
fn mark_formulas_in_expression(mathml: Element, is_scored: bool) {
    if has_intent(mathml, ":chemical-formula") || (is_scored && has_atomic_number(mathml)) {
        if mathml.attribute(CHEM_FORMULA).is_none() && mathml.attribute(CHEM_ELEMENT).is_none() {
            mark_as_formula(mathml);
        }
    } else if !is_leaf(mathml) {
        let children = mathml_element_children(mathml);
        for (i, &child) in children.iter().enumerate() {
            if is_scored && is_separated(mathml, &children, i) && get_marked_value(child).is_some_and(|score| score >= CHEMISTRY_THRESHOLD) && !is_ambiguous(child) {
                mark_as_formula(child);
            } else {
                mark_formulas_in_expression(child, is_scored);
            }
        }
    }
    return;

    /// Returns true if child `i` is next to a ",", ";", or ":", is in parentheses or brackets ("m(NaCl)"), or is a subscript ("E" with "NaCl")
    fn is_separated(parent: Element, children: &[Element], i: usize) -> bool {
        return match as_str!(name(parent)) {
            "mrow" => (i > 0 && is_boundary(children[i-1], &[",", ";", ":", "(", "["])) ||
                      children.get(i+1).is_some_and(|&next| is_boundary(next, &[",", ";", ":"])),
            "msub" | "msubsup" => i == 1 && !is_leaf(children[1]) && likely_chem_formula(children[1]) > 0,    // scripts aren't scored with the rest
            _ => false,
        };
    }

    /// Returns true if `mathml` probably isn't a formula even though it is scored as one:
    /// * it starts with a number or a sign: "2 PF" and "1 TiB" are units, and the "−" in "(−HCl)" isn't a bond
    /// * there is no two-letter element or script in it: "BCH" and "OFF" are more likely points and words
    fn is_ambiguous(mathml: Element) -> bool {
        let parts = mathml_element_children(mathml);
        let starts_with_number_or_sign = parts.first().is_some_and(|&first| matches!(as_str!(name(first)), "mn" | "mo"));
        return starts_with_number_or_sign || parts.into_iter().all(|part|
                    is_leaf(part) && (as_text(part).len() == 1 || !is_known_chemical_symbol(as_str!(as_text(part)))));
    }

    fn is_boundary(mathml: Element, chars: &[&str]) -> bool {
        return name(mathml) == "mo" && chars.contains(&as_str!(as_text(mathml)));
    }

    fn mark_as_formula(mathml: Element) {
        let likelihood = likely_chem_formula(mathml);
        mathml.set_attribute_value(MAYBE_CHEMISTRY, &likelihood.max(CHEMISTRY_THRESHOLD).to_string());
        set_marked_chemistry_attr(mathml, CHEM_FORMULA);
        mark_remaining_elements(mathml, true);
        mark_dative_bonds(mathml, true);
        mark_electron_configurations(mathml);
        mark_specifications(mathml);
    }
}

// returns the marked attr value or None
fn get_marked_value(mathml: Element) -> Option<i32> {
    return mathml.attribute_value(MAYBE_CHEMISTRY).as_deref().map(|value| value.parse().unwrap());
}

/// Marks the elements in a chemical formula that `set_marked_chemistry_attr` doesn't get to because they are inside of something that
/// isn't scored as chemistry (e.g., "Cl" with dots over it).
/// Letters in scripts are not elements (e.g., the "P" in "C_P" is pressure). See `mark_arrow_annotation` for the exception.
///
/// If `is_declared` is true, the intent says that this is a formula, so everything with scripts that has an element in its base
/// is (part of) a formula even if its contents aren't scored as chemistry (e.g., "(Mg,Al)₈").
fn mark_remaining_elements(mathml: Element, is_declared: bool) {
    mathml.remove_attribute(MAYBE_CHEMISTRY);
    if is_leaf(mathml) {
        if matches!(as_str!(name(mathml)), "mi" | "mtext") {
            mathml.remove_attribute(MERGED_INTO_SCRIPT);    // it is chemistry, so the merge won't be undone
            if mathml.attribute(CHEM_ELEMENT).is_none() && is_known_chemical_symbol(as_str!(as_text(mathml))) {
                mathml.set_attribute_value(CHEM_ELEMENT, "1");
            }
        } else if name(mathml) == "mo" {
            normalize_bond_char(mathml);
        }
        return;
    }

    let children = mathml_element_children(mathml);
    if !matches!(as_str!(name(mathml)), "msub" | "msup" | "msubsup" | "mmultiscripts" | "munder" | "mover" | "munderover") {
        for child in children {
            mark_remaining_elements(child, is_declared);
        }
    } else if let [base, scripts @ ..] = &children[..] {
        mark_remaining_elements(*base, is_declared);
        // "*" isn't part of the formula: it marks the atom. Speech for a formula would read it as "times".
        if is_declared && matches!(as_str!(name(mathml)), "msub" | "msup" | "msubsup" | "mmultiscripts") &&
           mathml.attribute(CHEM_FORMULA).is_none() && mathml.attribute(CHEM_EQUATION).is_none() && has_chem_element(*base) &&
           !scripts.iter().any(|&script| name(script) == "mo" && matches!(as_str!(as_text(script)), "*" | "∗")) {
            mathml.set_attribute_value(CHEM_FORMULA, "1");
        }
        for &script in scripts {
            if is_equation_arrow(*base) {
                mark_arrow_annotation(script);
            } else {
                remove_element_and_operator_marks(script);
            }
            remove_maybe_chemistry(script);
        }
    }
}

/// Returns true if there is an element in `mathml` or a capital letter that stands for one (e.g., "M" for a metal).
/// CHEM_ELEMENT can't be used for this because it is also on words such as "graphite".
fn has_chem_element(mathml: Element) -> bool {
    if is_leaf(mathml) {
        let text = as_text(mathml);
        return matches!(as_str!(name(mathml)), "mi" | "mtext") &&
               (is_known_chemical_symbol(as_str!(text)) || is_single_char_matching(as_str!(text), |ch| ch.is_ascii_uppercase()));
    }
    return mathml_element_children(mathml).into_iter().any(has_chem_element);
}

/// Marks the arrows that are dative bonds ("[H₃N→H]⁺", "H₃N→BF₃") and not reaction arrows, so that they aren't treated as an operator
/// in an equation. An arrow is a dative bond if both of these are true:
/// * it is in a formula: `is_formula` is true or the arrow is inside of brackets
/// * what is next to it isn't a side of a reaction: there is no "+" next to it in the row, and no number after it (a coefficient)
fn mark_dative_bonds(mathml: Element, is_formula: bool) {
    if is_leaf(mathml) {
        return;
    }
    let is_formula = is_formula || IsBracketed::is_bracketed(mathml, "[", "]", false, true) || IsBracketed::is_bracketed(mathml, "(", ")", false, true);
    let children = mathml_element_children(mathml);
    if is_formula && name(mathml) == "mrow" && !is_reaction(&children) {
        for &child in children.iter().skip(1).take(children.len().saturating_sub(2)) {      // there is something on both sides of it
            if is_dative_arrow(child) {
                child.remove_attribute(CHEM_EQUATION_OPERATOR);
                child.set_attribute_value(CHEM_FORMULA_OPERATOR, "1");
                child.set_attribute_value(CHEMICAL_BOND, "true");
            }
        }
    }
    for child in children {
        mark_dative_bonds(child, is_formula);
    }
    return;

    fn is_dative_arrow(mathml: Element) -> bool {
        return name(mathml) == "mo" && is_single_char_matching(as_str!(as_text(mathml)), |ch| matches!(ch, '→' | '⟶' | '←' | '⟵'));
    }

    /// Returns true if there is a "+" next to an arrow in this row (they can be in an mrow of their own) or a number after an arrow
    fn is_reaction(row: &[Element]) -> bool {
        return row.iter().any(|&child| is_plus(child) || (name(child) == "mrow" && mathml_element_children(child).into_iter().any(is_plus))) ||
               row.windows(2).any(|pair| is_dative_arrow(pair[0]) && starts_with_number(pair[1]));
    }

    fn is_plus(mathml: Element) -> bool {
        return name(mathml) == "mo" && as_text(mathml) == "+";
    }

    fn starts_with_number(mathml: Element) -> bool {
        if name(mathml) == "mrow" {
            return mathml_element_children(mathml).first().is_some_and(|&first| starts_with_number(first));
        }
        return name(mathml) == "mn";
    }
}

/// Marks orbitals (e.g., the "p" part of "2p²"), what separates them, and the spin of their electrons.
/// This works no matter how the scripts are nested, whether or not the number is in the base ("1s" in an msup), and how the spin is drawn.
fn mark_electron_configurations(mathml: Element) {
    let mut parts = Vec::new();
    collect_parts(mathml, &mut parts);
    // "2s" without the number of electrons is only part of a configuration if there is another sublevel (it could be two seconds)
    let is_configuration = (0..parts.len()).filter(|&i| orbital_type(parts[i]).is_some() || is_level_and_sublevel(&parts, i)).count() > 1;
    let mut last_orbital: Option<usize> = None;         // index of the last orbital, or the last spin after it
    for i in 0..parts.len() {
        let part = parts[i];
        if let Some(orbital) = orbital_type(part) {
            part.set_attribute_value(CHEM_ORBITAL, orbital);
            if let Some(last_orbital) = last_orbital {
                mark_separator(&parts, last_orbital, i);
            }
            last_orbital = Some(i);
        } else if let Some(spin) = spin_type(part, last_orbital.is_some_and(|last| last + 1 == i)) {
            part.set_attribute_value(CHEM_SPIN, spin);
            remove_element_and_operator_marks(part);
            if last_orbital.is_some_and(|last| last + 1 == i) {
                last_orbital = Some(i);
            }
        } else if is_configuration && is_level_and_sublevel(&parts, i) {
            part.set_attribute_value(CHEM_ORBITAL, "sublevel");
            if let Some(last_orbital) = last_orbital {
                mark_separator(&parts, last_orbital, i);
            }
            last_orbital = Some(i);
        } else if name(part) == "mo" && as_text(part) == "]" {
            last_orbital = Some(i);         // "[Ar] 3d¹⁰": the noble gas stands for its orbitals
        }
    }
    return;

    /// Flattens the mrows. Invisible operators are left out. What isn't in an mrow (e.g., in a script or fraction) is separate from the rest.
    fn collect_parts<'a>(mathml: Element<'a>, parts: &mut Vec<Element<'a>>) {
        if name(mathml) == "mrow" {
            for child in mathml_element_children(mathml) {
                collect_parts(child, parts);
            }
        } else if !(name(mathml) == "mo" && matches!(as_str!(as_text(mathml)), "\u{2062}" | "\u{2063}")) {
            parts.push(mathml);
            if !is_leaf(mathml) && orbital_type(mathml).is_none() {
                for child in mathml_element_children(mathml) {
                    mark_electron_configurations(child);
                }
            }
        }
    }

    fn is_sublevel(text: &str) -> bool {
        return is_single_char_matching(text, |ch| matches!(ch, 's' | 'p' | 'd' | 'f' | '𝑠' | '𝑝' | '𝑑' | '𝑓'));
    }

    /// Returns true if parts `i-1` and `i` are a level and a sublevel without scripts ("2s")
    fn is_level_and_sublevel(parts: &[Element], i: usize) -> bool {
        return i > 0 && name(parts[i-1]) == "mn" && matches!(as_str!(name(parts[i])), "mi" | "mtext") && is_sublevel(as_str!(as_text(parts[i])));
    }

    /// Returns the type of orbital if `mathml` is one with scripts
    fn orbital_type(mathml: Element) -> Option<&'static str> {
        let mut base = mathml;
        let mut has_charge = false;
        while matches!(as_str!(name(base)), "msub" | "msup" | "msubsup" | "mmultiscripts") {
            let children = mathml_element_children(base);
            if children.iter().any(|&child| name(child) == "mprescripts") {
                return None;
            }
            has_charge |= children[1..].iter().any(|&script| name(script) == "mo");      // "p" with "+" is a proton
            base = children[0];
        }
        if base == mathml {
            return None;
        }
        if name(base) == "mi" && is_single_char_matching(as_str!(as_text(base)), |ch| matches!(ch, 'σ' | 'π' | 'δ' | 'φ')) {
            return Some("molecular");
        }
        if has_charge {
            return None;
        }
        // the base is the sublevel or the level and the sublevel ("1s" or "ns"), in one leaf or in several
        let leaves = if name(base) == "mrow" {mathml_element_children(base)} else {vec![base]};
        let leaves = leaves.into_iter().filter(|&leaf| !(name(leaf) == "mo" && matches!(as_str!(as_text(leaf)), "\u{2062}" | "\u{2063}"))).collect::<Vec<Element>>();
        if leaves.len() > 2 || leaves.iter().any(|&leaf| !matches!(as_str!(name(leaf)), "mn" | "mi" | "mtext")) {
            return None;
        }
        let sublevel_leaf = *leaves.last()?;
        let text = leaves.iter().map(|&leaf| as_text(leaf).to_string()).collect::<String>();
        let text = text.trim();
        let (i_sublevel, _) = text.char_indices().last()?;
        let (level, sublevel) = text.split_at(i_sublevel);
        if !is_sublevel(sublevel) || !(level == "n" || level.chars().all(|ch| ch.is_ascii_digit())) {
            return None;
        }
        sublevel_leaf.set_attribute_value(CHEM_ORBITAL, "sublevel");
        return Some("atomic");
    }

    /// Marks a "," or ";" or the first thing after a space if that is what separates two orbitals.
    fn mark_separator(parts: &[Element], i_previous: usize, i_orbital: usize) {
        const MIN_SPACE: f64 = 0.1;     // TeX's thin space (the smallest one that people use to separate things) is 0.167em
        let Some(&after) = parts.get(i_previous + 1) else {
            return;
        };
        let is_punctuation = name(after) == "mo" && matches!(as_str!(as_text(after)), "," | ";");
        let i_level = if is_punctuation {i_previous + 2} else {i_previous + 1};
        if i_orbital > i_level + 1 {
            return;     // there is more than the level ("2" or "n") between them
        }
        if is_punctuation ||
           space_width(after, "data-previous-space-width") >= MIN_SPACE ||
           space_width(parts[i_previous], "data-following-space-width") >= MIN_SPACE {
            after.set_attribute_value(CHEM_ORBITAL_SEPARATOR, "true");
        }
    }

    fn space_width(mathml: Element, attr_name: &str) -> f64 {
        return mathml.attribute_value(attr_name).as_deref().and_then(|width| width.parse().ok()).unwrap_or(0.0);
    }

    /// Returns the value for CHEM_SPIN if `mathml` is a box, a circle, or a line with nothing but arrows in it.
    /// If it is empty, it could be something else (e.g., a blank to fill in), so it has to come after an orbital or another box.
    fn spin_type(mathml: Element, is_after_orbital: bool) -> Option<&'static str> {
        let contents = match as_str!(name(mathml)) {
            "menclose" => {
                let notation = mathml.attribute_value("notation");
                let notation = notation.as_deref().unwrap_or_default();
                if !["box", "circle", "bottom"].iter().any(|&shape| notation.contains(shape)) {
                    return None;
                }
                text_of(mathml)
            },
            "munder" => {
                let children = mathml_element_children(mathml);
                if name(children[1]) != "mo" || !matches!(as_str!(as_text(children[1])), "_" | "¯" | "\u{332}" | "―" | "─") {
                    return None;
                }
                text_of(children[0])
            },
            "mo" | "mi" | "mtext" if matches!(as_str!(as_text(mathml)), "□" | "☐" | "○" | "◯") => String::new(),
            _ => return None,
        };
        let up = contents.chars().filter(|&ch| matches!(ch, '↑' | '↿' | '↾')).count();
        let down = contents.chars().filter(|&ch| matches!(ch, '↓' | '⇃' | '⇂')).count();
        let paired = contents.chars().filter(|&ch| matches!(ch, '⇅' | '⇵' | '⥮' | '⥯')).count();
        if up + down + paired != contents.chars().count() {
            return None;
        }
        return match (up, down, paired) {
            (0, 0, 0) => if is_after_orbital {Some("empty")} else {None},
            (1, 0, 0) => Some("up"),
            (0, 1, 0) => Some("down"),
            (1, 1, 0) | (0, 0, 1) => Some("paired"),
            _ => Some("parallel"),
        };
    }
}

/// The text of all the leaves without spaces and invisible operators
fn text_of(mathml: Element) -> String {
    if is_leaf(mathml) {
        return as_text(mathml).chars().filter(|&ch| !ch.is_whitespace() && ch != '\u{2062}' && ch != '\u{2063}').collect();
    }
    return mathml_element_children(mathml).into_iter().map(text_of).collect();
}

/// Returns true if `leaf` is the letter for a sublevel in an electron configuration (e.g., the "s" in "1s²")
pub fn is_electron_sublevel(leaf: Element) -> bool {
    return leaf.attribute(CHEM_ORBITAL).is_some();
}

/// Marks the words in parentheses that say more about the formula or the reaction before them, such as "C (graphite)".
/// They can be on the baseline or in a subscript. States such as "(s)" have their own mark, but they can also have a period ("(s.)")
/// or be written out ("(sólido)").
fn mark_specifications(mathml: Element) {
    if let Some(value) = specification_value(mathml) {
        mathml.set_attribute_value(CHEM_SPECIFICATION, value);
        return;
    }
    if !is_leaf(mathml) {
        for child in mathml_element_children(mathml) {
            mark_specifications(child);
        }
    }
    return;

    fn specification_value(mathml: Element) -> Option<&'static str> {
        let word = if name(mathml) == "mrow" {
            let children = mathml_element_children(mathml);
            if children.len() != 3 || !IsBracketed::is_bracketed(mathml, "(", ")", false, true) ||
               is_known_chemical_symbol(text_of(children[1])?.trim()) {
                return None;
            }
            text_of(children[1])?
        } else if matches!(as_str!(name(mathml)), "mi" | "mtext") {
            as_text(mathml).trim().strip_prefix('(')?.strip_suffix(')')?.to_string()
        } else {
            return None;
        };
        let word = word.trim();
        if is_state_abbreviation(word) || word.chars().count() < 2 ||
           !word.chars().all(|ch| ch.is_alphabetic() || ch.is_whitespace() || matches!(ch, '.' | '-')) ||
           !word.chars().any(|ch| ch.is_lowercase()) {
            return None;
        }

        let parent = get_parent(mathml);
        let is_in_subscript = is_scripted_by(parent, mathml) || (name(parent) == "mrow" && is_scripted_by(get_parent(parent), parent));
        if !is_in_subscript && !matches!(as_str!(name(parent)), "mrow" | "math") {
            return None;        // "(en)" with a subscript is a ligand
        }
        let state = state_abbreviation(&word.to_lowercase());
        if state.is_some() {
            return state;
        }
        // "[Pt(en)Cl₂]" also has a word in parentheses. The names of ligands are abbreviations, and there isn't a space before them.
        const MIN_WORD_LENGTH: usize = 5;
        let has_space = [Some(mathml), mathml_element_children(mathml).first().copied()].into_iter().flatten()
            .any(|element| element.attribute("data-previous-space-width").is_some());
        return if is_in_subscript || has_space ||
                  (word.chars().count() >= MIN_WORD_LENGTH && !is_followed_by_formula(mathml)) {Some("true")} else {None};
    }

    /// Returns the text if `mathml` is an mi or mtext. A period after it ("s.") might be in an mo.
    fn text_of(mathml: Element) -> Option<String> {
        if matches!(as_str!(name(mathml)), "mi" | "mtext") {
            return Some(as_text(mathml).to_string());
        }
        if name(mathml) == "mrow" && let [word, period] = mathml_element_children(mathml)[..] &&
           name(period) == "mo" && as_text(period) == "." {
            return text_of(word).map(|text| text + ".");
        }
        return None;
    }

    /// Returns true if `script` is the subscript of `mathml`
    fn is_scripted_by(mathml: Element, script: Element) -> bool {
        return matches!(as_str!(name(mathml)), "msub" | "msubsup") && script.preceding_siblings().len() == 1;
    }

    fn is_followed_by_formula(mathml: Element) -> bool {
        let next = mathml.following_siblings().into_iter().map(as_element)
            .find(|&next| !(name(next) == "mo" && matches!(as_str!(as_text(next)), "\u{2062}" | "\u{2063}")));
        if let Some(next) = next {
            return has_chem_element(next);
        }
        let parent = get_parent(mathml);
        return name(parent) == "mrow" && is_followed_by_formula(parent);     // "Pt(terpy)" can be in an mrow of its own
    }

    /// Returns the abbreviation of a state that has a period or that is written out (in the languages that use the CMU braille code)
    fn state_abbreviation(word: &str) -> Option<&'static str> {
        return match word {
            "s." | "sólido" | "sólida" => Some("s"),
            "l." | "líquido" | "líquida" => Some("l"),
            "g." | "gas" | "gás" | "gaseoso" | "gaseosa" | "gasoso" | "gasosa" => Some("g"),
            "ac." | "acuoso" | "acuosa" | "aquoso" | "aquosa" => Some("ac"),
            "aq." => Some("aq"),
            _ => None,
        };
    }
}

/// Marks the operators in a chemical equation that `set_marked_chemistry_attr` doesn't get to because something before them isn't
/// scored as chemistry (e.g., "X" with "Z" and "A" as its atomic and mass numbers) or because there is nothing but a labeled arrow.
/// Also marks a formula that isn't scored as chemistry (e.g., "Cl" with a star or "(Mg,Al)₈") if it has an element with two letters.
/// One letter isn't enough: an equation can also have quantities in it, such as "K" with "eq" as a subscript or "ΔH".
fn mark_remaining_equation_parts(mathml: Element) {
    match as_str!(name(mathml)) {
        "mrow" => {
            for child in mathml_element_children(mathml) {
                mark_remaining_equation_parts(child);
            }
        },
        "mo" | "munder" | "mover" | "munderover" => {
            let operator = if is_leaf(mathml) {mathml} else {as_element(mathml.children()[0])};
            if operator.attribute(CHEM_FORMULA_OPERATOR).is_none() && operator.attribute(CHEM_EQUATION_OPERATOR).is_none() &&
               (is_equation_arrow(operator) || (is_leaf(mathml) && as_text(mathml) == "+")) {
                let likelihood = likely_chem_equation_operator(mathml);
                mathml.set_attribute_value(MAYBE_CHEMISTRY, &likelihood.to_string());
                set_marked_chemistry_attr(mathml, CHEM_EQUATION);
            } else if !is_leaf(mathml) && !is_equation_arrow(operator) && has_two_letter_element(operator) {
                mark_remaining_elements(mathml, true);
            }
        },
        "msub" | "msup" | "msubsup" | "mmultiscripts"
            if mathml.attribute(CHEM_FORMULA).is_none() && mathml.attribute(CHEM_EQUATION).is_none() &&
               has_two_letter_element(as_element(mathml.children()[0])) => mark_remaining_elements(mathml, true),
        _ => (),
    }
    return;

    fn has_two_letter_element(mathml: Element) -> bool {
        if is_leaf(mathml) {
            let text = as_text(mathml);
            return matches!(as_str!(name(mathml)), "mi" | "mtext") && text.len() == 2 && is_known_chemical_symbol(as_str!(text));
        }
        return mathml_element_children(mathml).into_iter().any(has_two_letter_element);
    }
}

/// Marks what is over or under a reaction arrow if it is a formula or has formulas in it (e.g., "H₂O" or "Pt, heat").
/// A single letter is not marked: "P" is probably pressure and "C" is probably part of "°C".
fn mark_arrow_annotation(annotation: Element) {
    if annotation.attribute(MAYBE_CHEMISTRY).is_some() &&
       (!is_leaf(annotation) || (as_text(annotation).len() > 1 && is_known_chemical_symbol(as_str!(as_text(annotation))))) {
        set_marked_chemistry_attr(annotation, CHEM_FORMULA);
    } else if name(annotation) == "mrow" {
        for child in mathml_element_children(annotation) {
            mark_arrow_annotation(child);
        }
    }
}

/// Returns true if 'mathml' is an `mo` that is a reaction arrow
fn is_equation_arrow(mathml: Element) -> bool {
    return name(mathml) == "mo" && is_single_char_matching(as_str!(as_text(mathml)), is_chem_equation_arrow);
}

/// Returns true if 'mathml' is a reaction arrow with something over and/or under it
fn is_labeled_equation_arrow(mathml: Element) -> bool {
    return matches!(as_str!(name(mathml)), "munder" | "mover" | "munderover") && is_equation_arrow(as_element(mathml.children()[0]));
}

/// Removes MAYBE_CHEMISTRY from this element and everything in it
fn remove_maybe_chemistry(mathml: Element) {
    mathml.remove_attribute(MAYBE_CHEMISTRY);
    if !is_leaf(mathml) {
        for child in mathml_element_children(mathml) {
            remove_maybe_chemistry(child);
        }
    }
}

/// Removes the marks that don't make sense in a script or in the box of an electron spin from this element and everything in it:
/// a letter in a script isn't an element, a "+" in a script is part of a charge and not between two molecules, and "↑" in a box isn't a gas.
/// "·" keeps its mark because it is a radical.
fn remove_element_and_operator_marks(mathml: Element) {
    mathml.remove_attribute(CHEM_ELEMENT);
    if !is_leaf(mathml) || as_text(mathml) != "·" {
        mathml.remove_attribute(CHEM_EQUATION_OPERATOR);
    }
    if !is_leaf(mathml) {
        for child in mathml_element_children(mathml) {
            remove_element_and_operator_marks(child);
        }
    }
}

/// Sets the attr 'chem'
/// Recurse through all the children that have MAYBE_CHEMISTRY set
fn set_marked_chemistry_attr(mathml: Element, chem: &str) {
    let tag_name = as_str!(name(mathml));
    if let Some(maybe_attr) = mathml.attribute(MAYBE_CHEMISTRY) {
        maybe_attr.remove_from_parent();

        match tag_name {
            "mi" | "mtext" => {
                if maybe_attr.value() != "0" {      // 0: not an element (e.g., the unit in "+ 572 kJ" or a word)
                    mathml.set_attribute_value(CHEM_ELEMENT, as_str!(maybe_attr.value()));
                }
                mathml.remove_attribute(MERGED_INTO_SCRIPT);    // it is chemistry, so the merge won't be undone
            },
            "mo" => {
                if mathml.attribute(CHEM_FORMULA_OPERATOR).is_none() && mathml.attribute(CHEM_EQUATION_OPERATOR).is_none(){
                    // don't mark as both formula and equation
                    mathml.set_attribute_value(if chem == CHEM_FORMULA {CHEM_FORMULA_OPERATOR} else {CHEM_EQUATION_OPERATOR}, as_str!(maybe_attr.value()));
                }
                normalize_bond_char(mathml);
            },
            "mn" => (),
            "mrow" | "msub" | "msup" | "msubsup" | "mmultiscripts" | "mover" if tag_name != "mover" || is_chem_overscript(mathml) => {
                let mut chem_name = chem;
                if tag_name != "mrow" && chem != CHEM_FORMULA{
                    // look at base -- if an mi/mtext then this is really a chemical formula
                    let base = as_element(mathml.children()[0]);
                    let base_name = name(base);
                    if base_name == "mi" || base_name == "mtext" || has_oxidation_state_in_overscript(base) {
                        chem_name = CHEM_FORMULA;
                    }
                }

                if mathml.attribute(CHEM_FORMULA).is_none() {
                    // don't mark as both formula and equation
                    mathml.set_attribute_value(chem_name, as_str!(maybe_attr.value()));
                }
                for (i, child) in mathml.children().into_iter().enumerate() {
                    let child = as_element(child);
                    set_marked_chemistry_attr(child, chem);
                    if i > 0 && tag_name != "mrow" {
                        remove_element_and_operator_marks(child);
                    }
                };
            }
            "mfrac" => {
                let children = mathml.children();
                // debug!("mfrac children: {}", mml_to_string(mathml));
                let numerator_is_chem_equation = IsBracketed::is_bracketed(as_element(children[0]), "[", "]", false, true);
                let denominator_is_chem_equation = IsBracketed::is_bracketed(as_element(children[1]), "[", "]", false, true);
                if  numerator_is_chem_equation && denominator_is_chem_equation {
                    mathml.set_attribute_value(CHEM_EQUATION, "true");
                }
            }
            "munder" | "mover" | "munderover" => {
                // inherit from the base
                let base = as_element(mathml.children()[0]);
                if let Some(base_chem) = base.attribute(CHEM_EQUATION_OPERATOR) {
                    mathml.set_attribute_value(CHEM_EQUATION_OPERATOR, as_str!(base_chem.value()));
                } else if let Some(base_chem) = base.attribute(CHEM_FORMULA_OPERATOR) {
                    mathml.set_attribute_value(CHEM_FORMULA_OPERATOR, as_str!(base_chem.value()));
                }
                if is_equation_arrow(base) {
                    for &annotation in &mathml_element_children(mathml)[1..] {
                        mark_arrow_annotation(annotation);
                    }
                    remove_maybe_chemistry(mathml);
                }
            }
            _ => error!("Internal error: {} should not be marked as 'MAYBE_CHEMISTRY'", tag_name),
        }
    } else if tag_name == "mrow" {
        // A state in a subscript is scored as part of the script, so it isn't marked yet.
        // Mark it the same way as a state on the baseline so that the rules recognize both.
        let state_likelihood = likely_chem_state(mathml);
        if state_likelihood > 0 {
            mathml.set_attribute_value(chem, &state_likelihood.to_string());
        }
        // could have been added during canonicalization, so never marked. Recurse to the children
        for child in mathml.children() {
            set_marked_chemistry_attr(as_element(child), chem);
        };
    }
}

/// returns true if MAYBE_CHEMISTRY's occur within the element
fn has_maybe_chemistry(mathml: Element) -> bool {
    if mathml.attribute(MAYBE_CHEMISTRY).is_some() {
        return true;
    }
    if !is_leaf(mathml) {
        for child in mathml.children() {
            if has_maybe_chemistry(as_element(child)) {
                return true;
            }
        }
    }
    return false;
}

/// Clears MAYBE_CHEMISTRY from this element and its decedents
/// Also deletes added mrows and leaves; returns true if anything is deleted
fn is_changed_after_unmarking_chemistry(mathml: Element) -> bool {
    if mathml.attribute(CHEM_FORMULA).is_some() || mathml.attribute(CHEM_ELEMENT).is_some() {
        remove_maybe_chemistry(mathml);
        return false;       // it is chemistry even though the whole expression isn't
    }
    mathml.remove_attribute(MAYBE_CHEMISTRY);
    if is_leaf(mathml) {
        // don't bother testing for the attr -- just remove and nothing bad happens if they aren't there
        mathml.remove_attribute(CHEM_FORMULA_OPERATOR);
        mathml.remove_attribute(CHEM_EQUATION_OPERATOR);
        mathml.remove_attribute(CHEMICAL_BOND);
        mathml.remove_attribute(CHEM_STATE);
        if mathml.attribute(MERGED_TOKEN).is_some() {
            unmerge_element(mathml);
            return true;    // need to re-parse
        } else if mathml.attribute(SPLIT_TOKEN).is_some() {
            if let Err(err) = merge_element(mathml) {
                panic!("{}", err);
            }
            // debug!("After merge_element:{}", mml_to_string(mathml));
            // let parent = get_parent(mathml);
            // debug!("After merge_element: -- parent{}", mml_to_string(parent));

        } else if let Some(changed_value) = mathml.attribute_value(CHANGED_ATTR).as_deref() &&
                  changed_value == ADDED_ATTR_VALUE &&
                  name(mathml) != "mtext" {  // a hack fix for #477 (chem never modifies mtext, so this is ok)
            mathml.remove_from_parent();
            return true;
        }
        return false;
    } else if IsNode::is_scripted(mathml) &&
              name(as_element(mathml.children()[0])) == "mi" &&
              as_element(mathml.children()[0]).attribute(SPLIT_TOKEN).is_some() {
        // Undo a split that happened in a scripted element.
        // We put the preceding elements into the base and call merge_element on the last element of the base
        // The first and/or the last child in the sequence could be a script that needs to be unwrapped
        let mut parent = get_parent(mathml);   // there is always a "math" node
        // debug!("mathml:\n{}", mml_to_string(mathml));
        // debug!("parent before merge:\n{}", mml_to_string(parent));
        // debug!("grandparent before merge:\n{}", mml_to_string(get_parent(parent)));

        let mut preceding_children = mathml.preceding_siblings();
        // could be no preceding children to canonicalization creating mrows (see issue #303), so might need to use parent, etc
        while preceding_children.is_empty() {
            preceding_children = parent.preceding_siblings();
            if name(parent) == "math" {
                break;  // consider {SIN}^{-1} -- no preceding child
            }
            parent = get_parent(parent);
        }

        let mut new_script_children = vec![];
        if !preceding_children.is_empty() {
            // deal with the first element (if it needs unwrapping, it has only prescripts)
            let first_element_of_split = as_element(preceding_children[preceding_children.len()-1]);
            // debug!("first_element_of_split: \n{}", mml_to_string(first_element_of_split));
            if name(first_element_of_split) == "mmultiscripts" {
                // take the base and make it the first child of preceding_children (what will get merged)
                // put the rest of the elements (the prescripts) at the end of the parent last element (mathml)
                let first_element_children = first_element_of_split.children();
                let base_of_first_element = first_element_children[0];  // base
                let mut script_children = children_as_multiscripts(mathml);
                let script_base = as_element(script_children[0]);
                if name(as_element(base_of_first_element)) != "mi" ||
                   !first_element_children.get(1).is_some_and(|&child| name(as_element(child)) == "mprescripts") ||
                   script_children.iter().any(|&child| name(as_element(child)) == "mprescripts") {
                    script_base.remove_attribute(SPLIT_TOKEN);      // not the other part of the split -- leave it as it is
                    return true;
                }
                script_children.extend_from_slice(&first_element_children[1..]);    // mprescripts and the prescripts
                set_mathml_name(mathml, "mmultiscripts");

                let mut merged_base_text = as_str!(as_text( as_element(base_of_first_element))).to_string();
                merged_base_text.push_str(as_str!(as_text(script_base)));
                script_base.set_text(&merged_base_text);
                script_base.remove_attribute("mathvariant");
                script_base.remove_attribute(ADDED_ATTR_VALUE);
                script_base.remove_attribute(MAYBE_CHEMISTRY);
                script_base.remove_attribute(SPLIT_TOKEN);
                mathml.replace_children(script_children);
        
                first_element_of_split.remove_from_parent();
                return true;
            }
            new_script_children.push(ChildOfElement::Element(first_element_of_split));
        }
        debug!("mathml after handling preceding children:\n{}", mml_to_string(mathml));
        let mut children_of_script = mathml.children();
        let split_child = as_element(children_of_script[0]);
        new_script_children.append(&mut children_of_script);
        mathml.replace_children(new_script_children);     // temporarily has bad number of children 
        // debug!("After making bad script:\n{}", mml_to_string(mathml));
        if let Err(err) = merge_element(split_child) {
            panic!("{}", err);
        }
        return true;
    } else {
        let mut answer = false;
        for child in mathml.children() {
            let child = as_element(child);
            if name(child) == "mtd" && child.attribute(MAYBE_CHEMISTRY).is_some() {
                answer = true;  // each mtd acts as a potential island for chemistry, so don't clear it
            } else {
                answer |= is_changed_after_unmarking_chemistry(child);
            }
        }
        if name(mathml) == "mrow" {
            if let Some(changed_value) = mathml.attribute_value(CHANGED_ATTR).as_deref() {
                // we added an mrow, we can remove it -- but this might be already processed which is the case if "data-id-added" is true (exists)
                if changed_value == ADDED_ATTR_VALUE && mathml.attribute("data-id-added").is_none() {
                    // mrows get added for several reasons. One of them is to canonicalize elements like msqrt that can have 1 or more children;
                    //   those should not get removed because the re-parse doesn't add those
                    // Although they would never be added, elements with fixed number of children also shouldn't have the mrow go away
                    // We are left with only removing mrows with one child or mrows that are children of mrows (simpler test than ELEMENTS_WITH_ONE_CHILD)
                    let parent = get_parent(mathml);   // mathml is mrow, so parent always exists
                    if mathml.children().len() == 1 || name(parent) == "mrow" {
                        let children = mathml.children().iter().map(|&el| as_element(el)).collect::<Vec<Element>>();
                        mathml.remove_attribute(CHANGED_ATTR);  // if just one child, the attrs are pushed onto the child
                        // debug!("is_changed_after_unmarking: before replace - parent\n{}", mml_to_string(parent));
                        replace_children(mathml, children);
                        // debug!("is_changed_after_unmarking: parent\n{}", mml_to_string(parent));

                    }
                }
            }
            return true;
        }
        return answer;
    }

    /// Returns the children of the scripted element `mathml` as they would be if it were an `mmultiscripts`
    /// (the "6" in "₆BC₂" can only be added to an `mmultiscripts`, but the "2" is typically in an `msub`).
    fn children_as_multiscripts<'a>(mathml: Element<'a>) -> Vec<ChildOfElement<'a>> {
        let mut children = mathml.children();
        let none = || ChildOfElement::Element(create_mathml_element(&mathml.document(), "none"));
        match as_str!(name(mathml)) {
            "msub" => children.push(none()),
            "msup" => children.insert(1, none()),
            _ => (),    // "msubsup" and "mmultiscripts" have both scripts
        }
        return children;
    }

    fn unmerge_element(mathml: Element) {
        // a merged token occurs when two single letters get merged into one. Here we recreate the two tokens
        assert!(is_leaf(mathml));
        // debug!("unmerge_element: {}", mml_to_string(mathml));
        let raw_text = as_text(mathml);
        let mut token_str = raw_text.chars();
        let first = create_mathml_element(&mathml.document(), as_str!(name(mathml)));
        first.set_text(&token_str.next().unwrap().to_string());
        let second_text = token_str.next().unwrap().to_string();
        let parent = get_parent(mathml);
        if mathml.attribute(MERGED_INTO_SCRIPT).is_some() {
            // Put the first letter back in front of the script ("N a^2" isn't "(N a)^2")
            mathml.set_text(&second_text);
            mathml.remove_attribute(MERGED_TOKEN);
            mathml.remove_attribute(MERGED_INTO_SCRIPT);
            replace_children(parent, vec![first, parent]);
            return;
        }
        let second = create_mathml_element(&mathml.document(), as_str!(name(mathml)));
        second.set_text(&second_text);
        replace_children(mathml, vec![first, second]);
    }

    /// Put the split pieces back together (undo the split)
    fn merge_element(mathml: Element) -> Result<()> {
        // debug!("merge_element: {}", mml_to_string(mathml));
        // debug!("merge_element parent: {}", mml_to_string(get_parent(mathml)));
        assert!(is_leaf(mathml));
        let mut preceding_children = mathml.preceding_siblings();
        // debug!("preceding_children: {}", preceding_children.iter().map(|&el| name(as_element(el)).to_string()).collect::<Vec<String>>().join(", "));
        if preceding_children.is_empty() {
            // handle:
            // * case where we have mi mmultiscripts mi ... where the second mi needs to join with the first (see test mhchem_so4)
            // * case where the child got buried in an added mrow (can only happen one level deep because invisible times should get inserted)
            let parent = get_parent(mathml);   // mathml is leaf, so parent always exists
            preceding_children = parent.preceding_siblings();
            if preceding_children.is_empty() ||
               !(name(parent) == "mmultiscripts" ||
                (name(parent) == "mrow" && parent.attribute_value(CHANGED_ATTR).is_some() &&
                 parent.attribute_value(CHANGED_ATTR).as_deref().unwrap() == ADDED_ATTR_VALUE)) {
                    bail!("Internal error: {} should not have been split'", mml_to_string(mathml));
            }
        }
        // Note: there was an invisible U+2063, but it was removed before we got here
        // The parent mrow could have many children that couldn't have been part of a split -- only consider feasible children to split (mi/mtext)
        // To figure this out, we walk backwards adding the text in reverse and then reverse that text in the end
        let mut merged_text = Vec::default();
        for &child in preceding_children.iter().rev() {
            let child = as_element(child);
            // because this is before canonicalization, there could be an mrow with just mi/mtext
            if name(child) == "mrow" && child.children().len() == 1 && child.attribute(INTENT_ATTR).is_none() {
                // "lift" the child up so all the links (e.g., siblings) are correct
                let child = as_element(child.children()[0]);
                set_mathml_name(child, as_str!(name(child)));
                crate::canonicalize::add_attrs(child, &child.attributes());
                child.replace_children(child.children());
            }
            if name(child) != "mi" && name(child) != "mtext" {
                break;
            }
            merged_text.push(as_text(child));
            child.remove_from_parent();
        }
        merged_text.reverse();
        let mut merged_text = merged_text.join("");
        merged_text.push_str(as_str!(as_text(mathml)));
        mathml.set_text(&merged_text);
        mathml.remove_attribute("mathvariant");
        mathml.remove_attribute(ADDED_ATTR_VALUE);
        mathml.remove_attribute(MAYBE_CHEMISTRY);
        mathml.remove_attribute(SPLIT_TOKEN);
        return Ok( () );
    }
}

/// Returns true only if 'mathml' potentially is chemistry.
/// This assumes canonicalization has happened and that 'mathml' is the 'math' element
fn is_chemistry_sanity_check(mathml: Element) -> bool {
    // This does some sanity checking. More can definitely be done
    // Checks:
    // * there should be chemical elements
    // * if the child is an mrow with three children, the operator should be '=' (not CHEMICAL_BOND) or  an arrow
    //   in this case, we gather up the elements on the lhs and rhs. The sets should be equal and non-empty.
    //   what is over/under an arrow can be a reactant (its elements are on the rhs) or a catalyst (they don't need to be)
    //   the exception is if there are prescripts, in which as we might have radioactive decay so we don't require the sets to be equal
    // * otherwise, we gather up all the chemical elements and make sure the set is non-empty
    // * if it isn't an mrow, we leave it to likely_chem_equation() to rule it out
    assert_eq!(name(mathml), "math");
    assert_eq!(mathml.children().len(), 1);
    let mathml = as_element(mathml.children()[0]);
    if name(mathml) == "mrow" {
        let mrow_children = mathml.children();
        if mrow_children.len() == 3 && is_arrow_or_equal(as_element(mrow_children[1])) {
            if let Some(latex) = as_element(mrow_children[1]).attribute_value("data-latex").as_deref() &&
               mhchem_arrow(latex).is_some() {
                return true;    // mhchem's arrow: it is chemistry, even if the two sides don't have the same elements
            }
            let mut lhs_elements = HashSet::with_capacity(8);   // likely more than anything we'll encounter -- bigger affects '=' op
            let lhs_has_prescripts = gather_chemical_elements(as_element(mrow_children[0]), &mut lhs_elements);
            // need to include the arrow as it might have the addition of some chemical elements (see UEB/iceb.rs/chem_16_5_2)
            let mut arrow_elements = HashSet::with_capacity(8);
            let arrow = as_element(mrow_children[1]);
            if !is_leaf(arrow) {
                for annotation in arrow.children().into_iter().skip(1) {
                    gather_chemical_elements(as_element(annotation), &mut arrow_elements);
                }
            }
            let mut rhs_elements = HashSet::with_capacity(8);  // likely more than anything we'll encounter -- bigger affects '=' op
            let rhs_has_prescripts = gather_chemical_elements(as_element(mrow_children[2]), &mut rhs_elements);
            if lhs_elements.is_empty() {
                return false;
            }
            // debug!("lhs/rhs elements: {:?}, {:?}", lhs_elements, rhs_elements);
            // debug!("lhs/rhs has prescripts: {}, {}", lhs_has_prescripts, rhs_has_prescripts);
            if lhs_elements.is_subset(&rhs_elements) &&
               rhs_elements.iter().all(|element| lhs_elements.contains(element) || arrow_elements.contains(element)) {
                return !(lhs_has_prescripts ^ rhs_has_prescripts);      // seems reasonable that if the lhs has prescripts, so should the rhs
            }
            return lhs_has_prescripts && rhs_has_prescripts;    // non-equal sets only if radioactive decay.
        }
    }
    let mut chem_elements = HashSet::with_capacity(8);   // likely more than anything we'll encounter -- bigger affects '=' op
    gather_chemical_elements(mathml, &mut chem_elements);
    return !chem_elements.is_empty();

    
    fn is_arrow_or_equal(mathml: Element) -> bool {
        let base = get_possible_embellished_node(mathml);
        if name(base) != "mo" || mathml.attribute(CHEMICAL_BOND).is_some() {
            return false;
        }
        let text = as_text(base);
        return text == "=" || is_single_char_matching(as_str!(text), is_chem_equation_arrow);

    }

    /// Gather up all the chemical elements in the element and return true if it has numerical prescripts
    fn gather_chemical_elements<'a>(mathml: Element<'a>, chem_elements: &mut HashSet<NameStr<'a>>) -> bool {
        match as_str!(name(mathml)) {
            "mi" | "mtext" => {
                if is_chemical_element(mathml) {
                    chem_elements.insert(as_text(mathml));
                }
                return false;
            },
            "msub" | "msup" | "msubsup" | "mmultiscripts" | "mover" => {
                // Start with the base: 'get_possible_embellished_node' looks at MathCAT's own "data-from-mathml" attribute. If the input
                //   already has that attribute, 'mathml' itself could be returned and this would recurse until the stack overflowed.
                let base = as_element(mathml.children()[0]);
                gather_chemical_elements(get_possible_embellished_node(base), chem_elements);
                return name(mathml) == "mmultiscripts" &&  has_numerical_prescripts(mathml);
            },
            "semantics" => {
                return gather_chemical_elements( get_presentation_element(mathml).1, chem_elements );
            },
           _ => if is_leaf(mathml) { return false; },
        }
    
        // mrow, msqrt, etc
        let mut has_prescripts = false;
        for child in mathml.children() {
            let child = as_element(child);
            has_prescripts |= gather_chemical_elements(child, chem_elements);
        }
        return has_prescripts;
    }

        /// find the mprescripts child and then check the following siblings for numerical prescripts
    fn has_numerical_prescripts(mathml: Element) -> bool {
        let children = mathml.children();
        // quick check to see if there is an mprescripts child
        if !children.len().is_multiple_of(2) { // <mprescripts/> => even number of children
            return false;
        }
        // we need enumerate because the "step_by" will cause any returned iterator to jump ahead by 2
        let i_mprescripts = children.iter()
            .enumerate()
            .skip(1)
            .step_by(2)
            .find(|(_, child)| name(as_element(**child)) == "mprescripts")
            .map(|(i, _)| i);

        if let Some(i) = i_mprescripts {
            let subscript = as_element(children[i+1]);  // can be +1/-1 for beta decay
            let superscript = as_element(children[i+2]);  // mass number, so always >= 0
            if name(superscript) != "mn" {
                return false;
            }
            return name(subscript) == "mn" ||
                   (name(subscript) == "mrow" && subscript.children().len() == 2 &&
                    name(as_element(subscript.children()[1])) == "mn" &&
                    name(as_element(subscript.children()[0])) == "mo" &&
                    matches!(as_str!(as_text(as_element(subscript.children()[0]))), "+" | "-"));
        }
        return false;
    }
}

/// Looks at the children of the element and uses heuristics to decide whether this is a chemical equation.
/// This assumes canonicalization of characters has happened
fn likely_chem_equation(mathml: Element) -> i32 {
    let _ = mhchem_ce_as_chemical_equation(mathml);   // check for MathJax mhchem markers

    // mfrac -- could be a ratio of concentrations
    if name(mathml) != "mrow" && name(mathml) != "mtd" && name(mathml) != "mfrac" {
        return NOT_CHEMISTRY;
    }

    // debug!("start likely_chem_equation:\n{}", mml_to_string(mathml));
	// mrow -- check the children to see if we are likely to be a chemical equation

    // concentrations should either be unscripted or have a superscript that isn't a charge
    // they occur in an mrow or mfrac
    if IsBracketed::is_bracketed(mathml, "[", "]", false, true) {
        let parent_name = name(get_parent(mathml));
        if parent_name == "mfrac" || parent_name == "mrow"  || parent_name == "math" || 
           (parent_name == "msup" && likely_chem_superscript(as_element(mathml.following_siblings()[0])) < 0){
            return if as_element(mathml.children()[0]).attribute(CHEM_FORMULA).is_some() {CHEMISTRY_THRESHOLD}  else {NOT_CHEMISTRY};
        }
    }
    
    if name(mathml) == "mrow" && has_modified_one_letter_neighbors(mathml) && !is_chemistry_intent(mathml) {
        return NOT_CHEMISTRY;
    }

    // possible improvement -- give bonus points for consecutive (not counting invisible separators) chemical elements on top of the existing points
	let mut likelihood = 0;						// indicator of likely match
	let mut has_equilibrium_constant = false;
    let children = mathml.children();
	for i in 0..children.len() {
		let child = as_element(children[i]);
        // debug!("   i={}, likelihood={}, child={}", i, likelihood, crate::canonicalize::element_summary(child));
        if let Some(likely) = get_marked_value(child) {
            likelihood += likely;
            continue;
        }
		if i == children.len()-1 {
            let likely = likely_chem_state(child);
            if likely > 0 {
                likelihood += likely;
                break;
			}
            // otherwise, check the last element as normal
        }
        let tag_name = as_str!(name(child));
        let likely = match tag_name {
            "mi" => likely_chem_element(child),
            "mn" => 0,       // not much info
            "mover" if is_chem_overscript(child) => likely_chem_formula(child),
            "mo" | "mover" | "munder" | "munderover" =>  likely_chem_equation_operator(child),
            "msub" | "msup" | "msubsup" | "mmultiscripts" => {
                if is_equilibrium_constant(child) {
                    has_equilibrium_constant = true;
                    2
                } else {
                    likely_adorned_chem_formula_with_base(child, None)
                }
            },
            "mfrac" => {
                if has_equilibrium_constant {
                    2
                } else {
                    -3    // fraction tend only to appear after an equilibrium constant
                }
            },
            "mrow" => {
                let likely = likely_chem_formula(child);
                if likely < 0 {
                    likely_chem_equation(child)
                } else {
                    likely
                }     
            },
            // no need to check for mtr or mtd because they only exist in a table and the recursion is dealt with here.
            "mtable" => likely_chem_table(child),
            "semantics" => {
                likely_chem_equation(get_presentation_element(mathml).1)
            },
            _ => NOT_CHEMISTRY,
        };
        if likely >= 0 {
            child.set_attribute_value(MAYBE_CHEMISTRY, &likely.to_string());
        }
        likelihood += likely;
        if likelihood < NOT_CHEMISTRY_THRESHOLD {
            return NOT_CHEMISTRY;
        }
    }

    if likelihood >= 0 {
        mathml.set_attribute_value(MAYBE_CHEMISTRY, &likelihood.to_string());
    }
    return likelihood;
}


/// Marks the cells of a table that are likely chemistry. A table itself is never chemistry, so this returns NOT_CHEMISTRY.
///
/// A table can be reached several times (e.g., by both `likely_chem_formula` and `likely_chem_equation` of what it is in).
/// Scanning it each time made tables nested in tables take time exponential in the nesting depth, so it is scanned only
/// the first time and marked with `CHEM_TABLE_SCANNED`, which `remove_chem_table_scanned_marks` removes.
fn likely_chem_table(mtable: Element) -> i32 {
    if mtable.attribute(CHEM_TABLE_SCANNED).is_some() {
        return NOT_CHEMISTRY;
    }
    mtable.set_attribute_value(CHEM_TABLE_SCANNED, "true");
    IS_CHEM_TABLE_SCANNED_MARKED.with(|is_marked| is_marked.set(true));
    for mtr in mathml_element_children(mtable).into_iter().filter(|&mtr| !is_leaf(mtr)) {
        for mtd in mathml_element_children(mtr) {
            let mut likely = likely_chem_formula(mtd);
            if likely < CHEMISTRY_THRESHOLD {
                likely = likely_chem_equation(mtd);
            }
            if likely < CHEMISTRY_THRESHOLD && is_changed_after_unmarking_chemistry(mtd) {
                IS_CHEM_TABLE_CELL_CHANGED.with(|is_changed| is_changed.set(true));
            }
        }
    }
    return NOT_CHEMISTRY;
}

/// Removes the `CHEM_TABLE_SCANNED` marks `likely_chem_table` added in `mathml` (if it added any since the last removal).
fn remove_chem_table_scanned_marks(mathml: Element) {
    if !IS_CHEM_TABLE_SCANNED_MARKED.with(|is_marked| is_marked.replace(false)) {
        return;
    }
    remove_marks(mathml);

    fn remove_marks(mathml: Element) {
        mathml.remove_attribute(CHEM_TABLE_SCANNED);
        for child in mathml.children() {
            if let Some(child) = child.element() {
                remove_marks(child);
            }
        }
    }
}

/// could be a number, a state ("(l)", "(g)", etc), or a number followed by a state
fn likely_chem_subscript(subscript: Element) -> i32 {
    let subscript_name = name(subscript);
    if  subscript_name == "mn" && !as_text(subscript).contains('.') {
        return 0;       // not really much chem info about an integer subscript
    } else if subscript_name == "mi" {
        if is_state_abbreviation(as_str!(as_text(subscript))) {
            return 2;
        }
    } else if subscript_name == "mrow" {
        // debug!("likely_chem_subscript:\n{}", mml_to_string(subscript));
        let children = subscript.children();
        if children.len() == 3 && IsBracketed::is_bracketed(subscript, "(", ")", false, true) {
            return likely_chem_subscript(as_element(children[1]));
        }
        let i_first_child = as_element(children[0]);
        if children.len() == 2 &&
           name(i_first_child) == "mn" && !as_text(i_first_child).contains('.') &&
           name(as_element(children[1])) == "mrow" &&
           likely_chem_state(as_element(children[1])) > 0 { // notation used in en.wikipedia.org/wiki/Electrolyte#Formation
                return 2;
        }     
    }
    // could be a variable 'n' or something else -- just not likely unless this is a general formula such as "CₙH₂ₙ₊₂"
    return if is_general_formula_subscript(subscript) {3} else {-3};
}

/// Returns true if `subscript` has a variable in it that is the number of atoms in a general formula. Those are formulas for
/// * a family of compounds: "CₙH₂ₙ₊₂", "SiₙH₂ₙ₊₂", "BₙHₙ₊₄", "CₓHᵧ", "NOₓ"
/// * a compound with amounts that can vary: "Fe₁₋ₓO", "InₓGa₁₋ₓAs"
///
/// Letters with subscripts are usually just variables ("CₙVₙ"), so what is next to the letter also has to look like one of these.
/// The formula is converted to a string to check that. In it, "_n" is a variable and "_e" is an expression: "CₙH₂ₙ₊₂O" is "C_nH_eO".
fn is_general_formula_subscript(subscript: Element) -> bool {
    // The order is: hydrocarbons and carbohydrates ("Cₙ(H₂O)ₘ"), other hydrides, oxides ("NOₓ", "NₓOᵧ"), and phosphates ("PₙO₃ₙ₊₁")
    static ONE_LETTER_ELEMENTS: Lazy<Regex> = lazy_regex!(r"C_[ne](H_[ne]|\()|[BPS]_[ne]H_e|[CNS](_[ne])?O_[ne]|[BP](_[ne])?O_e");
    static TWO_LETTER_ELEMENT: Lazy<Regex> = lazy_regex!(r"[A-Z][a-z]");
    const MAX_SIBLINGS: usize = 20;     // so that a very long row of letters with subscripts doesn't take quadratic time

    let scripted = get_parent(subscript);
    let Some(part) = formula_part(scripted).filter(|part| part.contains('_')) else {
        return false;
    };
    let mut before = scripted.preceding_siblings().into_iter().rev().map_while(formula_sibling).take(MAX_SIBLINGS).collect::<Vec<String>>();
    before.reverse();
    let after = scripted.following_siblings().into_iter().map_while(formula_sibling).take(MAX_SIBLINGS).collect::<String>();
    let formula = before.concat() + &part + &after;

    // Two letters are almost always an element, so all that is needed is something else in the formula.
    // These are left out because they are also the Reynolds, Prandtl, and Schmidt numbers, which can have a subscript.
    return ONE_LETTER_ELEMENTS.is_match(&formula) ||
           (formula.len() > part.len() && TWO_LETTER_ELEMENT.find_iter(&formula).any(|symbol| !matches!(symbol.as_str(), "Re" | "Pr" | "Sc")));

    fn formula_sibling(sibling: ChildOfElement) -> Option<String> {
        return formula_part(as_element(sibling));
    }

    /// If `mathml` can be part of a formula, return its symbol ("(" for something in parentheses) and the number of atoms
    fn formula_part(mathml: Element) -> Option<String> {
        let children = mathml.children();
        let (base, count) = match as_str!(name(mathml)) {
            "msup" => (as_element(children[0]), ""),
            "msub" | "msubsup" => (as_element(children[0]), atom_count(as_element(children[1]))?),
            "mmultiscripts" if children.len() == 3 => (as_element(children[0]), atom_count(as_element(children[1]))?),
            _ => (mathml, ""),
        };
        if IsBracketed::is_bracketed(base, "(", ")", false, false) {
            return Some("(".to_string() + count);
        } else if !is_leaf(base) {
            return None;
        }
        return match as_str!(as_text(base)) {
            "\u{2062}" | "\u{2063}" => Some(String::new()),
            symbol if is_known_chemical_symbol(symbol) => Some(symbol.to_string() + count),
            _ => None,
        };
    }

    /// Returns "" for a number, "_n" for a variable, "_e" for an expression ("2n", "2n+2", "1-x"), or None if it can't be the number of atoms.
    /// The variables are the letters that are typically used. For example, "p" isn't one because "Cₚ" is a heat capacity.
    fn atom_count(subscript: Element) -> Option<&'static str> {
        static ATOM_COUNT: Lazy<Regex> = lazy_regex!(r"^(\d*[abckmnxyzδ]|\d+)([-+−](\d*[abckmnxyzδ]|\d+))*$");
        let text = text_of(subscript);
        return if text.chars().all(|ch| ch.is_ascii_digit()) {
            Some("")
        } else if !ATOM_COUNT.is_match(&text) {
            None
        } else if text.chars().count() == 1 {
            Some("_n")
        } else {
            Some("_e")
        };
    }
}

fn small_roman_to_number(text: &str) -> &str {
    // simplest to do a look up
    static ROMAN_TO_NUMBER: phf::Map<&str, &str> = phf_map! {
        "I" => "1", "II" => "2", "III" => "3", "IV" => "4", "V" => "5", "VI" => "6", "VII" => "7", "VIII" => "8", "IX" => "9",
    };
    return ROMAN_TO_NUMBER.get(text).unwrap_or(&"");

}

/// Returns the likelihood for the oxidation state over the base of `mover` (see `has_oxidation_state_in_overscript`) and marks it
fn likely_chem_oxidation_state(mover: Element) -> i32 {
    let children = mover.children();
    let base = as_element(children[0]);
    let over = as_element(children[1]);
    if is_leaf(over) {
        over.set_attribute_value("data-number", small_roman_to_number(as_str!(as_text(over))));
    }

    // A label over a letter is usually just "0" or one letter ("I" or "V"), so those don't say much if they are over one letter.
    // A sign ("-II") or a longer roman numeral ("IV") is very unlikely to be anything other than an oxidation state.
    let likelihood = if !is_leaf(over) || as_text(over).trim().len() > 1 || is_free_molecule(base, over) {
        4
    } else if is_leaf(base) && as_text(base).len() == 1 {
        0
    } else {
        2
    };
    over.set_attribute_value(MAYBE_CHEMISTRY, &likelihood.to_string());
    return likelihood;

    /// "0" over "H₂", "N₂", etc.: the free state of an element that has two atoms in a molecule
    fn is_free_molecule(base: Element, over: Element) -> bool {
        if name(base) != "msub" || as_text(over).trim() != "0" {
            return false;
        }
        let children = base.children();
        let subscript = as_element(children[1]);
        return is_leaf(subscript) && as_text(subscript) == "2" &&
               matches!(as_str!(as_text(as_element(children[0]))), "H" | "N" | "O" | "F" | "Cl" | "Br" | "I");
    }
}

/// Returns true if `over` is "0" (free state) or a roman numeral for an oxidation state (they range from -4 to +9).
/// The roman numeral can have a sign in front of it.
fn is_oxidation_state(over: Element) -> bool {
    if name(over) == "mrow" {
        let parts = mathml_element_children(over);
        return parts.len() == 2 && name(parts[0]) == "mo" &&
               matches!(as_str!(as_text(parts[0])), "-" | "\u{2212}" | "+") &&
               is_leaf(parts[1]) && as_text(parts[1]) != "0" && is_oxidation_state(parts[1]);
    }
    if !matches!(as_str!(name(over)), "mi" | "mn" | "mtext") {
        return false;
    }
    let text = as_text(over);
    let text = as_str!(text).trim();
    return text == "0" || (!text.is_empty() && SMALL_UPPER_ROMAN_NUMERAL.is_match(text));
}

/// Returns true if 'mover' is an element (possibly with a subscript and/or a charge) with an oxidation state over it.
/// The Polish braille spec (pp. 85-86) has this notation.
fn has_oxidation_state_in_overscript(mover: Element) -> bool {
    if name(mover) != "mover" {
        return false;
    }
    let children = mover.children();
    if children.len() != 2 || !is_oxidation_state(as_element(children[1])) {
        return false;
    }
    let mut base = as_element(children[0]);
    if matches!(as_str!(name(base)), "msub" | "msup" | "msubsup") {
        base = as_element(base.children()[0]);
    }
    return matches!(as_str!(name(base)), "mi" | "mtext") && is_chemical_element(base);
}

/// Returns true if what is over the base of 'mover' is a charge or an oxidation state
fn is_chem_overscript(mover: Element) -> bool {
    return has_charge_in_overscript(mover) || has_oxidation_state_in_overscript(mover);
}

fn likely_chem_superscript(sup: Element) -> i32 {
    // either one or more '+'s (or '-'s) or a number followed by +/-
    // also could be state (en.wikipedia.org/wiki/Nuclear_chemistry#PUREX_chemistry)
    // bullet is radical (en.wikipedia.org/wiki/Radical_(chemistry)#Depiction_in_chemical_reactions); mhchem uses dot operator, and
    //  the Spanish braille guide for chemistry (ONCE B 6-1, 8.2.3) uses U+00B7
    //  these can stand alone, be followed by +/- or have a number in front "(2•)-"" [examples from mhchem documentation]
    // roman numerals are "oxidation state" and range from -4 to +9
    static MULTIPLE_PLUS_OR_MINUS_OR_DOT: Lazy<Regex> = lazy_regex!(r"^\++$|^-+$|^\U{2212}+$|^[·⋅∙•][-+\U{2212}]*$");
    static SINGLE_PLUS_OR_MINUS_OR_DOT: Lazy<Regex> = lazy_regex!(r"^[-+\U{2010}-\U{2015}\U{2212}·⋅∙•]$");
    static DOTS: &[char; 4] = &['·', '⋅', '∙', '•'];
    let sup_name = name(sup);
    if sup_name == "mo" && MULTIPLE_PLUS_OR_MINUS_OR_DOT.is_match(as_str!(as_text(sup))) {
        if as_text(sup).find(DOTS).is_some() {
            sup.set_attribute_value(MAYBE_CHEMISTRY, "1");
            sup.set_attribute_value(CHEM_FORMULA_OPERATOR, "1");   // value doesn't really matter
        }
        return if as_text(sup).len()==1 {1} else {2};
    } else if (sup_name == "mi" || sup_name == "mn" || sup_name=="mtext") && SMALL_UPPER_ROMAN_NUMERAL.is_match(as_str!(as_text(sup))){
        sup.set_attribute_value("data-number", small_roman_to_number(as_str!(as_text(sup))));
        sup.set_attribute_value(MAYBE_CHEMISTRY, "2");
        return 2;
    } else if sup_name == "mo" && !as_text(sup).is_empty() && as_str!(as_text(sup)).trim_matches(['\'', '′', '″', '‴']).is_empty() {
        // primes distinguish generic groups (R, R', R'') -- neutral: don't add or rule out chemistry
        sup.set_attribute_value(MAYBE_CHEMISTRY, "0");
        return 0;
    } else if sup_name == "mrow" {
        // look for something like '2+'
        let children = sup.children();
        if children.len() == 2 {
            let first = as_element(children[0]);
            let second = as_element(children[1]);
            if name(first) == "mn" && name(second) == "mo" && !as_text(first).contains('.') {
                let second_text = as_text(second);
                if SINGLE_PLUS_OR_MINUS_OR_DOT.is_match(as_str!(second_text)) {
                    if second_text.find(DOTS).is_some() {
                        second.set_attribute_value(MAYBE_CHEMISTRY, "2");
                        second.set_attribute_value(CHEM_FORMULA_OPERATOR, "2");   // value doesn't really matter
                    }
                    sup.set_attribute_value(MAYBE_CHEMISTRY, "3");
                    return 3;   // ending with a +/- makes it likely this is an ion
                }
            }
        }
        // gather up the text and see if it is all +, -, etc
        let mut text = "".to_string();
        for child in &children {    // 'children' used later, so need to borrow rather than move
            let child = as_element(*child);
            if name(child) == "mo" {
                text.push_str(as_str!(as_text(child)));
            } else {
                // could have something like 'mrow(mrow 2n, -)  (chem example 5-9) -- so fallback to still ok if ends with + or -
                let last_super_child = as_element(children[children.len()-1]);
                if name(last_super_child) == "mo" {
                    let text = as_text(last_super_child);
                    if text == "+" || text == "-" {
                        sup.set_attribute_value(MAYBE_CHEMISTRY, "3");
                        return 3;
                    }
                }
                return NOT_CHEMISTRY;
            }
        }
        if MULTIPLE_PLUS_OR_MINUS_OR_DOT.is_match(&text) {
            for child in children {
                let child = as_element(child);
                if name(child) == "mo" && as_text(child).find(DOTS).is_some() {
                    child.set_attribute_value(MAYBE_CHEMISTRY, "1");
                    child.set_attribute_value(CHEM_FORMULA_OPERATOR, "1");   // value doesn't really matter
                }
            }
            let likely = 2*text.len() as i32;
            sup.set_attribute_value(MAYBE_CHEMISTRY, &likely.to_string());
            return likely;
        }
    }
    return NOT_CHEMISTRY
}


/// Returns true if `script` is a charge: one or more "+"s, one or more "-"s, or one bar.
/// A "−" (U+2212) by itself over something is changed to an overbar ("¯") by canonicalization, so an overbar must be accepted as a minus sign.
/// This might be called before canonicalization, so the characters that are changed to "-" and "¯" are also accepted.
fn is_charge(script: Element) -> bool {
    let signs = match as_str!(name(script)) {
        "mo" => as_text(script).to_string(),
        "mrow" => {
            let parts = mathml_element_children(script);
            if parts.iter().any(|&part| name(part) != "mo") {
                return false;
            }
            parts.iter().map(|&part| as_text(part).to_string()).collect::<String>()
        },
        _ => return false,
    };
    return !signs.is_empty() &&
           (signs.chars().all(|ch| ch == '+') || signs.chars().all(|ch| ch == '-' || ch == '\u{2212}') || is_bar(&signs));
}

/// Returns true for an overbar or one of the characters that canonicalization changes to an overbar
fn is_bar(text: &str) -> bool {
    return is_single_char_matching(text, |ch| matches!(ch,
        '\u{00AF}' | '_' | '\u{02C9}' | '\u{0304}' | '\u{0305}' | '\u{0332}' | '\u{2010}'..='\u{2015}' | '\u{203E}'));
}

/// Returns true if `script` is one minus sign or a bar. When it is over something, there is no way to know which one was meant.
fn is_overbar(script: Element) -> bool {
    return name(script) == "mo" && (as_text(script) == "-" || is_bar(as_str!(as_text(script))));
}

/// Returns true if 'mover' is an element or formula with a charge over it.
/// The Spanish braille guide for chemistry (ONCE B 6-1, 4.1) says that a charge is written either as a superscript or over the
///   symbol or formula. The number of charges ("2+") is only written in a superscript.
/// These are not charges (the last two can be if the intent says it is chemistry):
/// * something over an operator (e.g., a reaction arrow)
/// * something over a base that already has something over it (e.g., a double overbar)
/// * something over a letter that isn't an element, including the particles ("n", "p", ...): "n" with a bar is a mean.
///   The exception is "e" with a minus sign or bar: it is an electron if the rest is chemistry (the bar doesn't add to the likelihood).
/// * something over just one-letter elements: "PV" isn't a formula, and "CO" with a bar is a line segment or a logical "not"
fn has_charge_in_overscript(mover: Element) -> bool {
    if name(mover) != "mover" {
        return false;
    }
    let children = mover.children();
    if children.len() != 2 || !is_charge(as_element(children[1])) {
        return false;
    }
    let base = as_element(children[0]);
    return match as_str!(name(base)) {
        "mo" | "mover" | "munder" | "munderover" => false,
        "mi" | "mtext" => is_chemical_element(base) || (as_text(base) == "e" && is_overbar(as_element(children[1]))) ||
                          is_chemistry_intent(mover),
        "mrow" => !is_one_letter_elements(base) || is_chemistry_intent(mover),
        _ => true,
    };

    fn is_one_letter_elements(mrow: Element) -> bool {
        return mathml_element_children(mrow).iter().all(|&child| match as_str!(name(child)) {
            "mi" | "mtext" => as_text(child).len() == 1,
            "mo" => matches!(as_str!(as_text(child)), "\u{2062}" | "\u{2063}"),
            _ => false,
        });
    }
}

/// Returns true if the intent of `mathml` or one of its ancestors says that it is chemistry
fn is_chemistry_intent(mathml: Element) -> bool {
    return has_inherited_property(mathml, ":chemical-formula") || has_inherited_property(mathml, ":chemical-equation");
}

/// Returns true if two neighbors in `mrow` are one-letter elements (possibly with scripts), and one of them has something over or
/// under it. "P" and "V" with a bar over either of them is much more likely to be a product of means than a formula.
fn has_modified_one_letter_neighbors(mrow: Element) -> bool {
    let mut previous = None;        // for a one-letter element, whether something is over/under it
    for child in mathml_element_children(mrow) {
        if name(child) == "mo" && matches!(as_str!(as_text(child)), "\u{2062}" | "\u{2063}") {
            continue;
        }
        let current = one_letter_element(child);
        if let (Some(is_previous_modified), Some(is_current_modified)) = (previous, current) &&
           (is_previous_modified || is_current_modified) {
            return true;
        }
        previous = current;
    }
    return false;

    /// If `mathml` without its scripts is a one-letter element, return whether something is over/under it
    fn one_letter_element(mathml: Element) -> Option<bool> {
        let mut base = mathml;
        let mut is_modified = false;
        loop {
            match as_str!(name(base)) {
                "mover" if has_oxidation_state_in_overscript(base) => (),   // not a mean
                "mover" | "munder" | "munderover" => is_modified = true,
                "msub" | "msup" | "msubsup" | "mmultiscripts" => (),
                "mi" | "mtext" if as_text(base).len() == 1 && is_chemical_element(base) => return Some(is_modified),
                _ => return None,
            }
            base = as_element(*base.children().first()?);
        }
    }
}


/// chem_formula is likely if it is one of:
/// * a (possibly adorned) chemical element
/// * an operator that represents a bond
/// * fences around a chemical formula
/// * an mrow made up of only chemical formulas
fn likely_chem_formula(mathml: Element) -> i32 {
    // debug!("start likely_chem_formula:\n{}", mml_to_string(mathml));
    let _ = mhchem_ce_as_chemical_equation(mathml);   // check for MathJax mhchem markers
    if let Some(value) = get_marked_value(mathml) {
        return value;       // already marked
    }

    let tag_name = as_str!(name(mathml));
    let likelihood = match tag_name {
        // a parent may clear the chem flags if something says can't be chemistry (e.g, a non chemically valid script)
        "mi" => likely_chem_element(mathml),
        "mo" => likely_chem_formula_operator(mathml),
        "mtext" => 0,    // definitely need to skip empty mtext, but others are probably neutral also
        "mn" => 0,       // no info
        "msub" | "msup" | "msubsup" | "mmultiscripts" | "mover" if tag_name != "mover" || is_chem_overscript(mathml) => {
            // Score the base once and hand that score on: a negative score isn't cached, so scoring the base again
            //   in likely_adorned_chem_formula makes nested bases (e.g., ((x^2)^2)^2...) take exponential time (#1206)
            let base_likelihood = likely_chem_formula(as_element(mathml.children()[0]));  // also sets MAYBE_CHEMISTRY attribute
            likely_adorned_chem_formula_with_base(mathml, Some(base_likelihood))
        },
        "mrow" => {
            let chem_state = likely_chem_state(mathml);
            if chem_state > 0 {
                chem_state
            } else {
                likely_mrow_chem_formula(mathml)
            }
        },
        "mfrac" => {
            let children = mathml.children();
            let num_likely = likely_chem_formula(as_element(children[0]));
            let denom_likely = likely_chem_formula(as_element(children[1]));
            let likely = num_likely.max(denom_likely);
            if likely < CHEMISTRY_THRESHOLD {NOT_CHEMISTRY} else {likely}
        }
        "mtd" => {
            let mut likely = likely_chem_formula(as_element(mathml.children()[0]));
            if likely < CHEMISTRY_THRESHOLD {
                likely = likely_chem_equation(mathml);
            }
            likely
        }
        "mtable" => likely_chem_table(mathml),
        "semantics" => {
            likely_chem_formula(get_presentation_element(mathml).1)
        },
        _ => {
            if !is_leaf(mathml) {
                // mfrac, msqrt, etc
                for child in mathml.children() {
                    let child = as_element(child);
                    let likelihood = likely_chem_formula(child);
                    if  likelihood > 0 {
                        child.set_attribute_value(MAYBE_CHEMISTRY, likelihood.to_string().as_str());
                    };
                }
            }
            // debug!("NOT_CHEMISTRY:\n{}", mml_to_string(mathml));
            NOT_CHEMISTRY
        }
    };
    if likelihood >= 0 {
        mathml.set_attribute_value(MAYBE_CHEMISTRY, &likelihood.to_string());
    }
    // debug!("likely_chem_formula {}:\n{}", likelihood, mml_to_string(mathml));

    return likelihood;

    fn likely_mrow_chem_formula(mrow: Element) -> i32 {
        // For parens, the only reason to add them is to group the children and then indicate that there is more than one molecule
        if IsBracketed::is_bracketed(mrow, "(", ")", false, false) ||
           IsBracketed::is_bracketed(mrow, "[", "]", false, false) {
            // If it is bracketed, it should have a subscript to indicate the number of the element.
            // We give a pass to unadorned bracketing chars
            if mrow.children().len() != 3 {
                return NOT_CHEMISTRY;
            }
            let contents = as_element(mrow.children()[1]);
            let parent = get_parent(mrow);
            let parent_is_scripted = IsNode::is_scripted(parent);
            if name(contents) != "mrow" && !parent_is_scripted {
                return NOT_CHEMISTRY;
            }
            let likely = likely_chem_formula(contents);
            if parent_is_scripted {
                return likely + 3;
            } else {
                return likely;
            }
        }

        if has_modified_one_letter_neighbors(mrow) && !is_chemistry_intent(mrow) {
            return NOT_CHEMISTRY;
        }

        let mut likelihood = if is_order_ok(mrow) {0} else {-4};

        // check all the children and compute the likelihood of that this is a chemical formula
        // bonus point for consecutive chemical formula children (not counting invisible children)
        let mut last_was_likely_formula = 0;        // 0 is false, 1 is true
        let mut is_chem_formula = true;              // assume true until we prove otherwise (still want to mark the children)
        for child in mrow.children() {
            let child = as_element(child);
            let likely = likely_chem_formula(child);
            // debug!("   in mrow: likely={}, likelihood={}", likely, likelihood);
            match likely.cmp(&0) {
                Ordering::Greater => { 
                    likelihood += likely + last_was_likely_formula;
                    last_was_likely_formula = if name(child) == "mo" {0} else {1};
                },
                Ordering::Less => {
                    // debug!("in likely_chem_formula: FALSE: likelihood={}, child\n{}", likelihood, mml_to_string(child));
                    is_chem_formula = false;
                    last_was_likely_formula = 0;
                    likelihood += likely;
                },
                Ordering::Equal => {
                    if name(child) == "mo" {
                        let text = as_text(child);
                        if text != "\u{2062}" && text != "\u{2063}" {   // one of these, we don't change the status
                            last_was_likely_formula = 0;
                        }
                    }
                },
            }
            // debug!("in likely_chem_formula likelihood={}, child\n{}", likelihood, mml_to_string(child));
            // debug!("   likelihood={} (likely={})", likelihood, likely);
        }

        if !is_chem_formula || likelihood <= NOT_CHEMISTRY {
            // the children may have looked have looked right, but something has said "not likely"
            return NOT_CHEMISTRY;
        } else if likelihood < CHEMISTRY_THRESHOLD && is_short_formula(mrow) {
                    // debug!("is_short_formula is true for:\n{}", mml_to_string(mrow));
                    return CHEMISTRY_THRESHOLD
        }
        return likelihood;
    }

}

/// This does some checks that sort of follow IUPAC's "Red Book" in section IR-4.4.
/// Those rules require knowledge that the program doesn't have (e.g., which bond is closest to the central atom).
/// Instead, we mainly use the two main types of orderings: alphabetical and electronegativity.
/// We first do a test to see if this looks like a structural formula -- if so, ordering doesn't apply.
/// If a formula has groupings, each grouping is checked independently of the rest since
///   there are cases where the outer ordering doesn't match the inner ordering.
/// For "generalized salts", we need to split the elements into positive and negative ions, and within each group
///   the order is suppose to be alphabetical but many use electronegativity (the point being there are two separate groups).
///   The implementation looks like it will be complicated, so at least for now, we don't check that.
/// This site has a nice summary of the rules: https://chemistry.stackexchange.com/questions/537/why-is-arsenous-acid-denoted-h3aso3/538#538
/// Note: "(OH)" doesn't fit with the above, and Susan Jolly suggests allowing any sequence that ends with H, so we allow that.
/// Also, Susan Jolly suggested allowing any compound with C, H, and O
fn is_order_ok(mrow: Element) -> bool {
    assert_eq!(name(mrow), "mrow");
    if let Some(elements) = collect_elements(mrow) {
        if elements.iter().any(|e| !is_known_chemical_symbol(as_str!(e))) {
            return false;
        }
        let n_elements = elements.len();
        if n_elements < 2 {
            return true;
        } else if has_noble_element(&elements) {
            return false;    // noble elements don't form compounds
        } else {
            return elements[n_elements-1] == "H"   ||        // special case that includes "OH"
                    // has_non_metal_element(&elements) && !has_non_metal_element(&elements) &&    // must have a metal and non-metal
                    has_c_h_o(&elements) ||
                    is_structural(&elements) ||
                    is_alphabetical(&elements) ||
                    is_ordered_by_electronegativity(&elements);
        }
    } else {
        return false;
    }
}


fn has_noble_element(elements: &[NameStr<'_>]) -> bool {
    return elements.iter().any(|symbol| {
        periodic_element(as_str!(symbol))
            .is_some_and(|e| e.classification() == ElementCategory::NobleGas)
    });
}

#[allow(clippy::manual_contains)]
fn has_c_h_o(elements: &[NameStr<'_>]) -> bool {
    return elements.iter().any(|e| *e == "C") && elements.iter().any(|e| *e == "H") && elements.iter().any(|e| *e == "O");
}


fn is_structural(elements: &[NameStr<'_>]) -> bool {
    assert!(elements.len() > 1);   // already handled

    // debug!("is_structural: {:?}", elements);
    let mut element_set = HashSet::with_capacity(elements.len());
    elements.iter().for_each(|e| {element_set.insert(as_str!(*e));});
    return element_set.len() < elements.len();
}

/// collect up all the elements in the mrow.
///  Returns the elements (which can be an empty vector) or None if something (right now an operator) rules out them being elements
fn collect_elements(mrow: Element<'_>) -> Option<Vec<NameStr<'_>>> {
    let mut elements = Vec::with_capacity(mrow.children().len()/2+1);       // don't bother with slots for operators
    for child in mrow.children() {
        let child = as_element(child);
        match as_str!(name(child)) {
            "mi" | "mtext" => elements.push(as_text(child)),
            "msub" | "msup" | "mmultiscripts" | "mover" => {
                let base = as_element(child.children()[0]);
                let base_name = name(base);
                if base_name == "mi" || base_name == "mtext" {
                    elements.push(as_text(base));
                }   // else skip and let recursive likely_chem_formula call check the contents
            },
            "mo" if likely_chem_formula_operator(child) < 0 => return None,
            "mo" => (),
            _ => (),    // let loop in likely_chem_formula() deal with all the negatives
        }
    }
    return Some(elements);
}

/// check to make sure elements are ordered alphabetically
/// Actually check Hill's system that puts 'C' followed by 'H' first if 'C' is present
#[allow(clippy::op_ref)]
#[allow(clippy::manual_contains)]
fn is_alphabetical(elements: &[NameStr<'_>]) -> bool {
    assert!(elements.len() > 1);   // already handled
    // debug!("is_alphabetical: {:?}", elements);
    let mut elements = elements;
    if elements[1..].iter().any(|e| *e == "C") {  // "C" must be first if present
        return false;
    }
    if elements[0] == "C" {
        elements = if elements[1]=="H" {&elements[2..]} else {&elements[1..]};
    }
    return elements.len() < 2 || elements.windows(2).all(|pair| as_str!(pair[0]) < as_str!(pair[1]));
}

fn is_ordered_by_electronegativity(elements: &[NameStr<'_>]) -> bool {
    // HPO_4^2 (Mono-hydrogen phosphate) doesn't fit this pattern, nor does HCO_3^- (Hydrogen carbonate) and some others
    // FIX: drop "H" from the ordering??
    assert!(elements.len() > 1);   // already handled
    return elements.windows(2).all(|pair| {
        chemical_electronegativity(as_str!(pair[0])).unwrap() < chemical_electronegativity(as_str!(pair[1])).unwrap()
    });
}


/// Returns the likelihood that the arg is an adorned chem formula
/// Adornments are:
///   superscripts with +/- and optionally a number (charge)
///   +/- over the formula (charge)
///  numeric subscripts (e.g. H_2)
/// In addition to chemical elements, we include nuclear decay since there is a lot of overlap in notation
/// The nuclear decay notation is mostly taken from https://tinyurl.com/2f6b8e3a
/// Basically it is a chemical element or 'e', 'p', 'n', 'α', 'β', or 'γ' with pre-sub/superscript
/// There is also an instance with a charge on the referenced page, so we allow that also.
/// 
/// Note: https://tinyurl.com/ysmr8cw2 says "++"/"--", etc., is sometimes used in a superscript particle physics instead of a "2"
/// 
/// Note:  msubsup cleaning for an empty script hasn't happened and we consider an empty script a sign of attempting to vertically align sub/superscripts
///
/// Note: 'mathml' is not necessarily canonicalized   
pub fn likely_adorned_chem_formula(mathml: Element) -> i32 {
    let likelihood = likely_adorned_chem_formula_with_base(mathml, None);
    remove_chem_table_scanned_marks(mathml);
    return likelihood;
}

/// Same as `likely_adorned_chem_formula`, but `base_likelihood` is the base's `likely_chem_formula` score
///   if the caller has already computed it (it isn't used if the base is regrouped, as that can change the score)
fn likely_adorned_chem_formula_with_base(mathml: Element, base_likelihood: Option<i32>) -> i32 {
    if !matches!(as_str!(name(mathml)), "msub" | "msup" | "msubsup" | "mmultiscripts" | "mover") {
        return NOT_CHEMISTRY;
    }
    // some simple sanity checks on the scripts...
    let tag_name = name(mathml);
    let children = mathml.children();
    let mut likelihood = 0;
    let mut is_empty_subscript = false;
    // debug!("likely_adorned_chem_formula:\n{}", mml_to_string(mathml));
    if tag_name == "msub" || tag_name == "msubsup" {
        // subscripts should be just a number, although they could be 'n' or '2n' or other exprs.
        let subscript = as_element(children[1]);
        is_empty_subscript = name(subscript) == "mtext" && as_text(subscript).trim().is_empty();
        if !is_empty_subscript {
            likelihood += likely_chem_subscript(subscript);
        }
    }

    let mut empty_superscript = false;
    if tag_name == "msup" || tag_name == "msubsup" {
        // debug!("likely_adorned_chem_formula: mathml\n{}", mml_to_string(mathml));
        let superscript = as_element(children[if tag_name == "msup" {1} else {2}]);
        empty_superscript = name(superscript) == "mtext" && as_text(superscript).trim().is_empty();
        if !empty_superscript {
            likelihood += likely_chem_superscript(superscript);
        }
    }
    if tag_name == "mover" && has_oxidation_state_in_overscript(mathml) {
        likelihood += likely_chem_oxidation_state(mathml);
    } else if tag_name == "mover" {
        if !has_charge_in_overscript(mathml) {
            return NOT_CHEMISTRY;
        }
        let charge = as_element(children[1]);
        let base = as_element(children[0]);
        if is_overbar(charge) && matches!(as_str!(name(base)), "mi" | "mtext") &&
           (as_text(base).len() == 1 || base.attribute(MERGED_TOKEN).is_some()) {
            // This is more often a mean, a complement, etc., than a charge, so it says nothing about whether this is chemistry.
            // The same is true for two letters that were merged ("N" and "a" with a bar over both).
            return 0;
        }
        likelihood += if is_overbar(charge) {1} else {likely_chem_superscript(charge)};     // the same as a charge in a superscript
    }
    if tag_name == "msubsup" && (is_empty_subscript || empty_superscript) {
        likelihood += 1; // might be trying to vertically align scripts as in done in chemistry
    }

    if tag_name == "mmultiscripts" {
        // prescripts are normally positive integers (mass number and/or atomic number), chem 2.5.1 allows for a superscript for a Lewis dot
        // postscript should be a charge

        
        
        let (prescripts, postscripts) = if children.len() == 4 && name(as_element(children[1]))=="mprescripts" { // just prescripts
            (&children[2..4], &children[0..0]) // empty
        } else if children.len() == 6 && name(as_element(children[3]))=="mprescripts" {  // pre and postscripts
            (&children[4..6], &children[1..3]) // empty
        } else if children.len() == 3 || children.len() == 5 {   // just postscripts (simultaneous or offset)
            (&children[0..0], &children[1..])
        } else {
            return NOT_CHEMISTRY;
        };

        if !prescripts.is_empty() {
            let pre_subscript = as_element(prescripts[0]);
            let pre_subscript_name = name(pre_subscript);

            let pre_superscript = as_element(prescripts[1]);
            let pre_superscript_name = name(pre_superscript);


            let base = as_element(children[0]);
            if is_nuclear_particle(base, pre_subscript, pre_superscript) {
                return 100;     // very likely chemistry
            }
            let base_name = name(base);
            let atomic_number = if matches!(as_str!(base_name), "mi" | "mtext") &&
                                        let Some(atomic_number) = chemical_element_atomic_number(as_str!(as_text(base))) {
                        atomic_number
                    } else {
                        return NOT_CHEMISTRY;
                    };
            if pre_superscript_name == "mo" {
                // Lewis dot prescript case
                if pre_subscript_name != "none" {
                    return NOT_CHEMISTRY;
                }
                likelihood += likely_chem_superscript(pre_superscript);
            } else if pre_superscript_name == "mn" { // must have a pre-superscript (neutrons + protons)
                if let Ok(mass) = as_text(pre_superscript).parse::<u32>() {
                    // "drip line" is 1.5 * mass < 3.5 * mass -- it is possible to outside of this range, but VERY unlikely
                    // to avoid floating point, we multiply by 2 and compare to 3 and 7
                    if 3*atomic_number < 2*mass && 2*mass < 7*atomic_number {
                        likelihood += 3;
                    }
                }
                if pre_subscript_name == "mn"  && as_text(pre_subscript) == atomic_number.to_string() {
                        likelihood = CHEMISTRY_THRESHOLD;
                }
            } else if pre_superscript_name == "none" && has_atomic_number(mathml) {
                likelihood = CHEMISTRY_THRESHOLD;
            } else {
                return NOT_CHEMISTRY;
            }
        }

        if !postscripts.is_empty() {
            let mut i = 0;
            while i < postscripts.len() {
                let sub = as_element(postscripts[i]);
                // debug!("sub: {}", mml_to_string(sub));
                if name(sub) != "none" {
                    likelihood += likely_chem_subscript(sub);
                } 
                let sup = as_element(postscripts[i+1]);
                if name(sup) != "none" {
                    // debug!("sup: {}", mml_to_string(sub));
                    likelihood += likely_chem_superscript(sup);
                }
                i += 2;
            }
        }
    }

    let base = as_element(children[0]);
    let base_name = name(base);
    if base_name == "mi" || base_name == "mtext" {
        likelihood += likely_chem_element(base);
    } else if base_name == "mrow" {
        // debug!("mrow addition:\n{}", mml_to_string(base));
        // a safe minor canonicalization that allows "short_form" calculations if appropriate
        if (IsBracketed::is_bracketed(base, "(", ")", false, false) ||
            IsBracketed::is_bracketed(base, "[", "]", false, false)) &&
           base.children().len() > 3 {
            let inner_mrow = create_mathml_element(&base.document(), "mrow");
            inner_mrow.set_attribute_value(CHANGED_ATTR, ADDED_ATTR_VALUE);
            let mut children = base.children();
            let inside_of_parens = children.drain(1..children.len()-1);
            inner_mrow.append_children(inside_of_parens);
            base.replace_children(vec![children[0], ChildOfElement::Element(inner_mrow), children[children.len()-1]]);
            likelihood += likely_chem_formula(base);    // the regrouping can change the score, so score it again
        } else {
            likelihood += base_likelihood.unwrap_or_else(|| likely_chem_formula(base));
        }
    } else {
        likelihood += base_likelihood.unwrap_or_else(|| likely_chem_formula(base));
    }
    
    // Only mark states if the callers will mark 'mathml' as MAYBE_CHEMISTRY. If it turns out not to be chemistry, both marks are removed.
    // Otherwise, nothing would remove the mark (e.g., the "s" in "x_s^2" isn't a state).
    if likelihood >= 0 && matches!(as_str!(tag_name), "msub" | "msubsup" | "mmultiscripts") {
        // (post)subscripts are the odd children; "mprescripts" is also an odd child
        for subscript in children[1..].iter().step_by(2).map(|&child| as_element(child)).take_while(|&child| name(child) != "mprescripts") {
            mark_chem_state(subscript);
        }
    }

    // debug!("returning from likely_adorned_chem_formula: likelihood={}, mathml\n{}", likelihood, mml_to_string(mathml));
    return likelihood;

    /// If `subscript` is a state (with or without parentheses), mark the leaf with the state
    fn mark_chem_state(subscript: Element) {
        if name(subscript) == "mi" {
            if is_state_abbreviation(as_str!(as_text(subscript))) {
                subscript.set_attribute_value(CHEM_STATE, "true");
            }
        } else if name(subscript) == "mrow" && subscript.children().len() == 3 &&
                  IsBracketed::is_bracketed(subscript, "(", ")", false, true) {
            mark_chem_state(as_element(subscript.children()[1]));
        }
    }
}

/// Returns true for a particle in a nuclear reaction with its charge and mass number before it: "¹₀n", "¹₁p", "⁰₋₁e", "⁰₋₁β", "⁴₂α", "⁰₀γ"
fn is_nuclear_particle(base: Element, charge: Element, mass_number: Element) -> bool {
    return matches!((text_of(base).as_str(), text_of(charge).replace('\u{2212}', "-").as_str(), text_of(mass_number).as_str()),
                    ("n", "0", "1") | ("p", "1", "1") | ("e" | "β", "-1" | "1" | "+1", "0") | ("α", "2", "4") | ("γ", "0", "0"));
}

/// Returns true if `mathml` is an element with its atomic number before it (e.g., "₁₁Na"). It can also have a mass number.
/// A particle such as "¹₀n" is treated the same way.
/// The number has to be the right one for the element.
/// "₆C₂" and "₁₅P₂" are the number of combinations and permutations, so an element with one letter can't also have a subscript.
fn has_atomic_number(mathml: Element) -> bool {
    if name(mathml) != "mmultiscripts" {
        return false;
    }
    let children = mathml.children();
    let base = as_element(children[0]);
    if !matches!(as_str!(name(base)), "mi" | "mtext") {
        return false;
    }
    let i_prescripts = children.iter().position(|&child| name(as_element(child)) == "mprescripts");
    let Some(i_prescripts) = i_prescripts else {
        return false;
    };
    if children.len() != i_prescripts + 3 {
        return false;
    }
    let pre_subscript = as_element(children[i_prescripts + 1]);
    let pre_superscript = as_element(children[i_prescripts + 2]);
    let symbol = as_text(base);
    return is_nuclear_particle(base, pre_subscript, pre_superscript) ||
           (name(pre_subscript) == "mn" && matches!(as_str!(name(pre_superscript)), "none" | "mn") &&
            chemical_element_atomic_number(as_str!(symbol)).is_some_and(|number| as_text(pre_subscript) == number.to_string()) &&
            (symbol.len() > 1 || i_prescripts == 1 || name(as_element(children[1])) == "none"));
}

/// useful function to see if the str is a single char matching the predicate
fn is_single_char_matching(leaf_text: &str, pred: impl Fn(char) -> bool) -> bool {
    let mut chars = leaf_text.chars();
    if let Some(ch) = chars.next() && chars.next().is_none() {
        return pred(ch);
    }
    return false;
}

/// Returns true for a character that is used for a single bond, a minus sign, or a negative charge.
/// Canonicalization only changes "−" (U+2212) to "-". Many books and web pages use a longer line for a bond: IUPAC recommends an en dash,
/// and the Spanish braille guide for chemistry (ONCE B 6-1, 8.1.1) has U+2500.
fn is_dash(text: &str) -> bool {
    return is_single_char_matching(text, |ch| matches!(ch, '-' | '\u{2212}' | '\u{2010}'..='\u{2015}' | '\u{2500}'));
}

/// If `mo` is a bond or minus sign in a formula, change it to the character that the rules for speech and braille use ("-" or "=").
/// This should only be called after it is known that this is chemistry.
fn normalize_bond_char(mo: Element) {
    if mo.attribute(CHEM_FORMULA_OPERATOR).is_none() && mo.attribute(CHEMICAL_BOND).is_none() {
        return;
    }
    let text = as_text(mo);
    if text != "-" && is_dash(as_str!(text)) {
        mo.set_text("-");
    } else if text == "═" {
        mo.set_text("=");
    }
}

fn likely_chem_formula_operator(mathml: Element) -> i32 {
    // mostly from chenzhijin.com/en/article/Useful%20Unicode%20for%20Chemists (Arrows and Other)
    // also en.wikipedia.org/wiki/Chemical_formula#Condensed_formula
    #[derive(PartialEq, Eq)]
    enum BondType {DoubleBond, TripleBond}      // options for is_legal_bond()
    // "⋅" is used in GTM 16.2 and en.wikipedia.org/wiki/Cement_chemist_notation -- may want to add some similar chars
    static CHEM_FORMULA_OPERATORS: phf::Set<&str> = phf_set! {
        "⋅", ":", "=", "═", "∷", "≡", ":::", "≣", "::::", // bond symbols (also see is_dash())
        "⋮", // lewis dots, part of "⋮⋮" - triple bond (see Nemeth chem guide 2.5.4)
    };
    assert_eq!(name(mathml), "mo");
    let leaf_text = as_text(mathml);
    if is_dash(as_str!(leaf_text)) && is_before_electrons(mathml) {
        return -3;  // "Al - 3e⁻": a minus sign in an equation, not a bond
    }
    if (is_dash(as_str!(leaf_text)) || CHEM_FORMULA_OPERATORS.contains(as_str!(leaf_text))) &&
       (has_inherited_property(mathml, ":chemical-formula") ||
        ( !(leaf_text == "=" || leaf_text == "═" || leaf_text == "∷" ) || is_legal_bond(mathml, BondType::DoubleBond) )  &&
        ( !(leaf_text == "≡" || leaf_text == ":::" ) || is_legal_bond(mathml, BondType::TripleBond) )
       ) ||
       (matches!(as_str!(leaf_text), "∙" | "•") && is_chemistry_intent(mathml)) {     // other ways to write the dot for a radical or a hydrate
        mathml.set_attribute_value(MAYBE_CHEMISTRY, "1");
        mathml.set_attribute_value(CHEM_FORMULA_OPERATOR, "1");
        return 1;
    } else if is_single_char_matching(as_str!(leaf_text), is_chem_formula_ok) {
        return 0;  // not much info
    } else {
        return -3; // still a small chance;
    }

    fn is_chem_formula_ok(ch: char) -> bool {
        matches!(ch, '(' | ')' | '[' | ']' | '\u{2062}' | '\u{2063}')
    }

    /// Returns true if an electron ("e" with a minus sign as a superscript or over it) is next. It can have a number before it.
    /// This is called both before and after canonicalization adds the invisible times and an mrow for "3e⁻".
    fn is_before_electrons(mo: Element) -> bool {
        let following = mo.following_siblings().into_iter().map(as_element).collect::<Vec<Element>>();
        let product = match following.first() {
            Some(&next) if name(next) == "mrow" => mathml_element_children(next),
            _ => following,
        };
        let electron = product.into_iter()
            .find(|&child| !(name(child) == "mn" || (name(child) == "mo" && as_text(child) == "\u{2062}")));
        let Some(electron) = electron else {
            return false;
        };
        if !matches!(as_str!(name(electron)), "msup" | "mover") {
            return false;
        }
        let children = electron.children();
        let base = as_element(children[0]);
        return is_leaf(base) && as_text(base) == "e" && is_overbar(as_element(children[1]));
    }

    fn is_legal_bond(mathml: Element, bond_type: BondType) -> bool {
        let preceding = mathml.preceding_siblings();
        let following = mathml.following_siblings();
        if preceding.is_empty() || following.is_empty() {
            return false;
        }

        let mut preceding_element = as_element(preceding[preceding.len()-1]);
        // special check for CH_2 and CH -- double bond is really with C
        let is_after_hydrogen = match as_str!(name(preceding_element)) {
            "msub" => convert_to_short_form(preceding_element).unwrap_or_default() == "H_2",
            "mi" | "mtext" => as_text(preceding_element) == "H",
            _ => false,
        };
        if bond_type == BondType::DoubleBond && preceding.len() > 1 && is_after_hydrogen {
            preceding_element = as_element(preceding[preceding.len()-2]);
            if !is_leaf(preceding_element) || as_text(preceding_element) != "C" {
                return false;
            }
        } else if name(preceding_element) != "mi" && name(preceding_element) != "mtext" {
            return false;
        }
        let following_element = get_possible_embellished_node(as_element(following[0]));
        if name(following_element) != "mi" && name(following_element) != "mtext" {
            return false;
        }
        let preceding_text = as_str!(as_text(preceding_element));
        let following_text = as_str!(as_text(following_element));
        return match bond_type {
            BondType::DoubleBond => is_legal_double_bond(preceding_text, following_text),
            BondType::TripleBond => is_legal_triple_bond(preceding_text, following_text),
        };

        fn is_legal_double_bond(left: &str, right: &str) -> bool {
            // this is based on table in en.wikipedia.org/wiki/Double_bond#Types_of_double_bonds_between_atoms
            static DOUBLE_BOND_TO_SELF: phf::Set<&str> = phf_set! {
                "C", "O", "N", "S", "Si", "Ge", "Sn", "Pb"
            };
                // "C" => &["O", "N", "S"],
                // "O" => &["N", "S"],
            if left == right && DOUBLE_BOND_TO_SELF.contains(left) {
                return true;
            }
            return match left {
                "C" => right=="O" || right=="N" || right=="S",
                "O" => right=="N" || right=="S",
                "Si" => right=="C",
                _ => false,
            }
        }

        fn is_legal_triple_bond(left: &str, right: &str) -> bool {
            // According to https://tinyurl.com/rkynhwj3 (from physics.org)
            // triple bonds can be formed between any of B, C, N, and O
            // Apparently they can also be forced in other cases, but they are rare.
            // 'B' is from studiousguy.com/triple-bond-examples/
            return  (left == "B"  || left == "C"  || left == "N"  || left == "O") &&
                    (right == "B" || right == "C" || right == "N" || right == "O");
        }
    }
}

/// This assumes canonicalization of characters has happened
fn likely_chem_equation_operator(mathml: Element) -> i32 {

    let elem_name = name(mathml);
    if elem_name == "munder" || elem_name == "mover" || elem_name == "munderover" {
        let base = as_element(mathml.children()[0]);
        if name(base) == "mo" && is_single_char_matching(as_str!(as_text(base)), is_chem_equation_arrow) {
            base.set_attribute_value(MAYBE_CHEMISTRY, "1");
            base.set_attribute_value(CHEM_EQUATION_OPERATOR, "1");
            return 1;
        } else {
            return NOT_CHEMISTRY;
        }    
    }

    if name(mathml) == "mo" {
        let text = as_text(mathml);
        if is_single_char_matching(as_str!(text), is_chem_equation_operator) || is_single_char_matching(as_str!(text), is_chem_equation_arrow) {
            mathml.set_attribute_value(MAYBE_CHEMISTRY, "1");
            mathml.set_attribute_value(CHEM_EQUATION_OPERATOR, "1");
            return 1;
        } else if text == "\u{2062}" || text == "\u{2063}" {
            // FIX: the invisible operator between elements should be well-defined, but this likely needs work, so both accepted for now
            return 0;
        }
    }
    return -3;  // there is still a chance

    fn is_chem_equation_operator(ch: char) -> bool {
        matches!(ch, '+' | '=' | '-' | '·' | '℃' | '°' | '‡' | '∆' | '×' | '\u{2062}')
    }
}

fn is_equilibrium_constant(mut mathml: Element) -> bool {
    if name(mathml) == "msub" {
        mathml = as_element(mathml.children()[0]);
    }

    return name(mathml) == "mi" && as_text(mathml) == "K";
}

// Oxidation states range from -4 to 9 and are written with (a subset of) roman numerals.
// All instances seem to be upper case that I've seen.
static SMALL_UPPER_ROMAN_NUMERAL: Lazy<Regex> = lazy_regex!(r"^\s*^(IX|IV|V?I{0,3})\s*$");

/// Returns true for the abbreviation of a state of matter: solid, liquid, gas, or aqueous
/// ("ac" is the Spanish/Portuguese abbreviation for "aqueous" and "eau" is the French one)
fn is_state_abbreviation(text: &str) -> bool {
    return matches!(text, "s" | "l" | "g" | "aq" | "ac" | "eau");
}

/// If `text` is a state in parentheses such as "(aq)", return the state without the parentheses.
fn parenthesized_state(text: &str) -> Option<&str> {
    return text.trim().strip_prefix('(')?.strip_suffix(')').filter(|state| is_state_abbreviation(state));
}

/// If the subscript of `mathml` (an msub or msubsup) ends with a state, give the state the same structure that it has on the
///   baseline: mrow( "(" mi ")" ). The state stays in the subscript; only the contents of the subscript change.
/// Many Spanish and Portuguese publishers put the state in the subscript so that it visually clusters with the chemical formula
///   rather than colliding with the + or → operators.
/// The subscript can be just the state, or a number and the state (e.g., "4(aq)"). In the input, the state might be in
/// one leaf ("(aq)"), or its letters might be in separate leaves ("(" "a" "q" ")").
/// Nothing is changed if the base can't be chemistry. The base and the subscript should already be clean.
pub fn clean_state_in_subscript(mathml: Element) {
    if !matches!(as_str!(name(mathml)), "msub" | "msubsup") {
        return;
    }
    let children = mathml.children();
    let base = as_element(children[0]);
    let subscript = as_element(children[1]);
    let parts = if name(subscript) == "mrow" {mathml_element_children(subscript)} else {vec![subscript]};
    let (number, state_parts) = match parts.split_first() {
        Some((first, rest)) if name(*first) == "mn" && !rest.is_empty() => (Some(*first), rest),
        _ => (None, parts.as_slice()),
    };
    let Some(state_text) = find_state(state_parts) else {
        return;
    };
    // "(OH)" isn't grouped yet, so it isn't likely to be a formula, but its elements are marked
    if !has_maybe_chemistry(base) && likely_chem_formula(base) < 0 {
        return;
    }

    if name(subscript) != "mrow" {
        let mut new_children = children;
        new_children[1] = ChildOfElement::Element(new_state(subscript, &state_text));
        mathml.replace_children(new_children);
    } else if let Some(number) = number {
        if !(state_parts.len() == 1 && is_structured_state(state_parts[0])) {
            subscript.replace_children([number, new_state(subscript, &state_text)]);
        }
    } else if !is_structured_state(subscript) {
        subscript.replace_children(mathml_element_children(new_state(subscript, &state_text)));  // the subscript is the mrow for the state
    }
    return;

    /// If `parts` is a state in some form, return the state without its parentheses
    fn find_state(parts: &[Element]) -> Option<String> {
        if let [part] = parts {
            return match as_str!(name(*part)) {
                "mrow" => find_state(&mathml_element_children(*part)),
                "mi" | "mtext" if part.attribute("intent").is_none() =>
                    parenthesized_state(as_str!(as_text(*part))).map(|state| state.to_string()),
                _ => None,
            };
        }
        if parts.len() < 3 || parts.len() > 5 ||       // "eau" is the longest state
           !parts.iter().all(|&part| matches!(as_str!(name(part)), "mo" | "mi" | "mtext")) {
            return None;
        }
        let text = parts.iter().map(|&part| as_text(part).to_string()).collect::<String>();
        return parenthesized_state(&text).map(|state| state.to_string());
    }

    fn is_structured_state(mathml: Element) -> bool {
        return name(mathml) == "mrow" && mathml.children().len() == 3 && likely_chem_state(mathml) > 0;
    }

    fn new_state<'a>(mathml: Element<'a>, state: &str) -> Element<'a> {
        let doc = mathml.document();
        let mrow = create_mathml_element(&doc, "mrow");
        for (leaf_name, text) in [("mo", "("), ("mi", state), ("mo", ")")] {
            let leaf = create_mathml_element(&doc, leaf_name);
            leaf.set_text(text);
            mrow.append_child(leaf);
        }
        return mrow;
    }
}

/// look for "(s)", "(l)", "(g)", "(aq)", "(eau)" (could also use [...])
/// this might be called before canonicalization, but in clean_chemistry_mrow, we made sure "( xxx )" is grouped properly
pub fn likely_chem_state(mathml: Element) -> i32 {
    
    if IsBracketed::is_bracketed(mathml, "(", ")", false, false) ||
       IsBracketed::is_bracketed(mathml, "[", "]", false, false) {
        let contents = as_element(mathml.children()[1]);
        let contents_name = name(contents);
        if contents_name == "mi" || contents_name == "mtext" {
            let text = as_text(contents);
            if is_state_abbreviation(as_str!(text)) {
                return text.len() as i32 + 1;       // hack to count chars -- works because all are ASCII 
            };
        }
     }
     return NOT_CHEMISTRY;
}

/// Returns the likelihood that the arg is an element
pub fn likely_chem_element(mathml: Element) -> i32 {
    static NUCLEAR_SYMBOLS: [&str; 6] = ["e", "p", "n", "α", "β","γ"];

    assert!(name(mathml) == "mi" || name(mathml) == "mtext", "{} is not 'mi' or 'mtext'", name(mathml));
    let text = as_text(mathml);
    if as_text(mathml).trim().is_empty() {
        return 0;   // whitespace
    } else if is_chemical_element(mathml) {
        // single letter = 1; single letter with mathvarinat="normal" = 2; double = 3 -- all elements are ASCII
        return if text.len() == 1 {
            if mathml.attribute_value("mathvariant").as_deref().unwrap_or_default() == "normal" {2} else {1}
        } else {
            3
        };
    } else if NUCLEAR_SYMBOLS.contains(&as_str!(text)) {
        return 0;
        // not much special about them;
    } else {
        return NOT_CHEMISTRY;
    }
}

static SHORT_SINGLE_LETTER_ELEMENT_FORMULAE: phf::Set<&str> = phf_set! {
    // from en.wikipedia.org/wiki/Glossary_of_chemical_formulae (via chem_formula_from_wikipedia.py)
    "BF_3", "BI_3", "BN", "BP", "B_2F_4", "B_2H_6", "B_2O_3", "B_2S_3", "B_4C",
    "CB_4", "CF_4", "CH_2", "CH_4", "CO", "CO_2", "CO_3", "CS_2", "CW", "C_2F_4",
    "C_2H_4", "C_2H_6", "C_2U", "C_2Y", "C_3H_4", "C_3H_6", "C_3H_8", "C_4H_2",
    "C_4H_8", "C_4I_2", "C_6H_6", "C_6N_4", "C_7H_8", "C_8H_8", "DI", "D_2O",
    "FI", "FI_2", "FK", "FN", "FO", "FO_2", "FP", "FS", "FW", "FY", "F_2",
    "F_2N", "F_2O", "F_2O_2", "F_2P", "F_2S", "F_2S_2", "F_2W", "F_2Y", "F_3B",
    "F_3P", "F_3S", "F_3W", "F_3Y", "F_4B_2", "F_4C", "F_4C_2", "F_4N_2",
    "F_4S", "F_4U", "F_4W", "F_5I", "F_5P", "F_5S", "F_5U", "F_5W", "F_6S",
    "F_6W", "F_7I", "HF", "HI", "HK", "HN_3", "H_2", "H_2C", "H_2C_2", "H_2C_4",
    "H_2O", "H_2O_2", "H_2S", "H_3N", "H_3P", "H_4C", "H_4C_2", "H_4C_3",
    "H_4N_2", "H_4N_4", "H_6B_2", "H_6C_2", "H_6C_3", "H_6C_6", "H_8C_3",
    "H_8C_7", "H_8C_8", "ID", "IF", "IF_5", "IF_7", "IH", "IK", "IO_3", "I_2",
    "I_2F", "I_2O_5", "I_2W", "I_3B", "I_3N", "I_3U", "I_3V", "I_4P_2", "I_4W",
    "KH", "KI", "K_2F_2", "K_2O", "K_2O_2", "K_2S", "NB", "NF", "NF_2", "NF_3",
    "NI_3", "NO", "NO_2", "NU", "NV", "N_2", "N_2F_4", "N_2H_2", "N_2H_4",
    "N_2O_3", "N_2O_4", "N_2O_5", "N_3H", "N_4C_6", "N_4H_4", "N_5P_3", "O",
    "OD_2", "OF", "OF_2", "OH_2", "OK_2", "ON", "ON_2", "OT_2", "O_2", "O_2C",
    "O_2F_2", "O_2H_2", "O_2K_2", "O_2N", "O_2S", "O_2U", "O_2W", "O_3",
    "O_3C", "O_3I", "O_3N_2", "O_3S", "O_3U", "O_3V_2", "O_3W", "O_3Y_2",
    "O_5I_2", "O_5N_2", "O_5P_2", "O_5V_2", "O_8U_3", "PB", "PF", "PF_2", "PF_3",
    "PH_3", "PY", "P_2F_4", "P_2I_4", "P_2O_5", "P_2S_3", "P_3N_5", "SF", "SF_2",
    "SF_4", "SF_5", "SF_6", "SH_2", "SK_2", "SO_2", "SO_3", "S_2C", "S_2F_2",
    "S_2W", "S_3B_2", "S_3P_2", "S_3W", "S_3Y_2", "T_2O", "UC_2", "UF_4", "UF_5",
    "UI_3", "UN", "UO_2", "UO_3", "US_2", "U_3O_8", "VI_3", "VN", "V_2O_3",
    "WC", "WF", "WF_2", "WF_3", "WF_4", "WF_5", "WF_6", "WI_2", "WI_4", "WO_2",
    "WS_2", "WS_3", "YB_6", "YC_2", "YF", "YF_2", "YF_3", "YP", "Y_2O_3",

    // from en.wikipedia.org/wiki/Ion#Common_ions (via chem_formula_from_wikipedia.py)
    "CH_3COO^−", "CN^−", "CO_3^2−", "C^−", "C_2O_4^2−", "F^−", "HCOO^−", 
    "HPO_4^2−", "HSO_3^−", "HSO_4^−", "H^+", "H^−", "H_2PO_4^−", "H_3O^+", "I^−", 
    "NH_4^+", "NO_2^−", "NO_3^−", "N^3−", "N_3^−", "OH^−", "O^2−", "O_2^2−", 
    "PO_4^3−", "P^3−", "SO_3^2−", "SO_4^2−", "S^2−", "S_2O_3^2−",

    // from gchem.cm.utexas.edu/canvas.php?target=bonding/ionic/polyatomic-ions.html
    "PO_3^3−", "IO_3^−",

    // others
    "CH_3", /* methyl */
    "NH_3",  // ammonium
};

/// Returns true if the formula is composed of 1 or 2 single letter elements and it matches a known compound/ion
/// This might be called (via likely_adorned_chem_formula) unparsed
fn is_short_formula(mrow: Element) -> bool {
    assert_eq!(name(mrow), "mrow");
    let children = mrow.children();
    let n_children = children.len();
    if n_children == 0 || n_children > 3 {
        return false;
    }
    if n_children == 3 {
        // the middle child must be an operator between the elements; a bracket isn't one ("P(Y = 1)" isn't "PY")
        let operator = as_element(children[1]);
        if name(operator) != "mo" || matches!(as_str!(as_text(operator)), "(" | ")" | "[" | "]") {
            return false;
        }
    }

    let first_element = convert_to_short_form( as_element(children[0]) );
    if n_children == 1 {
        return first_element.is_ok();
    }
    let second_element = convert_to_short_form( as_element(children[if n_children == 2 {1} else {2}]) );
    return match (first_element, second_element) {
        (Ok(first), Ok(second)) => {
            let short_form = first + second.as_str();
            // debug!("short_form: {}", short_form);
            return SHORT_SINGLE_LETTER_ELEMENT_FORMULAE.contains(&short_form);
        },
        _ => false,
    }
}

fn convert_to_short_form(mathml: Element) -> Result<String> {
    let mathml_name = as_str!(name(mathml));
    return match mathml_name {
        "mi" | "mtext" | "mn" | "mo" => Ok( as_text(mathml).to_string() ),
        "none" => Ok( "".to_string() ),
        "msub" | "msup" | "msubsup" | "mmultiscripts"=> {
            let is_mmultiscripts = mathml_name == "mmultiscripts";
            let children = mathml.children();
            let mut result = convert_to_short_form(as_element(children[0]))?;
            if is_mmultiscripts && children.len() != 3 {
                bail!("mmultiscripts found with {} children -- not part of chemical formula", children.len());
            }
            if mathml_name == "msub" || mathml_name == "msubsup" || (is_mmultiscripts && name(as_element(children[1])) != "none") {
                result += "_";
                result += &convert_to_short_form(as_element(children[1]))?;
            }
            if mathml_name == "msup" || mathml_name == "msubsup" || (is_mmultiscripts && name(as_element(children[2])) != "none") {
                result += "^";
                result += &convert_to_short_form(as_element(children[if mathml_name=="msup" {1} else {2}]))?;
            }
            Ok( result )
        },
        "mrow" => {
            // the only time this is valid is if the superscript is something like "+" or "2+", so we do a few checks and short circuit false now
            let mrow_children = mathml.children();
            if mrow_children.len() == 1 || mrow_children.len() == 2 {
                let mut result = convert_to_short_form(as_element(mrow_children[0]))?;
                if mrow_children.len() == 2 {
                    result += &convert_to_short_form(as_element(mrow_children[1]))?;
                }
                return Ok(result)
            } else {
                bail!("mrow found with {} children -- not part of chemical formula", mrow_children.len());
            }
        }
        _ => bail!("{} found -- not part of chemical formula", mathml_name),
    }
}

// These MathCAT-specific abbreviations are commonly used in chemical formulae, but are not
// elements. Ac is deliberately absent: it is the real element actinium, even when authors use
// the same spelling for acetyl. X represents an unknown element in MathCAT's chemistry heuristic.
static CHEMICAL_ABBREVIATIONS: phf::Set<&str> = phf_set! {
    "Me", "Et", "R", "Ph", "X"
};

fn periodic_element(symbol: &str) -> Option<PeriodicElement> {
    symbol.parse().ok()
}

fn is_known_chemical_symbol(symbol: &str) -> bool {
    periodic_element(symbol).is_some() || CHEMICAL_ABBREVIATIONS.contains(symbol)
}

fn chemical_element_atomic_number(symbol: &str) -> Option<u32> {
    periodic_element(symbol).map(|e| u32::from(e.atomic_number()))
}

fn chemical_electronegativity(symbol: &str) -> Option<f64> {
    if CHEMICAL_ABBREVIATIONS.contains(symbol) {
        return Some(0.0);
    }

    // MathCAT historically assigned a value to every real element. Keep that coverage for
    // elements whose Pauling electronegativity has not been measured by sorting them at zero.
    periodic_element(symbol).map(|e| e.pauling_electronegativity().unwrap_or(0.0))
}

/// True when `s` is an element symbol (H, Cl, Uue-style names in the table).
#[cfg(any(feature = "from-braille-nemeth", feature = "from-braille-ueb"))]
pub(crate) fn is_element_symbol(s: &str) -> bool {
    return is_known_chemical_symbol(s);
}

pub fn is_chemical_element(node: Element) -> bool {
	// FIX: allow name to be in an mrow (e.g., <mi>N</mi><mi>a</mi>
	let name = name(node);
	if name != "mi" && name != "mtext" {
		return false;
	}

	let text = as_text(node);
	return is_known_chemical_symbol(as_str!(text)) ||
           has_intent(node, ":chemical-element") ||
           has_inherited_property(node, ":chemical-formula");
}


#[cfg(test)]
mod chem_tests {


#[allow(unused_imports)]
	use super::super::init_logger;
	use crate::errors::{bail, Result};
	use super::super::are_strs_canonically_equal_result;
    use crate::interface::{get_element, init_panic_handler, report_any_panic, trim_element};
    use sxd_document_no_unsafe::parser;
    use std::panic::{catch_unwind, AssertUnwindSafe};
    use super::*;

    fn chem_test<F>(f: F) -> Result<()>
    where
        F: FnOnce() -> Result<()> + std::panic::UnwindSafe, {
        init_panic_handler();
        let result = catch_unwind(AssertUnwindSafe(f));
        return report_any_panic(result);
    }

    fn with_parsed_mrow<F, R>(test: &str, f: F) -> Result<R>
    where
        F: FnOnce(Element) -> Result<R>, {
        let wrapped;
        let math_str = if test.starts_with("<math") {
            test
        } else {
            wrapped = format!("<math>{}</math>", test);
            &wrapped
        };
        let new_package = parser::parse(math_str)
            .map_err(|e| anyhow::anyhow!("Invalid MathML input:\n{math_str}\nError is: {e}"))?;
        let mut mathml = get_element(&new_package);
        trim_element(mathml, false);
        mathml = as_element(mathml.children()[0]);
        return f(mathml);
    }

    fn collect_elements_or_err<'a>(mrow: Element<'a>, test: &str) -> Result<Vec<NameStr<'a>>> {
        collect_elements(mrow).ok_or_else(|| {
            anyhow::anyhow!("collect_elements returned None for test input:\n{test}")
        })
    }

    fn assert_chem_elements(test: &str, expected: bool, check: impl Fn(&[NameStr<'_>]) -> bool) -> Result<()> {
        let actual = with_parsed_mrow(test, |mrow| {
            let elements = collect_elements_or_err(mrow, test)?;
            return Ok(check(&elements));
        })?;
        if actual != expected {
            bail!("chemistry check failed for:\n{test}\nexpected: {expected}, got: {actual}");
        }
        return Ok( () );
    }

    fn assert_chem_elements_on_child(
        test: &str,
        child_index: usize,
        expected: bool,
        check: impl Fn(&[NameStr<'_>]) -> bool,
    ) -> Result<()> {
        let actual = with_parsed_mrow(test, |mrow| {
            let child = as_element(mrow.children()[child_index]);
            let elements = collect_elements_or_err(child, test)?;
            return Ok(check(&elements));
        })?;
        if actual != expected {
            bail!("chemistry check failed for:\n{test}\nexpected: {expected}, got: {actual}");
        }
        return Ok( () );
    }

    fn assert_chem_property(test: &str, expected: bool, check: impl Fn(Element) -> bool) -> Result<()> {
        let actual = with_parsed_mrow(test, |mrow| Ok(check(mrow)))?;
        if actual != expected {
            bail!("chemistry check failed for:\n{test}\nexpected: {expected}, got: {actual}");
        }
        return Ok( () );
    }

    #[test]
    fn test_periodic_element_lookups() {
        // Representative symbols retain their old validity and atomic-number results.
        assert_eq!(chemical_element_atomic_number("H"), Some(1));
        assert_eq!(chemical_element_atomic_number("Fe"), Some(26));
        assert_eq!(chemical_element_atomic_number("Og"), Some(118));
        assert!(is_known_chemical_symbol("H"));
        assert!(is_known_chemical_symbol("Fe"));
        assert!(is_known_chemical_symbol("Og"));
        assert!(!is_known_chemical_symbol("fe"));
        assert!(!is_known_chemical_symbol("Zz"));
    }

    #[test]
    fn test_chemical_abbreviations_are_not_periodic_elements() {
        // MathCAT abbreviations remain valid chemistry tokens without acquiring element data.
        for abbreviation in ["Me", "Et", "Ph", "R", "X"] {
            assert!(is_known_chemical_symbol(abbreviation));
            assert!(periodic_element(abbreviation).is_none());
            assert_eq!(chemical_element_atomic_number(abbreviation), None);
            assert_eq!(chemical_electronegativity(abbreviation), Some(0.0));
        }

        // Ac remains actinium; its alternate use as acetyl does not shadow the real element.
        assert!(!CHEMICAL_ABBREVIATIONS.contains("Ac"));
        assert_eq!(chemical_element_atomic_number("Ac"), Some(89));
    }

    #[test]
    fn test_noble_element() -> Result<()> {
        return chem_test(|| {
        // mathml test strings need to be canonical MathML since we aren't testing canonicalize()
        let test = "<mrow> <mi>Na</mi> <mo>&#x2063;</mo> <mi>Cl</mi> </mrow>";
        assert_chem_elements(test, false, has_noble_element)?;
        let test = "<mrow> <mi>Ar</mi> <mo>&#x2063;</mo> <mi>Cl</mi> </mrow>";
        assert_chem_elements(test, true, has_noble_element)?;
        let test = "<mrow> <mi>Ne</mi> </mrow>";
        assert_chem_elements(test, true, has_noble_element)?;
        return Ok( () );
        });
    }

    #[test]
    fn test_alphabetical_order() -> Result<()> {
        return chem_test(|| {
        // mathml test strings need to be canonical MathML since we aren't testing canonicalize()
        let test = r#"<mrow>  
            <msub><mi>C</mi><mn>6</mn></msub><mo>&#x2063;</mo> 
            <msub><mi>H</mi><mn>14</mn></msub>
             </mrow>"#;
        assert_chem_elements(test, true, is_alphabetical)?;
        let test = r#"<mrow>  
             <msub><mi>C</mi><mn>6</mn></msub><mo>&#x2063;</mo> 
             <msub><mi>H</mi><mn>12</mn></msub><mo>&#x2063;</mo>
             <msub><mi>O</mi><mn>6</mn></msub>
              </mrow>"#;
        assert_chem_elements(test, true, is_alphabetical)?;
        let test = "<mrow> <mi>B</mi> <mo>&#x2063;</mo> <mi>C</mi> <mo>&#x2063;</mo> <mi>O</mi></mrow>"; // "C" should be first
        assert_chem_elements(test, false, is_alphabetical)?;
        let test = "<mrow> <mi>P</mi> <mo>&#x2063;</mo> <mi>B</mi> <mo>&#x2063;</mo> <mi>O</mi></mrow>"; // not alphabetical
        assert_chem_elements(test, false, is_alphabetical)?;
        return Ok( () );
        });
    }

    #[test]
    fn test_is_structural() -> Result<()> {
        return chem_test(|| {
        // mathml test strings need to be canonical MathML since we aren't testing canonicalize()
        let test = r#"<mrow>  
            <msub><mi>C</mi><mn>6</mn></msub><mo>&#x2063;</mo> 
            <msub><mi>H</mi><mn>14</mn></msub>
             </mrow>"#;
        assert_chem_elements(test, false, is_structural)?;
        let test = "<mrow> <mi>B</mi> <mo>&#x2063;</mo> <mi>C</mi> <mo>&#x2063;</mo> <mi>O</mi></mrow>";
        assert_chem_elements(test, false, is_structural)?;
        let test = "<mrow> <mi>H</mi> <mo>&#x2063;</mo> <mi>O</mi> <mo>&#x2063;</mo> <mi>H</mi></mrow>";
        assert_chem_elements(test, true, is_structural)?;
        let test = "<mrow data-chem-formula='9'>
                <mmultiscripts data-chem-formula='1'>
                <mi mathvariant='normal' data-chem-element='1'>H</mi>
                <mn>2</mn>
                <none></none>
                </mmultiscripts>
                <mo data-changed='added'>&#x2063;</mo>
                <mi mathvariant='normal' data-chem-element='1'>C</mi>
                <mo data-chemical-bond='true' data-chem-formula-op='1'>=</mo>
                <mi mathvariant='normal' data-chem-element='1'>C</mi>
                <mo data-changed='added'>&#x2063;</mo>
                <mmultiscripts data-chem-formula='1'>
                <mi mathvariant='normal' data-chem-element='1'>H</mi>
                <mn>2</mn>
                <none></none>
                </mmultiscripts>
            </mrow>";
        assert_chem_elements(test, true, is_structural)?;
        return Ok( () );
        });
    }


    #[test]
    fn test_electronegativity_order() -> Result<()> {
        return chem_test(|| {
        // mathml test strings need to be canonical MathML since we aren't testing canonicalize()
        let test = r#"<mrow>  
            <mi>N</mi><mo>&#x2063;</mo> 
            <msub><mi>H</mi><mn>3</mn></msub>
             </mrow>"#;
        assert_chem_elements(test, false, is_ordered_by_electronegativity)?;
        let test = r#"<mrow>  
            <mi>O</mi><mo>&#x2063;</mo> 
            <msub><mi>F</mi><mn>2</mn></msub>
             </mrow>"#;
        assert_chem_elements(test, true, is_ordered_by_electronegativity)?;
        let test = r#"<mrow>  
            <msub><mi>Rb</mi><mn>15</mn></msub><mo>&#x2063;</mo> 
            <msub><mi>Hg</mi><mn>16</mn></msub>
             </mrow>"#;
        assert_chem_elements(test, true, is_ordered_by_electronegativity)?;
        let test = r#" 
            <mrow><msup>
                <mo>[</mo>
                    <mi>Si</mi><mo>&#x2063;</mo> 
                    <msub><mi>As</mi><mn>4</mn></msub>
                <mo>]</mo>
                <mrow><mn>8</mn><mo>-</mo></mrow>
            </msup></mrow>"#;
        assert_chem_elements_on_child(test, 0, true, is_ordered_by_electronegativity)?;
        let test = r#"<mrow>  
                <mi>Si</mi><mo>&#x2063;</mo> 
                <msub><mi>H</mi><mn>2</mn></msub>
                <mi>Br</mi><mo>&#x2063;</mo> 
                <mi>Cl</mi>
                </mrow>"#;
        assert_chem_elements(test, true, is_ordered_by_electronegativity)?;
        return Ok( () );
        });
    }

    #[test]
    fn test_order() -> Result<()> {
        return chem_test(|| {
        let test = r#"<mrow>  
            <msub><mi>C</mi><mn>2</mn></msub><mo>&#x2063;</mo> 
            <msub><mi>H</mi><mn>4</mn></msub><mo>&#x2063;</mo>
            <msub><mrow> <mo>(</mo><mi>N</mi> <mo>&#x2063;</mo> <msub> <mi>H</mi> <mn>2</mn> </msub><mo>)</mo> </mrow><mn>2</mn></msub>
             </mrow>"#;
        assert_chem_property(test, true, is_order_ok)?;
        let test = r#"<mrow>
            <mi>Fe</mi><mo>&#x2063;</mo> 
            <mi>O</mi><mo>&#x2063;</mo> 
            <mrow> <mo>(</mo><mrow><mi>O</mi> <mo>&#x2063;</mo><mi>H</mi> </mrow><mo>)</mo> </mrow>
             </mrow>"#;
        assert_chem_property(test, true, is_order_ok)?;
        let test = r#"<mrow>  // R-4.4.3.3 -- Chain compound doesn't fit rules but should be accepted
                <mi>Br</mi><mo>&#x2063;</mo> 
                <mi>S</mi><mo>&#x2063;</mo> 
                <mi>C</mi><mo>&#x2063;</mo> 
                <mi>N</mi>
                </mrow>"#;
        assert_chem_property(test, true, |mathml| likely_chem_formula(mathml) == 5)?;
        return Ok( () );
        });
    }

    /// A charge over an element or formula is scored the same as one in a superscript. Other things over an element, and a sign
    /// over something that isn't chemistry, are not chemistry.
    #[test]
    fn test_charge_in_overscript() -> Result<()> {
        return chem_test(|| {
        let single_plus = r#"<mover><mi>Na</mi><mo>+</mo></mover>"#;
        assert_chem_property(single_plus, true, |mathml| likely_chem_formula(mathml) == 4)?;
        let single_minus = r#"<mover><mi>Cl</mi><mo>-</mo></mover>"#;
        assert_chem_property(single_minus, true, |mathml| likely_chem_formula(mathml) == 4)?;
        let two_minuses = r#"<mover><mi>O</mi><mrow><mo>-</mo><mo>-</mo></mrow></mover>"#;
        assert_chem_property(two_minuses, true, |mathml| likely_chem_formula(mathml) == CHEMISTRY_THRESHOLD)?;
        let over_formula = r#"<mover><mrow><mi>N</mi><mo>&#x2063;</mo><msub><mi>H</mi><mn>4</mn></msub></mrow><mo>+</mo></mover>"#;
        assert_chem_property(over_formula, true, |mathml| likely_chem_formula(mathml) == 4)?;
        let superscript = r#"<msup><mrow><mi>N</mi><mo>&#x2063;</mo><msub><mi>H</mi><mn>4</mn></msub></mrow><mo>+</mo></msup>"#;
        assert_chem_property(superscript, true, |mathml| likely_chem_formula(mathml) == 4)?;     // same as over the formula

        let not_element = r#"<mover><mi>x</mi><mo>+</mo></mover>"#;
        assert_chem_property(not_element, true, |mathml| likely_chem_formula(mathml) < 0)?;
        let particle = r#"<mover><mi>n</mi><mo>¯</mo></mover>"#;
        assert_chem_property(particle, true, |mathml| likely_chem_formula(mathml) == NOT_CHEMISTRY)?;
        let mixed_signs = r#"<mover><mi>Fe</mi><mrow><mo>+</mo><mo>-</mo></mrow></mover>"#;
        assert_chem_property(mixed_signs, true, |mathml| likely_chem_formula(mathml) == NOT_CHEMISTRY)?;
        let arrow = r#"<mover><mo>→</mo><mo>+</mo></mover>"#;
        assert_chem_property(arrow, true, |mathml| likely_chem_formula(mathml) == NOT_CHEMISTRY)?;
        return Ok( () );
        });
    }

    /// An oxidation state over an element is chemistry. "0", "I", and "V" over a letter could be labels, so they don't add anything.
    #[test]
    fn test_oxidation_state_in_overscript() -> Result<()> {
        return chem_test(|| {
        let free_state = r#"<mover><mi>Zn</mi><mn>0</mn></mover>"#;
        assert_chem_property(free_state, true, |mathml| likely_chem_formula(mathml) == CHEMISTRY_THRESHOLD)?;
        let roman_numeral = r#"<mover><mi>S</mi><mi>IV</mi></mover>"#;
        assert_chem_property(roman_numeral, true, |mathml| likely_chem_formula(mathml) == CHEMISTRY_THRESHOLD)?;
        let negative = r#"<mover><msub><mi>O</mi><mn>2</mn></msub><mrow><mo>-</mo><mi>II</mi></mrow></mover>"#;
        assert_chem_property(negative, true, |mathml| likely_chem_formula(mathml) == CHEMISTRY_THRESHOLD)?;
        let ion = r#"<mover><msup><mi>Al</mi><mrow><mn>3</mn><mo>+</mo></mrow></msup><mi>III</mi></mover>"#;
        assert_chem_property(ion, true, |mathml| likely_chem_formula(mathml) == 10)?;
        let free_molecule = r#"<mover><msub><mi>N</mi><mn>2</mn></msub><mn>0</mn></mover>"#;
        assert_chem_property(free_molecule, true, |mathml| likely_chem_formula(mathml) == CHEMISTRY_THRESHOLD)?;

        let label = r#"<mover><mi>P</mi><mn>0</mn></mover>"#;
        assert_chem_property(label, true, |mathml| likely_chem_formula(mathml) == 1)?;     // the same as "P" by itself
        let not_element = r#"<mover><mi>x</mi><mi>II</mi></mover>"#;
        assert_chem_property(not_element, true, |mathml| likely_chem_formula(mathml) == NOT_CHEMISTRY)?;
        let not_state = r#"<mover><mi>Zn</mi><mn>2</mn></mover>"#;
        assert_chem_property(not_state, true, |mathml| likely_chem_formula(mathml) == NOT_CHEMISTRY)?;
        return Ok( () );
        });
    }

    /// An element with only its atomic number is chemistry if the number is the right one and it isn't a number of combinations, etc.
    #[test]
    fn test_atomic_number() -> Result<()> {
        return chem_test(|| {
        let sodium = r#"<mmultiscripts><mi>Na</mi><mprescripts/><mn>11</mn><none/></mmultiscripts>"#;
        assert_chem_property(sodium, true, |mathml| likely_chem_formula(mathml) >= CHEMISTRY_THRESHOLD)?;
        let potassium = r#"<mmultiscripts><mi>K</mi><mprescripts/><mn>19</mn><none/></mmultiscripts>"#;
        assert_chem_property(potassium, true, |mathml| likely_chem_formula(mathml) >= CHEMISTRY_THRESHOLD)?;

        let wrong_number = r#"<mmultiscripts><mi>Na</mi><mprescripts/><mn>12</mn><none/></mmultiscripts>"#;
        assert_chem_property(wrong_number, true, |mathml| likely_chem_formula(mathml) == NOT_CHEMISTRY)?;
        let combinations = r#"<mmultiscripts><mi>C</mi><mn>2</mn><none/><mprescripts/><mn>6</mn><none/></mmultiscripts>"#;
        assert_chem_property(combinations, true, |mathml| likely_chem_formula(mathml) == NOT_CHEMISTRY)?;
        return Ok( () );
        });
    }

    /// The number of atoms can have a variable in it if it looks like a formula. Otherwise, letters with subscripts are just variables.
    #[test]
    fn test_general_formula() -> Result<()> {
        return chem_test(|| {
        let hydrocarbon = r#"<mrow><msub><mi>C</mi><mi>n</mi></msub><mo>&#x2063;</mo><msub><mi>H</mi><mrow>
                <mrow><mn>2</mn><mo>&#x2062;</mo><mi>n</mi></mrow><mo>+</mo><mn>2</mn></mrow></msub></mrow>"#;
        assert_chem_property(hydrocarbon, true, |mathml| likely_chem_formula(mathml) >= CHEMISTRY_THRESHOLD)?;
        let borane = r#"<mrow><msub><mi>B</mi><mi>n</mi></msub><mo>&#x2063;</mo>
                <msub><mi>H</mi><mrow><mi>n</mi><mo>+</mo><mn>4</mn></mrow></msub></mrow>"#;
        assert_chem_property(borane, true, |mathml| likely_chem_formula(mathml) >= CHEMISTRY_THRESHOLD)?;
        let iron_oxide = r#"<mrow><msub><mi>Fe</mi><mi>x</mi></msub><mo>&#x2063;</mo><msub><mi>O</mi><mi>y</mi></msub></mrow>"#;
        assert_chem_property(iron_oxide, true, |mathml| likely_chem_formula(mathml) >= CHEMISTRY_THRESHOLD)?;
        let nitrogen_oxides = r#"<mrow><mi>N</mi><mo>&#x2063;</mo><msub><mi>O</mi><mi>x</mi></msub></mrow>"#;
        assert_chem_property(nitrogen_oxides, true, |mathml| likely_chem_formula(mathml) >= CHEMISTRY_THRESHOLD)?;

        let one_letter = r#"<msub><mi>C</mi><mi>n</mi></msub>"#;
        assert_chem_property(one_letter, true, |mathml| likely_chem_formula(mathml) < 0)?;
        let coefficients = r#"<mrow><msub><mi>P</mi><mi>n</mi></msub><mo>&#x2062;</mo><msub><mi>V</mi><mi>n</mi></msub></mrow>"#;
        assert_chem_property(coefficients, true, |mathml| likely_chem_formula(mathml) == NOT_CHEMISTRY)?;
        let heat_capacity = r#"<mrow><msub><mi>C</mi><mi>p</mi></msub><mo>&#x2062;</mo><msub><mi>H</mi><mi>m</mi></msub></mrow>"#;
        assert_chem_property(heat_capacity, true, |mathml| likely_chem_formula(mathml) == NOT_CHEMISTRY)?;
        let fluid_dynamics = r#"<mrow><msub><mi>Re</mi><mi>x</mi></msub><mo>&#x2062;</mo><mi>Pr</mi></mrow>"#;
        assert_chem_property(fluid_dynamics, true, |mathml| likely_chem_formula(mathml) < CHEMISTRY_THRESHOLD)?;
        return Ok( () );
        });
    }

    /// An overbar is a minus sign if it is over chemistry. Over a one-letter element, it doesn't say anything either way.
    /// Neighboring one-letter elements aren't a formula if one of them has something over it, and a bar over just letters
    /// is a line segment, etc.
    #[test]
    fn test_overbar_as_charge() -> Result<()> {
        return chem_test(|| {
        let element = r#"<mover><mi>Cl</mi><mo>¯</mo></mover>"#;
        assert_chem_property(element, true, |mathml| likely_chem_formula(mathml) == 4)?;
        let formula = r#"<mover><mrow><mi>N</mi><mo>&#x2063;</mo><msub><mi>O</mi><mn>3</mn></msub></mrow><mo>¯</mo></mover>"#;
        assert_chem_property(formula, true, |mathml| likely_chem_formula(mathml) > 0)?;
        let one_letter = r#"<mover><mi>F</mi><mo>¯</mo></mover>"#;
        assert_chem_property(one_letter, true, |mathml| likely_chem_formula(mathml) == 0)?;

        let neighbors = r#"<mrow><mover><mi>P</mi><mo>¯</mo></mover><mo>&#x2062;</mo><mover><mi>V</mi><mo>¯</mo></mover></mrow>"#;
        assert_chem_property(neighbors, true, |mathml| likely_chem_formula(mathml) == NOT_CHEMISTRY)?;
        let neighbors = r#"<mrow><msub><mi>P</mi><mn>1</mn></msub><mo>&#x2062;</mo><msub><mover><mi>V</mi><mo>-</mo></mover><mn>1</mn></msub></mrow>"#;
        assert_chem_property(neighbors, true, |mathml| likely_chem_formula(mathml) == NOT_CHEMISTRY)?;
        let line_segment = r#"<mover><mrow><mi>C</mi><mo>&#x2063;</mo><mi>O</mi></mrow><mo>¯</mo></mover>"#;
        assert_chem_property(line_segment, true, |mathml| likely_chem_formula(mathml) == NOT_CHEMISTRY)?;
        let one_letter_elements = r#"<mover><mrow><mi>P</mi><mo>&#x2062;</mo><mi>V</mi></mrow><mrow><mo>+</mo><mo>+</mo></mrow></mover>"#;
        assert_chem_property(one_letter_elements, true, |mathml| likely_chem_formula(mathml) == NOT_CHEMISTRY)?;
        let double_bar = r#"<mover><mover><mi>Cl</mi><mo>¯</mo></mover><mo>¯</mo></mover>"#;
        assert_chem_property(double_bar, true, |mathml| likely_chem_formula(mathml) == NOT_CHEMISTRY)?;
        return Ok( () );
        });
    }

    #[test]
    fn test_simple_double_bond() -> Result<()> {
        return chem_test(|| {
        let test1 = r#"<mrow><mi>C</mi><mo>=</mo><mi>C</mi></mrow>"#;
        assert_chem_property(test1, true, |mathml| likely_chem_formula(mathml) < CHEMISTRY_THRESHOLD)?; // just under threshold
        let test2 = r#"<mrow><mi>C</mi><mo>∷</mo><mi>O</mi></mrow>"#;
        assert_chem_property(test2, true, |mathml| likely_chem_formula(mathml) == CHEMISTRY_THRESHOLD)?;
        let test3 = r#"<mrow><mi>N</mi><mo>=</mo><mi>N</mi></mrow>"#;
        assert_chem_property(test3, true, |mathml| likely_chem_formula(mathml) < CHEMISTRY_THRESHOLD)?; // just under threshold
        let test4 = r#"<mrow><mi>Sn</mi><mo>=</mo><mi>Sn</mi></mrow>"#;
        assert_chem_property(test4, true, |mathml| likely_chem_formula(mathml) == 8)?;
        let test5 = r#"<mrow><mi>O</mi><mo>=</mo><mi>S</mi></mrow>"#;
        assert_chem_property(test5, true, |mathml| likely_chem_formula(mathml) < CHEMISTRY_THRESHOLD)?;  // just under threshold
        let test10 = r#"<mrow><mi>K</mi><mo>=</mo><mi>K</mi></mrow>"#;
        assert_chem_property(test10, true, |mathml| likely_chem_formula(mathml) == NOT_CHEMISTRY)?;
        let test11 = r#"<mrow><mi>C</mi><mo>=</mo><mi>K</mi></mrow>"#;
        assert_chem_property(test11, true, |mathml| likely_chem_formula(mathml) == NOT_CHEMISTRY)?;
        return Ok( () );
        });
    }

    #[test]
    fn test_double_bond() -> Result<()> {
        return chem_test(|| {
        let test1 = r#"<mrow><mi mathvariant='normal'>C</mi><msub><mi mathvariant='normal'>H</mi><mn>2</mn></msub><mo>=</mo><mi>C</mi></mrow>"#;
        assert_chem_property(test1, true, |mathml| likely_chem_formula(mathml) == 8)?;
        let test2 = r#"<mrow><mi mathvariant='normal'>C</mi><msub><mi mathvariant='normal'>H</mi><mn>2</mn></msub><mo>=</mo>
        <mi>C</mi><mi>H</mi><mi>R</mi></mrow>"#;
        assert_chem_property(test2, true, |mathml| likely_chem_formula(mathml) == 12)?;
        let test3 = r#"<mrow><msub><mi mathvariant='normal'>H</mi><mn>2</mn></msub><mi mathvariant='normal'>C</mi><mo>=</mo>
                <mi>C</mi><msub><mi mathvariant='normal'>H</mi><mn>2</mn></msub></mrow>"#;
        assert_chem_property(test3, true, |mathml| likely_chem_formula(mathml) == 11)?;
        let test4 = r#"<mrow><mi>H</mi><mo>-</mo><mi>N</mi><mo>=</mo><mi>N</mi><mo>-</mo><mi>H</mi></mrow>"#;
        assert_chem_property(test4, true, |mathml| likely_chem_formula(mathml) == 10)?;
        let test10 = r#"<mrow><mi mathvariant='normal'>C</mi><msub><mi mathvariant='normal'>H</mi><mn>3</mn></msub><mo>=</mo><mi>C</mi></mrow>"#;
        assert_chem_property(test10, true, |mathml| likely_chem_formula(mathml) == NOT_CHEMISTRY)?;
        return Ok( () );
        });
    }

    #[test]
    #[ignore]   // It would be good to say "not chemistry" for this, but there aren't rules for that at the moment
    fn test_water_bond() -> Result<()> {
        return chem_test(|| {
        let test11 = r#"<mrow><msub><mi mathvariant='normal'>H</mi><mn>2</mn></msub><mi mathvariant='normal'>O</mi><mo>=</mo><mi>O</mi></mrow>"#;
        assert_chem_property(test11, true, |mathml| likely_chem_formula(mathml) == 8)?;
        return Ok( () );
        });
    }


    #[test]
    fn test_triple_bond() -> Result<()> {
        return chem_test(|| {
        let test1 = r#"<mrow><mi>C</mi><mo>≡</mo><mi>C</mi></mrow>"#;
        assert_chem_property(test1, true, |mathml| likely_chem_formula(mathml) < CHEMISTRY_THRESHOLD)?;
        let test2 = r#"<mrow><mi>C</mi><mo>:::</mo><mi>O</mi></mrow>"#;
        assert_chem_property(test2, true, |mathml| likely_chem_formula(mathml) == CHEMISTRY_THRESHOLD)?;
        let test3 = r#"<mrow><mi>H</mi><mo>-</mo><mi>C</mi><mo>≡</mo><mi>C</mi><mo>-</mo><mi>H</mi></mrow>"#;
        assert_chem_property(test3, true, |mathml| likely_chem_formula(mathml) == 10)?;
        let test4 = r#"<mrow><mi>H</mi><mo>-</mo><mi>C</mi><mo>≡</mo><mi>C</mi><mo>-</mo><mi>H</mi></mrow>"#;
        assert_chem_property(test4, true, |mathml| likely_chem_formula(mathml) == 10)?;
        let test5 = r#"<mrow><mi>N</mi><mo>-</mo><mi>C</mi><mo>≡</mo><mi>C</mi><mo>-</mo><mi>N</mi></mrow>"#;
        assert_chem_property(test5, true, |mathml| likely_chem_formula(mathml) == 10)?;
        let test6 = r#"<mrow><mi>H</mi><mo>-</mo><mi>C</mi><mo>≡</mo>
            <mi>C</mi><mo>-</mo><mi mathvariant='normal'>C</mi><msub><mi mathvariant='normal'>H</mi><mn>3</mn></msub></mrow>"#; // 1-Propyne
        assert_chem_property(test6, true, |mathml| likely_chem_formula(mathml) == 14)?;
        let test10 = r#"<mrow><mi>O</mi><mo>:::</mo><mi>S</mi></mrow>"#;
        assert_chem_property(test10, true, |mathml| likely_chem_formula(mathml) == NOT_CHEMISTRY)?;
        let test11 = r#"<mrow><mi>Pb</mi><mo>≡</mo><mi>Pb</mi></mrow>"#;
        assert_chem_property(test11, true, |mathml| likely_chem_formula(mathml) == NOT_CHEMISTRY)?;
        let test12 = r#"<mrow><mi>C</mi><mo>≡</mo><mi>K</mi></mrow>"#;
        assert_chem_property(test12, true, |mathml| likely_chem_formula(mathml) == NOT_CHEMISTRY)?;
        return Ok( () );
        });
    }

    #[test]
    fn split_mi() -> Result<()> {
        let test = "<math><mi>LiF</mi></math>";
        let target = "<math>
            <mrow data-changed='added' data-chem-formula='5'>
                <mi data-chem-element='3'>Li</mi>
                <mo data-changed='added' data-chem-formula-op='0'>&#x2063;</mo>
                <mi mathvariant='normal' data-split='true' data-chem-element='1'>F</mi>
            </mrow>
       </math>";
        are_strs_canonically_equal_result(test, target, &[])
    }

    #[test]
    fn no_split_mi() -> Result<()> {
        let test = "<math><mi>HC</mi></math>";
        let target = "<math>
             <mi>HC</mi>
        </math>";
        are_strs_canonically_equal_result(test, target, &[])
    }

    #[test]
    fn combine_mi() -> Result<()> {
        let test = "<math><mi>H</mi><mi>C</mi><mi>l</mi></math>";
        let target = " <math>
            <mrow data-changed='added' data-chem-formula='5'>
            <mi data-chem-element='1'>H</mi>
            <mo data-changed='added' data-chem-formula-op='0'>&#x2063;</mo>
            <mi data-merged='true' data-chem-element='3'>Cl</mi>
            </mrow>
        </math>";
        are_strs_canonically_equal_result(test, target, &[])
    }

    #[test]
    fn no_combine() -> Result<()> {
        let test = "<math><mi>C</mi><mi>l</mi></math>";
        let target = "<math>
            <mrow data-changed='added'>
                <mi>C</mi>
                <mo data-changed='added'>&#x2062;</mo>
                <mi>l</mi>
            </mrow>
        </math>";
        are_strs_canonically_equal_result(test, target, &[])
    }

    #[test]
    fn add_script() -> Result<()> {
        let test = "<math> <mi>SO</mi>  <msub> <mrow></mrow> <mn>2</mn> </msub> </math>";
        let target = "<math>
            <mrow data-changed='added' data-chem-formula='5'>
                <mi mathvariant='normal' data-chem-element='1'>S</mi>
                <mo data-changed='added' data-chem-formula-op='0'>&#x2063;</mo>
                <mmultiscripts data-chem-formula='2'>
                    <mi mathvariant='normal' data-split='true' data-chem-element='1'>O</mi>
                    <mn>2</mn>
                    <none></none>
                </mmultiscripts>
            </mrow>
       </math>";
        are_strs_canonically_equal_result(test, target, &[])
    }

    #[test]
    fn add_script_bug_287() -> Result<()> {
        let test = r#"<math><mrow>
            <msubsup>
                <mrow><mi mathvariant="normal">SO</mi></mrow>
                <mn>4</mn>
                <mrow><mn>2</mn><mo>&#x2212;</mo></mrow>
            </msubsup>
            </mrow></math>"#;
        let target = r#"<math>
            <mrow data-changed='added' data-chem-formula='7'>
                <mi mathvariant='normal' data-chem-element='1'>S</mi>
                <mo data-changed='added' data-chem-formula-op='0'>&#x2063;</mo>
                <msubsup data-chem-formula='5'>
                    <mi mathvariant='normal' data-split='true' data-chem-element='1'>O</mi>
                    <mn>4</mn>
                    <mrow data-chem-formula='3'><mn>2</mn><mo>-</mo></mrow>
                </msubsup>
            </mrow>
            </math>"#;
        are_strs_canonically_equal_result(test, target, &[])
    }

    #[test]
    fn salt() -> Result<()> {
        let test = "<math><mi>Na</mi><mi>Cl</mi></math>";
        let target = "<math>
            <mrow data-changed='added' data-chem-formula='7'>
                <mi data-chem-element='3'>Na</mi>
                <mo data-changed='added' data-chem-formula-op='0'>&#x2063;</mo>
                <mi data-chem-element='3'>Cl</mi>
            </mrow>
        </math>";
        are_strs_canonically_equal_result(test, target, &[])
    }

    #[test]
    fn water() -> Result<()> {
        let test = "<math><msub><mi mathvariant='normal'>H</mi><mn>2</mn></msub><mi mathvariant='normal'>O</mi></math>";
        let target = "<math>
            <mrow data-changed='added' data-chem-formula='5'>
                <msub data-chem-formula='2'>
                    <mi mathvariant='normal' data-chem-element='2'>H</mi>
                    <mn>2</mn>
                </msub>
                <mo data-changed='added' data-chem-formula-op='0'>&#x2063;</mo>
                <mi mathvariant='normal' data-chem-element='2'>O</mi>
            </mrow>
        </math>";
        are_strs_canonically_equal_result(test, target, &[])
    }

    #[test]
    fn mhchem_water() -> Result<()> {
        let test = "<math>
            <mrow>
            <mrow>
                <mi mathvariant='normal'>H</mi>
            </mrow>
            <msub>
                <mrow>
                <mrow>
                    <mpadded width='0'>
                    <mphantom>
                        <mi>A</mi>
                    </mphantom>
                    </mpadded>
                </mrow>
                </mrow>
                <mrow>
                <mrow>
                    <mpadded height='0'>
                    <mn>2</mn>
                    </mpadded>
                </mrow>
                </mrow>
            </msub>
            <mrow>
                <mi mathvariant='normal'>O</mi>
            </mrow>
            </mrow>
        </math>";
        let target = "<math>
            <mrow data-chem-formula='5'>
                <mmultiscripts data-chem-formula='2'>
                    <mi mathvariant='normal' data-chem-element='2'>H</mi>
                    <mn>2</mn>
                    <none></none>
                </mmultiscripts>
                <mo data-changed='added' data-chem-formula-op='0'>&#x2063;</mo>
                <mi mathvariant='normal' data-chem-element='2'>O</mi>
            </mrow>
       </math>";
        are_strs_canonically_equal_result(test, target, &[])
    }

    #[test]
    fn carbon() -> Result<()> {
        let test = "<math><mi>C</mi></math>";     // not enough to trigger recognition
        let target = " <math>
            <mi>C</mi>
        </math>";
        are_strs_canonically_equal_result(test, target, &[])
    }

    #[test]
    fn mhchem_ce_on_math_is_chemical_equation() -> Result<()> {
        // A lone "C" is below the chemistry threshold. Leading `\ce` in data-latex forces the
        // same chemical-equation marking as intent=":chemical-equation".
        let test = r#"<math data-latex="\ce{C}"><mi>C</mi></math>"#;
        let target = r#"<math data-latex="\ce{C}" intent=":chemical-equation">
            <mi data-chem-element="5">C</mi>
        </math>"#;
        return are_strs_canonically_equal_result(test, target, &[]);
    }

    #[test]
    fn mhchem_ce_on_descendant_is_chemical_equation() -> Result<()> {
        // data-latex is usually on math, but MathJax can put `\ce` on an inner element.
        // Intent is set on that element and lifted to math during chemistry marking.
        let test = r#"<math><mrow data-latex="\ce{C}"><mi>C</mi></mrow></math>"#;
        let target = r#"<math intent=":chemical-equation">
            <mi data-latex="\ce{C}" intent=":chemical-equation" data-chem-element="5">C</mi>
        </math>"#;
        return are_strs_canonically_equal_result(test, target, &[]);
    }

    #[test]
    fn mhchem_ce_command_boundary() -> Result<()> {
        // `\centering` starts with the letters `\ce` but is a different control word.
        let test = r#"<math data-latex="\centering"><mi>C</mi></math>"#;
        let target = r#"<math data-latex="\centering"><mi>C</mi></math>"#;
        return are_strs_canonically_equal_result(test, target, &[]);
    }

    #[test]
    fn mhchem_ce_suppressed_by_literal_intent() -> Result<()> {
        let test = r#"<math intent=":literal" data-latex="\ce{C}"><mi>C</mi></math>"#;
        let target = r#"<math intent=":literal" data-latex="\ce{C}"><mi>C</mi></math>"#;
        return are_strs_canonically_equal_result(test, target, &[]);
    }

    #[test]
    fn mhchem_ce_suppressed_by_ancestor_literal() -> Result<()> {
        // `:literal` on an ancestor covers a descendant whose data-latex starts with `\ce`.
        let test = r#"<math intent=":literal"><mrow data-latex="\ce{C}"><mi>C</mi></mrow></math>"#;
        let target = r#"<math intent=":literal"><mi data-latex="\ce{C}">C</mi></math>"#;
        return are_strs_canonically_equal_result(test, target, &[]);
    }

    #[test]
    fn mhchem_ce_mathjax_pua_long_arrow() -> Result<()> {
        // MathJax v4 mhchem uses PUA U+E429 for \mhchemlongrightarrow; canonicalization changes it to ⟶.
        let test = r#"
        <math xmlns="http://www.w3.org/1998/Math/MathML" data-latex="\ce{CO2 + C -&gt; 2 CO}" display="block">
        <mrow data-mjx-texclass="ORD" data-latex="{\mathrm{CO}{\vphantom{A}}_{\smash[t]{2}} {}+{} \mathrm{C} {}\mathrel{\mhchemlongrightarrow}{} 2\,\mathrm{CO}}">
            <mrow data-mjx-texclass="ORD" data-latex="\mathrm{CO}">
            <mi data-mjx-auto-op="false" data-latex="CO">CO</mi>
            </mrow>
            <msub data-latex="{\vphantom{A}}_{\smash[t]{2}}">
            <mrow data-mjx-texclass="ORD" data-latex="{\vphantom{A}}">
                <mrow data-mjx-texclass="ORD" data-latex="\vphantom{A}">
                <mpadded width="0">
                    <mphantom>
                    <mi data-latex="A">A</mi>
                    </mphantom>
                </mpadded>
                </mrow>
            </mrow>
            <mrow data-mjx-texclass="ORD" data-latex="{\smash[t]{2}}">
                <mrow data-mjx-texclass="ORD" data-latex="\smash[t]{2}">
                <mpadded height="0">
                    <mn data-latex="2">2</mn>
                </mpadded>
                </mrow>
            </mrow>
            </msub>
            <mrow data-mjx-texclass="ORD" data-latex="{}"></mrow>
            <mo data-latex="+">+</mo>
            <mrow data-mjx-texclass="ORD" data-latex="{}"></mrow>
            <mrow data-mjx-texclass="ORD" data-latex="\mathrm{C}">
            <mi mathvariant="normal" data-latex="C">C</mi>
            </mrow>
            <mrow data-mjx-texclass="ORD" data-latex="{}"></mrow>
            <mrow data-mjx-texclass="REL" data-latex="\mathrel{\mhchemlongrightarrow}">
            <mo data-mjx-variant="-mhchem" data-mjx-texclass="REL" stretchy="true" data-latex="\mhchemlongrightarrow">&#xE429;</mo>
            </mrow>
            <mrow data-mjx-texclass="ORD" data-latex="{}"></mrow>
            <mn data-latex="2">2</mn>
            <mspace width="0.167em" data-latex="\,"></mspace>
            <mrow data-mjx-texclass="ORD" data-latex="\mathrm{CO}">
            <mi data-mjx-auto-op="false" data-latex="CO">CO</mi>
            </mrow>
        </mrow>
        </math>"#;
        // Expect \ce forcing a chemical equation, mhchem script cleanup to mmultiscripts,
        // and the MathJax 4 PUA long arrow marked as a chemical-equation operator.
        let target = r#"
            <math data-latex='\ce{CO2 + C -&gt; 2 CO}' display='block' intent=':chemical-equation'>
            <mrow data-latex='{\mathrm{CO}{\vphantom{A}}_{\smash[t]{2}} {}+{} \mathrm{C} {}\mathrel{\mhchemlongrightarrow}{} 2\,\mathrm{CO}}' data-mjx-texclass='ORD' data-chem-equation='11'>
                <mrow data-changed='added' data-chem-equation='5'>
                <mrow data-changed='added' data-chem-equation='5'>
                    <mi mathvariant='normal' data-chem-element='1'>C</mi>
                    <mo data-changed='added' data-chem-equation-op='0'>&#x2063;</mo>
                    <mmultiscripts data-mjx-texclass='ORD' data-latex='CO' data-mjx-auto-op='false' data-chem-formula='2'>
                    <mi mathvariant='normal' data-mjx-texclass='ORD' data-latex='CO' data-mjx-auto-op='false' data-split='true' data-chem-element='1'>O</mi>
                    <mn data-mjx-texclass='ORD' data-latex='2'>2</mn>
                    <none></none>
                    </mmultiscripts>
                </mrow>
                <mo data-latex='+' data-chem-equation-op='1'>+</mo>
                <mi data-mjx-texclass='ORD' data-latex='C' mathvariant='normal' data-chem-element='2'>C</mi>
                </mrow>
                <mo data-latex='\mhchemlongrightarrow' data-mjx-texclass='REL' data-mjx-variant='-mhchem' stretchy='true' data-chem-equation-op='1'>⟶</mo>
                <mrow data-changed='added' data-chem-equation='5'>
                <mn data-latex='2'>2</mn>
                <mo data-changed='added' data-chem-equation-op='0'>&#x2062;</mo>
                <mrow data-changed='added' data-chem-equation='5'>
                    <mi mathvariant='normal' data-previous-space-width='0.167' data-chem-element='1'>C</mi>
                    <mo data-changed='added' data-chem-equation-op='0'>&#x2063;</mo>
                    <mi mathvariant='normal' data-mjx-texclass='ORD' data-latex='CO' data-mjx-auto-op='false' data-split='true' data-chem-element='1'>O</mi>
                </mrow>
                </mrow>
            </mrow>
            </math>
"#;
        return are_strs_canonically_equal_result(test, target, &[]);
    }

    #[test]
    fn mhchem_ce_equation_from_mathjax() -> Result<()> {
        // MathJax mhchem: `\ce` is on math, and the right-hand side is split into letters.
        let test = r#"<math data-latex="\ce{NaCl}&lt;=&gt;Na+Cl">
            <mi>NaCl</mi>
            <mo>&lt;=&gt;</mo>
            <mi>N</mi><mi>a</mi><mo>+</mo><mi>C</mi><mi>l</mi>
        </math>"#;
        let target = r#"<math data-latex="\ce{NaCl}&lt;=&gt;Na+Cl" intent=":chemical-equation">
            <mrow data-changed="added" data-chem-equation="8">
                <mrow data-changed="added" data-chem-equation="7">
                    <mi data-chem-element="3">Na</mi>
                    <mo data-changed="added" data-chem-equation-op="0">&#x2063;</mo>
                    <mi data-split="true" data-chem-element="3">Cl</mi>
                </mrow>
                <mo>&lt;=&gt;</mo>
                <mrow data-changed="added" data-chem-equation="4">
                    <mi data-merged="true" data-chem-element="3">Na</mi>
                    <mo data-chem-equation-op="1">+</mo>
                    <mi data-merged="true" data-chem-element="3">Cl</mi>
                </mrow>
            </mrow>
        </math>"#;
        return are_strs_canonically_equal_result(test, target, &[]);
    }

    #[test]
    fn mhchem_ce_suppressed_by_literal_speak() -> Result<()> {
        // Preferences are unknown until the rules directory is loaded.
        crate::interface::set_rules_dir(crate::abs_rules_dir_path())?;
        let previous = crate::prefs::PreferenceManager::get().borrow().pref_to_string("SpeechStyle");
        crate::interface::set_preference("SpeechStyle", "LiteralSpeak")?;
        let test = r#"<math data-latex="\ce{C}"><mi>C</mi></math>"#;
        let target = r#"<math data-latex="\ce{C}"><mi>C</mi></math>"#;
        let result = are_strs_canonically_equal_result(test, target, &[]);
        crate::interface::set_preference("SpeechStyle", &previous)?;
        return result;
    }

    #[test]
    fn sulfate() -> Result<()> {
        let test = "<math><mrow><msup>
                <mrow><mo>[</mo><mi>S</mi><msub><mi>O</mi><mn>4</mn></msub><mo>]</mo></mrow>
                <mrow><mn>2</mn><mo>&#x2212;</mo></mrow>
            </msup></mrow></math>";
        let target = "<math>
        <msup data-chem-formula='9'>
          <mrow data-chem-formula='6'>
            <mo>[</mo>
            <mrow data-changed='added' data-chem-formula='3'>
              <mi data-chem-element='1'>S</mi>
              <mo data-changed='added'>&#x2063;</mo>
              <msub data-chem-formula='1'>
                <mi data-chem-element='1'>O</mi>
                <mn>4</mn>
              </msub>
            </mrow>
            <mo>]</mo>
          </mrow>
          <mrow data-chem-formula='3'>
            <mn>2</mn>
            <mo>-</mo>
          </mrow>
        </msup>
       </math>";
        are_strs_canonically_equal_result(test, target, &[])
    }

    #[test]
    fn aluminum_sulfate() -> Result<()> {
        let test = "<math><mrow><msub><mi>Al</mi><mn>2</mn></msub>
                <msub><mrow><mo>(</mo><mi>S</mi><msub><mi>O</mi><mn>4</mn></msub><mo>)</mo></mrow><mn>3</mn></msub></mrow></math>";
        let target = " <math>
                <mrow data-chem-formula='10'>
                    <msub data-chem-formula='3'>
                        <mi data-chem-element='3'>Al</mi>
                        <mn>2</mn>
                    </msub>
                    <mo data-changed='added' data-chem-formula-op='0'>&#x2063;</mo>
                    <msub data-chem-formula='6'>
                        <mrow data-chem-formula='6'>
                        <mo>(</mo>
                        <mrow data-changed='added' data-chem-formula='3'>
                            <mi data-chem-element='1'>S</mi>
                            <mo data-changed='added'>&#x2063;</mo>
                            <msub data-chem-formula='1'>
                            <mi data-chem-element='1'>O</mi>
                            <mn>4</mn>
                            </msub>
                        </mrow>
                        <mo>)</mo>
                        </mrow>
                        <mn>3</mn>
                    </msub>
                </mrow>
            </math>";
        are_strs_canonically_equal_result(test, target, &[])
    }

    #[test]
    fn ethanol_bonds() -> Result<()> {
        let test = "<math>
                <mrow>
                    <mi>C</mi>
                    <msub>  <mi>H</mi> <mn>3</mn> </msub>
                    <mo>&#x2212;</mo>
                    <mi>C</mi>
                    <msub>  <mi>H</mi> <mn>2</mn> </msub>
                    <mo>&#x2212;</mo>
                    <mi>O</mi>
                    <mi>H</mi>
                </mrow>
            </math>";
        let target = "<math>
        <mrow data-chem-formula='13'>
          <mi data-chem-element='1'>C</mi>
          <mo data-changed='added' data-chem-formula-op='0'>&#x2063;</mo>
          <msub data-chem-formula='1'>
            <mi data-chem-element='1'>H</mi>
            <mn>3</mn>
          </msub>
          <mo data-chemical-bond='true' data-chem-formula-op='1'>-</mo>
          <mi data-chem-element='1'>C</mi>
          <mo data-changed='added' data-chem-formula-op='0'>&#x2063;</mo>
          <msub data-chem-formula='1'>
            <mi data-chem-element='1'>H</mi>
            <mn>2</mn>
          </msub>
          <mo data-chemical-bond='true' data-chem-formula-op='1'>-</mo>
          <mi data-chem-element='1'>O</mi>
          <mo data-changed='added' data-chem-formula-op='0'>&#x2063;</mo>
          <mi data-chem-element='1'>H</mi>
        </mrow>
       </math>";
        are_strs_canonically_equal_result(test, target, &[])
    }

    #[test]
    fn dichlorine_hexoxide() -> Result<()> {
        // init_logger();
        let test = "<math><mrow>
            <msup>
            <mrow><mo>[</mo><mi>Cl</mi><msub><mi>O</mi><mn>2</mn></msub><mo>]</mo></mrow>
            <mo>+</mo>
            </msup>
            <msup>
            <mrow><mo>[</mo><mi>Cl</mi><msub><mi>O</mi><mn>4</mn></msub><mo>]</mo></mrow>
            <mo>-</mo>
            </msup>
        </mrow></math>";
        let target = "<math>
            <mrow data-chem-formula='19'>
                <msup data-chem-formula='9'>
                    <mrow data-chem-formula='8'>
                    <mo>[</mo>
                    <mrow data-changed='added' data-chem-formula='5'>
                        <mi data-chem-element='3'>Cl</mi>
                        <mo data-changed='added'>&#x2063;</mo>
                        <msub data-chem-formula='1'>
                        <mi data-chem-element='1'>O</mi>
                        <mn>2</mn>
                        </msub>
                    </mrow>
                    <mo>]</mo>
                    </mrow>
                    <mo>+</mo>
                </msup>
                <mo data-changed='added' data-chem-formula-op='0'>&#x2063;</mo>
                <msup data-chem-formula='9'>
                    <mrow data-chem-formula='8'>
                    <mo>[</mo>
                    <mrow data-changed='added' data-chem-formula='5'>
                        <mi data-chem-element='3'>Cl</mi>
                        <mo data-changed='added'>&#x2063;</mo>
                        <msub data-chem-formula='1'>
                        <mi data-chem-element='1'>O</mi>
                        <mn>4</mn>
                        </msub>
                    </mrow>
                    <mo>]</mo>
                    </mrow>
                    <mo>-</mo>
                </msup>
            </mrow>
       </math>";
        are_strs_canonically_equal_result(test, target, &[])
    }

    #[test]
    fn ethylene_with_bond() -> Result<()> {
        let test = "<math><mrow>
                <msub><mi>H</mi><mn>2</mn></msub><mi>C</mi>
                <mo>=</mo>
                <mi>C</mi><msub><mi>H</mi><mn>2</mn></msub>
            </mrow></math>";
        let target = "<math>
            <mrow data-chem-formula='8'>
                <msub data-chem-formula='1'>
                    <mi data-chem-element='1'>H</mi>
                    <mn>2</mn>
                </msub>
                <mo data-changed='added' data-chem-formula-op='0'>&#x2063;</mo>
                <mi data-chem-element='1'>C</mi>
                <mo data-chemical-bond='true' data-chem-formula-op='1'>=</mo>
                <mi data-chem-element='1'>C</mi>
                <mo data-changed='added' data-chem-formula-op='0'>&#x2063;</mo>
                <msub data-chem-formula='1'>
                    <mi data-chem-element='1'>H</mi>
                    <mn>2</mn>
                </msub>
            </mrow>
        </math>";
        are_strs_canonically_equal_result(test, target, &[])
    }

    #[test]
    fn ferric_chloride_aq() -> Result<()> {
        let test = "<math><mrow>
            <mi>Fe</mi>
            <msub><mi>Cl</mi><mn>3</mn></msub>
            <mrow><mo>(</mo><mrow><mi>aq</mi></mrow><mo>)</mo></mrow>
        </mrow></math>";
        let target = "<math>
            <mrow data-chem-formula='11'>
                <mi data-chem-element='3'>Fe</mi>
                <mo data-changed='added' data-chem-formula-op='0'>&#x2063;</mo>
                <msub data-chem-formula='3'>
                    <mi data-chem-element='3'>Cl</mi>
                    <mn>3</mn>
                </msub>
                <mo data-changed='added' data-chem-formula-op='0'>&#x2063;</mo>
                <mrow data-chem-formula='3'>
                    <mo>(</mo>
                    <mi>aq</mi>
                    <mo>)</mo>
                </mrow>
            </mrow>
       </math>";
        are_strs_canonically_equal_result(test, target, &[])
    }

    #[test]
    fn ferric_chloride_aq_as_mi() -> Result<()> {
        let test = "<math><mrow>
            <mi>Fe</mi>
            <msub><mi>Cl</mi><mn>3</mn></msub>
            <mi>(aq)</mi>
        </mrow></math>";
        let target = "<math>
            <mrow data-chem-formula='11'>
                <mi data-chem-element='3'>Fe</mi>
                <mo data-changed='added' data-chem-formula-op='0'>&#x2063;</mo>
                <msub data-chem-formula='3'>
                    <mi data-chem-element='3'>Cl</mi>
                    <mn>3</mn>
                </msub>
                <mo data-changed='added' data-chem-formula-op='0'>&#x2063;</mo>
                <mrow data-chem-formula='3'>
                    <mo>(</mo>
                    <mi>aq</mi>
                    <mo>)</mo>
                </mrow>
            </mrow>
        </math>";
        are_strs_canonically_equal_result(test, target, &[])
    }

    #[test]
    fn chemtype_ammonia() -> Result<()> {
        let test = r#"<math><msub><mi>NH</mi><mn>3</mn></msub></math>"#;
        let target = " <math>
            <mrow data-changed='added' data-chem-formula='5'>
            <mi mathvariant='normal' data-chem-element='1'>N</mi>
            <mo data-changed='added' data-chem-formula-op='0'>&#x2063;</mo>
            <msub data-chem-formula='2'>
                <mi mathvariant='normal' data-chem-element='1' data-split='true'>H</mi>
                <mn>3</mn>
            </msub>
            </mrow>
        </math>";
        are_strs_canonically_equal_result(test, target, &[])
    }

    #[test]
    fn mhchem_ammonia() -> Result<()> {
        let test = r#"<math>
            <mrow>
                <mi data-mjx-auto-op="false">NH</mi>
                <msub>
                    <mpadded width="0">
                    <mphantom>
                        <mi>A</mi>
                    </mphantom>
                    </mpadded>
                    <mpadded height="0">
                    <mn>3</mn>
                    </mpadded>
                </msub>
            </mrow>
        </math>"#;
        let target = "<math>
            <mrow data-chem-formula='5'>
                <mi mathvariant='normal' data-chem-element='1'>N</mi>
                <mo data-changed='added' data-chem-formula-op='0'>&#x2063;</mo>
                <mmultiscripts data-mjx-auto-op='false' data-chem-formula='2'>
                <mi mathvariant='normal' data-mjx-auto-op='false' data-split='true' data-chem-element='1'>H</mi>
                <mn>3</mn>
                <none></none>
                </mmultiscripts>
            </mrow>
            </math>";
        are_strs_canonically_equal_result(test, target, &[])
    }

    #[test]
    fn mhchem_so4() -> Result<()> {
        let test = "<math>
            <mrow>
            <mi>SO</mi>
            <msub>
                <mpadded width='0'>
                <mphantom>
                    <mi>A</mi>
                </mphantom>
                </mpadded>
                <mpadded height='0'>
                <mn>4</mn>
                </mpadded>
            </msub>
            <msup>
                <mpadded width='0'>
                <mphantom>
                    <mi>A</mi>
                </mphantom>
                </mpadded>
                <mrow>
                <mn>2</mn>
                <mo>&#x2212;</mo>
                </mrow>
            </msup>
            </mrow>
        </math>";
        let target = "<math>
            <mrow data-chem-formula='7'>
                <mi mathvariant='normal' data-chem-element='1'>S</mi>
                <mo data-changed='added' data-chem-formula-op='0'>&#x2063;</mo>
                <mmultiscripts data-chem-formula='5'>
                    <mi mathvariant='normal' data-split='true' data-chem-element='1'>O</mi>
                    <mn>4</mn>
                    <none/>
                    <none/>
                    <mrow data-chem-formula='3'>
                    <mn>2</mn>
                    <mo>-</mo>
                    </mrow>
                </mmultiscripts>
            </mrow>
       </math>";
        are_strs_canonically_equal_result(test, target, &[])
    }

    #[test]
    fn mhchem_short_ion() -> Result<()> {
        let test = "  <math>
                <mrow>
                <mi mathvariant='normal'>H</mi>
                <msub>
                    <mpadded width='0'> <mphantom> <mi>A</mi> </mphantom>  </mpadded>
                    <mpadded height='0'> <mn>3</mn></mpadded>
                </msub>
                <mi mathvariant='normal'>O</mi>
                <msup>
                    <mpadded width='0'> <mphantom> <mi>A</mi> </mphantom>  </mpadded>
                    <mo>+</mo>
                </msup>
                </mrow>
            </math>";
        let target = "<math>
            <mrow data-chem-formula='6'>
                <mmultiscripts data-chem-formula='2'>
                    <mi mathvariant='normal' data-chem-element='2'>H</mi>
                    <mn>3</mn>
                    <none></none>
                </mmultiscripts>
                <mo data-changed='added' data-chem-formula-op='0'>&#x2063;</mo>
                <mmultiscripts data-chem-formula='3'>
                    <mi mathvariant='normal' data-chem-element='2'>O</mi>
                    <none></none>
                    <mo>+</mo>
                </mmultiscripts>
            </mrow>
       </math>";
        are_strs_canonically_equal_result(test, target, &[])
    }

    #[test]
    fn mhchem_ions_and_state() -> Result<()> {
        let test = "<math>
            <mrow>
            <mrow>
                <mi>Na</mi>
            </mrow>
            <msup>
                <mrow>
                <mrow>
                    <mpadded width='0'>
                    <mphantom>
                        <mi>A</mi>
                    </mphantom>
                    </mpadded>
                </mrow>
                </mrow>
                <mrow>
                <mo>+</mo>
                </mrow>
            </msup>
            <mo stretchy='false'>(</mo>
            <mrow>
                <mi>aq</mi>
            </mrow>
            <mo stretchy='false'>)</mo>
            <mrow>
                <mi>Cl</mi>
            </mrow>
            <msup>
                <mrow>
                <mrow>
                    <mpadded width='0'>
                    <mphantom>
                        <mi>A</mi>
                    </mphantom>
                    </mpadded>
                </mrow>
                </mrow>
                <mrow>
                <mo>&#x2212;</mo>
                </mrow>
            </msup>
            <mspace width='0.111em'></mspace>
            <mo stretchy='false'>(</mo>
            <mrow>
                <mi>aq</mi>
            </mrow>
            <mo stretchy='false'>)</mo>
            </mrow>
            </math>";
        let target = "<math>
            <mrow data-chem-formula='18'>
                <mmultiscripts data-chem-formula='4'>
                    <mi data-chem-element='3'>Na</mi>
                    <none></none>
                    <mo>+</mo>
                </mmultiscripts>
                <mo data-changed='added' data-chem-formula-op='0'>&#x2063;</mo>
                <mrow data-changed='added' data-chem-formula='3'>
                    <mo stretchy='false'>(</mo>
                    <mi>aq</mi>
                    <mo stretchy='false'>)</mo>
                </mrow>
                <mo data-changed='added' data-chem-formula-op='0'>&#x2063;</mo>
                <mmultiscripts data-chem-formula='5'>
                    <mi data-chem-element='3'>Cl</mi>
                    <none></none>
                    <mo>-</mo>
                </mmultiscripts>
                <mo data-changed='added' data-chem-formula-op='0'>&#x2063;</mo>
                <mrow data-changed='added' data-chem-formula='3'>
                    <mo stretchy='false' data-previous-space-width='0.111'>(</mo>
                    <mi>aq</mi>
                    <mo stretchy='false'>)</mo>
                </mrow>
            </mrow>
        </math>";
        are_strs_canonically_equal_result(test, target, &[])
    }

    #[test]
    fn ethylene_with_colon_bond() -> Result<()> {
        let test = "<math><mrow>
                <msub><mi>H</mi><mn>2</mn></msub><mi>C</mi>
                <mo>::</mo>
                <mi>C</mi><msub><mi>H</mi><mn>2</mn></msub>
            </mrow></math>";
        let target = "<math>
            <mrow data-chem-formula='8'>
                <msub data-chem-formula='1'>
                    <mi data-chem-element='1'>H</mi>
                    <mn>2</mn>
                </msub>
                <mo data-changed='added' data-chem-formula-op='0'>&#x2063;</mo>
                <mi data-chem-element='1'>C</mi>
                <mo data-chemical-bond='true' data-chem-formula-op='1'>∷</mo>
                <mi data-chem-element='1'>C</mi>
                <mo data-changed='added' data-chem-formula-op='0'>&#x2063;</mo>
                <msub data-chem-formula='1'>
                    <mi data-chem-element='1'>H</mi>
                    <mn>2</mn>
                </msub>
            </mrow>
        </math>";
        are_strs_canonically_equal_result(test, target, &[])
    }

    #[test]
    fn mhchem_u238() -> Result<()> {
        let test = "<math>
        <mrow>
          <msubsup>
            <mrow>
              <mrow>
                <mpadded width='0'>
                  <mphantom>
                    <mi>A</mi>
                  </mphantom>
                </mpadded>
              </mrow>
            </mrow>
            <mrow>
              <mrow>
                <mpadded height='0' depth='0'>
                  <mphantom></mphantom>
                </mpadded>
              </mrow>
            </mrow>
            <mrow>
              <mrow>
                <mpadded height='0' depth='0'>
                  <mphantom>
                    <mn>238</mn>
                  </mphantom>
                </mpadded>
              </mrow>
            </mrow>
          </msubsup>
          <mspace width='-0.083em' linebreak='nobreak'></mspace>
          <msubsup>
            <mrow>
              <mrow>
                <mpadded width='0'>
                  <mphantom>
                    <mi>A</mi>
                  </mphantom>
                </mpadded>
              </mrow>
            </mrow>
            <mrow>
              <mrow>
                <mpadded width='0'>
                  <mphantom>
                    <mn>2</mn>
                  </mphantom>
                </mpadded>
              </mrow>
              <mrow>
                <mpadded width='0' lspace='-1width'>
                  <mrow>
                    <mpadded height='0'></mpadded>
                  </mrow>
                </mpadded>
              </mrow>
            </mrow>
            <mrow>
              <mrow>
                <mpadded height='0'>
                  <mrow>
                    <mpadded width='0'>
                      <mphantom>
                        <mn>2</mn>
                      </mphantom>
                    </mpadded>
                  </mrow>
                </mpadded>
              </mrow>
              <mrow>
                <mpadded width='0' lspace='-1width'>
                  <mn>238</mn>
                </mpadded>
              </mrow>
            </mrow>
          </msubsup>
          <mrow>
            <mi mathvariant='normal'>U</mi>
          </mrow>
        </mrow>
      </math>";
        let target = " <math>
            <mmultiscripts data-previous-space-width='-0.083' data-chem-formula='5'>
                <mi mathvariant='normal' data-chem-element='2'>U</mi>
                <mprescripts></mprescripts>
                <none></none>
                <mn>238</mn>
            </mmultiscripts>
         </math>";
        are_strs_canonically_equal_result(test, target, &[])
    }

    #[test]
    fn mhchem_hcl_aq() -> Result<()> {
        let test = "<math>
        <mrow>
          <mn>2</mn>
          <mstyle scriptlevel='0'>
            <mspace width='0.167em'></mspace>
          </mstyle>
          <mrow>
            <mi>HCl</mi>
          </mrow>
          <mspace width='0.111em'></mspace>
          <mo stretchy='false'>(</mo>
          <mrow>
            <mi>aq</mi>
          </mrow>
          <mo stretchy='false'>)</mo>
        </mrow>
      </math>";
        let target = "<math>
            <mrow data-chem-formula='9'>
                <mn>2</mn>
                <mo data-changed='added' data-chem-formula-op='0'>&#x2062;</mo>
                <mrow data-changed='added' data-chem-formula='9'>
                    <mi mathvariant='normal' data-previous-space-width='0.167' data-chem-element='1'>H</mi>
                    <mo data-changed='added' data-chem-formula-op='0'>&#x2063;</mo>
                    <mi data-split='true' data-chem-element='3'>Cl</mi>
                    <mo data-changed='added' data-chem-formula-op='0'>&#x2063;</mo>
                    <mrow data-changed='added' data-chem-formula='3'>
                    <mo stretchy='false' data-previous-space-width='0.111'>(</mo>
                    <mi>aq</mi>
                    <mo stretchy='false'>)</mo>
                    </mrow>
                </mrow>
            </mrow>
        </math>";
        are_strs_canonically_equal_result(test, target, &[])
    }

    #[test]
    fn mhchem_nested_sub() -> Result<()> {
        // from \ce{(CH3)3}
        let test = "<math>
        <mrow>
          <mo stretchy='false'>(</mo>
          <mrow>
            <mi>CH</mi>
          </mrow>
          <msub>
            <mrow>
              <mrow>
                <mpadded width='0'>
                  <mphantom>
                    <mi>A</mi>
                  </mphantom>
                </mpadded>
              </mrow>
            </mrow>
            <mrow>
              <mrow>
                <mpadded height='0'>
                  <mn>3</mn>
                </mpadded>
              </mrow>
            </mrow>
          </msub>
          <mo stretchy='false'>)</mo>
          <msub>
            <mrow>
              <mrow>
                <mpadded width='0'>
                  <mphantom>
                    <mi>A</mi>
                  </mphantom>
                </mpadded>
              </mrow>
            </mrow>
            <mrow>
              <mrow>
                <mpadded height='0'>
                  <mn>3</mn>
                </mpadded>
              </mrow>
            </mrow>
          </msub>
        </mrow>
      </math>";
    let target = "<math>
        <mmultiscripts data-chem-formula='8'>
            <mrow data-changed='added' data-chem-formula='8'>
                <mo stretchy='false'>(</mo>
                <mrow data-changed='added' data-chem-formula='5'>
                <mi mathvariant='normal' data-chem-element='1'>C</mi>
                <mo data-changed='added'>&#x2063;</mo>
                <mmultiscripts data-chem-formula='2'>
                    <mi mathvariant='normal' data-split='true' data-chem-element='1'>H</mi>
                    <mn>3</mn>
                    <none></none>
                </mmultiscripts>
                </mrow>
                <mo stretchy='false'>)</mo>
            </mrow>
            <mn>3</mn>
            <none></none>
        </mmultiscripts>
    </math>";
    are_strs_canonically_equal_result(test, target, &[])
    }

    #[test]
    fn mhchem_isotopes() -> Result<()> {
        // from \ce{^{18}O{}^{16}O}
        let test = "<math>
        <mrow>
          <msubsup>
            <mpadded width='0'>
              <mphantom>
                <mi>A</mi>
              </mphantom>
            </mpadded>
            <mpadded height='0' depth='0'>
              <mphantom></mphantom>
            </mpadded>
            <mpadded height='0' depth='0'>
              <mphantom>
                <mn>18</mn>
              </mphantom>
            </mpadded>
          </msubsup>
          <mspace width='-0.083em'></mspace>
          <msubsup>
            <mpadded width='0'>
              <mphantom>
                <mi>A</mi>
              </mphantom>
            </mpadded>
            <mrow>
              <mpadded width='0'>
                <mphantom>
                  <mn>2</mn>
                </mphantom>
              </mpadded>
              <mpadded width='0' lspace='-1width'>
                <mpadded height='0'></mpadded>
              </mpadded>
            </mrow>
            <mrow>
              <mpadded height='0'>
                <mpadded width='0'>
                  <mphantom>
                    <mn>2</mn>
                  </mphantom>
                </mpadded>
              </mpadded>
              <mpadded width='0' lspace='-1width'>
                <mn>18</mn>
              </mpadded>
            </mrow>
          </msubsup>
          <mi mathvariant='normal'>O</mi>
          <mspace width='0.111em'></mspace>
          <msubsup>
            <mpadded width='0'>
              <mphantom>
                <mi>A</mi>
              </mphantom>
            </mpadded>
            <mpadded height='0' depth='0'>
              <mphantom></mphantom>
            </mpadded>
            <mpadded height='0' depth='0'>
              <mphantom>
                <mn>16</mn>
              </mphantom>
            </mpadded>
          </msubsup>
          <mspace width='-0.083em'></mspace>
          <msubsup>
            <mpadded width='0'>
              <mphantom>
                <mi>A</mi>
              </mphantom>
            </mpadded>
            <mrow>
              <mpadded width='0'>
                <mphantom>
                  <mn>2</mn>
                </mphantom>
              </mpadded>
              <mpadded width='0' lspace='-1width'>
                <mpadded height='0'></mpadded>
              </mpadded>
            </mrow>
            <mrow>
              <mpadded height='0'>
                <mpadded width='0'>
                  <mphantom>
                    <mn>2</mn>
                  </mphantom>
                </mpadded>
              </mpadded>
              <mpadded width='0' lspace='-1width'>
                <mn>16</mn>
              </mpadded>
            </mrow>
          </msubsup>
          <mi mathvariant='normal'>O</mi>
        </mrow>
      </math>";
    let target = "<math>
        <mrow data-chem-formula='11'>
            <mmultiscripts data-previous-space-width='-0.083' data-chem-formula='5'>
                <mi mathvariant='normal' data-chem-element='2'>O</mi>
                <mprescripts></mprescripts>
                <none></none>
                <mn>18</mn>
            </mmultiscripts>
            <mo data-changed='added' data-chem-formula-op='0'>&#x2063;</mo>
            <mmultiscripts data-previous-space-width='0.027999999999999997' data-chem-formula='5'>
                <mi mathvariant='normal' data-chem-element='2'>O</mi>
                <mprescripts></mprescripts>
                <none></none>
                <mn>16</mn>
            </mmultiscripts>
        </mrow>
    </math>";
    are_strs_canonically_equal_result(test, target, &[])
    }

    
    #[test]
    fn merge_bug_274() -> Result<()> {
        let test = r#"
        <math>
            <mrow>
                <mtable>
                    <mtr>
                        <mtd>
                            <mrow>
                                <msub><mtext>H</mtext><mn>2</mn></msub>
                                <mtext>g</mtext>
                                <mtext/>
                                <mtext>+</mtext>
                                <mtext/>
                                <msub><mrow><mtext>Cl</mtext></mrow><mn>2</mn></msub>
                                <mo stretchy="false">(</mo>
                                <mtext>g</mtext>
                                <mo stretchy="false">)</mo>
                                <mo>&#x2192;</mo>
                                <mn>2</mn>
                                <mtext>HCl(g)</mtext>
                            </mrow>
                        </mtd>
                    </mtr>
                    <mtr>
                        <mtd>
                            <mrow>
                                <mn>1</mn>
                                <mo>:</mo>
                                <mn>1</mn>
                                <mo>:</mo>
                                <mn>2</mn>
                            </mrow>
                        </mtd>
                    </mtr>
                    <mtr>
                        <mtd>
                            <mrow>
                                <mn>1</mn>
                                <mtext/>
                                <msub><mtext>H</mtext><mn>2</mn></msub>
                                <mtext/>
                                <mtext>to</mtext>
                                <mtext/>
                                <mn>1</mn>
                                <mtext/>
                                <msub><mrow><mtext>Cl</mtext></mrow><mn>2</mn></msub>
                                <mtext/>
                                <mtext>to</mtext>
                                <mtext/>
                                <mtext>2</mtext>
                                <mtext/>
                                <mtext>HCl</mtext>
                            </mrow>
                        </mtd>
                    </mtr>
                </mtable>
            </mrow>
        </math>
        "#;
        let target = "
            <math>
            <mtable>
                <mtr>
                <mtd data-maybe-chemistry='9'>
                    <mrow data-maybe-chemistry='9'>
                    <mrow data-changed='added' data-maybe-chemistry='8'>
                        <mrow data-changed='added' data-maybe-chemistry='1'>
                        <msub data-maybe-chemistry='1'>
                            <mtext data-maybe-chemistry='1'>H</mtext>
                            <mn>2</mn>
                        </msub>
                        <mo data-changed='added' data-maybe-chemistry='0'>&#x2062;</mo>
                        <mtext data-maybe-chemistry='0'>g</mtext>
                        </mrow>
                        <mo data-chem-equation-op='1' data-maybe-chemistry='1'>+</mo>
                        <mrow data-changed='added' data-maybe-chemistry='6'>
                        <msub data-maybe-chemistry='3'>
                            <mtext data-maybe-chemistry='3'>Cl</mtext>
                            <mn>2</mn>
                        </msub>
                        <mo data-changed='added' data-maybe-chemistry='0'>&#x2063;</mo>
                        <mrow data-changed='added' data-maybe-chemistry='2'>
                            <mo stretchy='false'>(</mo>
                            <mtext>g</mtext>
                            <mo stretchy='false'>)</mo>
                        </mrow>
                        </mrow>
                    </mrow>
                    <mo data-chem-equation-op='1' data-maybe-chemistry='1'>→</mo>
                    <mrow data-changed='added' data-maybe-chemistry='0'>
                        <mn data-maybe-chemistry='0'>2</mn>
                        <mo data-changed='added' data-maybe-chemistry='0'>&#x2062;</mo>
                        <mtext data-maybe-chemistry='0'>HCl(g)</mtext>
                    </mrow>
                    </mrow>
                </mtd>
                </mtr>
                <mtr>
                <mtd>
                    <mrow>
                    <mn>1</mn>
                    <mo>:</mo>
                    <mn>1</mn>
                    <mo>:</mo>
                    <mn>2</mn>
                    </mrow>
                </mtd>
                </mtr>
                <mtr>
                <mtd data-maybe-chemistry='7'>
                    <mrow data-maybe-chemistry='7'>
                    <mn data-maybe-chemistry='0'>1</mn>
                    <mo data-changed='added' data-maybe-chemistry='0'>&#x2062;</mo>
                    <msub data-maybe-chemistry='1'>
                        <mtext data-maybe-chemistry='1'>H</mtext>
                        <mn>2</mn>
                    </msub>
                    <mo data-changed='added' data-maybe-chemistry='0'>&#x2062;</mo>
                    <mtext data-maybe-chemistry='0'>to</mtext>
                    <mo data-changed='added' data-maybe-chemistry='0'>&#x2062;</mo>
                    <mn data-maybe-chemistry='0'>1</mn>
                    <mo data-changed='added' data-maybe-chemistry='0'>&#x2062;</mo>
                    <msub data-maybe-chemistry='3'>
                        <mtext data-maybe-chemistry='3'>Cl</mtext>
                        <mn>2</mn>
                    </msub>
                    <mo data-changed='added' data-maybe-chemistry='0'>&#x2062;</mo>
                    <mtext data-maybe-chemistry='0'>to</mtext>
                    <mo data-changed='added' data-maybe-chemistry='0'>&#x2062;</mo>
                    <mn data-maybe-chemistry='0'>2</mn>
                    <mo data-changed='added' data-maybe-chemistry='0'>&#x2062;</mo>
                    <mi data-maybe-chemistry='1' mathvariant='normal'>H</mi>
                    <mo data-changed='added' data-maybe-chemistry='0'>&#x2062;</mo>
                    <mi data-maybe-chemistry='3' data-split='true'>Cl</mi>
                    </mrow>
                </mtd>
                </mtr>
            </mtable>
            </math>
        ";
        are_strs_canonically_equal_result(test, target, &[])
    }
    
    #[test]
    fn merge_bug_303() -> Result<()> {
        let test = r#"
            <math>
                <mn>2</mn>
                <msup><mtext>OH</mtext><mo>−</mo></msup>
                <mo stretchy="false">(</mo>
                <mtext>aq</mtext>
                <mo stretchy="false">)</mo>
                <mo>+</mo>
                <mtext>C</mtext>
                <msup><mtext>u</mtext><mrow><mn>2</mn><mo>+</mo></mrow></msup>
            </math>
        "#;
        let target = "
            <math>
                <mrow data-changed='added' data-chem-equation='17'>
                    <mrow data-changed='added' data-chem-equation='10'>
                        <mn>2</mn>
                        <mo data-changed='added' data-chem-equation-op='0'>&#x2062;</mo>
                        <mrow data-changed='added' data-chem-equation='10'>
                            <mi mathvariant='normal' data-chem-element='1'>O</mi>
                            <mo data-changed='added' data-chem-equation-op='0'>&#x2063;</mo>
                            <msup data-chem-formula='4'>
                                <mi mathvariant='normal' data-split='true' data-chem-element='1'>H</mi>
                                <mo>-</mo>
                            </msup>
                            <mo data-changed='added' data-chem-equation-op='0'>&#x2063;</mo>
                            <mrow data-changed='added' data-chem-equation='3'>
                                <mo stretchy='false'>(</mo>
                                <mtext>aq</mtext>
                                <mo stretchy='false'>)</mo>
                            </mrow>
                        </mrow>
                    </mrow>
                    <mo data-chem-equation-op='1'>+</mo>
                    <msup data-chem-formula='6'>
                        <mi data-merged='true' data-chem-element='3'>Cu</mi>
                        <mrow data-chem-equation='3'>
                            <mn>2</mn>
                            <mo>+</mo>
                        </mrow>
                    </msup>
                </mrow>
            </math>
           ";
        are_strs_canonically_equal_result(test, target, &[])
    }
    
    #[test]
    fn mtd_assert_bug_393() -> Result<()> {
        let test = r#"
        <math display="block">
            <mtable>
                <mtr>
                <mtd>
                    <mrow>
                    <mi>A</mi>
                    <mi>c</mi>
                    </mrow>
                </mtd>
                <mtd>
                    <mi>A</mi>
                    <mfenced>
                    <mtable>
                        <mtr>
                        <mtd>
                            <mrow>
                            <mi>c</mi>
                            <mi>n</mi>
                            </mrow>
                        </mtd>
                        </mtr>
                    </mtable>
                    </mfenced>
                </mtd>
                </mtr>
            </mtable>
        </math>"#;
        let target = "
        <math display='block'>
            <mtable>
            <mtr>
                <mtd>
                <mi>A</mi>
                <mi>c</mi>
                </mtd>
                <mtd>
                <mrow data-changed='added'>
                    <mi>A</mi>
                    <mo data-changed='added'>&#x2061;</mo>
                    <mrow>
                    <mo data-changed='from_mfenced'>(</mo>
                    <mtable>
                        <mtr>
                        <mtd>
                            <mrow>
                            <mi>c</mi>
                            <mo data-changed='added'>&#x2062;</mo>
                            <mi>n</mi>
                            </mrow>
                        </mtd>
                        </mtr>
                    </mtable>
                    <mo data-changed='from_mfenced'>)</mo>
                    </mrow>
                </mrow>
                </mtd>
            </mtr>
            </mtable>
        </math>";
        are_strs_canonically_equal_result(test, target, &[])
    }

    #[test]
    fn deeply_nested_script_bases() -> Result<()> {
        // A script nested in the base of a script, such as ((x^2)^2)^2..., used to take time exponential in the depth (#1206):
        //   each level scored its base twice. With 24 levels, that took several seconds (much more in a debug build);
        //   it should now take a few milliseconds.
        crate::interface::set_rules_dir(crate::abs_rules_dir_path())?;
        for script in ["msup", "msub"] {
            let mut tower = "<mi>x</mi>".to_string();
            for _ in 0..24 {
                tower = format!("<{script}>{tower}<mn>2</mn></{script}>");
            }
            let start = std::time::Instant::now();
            crate::interface::set_mathml(format!("<math>{tower}</math>"))?;
            let elapsed = start.elapsed();
            assert!(elapsed < std::time::Duration::from_secs(2), "{script} tower took {elapsed:?}");
        }
        return Ok( () );
    }

    #[test]
    fn from_mathml_attr_in_input() -> Result<()> {
        // If the input has MathCAT's own "data-from-mathml" attribute, looking for chemical elements used to recurse until
        //   the stack overflowed, which ends the program. These should just return some canonical form.
        crate::interface::set_rules_dir(crate::abs_rules_dir_path())?;
        for expr in [
            "<math><msup data-from-mathml='mrow'><mi>x</mi><mn>2</mn></msup></math>",
            "<math><msubsup data-from-mathml='mrow'><mi>x</mi><mn>1</mn><mn>2</mn></msubsup></math>",
            "<math><mover data-from-mathml='mrow'><mi>x</mi><mo>^</mo></mover></math>",
            "<math><mn data-from-mathml='mrow'>12°</mn></math>",
        ] {
            crate::interface::set_mathml(expr)?;
        }
        return Ok( () );
    }

    #[test]
    fn probability_is_not_chemistry() -> Result<()> {
        // "P(Y" was taken for the short formula "PY" because the "(" between the elements was ignored.
        // The "(" was then parsed as a chemical bond, so it wasn't grouped with its ")".
        let test = "<math><mi>P</mi><mo>(</mo><mi>Y</mi><mo>=</mo><mn>1</mn><mo>)</mo></math>";
        let target = "<math><mrow><mi>P</mi><mo data-function-guess='true'>&#x2062;</mo>
            <mrow><mo>(</mo><mrow><mi>Y</mi><mo>=</mo><mn>1</mn></mrow><mo>)</mo></mrow></mrow></math>";
        return are_strs_canonically_equal_result(test, target, &["data-changed"]);
    }

    #[test]
    fn conditional_probability_is_not_chemistry() -> Result<()> {
        // Same as "P(Y = 1)" (all the letters are chemical elements or "X"), but with a bar that means "given"
        let test = "<math><mi>P</mi><mo>(</mo><mi>Y</mi><mo>=</mo><mn>1</mn><mo>|</mo><mi>X</mi><mo>=</mo><mn>2</mn><mo>)</mo></math>";
        let target = "<math><mrow><mi>P</mi><mo data-function-guess='true'>&#x2062;</mo>
            <mrow><mo>(</mo>
                <mrow><mrow><mi>Y</mi><mo>=</mo><mn>1</mn></mrow><mo>|</mo><mrow><mi>X</mi><mo>=</mo><mn>2</mn></mrow></mrow>
            <mo>)</mo></mrow></mrow></math>";
        return are_strs_canonically_equal_result(test, target, &["data-changed"]);
    }

    #[test]
    fn single_bond_with_dashes() -> Result<()> {
        // The line for a single bond is often a longer dash. All of them should become "-", with or without the intent, so that they are
        //   spoken and brailled as a bond.
        crate::interface::set_rules_dir(crate::abs_rules_dir_path())?;
        for start in ["<math>", "<math intent=':chemical-formula'>"] {
            for dash in ["-", "\u{2212}", "\u{2010}", "\u{2013}", "\u{2014}", "\u{2015}", "\u{2500}"] {
                let result = crate::interface::set_mathml(format!("{start}<mi>C</mi><msub><mi>H</mi><mn>3</mn></msub>
                    <mo>{dash}</mo><mi>C</mi><msub><mi>H</mi><mn>3</mn></msub></math>"))?;
                assert!(result.contains("<mo data-chemical-bond='true' data-chem-formula-op='1' id="), "{dash}: {result}");
                assert!(result.contains(">-</mo>"), "{dash}: {result}");
            }
        }
        return Ok( () );
    }

    #[test]
    fn dash_is_not_changed_outside_of_chemistry() -> Result<()> {
        // "a–b" isn't chemistry, so the en dash must be kept
        let test = "<math><mi>a</mi><mo>–</mo><mi>b</mi></math>";
        let target = "<math><mrow data-changed='added'><mi>a</mi><mo>–</mo><mi>b</mi></mrow></math>";
        return are_strs_canonically_equal_result(test, target, &[]);
    }

    #[test]
    fn minus_sign_is_not_bond() -> Result<()> {
        // A dash is a minus sign and not a bond if it is in a script or if a number comes after it
        crate::interface::set_rules_dir(crate::abs_rules_dir_path())?;
        for formula in ["<msub><mi>C</mi><mrow><mi>n</mi><mo>-</mo><mi>m</mi></mrow></msub><mi>H</mi>",
                        "<mn>2</mn><msub><mi>H</mi><mn>2</mn></msub><mi>O</mi><mo>-</mo><mn>57</mn>"] {
            let result = crate::interface::set_mathml(format!("<math intent=':chemical-formula'>{formula}</math>"))?;
            assert!(!result.contains(CHEMICAL_BOND), "{result}");
        }
        return Ok( () );
    }

    #[test]
    fn dative_bond_or_reaction_arrow() -> Result<()> {
        // In a formula, an arrow is a dative bond unless there is a "+" or a coefficient. In an equation, it has to be in brackets.
        crate::interface::set_rules_dir(crate::abs_rules_dir_path())?;
        let ammonia = "<msub><mi>H</mi><mn>3</mn></msub><mi>N</mi>";
        for (is_bond, mathml) in [
            (true, format!("<math intent=':chemical-formula'>{ammonia}<mo>→</mo><mi>H</mi></math>")),
            (true, format!("<math intent=':chemical-equation'><mi>H</mi><mo>+</mo><mo>[</mo>{ammonia}<mo>→</mo><mi>H</mi><mo>]</mo></math>")),
            (false, format!("<math intent=':chemical-equation'>{ammonia}<mo>→</mo><mi>H</mi></math>")),
            (false, format!("<math intent=':chemical-formula'>{ammonia}<mo>→</mo><mi>N</mi><mo>+</mo><mi>H</mi></math>")),
            (false, format!("<math intent=':chemical-formula'>{ammonia}<mo>→</mo><mn>3</mn><mi>H</mi></math>")),
        ] {
            let result = crate::interface::set_mathml(mathml.clone())?;
            assert_eq!(is_bond, result.contains(CHEMICAL_BOND), "{mathml}: {result}");
        }
        return Ok( () );
    }

    #[test]
    fn undo_split_with_prescript() -> Result<()> {
        // "BC" is split into "B" and "C" in case it is chemistry, and "₆" becomes a prescript of "B".
        // Undoing that must put "₆" on "BC" whichever script "BC" has (it was a crash unless "BC" had two scripts).
        use crate::are_strs_canonically_equal_result;
        let prescript = "<msub><mrow/><mn>6</mn></msub>";
        let expected = |scripts: &str| {
            return format!("<math><mmultiscripts><mi>BC</mi>{scripts}<mprescripts/><mn>6</mn><none/></mmultiscripts></math>");
        };
        are_strs_canonically_equal_result(&format!("<math>{prescript}<msub><mi>BC</mi><mn>2</mn></msub></math>"), &expected("<mn>2</mn><none/>"), &[])?;
        are_strs_canonically_equal_result(&format!("<math>{prescript}<msup><mi>BC</mi><mn>2</mn></msup></math>"), &expected("<none/><mn>2</mn>"), &[])?;
        return are_strs_canonically_equal_result(
            &format!("<math>{prescript}<msubsup><mi>BC</mi><mn>2</mn><mn>3</mn></msubsup></math>"), &expected("<mn>2</mn><mn>3</mn>"), &[]);
    }

    #[test]
    fn deeply_nested_tables() -> Result<()> {
        // Tables in table cells next to chemical elements used to take time exponential in the depth:
        //   each table was scanned again every time something containing it was scored.
        //   With 10 levels, that took several seconds in a release build; it should now take a few milliseconds.
        // The table marks used while scanning must not be left in the result.
        crate::interface::set_rules_dir(crate::abs_rules_dir_path())?;
        let mut nested = "<mi>x</mi>".to_string();
        for _ in 0..10 {
            nested = format!("<mtable><mtr><mtd><mi>H</mi><mo>+</mo>{nested}</mtd></mtr></mtable>");
        }
        let start = std::time::Instant::now();
        let result = crate::interface::set_mathml(format!("<math>{nested}</math>"))?;
        let elapsed = start.elapsed();
        assert!(elapsed < std::time::Duration::from_secs(2), "nested tables took {elapsed:?}");
        assert!(!result.contains(CHEM_TABLE_SCANNED), "{result}");
        return Ok( () );
    }

}
