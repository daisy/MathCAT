//! Navigation is controlled by a `Navigation_Rules.yaml` file in conjunction with preferences.
//! See preference documentation for more info on navigation preferences.
#![allow(clippy::needless_return)]

use std::cell::{Ref, RefCell, RefMut};
use std::collections::{HashMap, HashSet};
use sxd_xpath_no_unsafe::context::Evaluation;
use sxd_xpath_no_unsafe::Value;
use sxd_document_no_unsafe::dom::{Document, Element};
use sxd_document_no_unsafe::Package;
use std::fmt;
use sxd_document_no_unsafe::as_str;
use crate::canonicalize::{name, get_parent};
use crate::pretty_print::mml_to_string;
use crate::speech::{NAVIGATION_RULES, CONCAT_INDICATOR, CONCAT_STRING, SpeechRules, SpeechRulesWithContext};
use crate::infer_intent::add_fixity_children;
use crate::interface::copy_mathml;
use crate::tts::TTS;
#[cfg(not(target_family = "wasm"))]
use std::time::Instant;
use crate::errors::*;
use phf::phf_set;
use log::{debug};

pub const ID_OFFSET: &str = "data-id-offset";

const MAX_PLACE_MARKERS: usize = 10;

thread_local!{
    /// The current set of navigation rules
    pub static NAVIGATION_STATE: RefCell<NavigationState> =
            RefCell::new( NavigationState::new() );
}

pub static NAV_COMMANDS: phf::Set<&str> = phf_set! {
    "MovePrevious", "MoveNext", "MoveStart", "MoveEnd", "MoveLineStart", "MoveLineEnd", 
    "MoveCellPrevious", "MoveCellNext", "MoveCellUp", "MoveCellDown", "MoveColumnStart", "MoveColumnEnd", 
    "ZoomIn", "ZoomOut", "ZoomOutAll", "ZoomInAll", 
    "MoveLastLocation", 
    "ReadPrevious", "ReadNext", "ReadCurrent", "ReadCellCurrent", "ReadStart", "ReadEnd", "ReadLineStart", "ReadLineEnd", 
    "DescribePrevious", "DescribeNext", "DescribeCurrent", 
    "WhereAmI", "WhereAmIAll", 
    "ToggleZoomLockUp", "ToggleZoomLockDown", "ToggleSpeakMode", 
    "Exit", 
    "MoveTo0","MoveTo1","MoveTo2","MoveTo3","MoveTo4","MoveTo5","MoveTo6","MoveTo7","MoveTo8","MoveTo9",
    "Read0","Read1","Read2","Read3","Read4","Read5","Read6","Read7","Read8","Read9",
    "Describe0","Describe1","Describe2","Describe3","Describe4","Describe5","Describe6","Describe7","Describe8","Describe9",
    "SetPlacemarker0","SetPlacemarker1","SetPlacemarker2","SetPlacemarker3","SetPlacemarker4","SetPlacemarker5","SetPlacemarker6","SetPlacemarker7","SetPlacemarker8","SetPlacemarker9",
};

#[derive(Clone, PartialEq, Debug)]
struct NavigationPosition {
    current_node: String,           // id of current node
    current_node_offset: usize,     // for a node that intent made, its data-id-offset; for other leaves, char offset in leaf (default = 0)
}

#[derive(Clone, Debug)]
struct NavigationHistoryEntry {
    position: NavigationPosition,
    command: &'static str,
    // When on an elementary math line (msline), this is the column of the cell we came from so we can return to that column.
    // It is empty if we aren't on a line or didn't get there from a cell.
    column: String,
    // True if `position` is a node that intent made (see `set_id_offsets`). It has the id of the MathML element it came from,
    // so if that element is a leaf, its offset could otherwise be mistaken for a character in it.
    // It is found when the position is pushed, so the intent tree doesn't need to be made again to tell (see `is_made_by_intent`).
    made_by_intent: bool,
}

impl fmt::Display for NavigationPosition {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        return write!(f, "{}[+{}]", self.current_node, self.current_node_offset);
    }
}

const ILLEGAL_NODE_ID: &str = "!not set";     // an illegal 'id' value
impl Default for NavigationPosition {
    fn default() -> Self {
        NavigationPosition {
            current_node: ILLEGAL_NODE_ID.to_string(),
            current_node_offset: 0
        }
     }
}


#[derive(Debug, Clone)]
pub struct NavigationState {
    history: Vec<NavigationHistoryEntry>,       // positions and commands, so we can undo them
    place_markers: [NavigationPosition; MAX_PLACE_MARKERS],
    where_am_i: NavigationPosition,             // current 'where am i' location

    #[cfg(target_family = "wasm")]
    where_am_i_start_time: usize,               // FIX: for web
    #[cfg(not(target_family = "wasm"))]
    where_am_i_start_time: Instant,
    mode: String,                               // one of "Character", "Simple", or "Enhanced"
    speak_overview: bool,                       // true => describe after move; false => (standard) speech rules
}

impl fmt::Display for NavigationState {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        writeln!(f, "NavigationState{{")?;
        write!(f, "  Position Stack: ")?;
        for (i, entry) in self.history.iter().enumerate() {
            write!(f, "{}{}", if i==0 {""} else {", "}, entry.position)?;
        }
        writeln!(f)?;
        write!(f, "  Command Stack: ")?;
        for (i, entry) in self.history.iter().enumerate() {
            write!(f, "{}{}", if i==0 {""} else {", "}, entry.command)?;
        }
        writeln!(f)?;
        writeln!(f, "  where_am_i: {}, start_time: {:?}", self.where_am_i, self.where_am_i_start_time)?;
        writeln!(f, "  mode: {}, speak_overview: {}", self.mode, self.speak_overview)?;
        writeln!(f, "}}")?;
        return Ok( () );
    }
}

impl NavigationState {
    fn new() -> NavigationState {
        return NavigationState {
            history: Vec::with_capacity(1024),
            place_markers: Default::default(),
            where_am_i: NavigationPosition::default(),
            // FIX: figure this out for the web
            #[cfg(target_family = "wasm")]
            where_am_i_start_time: 0,           // FIX: for web
            #[cfg(not(target_family = "wasm"))]
            where_am_i_start_time: Instant::now(),      // need to give it some value, and "default()" isn't an option
            mode: "".to_string(),                       // set latter when we have some context
            speak_overview: false,                      // set latter when we have some context
        };
    }

    pub fn reset(&mut self) {
        self.history.clear();
        self.where_am_i = NavigationPosition::default();
        self.reset_start_time()
    }

    /// Reset for a new expression: also forget the placemarkers, whose ids belong to the old expression (issue #1317).
    pub fn reset_for_new_expression(&mut self) {
        self.reset();
        self.place_markers = Default::default();
    }


    // defining reset_start_time because of the following message if done inline
    // attributes on expressions are experimental
    // see issue #15701 <https://github.com/rust-lang/rust/issues/15701> for more information
    #[cfg(target_family = "wasm")]
    fn reset_start_time(&mut self) {
         self.where_am_i_start_time = 0;
    }

    #[cfg(not(target_family = "wasm"))]
    fn reset_start_time(&mut self) {
         self.where_am_i_start_time = Instant::now();      // need to give it some value, and "default()" isn't an option
    }


    /// Push a position that is in the MathML (not a node that intent made).
    fn push(&mut self, position: NavigationPosition, command: &'static str) {
        self.push_position(position, command, false);
    }

    /// Push a position; `made_by_intent` is true if it is a node that intent made (see `NavigationHistoryEntry`).
    fn push_position(&mut self, position: NavigationPosition, command: &'static str, made_by_intent: bool) {
        self.history.push(NavigationHistoryEntry { position, command, column: "".to_string(), made_by_intent });
    }

    fn pop(&mut self) -> Option<NavigationHistoryEntry> {
        return self.history.pop();
    }

    fn top(&self) -> Option<&NavigationHistoryEntry> {
        return self.history.last();
    }

    /// The MathML element of the navigation node and the character offset in it.
    /// It is an error if the navigation node is one that intent made (it is not in the MathML).
    pub fn get_navigation_mathml<'a>(&self, mathml: Element<'a>) -> Result<(Element<'a>, usize)> {
        if self.history.is_empty() {
            return Ok( (mathml, 0) );
        } else {
            let top = self.top().unwrap();
            let position = &top.position;
            return match get_node_by_id(mathml, position) {
                Some(found) if !top.made_by_intent => Ok( (found, position.current_node_offset) ),
                _ => bail!("internal error: id '{}' (offset {}) was not found in mathml:\n{}",
                                position.current_node, position.current_node_offset, mml_to_string(mathml)),
            };
        }
    }

    /// Like `get_navigation_mathml`, but if the navigation node is one that intent made, the MathML element it came from
    /// (it has the same id) is returned (with offset 0).
    pub fn get_navigation_mathml_or_source<'a>(&self, mathml: Element<'a>) -> Result<(Element<'a>, usize)> {
        if let Some(top) = self.top() {
            return match get_mathml_node(mathml, top) {
                Some(found) => Ok(found),
                None => bail!("internal error: id '{}' was not found in mathml:\n{}", top.position.current_node, mml_to_string(mathml)),
            };
        }
        return self.get_navigation_mathml(mathml);
    }

    /// The navigation node might only be in the intent tree (e.g., the left side of an equation in a system of equations,
    /// which intent groups). Return that intent node (as a string) if there is one. Its descendants have the ids of the MathML.
    /// In the intent tree, a node that intent made has the same id as the node it came from (see `set_id_offsets`).
    /// An id is used only once in the returned string: the second and later uses of an id (in document order) are removed.
    /// The node's offset (its `data-id-offset`) is returned with it.
    pub fn get_navigation_intent_mathml(&self, mathml: Element) -> Result<Option<(String, usize)>> {
        let Some(top) = self.top() else {
            return Ok(None);
        };
        let package = Package::new();      // the intent tree is made just for this, so it can be changed
        let intent = crate::speech::intent_from_mathml(mathml, package.as_document())?;
        return Ok(get_node_by_id(intent, &top.position).map(|node| {
            remove_duplicate_ids(node, &mut HashSet::new());
            (mml_to_string(node), top.position.current_node_offset)
        }));

        fn remove_duplicate_ids(element: Element, ids_seen: &mut HashSet<String>) {
            if let Some(id) = element.attribute_value("id") &&
               !ids_seen.insert(id.to_string()) {
                element.remove_attribute("id");
                element.remove_attribute(ID_OFFSET);    // it tells apart nodes with the same id
            }
            for child in element.children() {
                if let Some(child) = child.element() {
                    remove_duplicate_ids(child, ids_seen);
                }
            }
        }
    }

    /// The ids of the MathML elements to highlight for the navigation node, and the character to highlight (starting at 1)
    /// if there is one id and it is a leaf (0 means all of the elements).
    /// A node that intent made (e.g., `v₀` in `v₀²`) is not displayed: the elements in it are highlighted (`v` and `0`),
    /// in document order. If there are none (e.g., a literal in an intent), the element it came from is highlighted.
    /// Navigation can't move by character in a node that intent made, so a character is only given for a MathML leaf.
    pub fn get_navigation_highlight_ids(&self, mathml: Element) -> Result<(Vec<String>, usize)> {
        let Some(top) = self.top() else {
            return Ok( (vec![mathml.attribute_value("id").map(|id| id.to_string()).unwrap_or_default()], 0) );
        };
        let position = &top.position;
        if !top.made_by_intent {
            return Ok( (vec![position.current_node.clone()], position.current_node_offset) );
        }

        let package = Package::new();
        let intent = crate::speech::intent_from_mathml(mathml, package.as_document())?;
        let mut mathml_names = HashMap::new();
        add_names(mathml, &mut mathml_names);
        let mut displayed_ids = HashSet::new();
        if let Some(node) = get_node_by_id(intent, position) {
            for child in node.children() {
                if let Some(child) = child.element() {
                    add_displayed_ids(child, &mathml_names, &mut displayed_ids);
                }
            }
        }
        if displayed_ids.is_empty() {
            return Ok( (vec![position.current_node.clone()], 0) );
        }
        let mut ids = Vec::with_capacity(displayed_ids.len());
        add_in_document_order(mathml, &displayed_ids, &mut ids);
        return Ok( (ids, 0) );

        /// Map the ids in `mathml` to the names of their elements.
        fn add_names(mathml: Element, names: &mut HashMap<String, String>) {
            if let Some(id) = mathml.attribute_value("id") {
                names.insert(id.to_string(), name(mathml).to_string());
            }
            for child in mathml.children() {
                if let Some(child) = child.element() {
                    add_names(child, names);
                }
            }
        }

        /// Add the ids of the MathML elements that are displayed in the intent node `intent`.
        /// A node that intent made has the id of the element it came from and a `data-id-offset` (see `set_id_offsets`).
        /// An intent node for a MathML element has no offset, unless it is a second copy of an argument (e.g., `$a` in
        /// `f($a, g($a))`), and then it has the element's name. Other nodes are not displayed, but their children might be.
        fn add_displayed_ids(intent: Element, mathml_names: &HashMap<String, String>, ids: &mut HashSet<String>) {
            if let Some(id) = intent.attribute_value("id") &&
               let Some(mathml_name) = mathml_names.get(as_str!(id)) &&
               (id_offset(intent).is_none() || mathml_name == as_str!(name(intent))) {
                ids.insert(id.to_string());
                return;
            }
            for child in intent.children() {
                if let Some(child) = child.element() {
                    add_displayed_ids(child, mathml_names, ids);
                }
            }
        }

        /// Add the ids in `displayed_ids` to `ids` in document order, leaving out those inside an element that is already added.
        fn add_in_document_order(mathml: Element, displayed_ids: &HashSet<String>, ids: &mut Vec<String>) {
            if let Some(id) = mathml.attribute_value("id") &&
               displayed_ids.contains(as_str!(id)) {
                ids.push(id.to_string());
                return;
            }
            for child in mathml.children() {
                if let Some(child) = child.element() {
                    add_in_document_order(child, displayed_ids, ids);
                }
            }
        }
    }

    pub fn get_navigation_mathml_id(&self, mathml: Element) -> (String, usize) {
        if self.history.is_empty() {
            return (mathml.attribute_value("id").unwrap().to_string(), 0);
        } else {
            let position = &self.top().unwrap().position;
            return (position.current_node.clone(), position.current_node_offset);
        }
    }

    fn init_navigation_context(&self, context: &mut sxd_xpath_no_unsafe::Context, command: &'static str,
                               nav_state_top: Option<&NavigationHistoryEntry>) {
        context.set_variable("NavCommand", command);

        if command == "WhereAmI" && self.where_am_i == NavigationPosition::default() {
            context.set_variable("NavNode", self.where_am_i.current_node.as_str());
            context.set_variable("NavNodeOffset", self.where_am_i.current_node_offset as f64);
        } else {
            let position = &self.history.last().unwrap().position;
            context.set_variable("NavNode", position.current_node.as_str());
            context.set_variable("NavNodeOffset", position.current_node_offset as f64);
        }

        // get the index from command (e.g., '3' in 'SetPlacemarker3 or MoveTo3' and set 'PlaceMarker' to it's position)
        if command.ends_with(|ch: char| ch.is_ascii_digit()) {
            let index = convert_last_char_to_number(command);
            let position = &self.place_markers[index];
            context.set_variable("PlaceMarkerIndex", index as f64);
            context.set_variable("PlaceMarker", position.current_node.as_str());
            context.set_variable("PlaceMarkerOffset", position.current_node_offset as f64);
        }
           
        context.set_variable("Overview", self.speak_overview);
        context.set_variable("ReadZoomLevel", (if self.mode == "Enhanced" {-1} else {1}) as f64);
        context.set_variable("MatchCounter", 0 as f64);

        if command == "MoveLastLocation" {
            let previous_command = match nav_state_top {
                None => "None",
                Some(entry) => entry.command,
            };
            context.set_variable("PreviousNavCommand", previous_command);
        }

        // used by nav rules for speech -- needs an initial value so tests don't fail
        context.set_variable("SayCommand", "" );
        context.set_variable("IsToggle", command.starts_with("Toggle"));    // these commands don't move
        // the direction of the command (for the rules that handle both directions)
        context.set_variable("IsNext", matches!(command, "MoveNext" | "MoveCellNext" | "ReadNext" | "DescribeNext"));
        context.set_variable("IsDown", command == "MoveCellDown");
        context.set_variable("NavColumn", self.top().map_or("", |entry| entry.column.as_str()));
        context.set_variable("Move2D", "" );
        context.set_variable("EdgePhrase", "" );           // set when a command can't be done because of an edge (see say-cannot-move)
        context.set_variable("SpeakExpression", true );    // default is to speak the expr after navigation
        return;
    }
}

// convert the last digit of a Placemarker command to an integer
fn convert_last_char_to_number(str: &str) -> usize {
    let last_char = str.as_bytes()[str.len()-1];
    assert!( last_char.is_ascii_digit() );
    return (last_char - b'0') as usize;
}

/// Get the node associated with a `NavigationPosition`.
/// This can be called on an intent tree. A node that intent made has the id of the node it came from and a
/// `data-id-offset` (see `set_id_offsets`), and it is only found with that offset.
/// Otherwise, a leaf is found with any offset (a non-zero offset is a character in it), and other elements only with offset 0.
/// (An intent that renames a leaf (gcd -> greatest-common-divisor) has the leaf's id: a non-zero offset is a character in the leaf.)
fn get_node_by_id<'a>(mathml: Element<'a>, pos: &NavigationPosition) -> Option<Element<'a>> {
    let offset = pos.current_node_offset.to_string();
    let found = find_node(mathml, &pos.current_node, &|element| element.attribute_value(ID_OFFSET).as_deref().unwrap_or("0") == offset);
    if found.is_some() || pos.current_node_offset == 0 {
        return found;
    }
    return find_node(mathml, &pos.current_node,
                     &|element| element.attribute_value(ID_OFFSET).is_none() && crate::xpath_functions::is_leaf(element));

    fn find_node<'a>(mathml: Element<'a>, id: &str, is_match: &dyn Fn(Element) -> bool) -> Option<Element<'a>> {
        if mathml.attribute_value("id").is_some_and(|mathml_id| mathml_id == id) && is_match(mathml) {
            return Some(mathml);
        }
        for child in mathml.children() {
            if let Some(child) = child.element() &&
               let Some(found) = find_node(child, id, is_match) {
                return Some(found);
            }
        }
        return None;
    }
}

/// Get the node that intent made with `id` and `offset` (see `set_id_offsets`).
/// Returns None if there isn't one: then a non-zero `offset` is a character in the leaf with that `id`.
pub fn get_node_made_by_intent<'a>(mathml: Element<'a>, id: &str, offset: usize) -> Option<Element<'a>> {
    if offset == 0 {
        return None;
    }
    let pos = NavigationPosition { current_node: id.to_string(), current_node_offset: offset };
    return get_node_by_id(mathml, &pos).filter(|node| id_offset(*node).is_some());
}

/// True if `pos` is a node that intent made (see `set_id_offsets`). Its id is the id of the MathML element it came from,
/// so if that element is a leaf, `pos` could otherwise be mistaken for a character in it.
/// `mathml` must be the math element that was set. This makes the intent tree, so it is only used when a position comes
/// from outside of navigation: navigation remembers it for the positions it pushes (see `NavigationHistoryEntry`).
fn is_made_by_intent(mathml: Element, pos: &NavigationPosition) -> Result<bool> {
    if pos.current_node_offset == 0 {
        return Ok(false);
    }
    let package = Package::new();
    let intent = crate::speech::intent_from_mathml(mathml, package.as_document())?;
    return Ok(get_node_by_id(intent, pos).is_some_and(|node| node.attribute_value(ID_OFFSET).is_some()));
}

/// Return the MathML element at `pos` and the character offset in it. A node that intent made is not in the MathML
/// (e.g., `indexed-by` in `power(indexed-by(v, 0), 2)` for `v₀²`): it has the id of the element it came from, so that element
/// is returned (with offset 0). Returns None if the id is not in the MathML.
fn get_mathml_node<'m>(mathml: Element<'m>, entry: &NavigationHistoryEntry) -> Option<(Element<'m>, usize)> {
    let pos = &entry.position;
    if pos.current_node_offset > 0 &&
       !entry.made_by_intent &&
       let Some(node) = get_node_by_id(mathml, pos) {
        return Some( (node, pos.current_node_offset) );
    }
    let start_of_node = NavigationPosition { current_node: pos.current_node.clone(), current_node_offset: 0 };
    return get_node_by_id(mathml, &start_of_node).map(|node| (node, 0));
}

/// Search the mathml for the id and set the navigation node to that id
/// Resets the navigation stack
pub fn set_navigation_node_from_id(mathml: Element, id: &str, offset: usize) -> Result<()> {
    let pos = NavigationPosition { current_node: id.to_string(), current_node_offset: offset };
    // a node that intent made is not in the MathML unless the element it came from is a leaf (see `get_node_by_id`)
    let made_by_intent = is_made_by_intent(mathml, &pos)?;
    if made_by_intent || get_node_by_id(mathml, &pos).is_some() {
        return NAVIGATION_STATE.with(|nav_state| {
            let mut nav_state = nav_state.borrow_mut();
            nav_state.reset();
            nav_state.push_position(pos, "None", made_by_intent);
            return Ok( () );
        })
    } else {
        bail!("Id {} not found in MathML {}", id, mml_to_string(mathml));
    }
}

/// Get's the Nav Node from the context, with some exceptions such as Toggle commands where it isn't set.
/// Note: mathml can be any node. It isn't really used but some Element needs to be part of Evaluate().
fn get_nav_node<'c>(context: &sxd_xpath_no_unsafe::Context<'c>, var_name: &str, mathml: Element<'c>, intent: Element<'c>, start_node: Element<'c>, command: &str, nav_mode: &str) -> Result<NavigationPosition> {
    let raw_start_id = start_node.attribute_value("id");
    let start_id = raw_start_id.as_deref().unwrap_or_default();
    if command.starts_with("Toggle") {
        return Ok( NavigationPosition { current_node: start_id.to_string(), current_node_offset: id_offset(start_node).unwrap_or_default() } );
    } else {
        let nav_node = context_get_variable(context, var_name, intent)
                .with_context(|| format!("When trying to {} starting at id={} in {} mode",
                                                command, start_node.attribute_value("id").as_deref().unwrap_or_default(), nav_mode))?;
        let offset = context_get_int_variable(context, "NavNodeOffset", intent)?;
        // NavNode is usually set to the id of an element (e.g., "@id"). If intent made that element, other elements have the
        // same id, and its offset tells it apart (NavNodeOffset is only a character in a leaf). An element with children has
        // no characters, so its offset is 0.
        let offset = match context_get_attribute_element(context, var_name, intent) {
            Some(element) => match id_offset(element) {
                Some(element_offset) => element_offset,
                None if element.children().iter().any(|child| child.element().is_some()) => 0,
                None => offset,
            },
            // NavNode is still where the command started (e.g., the command doesn't move)
            None if nav_node == start_id && offset == 0 && let Some(start_offset) = id_offset(start_node) => start_offset,
            None => offset,
        };
        let position = NavigationPosition { current_node: nav_node, current_node_offset: offset };
        if offset > 0 {
            // if we moved, the offset might be left over from where we were (e.g., zooming all the way out from inside of a number)
            let is_position = |position: &NavigationPosition| get_node_by_id(intent, position).is_some() || get_node_by_id(mathml, position).is_some();
            let start_of_node = NavigationPosition { current_node: position.current_node.clone(), current_node_offset: 0 };
            if !is_position(&position) && is_position(&start_of_node) {
                return Ok(start_of_node);
            }
        }
        return Ok(position);
    }
}



// FIX: think of a better place to put this, and maybe a better interface
/// Note: mathml can be any node. It isn't really used but some Element needs to be part of Evaluate().
/// If the context variable has String, Number, or Boolean xpath value, return it as a string. Otherwise it is an error
pub fn context_get_variable<'c>(context: &sxd_xpath_no_unsafe::Context<'c>, var_name: &str, mathml: Element<'c>) -> Result<String> {
    // This is slightly roundabout because Context doesn't expose a way to get the values.
    // Instead, we create an "Evaluation", which is just one level of indirection.
    use sxd_xpath_no_unsafe::nodeset::Node;
    let evaluation = Evaluation::new(context, Node::Element(mathml));
    return match evaluation.value_of(var_name.into()) {
        Some(value) => match value {
            Value::String(s) => Ok(s.clone()),
            Value::Number(f) => Ok(f.to_string()),
            Value::Boolean(b) => Ok(format!("{b}")),    // "true" or "false"
            Value::Nodeset(nodes) => {
                if nodes.size() == 1 &&
                   let Some(attr) = nodes.document_order_first().unwrap().attribute() {
                        return Ok(attr.value().to_string());
                    };
                let mut error_message = format!("Variable '{var_name}' set somewhere in navigate.yaml is nodeset and not an attribute: ");
                if nodes.size() == 0 {
                    error_message += &format!("0 nodes (false) -- {} set to non-existent node in\n{}",
                                              var_name, mml_to_string(mathml));
                } else {
                    let singular = nodes.size()==1;
                    error_message += &format!("{} node{}. {}:",
                            nodes.size(),
                            if singular {""} else {"s"},
                            if singular {"Node is"} else {"Nodes are"});
                    nodes.document_order()
                        .iter()
                        .enumerate()
                        .for_each(|(i, node)| {
                            match node {
                                sxd_xpath_no_unsafe::nodeset::Node::Element(mathml) =>
                                    error_message += &format!("#{}:\n{}",i, mml_to_string(*mathml)),
                                _ => error_message += &format!("'{node:?}'"),
                            }   
                        })    
                };
                bail!(error_message);
            },
        },
        None => bail!("Could not find value for navigation variable '{}'", var_name),
    }
}

/// If the context variable is an attribute (e.g., NavNode is set to "@id"), return the element it is on.
fn context_get_attribute_element<'c>(context: &sxd_xpath_no_unsafe::Context<'c>, var_name: &str, mathml: Element<'c>) -> Option<Element<'c>> {
    use sxd_xpath_no_unsafe::nodeset::Node;
    let evaluation = Evaluation::new(context, Node::Element(mathml));
    if let Some(Value::Nodeset(nodes)) = evaluation.value_of(var_name.into()) &&
       nodes.size() == 1 &&
       let Some(attr) = nodes.document_order_first().unwrap().attribute() {
        return attr.parent();
    }
    return None;
}

/// The `data-id-offset` of `element` (set on nodes that intent made -- see `set_id_offsets`)
fn id_offset(element: Element) -> Option<usize> {
    return element.attribute_value(ID_OFFSET).and_then(|offset| offset.parse::<usize>().ok());
}

/// Wrapper around context_get_variable to get an integer variable
fn context_get_int_variable<'c>(context: &sxd_xpath_no_unsafe::Context<'c>, var_name: &str, mathml: Element<'c>) -> Result<usize> {
    let value = context_get_variable(context, var_name, mathml)?;
    return match value.parse::<usize>() {
        Ok(i) => Ok(i),
        Err(e) => bail!("Could not parse navigation variable '{}' with value '{}' as integer: {}", var_name, value, e),
    }
}

/// Given a key code along with the modifier keys, the current node is moved accordingly (or value reported in some cases).]
/// The spoken text for the new current node is returned.
pub fn do_mathml_navigate_key_press(mathml: Element,
            key: usize, shift_key: bool, control_key: bool, alt_key: bool, meta_key: bool) -> Result<String> {
    let command = key_press_to_command(key, shift_key, control_key, alt_key, meta_key)?;
    return do_navigate_command_string(mathml, command);
}

pub fn do_navigate_command_string(mathml: Element, nav_command: &'static str) -> Result<String> {   
    if nav_command == "Exit" {
        // forget where navigation has been, but keep the placemarkers
        NAVIGATION_STATE.with(|state| state.borrow_mut().reset());
        return Ok(String::new());
    }

    // first check to see if nav file has been changed -- don't bother checking in loop below
    NAVIGATION_RULES.with(|rules| {
        rules.borrow_mut().read_files()
    })?;

    if mathml.children().is_empty() {
        bail!("MathML has not been set -- can't navigate");
    };

    return NAVIGATION_STATE.with(|nav_state| {
        let mut nav_state = nav_state.borrow_mut();
        // debug!("MathML: {}", mml_to_string(mathml));
        if nav_state.history.is_empty() {
            // initialize to root node
            nav_state.push(NavigationPosition{
                current_node: mathml.attribute_value("id").unwrap().to_string(),
                current_node_offset: 0
            }, "None")
        };

        return NAVIGATION_RULES.with(|rules| {
            let rules = rules.borrow();
            let new_package = Package::new();
            let nav_package = Package::new();       // for the version of the intent tree that is navigated
            let mut rules_with_context = SpeechRulesWithContext::new(&rules, new_package.as_document(), "", 0);
            
            nav_state.mode = rules.pref_manager.as_ref().borrow().pref_to_string("NavMode");
            nav_state.speak_overview = rules.pref_manager.as_ref().borrow().pref_to_string("Overview") == "true";

            nav_state.init_navigation_context(rules_with_context.get_context(), nav_command, nav_state.top());
            
            // start navigation off at the right node
            // (the first entry is where navigation started -- there is nothing before that to go back to)
            if nav_command == "MoveLastLocation" && nav_state.history.len() > 1 {
                nav_state.pop();
                // Keep PreviousNavCommand from before the pop, but read the restored position.
                let restored = nav_state.top().unwrap();
                let context = rules_with_context.get_context();
                context.set_variable("NavNodeOffset", restored.position.current_node_offset as f64);
                context.set_variable("NavColumn", restored.column.as_str());
            }

            // If no speech happened for some calls, we try the call again (e.g, no speech for invisible times).
            // To prevent an infinite loop, we limit the number of tries.
            // Don't raise the limit if it is reached: the rules should skip what says nothing (see `IsNode::is_silent`).
            const LOOP_LIMIT: usize = 3;
            let start_len = nav_state.history.len();
            let mut cumulative_speech = String::with_capacity(120);
            // the intent tree (and the navigated copy of it) is built once, by the first try that needs it (see `apply_navigation_rules`)
            let mut intent_trees = None;
            for loop_count in 0..LOOP_LIMIT {
                let (speech, done) = apply_navigation_rules(mathml, nav_package.as_document(), nav_command, &rules, &mut rules_with_context, &mut nav_state, &mut intent_trees, loop_count, start_len)?;
                let speech = speech.trim();
                if !cumulative_speech.is_empty() && !speech.is_empty() {
                    cumulative_speech.push(' ');
                }
                cumulative_speech.push_str(speech);
                if done {
                    let (tts, rate) = {
                        let prefs = rules.pref_manager.borrow();
                        (prefs.get_tts(), prefs.pref_to_string("MathRate"))
                    };
                    if rate != "100" {
                        match tts {
                            TTS::SSML
                                if !cumulative_speech.starts_with("<prosody rate") => {
                                    cumulative_speech = format!("<prosody rate='{}%'>{}</prosody>", rate, cumulative_speech);
                                }
                            TTS::SAPI5
                                if !cumulative_speech.starts_with("<rate speed") => {
                                    cumulative_speech = format!(
                                        "<rate speed='{:.1}'>{}</rate>",
                                        10.0 * (0.01 * rate.parse::<f32>().unwrap_or(100.0)).log(3.0),
                                        cumulative_speech
                                    );
                                }
                            _ => (),  // do nothing
                        }
                    }
                    return Ok( rules.pref_manager.borrow().get_tts()
                                .merge_pauses(crate::speech::remove_optional_indicators(
                                    &cumulative_speech.replace(CONCAT_STRING, "")
                                                        .replace(CONCAT_INDICATOR, "")
                                                )
                                .trim_start_matches([' ', ',', ';']).trim_end_matches([' ', ',', ';'])) );   // e.g., the pause before a line
                }
            }
            bail!("Internal error: Navigation exceeded limit of number of times no speech generated
                   when attempting to {} in {} mode start at id={} in this MathML:\n{}.",
                   nav_command, nav_state.mode, nav_state.top().unwrap().position.current_node, mml_to_string(mathml));
        });
    });

    fn get_start_node<'m>(mathml: Element<'m>, nav_state: &RefMut<NavigationState>) -> Result<Element<'m>>  {
        let element = match nav_state.top() {
            None => {
                let nav_position = NavigationPosition { current_node: mathml.attribute_value("id").unwrap().to_string(), current_node_offset: 0 };
                get_node_by_id(mathml, &nav_position)
            },
            Some(entry) => get_node_by_id(mathml, &entry.position),
        };

        return match element {
            Some(node) => Ok(node),
            None => {
                bail!("Internal Error: didn't find id/offset '{:?}' while attempting to start navigation. MathML is\n{}",
                      nav_state.top().map(|entry| &entry.position), mml_to_string(mathml));
            }
        };
    }

    /// Character mode navigates the MathML, but after switching to Character mode, the current node might be one that
    /// intent made. Return the MathML element it came from (see `get_mathml_node`), or None if the current node is in the MathML.
    fn get_character_mode_start_node<'m>(mathml: Element<'m>, nav_state: &RefMut<NavigationState>) -> Result<Option<Element<'m>>> {
        let Some(entry) = nav_state.top() else {
            return Ok(None);
        };
        return Ok(match get_mathml_node(mathml, entry) {
            Some((node, offset)) if offset != entry.position.current_node_offset => Some(node),
            _ => None,
        });
    }

    /// One try of a navigation command.
    /// `intent_trees` is the intent tree and the version of it that is navigated (with `add_fixity_children`).
    /// They are built the first time a try needs them and reused by the later tries of the command:
    /// they only depend on the MathML and the preferences, and the navigation rules don't change them.
    /// (They are not built in Character mode, which navigates the MathML; the rules can change the mode between tries.)
    #[allow(clippy::too_many_arguments)]  // the state of one try of a navigation command; a struct just to pass it would be noise
    fn apply_navigation_rules<'c, 'm:'c>(mathml: Element<'m>, nav_document: Document<'m>, nav_command: &'static str,
            rules: &Ref<SpeechRules>, rules_with_context: &mut SpeechRulesWithContext<'c, '_, 'm>, nav_state: &mut RefMut<NavigationState>,
            intent_trees: &mut Option<(Element<'m>, Element<'m>)>, loop_count: usize, start_len: usize) -> Result<(String, bool)> {
        {
            let context = rules_with_context.get_context();
            context.set_variable("MatchCounter", loop_count as f64);
            nav_state.mode = context_get_variable(context, "NavMode", mathml)?;
        }

        let add_literal = nav_state.mode == "Character";
        let (intent, nav_intent) = if add_literal {
            (mathml, mathml)
        } else if let Some(trees) = *intent_trees {
            trees
        } else {
            let intent = crate::speech::intent_from_mathml(mathml, rules_with_context.get_document())?;
            // The order of nodes is only known for nodes that can be reached from the root of the document.
            // If this isn't attached to a root, xpaths such as "*" are in a random order when used for speech (e.g., "WhereAmI").
            // It needs its own document because a root can only have one element and 'intent' needs to be attached also.
            let nav_intent = add_fixity_children(copy_mathml(intent, nav_document), mathml);
            nav_document.root().append_child(nav_intent);
            *intent_trees = Some((intent, nav_intent));
            (intent, nav_intent)
        };

        // this needs the intent tree, so it is found before ":literal:" is added
        let character_mode_start_node = if add_literal {get_character_mode_start_node(mathml, nav_state)?} else {None};
        if character_mode_start_node.is_some() {
            // the offset was that of a node that intent made, not a character in the start node
            rules_with_context.get_context().set_variable("NavNodeOffset", 0.0);
        }

        // In Character mode, the MathML is spoken literally, so ":literal:" is added to its properties for this try.
        // The guard takes it off when the try ends, however it ends (an error included): otherwise it would stay on the
        // MathML, which is kept until the next `set_mathml`.
        let _literal_property = if add_literal {
            LiteralProperty::add(mathml)
        } else {
            None
        };
        // we should always find the start node.
        // however, if we were navigating by character, then switched the NavMode, the intent tree might not have that node in it
        let start_node = match character_mode_start_node.map_or_else(|| get_start_node(nav_intent, nav_state), Ok) {
            Ok(node) => node,
            Err(_) => {
                // find the node in the MathML and walk up to find a parent that has an id in both
                // (in Character mode, nav_intent is the MathML: get_character_mode_start_node() handles intent-only nodes)
                debug!("Could not find start_node in nav_intent -- trying mathml");
                let mut found_node = get_start_node(mathml, nav_state)?;
                // A character offset on a leaf is that leaf. Walking up to a shared ancestor
                // drops the offset, so zooming into "gcd" on an intent leaf could not move by character.
                let inside_leaf = crate::xpath_functions::is_leaf(found_node) &&
                    nav_state.top().is_some_and(|entry| entry.position.current_node_offset > 0);
                if !inside_leaf {
                    while name(found_node) != "math" {
                        found_node = get_parent(found_node);
                        // debug!("found_node:\n{}", mml_to_string(found_node));
                        let temp_pos = NavigationPosition {
                            current_node: found_node.attribute_value("id").as_deref().unwrap_or_default().to_string().clone(),
                            current_node_offset: found_node.attribute_value(ID_OFFSET).as_deref().unwrap_or_default().parse::<usize>().unwrap_or_default(),
                        };
                        if let Some(intent_node) = get_node_by_id(nav_intent, &temp_pos) {
                            found_node = intent_node;
                            break;
                        }
                    }
                }
                found_node
            }
        };

        // debug!("intent=\n{}", mml_to_string(intent));
        // debug!("nav intent=\n{}", mml_to_string(nav_intent));
        // debug!("start_node id={}\n{}", nav_state.top().unwrap().position.current_node.as_str(), mml_to_string(start_node));
        // if name(start_node) != "math" {
        //     let mut parent= get_parent(start_node);
        //     if name(parent) != "math" {
        //         parent = get_parent(parent);
        //     }
        //     debug!("parent or grandparent of start_node:\n{}", mml_to_string(parent));
        // }
        if id_offset(start_node).is_some() {
            // NavNodeOffset is a character in a leaf for the rules: intent made the start node, so it has no characters
            // (`get_nav_node` gets the offset of the node that the rules move to from that node)
            rules_with_context.get_context().set_variable("NavNodeOffset", 0.0);
        }
        let offset = context_get_int_variable(rules_with_context.get_context(), "NavNodeOffset", intent)?;
        rules_with_context.set_nav_node_offset(offset);
        let start_position = nav_state.top().unwrap().position.clone();
        debug!("starting nav_position: {}, start node ={}", start_position, name(start_node));

        let raw_speech_string = rules_with_context.match_pattern::<String>(start_node)
                    .context("Pattern match/replacement failure during math navigation!")?;
        let speech = rules.pref_manager.borrow().get_tts()
                    .merge_pauses(crate::speech::remove_optional_indicators(
                        &raw_speech_string.replace(CONCAT_STRING, "")
                                                .replace(CONCAT_INDICATOR, "")                            
                                    )
                    .trim());
        // debug!("Nav Speech: {}", speech);

        // FIX: add things that need to do a speech replacement based on some marker for "where am i" and others that loop ([Speak: id])???
        // what else needs to be done/set???

        // transfer some values that might have been set into the prefs
        let offset = context_get_int_variable(rules_with_context.get_context(), "NavNodeOffset", intent)?;
        rules_with_context.set_nav_node_offset(offset);
        let context = rules_with_context.get_context();
        nav_state.speak_overview = context_get_variable(context, "Overview", intent)? == "true";
        nav_state.mode = context_get_variable(context, "NavMode", intent)?;
        rules.pref_manager.as_ref().borrow_mut().set_user_prefs("NavMode", &nav_state.mode)?;
        rules.pref_manager.as_ref().borrow_mut().set_api_boolean_pref("Overview", nav_state.speak_overview);

        // debug!("context value of NavNodeOffset: {:?}", context_get_variable(context, "NavNodeOffset", intent)?);
        let mut nav_position = get_nav_node(context, "NavNode", mathml, intent, start_node, nav_command, &nav_state.mode)?;
        if nav_state.mode == "Character" &&
           get_node_by_id(nav_intent, &nav_position).is_some_and(|node| id_offset(node).is_some()) {
            // switched to Character mode on a node that intent made: Character mode navigates the MathML element it came from
            nav_position.current_node_offset = 0;
        }

        // after a command, we either read or describe the new location (part of state)
        // also some commands are DescribeXXX/ReadXXX, so we need to look at the commands also
        let use_read_rules = if nav_command.starts_with("Read") {
            true
        } else if nav_command.starts_with("Describe") {
            false
        } else {
            !nav_state.speak_overview
        };

        debug!("after match nav_position: {}", nav_position);
        // (a node that navigation added for an operator is only in nav_intent -- see `add_fixity_children`)
        let nav_mathml = get_node_by_id(intent, &nav_position).or_else(|| get_node_by_id(nav_intent, &nav_position));
        // the column only needs to be remembered while on a line -- cells know what column they are in
        let column = if nav_mathml.is_some_and(|element| name(element) == "msline") {
            context_get_variable(context, "NavColumn", intent)?
        } else {
            "".to_string()
        };

        // push the new location on the stack (moving along a line changes the column, but not the node)
        let top = nav_state.top().unwrap();
        let is_new_position = nav_position != top.position || (!column.is_empty() && column != top.column);
        if nav_position != NavigationPosition::default() && is_new_position {
            // (in Character mode, nav_intent is the MathML, so nothing in it was made by intent)
            let made_by_intent = nav_position.current_node_offset > 0 &&
                get_node_by_id(nav_intent, &nav_position).is_some_and(|node| id_offset(node).is_some());
            nav_state.push_position(nav_position.clone(), nav_command, made_by_intent);
        }
        if let Some(entry) = nav_state.history.last_mut() {
            entry.column = column;
        }

        if nav_command.starts_with("SetPlacemarker") {
            nav_state.place_markers[convert_last_char_to_number(nav_command)] = get_nav_node(context, "NavNode", mathml, intent, start_node, nav_command, &nav_state.mode)?;
        }

        // A concept that renames a leaf keeps the source id. The character offset then lives on the
        // MathML leaf: the concept element is not a MathML leaf, so the offset does not match it.
        let speak_leaf_char = nav_position.current_node_offset > 0 &&
            get_node_by_id(mathml, &nav_position).is_some_and(crate::xpath_functions::is_leaf);
        if (nav_mathml.is_some() ||
            speak_leaf_char) &&
            context_get_variable(context, "SpeakExpression", intent)? == "true"
        {
            // a blank cell has no speech of its own
            let blank_speech = match nav_mathml {
                Some(element) if !nav_command.starts_with("Toggle") && is_blank_in_elementary_math(element) => speak_blank_cell(element, rules_with_context, nav_command),
                _ => "".to_string(),
            };
            if !blank_speech.is_empty() {
                pop_stack(nav_state, start_len, nav_command);
                return Ok( (speech + " " + &blank_speech, true) );
            }

            // Speak/Overview of where we landed (if we are supposed to speak it) -- use intent, not nav_intent
            // Note: NavMode might have changed, so we need to recheck the mode to see if we use LiteralSpeak
            let literal_speak = nav_state.mode == "Character";
            // (if the node isn't spoken as part of the whole, e.g., a cell of elementary math, speak() speaks just the node)
            let node_speech_result = speak(mathml, intent, nav_intent, &nav_position, literal_speak, use_read_rules);
            let node_speech = match node_speech_result {
                Ok(speech) => speech,
                Err(e) => {
                    if e.to_string() == crate::speech::NAV_NODE_SPEECH_NOT_FOUND {
                        bail!("Internal error: With {}/{} in {} mode, can't {} from expression with id '{}' inside:\n{}",
                              rules.pref_manager.as_ref().borrow().pref_to_string("Language"),
                              rules.pref_manager.as_ref().borrow().pref_to_string("SpeechStyle"),
                              nav_state.mode, nav_command, nav_position.current_node, mml_to_string(if literal_speak {mathml} else {intent}));
                    }
                    return Err(e);
                }
            };

            // The node is spoken by itself, so a pause before it (e.g., before a line) isn't needed: what was said before it
            // (e.g., "row 3,") already has its own pause.
            let node_speech = node_speech.trim_start_matches([' ', ',', ';']);
            // debug!("node_speech: '{}', speech: '{}'\n", node_speech, speech);
            if node_speech.is_empty() && nav_position != start_position {
                // try again in loop (if we didn't move, trying again would also say nothing. E.g., a toggle command on a blank cell)
                return Ok( (speech, false));
            } else {
                pop_stack(nav_state, start_len, nav_command);
                // debug!("returning: '{}'", speech.clone() + " " + &node_speech);
                return Ok( (speech + " " + node_speech, true) );
            }
        } else {
            pop_stack(nav_state, start_len, nav_command);
            return Ok( (speech, true) );
        };

        /// ":literal:" added to the properties of `mathml` for a try in Character mode; dropping this restores them.
        struct LiteralProperty<'m> {
            mathml: Element<'m>,
            properties: String,     // the properties before ":literal:" was added
        }

        impl<'m> LiteralProperty<'m> {
            /// Add ":literal:" to the properties of `mathml`. Returns None if they already have it (nothing to undo).
            fn add(mathml: Element<'m>) -> Option<LiteralProperty<'m>> {
                let properties = mathml.attribute_value("data-intent-property").as_deref().unwrap_or_default().to_string();
                if properties.contains(":literal:") {
                    return None;
                }
                mathml.set_attribute_value("data-intent-property", (":literal:".to_string() + &properties).as_str());
                return Some(LiteralProperty { mathml, properties });
            }
        }

        impl Drop for LiteralProperty<'_> {
            fn drop(&mut self) {
                if self.properties.is_empty() {
                    self.mathml.remove_attribute("data-intent-property");
                } else {
                    self.mathml.set_attribute_value("data-intent-property", &self.properties);
                }
            }
        }
    }


    /// Use the rules for blank cells to say what is (not) in 'cell'. If the language doesn't have any, "" is returned.
    fn speak_blank_cell<'c, 'm:'c>(cell: Element<'m>, rules_with_context: &mut SpeechRulesWithContext<'c, '_, 'm>, nav_command: &str) -> String {
        rules_with_context.get_context().set_variable("NavCommand", "SayBlankCell");
        let speech = rules_with_context.match_pattern::<String>(cell).unwrap_or_default();
        rules_with_context.get_context().set_variable("NavCommand", nav_command);
        return speech.replace(CONCAT_STRING, "").replace(CONCAT_INDICATOR, "").trim().to_string();
    }

    /// Save the final state and pop the intermediate states that did nothing.
    /// Commands that don't move (e.g., ReadXXX, WhereAmI) leave the history as it was when the command started ('start_len' entries).
    fn pop_stack(nav_state: &mut NavigationState, start_len: usize, nav_command: &'static str) {
        let push_command_on_stack = (nav_command.starts_with("Move") && nav_command != "MoveLastLocation") || nav_command.starts_with("Zoom");
        // debug!("pop_stack: nav_command={}, start_len={}, push? {} stack=\n{}", nav_command, start_len, push_command_on_stack, nav_state);
        if nav_state.history.len() <= start_len {
            return;
        }
        let top_entry = nav_state.pop().unwrap();
        while nav_state.history.len() > start_len {
            nav_state.pop();
        }
        if push_command_on_stack {
            nav_state.history.push(top_entry);
        }
        // debug!("END pop_stack: stack=\n{}", nav_state);
    }
}

/// Returns true if there is nothing in a cell (or row) of elementary math, or if `element` is inside of a blank cell.
/// Canonicalization marks them with `data-blank` (a row with only an operator doesn't have anything in it).
fn is_blank_in_elementary_math(element: Element) -> bool {
    if element.attribute_value(crate::canonicalize::DATA_BLANK_ATTR).is_some() {
        return true;
    }
    // e.g., the `none` in `<mscarry><none/></mscarry>`
    let mut ancestor = element.parent().and_then(|parent| parent.element());
    while let Some(parent) = ancestor {
        if matches!(as_str!(name(parent)), "msrow" | "mscarries" | "mstack" | "mlongdiv" | "math") {
            return false;
        }
        if parent.attribute_value(crate::canonicalize::DATA_BLANK_ATTR).is_some() {
            return true;
        }
        ancestor = parent.parent().and_then(|parent| parent.element());
    }
    return false;
}

/// Speak the intent tree at the nav_node_id if that id exists in the intent tree; otherwise use the mathml tree.
/// If full_read is true, we speak the tree, otherwise we use the overview rules.
/// If literal_speak is true, we use the literal speak rules (and use the mathml tree).
/// Some nodes aren't spoken as part of the whole (e.g., the numerator when a fraction is described as "fraction").
/// If that's the case, just the node is spoken. A node that navigation added for an operator is only in `nav_intent`
/// (see `add_fixity_children`): it is also spoken by itself.
fn speak(mathml: Element, intent: Element, nav_intent: Element, nav_position: &NavigationPosition, literal_speak: bool, full_read: bool) -> Result<String> {
    let (id, offset) = (&nav_position.current_node, nav_position.current_node_offset);
    if !literal_speak &&
       let Some(node) = get_node_by_id(nav_intent, nav_position) &&
       // if navigation added the node, the leaf that is found in `intent` has the same id, but it isn't the node
       (get_node_by_id(intent, nav_position).is_none() ||
        (get_node_made_by_intent(nav_intent, id, offset).is_some() && get_node_made_by_intent(intent, id, offset).is_none())) {
        return speak_as_part_of_whole(node, node, nav_position, literal_speak, full_read);
    }
    // the intent tree already has its numbers changed, but the MathML is also used for braille, so its numbers are restored
    let changed_numbers = crate::speech::normalize_numbers(mathml);
    let speech = speak_node(mathml, intent, nav_position, literal_speak, full_read);
    crate::speech::restore_numbers(&changed_numbers);
    return speech;
}

fn speak_node(mathml: Element, intent: Element, nav_position: &NavigationPosition, literal_speak: bool, full_read: bool) -> Result<String> {
    let speech = speak_as_part_of_whole(mathml, intent, nav_position, literal_speak, full_read);
    if let Err(e) = &speech &&
       e.to_string() == crate::speech::NAV_NODE_SPEECH_NOT_FOUND {
        // a node that intent made has the id of the MathML element it came from: speak the intent node
        let made_by_intent = get_node_by_id(intent, nav_position).filter(|node| node.attribute_value(ID_OFFSET).is_some());
        if let Some(node) = made_by_intent.or_else(|| get_node_by_id(mathml, nav_position)).or_else(|| get_node_by_id(intent, nav_position)) {
            return speak_as_part_of_whole(node, node, nav_position, literal_speak, full_read);
        }
    }
    return speech;
}

fn speak_as_part_of_whole(mathml: Element, intent: Element, nav_position: &NavigationPosition, literal_speak: bool, full_read: bool) -> Result<String> {
    // a node that intent made isn't in the MathML: with the same id, its offset would be taken as a character in the MathML leaf
    let mathml = get_node_made_by_intent(intent, &nav_position.current_node, nav_position.current_node_offset).unwrap_or(mathml);
    if full_read {
        // In something like x^3, we might be looking for the '3', but it will be "cubed", so we don't find it.
        // Or we might be on a "(" surrounding a matrix and that isn't part of the intent
        // We are probably safer in terms of getting the same speech if we retry intent starting at the nav node,
        //  but the node to speak is almost certainly trivial.
        // By speaking the non-intent tree, we are certain to speak on the next try
        if !literal_speak && get_node_by_id(intent, nav_position).is_some() {
                // debug!("speak: nav_node_id={}, intent=\n{}", nav_node_id, mml_to_string(intent));
            match crate::speech::speak_mathml(intent, &nav_position.current_node, nav_position.current_node_offset) {
                Ok(speech) => return Ok(speech),
                Err(e) => {
                    if e.to_string() != crate::speech::NAV_NODE_SPEECH_NOT_FOUND {
                        return Err(e);
                    }
                    // else could be something like '3' in 'x^3' ("cubed")
                },
            }
        }
        // debug!("speak (literal): nav_node_id={}, mathml=\n{}", nav_node_id, mml_to_string(mathml));
        let speech = crate::speech::speak_mathml(mathml,
                &nav_position.current_node, nav_position.current_node_offset);
        // debug!("speech from speak: {:?}", speech);
        return speech;
    } else {
        return crate::speech::overview_mathml(mathml, &nav_position.current_node, nav_position.current_node_offset);
    }
}


// MathPlayer's interface mentions these, so we keep them.
// These (KeyboardEvent.keyCode) are consistent across platforms (mostly?) but are deprecated.
//   KeyboardEvent.code is recommended instead (a string)
const VK_LEFT: usize = 0x25;
const VK_RIGHT: usize = 0x27;
const VK_UP: usize = 0x26;
const VK_DOWN: usize = 0x28;
const VK_RETURN: usize = 0x0D;
const VK_SPACE: usize = 0x20;
const VK_HOME: usize = 0x24;
const VK_END: usize = 0x23;
const VK_BACK: usize = 0x08;
const VK_ESCAPE: usize = 0x1B;

/// Map a keyboard shortcut directly to the command used by the navigation rules.
fn key_press_to_command(
    key: usize, shift: bool, ctrl: bool, alt: bool, meta: bool,
) -> Result<&'static str> {
    // Ctrl+Alt+arrow is an alias for Ctrl+arrow in tables (issue #105).
    let ctrl_arrow = ctrl && matches!(key, VK_LEFT | VK_RIGHT | VK_UP | VK_DOWN);
    if meta || (alt && !ctrl_arrow) {
        bail!("Invalid argument to key_press_to_command_and_param");
    }

    let modifier = match (shift, ctrl) {
        (false, false) => 0,
        (true, false) => 1,
        (false, true) => 2,
        (true, true) => 3,
    };
    let commands: &[&str] = match key {
        //             Plain           Shift                  Ctrl                Ctrl+Shift
        VK_LEFT  => &["MovePrevious", "ReadPrevious",       "MoveCellPrevious", "DescribePrevious"],
        VK_RIGHT => &["MoveNext",     "ReadNext",           "MoveCellNext",     "DescribeNext"],
        VK_UP    => &["ZoomOut",      "ToggleZoomLockUp",   "MoveCellUp",       "ZoomOutAll"],
        VK_DOWN  => &["ZoomIn",       "ToggleZoomLockDown", "MoveCellDown",     "ZoomInAll"],
        VK_SPACE => &["ReadCurrent",  "ToggleSpeakMode",    "ReadCellCurrent",  "DescribeCurrent"],
        VK_HOME  => &["MoveStart",    "MoveColumnStart",    "MoveLineStart"],
        VK_END   => &["MoveEnd",      "MoveColumnEnd",      "MoveLineEnd"],
        // Shift+Enter has historically sent "Error" to the navigation rules.
        VK_RETURN => &["WhereAmI", "Error", "WhereAmIAll", "Error"],
        VK_BACK => return Ok("MoveLastLocation"),
        VK_ESCAPE => return Ok("Exit"),
        0x30..=0x39 => {
            let prefix = ["MoveTo", "Read", "SetPlacemarker", "Describe"][modifier];
            let command = format!("{prefix}{}", key - 0x30);
            return NAV_COMMANDS.get_key(command.as_str()).copied()
                .ok_or_else(|| anyhow!("Unknown placemarker command: {command}"));
        },
        _ => bail!("Unknown key press/command"),
    };
    // Ctrl+Shift+Home/End would read a range. Reject it without moving the cursor.
    return commands.get(modifier).copied()
        .ok_or_else(|| anyhow!("ReadTo navigation is not implemented"));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[allow(unused_imports)]
    use crate::init_logger;
    use crate::interface::*;

    /// Each shortcut must resolve to a registered command, except the legacy Shift+Enter sentinel.
    #[test]
    fn keyboard_commands_are_registered() -> Result<()> {
        let keys = [VK_LEFT, VK_RIGHT, VK_UP, VK_DOWN, VK_RETURN, VK_SPACE, VK_HOME, VK_END, VK_BACK, VK_ESCAPE];
        for key in keys.into_iter().chain(0x30..=0x39) {
            for (shift, ctrl) in [(false, false), (true, false), (false, true), (true, true)] {
                let result = key_press_to_command(key, shift, ctrl, false, false);
                if shift && ctrl && matches!(key, VK_HOME | VK_END) {
                    assert!(result.is_err());
                } else if key == VK_RETURN && shift {
                    assert_eq!(result?, "Error");
                } else {
                    let command = result?;
                    assert!(NAV_COMMANDS.contains(command), "Unregistered command: {command}");
                }
            }
        }
        return Ok(());
    }

    /// Ctrl+Alt preserves arrow commands, while other Alt and Meta shortcuts are rejected.
    #[test]
    fn keyboard_modifier_aliases() -> Result<()> {
        for key in [VK_LEFT, VK_RIGHT, VK_UP, VK_DOWN] {
            for shift in [false, true] {
                assert_eq!(key_press_to_command(key, shift, true, true, false)?,
                           key_press_to_command(key, shift, true, false, false)?);
            }
        }
        assert!(key_press_to_command(VK_LEFT, false, false, true, false).is_err());
        assert!(key_press_to_command(VK_SPACE, false, true, true, false).is_err());
        assert!(key_press_to_command(VK_LEFT, false, true, true, true).is_err());
        return Ok(());
    }

    #[cfg(test)]
    /// Assert if result_id != '' and it doesn't match the id of the result of the move
    /// Returns the speech from the command
    /// Do `command` and check that navigation ends on `result_id` (not checked if empty). Returns the speech, without trailing punctuation.
    fn test_command(command: &'static str, mathml: Element, result_id: &str) -> Result<String> {
        return test_command_with_offset(command, mathml, result_id, None);
    }

    /// Like `test_command`, but also checks the offset of the position, when `result_offset` is given.
    /// A node that intent made has the id of the node it came from, and a non-zero offset (data-id-offset) to tell them apart.
    fn test_command_at(command: &'static str, mathml: Element, result_id: &str, result_offset: usize) -> Result<String> {
        return test_command_with_offset(command, mathml, result_id, Some(result_offset));
    }

    fn test_command_with_offset(command: &'static str, mathml: Element, result_id: &str, result_offset: Option<usize>) -> Result<String> {
        use std::panic::{catch_unwind, AssertUnwindSafe};
        init_panic_handler();
        let result = catch_unwind(AssertUnwindSafe(|| {
        // debug!("\nCommand: {}", command);
            NAVIGATION_STATE.with(|nav_stack| {
                let (start_id, _) = nav_stack.borrow().get_navigation_mathml_id(mathml);
                match do_navigate_command_string(mathml, command) {
                    Err(e) => {
                        panic!("\nStarting at '{}', '{} failed.\n{}",
                                            start_id, command, crate::interface::errors_to_string(&e))
                    },
                    Ok(nav_speech) => {
                        let nav_speech = nav_speech.trim_end_matches([' ', ',', ';']);
                        // debug!("Full speech: {}", nav_speech);
                        if !result_id.is_empty() {
                            let (id, offset) = nav_stack.borrow().get_navigation_mathml_id(mathml);
                            assert_eq!(result_id, id, "\nStarting at '{}', '{} failed.", start_id, command);
                            if let Some(result_offset) = result_offset {
                                assert_eq!(result_offset, offset, "\nStarting at '{}', '{} failed (wrong offset).", start_id, command);
                            }
                        }
                        return Ok(nav_speech.to_string());
                    }
                };
            })
        }));
        return report_any_panic(result);
    }

    fn init_default_prefs(mathml: &str, nav_mode_default: &str) -> Result<()> {
        return init_prefs(mathml, nav_mode_default, "en");
    }

    fn init_prefs(mathml: &str, nav_mode_default: &str, language: &str) -> Result<()> {
        use std::panic::{catch_unwind, AssertUnwindSafe};
        init_panic_handler();
        let result = catch_unwind(AssertUnwindSafe(|| {
            set_rules_dir(super::super::abs_rules_dir_path())?;
            set_navigation_test_preferences(language, nav_mode_default, true)?;
            set_mathml(mathml)?;
            return Ok( () );
        }));
        return report_any_panic(result);
    }

    /// These crashed because a leaf wasn't recognized: the unit had the name of the mrow it was in when aligned equations were
    /// parsed, and an intent with an error was taken for a function.
    #[test]
    fn toggle_zoom_lock_on_leaf_that_has_intent() -> Result<()> {
        let mathml_str = "<math id='math'><mtable id='table' columnalign='right left'>
                <mtr id='row1'><mtd id='c1'><mi id='x'>x</mi></mtd><mtd id='c2'><mo id='eq1'>=</mo><mn id='3'>3</mn><mrow id='u1' intent=':unit'><mi id='m'>m</mi></mrow></mtd></mtr>
                <mtr id='row2'><mtd id='c3'><mi id='y'>y</mi></mtd><mtd id='c4'><mo id='eq2'>=</mo><mn id='4'>4</mn><mrow id='u2' intent=':unit'><mi id='s'>s</mi></mrow></mtd></mtr>
            </mtable></math>";
        for mode in ["Simple", "Enhanced", "Character"] {
            init_default_prefs(mathml_str, mode)?;
            MATHML_INSTANCE.with(|package_instance| {
                let package_instance = package_instance.borrow();
                let mathml = get_element(&package_instance);
                for command in ["ToggleZoomLockDown", "ToggleZoomLockDown", "ToggleZoomLockDown", "ToggleZoomLockUp", "MoveEnd"] {
                    test_command(command, mathml, "")?;
                }
                return Ok::<(), Error>( () );
            })?;
        }
        init_default_prefs("<math id='math'><mi id='r' intent='real numbers'>R</mi></math>", "Simple")?;
        return MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            test_command("MoveEnd", mathml, "r")?;
            return Ok( () );
        });
    }


    #[test]
    fn zoom_in() -> Result<()> {
        let mathml_str = "<math id='math'><mfrac id='mfrac'>
                <msup id='msup'><mi id='base'>b</mi><mn id='exp'>2</mn></msup>
                <mi id='denom'>d</mi>
            </mfrac></math>";
        init_default_prefs(mathml_str, "Enhanced")?;
        return MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            test_command("ZoomIn", mathml, "msup")?;
            test_command("ZoomIn", mathml, "base")?;
            test_command("ZoomIn", mathml, "base")?;
            return Ok( () );
        });
    }

    /// Character mode adds ":literal:" to the properties of the MathML for each try of a command.
    /// It must be taken off again, or the MathML (kept until the next set_mathml) would be spoken literally afterwards.
    #[test]
    fn character_mode_leaves_no_literal_property() -> Result<()> {
        let mathml_str = "<math id='math'><mrow id='mrow'><mi id='x'>x</mi><mo id='plus'>+</mo><mn id='two'>2</mn></mrow></math>";
        init_default_prefs(mathml_str, "Character")?;
        return MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            test_command("ZoomIn", mathml, "x")?;
            test_command("MoveNext", mathml, "plus")?;
            assert_eq!(mathml.attribute_value("data-intent-property"), None);
            return Ok( () );
        });
    }

    // The currency symbol should remain addressable as a navigation leaf.
    #[test]
    fn zoom_in_currency_symbol() -> Result<()> {
        let mathml_str = "<math id='math'><mrow id='currency'>
                <mi id='currency-symbol'>$</mi><mn id='amount'>3</mn>
            </mrow></math>";
        init_default_prefs(mathml_str, "Enhanced")?;
        return MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            let speech = test_command("ZoomIn", mathml, "currency-symbol")?;
            assert!(speech.contains("dollars"), "{speech}");
            return Ok(());
        });
    }

    // `$x` inserts invisible times; MoveNext must not die on that silent mo.
    #[test]
    fn zoom_in_then_move_next_currency_variable() -> Result<()> {
        let mathml_str = "<math id='math'><mi id='currency-symbol'>$</mi><mi id='var'>x</mi></math>";
        init_default_prefs(mathml_str, "Enhanced")?;
        return MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            test_command("ZoomIn", mathml, "currency-symbol")?;
            let speech = test_command("MoveNext", mathml, "var")?;
            assert!(speech.contains("x"), "{speech}");
            return Ok(());
        });
    }

    // de ClearSpeak-log speaks log⁡x without visiting ⁡; MoveNext must still mark/skip it.
    // Start on `log` (not ZoomIn — that leaf is spoken via T: without x:) so we only test the silent apply.
    #[test]
    fn move_next_de_log_apply() -> Result<()> {
        let mathml_str = "<math id='math'><mi id='log'>log</mi><mo id='apply'>&#x2061;</mo><mi id='arg'>x</mi></math>";
        init_prefs(mathml_str, "Enhanced", "de")?;
        set_preference("SpeechStyle", "ClearSpeak")?;
        set_navigation_node("log", 0)?;
        return MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            let speech = test_command("MoveNext", mathml, "arg")?;
            assert!(speech.contains("x"), "{speech}");
            return Ok(());
        });
    }

    // Singular amount must visit the mn (OneForUnit via default mn rule) so ZoomIn finds [[...]].
    #[test]
    fn zoom_in_currency_singular_amount() -> Result<()> {
        let mathml_str = "<math id='math'><mrow id='currency'>
                <mi id='currency-symbol'>$</mi><mn id='amount'>1</mn>
            </mrow></math>";
        // Simple mode skips the invisible times between `$` and `1`.
        init_prefs(mathml_str, "Simple", "es")?;
        return MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            test_command("ZoomIn", mathml, "currency-symbol")?;
            let speech = test_command("MoveNext", mathml, "amount")?;
            assert!(speech.contains("un"), "{speech}");
            return Ok(());
        });
    }

    #[test]
    fn test_init_navigate_move_right() -> Result<()> {
        // this is how navigation typically starts up
        let mathml_str = " <math display='block' id='id-0'>
            <mrow id='id-1'>
                <msup id='msup'><mi id='base'>b</mi><mn id='exp'>2</mn></msup>
                <mo id='id-3'>=</mo>
                <mrow id='id-4'>
                    <mi id='id-5'>a</mi>
                    <mo id='id-6'>-</mo>
                    <mn id='id-7'>2</mn>
                </mrow>
            </mrow>
        </math>";
        init_default_prefs(mathml_str, "Enhanced")?;
        debug!("--- Enhanced ---");
        MATHML_INSTANCE.with(|package_instance| -> Result<()> {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            test_command("ZoomIn", mathml, "msup")?;
            test_command("MoveNext", mathml, "id-3")?;
            return Ok( () );
        })?;

        init_default_prefs(mathml_str, "Simple")?;
        debug!("--- Simple ---");
        MATHML_INSTANCE.with(|package_instance: &RefCell<Package>| -> Result<()> {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            test_command("ZoomIn", mathml, "msup")?;
            test_command("MoveNext", mathml, "id-3")?;
            return Ok( () );
        })?;
        
        init_default_prefs(mathml_str, "Character")?;
        debug!("--- Character ---");
        MATHML_INSTANCE.with(|package_instance| -> Result<()> {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            test_command("ZoomIn", mathml, "base")?;
            test_command("MoveNext", mathml, "exp")?;
            return Ok( () );
        })?;
        return Ok( () );
    }

    /// In Simple mode, zooming into a row of a table goes to what is in the first cell, as in Enhanced mode: a cell (mtd)
    /// isn't a level of its own, and stopping on it said its column twice ("column 1; column 1; a sub 1").
    #[test]
    fn zoom_in_table_row_simple() -> Result<()> {
        let mathml_str = "<math id='m'><mrow id='r'><mo>[</mo><mtable id='t'>\
                <mtr id='r1'><mtd id='c11'><msub id='a1'><mi id='a'>a</mi><mn id='a-sub'>1</mn></msub></mtd>\
                    <mtd id='c12'><msub id='b1'><mi>b</mi><mn>1</mn></msub></mtd></mtr>\
                <mtr id='r2'><mtd id='c21'><msub id='c1'><mi>c</mi><mn>1</mn></msub></mtd>\
                    <mtd id='c22'><msub id='d1'><mi>d</mi><mn>1</mn></msub></mtd></mtr>\
            </mtable><mo>]</mo></mrow></math>";
        init_default_prefs(mathml_str, "Simple")?;
        set_navigation_node("r1", 0)?;
        let speech = MATHML_INSTANCE.with(|package_instance| {
            return test_command("ZoomIn", get_element(&package_instance.borrow()), "a1");
        })?;
        assert_eq!(speech.matches("column 1").count(), 1, "the column is said once, got: {speech}");
        let speech = MATHML_INSTANCE.with(|package_instance| {
            return test_command("ZoomOut", get_element(&package_instance.borrow()), "r1");
        })?;
        assert!(speech.contains("row 1"), "zooming out goes back to the row, got: {speech}");
        return Ok( () );
    }

    #[test]
    fn zoom_in_parens() -> Result<()> {
        // (a+b)(c+d) + 1
        let mathml_str = " <math display='block' id='id-0'>
            <mrow id='id-1'>
                <mrow id='id-2'>
                    <mrow id='id-3'>
                    <mo stretchy='false' id='id-4'>(</mo>
                    <mrow id='id-5'>
                        <mi id='id-6'>a</mi>
                        <mo id='id-7'>+</mo>
                        <mi id='id-8'>b</mi>
                    </mrow>
                    <mo stretchy='false' id='id-9'>)</mo>
                    </mrow>
                    <mo id='id-10'>&#x2062;</mo>
                    <mrow id='id-11'>
                    <mo stretchy='false' id='id-12'>(</mo>
                    <mrow id='id-13'>
                        <mi id='id-14'>c</mi>
                        <mo id='id-15'>+</mo>
                        <mi id='id-16'>d</mi>
                    </mrow>
                    <mo stretchy='false' id='id-17'>)</mo>
                    </mrow>
                </mrow>
                <mo id='id-18'>+</mo>
                <mn id='id-19'>1</mn>
            </mrow>
        </math>";
        init_default_prefs(mathml_str, "Enhanced")?;
        return MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            set_preference("NavMode", "Enhanced")?;
            debug!("\n------EnhancedMode----------");
            test_command("ZoomIn", mathml, "id-2")?;
            test_command("ZoomIn", mathml, "id-5")?;
            test_command("ZoomIn", mathml, "id-6")?;
            
            // repeat, but this time with "Simple
            set_preference("NavMode", "Simple")?;
            debug!("\n------SimpleMode----------");
            test_command("ZoomOutAll", mathml, "id-1")?;
            test_command("ZoomIn", mathml, "id-4")?;
            test_command("ZoomIn", mathml, "id-4")?;
            return Ok( () );
        });
    }
    
    #[test]
    fn zoom_in_all() -> Result<()> {
        let mathml_str = "<math id='math'><mfrac id='mfrac'>
                <msup id='msup'><mi id='base'>b</mi><mn id='exp'>2</mn></msup>
                <mi id='denom'>d</mi>
            </mfrac></math>";
        init_default_prefs(mathml_str, "Enhanced")?;
        return MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            test_command("ZoomInAll", mathml, "base")?;
            return Ok( () );
        });
    }

    #[test]
    fn zoom_speech_ru() -> Result<()> {
        let mathml_str = "<math id='math'><mfrac id='mfrac'>
                <msup id='msup'><mi id='base'>b</mi><mn id='exp'>2</mn></msup>
                <mi id='denom'>d</mi>
            </mfrac></math>";
        init_prefs(mathml_str, "Enhanced", "ru")?;
        return MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            let speech = test_command("ZoomIn", mathml, "msup")?;
            assert_eq!("переход внутрь; в числитель; бэ в квадрате", speech);
            let speech = test_command("ZoomIn", mathml, "base")?;
            assert_eq!("переход внутрь; в основание; бэ", speech);
            let speech = test_command("ZoomIn", mathml, "base")?;
            assert_eq!("достигнута максимальная детализация; бэ", speech);
            let speech = test_command("ZoomOut", mathml, "msup")?;
            assert_eq!("переход наружу; из основания; бэ в квадрате", speech);
            let speech = test_command("ZoomInAll", mathml, "base")?;
            assert_eq!("переход к максимальной детализации; в основание; бэ", speech);
            let speech = test_command("ZoomOutAll", mathml, "mfrac")?;
            assert_eq!("переход к выражению целиком; из основания; из числителя; дробь, числитель: бэ в квадрате, знаменатель: дэ, конец дроби", speech);
            let speech = test_command("ZoomOutAll", mathml, "mfrac")?;
            assert_eq!("выражение уже показано целиком; дробь, числитель: бэ в квадрате, знаменатель: дэ, конец дроби", speech);
            return Ok( () );
        });
    }

    
    #[test]
    fn zoom_out() -> Result<()> {
        let mathml_str = "<math id='math'><mfrac id='mfrac'>
                <msup id='msup'><mi id='base'>b</mi><mn id='exp'>2</mn></msup>
                <mi id='denom'>d</mi>
            </mfrac></math>";
            init_default_prefs(mathml_str, "Enhanced")?;
            return MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            NAVIGATION_STATE.with(|nav_stack| {
                nav_stack.borrow_mut().push(NavigationPosition{
                    current_node: "base".to_string(),
                    current_node_offset: 0
                }, "None")
            });
            test_command("ZoomOut", mathml, "msup")?;
            test_command("ZoomOut", mathml, "mfrac")?;
            return Ok( () );
        });
    }
    
    #[test]
    fn zoom_out_all() -> Result<()> {
        let mathml_str = "<math id='math'><mfrac id='mfrac'>
                <msup id='msup'><mi id='base'>b</mi><mn id='exp'>2</mn></msup>
                <mi id='denom'>d</mi>
            </mfrac></math>";
            init_default_prefs(mathml_str, "Enhanced")?;
            return MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            NAVIGATION_STATE.with(|nav_stack| {
                nav_stack.borrow_mut().push(NavigationPosition{
                    current_node: "base".to_string(),
                    current_node_offset: 0
                }, "None")
            });

            test_command("ZoomOutAll", mathml, "mfrac")?;
            return Ok( () );
        });
    }
    
    #[test]
    fn move_start_end() -> Result<()> {
        let mathml_str = " <math display='block' id='id-0'>
        <mrow id='id-1'>
          <mi id='id-2'>x</mi>
          <mo id='id-3'>=</mo>
          <mrow id='id-4'>
            <mi id='id-5'>a</mi>
            <mo id='id-6'>-</mo>
            <mn id='id-7'>2</mn>
          </mrow>
        </mrow>
       </math>";
       init_default_prefs(mathml_str, "Enhanced")?;
       return MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            NAVIGATION_STATE.with(|nav_stack| {
                nav_stack.borrow_mut().push(NavigationPosition{
                    current_node: "id-4".to_string(),
                    current_node_offset: 0
                }, "None")
            });

           set_preference("NavMode", "Character")?;
            test_command("MoveStart", mathml, "id-2")?;
            test_command("MoveEnd", mathml, "id-7")?;
           set_preference("NavMode", "Simple")?;
            test_command("MoveStart", mathml, "id-2")?;
            test_command("MoveEnd", mathml, "id-7")?;
           set_preference("NavMode", "Enhanced")?;
            test_command("MoveStart", mathml, "id-2")?;
            test_command("MovePrevious", mathml, "id-2")?;
            test_command("MoveEnd", mathml, "id-4")?;
            test_command("MoveNext", mathml, "id-4")?;
            return Ok( () );
        });
    }
    
    #[test]
    fn move_line_start_end() -> Result<()> {
        let mathml_str = " <math display='block' id='id-0'>
        <mfrac displaystyle='true' id='id-1'>
          <mi id='id-2'>x</mi>
          <mrow id='id-3'>
            <msup id='id-4'>
              <mi id='id-5'>y</mi>
              <mn id='id-6'>2</mn>
            </msup>
            <mo id='id-7'>+</mo>
            <mn id='id-8'>1</mn>
          </mrow>
        </mfrac>
       </math>";
       init_default_prefs(mathml_str, "Enhanced")?;
       return MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            NAVIGATION_STATE.with(|nav_stack| {
                nav_stack.borrow_mut().push(NavigationPosition{
                    current_node: "id-7".to_string(),
                    current_node_offset: 0
                }, "None")
            });

           set_preference("NavMode", "Character")?;
            test_command("MoveLineStart", mathml, "id-5")?;
            test_command("MoveLineEnd", mathml, "id-8")?;
           set_preference("NavMode", "Simple")?;
            test_command("MoveLineStart", mathml, "id-4")?;
            test_command("MoveLineEnd", mathml, "id-8")?;
           set_preference("NavMode", "Enhanced")?;
            test_command("MoveLineStart", mathml, "id-4")?;
            test_command("MoveLineEnd", mathml, "id-8")?;
            test_command("MoveEnd", mathml, "id-3")?;
            return Ok( () );
        });
    }
    
    #[test]
    fn text_extremes_and_move_last_location() -> Result<()> {
        let mathml_str = "<math id='math'><mfrac id='mfrac'>
                <msup id='msup'><mi id='base'>b</mi><mn id='exp'>2</mn></msup>
                <mi id='denom'>d</mi>
            </mfrac></math>";
            init_default_prefs(mathml_str, "Enhanced")?;
            return MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            NAVIGATION_STATE.with(|nav_stack| {
                nav_stack.borrow_mut().push(NavigationPosition{
                    current_node: "base".to_string(),
                    current_node_offset: 0
                }, "None")
            });

            test_command("ZoomOutAll", mathml, "mfrac")?;
            test_command("ZoomOut", mathml, "mfrac")?;
            test_command("MoveLastLocation", mathml, "base")?;       // second zoom out should do nothing

            test_command("ZoomOut", mathml, "msup")?;
            test_command("ZoomInAll", mathml, "base")?;
            test_command("ZoomIn", mathml, "base")?;
            test_command("MoveLastLocation", mathml, "msup")?;       // second zoom in should do nothing

            return Ok( () );
        });
    }
    
    #[test]
    fn move_to_start() -> Result<()> {
        let mathml_str = "<math id='math'><mfrac id='mfrac'>
                <mrow id='num'><msup id='msup'><mi id='base'>b</mi><mn id='exp'>2</mn></msup><mo id='factorial'>!</mo></mrow>
                <mi id='denom'>d</mi>
            </mfrac></math>";
            init_default_prefs(mathml_str, "Enhanced")?;
            return MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            NAVIGATION_STATE.with(|nav_stack| {
                nav_stack.borrow_mut().push(NavigationPosition{
                    current_node: "denom".to_string(),
                    current_node_offset: 0
                }, "None")
            });
            test_command("MoveLineStart", mathml, "denom")?;

            NAVIGATION_STATE.with(|nav_stack| {
                nav_stack.borrow_mut().push(NavigationPosition{
                    current_node: "factorial".to_string(),
                    current_node_offset: 0
                }, "None")
            });
            test_command("MoveLineStart", mathml, "msup")?;
            test_command("MoveStart", mathml, "num")?;
            return Ok( () );
        });
    }
    
    #[test]
    fn move_right_sup() -> Result<()> {
        let mathml_str = "<math display='block' id='id-0'>
        <mrow id='id-1'>
          <msup id='id-2'>
            <mn id='id-3'>2</mn>
            <mi id='id-4'>q</mi>
          </msup>
          <mo id='id-5'>-</mo>
          <mi id='id-6'>x</mi>
        </mrow>
        </math>";
        init_default_prefs(mathml_str, "Enhanced")?;
        return MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            NAVIGATION_STATE.with(|nav_stack| {
                nav_stack.borrow_mut().push(NavigationPosition{
                    current_node: "id-2".to_string(),
                    current_node_offset: 0
                }, "None")
            });
            set_preference("NavMode", "Enhanced")?;
            test_command("MoveNext", mathml, "id-5")?;

            // reset start and test Simple
            NAVIGATION_STATE.with(|nav_stack| {
                nav_stack.borrow_mut().push(NavigationPosition{
                    current_node: "id-2".to_string(),
                    current_node_offset: 0
                }, "None")
            });
            set_preference("NavMode", "Simple")?;
            test_command("MoveNext", mathml, "id-5")?;

            // reset start and test Character
            NAVIGATION_STATE.with(|nav_stack| {
                nav_stack.borrow_mut().push(NavigationPosition{
                    current_node: "id-3".to_string(),
                    current_node_offset: 0
                }, "None")
            });
            set_preference("NavMode", "Character")?;
            test_command("MoveNext", mathml, "id-4")?;
            test_command("MoveNext", mathml, "id-5")?;
            return Ok( () );
        });
    }

        
    #[test]
    fn move_msubsup_char() -> Result<()> {
        let mathml_str = "<math display='block' id='id-0'>
        <mrow id='id-1'>
          <mn id='id-2'>1</mn>
          <mo id='id-3'>+</mo>
          <msubsup id='id-4'>
            <mi id='id-5'>x</mi>
            <mn id='id-6'>2</mn>
            <mn id='id-7'>3</mn>
          </msubsup>
          <mo id='id-8'>+</mo>
          <mn id='id-9'>4</mn>
        </mrow>
       </math>";
        init_default_prefs(mathml_str, "Character")?;
        return MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            assert_eq!("zoomed in all of the way; 1", test_command("ZoomInAll", mathml, "id-2")?);
            assert_eq!("move right; plus", test_command("MoveNext", mathml, "id-3")?);
            assert_eq!("move right; in base; x", test_command("MoveNext", mathml, "id-5")?);
            assert_eq!("move right; in subscript; 2", test_command("MoveNext", mathml, "id-6")?);
            assert_eq!("move right; in superscript; 3", test_command("MoveNext", mathml, "id-7")?);
            assert_eq!("move right; out of superscript; plus", test_command("MoveNext", mathml, "id-8")?);
            assert_eq!("move left; in superscript; 3", test_command("MovePrevious", mathml, "id-7")?);
            assert_eq!("move left; in subscript; 2", test_command("MovePrevious", mathml, "id-6")?);
            assert_eq!("move left; in base; x", test_command("MovePrevious", mathml, "id-5")?);
            assert_eq!("move left; out of base; plus", test_command("MovePrevious", mathml, "id-3")?);

            return Ok( () );
        });
    }
        
    #[test]
    fn zoom_logbase() -> Result<()> {
        let mathml_str = "<math display='block' id='id-0'>
            <mrow displaystyle='true' id='id-1'>
                <msub id='id-2'>
                    <mi id='id-3'>log</mi>
                    <mn id='id-4'>2</mn>
                </msub>
                <mo data-changed='added' id='id-5'>&#x2061;</mo>
                <mi id='id-6'>x</mi>a
            </mrow>
            </math>";
        init_default_prefs(mathml_str, "Enhanced")?;
        return MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            assert_eq!("zoom in; the log base 2", test_command("ZoomIn", mathml, "id-2")?);
            assert_eq!("zoom in; in base; 2", test_command("ZoomIn", mathml, "id-4")?);
            assert_eq!("zoomed in all of the way; 2", test_command("ZoomIn", mathml, "id-4")?);
            debug!("Now zooming out");
            assert_eq!("zoom out; out of base; the log base 2", test_command("ZoomOut", mathml, "id-2")?);
            assert_eq!("zoom out; the log base 2, of x", test_command("ZoomOut", mathml, "id-1")?);
            assert_eq!("zoomed out all of the way; the log base 2, of x", test_command("ZoomOut", mathml, "id-1")?);
            return Ok( () );
        });
    }
        
    #[test]
    fn zoom_logbase_power() -> Result<()> {
        let mathml_str = "<math display='block' id='id-0'>
            <mrow displaystyle='true' id='id-1'>
                <msubsup id='id-2'>
                    <mi id='id-3'>log</mi>
                    <mn id='id-4'>2</mn>
                    <mn id='id-5'>3</mn>
                </msubsup>
                <mo data-changed='added' id='id-6'>&#x2061;</mo>
                <mi id='id-7'>x</mi>
            </mrow>
            </math>";
        init_default_prefs(mathml_str, "Enhanced")?;
        return MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            assert_eq!("zoom in; the log base 2, cubed", test_command_at("ZoomIn", mathml, "id-2", 0)?);
            assert_eq!("zoom in; in base; the log base 2", test_command_at("ZoomIn", mathml, "id-2", 1)?);
            assert_eq!("zoom in; in base; 2", test_command("ZoomIn", mathml, "id-4")?);
            assert_eq!("zoomed in all of the way; 2", test_command("ZoomIn", mathml, "id-4")?);
            debug!("Now zooming out");
            assert_eq!("zoom out; out of base; the log base 2", test_command_at("ZoomOut", mathml, "id-2", 1)?);
            assert_eq!("zoom out; out of base; the log base 2, cubed", test_command_at("ZoomOut", mathml, "id-2", 0)?);
            assert_eq!("zoom out; the log base 2, cubed of x", test_command("ZoomOut", mathml, "id-1")?);
            assert_eq!("zoomed out all of the way; the log base 2, cubed of x", test_command("ZoomOut", mathml, "id-1")?);
            return Ok( () );
        });
    }
        
    #[test]
    fn zoom_msubsup() -> Result<()> {
        // msubsup is trickier because it creates an intent within an intent, so offsets need to be handled properly
        let mathml_str = "<math id='math'><msubsup id='msubsup'><mi id='base'>𝑥</mi><mn id='sub'>1</mn><mn id='sup'>2</mn></msubsup></math>";
        init_default_prefs(mathml_str, "Enhanced")?;
        return MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            set_preference("NavMode", "Enhanced")?;
            debug!("Enhanced mode");
            do_commands(mathml)?;
            set_preference("NavMode", "Simple")?;
            debug!("Simple mode");
            do_commands(mathml)?;
            set_preference("NavMode", "Character")?;
            debug!("Character mode");
            assert_eq!("zoom in; in base; x", test_command("ZoomIn", mathml, "base")?);
            assert_eq!("zoom out; out of base; x sub 1 super 2 end super", test_command("ZoomOut", mathml, "msubsup")?);
            return Ok( () );

        /// Enhanced and Simple mode should behave the same
        fn do_commands(mathml: Element) -> Result<()> {
            assert_eq!("zoom in; in base; x sub 1", test_command_at("ZoomIn", mathml, "msubsup", 1)?);
            assert_eq!("zoom in; in base; x", test_command("ZoomIn", mathml, "base")?);
            assert_eq!("zoomed in all of the way; x", test_command("ZoomIn", mathml, "base")?);
            debug!("Now zooming out");
            assert_eq!("zoom out; out of base; x sub 1", test_command_at("ZoomOut", mathml, "msubsup", 1)?);
            assert_eq!("zoom out; out of base; x sub 1, squared", test_command_at("ZoomOut", mathml, "msubsup", 0)?);
            assert_eq!("zoomed out all of the way; x sub 1, squared", test_command("ZoomOut", mathml, "msubsup")?);
            return Ok( () );
        }
        });
    }
        
    #[test]
    fn move_mmultiscripts_char() -> Result<()> {
        let mathml_str = "<math display='block' id='id-0'>
            <mmultiscripts data-mjx-texclass='ORD' data-chem-formula='5' id='id-1'>
                <mrow data-chem-formula='3' id='id-2'>
                    <mo stretchy='false' id='id-3'>[</mo>
                    <mmultiscripts data-chem-formula='3' id='id-4'>
                        <mi data-chem-element='3' id='id-5'>Co</mi>
                        <mn id='id-6'>6</mn>
                        <none id='id-7'></none>
                    </mmultiscripts>
                    <mo stretchy='false' id='id-8'>]</mo>
                </mrow>
                <none id='id-9'></none>
                <mrow id='id-10'>
                    <mn id='id-11'>3</mn>
                    <mo id='id-12'>+</mo>
                </mrow>
            </mmultiscripts>
            </math>";
            init_default_prefs(mathml_str, "Character")?;
            return MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            assert_eq!("zoomed in all of the way; in base; open bracket", test_command("ZoomInAll", mathml, "id-3")?);
            assert_eq!("move right; in base; cap c o", test_command("MoveNext", mathml, "id-5")?);
            assert_eq!("move right; in subscript; 6", test_command("MoveNext", mathml, "id-6")?);
            assert_eq!("move right; out of subscript; close bracket", test_command("MoveNext", mathml, "id-8")?);
            assert_eq!("move right; in superscript; 3", test_command("MoveNext", mathml, "id-11")?);
            assert_eq!("move right; plus", test_command("MoveNext", mathml, "id-12")?);
            assert_eq!("cannot move right; end of math", test_command("MoveNext", mathml, "id-12")?);
            assert_eq!("move left; 3", test_command("MovePrevious", mathml, "id-11")?);
            assert_eq!("move left; in base; close bracket", test_command("MovePrevious", mathml, "id-8")?);
            assert_eq!("move left; in subscript; 6", test_command("MovePrevious", mathml, "id-6")?);
            assert_eq!("move left; in base; cap c o", test_command("MovePrevious", mathml, "id-5")?);
            assert_eq!("move left; out of base; open bracket", test_command("MovePrevious", mathml, "id-3")?);

            return Ok( () );
        });
    }

    #[test]
    fn move_right_char() -> Result<()> {
        let mathml_str = "<math id='id-0'>
        <mrow displaystyle='true' id='id-1'>
          <mi id='id-2'>x</mi>
          <mo id='id-3'>=</mo>
          <mrow id='id-4'>
            <mfrac id='id-5'>
              <mn id='id-6'>1</mn>
              <mrow id='id-7'>
                <mi id='id-8'>a</mi>
                <mo id='id-9'>+</mo>
                <mn id='id-10'>2</mn>
              </mrow>
            </mfrac>
            <mo id='id-11'>+</mo>
            <mrow id='id-12'>
              <mn id='id-13'>3</mn>
              <mo id='id-14'>&#x2062;</mo>
              <mi id='id-15'>b</mi>
            </mrow>
          </mrow>
        </mrow>
        </math>";
        init_default_prefs(mathml_str, "Character")?;
        return MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            test_command("ZoomInAll", mathml, "id-2")?;
            test_command("MoveNext", mathml, "id-3")?;
            test_command("MoveNext", mathml, "id-6")?;
            test_command("MoveNext", mathml, "id-8")?;
            test_command("MoveNext", mathml, "id-9")?;
            test_command("MoveNext", mathml, "id-10")?;
            test_command("MoveNext", mathml, "id-11")?;
            test_command("MoveNext", mathml, "id-13")?;
            test_command("MoveNext", mathml, "id-15")?;
            test_command("MoveNext", mathml, "id-15")?;

            return Ok( () );
        });
    }

    #[test]
    fn char_mode_paren_test() -> Result<()> {
        let mathml_str = "<math display='block' id='id-0'>
            <mrow displaystyle='true' id='id-1'>
                <mrow id='id-2'>
                    <mo id='id-3'>(</mo>
                    <mi id='id-4'>a</mi>
                    <mo id='id-5'>)</mo>
                </mrow>
                <mo id='id-6'>&#x2062;</mo>
                <mrow id='id-7'>
                    <mo id='id-8'>(</mo>
                    <mi id='id-9'>b</mi>
                    <mo id='id-10'>)</mo>
                </mrow>
            </mrow>
        </math>";
        init_default_prefs(mathml_str, "Character")?;
        return MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            debug!("Character mode");
            do_commands(mathml)?;
            set_preference("NavMode", "Simple")?;
            debug!("Simple mode");
            test_command("ZoomIn", mathml, "id-3")?;  // zooms to the first parenthesis
            do_commands(mathml)?;
            set_preference("NavMode", "Enhanced")?;
            debug!("Enhanced mode");
            test_command("ZoomIn", mathml, "id-4")?;
            test_command("MoveNext", mathml, "id-6")?;
            test_command("MoveNext", mathml, "id-9")?;
            test_command("MovePrevious", mathml, "id-6")?;
            test_command("MovePrevious", mathml, "id-4")?;

            return Ok( () );
        });

        /// Simple and Character mode should behave the same
        fn do_commands(mathml: Element) -> Result<()> {
            test_command("ZoomIn", mathml, "id-3")?;
            test_command("MoveNext", mathml, "id-4")?;
            test_command("MoveNext", mathml, "id-5")?;
            test_command("MoveNext", mathml, "id-8")?;
            test_command("MoveNext", mathml, "id-9")?;
            test_command("MoveNext", mathml, "id-10")?;
            test_command("MovePrevious", mathml, "id-9")?;
            test_command("MovePrevious", mathml, "id-8")?;
            test_command("MovePrevious", mathml, "id-5")?;
            test_command("ZoomOutAll", mathml, "id-1")?;
            return Ok( () );
        }
    }

    #[test]
    fn char_mode_trig_test() -> Result<()> {
        let mathml_str = "<math id='id-0'>
            <mrow id='id-1'>
            <mi id='id-2'>sin</mi>
            <mo id='id-3'>&#x2061;</mo>
            <mrow id='id-4'>
                <mo id='id-5'>(</mo>
                <mi id='id-6'>x</mi>
                <mo id='id-7'>)</mo>
            </mrow>
            </mrow>
        </math>";
        init_default_prefs(mathml_str, "Simple")?;
        return MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            do_commands(mathml)?;
            set_preference("NavMode", "Simple")?;
            do_commands(mathml)?;
            set_preference("NavMode", "Enhanced")?;
            test_command("ZoomIn", mathml, "id-2")?;
            test_command("MoveNext", mathml, "id-6")?;
            test_command("MovePrevious", mathml, "id-2")?;

            return Ok( () );
        });

        
        /// Simple and Character mode should behave the same
        fn do_commands(mathml: Element) -> Result<()> {
            test_command("ZoomIn", mathml, "id-2")?;
            test_command("MoveNext", mathml, "id-5")?;
            test_command("MoveNext", mathml, "id-6")?;
            test_command("MoveNext", mathml, "id-7")?;
            test_command("MovePrevious", mathml, "id-6")?;
            test_command("MovePrevious", mathml, "id-5")?;
            test_command("MovePrevious", mathml, "id-2")?;
            test_command("ZoomOutAll", mathml, "id-1")?;
            return Ok( () );
        }
    }
    
    #[test]
    fn move_char_speech() -> Result<()> {
        let mathml_str = "<math display='block' id='id-0'>
                <mrow id='id-1'>
                <mfrac id='id-2'>
                    <mi id='id-3'>x</mi>
                    <mi id='id-4'>y</mi>
                </mfrac>
                <mo id='id-5'>&#x2062;</mo>
                <mi id='id-6'>z</mi>
                </mrow>
            </math>";
            init_default_prefs(mathml_str, "Character")?;
            return MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            test_command("ZoomInAll", mathml, "id-3")?;
            assert_eq!("move right; in denominator; y", test_command("MoveNext", mathml, "id-4")?);
            assert_eq!("move right; out of denominator; z", test_command("MoveNext", mathml, "id-6")?);
            assert_eq!("move left; in denominator; y", test_command("MovePrevious", mathml, "id-4")?);
            assert_eq!("move left; in numerator; x", test_command("MovePrevious", mathml, "id-3")?);

            return Ok( () );
        });
    }

    #[test]
    fn zoom_speech_pl() -> Result<()> {
        let mathml_str = "<math id='math'><mfrac id='mfrac'>
                <msup id='msup'><mi id='base'>b</mi><mn id='exp'>2</mn></msup>
                <mi id='denom'>d</mi>
            </mfrac></math>";
        init_prefs(mathml_str, "Enhanced", "pl")?;
        return MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            let speech = test_command("ZoomIn", mathml, "msup")?;
            assert_eq!("przybliż; do licznika; b do kwadratu", speech);
            let speech = test_command("ZoomIn", mathml, "base")?;
            assert_eq!("przybliż; do podstawy; b", speech);
            let speech = test_command("ZoomOut", mathml, "msup")?;
            assert_eq!("oddal; z podstawy; b do kwadratu", speech);
            let speech = test_command("ZoomInAll", mathml, "base")?;
            assert_eq!("przybliż maksymalnie; do podstawy; b", speech);
            let speech = test_command("ZoomOutAll", mathml, "mfrac")?;
            assert_eq!("oddal maksymalnie; z podstawy; z licznika; ułamek, b do kwadratu, przez d, koniec ułamka", speech);
            return Ok( () );
        });
    }

    /// A number with a mark from another locale is spoken with the language's mark, but moving to the mark says what is written.
    /// The MathML isn't changed because it is also used for braille.
    #[test]
    fn number_from_another_locale_de() -> Result<()> {
        let mathml_str = "<math id='math'><mrow id='mrow'><mi id='x'>x</mi><mo id='eq'>=</mo><mn id='n'>3.5</mn></mrow></math>";
        for mode in ["Enhanced", "Simple", "Character"] {
            init_prefs(mathml_str, mode, "de")?;
            MATHML_INSTANCE.with(|package_instance| {
                let package_instance = package_instance.borrow();
                let mathml = get_element(&package_instance);
                test_command("MoveStart", mathml, "x")?;
                test_command("MoveNext", mathml, "eq")?;
                let speech = test_command("MoveNext", mathml, "n")?;
                assert!(speech.ends_with("3,5"), "{mode}: '{speech}'");
                test_command_at("ZoomIn", mathml, "n", 1)?;
                let speech = test_command_at("MoveNext", mathml, "n", 2)?;
                assert!(speech.ends_with("punkt"), "{mode}: '{speech}'");
                let speech = test_command("ZoomOut", mathml, "n")?;
                assert!(speech.ends_with("3,5"), "{mode}: '{speech}'");
                assert!(mml_to_string(mathml).contains("3.5"));
                assert!(!mml_to_string(mathml).contains("data-written-number"));
                return Ok::<(), Error>( () );
            })?;
        }
        return Ok( () );
    }

    #[test]
    fn move_char_speech_pl() -> Result<()> {
        let mathml_str = "<math display='block' id='id-0'>
                <mrow id='id-1'>
                <mfrac id='id-2'>
                    <mi id='id-3'>x</mi>
                    <mi id='id-4'>y</mi>
                </mfrac>
                <mo id='id-5'>&#x2062;</mo>
                <msqrt id='id-6'><mi id='id-7'>z</mi></msqrt>
                </mrow>
            </math>";
        init_prefs(mathml_str, "Character", "pl")?;
        return MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            test_command("ZoomInAll", mathml, "id-3")?;
            let speech = test_command("MoveNext", mathml, "id-4")?;
            assert_eq!("przejdź w prawo; do mianownika; y", speech);
            let speech = test_command("MoveNext", mathml, "id-7")?;
            assert_eq!("przejdź w prawo; z mianownika; do pierwiastka; z", speech);
            let speech = test_command("MovePrevious", mathml, "id-4")?;
            assert_eq!("przejdź w lewo; z pierwiastka; do mianownika; y", speech);
            let speech = test_command("MovePrevious", mathml, "id-3")?;
            assert_eq!("przejdź w lewo; do licznika; x", speech);
            return Ok( () );
        });
    }

    #[test]
    fn move_char_speech_ru() -> Result<()> {
        let mathml_str = "<math display='block' id='id-0'>
                <mrow id='id-1'>
                <mfrac id='id-2'>
                    <mi id='id-3'>x</mi>
                    <mi id='id-4'>y</mi>
                </mfrac>
                <mo id='id-5'>&#x2062;</mo>
                <msqrt id='id-6'><mi id='id-7'>z</mi></msqrt>
                </mrow>
            </math>";
        init_prefs(mathml_str, "Character", "ru")?;
        return MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            test_command("ZoomInAll", mathml, "id-3")?;
            let speech = test_command("MoveNext", mathml, "id-4")?;
            assert_eq!("перемещение вправо; в знаменатель; игрек", speech);
            let speech = test_command("MoveNext", mathml, "id-7")?;
            assert_eq!("перемещение вправо; из знаменателя; в подкоренное выражение; зэт", speech);
            let speech = test_command("MovePrevious", mathml, "id-4")?;
            assert_eq!("перемещение влево; из подкоренного выражения; в знаменатель; игрек", speech);
            let speech = test_command("MovePrevious", mathml, "id-3")?;
            assert_eq!("перемещение влево; в числитель; икс", speech);
            return Ok( () );
        });
    }
    
    #[test]
    fn move_inside_leaves() -> Result<()> {
        let mathml_str = "<math display='block' id='id-0'>
                <mrow id='id-1'>
                    <mfrac id='id-2'>
                        <mi id='id-3'>top</mi>
                        <mi id='id-4'>αβγ</mi>
                    </mfrac>
                </mrow>
            </math>";
        init_default_prefs(mathml_str, "Character")?;
        return MATHML_INSTANCE.with(|package_instance| {
        let package_instance = package_instance.borrow();
        let mathml = get_element(&package_instance);
        test_command("ZoomInAll", mathml, "id-3")?;
        assert_eq!("zoomed in to first character; t", test_command("ZoomIn", mathml, "id-3")?);
        assert_eq!("move right; o", test_command("MoveNext", mathml, "id-3")?);
        assert_eq!("move right; p", test_command("MoveNext", mathml, "id-3")?);
        assert_eq!("move right; in denominator; αβγ", test_command("MoveNext", mathml, "id-4")?);
        assert_eq!("zoomed in to first character; alpha", test_command("ZoomIn", mathml, "id-4")?);
        assert_eq!("move right; beta", test_command("MoveNext", mathml, "id-4")?);
        assert_eq!("move right; gamma", test_command("MoveNext", mathml, "id-4")?);
        assert_eq!("cannot move right; end of math", test_command("MoveNext", mathml, "id-4")?);
        assert_eq!("move left; beta", test_command("MovePrevious", mathml, "id-4")?);
        assert_eq!("zoom out; αβγ", test_command("ZoomOut", mathml, "id-4")?);

        return Ok( () );
        });
    }

    /// Zooming into a leaf whose intent only renames it (`gcd` → greatest-common-divisor)
    /// stays on that `<mi>` and steps through its characters.
    #[test]
    fn leaf_intent_character_zoom() -> Result<()> {
        let mathml_str = "<math id='math'><mi id='gcd' intent='greatest-common-divisor'>gcd</mi></math>";
        init_default_prefs(mathml_str, "Enhanced")?;
        return MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            assert_eq!("zoomed in to first character; g", test_command("ZoomIn", mathml, "gcd")?);
            assert_eq!("move right; c", test_command("MoveNext", mathml, "gcd")?);
            assert_eq!("move right; d", test_command("MoveNext", mathml, "gcd")?);
            assert_eq!("cannot move right; end of math", test_command("MoveNext", mathml, "gcd")?);
            return Ok( () );
        });
    }

    /// `(f∘g)(x)` wraps the nested head in `apply-function`. That wrapper must keep the source mrow id
    /// so moving onto it does not store an empty id.
    #[test]
    fn nested_intent_head_keeps_id() -> Result<()> {
        let mathml_str = "<math id='math'><mrow id='eq'><mi id='y'>y</mi><mo id='eq-sign'>=</mo>
            <mrow id='apply' intent='$c($a)'>
                <mrow id='comp' arg='c' intent='_composed-with:infix($f,$g)'><mi id='f'>f</mi><mo id='circ'>∘</mo><mi id='g'>g</mi></mrow>
                <mo id='open'>(</mo><mi id='x' arg='a'>x</mi><mo id='close'>)</mo>
            </mrow>
        </mrow></math>";
        init_default_prefs(mathml_str, "Enhanced")?;
        return MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            assert_eq!("zoom in; y", test_command("ZoomIn", mathml, "y")?);
            assert_eq!("move right; is equal to", test_command("MoveNext", mathml, "eq-sign")?);
            assert_eq!("move right; f composed with g, times x", test_command("MoveNext", mathml, "apply")?);
            assert_eq!("zoom in; f composed with g", test_command("ZoomIn", mathml, "comp")?);
            return Ok( () );
        });
    }
    
    #[test]
    fn move_enhanced_times() -> Result<()> {
        let mathml_str = "<math display='block' id='id-0'>
        <mrow displaystyle='true' id='id-1'>
          <mn id='id-2'>2</mn>
          <mo id='id-3'>&#x2062;</mo>
          <mrow id='id-4'>
            <mo id='id-5'>(</mo>
            <mrow id='id-6'>
              <mn id='id-7'>1</mn>
              <mo id='id-8'>-</mo>
              <mi id='id-9'>x</mi>
            </mrow>
            <mo id='id-10'>)</mo>
          </mrow>
        </mrow>
       </math>";
        init_default_prefs(mathml_str, "Enhanced")?;
        return MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            test_command("ZoomIn", mathml, "id-2")?;
            assert_eq!("move right; times", test_command("MoveNext", mathml, "id-3")?);
            assert_eq!("move right; 1 minus x", test_command("MoveNext", mathml, "id-6")?);
            assert_eq!("move left; times", test_command("MovePrevious", mathml, "id-3")?);
            assert_eq!("move left; 2", test_command("MovePrevious", mathml, "id-2")?);

            return Ok( () );
        });
    }
    
    #[test]
    fn move_simple_no_times() -> Result<()> {
        let mathml_str = "<math display='block' id='id-0'>
        <mrow displaystyle='true' id='id-1'>
          <mn id='id-2'>2</mn>
          <mo id='id-3'>&#x2062;</mo>
          <mrow id='id-4'>
            <mo id='id-5'>(</mo>
            <mrow id='id-6'>
              <mn id='id-7'>1</mn>
              <mo id='id-8'>-</mo>
              <mi id='id-9'>x</mi>
            </mrow>
            <mo id='id-10'>)</mo>
          </mrow>
        </mrow>
       </math>";
        init_default_prefs(mathml_str, "Simple")?;
        set_preference("SpeechStyle", "ClearSpeak")?;
        return MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            test_command("ZoomIn", mathml, "id-2")?;
            assert_eq!("move right; open paren", test_command("MoveNext", mathml, "id-5")?);
            assert_eq!("move right; 1", test_command("MoveNext", mathml, "id-7")?);
            assert_eq!("move left; open paren", test_command("MovePrevious", mathml, "id-5")?);
            assert_eq!("move left; 2", test_command("MovePrevious", mathml, "id-2")?);

            return Ok( () );
        });
    }
    
    
    #[test]
    fn move_cell() -> Result<()> {
        let mathml_str = "<math id='nav-0'>
        <mtable id='nav-1'>
          <mtr id='nav-2'>
            <mtd id='nav-3'> <mn id='nav-4'>1</mn></mtd>
            <mtd id='nav-5'> <mn id='nav-6'>2</mn></mtd>
            <mtd id='nav-7'><mn id='nav-8'>3</mn> </mtd>
          </mtr>
          <mtr id='nav-9'>
            <mtd id='nav-10'>
              <mrow id='nav-11'>
                <mi id='nav-12'>x</mi>
                <mo id='nav-13'>-</mo>
                <mi id='nav-14'>y</mi>
              </mrow>
            </mtd>
            <mtd id='nav-15'>
              <mfrac id='nav-16'>
                <mn id='nav-17'>1</mn>
                <mn id='nav-18'>2</mn>
              </mfrac>
            </mtd>
            <mtd id='nav-19'>
              <mi id='nav-20'>z</mi>
            </mtd>
          </mtr>
          <mtr id='nav-21'>
            <mtd id='nav-22'><mn id='nav-23'>7</mn> </mtd>
            <mtd id='nav-24'><mn id='nav-25'>8</mn> </mtd>
            <mtd id='nav-26'> <mn id='nav-27'>9</mn></mtd>
          </mtr>
          <mtr id='nav-28'>
            <mtd id='nav-29'>
              <mrow id='nav-30'>
                <mi id='nav-31'>sin</mi>
                <mo id='nav-32'>&#x2061;</mo>
                <mi id='nav-33'>x</mi>
              </mrow>
            </mtd>
            <mtd id='nav-34'>
              <msup id='nav-35'>
                <mi id='nav-36'>e</mi>
                <mi id='nav-37'>x</mi>
              </msup>
            </mtd>
            <mtd id='nav-38'>
              <mrow id='nav-39'>
                <mn id='nav-40'>2</mn>
                <mo id='nav-41'>-</mo>
                <mi id='nav-42'>y</mi>
              </mrow>
            </mtd>
          </mtr>
        </mtable>
       </math>";
        init_default_prefs(mathml_str, "Enhanced")?;
        return MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            test_command("ZoomInAll", mathml, "nav-4")?;
            test_command("MoveCellNext", mathml, "nav-6")?;
            test_command("MoveCellNext", mathml, "nav-8")?;
            test_command("MoveCellNext", mathml, "nav-8")?;
            test_command("MoveCellDown", mathml, "nav-20")?;
            test_command("MoveCellDown", mathml, "nav-27")?;
            let speech = test_command("MoveCellDown", mathml, "nav-39")?;
            assert_eq!(speech, "move down; row 4, column 3; 2 minus y");
            let speech = test_command("MoveCellDown", mathml, "nav-39")?;
            assert_eq!(speech, "cannot move down; no next row");
            test_command("MoveCellPrevious", mathml, "nav-35")?;
            test_command("ZoomIn", mathml, "nav-36")?;
            test_command("MoveCellUp", mathml, "nav-25")?;
            test_command("MoveCellUp", mathml, "nav-16")?;
            test_command("MoveCellUp", mathml, "nav-6")?;
            test_command("MoveCellUp", mathml, "nav-6")?;

            return Ok( () );
        });
    }
    
    #[test]
    fn move_cell_char_mode() -> Result<()> {
        let mathml_str = "<math id='nav-0'>
        <mtable id='nav-1'>
          <mtr id='nav-2'>
            <mtd id='nav-3'> <mn id='nav-4'>1</mn></mtd>
            <mtd id='nav-5'> <mn id='nav-6'>2</mn></mtd>
            <mtd id='nav-7'><mn id='nav-8'>3</mn> </mtd>
          </mtr>
          <mtr id='nav-9'>
            <mtd id='nav-10'>
              <mrow id='nav-11'>
                <mi id='nav-12'>x</mi>
                <mo id='nav-13'>-</mo>
                <mi id='nav-14'>y</mi>
              </mrow>
            </mtd>
            <mtd id='nav-15'>
              <mfrac id='nav-16'>
                <mn id='nav-17'>1</mn>
                <mn id='nav-18'>2</mn>
              </mfrac>
            </mtd>
            <mtd id='nav-19'>
              <mi id='nav-20'>z</mi>
            </mtd>
          </mtr>
          <mtr id='nav-21'>
            <mtd id='nav-22'><mn id='nav-23'>7</mn> </mtd>
            <mtd id='nav-24'><mn id='nav-25'>8</mn> </mtd>
            <mtd id='nav-26'> <mn id='nav-27'>9</mn></mtd>
          </mtr>
          <mtr id='nav-28'>
            <mtd id='nav-29'>
              <mrow id='nav-30'>
                <mi id='nav-31'>sin</mi>
                <mo id='nav-32'>&#x2061;</mo>
                <mi id='nav-33'>x</mi>
              </mrow>
            </mtd>
            <mtd id='nav-34'>
              <msup id='nav-35'>
                <mi id='nav-36'>e</mi>
                <mi id='nav-37'>x</mi>
              </msup>
            </mtd>
            <mtd id='nav-38'>
              <mrow id='nav-39'>
                <mn id='nav-40'>2</mn>
                <mo id='nav-41'>-</mo>
                <mi id='nav-42'>y</mi>
              </mrow>
            </mtd>
          </mtr>
        </mtable>
       </math>";
       init_default_prefs(mathml_str, "Character")?;
       return MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            NAVIGATION_STATE.with(|nav_stack| {
                nav_stack.borrow_mut().push(NavigationPosition{
                    current_node: "nav-8".to_string(),
                    current_node_offset: 0
                }, "None")
            });
            test_command("MoveNext", mathml, "nav-12")?;
            test_command("MoveNext", mathml, "nav-13")?;
            test_command("MoveNext", mathml, "nav-14")?;
            test_command("MoveNext", mathml, "nav-17")?;
            test_command("MovePrevious", mathml, "nav-14")?;
            test_command("MoveCellNext", mathml, "nav-17")?;
            test_command("MoveCellPrevious", mathml, "nav-14")?;
            test_command("MovePrevious", mathml, "nav-13")?;
            test_command("MovePrevious", mathml, "nav-12")?;
            test_command("MoveCellPrevious", mathml, "nav-12")?;
            test_command("MovePrevious", mathml, "nav-8")?;
            test_command("MoveCellDown", mathml, "nav-20")?;
            test_command("MoveCellDown", mathml, "nav-27")?;
            test_command("MoveCellDown", mathml, "nav-40")?;
            test_command("MoveCellDown", mathml, "nav-40")?;
            test_command("MoveCellPrevious", mathml, "nav-37")?;
            test_command("MoveCellUp", mathml, "nav-25")?;

            return Ok( () );
        });
    }

    #[test]
    fn move_cell_elem_math_addition() -> Result<()> {
        let mathml_str = r#"<math id='nav-0'>
        <mstack id='nav-1'>
          <mn id='nav-2'>424</mn>
          <msrow id='nav-3'>
            <mo id='nav-4'>+</mo>
            <none id='nav-5'/>
            <mn id='nav-6'>33</mn>
          </msrow>
          <msline id='nav-7'/>
        </mstack>
        </math>"#;
        init_default_prefs(mathml_str, "Enhanced")?;
        return MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            test_command("ZoomInAll", mathml, "nav-2-1")?;
            test_command("MoveCellNext", mathml, "nav-2-2")?;
            test_command("MoveCellDown", mathml, "nav-6-1")?;
            test_command("MoveCellNext", mathml, "nav-6-2")?;
            assert_eq!("cannot move right; no next column", test_command("MoveCellNext", mathml, "nav-6-2")?.trim_end_matches(';'));
            test_command("MoveCellPrevious", mathml, "nav-6-1")?;
            test_command("MoveCellPrevious", mathml, "nav-5")?;
            test_command("MoveCellPrevious", mathml, "nav-4")?;
            assert_eq!("cannot move left; no previous column", test_command("MoveCellPrevious", mathml, "nav-4")?.trim_end_matches(';'));
            test_command("MoveCellUp", mathml, "nav-2-none-3")?;
            test_command("ZoomOut", mathml, "nav-2")?;
            test_command("MoveCellDown", mathml, "nav-3")?;
            test_command("ZoomOut", mathml, "nav-1")?;
            return Ok(());
        });
    }

    #[test]
    fn move_cell_elem_math_column() -> Result<()> {
        init_logger();
        let mathml_str = r#"<math display='block' id='M6qsyqqx-0' data-id-added='true'>
            <mstack id='id-1'>
                <msrow id='id-2'>
                <mn id='id-3'>23</mn>
                </msrow>
                <msrow id='id-4'>
                <mo id='id-5'>+</mo>
                <mn id='id-6'>45</mn>
                </msrow>
                <msline id='id-7'></msline>
                <msrow id='id-8'>
                <mn id='id-9'>68</mn>
                </msrow>
            </mstack>
            </math>"#;
        init_default_prefs(mathml_str, "Enhanced")?;
        return MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            test_command("ZoomInAll", mathml, "id-3-1")?;
            test_command("MoveCellNext", mathml, "id-3-2")?;
            NAVIGATION_STATE.with(|nav_stack| {
                let (id, offset) = nav_stack.borrow().get_navigation_mathml_id(mathml);
                assert_eq!(id, "id-3-2");
                assert_eq!(offset, 0);
            });
            test_command("MoveCellNext", mathml, "id-3-2")?;
            NAVIGATION_STATE.with(|nav_stack| {
                let (id, offset) = nav_stack.borrow().get_navigation_mathml_id(mathml);
                assert_eq!(id, "id-3-2");
                assert_eq!(offset, 0);
            });
            test_command("MoveCellDown", mathml, "id-6-2")?;
            NAVIGATION_STATE.with(|nav_stack| {
                let (id, offset) = nav_stack.borrow().get_navigation_mathml_id(mathml);
                assert_eq!(id, "id-6-2");
                assert_eq!(offset, 0);
            });
            test_command("MoveCellPrevious", mathml, "id-6-1")?;
            NAVIGATION_STATE.with(|nav_stack| {
                let (id, offset) = nav_stack.borrow().get_navigation_mathml_id(mathml);
                assert_eq!(id, "id-6-1");
                assert_eq!(offset, 0);
            });
            return Ok(());
        });
    }

    #[test]
    fn move_cell_elem_math_carries() -> Result<()> {
        let mathml_str = r#"<math id='nav-0'>
        <mstack id='nav-1'>
          <mscarries id='nav-c0' crossout='updiagonalstrike'>
            <mn id='nav-c1'>2</mn>
            <mn id='nav-c2'>12</mn>
            <mscarry id='nav-c3' crossout='none'><none id='nav-c4'/></mscarry>
          </mscarries>
          <mn id='nav-2'>2327</mn>
          <msrow id='nav-3'>
            <mo id='nav-4'>-</mo>
            <mn id='nav-5'>1156</mn>
          </msrow>
          <msline id='nav-6'/>
          <mn id='nav-7'>1171</mn>
        </mstack>
        </math>"#;
        init_default_prefs(mathml_str, "Enhanced")?;
        return MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            test_command("ZoomInAll", mathml, "nav-c1")?;
            test_command("MoveCellNext", mathml, "nav-c2")?;
            test_command("MoveCellNext", mathml, "nav-c3")?;
            test_command("MoveCellPrevious", mathml, "nav-c2")?;
            test_command("MoveCellDown", mathml, "nav-2-3")?;
            test_command("MoveCellDown", mathml, "nav-5-3")?;
            test_command("MoveCellUp", mathml, "nav-2-3")?;
            test_command("MoveCellUp", mathml, "nav-c2")?;
            // the carry is "12": land on all of it, not on a character inside of it
            NAVIGATION_STATE.with(|nav_stack| {
                let (id, offset) = nav_stack.borrow().get_navigation_mathml_id(mathml);
                assert_eq!(id, "nav-c2");
                assert_eq!(offset, 0);
            });
            assert_eq!("cannot move up; no previous row", test_command("MoveCellUp", mathml, "nav-c2")?.trim_end_matches(';'));
            return Ok(());
        });
    }

    #[test]
    fn zoom_in_elem_math_row_column_speech() -> Result<()> {
        init_logger();
        let mathml_str = r#"<math id='nav-0'>
        <mstack id='nav-1'>
          <mn id='row-1'>23</mn>
          <msrow id='row-2'><mo id='nav-op'>+</mo><mn id='row2-45'>45</mn></msrow>
        </mstack>
        </math>"#;
        init_default_prefs(mathml_str, "Enhanced")?;
        return MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            assert_eq!("zoom in; row 1, 23", test_command("ZoomIn", mathml, "row-1")?);
            assert_eq!("zoom in; 2 in the tens column", test_command("ZoomIn", mathml, "row-1-1")?);
            assert_eq!("zoom out; row 1; 23", test_command("ZoomOut", mathml, "row-1")?);
            assert_eq!("move down; row 2; plus 45", test_command("MoveCellDown", mathml, "row-2")?);
            assert_eq!("zoom in; plus", test_command("ZoomIn", mathml, "nav-op")?);
            assert_eq!("move right; 4 in the tens column", test_command("MoveNext", mathml, "row2-45-1")?);
            return Ok(());
        });
    }

    #[test]
    fn move_cell_elem_math_from_mstack() -> Result<()> {
        let mathml_str = r#"<math id='nav-0'>
        <mstack id='nav-1'>
          <mn id='nav-2'>424</mn>
          <msrow id='nav-3'>
            <mo id='nav-4'>+</mo>
            <none id='nav-5'/>
            <mn id='nav-6'>33</mn>
          </msrow>
          <msline id='nav-7'/>
        </mstack>
        </math>"#;
        init_default_prefs(mathml_str, "Enhanced")?;
        return MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            NAVIGATION_STATE.with(|nav_stack| {
                nav_stack.borrow_mut().push(NavigationPosition{
                    current_node: "nav-1".to_string(),
                    current_node_offset: 0
                }, "None")
            });
            test_command("MoveCellDown", mathml, "nav-3")?;
            test_command("MoveCellDown", mathml, "nav-7")?;
            test_command("MoveCellDown", mathml, "nav-7")?;
            return Ok(());
        });
    }

    #[test]
    fn move_cell_elem_math_from_msrow() -> Result<()> {
        let mathml_str = r#"<math id='nav-0'>
        <mstack id='nav-1'>
          <mn id='nav-2'>424</mn>
          <msrow id='nav-3'>  <mo id='nav-4'>+</mo> <none id='nav-5'/>  </msrow>
          <msline id='nav-7'/>
        </mstack>
        </math>"#;
        init_default_prefs(mathml_str, "Enhanced")?;
        return MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            NAVIGATION_STATE.with(|nav_stack| {
                nav_stack.borrow_mut().push(NavigationPosition{
                    current_node: "nav-3".to_string(),
                    current_node_offset: 0
                }, "None")
            });
            let speech = test_command("MoveCellNext", mathml, "nav-3")?;
            assert!(!speech.contains("not in table"));
            return Ok(());
        });
    }

    #[test]
    fn move_cell_elem_math_horizontal_speech() -> Result<()> {
        let mathml_str = r#"<math id='nav-0'>
        <mstack id='nav-1'>
          <mscarries id='nav-c0' crossout='updiagonalstrike'>
            <mn id='nav-c1'>2</mn>
            <mn id='nav-c2'>12</mn>
          </mscarries>
          <mn id='nav-2'>2327</mn>
          <msrow id='nav-3'>
            <mo id='nav-4'>-</mo>
            <mn id='nav-5'>1156</mn>
          </msrow>
        </mstack>
        </math>"#;
        init_default_prefs(mathml_str, "Enhanced")?;
        return MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            test_command("ZoomInAll", mathml, "nav-c1")?;
            let speech = test_command("MoveCellNext", mathml, "nav-c2")?;
            assert!(speech.contains("ones column"), "expected place-value column speech, got: {speech}");
            assert!(!speech.contains("column 2"), "expected no numeric column index, got: {speech}");
            return Ok(());
        });
    }

    #[test]
    fn add_four_numbers_elem_math() -> Result<()> {
        init_logger();
        let mathml_str = r#"<math id='nav-0'>
        <mstack id='mstack'>
          <msrow id='row-r1'><mn id='mn-1'>8</mn></msrow>
          <msrow id='row-r2'><mn id='mn-2'>13</mn></msrow>
          <msrow id='row-r3'><mn id='mn-3'>462</mn></msrow>
          <msrow id='row-plus'><mo id='row-op'>+</mo><none id='row-pad'/><mn id='row-plus-4'>4</mn><mn id='row-plus-5'>5</mn></msrow>
          <msline id='row-line'/>
          <msrow id='row-result'><mn id='row-r'>1</mn><mn id='row-s'>2</mn><mn id='row-t'>8</mn></msrow>
        </mstack>
        </math>"#;
        init_default_prefs(mathml_str, "Enhanced")?;
        return MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            assert_eq!("zoom in; row 1, 8", test_command("ZoomIn", mathml, "row-r1")?);
            assert_eq!("move down; row 2; 13", test_command("MoveCellDown", mathml, "row-r2")?);
            assert_eq!("move down; row 3; 462", test_command("MoveCellDown", mathml, "row-r3")?);
            assert_eq!("move down; row 4; plus 45", test_command("MoveCellDown", mathml, "row-plus")?);
            return Ok(());
        });
    }
    
    // Grid layout after canonicalization (columns left to right):
    //   a:  a-none-3  a-1  a-2  a-3      (123)
    //   r:  op        b-1  b-2  b-3      (+456)
    //   l:  msline (not a cell row)
    //   c:  c-none-3  c-1  c-2  c-3      (579)
    const ELEM_ADD_3_DIGITS: &str = r#"<math id='m'><mstack id='s'>
        <mn id='a'>123</mn>
        <msrow id='r'><mo id='op'>+</mo><mn id='b'>456</mn></msrow>
        <msline id='l'/>
        <mn id='c'>579</mn>
        </mstack></math>"#;

    // The second operand is shorter, so its operator is in the tens column:  op  b
    const ELEM_ADD_SHORT_OPERAND: &str = r#"<math id='m'><mstack id='s'>
        <mn id='a'>83</mn>
        <msrow id='r'><mo id='op'>+</mo><mn id='b'>5</mn></msrow>
        <msline id='l'/>
        <mn id='c'>88</mn>
        </mstack></math>"#;

    // Carries row:  cr-none-2  c1  c2
    const ELEM_ADD_CARRIES: &str = r#"<math id='m'><mstack id='s'>
        <mscarries id='cr'><mn id='c1'>1</mn><none id='c2'/></mscarries>
        <mn id='a'>27</mn>
        <msrow id='r'><mo id='op'>+</mo><mn id='b'>14</mn></msrow>
        <msline id='l'/>
        <mn id='c'>41</mn>
        </mstack></math>"#;

    // Decimal points get their own column; 1.5 is padded on the right with a-none-_3.
    const ELEM_ADD_DECIMALS: &str = r#"<math id='m'><mstack id='s'>
        <mn id='a'>1.5</mn>
        <msrow id='r'><mo id='op'>+</mo><mn id='b'>2.25</mn></msrow>
        <msline id='l'/>
        <mn id='c'>3.75</mn>
        </mstack></math>"#;

    // msgroup is flattened into the grid; rows are a (12), r (× r-none-1 b), c (36).
    const ELEM_MULT_MSGROUP: &str = r#"<math id='m'><mstack id='s'>
        <msgroup id='g'><mn id='a'>12</mn><msrow id='r'><mo id='op'>&#xD7;</mo><mn id='b'>3</mn></msrow></msgroup>
        <msline id='l'/>
        <mn id='c'>36</mn>
        </mstack></math>"#;

    /// Load `mathml_str`, start navigation at `start_id`, then run each command and check the id it lands on.
    fn check_elem_math_nav(mathml_str: &str, start_id: &str, steps: &[(&'static str, &str)]) -> Result<()> {
        init_default_prefs(mathml_str, "Enhanced")?;
        if !start_id.is_empty() {
            set_navigation_node(start_id, 0)?;
        }
        return MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            for (command, expected_id) in steps {
                test_command(command, mathml, expected_id)?;
            }
            return Ok(());
        });
    }

    /// ZoomInAll from the whole expression lands on the first digit, skipping the leading padding cell.
    #[test]
    fn elem_math_zoom_in_all_skips_leading_padding() -> Result<()> {
        return check_elem_math_nav(ELEM_ADD_3_DIGITS, "", &[("ZoomInAll", "a-1")]);
    }

    /// MoveCellNext walks across the digits of a row and stays put at the last column.
    #[test]
    fn elem_math_move_cell_next_across_row() -> Result<()> {
        return check_elem_math_nav(ELEM_ADD_3_DIGITS, "a-1", &[
            ("MoveCellNext", "a-2"),
            ("MoveCellNext", "a-3"),
            ("MoveCellNext", "a-3"),
        ]);
    }

    /// MoveCellPrevious walks left through digits into the padding cell and stops at the first column.
    #[test]
    fn elem_math_move_cell_previous_into_padding() -> Result<()> {
        return check_elem_math_nav(ELEM_ADD_3_DIGITS, "a-3", &[
            ("MoveCellPrevious", "a-2"),
            ("MoveCellPrevious", "a-1"),
            ("MoveCellPrevious", "a-none-3"),
            ("MoveCellPrevious", "a-none-3"),
        ]);
    }

    /// MoveCellDown keeps the column, stops on the msline, then continues in that column.
    #[test]
    fn elem_math_move_cell_down_skips_msline() -> Result<()> {
        return check_elem_math_nav(ELEM_ADD_3_DIGITS, "a-2", &[
            ("MoveCellDown", "b-2"),
            ("MoveCellDown", "l"),
            ("MoveCellDown", "c-2"),
            ("MoveCellDown", "c-2"),
        ]);
    }

    /// MoveCellUp keeps the column, stops on the msline, and stays put on the top row.
    #[test]
    fn elem_math_move_cell_up_skips_msline() -> Result<()> {
        return check_elem_math_nav(ELEM_ADD_3_DIGITS, "c-3", &[
            ("MoveCellUp", "l"),
            ("MoveCellUp", "b-3"),
            ("MoveCellUp", "a-3"),
            ("MoveCellUp", "a-3"),
        ]);
    }

    /// Moving left or right on a line moves to the next column of the line, says it, and then says the line.
    /// At the end of the line, the speech is the same as at the end of a row. The column is used when moving off the line.
    #[test]
    fn elem_math_move_along_line() -> Result<()> {
        init_default_prefs(ELEM_ADD_3_DIGITS, "Enhanced")?;
        set_navigation_node("b-2", 0)?;
        return MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            assert_eq!("move down; row 3; equals", test_command("MoveCellDown", mathml, "l")?);
            assert_eq!("move right; ones column; equals", test_command("MoveNext", mathml, "l")?);
            assert_eq!("cannot move right; no next column", test_command("MoveCellNext", mathml, "l")?);
            assert_eq!("undo move right; tens column; equals", test_command("MoveLastLocation", mathml, "l")?);
            assert_eq!("move left; hundreds column; equals", test_command("MoveCellPrevious", mathml, "l")?);
            assert_eq!("move left; operator column; equals", test_command("MovePrevious", mathml, "l")?);
            assert_eq!("cannot move left; no previous column", test_command("MovePrevious", mathml, "l")?);
            assert_eq!("move down; row 4; nothing in the operator column", test_command("MoveCellDown", mathml, "c-none-3")?);
            assert_eq!("move up; row 3; equals", test_command("MoveCellUp", mathml, "l")?);
            assert_eq!("move up; row 2; plus", test_command("MoveCellUp", mathml, "op")?);
            return Ok(());
        });
    }

    /// If the column of a line isn't known, moving to the next cell goes to the first column and moving to the previous cell goes
    /// to the last one. With the whole line selected, moving right or left goes to the next or previous row, as for other rows.
    #[test]
    fn elem_math_move_along_line_without_column() -> Result<()> {
        assert_eq!("move right; operator column; equals", elem_math_speech(ELEM_ADD_3_DIGITS, "Enhanced", "l", 0, "MoveCellNext", "l")?);
        assert_eq!("move left; ones column; equals", elem_math_speech(ELEM_ADD_3_DIGITS, "Enhanced", "l", 0, "MoveCellPrevious", "l")?);
        assert_eq!("move right; 579", elem_math_speech(ELEM_ADD_3_DIGITS, "Enhanced", "l", 0, "MoveNext", "c")?);
        return Ok(());
    }

    /// The operator column is a real grid column: moving down from the padding cell reaches the operator.
    #[test]
    fn elem_math_move_cell_down_operator_column() -> Result<()> {
        return check_elem_math_nav(ELEM_ADD_3_DIGITS, "a-none-3", &[
            ("MoveCellDown", "op"),
            ("MoveCellDown", "l"),
            ("MoveCellDown", "c-none-3"),
            ("MoveCellUp", "l"),
            ("MoveCellUp", "op"),
            ("MoveCellNext", "b-1"),
        ]);
    }

    /// The operator is drawn next to a shorter operand, so moving down from the tens digit lands on the operator.
    #[test]
    fn elem_math_move_cell_down_into_padded_operand() -> Result<()> {
        return check_elem_math_nav(ELEM_ADD_SHORT_OPERAND, "a-1", &[
            ("MoveCellDown", "op"),
            ("MoveCellNext", "b"),
            ("MoveCellDown", "l"),
            ("MoveCellDown", "c-2"),
        ]);
    }

    /// Carry digits sit in the same columns as the digits below them.
    #[test]
    fn elem_math_move_between_carries_and_digits() -> Result<()> {
        return check_elem_math_nav(ELEM_ADD_CARRIES, "c1", &[
            ("MoveCellDown", "a-1"),
            ("MoveCellUp", "c1"),
            ("MoveCellNext", "c2"),
            ("MoveCellDown", "a-2"),
            ("MoveCellDown", "b-2"),
        ]);
    }

    /// Decimal points occupy their own column, so vertical moves keep digits aligned on the point.
    #[test]
    fn elem_math_decimal_point_column() -> Result<()> {
        return check_elem_math_nav(ELEM_ADD_DECIMALS, "a-1", &[
            ("MoveCellNext", "a-2"),
            ("MoveCellDown", "b-2"),
            ("MoveCellDown", "l"),
            ("MoveCellDown", "c-2"),
        ]);
    }

    /// The right-hand padding of a shorter decimal is reachable from the longer decimal below it.
    #[test]
    fn elem_math_decimal_trailing_padding() -> Result<()> {
        return check_elem_math_nav(ELEM_ADD_DECIMALS, "b-4", &[
            ("MoveCellUp", "a-none-_3"),
            ("MoveCellPrevious", "a-3"),
            ("MoveCellDown", "b-3"),
        ]);
    }

    /// Rows inside an msgroup are navigated like any other grid row.
    #[test]
    fn elem_math_move_cell_through_msgroup() -> Result<()> {
        return check_elem_math_nav(ELEM_MULT_MSGROUP, "a-2", &[
            ("MoveCellDown", "b"),
            ("MoveCellDown", "l"),
            ("MoveCellDown", "c-2"),
            ("MoveCellUp", "l"),
            ("MoveCellUp", "b"),
            ("MoveCellUp", "a-2"),
        ]);
    }

    /// ZoomOut from a digit goes to its row and then to the stack.
    #[test]
    fn elem_math_zoom_out_digit_to_row_to_stack() -> Result<()> {
        return check_elem_math_nav(ELEM_ADD_3_DIGITS, "b-2", &[
            ("ZoomOut", "r"),
            ("ZoomOut", "s"),
        ]);
    }

    /// ZoomOutAll from a digit goes straight to the stack.
    #[test]
    fn elem_math_zoom_out_all_from_digit() -> Result<()> {
        return check_elem_math_nav(ELEM_ADD_3_DIGITS, "c-3", &[("ZoomOutAll", "s")]);
    }

    /// At row level, MoveCellDown moves to the next row (the msline is a row) and stays put on the last row.
    #[test]
    fn elem_math_move_cell_down_between_rows() -> Result<()> {
        return check_elem_math_nav(ELEM_ADD_3_DIGITS, "a", &[
            ("MoveCellDown", "r"),
            ("MoveCellDown", "l"),
            ("MoveCellDown", "c"),
            ("MoveCellDown", "c"),
        ]);
    }

    /// At row level, MoveCellUp moves to the previous row (the msline is a row) and stays put on the first row.
    #[test]
    fn elem_math_move_cell_up_between_rows() -> Result<()> {
        return check_elem_math_nav(ELEM_ADD_3_DIGITS, "c", &[
            ("MoveCellUp", "l"),
            ("MoveCellUp", "r"),
            ("MoveCellUp", "a"),
            ("MoveCellUp", "a"),
        ]);
    }

    /// At row level, an mscarries row is a row: MoveCellDown leaves it and MoveCellUp returns to it.
    #[test]
    fn elem_math_move_cell_mscarries_row() -> Result<()> {
        return check_elem_math_nav(ELEM_ADD_CARRIES, "cr", &[
            ("MoveCellDown", "a"),
            ("MoveCellUp", "cr"),
            ("MoveCellUp", "cr"),
        ]);
    }

    /// In mlongdiv, the divisor and the result are rows. The dividend is a digit-split msrow that keeps the mn's id, and so is
    /// the result when it is drawn on top of the stack (as it is here).
    /// In this style, the divisor is beside the dividend (nothing is above or below it) and the result is above the dividend.
    #[test]
    fn elem_math_move_cell_mlongdiv_rows() -> Result<()> {
        let mathml_str = r#"<math id='m'><mlongdiv id='d' longdivstyle='lefttop'>
            <mn id='dv'>3</mn>
            <mn id='q'>14</mn>
            <mn id='dd'>42</mn>
            <msrow id='r1'><mn>3</mn></msrow>
            <msline id='l1'/>
            <msrow id='r2'><mn>12</mn></msrow>
            </mlongdiv></math>"#;
        check_elem_math_nav(mathml_str, "dv", &[
            ("MoveCellDown", "dv"),
        ])?;
        check_elem_math_nav(mathml_str, "q", &[
            ("MoveCellDown", "dd"),
            ("ZoomIn", "dd-1"),
            ("ZoomOut", "dd"),
            ("MoveCellDown", "r1"),
            ("MoveCellDown", "l1"),
            ("MoveCellDown", "r2"),
            ("MoveCellDown", "r2"),
        ])?;
        return check_elem_math_nav(mathml_str, "r2", &[
            ("MoveCellUp", "l1"),
            ("MoveCellUp", "r1"),
            ("MoveCellUp", "dd"),
            ("ZoomIn", "dd-1"),
            ("ZoomOut", "dd"),
            ("MoveCellUp", "q"),
            ("MoveCellUp", "q"),
        ]);
    }

    /// Two zooms from the addition problem land on the hundreds digit and name that column.
    #[test]
    fn elem_math_zoom_in_twice_to_hundreds_column() -> Result<()> {
        let mathml_str = r#"<math id='m'><mstack id='s'>
            <mn id='a'>123</mn>
            <msrow id='r'><mo id='op'>+</mo><mn id='b'>456</mn></msrow>
            <msline id='l'/>
            <mn id='c'>579</mn>
            </mstack></math>"#;
        init_default_prefs(mathml_str, "Enhanced")?;
        let first = MATHML_INSTANCE.with(|package_instance| {
            return test_command("ZoomIn", get_element(&package_instance.borrow()), "a");
        })?;
        let second = MATHML_INSTANCE.with(|package_instance| {
            return test_command("ZoomIn", get_element(&package_instance.borrow()), "a-1");
        })?;
        assert_eq!(second, "zoom in; 1 in the hundreds column", "first zoom was: {first}");
        let third = MATHML_INSTANCE.with(|package_instance| {
            return test_command("ZoomIn", get_element(&package_instance.borrow()), "a-1");
        })?;
        assert_eq!(third, "zoomed in all of the way; 1 in the hundreds column");
        let next = MATHML_INSTANCE.with(|package_instance| {
            return test_command("MoveNext", get_element(&package_instance.borrow()), "a-2");
        })?;
        assert_eq!(next, "move right; 2 in the tens column");
        let same = MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            test_command("MovePrevious", mathml, "a-1").expect("back to 1");
            return test_command("MoveCellNext", mathml, "a-2");
        })?;
        assert_eq!(same, next);
        return Ok(());
    }

    /// Zooming into the row that holds the plus sign lands on that sign.
    /// MoveCellDown from a digit keeps the column, including across an msline.
    #[test]
    fn elem_math_zoom_plus_row_and_column_across_line() -> Result<()> {
        let mathml_str = r#"<math id='m'><mstack id='s'>
            <mn id='a'>123</mn>
            <msrow id='r'><mo id='op'>+</mo><mn id='b'>456</mn></msrow>
            <msline id='l'/>
            <mn id='c'>579</mn>
            </mstack></math>"#;
        init_default_prefs(mathml_str, "Enhanced")?;
        let zoom_plus = MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            test_command("ZoomIn", mathml, "a").expect("row");
            test_command("MoveCellDown", mathml, "r").expect("plus row");
            return test_command("ZoomIn", mathml, "op");
        })?;
        assert_eq!(zoom_plus, "zoom in; plus");
        init_default_prefs(mathml_str, "Enhanced")?;
        let across = MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            test_command("ZoomIn", mathml, "a").expect("row");
            test_command("ZoomIn", mathml, "a-1").expect("1");
            test_command("MoveNext", mathml, "a-2").expect("2");
            test_command("MoveCellDown", mathml, "b-2").expect("5 under the 2");
            let on_line = test_command("MoveCellDown", mathml, "l")?;
            assert!(on_line.contains("equals"), "stopping on the line, got: {on_line}");
            let past = test_command("MoveCellDown", mathml, "c-2")?;
            assert!(past.contains('7'), "same column past the line, got: {past}");
            test_command("MoveCellUp", mathml, "l").expect("back to the line");
            return test_command("MoveCellUp", mathml, "b-2");
        })?;
        assert!(across.contains('5'), "back to the 5 in the same column, got: {across}");
        return Ok(());
    }

    /// After one zoom into the addition stack, MoveCellDown speaks the plus with the next row.
    #[test]
    fn elem_math_zoom_then_move_cell_down_says_plus() -> Result<()> {
        let mathml_str = r#"<math id='m'><mstack id='s'>
            <mn id='a'>123</mn>
            <msrow id='r'><mo id='op'>+</mo><mn id='b'>456</mn></msrow>
            <msline id='l'/>
            <mn id='c'>579</mn>
            </mstack></math>"#;
        init_default_prefs(mathml_str, "Enhanced")?;
        let down = MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            test_command("ZoomIn", mathml, "a").expect("zoom in");
            return test_command("MoveCellDown", mathml, "r");
        })?;
        assert_eq!(down, "move down; row 2; plus 456");
        return Ok(());
    }

    /// MoveCellDown to a row says an msrow's operation sign before the number, whether the sign is written before the digits or after them.
    /// Moving to one of the row's digits doesn't say the sign.
    #[test]
    fn elem_math_move_cell_says_operator_in_place() -> Result<()> {
        let leading = r#"<math id='m'><mstack id='s'>
            <mn id='a'>12</mn>
            <msrow id='r'><mo id='op'>+</mo><mn id='b'>34</mn></msrow>
            </mstack></math>"#;
        init_default_prefs(leading, "Enhanced")?;
        set_navigation_node("a", 0)?;
        let row_speech = MATHML_INSTANCE.with(|package_instance| {
            return test_command("MoveCellDown", get_element(&package_instance.borrow()), "r");
        })?;
        let plus_at = row_speech.find("plus").expect(&row_speech);
        let number_at = row_speech.find("34").expect(&row_speech);
        assert!(plus_at < number_at, "operator before the digits should be spoken first, got: {row_speech}");
        set_navigation_node("a-2", 0)?;
        let digit_speech = MATHML_INSTANCE.with(|package_instance| {
            return test_command("MoveCellDown", get_element(&package_instance.borrow()), "b-2");
        })?;
        assert!(!digit_speech.contains("plus"), "moving to a digit doesn't say the row's sign, got: {digit_speech}");

        let trailing = r#"<math id='m'><mstack id='s'>
            <mn id='a'>12</mn>
            <msrow id='r'><mn id='b'>34</mn><mo id='op'>+</mo></msrow>
            </mstack></math>"#;
        init_default_prefs(trailing, "Enhanced")?;
        set_navigation_node("a", 0)?;
        let trailing_row = MATHML_INSTANCE.with(|package_instance| {
            return test_command("MoveCellDown", get_element(&package_instance.borrow()), "r");
        })?;
        let trailing_plus = trailing_row.find("plus").expect(&trailing_row);
        let trailing_number = trailing_row.find("34").expect(&trailing_row);
        assert!(trailing_plus < trailing_number, "the operation sign is spoken before the number, got: {trailing_row}");
        set_navigation_node("a-2", 0)?;
        let trailing_digit = MATHML_INSTANCE.with(|package_instance| {
            return test_command("MoveCellDown", get_element(&package_instance.borrow()), "b-2");
        })?;
        assert!(!trailing_digit.contains("plus"), "moving to a digit doesn't say the row's sign, got: {trailing_digit}");
        return Ok(());
    }

    /// Set `mode`, start at `start_id`, run `command`, check the id it lands on, and return the speech.
    fn elem_math_speech(mathml_str: &str, mode: &str, start_id: &str, start_offset: usize, command: &'static str, expected_id: &str) -> Result<String> {
        init_default_prefs(mathml_str, mode)?;
        set_navigation_node(start_id, start_offset)?;
        return MATHML_INSTANCE.with(|package_instance| {
            return test_command(command, get_element(&package_instance.borrow()), expected_id);
        });
    }

    /// Moving to a row says the sign of that row, not the sign of the row being left.
    #[test]
    fn elem_math_move_up_from_operator_row() -> Result<()> {
        assert_eq!("move up; row 1; 123", elem_math_speech(ELEM_ADD_3_DIGITS, "Enhanced", "r", 0, "MoveCellUp", "a")?);
        return Ok(());
    }

    /// Landing on the operator cell says the operator once.
    #[test]
    fn elem_math_move_to_operator_says_it_once() -> Result<()> {
        assert_eq!("move down; row 2; plus", elem_math_speech(ELEM_ADD_3_DIGITS, "Enhanced", "a-none-3", 0, "MoveCellDown", "op")?);
        return Ok(());
    }

    /// Character mode can speak a single cell of a stack (this was an internal error).
    #[test]
    fn elem_math_character_mode_speaks_cell() -> Result<()> {
        assert_eq!("move up; row 1; 2", elem_math_speech(ELEM_ADD_3_DIGITS, "Character", "b-2", 0, "MoveCellUp", "a-2")?);
        assert_eq!("read current entry; row 2, tens column, 5", elem_math_speech(ELEM_ADD_3_DIGITS, "Character", "b-2", 0, "ReadCellCurrent", "b-2")?);
        return Ok(());
    }

    /// Reading the current entry says the right row for a line, and says that a blank cell has nothing in it.
    #[test]
    fn elem_math_read_line_and_blank_cell() -> Result<()> {
        let line_speech = elem_math_speech(ELEM_ADD_3_DIGITS, "Enhanced", "l", 0, "ReadCellCurrent", "l")?;
        assert!(line_speech.starts_with("read current entry; row 3"), "the line is row 3, got: {line_speech}");
        assert_eq!("read current entry; row 1, no carry in the ones column",
                   elem_math_speech(ELEM_ADD_CARRIES, "Enhanced", "c2", 0, "ReadCellCurrent", "c2")?);
        return Ok(());
    }

    /// A blank cell written as an mtext (not a none) says its column once: the speech for a blank includes its column,
    /// so reading the current entry must not add the column again.
    #[test]
    fn elem_math_read_mtext_blank_cell() -> Result<()> {
        let mathml_str = "<math id='m'><mstack id='s'><mn id='a'>123</mn>                <msrow id='r'><mo id='op'>+</mo><mn id='b1'>4</mn><mtext id='bl'>&#xA0;</mtext><mn id='b2'>6</mn></msrow>                <msline id='l'/><mn id='c'>523</mn></mstack></math>";
        let speech = elem_math_speech(mathml_str, "Enhanced", "bl", 0, "ReadCellCurrent", "bl")?;
        assert_eq!(1, speech.matches("column").count(), "the column should be said once, got: {speech}");
        return Ok(());
    }

    /// When the columns aren't place values (here, right-aligned numbers whose decimal points don't line up), a column is
    /// spoken by its number, counting from the left like a table, instead of by its place-value name.
    #[test]
    fn elem_math_columns_without_place_values() -> Result<()> {
        let mathml_str = "<math id='m'><mstack id='s' stackalign='right'><mn id='a'>1204.5</mn>\
                <msrow id='r'><mo id='o'>+</mo><mn id='b'>3.125</mn></msrow><msline id='l'/><mn id='c'>1207.625</mn></mstack></math>";
        assert_eq!("move left; 2 in column 7", elem_math_speech(mathml_str, "Enhanced", "c-8", 0, "MoveCellPrevious", "c-7")?);
        assert_eq!("move right; dot in column 5", elem_math_speech(mathml_str, "Enhanced", "b-1", 0, "MoveCellNext", "b-2")?);
        assert_eq!("zoom in; 1 in column 1", elem_math_speech(mathml_str, "Enhanced", "c", 0, "ZoomIn", "c-1")?);
        assert_eq!("read current entry; row 2, column 3, plus", elem_math_speech(mathml_str, "Enhanced", "o", 0, "ReadCellCurrent", "o")?);
        return Ok(());
    }

    /// Navigating in a long division speaks the rows the same way as in an mstack. The steps of the division are only
    /// explained when the whole long division is read.
    #[test]
    fn elem_math_longdiv_rows_spoken_like_mstack() -> Result<()> {
        let mathml_str = "<math id='m'><mlongdiv id='d' longdivstyle='lefttop'><mn id='dv'>12</mn><mn id='q'>23</mn>\
                <mn id='dd'>276</mn><msrow id='r1' position='1'><mo id='o1'>-</mo><mn id='x1'>24</mn><none id='n1'/></msrow><msline id='l1'/>\
                <mn id='x2'>36</mn><msrow id='r3'><mo id='o3'>-</mo><mn id='x3'>36</mn></msrow><msline id='l2'/><mn id='z'>0</mn>\
            </mlongdiv></math>";
        assert_eq!("move down; row 2; minus 24 in the tens column", elem_math_speech(mathml_str, "Enhanced", "dd", 0, "MoveCellDown", "r1")?);
        assert_eq!("move down; row 4; 36", elem_math_speech(mathml_str, "Enhanced", "l1", 0, "MoveCellDown", "x2")?);
        assert_eq!("read current; 36", elem_math_speech(mathml_str, "Enhanced", "x2", 0, "ReadCurrent", "x2")?);
        // like mstack, moving to or from a line says the row
        assert_eq!("move down; row 3; equals", elem_math_speech(mathml_str, "Enhanced", "o1", 0, "MoveCellDown", "l1")?);
        // the divisor is drawn left of the dividend (in this style), so the next column is the dividend's first digit
        assert_eq!("move right; dividend; 2", elem_math_speech(mathml_str, "Enhanced", "d", 0, "MoveCellNext", "dd-1")?);
        let whole = elem_math_speech(mathml_str, "Enhanced", "d", 0, "ReadCurrent", "d")?;
        assert!(whole.contains("here's why; 12 times, 2 in the tens column equals 24 in the tens column"), "the whole long division explains the steps: {whole}");
        return Ok(());
    }

    /// The divisor, result, and dividend of a long division are named instead of numbered: their order in the MathML isn't
    /// the order they are drawn in. The rows under the dividend are numbered from it (the dividend is row 1 of the stack).
    /// Zooming in starts with the first part drawn (in this style, the result on top).
    #[test]
    fn elem_math_longdiv_parts_are_named() -> Result<()> {
        let mathml_str = "<math id='m'><mrow id='mr'><mi id='x'>x</mi><mo id='eq'>=</mo>\
                <mlongdiv id='d' longdivstyle='lefttop'><mn id='dv'>12</mn><mn id='q'>23</mn>\
                <mn id='dd'>276</mn><msrow id='r1' position='1'><mo id='o1'>-</mo><mn id='x1'>24</mn><none id='n1'/></msrow><msline id='l1'/>\
            </mlongdiv></mrow></math>";
        assert_eq!("zoom in; result, 23", elem_math_speech(mathml_str, "Enhanced", "d", 0, "ZoomIn", "q")?);
        assert_eq!("move up; result; 23", elem_math_speech(mathml_str, "Enhanced", "dd", 0, "MoveCellUp", "q")?);
        assert_eq!("read current entry; dividend, tens column, 7", elem_math_speech(mathml_str, "Enhanced", "dd-2", 0, "ReadCellCurrent", "dd-2")?);
        assert_eq!("zoom out; dividend; 276", elem_math_speech(mathml_str, "Enhanced", "dd-2", 0, "ZoomOut", "dd")?);
        assert_eq!("zoom out; row 2; 24 in the tens column", elem_math_speech(mathml_str, "Enhanced", "x1-1", 0, "ZoomOut", "r1")?);
        assert_eq!("move right; in divisor; 12", elem_math_speech(mathml_str, "Character", "eq", 0, "MoveNext", "dv")?);
        // the divisor is drawn left of the dividend (in this style)
        assert_eq!("move right; dividend; 2", elem_math_speech(mathml_str, "Character", "dv", 0, "MoveNext", "dd-1")?);
        return Ok(());
    }

    /// Moving to the start or end of a line in a stack stays in the row: it goes to the row's first or last cell (skipping the
    /// blank that pads the row) and says it as moving along the row does. A whole row goes to its first or last cell, and a
    /// line goes to its first or last column.
    #[test]
    fn elem_math_move_to_line_start_or_end() -> Result<()> {
        assert_eq!("move to start of line; 1 in the hundreds column", elem_math_speech(ELEM_ADD_3_DIGITS, "Enhanced", "a-2", 0, "MoveLineStart", "a-1")?);
        assert_eq!("move to end of line; 3 in the ones column", elem_math_speech(ELEM_ADD_3_DIGITS, "Enhanced", "a-2", 0, "MoveLineEnd", "a-3")?);
        assert_eq!("move to start of line; plus", elem_math_speech(ELEM_ADD_3_DIGITS, "Enhanced", "b-3", 0, "MoveLineStart", "op")?);
        assert_eq!("move to end of line; 6 in the ones column", elem_math_speech(ELEM_ADD_3_DIGITS, "Enhanced", "r", 0, "MoveLineEnd", "b-3")?);
        assert_eq!("move to start of line; 1 in the hundreds column", elem_math_speech(ELEM_ADD_3_DIGITS, "Character", "a-3", 0, "MoveLineStart", "a-1")?);
        assert_eq!("move to start of line; operator column; equals", elem_math_speech(ELEM_ADD_3_DIGITS, "Enhanced", "l", 0, "MoveLineStart", "l")?);
        assert_eq!("move to end of line; ones column; equals", elem_math_speech(ELEM_ADD_3_DIGITS, "Enhanced", "l", 0, "MoveLineEnd", "l")?);
        return Ok(());
    }

    /// In a long division, a line is a line as it is drawn: the divisor or the result can be at the start or end of a row's line, which
    /// depends upon the longdivstyle. Moving to one of them says its name. In a result beside the stack (it isn't split into
    /// cells), the move from one of its characters goes to its first or last character.
    #[test]
    fn elem_math_longdiv_move_to_line_start_or_end() -> Result<()> {
        let mathml_str = longdiv_with_style("mediumstackedrightright");
        assert_eq!("move to end of line; divisor; 3", elem_math_speech(&mathml_str, "Enhanced", "dd-2", 0, "MoveLineEnd", "dv")?);
        assert_eq!("move to start of line; dividend; 1", elem_math_speech(&mathml_str, "Enhanced", "dv", 0, "MoveLineStart", "dd-1")?);
        assert_eq!("move to end of line; result; 435", elem_math_speech(&mathml_str, "Enhanced", "a-2", 0, "MoveLineEnd", "q")?);
        assert_eq!("move to start of line; row 2; 1", elem_math_speech(&mathml_str, "Enhanced", "q", 0, "MoveLineStart", "a-1")?);
        assert_eq!("move to end of line; 5", elem_math_speech(&mathml_str, "Character", "q", 2, "MoveLineEnd", "q")?);
        let mathml_str = longdiv_with_style("lefttop");
        assert_eq!("move to start of line; divisor; 3", elem_math_speech(&mathml_str, "Enhanced", "dd-2", 0, "MoveLineStart", "dv")?);
        assert_eq!("move to end of line; 5 in the ones column", elem_math_speech(&mathml_str, "Enhanced", "dd-2", 0, "MoveLineEnd", "dd-4")?);
        let mathml_str = longdiv_with_style(":right=right");
        assert_eq!("move to start of line; dividend; 1", elem_math_speech(&mathml_str, "Enhanced", "dv", 0, "MoveLineStart", "dd-1")?);
        assert_eq!("move to end of line; result; 435", elem_math_speech(&mathml_str, "Enhanced", "dv", 0, "MoveLineEnd", "q")?);
        return Ok(());
    }

    /// Zooming into a long division starts with the first part as it is drawn (reading order), which depends upon the longdivstyle.
    #[test]
    fn elem_math_longdiv_zoom_in_starts_with_first_part() -> Result<()> {
        assert_eq!("zoom in; result, 435", elem_math_speech(&longdiv_with_style("lefttop"), "Enhanced", "d", 0, "ZoomIn", "q")?);
        assert_eq!("zoom in; dividend, 1305", elem_math_speech(&longdiv_with_style("stackedrightright"), "Enhanced", "d", 0, "ZoomIn", "dd")?);
        assert_eq!("zoom in; divisor, 3", elem_math_speech(&longdiv_with_style("stackedleftleft"), "Enhanced", "d", 0, "ZoomIn", "dv")?);
        return Ok(());
    }

    /// A result drawn on top of the stack is a row of the grid, so a comma in it is a cell in the same column as the
    /// dividend's comma, and its digits are in the same columns as the dividend's digits.
    #[test]
    fn elem_math_longdiv_result_with_commas() -> Result<()> {
        let mathml_str = "<math id='m'><mlongdiv id='d' longdivstyle='lefttop'><mn id='dv'>2</mn><mn id='q'>1,305</mn><mn id='dd'>2,610</mn></mlongdiv></math>";
        assert_eq!("move up; result; 1", elem_math_speech(mathml_str, "Enhanced", "dd-1", 0, "MoveCellUp", "q-1")?);
        assert_eq!("move up; result; 0", elem_math_speech(mathml_str, "Enhanced", "dd-3", 0, "MoveCellUp", "q-3")?);
        assert_eq!("move down; dividend; comma", elem_math_speech(mathml_str, "Enhanced", "q-sep1", 0, "MoveCellDown", "dd-sep1")?);
        return Ok(());
    }

    /// The long division used by the tests of moving left and right, with `longdivstyle` set to `style`.
    fn longdiv_with_style(style: &str) -> String {
        return format!("<math id='m'><mlongdiv id='d' longdivstyle='{style}'><mn id='dv'>3</mn><mn id='q'>435</mn><mn id='dd'>1305</mn>
              <msgroup position='2' shift='-1'><msgroup><mn id='a'>12</mn><msline length='2'/></msgroup>
              <msgroup><mn>10</mn><mn>9</mn><msline length='2'/></msgroup><msgroup><mn>15</mn><mn>15</mn><msline length='2'/><mn>0</mn></msgroup>
              </msgroup></mlongdiv></math>");
    }

    /// Moving left and right in a long division follows how it is drawn. In "mediumstackedrightright", the divisor is right of
    /// the dividend and the result is right of the first row under the dividend. With a whole part selected, the moves are in
    /// reading order (left to right, then the next line); from a digit, they go to what is beside the row. The blanks that pad a
    /// row aren't between it and what is beside it.
    #[test]
    fn elem_math_longdiv_moves_follow_layout_stacked_right() -> Result<()> {
        let mathml_str = longdiv_with_style("mediumstackedrightright");
        assert_eq!("move right; divisor; 3", elem_math_speech(&mathml_str, "Enhanced", "dd", 0, "MoveNext", "dv")?);
        assert_eq!("move right; row 2; 12 in the hundreds column", elem_math_speech(&mathml_str, "Enhanced", "dv", 0, "MoveNext", "a")?);
        assert_eq!("move right; result; 435", elem_math_speech(&mathml_str, "Enhanced", "a", 0, "MoveNext", "q")?);
        assert_eq!("move left; row 2; 12 in the hundreds column", elem_math_speech(&mathml_str, "Enhanced", "q", 0, "MovePrevious", "a")?);
        assert_eq!("move right; divisor; 3", elem_math_speech(&mathml_str, "Character", "dd-4", 0, "MoveNext", "dv")?);
        assert_eq!("move left; dividend; 5", elem_math_speech(&mathml_str, "Character", "dv", 0, "MovePrevious", "dd-4")?);
        assert_eq!("cannot move right; no next column", elem_math_speech(&mathml_str, "Character", "dv", 0, "MoveNext", "dv")?);
        assert_eq!("move right; result; 435", elem_math_speech(&mathml_str, "Character", "a-2", 0, "MoveNext", "q")?);
        assert_eq!("move left; row 2; 2", elem_math_speech(&mathml_str, "Character", "q", 0, "MovePrevious", "a-2")?);
        return Ok(());
    }

    /// In the US style ("lefttop"), the result is above the dividend and the divisor is left of it.
    /// In "stackedleftleft", the divisor is left of the dividend and the result is left of the first row under it.
    #[test]
    fn elem_math_longdiv_moves_follow_layout_left() -> Result<()> {
        let mathml_str = longdiv_with_style("lefttop");
        assert_eq!("move right; divisor; 3", elem_math_speech(&mathml_str, "Enhanced", "q", 0, "MoveNext", "dv")?);
        assert_eq!("move right; dividend; 1305", elem_math_speech(&mathml_str, "Enhanced", "dv", 0, "MoveNext", "dd")?);
        assert_eq!("move left; divisor; 3", elem_math_speech(&mathml_str, "Character", "dd-1", 0, "MovePrevious", "dv")?);
        assert_eq!("cannot move right; no next column", elem_math_speech(&mathml_str, "Character", "dd-4", 0, "MoveNext", "dd-4")?);
        let mathml_str = longdiv_with_style("stackedleftleft");
        assert_eq!("move left; result; 435", elem_math_speech(&mathml_str, "Character", "a-1", 0, "MovePrevious", "q")?);
        assert_eq!("move right; row 2; 1", elem_math_speech(&mathml_str, "Character", "q", 0, "MoveNext", "a-1")?);
        assert_eq!("move left; dividend; 1305", elem_math_speech(&mathml_str, "Enhanced", "q", 0, "MovePrevious", "dd")?);
        return Ok(());
    }

    /// When the divisor and result are on the same line as the dividend (":right=right" and "left/\right"), moving right
    /// goes through them in the order they are drawn. The ":" and "=" that ":right=right" draws between them are said
    /// ("divided by" and "equals"); the delimiters of "left/\right" are only notation, so they aren't.
    #[test]
    fn elem_math_longdiv_moves_follow_layout_one_line() -> Result<()> {
        let mathml_str = longdiv_with_style(":right=right");
        assert_eq!("move right; divided by; divisor; 3", elem_math_speech(&mathml_str, "Character", "dd-4", 0, "MoveNext", "dv")?);
        assert_eq!("move right; equals; result; 435", elem_math_speech(&mathml_str, "Character", "dv", 0, "MoveNext", "q")?);
        assert_eq!("move left; equals; divisor; 3", elem_math_speech(&mathml_str, "Enhanced", "q", 0, "MovePrevious", "dv")?);
        let mathml_str = longdiv_with_style("left/\\right");
        assert_eq!("move left; divisor; 3", elem_math_speech(&mathml_str, "Character", "dd-1", 0, "MovePrevious", "dv")?);
        assert_eq!("move right; result; 435", elem_math_speech(&mathml_str, "Character", "dd-4", 0, "MoveNext", "q")?);
        return Ok(());
    }

    /// Moving up and down in a long division follows how it is drawn.
    /// - In the US style ("lefttop"), the result is above the dividend and its digits line up with the dividend's columns
    ///   (including the decimal point). Nothing is above or below the divisor, which is beside the dividend.
    /// - In the "stacked" styles, the result is below the divisor. Their digits line up on the left
    ///   ("stackedleftleft": on the right). Nothing is above the dividend.
    /// - In ":right=right", the divisor and result are on the dividend's line, so nothing is above or below them.
    #[test]
    fn elem_math_longdiv_vertical_moves_follow_layout() -> Result<()> {
        let mathml_str = longdiv_with_style("lefttop");
        assert_eq!("move up; result; 4", elem_math_speech(&mathml_str, "Enhanced", "dd-2", 0, "MoveCellUp", "q-1")?);
        assert_eq!("move down; dividend; 0", elem_math_speech(&mathml_str, "Character", "q-2", 0, "MoveCellDown", "dd-3")?);
        assert_eq!("cannot move down; no next row", elem_math_speech(&mathml_str, "Enhanced", "dv", 0, "MoveCellDown", "dv")?);
        assert_eq!("cannot move up; no previous row", elem_math_speech(&mathml_str, "Enhanced", "q", 0, "MoveCellUp", "q")?);
        let mathml_str = longdiv_with_style("mediumstackedrightright");
        assert_eq!("move down; result; 435", elem_math_speech(&mathml_str, "Enhanced", "dv", 0, "MoveCellDown", "q")?);
        assert_eq!("move up; divisor; 3", elem_math_speech(&mathml_str, "Enhanced", "q", 0, "MoveCellUp", "dv")?);
        assert_eq!("cannot move up; no previous row", elem_math_speech(&mathml_str, "Enhanced", "dd", 0, "MoveCellUp", "dd")?);
        assert_eq!("move down; result; 4", elem_math_speech(&mathml_str, "Character", "dv", 1, "MoveCellDown", "q")?);
        let mathml_str = longdiv_with_style("stackedleftleft");
        assert_eq!("move down; result; 5", elem_math_speech(&mathml_str, "Character", "dv", 1, "MoveCellDown", "q")?);
        let mathml_str = longdiv_with_style(":right=right");
        assert_eq!("cannot move down; no next row", elem_math_speech(&mathml_str, "Enhanced", "q", 0, "MoveCellDown", "q")?);
        let mathml_str = "<math id='m'><mlongdiv id='d'><mn id='dv'>2</mn><mn id='q'>2.5</mn><mn id='dd'>5.0</mn>
            <mn>4</mn><msline/><mn>10</mn></mlongdiv></math>";
        assert_eq!("move up; result; 5", elem_math_speech(mathml_str, "Enhanced", "dd-3", 0, "MoveCellUp", "q-3")?);
        return Ok(());
    }

    /// Reading what is to the right says the same thing as moving there: at the end of a row, there is no next column.
    #[test]
    fn elem_math_read_next_at_end_of_row() -> Result<()> {
        assert_eq!("cannot move right; no next column", elem_math_speech(ELEM_ADD_3_DIGITS, "Enhanced", "a-3", 0, "MoveNext", "a-3")?);
        assert_eq!("cannot read right; no next column", elem_math_speech(ELEM_ADD_3_DIGITS, "Enhanced", "a-3", 0, "ReadNext", "a-3")?);
        assert_eq!("cannot read right; no next column", elem_math_speech(ELEM_ADD_3_DIGITS, "Simple", "a-3", 0, "ReadNext", "a-3")?);
        assert_eq!("read left; 2 in the tens column", elem_math_speech(ELEM_ADD_3_DIGITS, "Enhanced", "a-3", 0, "ReadPrevious", "a-3")?);
        return Ok(());
    }

    /// The divisor, the dividend, and the result of a long division are named when moving to them, even with Terse verbosity.
    #[test]
    fn elem_math_longdiv_parts_named_when_terse() -> Result<()> {
        let mathml_str = longdiv_with_style("lefttop");
        assert_eq!("result; 4", elem_math_speech_terse(&mathml_str, "Enhanced", "dd-2", 0, "MoveCellUp", "q-1")?);
        assert_eq!("dividend; 0", elem_math_speech_terse(&mathml_str, "Enhanced", "q-2", 0, "MoveCellDown", "dd-3")?);
        assert_eq!("dividend; 1305", elem_math_speech_terse(&mathml_str, "Enhanced", "a", 0, "MoveCellUp", "dd")?);
        assert_eq!("dividend; 1305", elem_math_speech_terse(&mathml_str, "Enhanced", "a", 0, "MovePrevious", "dd")?);
        assert_eq!("divisor; 3", elem_math_speech_terse(&mathml_str, "Enhanced", "dd", 0, "MovePrevious", "dv")?);
        let mathml_str = longdiv_with_style("mediumstackedrightright");
        assert_eq!("result; 435", elem_math_speech_terse(&mathml_str, "Enhanced", "dv", 0, "MoveCellDown", "q")?);
        return Ok(());
    }

    /// Moving to the previous or next cell from a whole part of a long division goes to what is drawn beside it, as moving left
    /// or right does: in the US style ("lefttop"), the divisor is left of the dividend.
    #[test]
    fn elem_math_longdiv_move_cell_from_whole_part() -> Result<()> {
        let mathml_str = longdiv_with_style("lefttop");
        assert_eq!("move left; divisor; 3", elem_math_speech(&mathml_str, "Enhanced", "dd", 0, "MoveCellPrevious", "dv")?);
        assert_eq!("cannot move right; no next column", elem_math_speech(&mathml_str, "Enhanced", "dd", 0, "MoveCellNext", "dd")?);
        let mathml_str = longdiv_with_style("mediumstackedrightright");
        assert_eq!("move right; divisor; 3", elem_math_speech(&mathml_str, "Enhanced", "dd", 0, "MoveCellNext", "dv")?);
        return Ok(());
    }

    /// [`elem_math_speech`] with NavVerbosity set to Terse.
    fn elem_math_speech_terse(mathml_str: &str, mode: &str, start_id: &str, start_offset: usize, command: &'static str, expected_id: &str) -> Result<String> {
        init_default_prefs(mathml_str, mode)?;
        set_preference("NavVerbosity", "Terse")?;
        set_navigation_node(start_id, start_offset)?;
        return MATHML_INSTANCE.with(|package_instance| {
            return test_command(command, get_element(&package_instance.borrow()), expected_id);
        });
    }

    /// Zooming out all of the way from a cell doesn't say the row it leaves (as for a row of a table): the stack is said next.
    #[test]
    fn elem_math_zoom_out_all_doesnt_say_row() -> Result<()> {
        let speech = elem_math_speech(ELEM_ADD_3_DIGITS, "Enhanced", "b-2", 0, "ZoomOutAll", "s")?;
        assert!(speech.starts_with("zoomed out all of the way; addition problem"), "got: {speech}");
        return Ok(());
    }

    /// Reading the current entry puts the same punctuation after the row for a line as for a row (a line's own pause isn't added).
    #[test]
    fn elem_math_read_cell_line_punctuation() -> Result<()> {
        assert_eq!("read current entry; row 3, equals", elem_math_speech(ELEM_ADD_3_DIGITS, "Enhanced", "l", 0, "ReadCellCurrent", "l")?);
        assert_eq!("read current entry; row 1, 123", elem_math_speech(ELEM_ADD_3_DIGITS, "Enhanced", "a", 0, "ReadCellCurrent", "a")?);
        return Ok(());
    }

    /// An operator column is one with an operator but no digits. An operator next to a shorter number is in a digit column,
    /// so its column is named like the others.
    #[test]
    fn elem_math_operator_in_digit_column() -> Result<()> {
        assert_eq!("read current entry; row 2, operator column, plus", elem_math_speech(ELEM_ADD_3_DIGITS, "Enhanced", "op", 0, "ReadCellCurrent", "op")?);
        assert_eq!("read current entry; row 2, tens column, plus", elem_math_speech(ELEM_ADD_SHORT_OPERAND, "Enhanced", "op", 0, "ReadCellCurrent", "op")?);
        return Ok(());
    }

    /// Moving left or right into another cell of a table says the column unless Terse, as moving by cells does.
    #[test]
    fn table_move_next_says_column() -> Result<()> {
        let mathml_str = "<math id='m'><mtable id='t'><mtr id='r1'><mtd id='d1'><mi id='e1'>a</mi></mtd><mtd id='d2'><mi id='e2'>b</mi></mtd></mtr></mtable></math>";
        for (verbosity, next, previous) in [("Medium", "column 2; b", "column 1; eigh"), ("Terse", "b", "eigh")] {
            init_default_prefs(mathml_str, "Enhanced")?;
            set_preference("NavVerbosity", verbosity)?;
            set_navigation_node("e1", 0)?;
            MATHML_INSTANCE.with(|package_instance| {
                let package_instance = package_instance.borrow();
                let mathml = get_element(&package_instance);
                assert_eq!(next, test_command("MoveNext", mathml, "e2")?, "{verbosity}");
                assert_eq!(previous, test_command("MovePrevious", mathml, "e1")?, "{verbosity}");
                assert_eq!(next, test_command("MoveCellNext", mathml, "e2")?, "{verbosity}");
                return Ok::<(), Error>( () );
            })?;
        }
        return Ok(());
    }

    /// The numbers of a row that don't have ids get cell ids from the row's id, numbered across the row, so the cells have
    /// different ids (they used to all be "r-1").
    #[test]
    fn elem_math_cell_ids_from_row_id() -> Result<()> {
        let mathml_str = "<math id='m'><mstack id='s'><msrow id='r'><mn>1</mn><mn>2</mn><mn>3</mn></msrow></mstack></math>";
        assert_eq!("move right; 2 in the tens column", elem_math_speech(mathml_str, "Enhanced", "r-1", 0, "MoveNext", "r-2")?);
        assert_eq!("move right; 3 in the ones column", elem_math_speech(mathml_str, "Enhanced", "r-2", 0, "MoveNext", "r-3")?);
        return Ok(());
    }

    /// A digit that is crossed out by the carry above it is said to be crossed out, as it is drawn. A carry crosses out the
    /// digit below it if it has a crossout (its own, or its mscarries'), even if it is a bare <none/>.
    #[test]
    fn elem_math_crossed_out_digits() -> Result<()> {
        let mathml_str = "<math id='m'><mstack id='s'><mscarries id='cs' crossout='updiagonalstrike'><mn>2</mn><mn>12</mn>\
                <mscarry crossout='none'><none/></mscarry></mscarries>\
                <mn id='a'>2,327</mn><msrow id='r'><mo>-</mo><mn id='b'>1,156</mn></msrow><msline/><mn id='c'>1,171</mn></mstack></math>";
        assert_eq!("move right; crossed out 3 in the hundreds column", elem_math_speech(mathml_str, "Enhanced", "a-sep1", 0, "MoveNext", "a-2")?);
        assert_eq!("move right; 7 in the ones column", elem_math_speech(mathml_str, "Enhanced", "a-3", 0, "MoveNext", "a-4")?);
        let mathml_str = "<math id='m'><mstack id='s'><mscarries id='cs' crossout='updiagonalstrike'><mn>4</mn><none id='n'/></mscarries>\
                <mn id='a'>52</mn><msrow><mo>-</mo><mn>17</mn></msrow><msline/><mn>35</mn></mstack></math>";
        assert_eq!("move right; crossed out 2 in the ones column", elem_math_speech(mathml_str, "Enhanced", "a-1", 0, "MoveNext", "a-2")?);
        assert_eq!("move up; row 1; crossout in the ones column", elem_math_speech(mathml_str, "Enhanced", "a-2", 0, "MoveCellUp", "n")?);
        assert_eq!("read current entry; row 2, ones column, crossed out 2", elem_math_speech(mathml_str, "Character", "a-2", 0, "ReadCellCurrent", "a-2")?);
        return Ok(());
    }

    /// When a multiplication is read, "next row" separates two rows of carries. It isn't said when navigation speaks just
    /// the first of those rows.
    #[test]
    fn elem_math_carries_row_without_next_row() -> Result<()> {
        let mathml_str = "<math id='m'><mstack id='s'><mscarries id='c1'><mn>1</mn><mn>1</mn><none/></mscarries>                <mscarries id='c2'><mn>1</mn><none/></mscarries><mn>1,234</mn><msrow><mo>×</mo><mn>21</mn></msrow><msline/></mstack></math>";
        assert_eq!("zoom in; row 1, carry 1 in the hundreds column, carry 1 in the tens column",
                   elem_math_speech(mathml_str, "Enhanced", "s", 0, "ZoomIn", "c1")?);
        assert_eq!("move up; row 1; carry 1 in the hundreds column, carry 1 in the tens column",
                   elem_math_speech(mathml_str, "Enhanced", "c2", 0, "MoveCellUp", "c1")?);
        return Ok(());
    }

    /// With the whole stack selected, the current entry is its first row (as for the other cell commands), not "not in table".
    #[test]
    fn elem_math_read_cell_on_whole_stack() -> Result<()> {
        assert_eq!("read current entry; row 1, 123", elem_math_speech(ELEM_ADD_3_DIGITS, "Enhanced", "s", 0, "ReadCellCurrent", "s")?);
        return Ok(());
    }

    /// When a command can't be done because of an edge, Verbose says "cannot ..." and then the edge. This is the same on both
    /// sides of the math, for the cell moves, and at the edge of a part of a 2D notation such as a fraction. At the start of
    /// the numerator (when not zooming out automatically), the edge is "start of numerator" and the numerator isn't read again.
    #[test]
    fn edges_say_cannot_then_edge() -> Result<()> {
        let mathml_str = "<math id='m'><mrow id='r'><mi id='x'>x</mi><mo id='plus'>+</mo>
                <mfrac id='f'><mrow id='n'><mi id='a'>a</mi><mo id='p'>+</mo><mi id='b'>b</mi></mrow><mi id='c'>c</mi></mfrac></mrow></math>";
        assert_eq!("cannot move left; start of math", elem_math_speech(mathml_str, "Enhanced", "x", 0, "MovePrevious", "x")?);
        assert_eq!("cannot read left; start of math", elem_math_speech(mathml_str, "Enhanced", "x", 0, "ReadPrevious", "x")?);
        assert_eq!("cannot move right; end of math", elem_math_speech(mathml_str, "Enhanced", "c", 0, "MoveNext", "c")?);
        assert_eq!("cannot move up; no previous row", elem_math_speech(ELEM_ADD_3_DIGITS, "Enhanced", "a-2", 0, "MoveCellUp", "a-2")?);
        init_default_prefs(mathml_str, "Enhanced")?;
        set_preference("AutoZoomOut", "False")?;
        set_navigation_node("a", 0)?;
        return MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            assert_eq!("cannot move left; start of numerator", test_command("MovePrevious", mathml, "a")?);
            return Ok( () );
        });
    }

    /// A comma in a number is its own cell, so moving left or right stops on it and says "comma". Reading the current entry
    /// doesn't name its column (as for the decimal point), and a blank cell or a line in the comma's column is in the
    /// "separator column". The digits keep their place values.
    #[test]
    fn elem_math_comma_cells() -> Result<()> {
        let mathml_str = "<math id='m'><mstack id='s'><mn id='a'>2,327</mn><msrow id='r'><mn id='b'>99</mn></msrow>
                <msline id='l'/><mn id='c'>2,426</mn></mstack></math>";
        assert_eq!("move right; comma", elem_math_speech(mathml_str, "Enhanced", "a-1", 0, "MoveNext", "a-sep1")?);
        assert_eq!("move right; 3 in the hundreds column", elem_math_speech(mathml_str, "Enhanced", "a-sep1", 0, "MoveNext", "a-2")?);
        assert_eq!("read current entry; row 1, comma", elem_math_speech(mathml_str, "Enhanced", "a-sep1", 0, "ReadCellCurrent", "a-sep1")?);
        assert_eq!("move down; row 2; nothing in the separator column", elem_math_speech(mathml_str, "Enhanced", "a-sep1", 0, "MoveCellDown", "r-none-3")?);
        assert_eq!("move down; row 2; nothing in the thousands column", elem_math_speech(mathml_str, "Enhanced", "a-1", 0, "MoveCellDown", "r-none-4")?);
        return Ok(());
    }

    /// A space between blocks of digits is a cell (a `none` with data-separator) that is navigated like a comma: moving left
    /// or right stops on it and says "space", and reading the current entry doesn't name its column.
    #[test]
    fn elem_math_space_cells() -> Result<()> {
        let mathml_str = "<math id='m'><mstack id='s'><mn id='a'>2\u{A0}327</mn><msrow id='r'><mn id='b'>99</mn></msrow>
                <msline id='l'/><mn id='c'>2\u{A0}426</mn></mstack></math>";
        assert_eq!("move right; space", elem_math_speech(mathml_str, "Enhanced", "a-1", 0, "MoveNext", "a-sep1")?);
        assert_eq!("move right; 3 in the hundreds column", elem_math_speech(mathml_str, "Enhanced", "a-sep1", 0, "MoveNext", "a-2")?);
        assert_eq!("move left; space", elem_math_speech(mathml_str, "Enhanced", "a-2", 0, "MovePrevious", "a-sep1")?);
        assert_eq!("read current entry; row 1, space", elem_math_speech(mathml_str, "Enhanced", "a-sep1", 0, "ReadCellCurrent", "a-sep1")?);
        assert_eq!("move down; row 2; nothing in the separator column", elem_math_speech(mathml_str, "Enhanced", "a-sep1", 0, "MoveCellDown", "r-none-3")?);
        return Ok(());
    }

    /// A blank cell is the same however it is written: `<none/>`, an `mtext` with a no-break space, or an `mspace`
    /// (canonicalization marks each one with data-blank). Reading the current entry says the column once.
    #[test]
    fn elem_math_blank_cells_are_the_same() -> Result<()> {
        for cell in ["<none id='x'/>", "<mtext id='x'>\u{A0}</mtext>", "<mspace id='x' width='1em'/>"] {
            let mathml_str = format!("<math id='m'><mstack id='s'><mn id='a'>123</mn>\
                    <msrow id='r'><mo id='o'>+</mo><mn id='b'>4</mn>{cell}<mn id='c'>6</mn></msrow><msline id='l'/><mn id='d'>169</mn></mstack></math>");
            assert_eq!("move right; nothing in the decimal point column", elem_math_speech(&mathml_str, "Enhanced", "b", 0, "MoveNext", "x")?, "{cell}");
            assert_eq!("read current entry; row 2, nothing in the decimal point column",
                       elem_math_speech(&mathml_str, "Enhanced", "x", 0, "ReadCellCurrent", "x")?, "{cell}");
            assert_eq!("zoomed in all of the way; nothing in the decimal point column",
                       elem_math_speech(&mathml_str, "Enhanced", "x", 0, "ZoomIn", "x")?, "{cell}");
        }
        return Ok(());
    }

    /// The fractions of mixed numbers (Nemeth Code Example 25-6) are in a column of their own, the "fraction" column.
    /// A fraction is said as it is when it is read (e.g., "7 eighths"), and a row says its mixed numbers.
    #[test]
    fn elem_math_fractions() -> Result<()> {
        let mathml_str = "<math id='m'><mstack id='s'>\
                <msrow id='r1'><mn id='w1'>1</mn><mfrac id='f1'><mn id='n1'>7</mn><mn id='d1'>8</mn></mfrac></msrow>\
                <msrow id='r2'><mo id='op'>+</mo><mn id='w2'>6</mn><mfrac id='f2'><mn id='n2'>4</mn><mn id='d2'>7</mn></mfrac></msrow>\
                <msline id='l'/></mstack></math>";
        assert_eq!("move right; 7 eighths", elem_math_speech(mathml_str, "Enhanced", "w1", 0, "MoveNext", "f1")?);
        assert_eq!("move down; row 2; 4 sevenths", elem_math_speech(mathml_str, "Enhanced", "f1", 0, "MoveCellDown", "f2")?);
        assert_eq!("read current entry; row 2, fraction column, 4 sevenths",
                   elem_math_speech(mathml_str, "Enhanced", "f2", 0, "ReadCellCurrent", "f2")?);
        assert_eq!("zoom in; row 1, 1 and 7 eighths", elem_math_speech(mathml_str, "Enhanced", "s", 0, "ZoomIn", "r1")?);
        assert_eq!("zoom in; in numerator; 7", elem_math_speech(mathml_str, "Enhanced", "f1", 0, "ZoomIn", "n1")?);
        assert_eq!("zoom out; out of denominator; 7 eighths", elem_math_speech(mathml_str, "Enhanced", "d1", 0, "ZoomOut", "f1")?);
        // the blank above the fraction of row 2 is in the fraction column
        let mathml_str = "<math id='m'><mstack id='s'><mn id='a'>12</mn>\
                <msrow id='r'><mo id='op'>+</mo><mn id='w'>6</mn><mfrac id='f'><mn>4</mn><mn>7</mn></mfrac></msrow></mstack></math>";
        assert_eq!("move up; row 1; nothing in the fraction column", elem_math_speech(mathml_str, "Enhanced", "f", 0, "MoveCellUp", "a-none-_1")?);
        return Ok(());
    }

    /// A word such as a unit (Nemeth Code Example 25-7) is said as it is. With words, the columns aren't place values,
    /// so they are called by their numbers.
    #[test]
    fn elem_math_words() -> Result<()> {
        let mathml_str = "<math id='m'><mstack id='s' stackalign='left'>\
                <msrow id='r1'><none/><mn id='a'>3</mn><mtext id='lb'>lb.</mtext><mn id='b'>12</mn><mtext id='oz'>oz.</mtext></msrow>\
                <msrow id='r2'><mo>+</mo><mn id='c'>1</mn><mtext>lb.</mtext><none/><mn>8</mn><mtext>oz.</mtext></msrow>\
                <msline length='6'/></mstack></math>";
        assert_eq!("move right; lb.", elem_math_speech(mathml_str, "Enhanced", "a", 0, "MoveNext", "lb")?);
        assert_eq!("read current entry; row 1, column 3, lb.", elem_math_speech(mathml_str, "Enhanced", "lb", 0, "ReadCellCurrent", "lb")?);
        assert_eq!("move right; 1 in column 4", elem_math_speech(mathml_str, "Enhanced", "lb", 0, "MoveNext", "b-1")?);
        return Ok(());
    }

    /// Moving to the start of a line that starts with a leaf doesn't say "in part 1" (there is nothing to be in).
    #[test]
    fn move_line_start_to_leaf() -> Result<()> {
        let mathml_str = "<math id='m'><mrow id='r'><mi id='x'>x</mi><mo id='p'>+</mo><mn id='o'>1</mn></mrow></math>";
        init_default_prefs(mathml_str, "Enhanced")?;
        set_navigation_node("p", 0)?;
        let speech = MATHML_INSTANCE.with(|package_instance| {
            return test_command("MoveLineStart", get_element(&package_instance.borrow()), "x");
        })?;
        assert_eq!("move to start of line; x", speech);
        return Ok(());
    }

    /// A digit in the mlongdiv result moves down to the dividend's digit in the same column. In this style, nothing is above the result.
    /// (The result is drawn on top of the stack, so it is a row of the grid and its digits are cells.)
    #[test]
    fn elem_math_move_from_longdiv_result_digit() -> Result<()> {
        let mathml_str = r#"<math id='m'><mlongdiv id='d' longdivstyle='lefttop'>
            <mn id='dv'>12</mn>
            <mn id='q'>23</mn>
            <mn id='dd'>276</mn>
            </mlongdiv></math>"#;
        assert_eq!("move down; dividend; 7", elem_math_speech(mathml_str, "Enhanced", "q-1", 0, "MoveCellDown", "dd-2")?);
        assert_eq!("move down; dividend; 6", elem_math_speech(mathml_str, "Enhanced", "q-2", 0, "MoveCellDown", "dd-3")?);
        assert_eq!("cannot move up; no previous row", elem_math_speech(mathml_str, "Enhanced", "q-1", 0, "MoveCellUp", "q-1")?);
        return Ok(());
    }

    /// The column is remembered when moving across a line, but it isn't part of the position that callers see.
    #[test]
    fn elem_math_line_position_has_no_offset() -> Result<()> {
        assert_eq!("move down; row 3; equals", elem_math_speech(ELEM_ADD_3_DIGITS, "Enhanced", "b-2", 0, "MoveCellDown", "l")?);
        return MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            NAVIGATION_STATE.with(|nav_stack| {
                assert_eq!(("l".to_string(), 0), nav_stack.borrow().get_navigation_mathml_id(mathml));
            });
            assert_eq!("move down; row 4; 7 in the tens column", test_command("MoveCellDown", mathml, "c-2")?);
            return Ok(());
        });
    }

    /// Going back to a line also goes back to the column.
    #[test]
    fn elem_math_move_last_location_remembers_column() -> Result<()> {
        elem_math_speech(ELEM_ADD_3_DIGITS, "Enhanced", "b-2", 0, "MoveCellDown", "l")?;
        return MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            test_command("MoveCellDown", mathml, "c-2")?;
            test_command("MoveLastLocation", mathml, "l")?;
            test_command("MoveCellDown", mathml, "c-2")?;
            return Ok(());
        });
    }

    /// Moving from a line to a blank cell says that there is nothing there.
    #[test]
    fn elem_math_line_to_blank_cell() -> Result<()> {
        elem_math_speech(ELEM_ADD_3_DIGITS, "Enhanced", "op", 0, "MoveCellDown", "l")?;
        return MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            assert_eq!("move down; row 4; nothing in the operator column",
                       test_command("MoveCellDown", get_element(&package_instance), "c-none-3")?);
            return Ok(());
        });
    }

    /// Moving to an operator that is after the digits isn't in a digit column (this used to overflow the stack).
    #[test]
    fn elem_math_move_to_trailing_operator() -> Result<()> {
        let mathml_str = r#"<math id='m'><mstack id='s'>
            <mn id='a'>12</mn>
            <msrow id='r'><mn id='b'>34</mn><mo id='op'>+</mo></msrow>
            </mstack></math>"#;
        assert_eq!("move right; plus", elem_math_speech(mathml_str, "Enhanced", "b-2", 0, "MoveNext", "op")?);
        return Ok(());
    }

    /// An operator after the number is in an operator column on the right (rows without one have a blank there).
    #[test]
    fn elem_math_trailing_operator_column() -> Result<()> {
        let mathml_str = r#"<math id='m'><mstack id='s'>
            <mn id='a'>12</mn>
            <msrow id='r'><mn id='b'>34</mn><mo id='op'>+</mo></msrow>
            </mstack></math>"#;
        assert_eq!("read current entry; row 2, operator column, plus", elem_math_speech(mathml_str, "Enhanced", "op", 0, "ReadCellCurrent", "op")?);
        assert_eq!("move right; nothing in the operator column", elem_math_speech(mathml_str, "Enhanced", "a-2", 0, "MoveNext", "a-none-_1")?);
        assert_eq!("move up; row 1; nothing in the operator column", elem_math_speech(mathml_str, "Enhanced", "op", 0, "MoveCellUp", "a-none-_1")?);
        return Ok(());
    }

    /// A row with only an operator and blanks isn't part of the columns, so a blank in it is just "nothing".
    #[test]
    fn elem_math_blank_in_row_without_digits() -> Result<()> {
        let mathml_str = r#"<math id='m'><mstack id='s'>
            <mn id='a'>424</mn>
            <msrow id='r'><mo id='op'>+</mo><none id='no'/></msrow>
            <msline id='l'/>
            </mstack></math>"#;
        assert_eq!("move right; nothing", elem_math_speech(mathml_str, "Enhanced", "op", 0, "MoveNext", "no")?);
        assert_eq!("read current entry; row 2, plus", elem_math_speech(mathml_str, "Enhanced", "op", 0, "ReadCellCurrent", "op")?);
        return Ok(());
    }

    /// In Simple and Character mode, moving to the start skips the blank cells (this used to be an error).
    #[test]
    fn elem_math_move_start_skips_blank_cells() -> Result<()> {
        assert_eq!("move to start of math; 1 in the hundreds column", elem_math_speech(ELEM_ADD_3_DIGITS, "Simple", "b-2", 0, "MoveStart", "a-1")?);
        assert_eq!("move to start of math; 1 in the hundreds column", elem_math_speech(ELEM_ADD_3_DIGITS, "Character", "b-2", 0, "MoveStart", "a-1")?);
        return Ok(());
    }

    /// A blank cell can be read and the navigation mode can be changed while on one (these used to be errors).
    #[test]
    fn elem_math_commands_on_blank_cell() -> Result<()> {
        assert_eq!("read current; no carry in the ones column", elem_math_speech(ELEM_ADD_CARRIES, "Enhanced", "c2", 0, "ReadCurrent", "c2")?);
        assert_eq!("character mode", elem_math_speech(ELEM_ADD_CARRIES, "Enhanced", "c2", 0, "ToggleZoomLockUp", "c2")?);
        return Ok(());
    }

    /// There is nothing to go back to if there haven't been any moves (this used to panic).
    #[test]
    fn move_last_location_with_no_history() -> Result<()> {
        let speech = elem_math_speech("<math id='m'><mrow id='r'><mi id='x'>x</mi><mo id='o'>+</mo><mi id='y'>y</mi></mrow></math>",
                                              "Enhanced", "x", 0, "MoveLastLocation", "x")?;
        assert_eq!("no previous command; x", speech);
        return Ok(());
    }

    /// Run `command` from `start_id` in Enhanced mode and check the speech. The position should not change.
    fn check_where_am_i(mathml_str: &str, start_id: &str, command: &'static str, expected: &str) -> Result<()> {
        assert_eq!(expected, elem_math_speech(mathml_str, "Enhanced", start_id, 0, command, start_id)?);
        return Ok(());
    }

    /// The rows and entries of a matrix are said in order (the order used to be random, so try it several times).
    #[test]
    fn where_am_i_matrix_order() -> Result<()> {
        let mathml_str = "<math id='m'><mrow id='r'><mo id='o'>[</mo><mtable id='t'>
                <mtr id='r1'><mtd id='c1'><mn id='n1'>1</mn></mtd><mtd id='c2'><mn id='n2'>2</mn></mtd><mtd id='c3'><mn id='n3'>3</mn></mtd></mtr>
                <mtr id='r2'><mtd id='c4'><mn id='n4'>4</mn></mtd><mtd id='c5'><mn id='n5'>5</mn></mtd><mtd id='c6'><mn id='n6'>6</mn></mtd></mtr>
            </mtable><mo id='c'>]</mo></mrow></math>";
        for _ in 0..10 {
            check_where_am_i(mathml_str, "n5", "WhereAmI", "5; inside; row 2; 4, 5, 6")?;
            check_where_am_i(mathml_str, "n5", "WhereAmIAll", "5; inside; row 2; 4, 5, 6; inside; the 2 by 3 matrix; row 1; 1, 2, 3; row 2; 4, 5, 6")?;
        }
        return Ok(());
    }

    /// Something directly inside of the entire expression is inside of something.
    /// The entire expression isn't inside of anything, and starting there isn't an error.
    #[test]
    fn where_am_i_top() -> Result<()> {
        let mathml_str = "<math id='m'><mfrac id='f'><mi id='n'>n</mi><mi id='d'>d</mi></mfrac></math>";
        for command in ["WhereAmI", "WhereAmIAll"] {
            check_where_am_i(mathml_str, "n", command, "n; inside; n over d")?;
            check_where_am_i(mathml_str, "f", command, "n over d; inside of nothing more")?;
            check_where_am_i(mathml_str, "m", command, "n over d; inside of nothing more")?;
        }
        return Ok(());
    }

    /// The contents of parens are skipped because the parens and their contents are said ("inside" used to be said twice).
    #[test]
    fn where_am_i_parens() -> Result<()> {
        let mathml_str = "<math id='m'><mrow id='r'><mn id='t'>2</mn><mo id='it'>&#x2062;</mo>
                <mrow id='g'><mo id='o'>(</mo><mrow id='i'><mi id='x'>x</mi><mo id='p'>+</mo><mi id='y'>y</mi></mrow><mo id='c'>)</mo></mrow>
            </mrow></math>";
        check_where_am_i(mathml_str, "x", "WhereAmI", "x; inside; open paren x plus y, close paren")?;
        return check_where_am_i(mathml_str, "x", "WhereAmIAll",
                "x; inside; open paren x plus y, close paren; inside; 2 times, open paren x plus y, close paren");
    }

    /// A digit and a blank cell in elementary math are inside of a row.
    #[test]
    fn where_am_i_elem_math() -> Result<()> {
        check_where_am_i(ELEM_ADD_3_DIGITS, "b-2", "WhereAmI", "5; inside; 456")?;
        return check_where_am_i(ELEM_ADD_CARRIES, "c2", "WhereAmI", "no carry in the ones column; inside; carry 1 in the tens column");
    }

    /// Carries: columns are hundreds, tens, ones. `cell` is in the tens column and should have the id 'e'.
    fn carries_with_cell(cell: &str) -> String {
        return format!("<math id='m'><mstack id='s'>
                <mscarries id='cr' crossout='updiagonalstrike'><mn id='c1'>2</mn>{cell}<mn id='c3'>7</mn></mscarries>
                <mn id='a'>327</mn><msrow id='r'><mo id='op'>-</mo><mn id='b'>156</mn></msrow><msline id='l'/><mn id='c'>171</mn>
            </mstack></math>");
    }

    /// Moving to an empty carry that isn't crossed out says that there is neither a crossout nor a carry, no matter how the empty carry is marked up.
    #[test]
    fn elem_math_empty_carry() -> Result<()> {
        for content in ["<none/>", "<mrow/>", "<mn/>", "<mtext>&#xA0;</mtext>"] {
            let mathml_str = carries_with_cell(&format!("<mscarry id='e' crossout='none'>{content}</mscarry>"));
            assert_eq!("move right; no crossout or carry in the tens column", elem_math_speech(&mathml_str, "Enhanced", "c1", 0, "MoveNext", "e")?);
            assert_eq!("move left; no crossout or carry in the tens column", elem_math_speech(&mathml_str, "Enhanced", "c3", 0, "MovePrevious", "e")?);
            assert_eq!("move up; row 1; no crossout or carry in the tens column", elem_math_speech(&mathml_str, "Enhanced", "a-2", 0, "MoveCellUp", "e")?);
        }
        return Ok(());
    }

    /// Empty elements that are directly in 'mscarries' are empty carries. They aren't dropped because that would change the columns of the carries before them.
    #[test]
    fn elem_math_empty_elements_are_carries() -> Result<()> {
        for cell in ["<mrow id='e'/>", "<mn id='e'/>", "<mi id='e'/>", "<mtext id='e'/>", "<mstyle id='e'><mrow/></mstyle>", "<mphantom id='e'><mn>0</mn></mphantom>"] {
            let mathml_str = carries_with_cell(cell);
            assert_eq!("move left; crossout in the tens column", elem_math_speech(&mathml_str, "Enhanced", "c3", 0, "MovePrevious", "e")?);
            assert_eq!("move left; crossout and carry 2 in the hundreds column", elem_math_speech(&mathml_str, "Enhanced", "e", 0, "MovePrevious", "c1")?);
        }
        return Ok(());
    }

    /// Moving up or down to a digit doesn't say the row's sign (only moving to the sign or moving by rows does).
    #[test]
    fn elem_math_vertical_move_to_digit_skips_sign() -> Result<()> {
        let mathml_str = "<math id='m'><mstack id='s'>
                <mscarries id='cs' crossout='updiagonalstrike'><mn id='c1'>2</mn><mn id='c2'>12</mn><mscarry id='c3' crossout='none'><mrow/></mscarry></mscarries>
                <mn id='a'>2,327</mn>
                <msrow id='r'><mo id='op'>-</mo><mn id='b'> 1,156</mn></msrow>
                <msline id='l'/>
                <mn id='c'>1,171</mn>
            </mstack></math>";
        assert_eq!("move down; row 3; 5", elem_math_speech(mathml_str, "Enhanced", "a-3", 0, "MoveCellDown", "b-3")?);
        // moving up to the row goes through the line
        set_navigation_node("c-3", 0)?;
        let up = MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            test_command("MoveCellUp", mathml, "l").expect("move up to the line");
            return test_command("MoveCellUp", mathml, "b-3");
        })?;
        assert_eq!("move up; row 3; 5 in the tens column", up);
        return Ok(());
    }

    /// Empty elements in a row of digits are columns, so the digits before them aren't shifted to the right.
    #[test]
    fn elem_math_empty_elements_are_columns() -> Result<()> {
        for cell in ["<none id='e'/>", "<mrow id='e'/>", "<mn id='e'/>", "<mi id='e'/>", "<mtext id='e'/>", "<mstyle id='e'><mrow/></mstyle>", "<mphantom id='e'><mn>0</mn></mphantom>"] {
            let mathml_str = format!("<math id='m'><mstack id='s'>
                    <mn id='a'>327</mn><msrow id='r' position='1'><mo id='op'>-</mo><mn id='b'>15</mn>{cell}</msrow><msline id='l'/><mn id='c'>177</mn>
                </mstack></math>");
            assert_eq!("move right; nothing in the ones column", elem_math_speech(&mathml_str, "Enhanced", "b-2", 0, "MoveNext", "e")?);
            assert_eq!("move down; row 2; 5", elem_math_speech(&mathml_str, "Enhanced", "a-2", 0, "MoveCellDown", "b-2")?);
            assert_eq!("zoom out; row 2; 15 in the tens column", elem_math_speech(&mathml_str, "Enhanced", "e", 0, "ZoomOut", "r")?);
            let mathml_str = format!("<math id='m'><mstack id='s'>
                    <mn id='a'>327</mn><msrow id='r' position='2'><mo id='op'>-</mo><mn id='b'>1</mn>{cell}<mn id='b2'>5</mn></msrow><msline id='l'/><mn id='c'>177</mn>
                </mstack></math>");
            assert_eq!("move left; nothing in the tens column", elem_math_speech(&mathml_str, "Enhanced", "b2", 0, "MovePrevious", "e")?);
            assert_eq!("move left; 1 in the hundreds column", elem_math_speech(&mathml_str, "Enhanced", "e", 0, "MovePrevious", "b")?);
        }
        return Ok(());
    }

    /// When a row is read, the column is said only if the number by itself would be misleading (i.e., there are blanks in or after it).
    #[test]
    fn elem_math_row_with_blanks() -> Result<()> {
        // the implied decimal point is just after the first number, so a row with a blank after its number is shifted with `position`
        for (position, cells, expected) in [
            ("0", "<mn>15</mn>", "15"),
            ("0", "<none/><mn>15</mn>", "15"),
            ("1", "<mn>15</mn><none/>", "15 in the tens column"),
            ("2", "<mn>1</mn><none/><mn>5</mn>", "1 in the hundreds column, 5 in the ones column"),
            ("0", "<mn>1.5</mn>", "1.5"),
            ("0", "<mn>1.</mn><none/><mn>5</mn>", "1., 5 in the hundredths column"),
        ] {
            let mathml_str = format!("<math id='m'><mstack id='s'>
                    <mn id='a'>327</mn><msrow id='r' position='{position}'><mo id='op'>-</mo>{cells}</msrow><msline id='l'/><mn id='c'>171</mn>
                </mstack></math>");
            assert_eq!(format!("read current; {expected}"), elem_math_speech(&mathml_str, "Enhanced", "r", 0, "ReadCurrent", "r")?);
            assert_eq!(format!("move down; row 2; minus {expected}"), elem_math_speech(&mathml_str, "Enhanced", "a", 0, "MoveCellDown", "r")?);
        }
        return Ok(());
    }

    /// A shifted row is read the same way as a row with blanks after the number.
    #[test]
    fn elem_math_shifted_row() -> Result<()> {
        let mathml_str = "<math id='m'><mstack id='s'>
                <mn id='a'>123</mn><msrow id='r'><mo id='op'>&#xD7;</mo><mn id='b'>321</mn></msrow><msline id='l'/>
                <msgroup shift='1'><mn id='p1'>123</mn><mn id='p2'>246</mn><msrow id='r3'><mo id='plus'>+</mo><mn id='p3'>369</mn></msrow></msgroup>
                <msline id='l2'/><mn id='c'>39483</mn>
            </mstack></math>";
        assert_eq!("move down; row 5; 246 in the tens column", elem_math_speech(mathml_str, "Enhanced", "p1", 0, "MoveCellDown", "p2")?);
        assert_eq!("move down; row 6; plus 369 in the hundreds column", elem_math_speech(mathml_str, "Enhanced", "p2", 0, "MoveCellDown", "r3")?);
        assert_eq!("read current; 246 in the tens column", elem_math_speech(mathml_str, "Enhanced", "p2", 0, "ReadCurrent", "p2")?);
        return Ok(());
    }

    /// When a row with a decimal point is shifted, the column of its last digit is said because it isn't in its normal column.
    #[test]
    fn elem_math_shifted_decimal() -> Result<()> {
        for (position, expected) in [
            ("0", "1.5"),
            ("1", "1.5 in the decimal point column"),
            ("2", "1.5 in the ones column"),
            ("-1", "1.5 in the hundredths column"),
        ] {
            let mathml_str = format!("<math id='m'><mstack id='s'>
                    <mn id='a'>1.234</mn><msrow id='r' position='{position}'><mn id='b'>1.5</mn></msrow>
                </mstack></math>");
            assert_eq!(format!("read current; {expected}"), elem_math_speech(&mathml_str, "Enhanced", "r", 0, "ReadCurrent", "r")?);
        }
        return Ok(());
    }

    /// The column between the ones and tenths is the decimal point column, even when it doesn't have a decimal point in it.
    /// The decimal point itself is just "dot".
    #[test]
    fn elem_math_decimal_point_column_name() -> Result<()> {
        let mathml_str = "<math id='m'><mstack id='s'>
                <mn id='a'>123</mn><msrow id='r' position='-2'><mn id='b'>9</mn></msrow>
            </mstack></math>";
        assert_eq!("move right; nothing in the decimal point column", elem_math_speech(mathml_str, "Enhanced", "a-3", 0, "MoveNext", "a-none-_1")?);
        let mathml_str = "<math id='m'><mstack id='s'>
                <mscarries id='cr' position='-2'><mn id='c1'>1</mn><none id='e'/><mn id='c2'>2</mn></mscarries>
                <mn id='a'>27.5</mn><msrow id='r'><mo id='op'>+</mo><mn id='b'>14.8</mn></msrow><msline id='l'/>
            </mstack></math>";
        assert_eq!("move right; no carry in the decimal point column", elem_math_speech(mathml_str, "Enhanced", "c1", 0, "MoveNext", "e")?);
        assert_eq!("move right; dot", elem_math_speech(mathml_str, "Enhanced", "a-2", 0, "MoveNext", "a-3")?);
        return Ok(());
    }

    /// A ',' that is a decimal point has its own column (it was dropped because it is normally a separator).
    #[test]
    fn elem_math_comma_is_decimal_point() -> Result<()> {
        let mathml_str = "<math id='m'><mstyle decimalpoint=','><mstack id='s'>
                <mn id='a'>1,5</mn><msrow id='r'><mo id='op'>+</mo><mn id='b'>12,25</mn></msrow>
            </mstack></mstyle></math>";
        assert_eq!("read current; 12.25", elem_math_speech(mathml_str, "Enhanced", "r", 0, "ReadCurrent", "r")?);
        assert_eq!("move right; comma", elem_math_speech(mathml_str, "Enhanced", "b-2", 0, "MoveNext", "b-3")?);
        assert_eq!("move right; 2 in the tenths column", elem_math_speech(mathml_str, "Enhanced", "b-3", 0, "MoveNext", "b-4")?);
        return Ok(());
    }

    /// The last digit of a number is used to speak the number when the row is read, but on its own, only the digit is spoken.
    #[test]
    fn elem_math_where_am_i_last_digit() -> Result<()> {
        let mathml_str = "<math id='m'><mstack id='s'>
                <mn id='a'>327</mn><msrow id='r' position='1'><mo id='op'>-</mo><mn id='b'>15</mn><none/></msrow>
            </mstack></math>";
        assert_eq!("5; inside; 15 in the tens column", elem_math_speech(mathml_str, "Enhanced", "b-2", 0, "WhereAmI", "b-2")?);
        return Ok(());
    }

    /// Moving to a row that only has an operator says that nothing else is there.
    #[test]
    fn elem_math_move_down_to_row_with_only_operator() -> Result<()> {
        let mathml_str = "<math id='m'><mstack id='s'>
                <mn id='a'>327</mn><msrow id='r'><mo id='op'>-</mo><none/><none/></msrow><msline id='l'/><mn id='c'>171</mn>
            </mstack></math>";
        assert_eq!("move down; row 2; minus; nothing", elem_math_speech(mathml_str, "Enhanced", "a", 0, "MoveCellDown", "r")?);
        return Ok(());
    }

    /// An empty operator in a row of digits isn't a column.
    #[test]
    fn elem_math_empty_operator_is_not_a_column() -> Result<()> {
        for cell in ["<mo/>", "<mphantom><mo>+</mo></mphantom>"] {
            let mathml_str = format!("<math id='m'><mstack id='s'>
                    <msrow>{cell}<mn id='a'>27</mn></msrow><mn id='b'>15</mn>
                </mstack></math>");
            assert_eq!("move up; row 1; 2", elem_math_speech(&mathml_str, "Enhanced", "b-1", 0, "MoveCellUp", "a-1")?);
            assert_eq!("cannot move left; no previous column", elem_math_speech(&mathml_str, "Enhanced", "a-1", 0, "MovePrevious", "a-1")?);
        }
        return Ok(());
    }

    /// If there is no carry but the digit is crossed out, then the crossout is said.
    #[test]
    fn elem_math_crossout_without_carry() -> Result<()> {
        for cell in ["<none id='e'/>", "<mscarry id='e'><none/></mscarry>", "<mscarry id='e' crossout='updiagonalstrike'><none/></mscarry>"] {
            let mathml_str = carries_with_cell(cell);
            assert_eq!("move right; crossout in the tens column", elem_math_speech(&mathml_str, "Enhanced", "c1", 0, "MoveNext", "e")?);
        }
        return Ok(());
    }

    /// `crossout='none'` on mscarry overrides the crossout on mscarries
    #[test]
    fn elem_math_crossout_override() -> Result<()> {
        let mathml_str = carries_with_cell("<mscarry id='e' crossout='none'><mn>5</mn></mscarry>");
        assert_eq!("move right; carry 5 in the tens column", elem_math_speech(&mathml_str, "Enhanced", "c1", 0, "MoveNext", "e")?);
        return Ok(());
    }

    /// A carry is a single thing, so zooming in on one stays there (this was an error). This is also true for an empty carry.
    #[test]
    fn elem_math_zoom_in_on_carry() -> Result<()> {
        for mode in ["Enhanced", "Simple", "Character"] {
            let mathml_str = carries_with_cell("<mscarry id='e' crossout='none'><none/></mscarry>");
            assert_eq!("zoomed in all of the way; no crossout or carry in the tens column", elem_math_speech(&mathml_str, mode, "e", 0, "ZoomIn", "e")?);
            let mathml_str = carries_with_cell("<none id='e'/>");
            assert_eq!("zoomed in all of the way; crossout in the tens column", elem_math_speech(&mathml_str, mode, "e", 0, "ZoomIn", "e")?);
            let mathml_str = carries_with_cell("<mscarry id='e'><mn>5</mn></mscarry>");
            assert_eq!("zoomed in all of the way; crossout and carry 5 in the tens column", elem_math_speech(&mathml_str, mode, "e", 0, "ZoomIn", "e")?);
        }
        return Ok(());
    }

    /// An empty first carry isn't crossed out if nothing in the row is crossed out.
    #[test]
    fn elem_math_empty_first_carry() -> Result<()> {
        let mathml_str = "<math id='m'><mstack id='s'>
                <mscarries id='cr'><none id='e'/><mn id='c2'>1</mn><mn id='c3'>7</mn></mscarries>
                <mn id='a'>327</mn><msrow id='r'><mo id='op'>-</mo><mn id='b'>156</mn></msrow><msline id='l'/><mn id='c'>171</mn>
            </mstack></math>";
        assert_eq!("zoom out; row 1; carry 1 in the tens column, carry 7 in the ones column", elem_math_speech(mathml_str, "Enhanced", "c2", 0, "ZoomOut", "cr")?);
        return Ok(());
    }

    /// Commands on (or that move to) an empty carry say something, even if it is in a 'menclose' (that was an error for most commands).
    #[test]
    fn elem_math_commands_with_empty_carry() -> Result<()> {
        for cell in ["<none id='e'/>", "<mscarry id='e'><none id='e2'/></mscarry>", "<menclose id='e' notation='updiagonalstrike'><none id='e2'/></menclose>", "<mn id='e'>&#xA0;</mn>"] {
            let mathml_str = carries_with_cell(cell);
            assert_eq!("read current; crossout in the tens column", elem_math_speech(&mathml_str, "Enhanced", "e", 0, "ReadCurrent", "e")?);
            assert_eq!("read current entry; row 1, crossout in the tens column", elem_math_speech(&mathml_str, "Enhanced", "e", 0, "ReadCellCurrent", "e")?);
            assert_eq!("describe current; crossout in the tens column", elem_math_speech(&mathml_str, "Enhanced", "e", 0, "DescribeCurrent", "e")?);
            assert_eq!("zoom out; row 1; crossout and carry 2 in the hundreds column, crossout in the tens column, crossout and carry 7 in the ones column",
                       elem_math_speech(&mathml_str, "Enhanced", "e", 0, "ZoomOut", "cr")?);
            assert_eq!("move right; crossout and carry 7 in the ones column", elem_math_speech(&mathml_str, "Simple", "e", 0, "MoveNext", "c3")?);
        }
        return Ok(());
    }

    /// If all of the carries are empty, zooming in goes to the first column (there was an error because it looked for something that isn't empty).
    #[test]
    fn elem_math_zoom_in_on_empty_row() -> Result<()> {
        let mathml_str = "<math id='m'><mstack id='s'>
                <mscarries id='cr'><none id='e1'/><none id='e2'/></mscarries>
                <mn id='a'>27</mn><mn id='b'>15</mn>
            </mstack></math>";
        assert_eq!("zoom in; no carry in the tens column", elem_math_speech(mathml_str, "Enhanced", "cr", 0, "ZoomIn", "e1")?);
        assert_eq!("read current; nothing", elem_math_speech(mathml_str, "Enhanced", "cr", 0, "ReadCurrent", "cr")?);
        return Ok(());
    }

    /// Something that isn't in a row of cells doesn't have a next column (this overflowed the stack).
    #[test]
    fn elem_math_no_next_column() -> Result<()> {
        let mathml_str = "<math id='m'><mlongdiv id='d' longdivstyle='lefttop'>
                <mn id='dv'>12</mn><none id='q'/><mn id='dd'>276</mn><msrow id='r1'><mn id='x1'>24</mn></msrow><msline id='l1'/>
            </mlongdiv></math>";
        assert_eq!("cannot move right; no next column", elem_math_speech(mathml_str, "Enhanced", "q", 0, "MoveCellNext", "q")?);
        assert_eq!("move left; ones column; equals", elem_math_speech(mathml_str, "Enhanced", "l1", 0, "MoveCellPrevious", "l1")?);
        return Ok(());
    }

    /// Describing part of a fraction works even though the description of the fraction doesn't include its parts.
    #[test]
    fn describe_part_of_fraction() -> Result<()> {
        let mathml_str = "<math id='m'><mfrac id='f'><mrow id='n'><mi id='a'>a</mi><mo id='p'>+</mo><mn id='b'>123</mn></mrow><mi id='d'>d</mi></mfrac></math>";
        assert_eq!("describe current; eigh plus 123", elem_math_speech(mathml_str, "Enhanced", "n", 0, "DescribeCurrent", "n")?);
        assert_eq!("describe right; in denominator; d", elem_math_speech(mathml_str, "Enhanced", "n", 0, "DescribeNext", "n")?);
        return Ok(());
    }

    /// Zooming all the way out from a character in a number doesn't keep the number's offset (after which no command worked).
    #[test]
    fn zoom_out_all_from_character() -> Result<()> {
        let mathml_str = "<math id='m'><mfrac id='f'><mrow id='n'><mi id='a'>a</mi><mo id='p'>+</mo><mn id='b'>123</mn></mrow><mi id='d'>d</mi></mfrac></math>";
        init_default_prefs(mathml_str, "Character")?;
        set_navigation_node("b", 2)?;
        return MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            test_command("ZoomOutAll", mathml, "f")?;
            NAVIGATION_STATE.with(|nav_state| assert_eq!(0, nav_state.borrow().top().unwrap().position.current_node_offset));
            test_command("ReadCurrent", mathml, "f")?;
            return Ok(());
        });
    }

    /// Commands that only read don't change the location, even if they had to look several times for something to say.
    #[test]
    fn reading_does_not_move() -> Result<()> {
        let mathml_str = carries_with_cell("<none id='e'/>");
        for command in ["ReadPrevious", "ReadNext", "DescribePrevious", "DescribeNext", "WhereAmI", "WhereAmIAll"] {
            init_default_prefs(&mathml_str, "Simple")?;
            MATHML_INSTANCE.with(|package_instance| -> Result<()> {
                let package_instance = package_instance.borrow();
                let mathml = get_element(&package_instance);
                test_command("ZoomInAll", mathml, "c1")?;
                test_command("MoveNext", mathml, "e")?;
                test_command("MoveCellDown", mathml, "a-2")?;
                test_command(command, mathml, "a-2")?;
                return Ok(());
            })?;
        }
        return Ok(());
    }

    /// Rows of a table don't have to have the same number of cells (this was an error).
    #[test]
    fn move_down_in_ragged_table() -> Result<()> {
        let mathml_str = "<math id='m'><mtable id='t'>
                <mtr id='r1'><mtd id='c1'><mn id='n1'>1</mn></mtd><mtd id='c2'><mi id='n2'>x</mi></mtd></mtr>
                <mtr id='r2'><mtd id='c3'><mn id='n3'>3</mn></mtd></mtr>
            </mtable></math>";
        assert_eq!("move down; row 2, column 2; nothing in column 2", elem_math_speech(mathml_str, "Enhanced", "n2", 0, "MoveCellDown", "n2")?);
        return Ok(());
    }

    /// The command echo ("move down") is spoken before the row number in every kind of elementary math:
    /// stacks with an operator, stacks without one, and mlongdiv.
    #[test]
    fn elem_math_says_command_echo_first() -> Result<()> {
        init_default_prefs(ELEM_ADD_3_DIGITS, "Enhanced")?;
        set_navigation_node("a", 0)?;
        let down = MATHML_INSTANCE.with(|package_instance| {
            return test_command("MoveCellDown", get_element(&package_instance.borrow()), "r");
        })?;
        assert!(down.starts_with("move down; row 2"), "row move in an addition stack should say the move first, got: {down}");
        set_navigation_node("a-3", 0)?;
        let cell_down = MATHML_INSTANCE.with(|package_instance| {
            return test_command("MoveCellDown", get_element(&package_instance.borrow()), "b-3");
        })?;
        assert!(cell_down.starts_with("move down; row 2"), "cell move in an addition stack should say the move first, got: {cell_down}");

        let plain = r#"<math id='m'><mstack id='s'>
            <msrow id='a'><mn>12</mn></msrow>
            <msrow id='b'><mn>34</mn></msrow>
            </mstack></math>"#;
        init_default_prefs(plain, "Enhanced")?;
        set_navigation_node("a", 0)?;
        let plain_down = MATHML_INSTANCE.with(|package_instance| {
            return test_command("MoveCellDown", get_element(&package_instance.borrow()), "b");
        })?;
        assert!(plain_down.starts_with("move down"), "a stack with no operator should say the move first, got: {plain_down}");

        let longdiv = r#"<math id='m'><mlongdiv id='d'>
            <mn id='dv'>3</mn>
            <mn id='q'>14</mn>
            <mn id='dd'>42</mn>
            </mlongdiv></math>"#;
        init_default_prefs(longdiv, "Enhanced")?;
        set_navigation_node("q", 0)?;
        let longdiv_down = MATHML_INSTANCE.with(|package_instance| {
            return test_command("MoveCellDown", get_element(&package_instance.borrow()), "dd");
        })?;
        assert!(longdiv_down.starts_with("move down"), "mlongdiv should say the move first, got: {longdiv_down}");
        return Ok(());
    }

    /// Digits in an mlongdiv row line up by data-col, the same way mstack cells do.
    /// 42 is columns 1 then 0; the 3 below it is column 0, with padding in column 1.
    #[test]
    fn elem_math_mlongdiv_columns_line_up() -> Result<()> {
        let mathml_str = r#"<math id='m'><mlongdiv id='d'>
            <mn id='dv'>3</mn>
            <mn id='q'>14</mn>
            <mn id='dd'>42</mn>
            <msrow id='r1'><mn id='p'>3</mn></msrow>
            </mlongdiv></math>"#;
        return check_elem_math_nav(mathml_str, "dd-2", &[
            ("MoveCellDown", "p"),
            ("MoveCellUp", "dd-2"),
            ("MoveCellPrevious", "dd-1"),
            ("MoveCellDown", "r1-none-1"),
            ("MoveCellUp", "dd-1"),
        ]);
    }

    /// ZoomIn from a row lands on its first digit, then ZoomOut returns to the row.
    #[test]
    fn elem_math_zoom_in_row_to_first_digit() -> Result<()> {
        return check_elem_math_nav(ELEM_ADD_3_DIGITS, "c", &[
            ("ZoomIn", "c-1"),
            ("ZoomOut", "c"),
        ]);
    }

    /// MoveNext/MovePrevious step through the digits of a row like MoveCellNext/MoveCellPrevious.
    #[test]
    fn elem_math_move_next_previous_within_row() -> Result<()> {
        return check_elem_math_nav(ELEM_ADD_3_DIGITS, "b-1", &[
            ("MoveNext", "b-2"),
            ("MoveNext", "b-3"),
            ("MovePrevious", "b-2"),
            ("MovePrevious", "b-1"),
            ("MovePrevious", "op"),
        ]);
    }

    #[test]
    fn placemarker() -> Result<()> {
        let mathml_str = "<math display='block' id='math'>
        <mrow displaystyle='true' id='mrow'>
          <mi id='a'>a</mi>
          <mo id='plus-1'>+</mo>
          <mi id='b'>b</mi>
          <mo id='plus-2'>+</mo>
          <mi id='c'>c</mi>
        </mrow>
        </math>";
        init_default_prefs(mathml_str, "Character")?;
        return MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            test_command("MoveStart", mathml, "a")?;
            test_command("SetPlacemarker0", mathml, "a")?;
            test_command("MoveEnd", mathml, "c")?;
            test_command("Read0", mathml, "c")?;
            test_command("Describe0", mathml, "c")?;
            test_command("SetPlacemarker1", mathml, "c")?;
            test_command("MoveTo0", mathml, "a")?;
            test_command("MoveTo1", mathml, "c")?;
            test_command("MoveLastLocation", mathml, "a")?;
            
            return Ok( () );
        });
    }

    #[test]
    fn where_am_i_all() -> Result<()> {
        let mathml_str = "<math id='math'><mfrac id='mfrac'>
                <msup id='msup'><mi id='base'>b</mi><mn id='exp'>2</mn></msup>
                <mi id='denom'>d</mi>
            </mfrac></math>";
        init_default_prefs(mathml_str, "Enhanced")?;
        set_preference("SpeechStyle", "ClearSpeak")?;
        return MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            NAVIGATION_STATE.with(|nav_stack| {
                nav_stack.borrow_mut().push(NavigationPosition{
                    current_node: "exp".to_string(),
                    current_node_offset: 0
                }, "None")
            });
            // WhereAmIAll doesn't change the stack
            let speech =test_command("WhereAmIAll", mathml, "exp")?;
            // should be 2 "inside" strings corresponding to steps to the root
            assert_eq!(speech, "2; inside; b squared; inside; the fraction with numerator; b squared; and denominator d");
            return Ok( () );
        });
    }

    #[test]
    fn auto_zoom_out_mrow() -> Result<()> {
        let mathml_str = "<math id='math'>
        <mrow id='id-1'>
          <mrow id='id-2'>
            <mrow id='2ax'>
              <mn id='2'>2</mn>
              <mo id='id-5'>&#x2062;</mo>
              <mi id='a'>a</mi>
              <mo id='id-7'>&#x2062;</mo>
              <mi id='x'>x</mi>
            </mrow>
            <mo id='plus'>+</mo>
            <mi id='b'>b</mi>
          </mrow>
          <mo id='equal'>=</mo>
          <mn id='10'>10</mn>
        </mrow>
       </math>";
        init_default_prefs(mathml_str, "Enhanced")?;
        set_preference("AutoZoomOut", "False")?;
        return MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            test_command("ZoomInAll", mathml, "2")?;
            test_command("MoveNext", mathml, "a")?;
            test_command("MoveNext", mathml, "x")?;
            test_command("MoveNext", mathml, "plus")?;
            test_command("MovePrevious", mathml, "2ax")?;
            return Ok( () );
        });
    }

    #[test]
    fn auto_zoom_out_fraction() -> Result<()> {
        let mathml_str = "<math id='math'>
            <mrow id='mrow'>
                <mfrac id='frac'>
                    <mrow id='num'><mi id='a'>a</mi><mo id='plus'>+</mo><mn id='1'>1</mn></mrow>
                    <mrow id='denom'><mn id='2'>2</mn><mo id='invisible-times'>&#x2062;</mo><mi id='b'>b</mi></mrow>
                </mfrac>
                <mo id='minus'>-</mo>
                <mn id='3'>3</mn>
            </mrow>
        </math>";
        init_default_prefs(mathml_str, "Enhanced")?;
        set_preference("AutoZoomOut", "False")?;
        return MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            test_command("ZoomIn", mathml, "frac")?;
            test_command("ZoomIn", mathml, "num")?;
            test_command("MoveNext", mathml, "denom")?;
            test_command("MoveNext", mathml, "denom")?;
            test_command("MovePrevious", mathml, "num")?;
            test_command("MovePrevious", mathml, "num")?;
            test_command("ZoomOut", mathml, "frac")?;
            test_command("MoveNext", mathml, "minus")?;
            return Ok( () );
        });
    }

    #[test]
    fn zoom_root() -> Result<()> {
        let mathml_str = r#"<math display='block' id='id-0'>
        <mrow id='id-1'>
            <mo id='id-9'>±</mo>
            <msqrt id='id-10'>
                <mrow id='id-11'>
                    <msup id='id-12'> <mi id='id-13'>b</mi> <mn id='id-14'>2</mn> </msup>
                    <mo id='id-15'>-</mo>
                    <mn id='id-17'>4</mn>
                </mrow>
            </msqrt>
        </mrow>
        </math>"#;

        test_mode(mathml_str, "Enhanced")?;
        test_mode(mathml_str, "Simple")?;
        test_mode(mathml_str, "Character")?;
        return Ok( () );

        fn test_mode(mathml_str: &str, mode: &str) -> Result<()> {
            init_default_prefs(mathml_str, mode)?;
            set_preference("AutoZoomOut", "False")?;
            return MATHML_INSTANCE.with(|package_instance| {
                debug!("--- Testing mode {mode} ---");
                let package_instance = package_instance.borrow();
                let mathml = get_element(&package_instance);
                test_command("ZoomIn", mathml, "id-9")?;
                debug!("\nStart zoom in");
                match mode {
                    "Enhanced" => {
                        test_command("MoveNext", mathml, "id-10")?;
                        let speech = test_command("ZoomIn", mathml, "id-11")?;
                        assert_eq!(speech, "zoom in; in root; b squared minus 4");  // only one arg, so don't say "in root"
                        let speech = test_command("ZoomIn", mathml, "id-12")?;
                        assert_eq!(speech, "zoom in; b squared");  // only one arg, so don't say "in root"
                        let speech = test_command("ZoomIn", mathml, "id-13")?;
                        assert_eq!(speech, "zoom in; in base; b");
                    },
                    "Simple" => {
                        test_command("MoveNext", mathml, "id-10")?;
                        let speech = test_command("ZoomIn", mathml, "id-12")?;
                        assert_eq!(speech, "zoom in; in root; b squared");
                        let speech = test_command("ZoomIn", mathml, "id-13")?;
                        assert_eq!(speech, "zoom in; in base; b");
                    },
                    _ => { // "Character"
                        let speech = test_command("MoveNext", mathml, "id-13")?;
                        assert_eq!(speech, "move right; in root; in base; b");
                    }
                }
                let squared_speech = if mode == "Character" {"b super 2 end super"} else {"b squared"};
                let sqrt_speech = if mode == "Character" {"root"} else {"square root"};
                let speech = test_command("ZoomOut", mathml, "id-12")?;
                assert_eq!(speech, format!("zoom out; out of base; {squared_speech}"));
                let speech = test_command("ZoomOut", mathml, "id-11")?;
                assert_eq!(speech, format!("zoom out; {squared_speech} minus 4"));
                let speech = test_command("ZoomOut", mathml, "id-10")?;
                assert_eq!(speech, format!("zoom out; out of root; the {sqrt_speech} of {squared_speech} minus 4, end root",));
                return Ok( () );
            });
        }
    }

    #[test]
    fn matrix_speech() -> Result<()> {
        let mathml_str = r#"<math id='math'>
            <mrow id='mrow'>
            <mo id='open'>[</mo>
            <mtable columnspacing='1em' rowspacing='4pt' id='table'>
                <mtr id='row-1'>
                    <mtd id='1-1'><mn id='id-6'>9</mn></mtd>
                    <mtd id='1-2'><mrow id='id-8'><mo id='id-9'>-</mo><mn id='id-10'>13</mn></mrow></mtd>
                </mtr>
                <mtr id='row-2'>
                    <mtd id='2-1'><mn id='id-13'>5</mn></mtd>
                    <mtd id='2-2'><mo id='id-16'>-</mo><mn id='id-17'>6</mn></mtd>
                </mtr>
            </mtable>
            <mo id='close'>]</mo>
            </mrow>
        </math>"#;
        init_default_prefs(mathml_str, "Enhanced")?;
        return MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            test_command("ZoomIn", mathml, "row-1")?;
            let speech = test_command("MoveNext", mathml, "row-2")?;
            assert_eq!(speech, "move right; row 2; 5, negative 6");
            let speech = test_command("ZoomIn", mathml, "id-13")?;
            assert_eq!(speech, "zoom in; column 1; 5");
            let speech = test_command("ZoomOut", mathml, "row-2")?;
            assert_eq!(speech, "zoom out; row 2; 5, negative 6");
            let speech = test_command("ZoomOut", mathml, "table")?;
            assert_eq!(speech, "zoom out; the 2 by 2 matrix; row 1; 9, negative 13; row 2; 5, negative 6");
        return Ok( () );
        });
    }

    #[test]
    fn chem_speech() -> Result<()> {
        // this comes from bug 218
        let mathml_str = "<math display='block' id='id-0'>
            <mrow data-chem-formula='5' id='id-1'>
                <msub data-chem-formula='1' id='id-2'>
                    <mi data-chem-element='1' id='id-3'>H</mi>
                    <mn id='id-4'>2</mn>
                </msub>
                <mo data-chem-formula-op='0' id='id-5'>&#x2063;</mo>
                <mi data-chem-element='1' id='id-6'>S</mi>
                <mo data-chem-formula-op='0' id='id-7'>&#x2063;</mo>
                <msub data-chem-formula='1' id='id-8'>
                    <mi data-chem-element='1' id='id-9'>O</mi>
                    <mn id='id-10'>4</mn>
                </msub>
            </mrow>
        </math>";
        init_default_prefs(mathml_str, "Enhanced")?;
        return MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            test_command("ZoomIn", mathml, "id-2")?;
            let speech = test_command("MoveNext", mathml, "id-6")?;
            // tables need to check their parent for proper speech
            assert_eq!(speech, "move right; cap s");
            return Ok( () );
        });
    }

    /// The base and superscript of an ion (O²⁻) can be reached, and are named as for other scripts.
    /// Every child of its intent needs an id, because navigation can't move to a node that doesn't have one.
    #[test]
    fn chem_ion_parts() -> Result<()> {
        let mathml_str = "<math id='math' intent=':chemical-formula'>
            <msup id='ion'>
                <mi id='O'>O</mi>
                <mrow id='charge'><mn id='2'>2</mn><mo id='minus'>-</mo></mrow>
            </msup>
        </math>";
        init_default_prefs(mathml_str, "Enhanced")?;
        set_preference("Verbosity", "Medium")?;
        return MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            assert_eq!("zoom in; in base; cap o", test_command("ZoomIn", mathml, "O")?);
            assert_eq!("move right; in superscript; 2 minus", test_command("MoveNext", mathml, "charge")?);
            assert_eq!("move left; in base; cap o", test_command("MovePrevious", mathml, "O")?);
            assert_eq!("move to end of math; 2 minus", test_command("MoveEnd", mathml, "charge")?);
            assert_eq!("move to start of math; cap o", test_command("MoveStart", mathml, "O")?);
            return Ok( () );
        });
    }

    /// Zooming in to a subscripted element inside of a formula (the H₂ of H₂SO₄) goes to its base, and moving on goes to
    /// the subscript and then to the next element of the formula, in the modes that navigate the intent.
    #[test]
    fn chem_zoom_in_to_subscripted_element() -> Result<()> {
        let mathml_str = "<math id='math'>
            <mrow id='formula' data-chem-formula='5'>
                <msub id='H2' data-chem-formula='1'><mi id='H' data-chem-element='1'>H</mi><mn id='2'>2</mn></msub>
                <mo id='times' data-chem-formula-op='0'>&#x2063;</mo>
                <mi id='S' data-chem-element='1'>S</mi>
                <mo id='times-2' data-chem-formula-op='0'>&#x2063;</mo>
                <msub id='O4' data-chem-formula='1'><mi id='O' data-chem-element='1'>O</mi><mn id='4'>4</mn></msub>
            </mrow>
        </math>";
        for mode in ["Enhanced", "Simple"] {
            init_default_prefs(mathml_str, mode)?;
            MATHML_INSTANCE.with(|package_instance| {
                let package_instance = package_instance.borrow();
                let mathml = get_element(&package_instance);
                test_command("ZoomIn", mathml, "H2")?;
                assert_eq!("zoom in; in base; cap h", test_command("ZoomIn", mathml, "H")?);
                assert_eq!("move right; in subscript; 2", test_command("MoveNext", mathml, "2")?);
                // the H₂ that the "2" is inside of is spoken with its "sub"
                assert_eq!("2; inside; cap h, sub 2", test_command("WhereAmI", mathml, "2")?);
                assert_eq!("move right; out of subscript; cap s", test_command("MoveNext", mathml, "S")?);
                return Ok::<(), Error>( () );
            })?;
        }
        return Ok( () );
    }

    /// mhchem builds an equilibrium arrow from pieces, but canonicalization changes it to one character: there is nothing to zoom into.
    #[test]
    fn chem_zoom_in_to_equilibrium_arrow() -> Result<()> {
        let mathml_str = "<math id='math'>
            <mrow id='equation'>
                <msub><mi mathvariant='normal'>N</mi><mn>2</mn></msub>
                <mover id='arrow'>
                    <mrow><mo stretchy='false'>↽</mo><mo>−</mo></mrow>
                    <mrow><mo>−</mo><mo stretchy='false'>⇀</mo></mrow>
                </mover>
                <mn id='2'>2</mn><mi id='N' mathvariant='normal'>N</mi>
            </mrow>
        </math>";
        init_default_prefs(mathml_str, "Simple")?;
        return MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            test_command("MoveEnd", mathml, "N")?;
            test_command("MovePrevious", mathml, "2")?;
            assert_eq!("move left; is in equilibrium with", test_command("MovePrevious", mathml, "arrow")?);
            assert_eq!("zoomed in all of the way; is in equilibrium with", test_command("ZoomIn", mathml, "arrow")?);
            return Ok( () );
        });
    }

    /// Several nodes in a row that say nothing are skipped in both directions, and add no extra spaces to the speech.
    /// Here, there are three: an mtext with only a space and an invisible character, and the invisible times on each side of it.
    #[test]
    fn move_over_several_silent_nodes() -> Result<()> {
        let mathml_str = "<math id='math'><mn id='first'>123</mn><mtext id='blank'>&#xA0;&#x2063;</mtext><mn id='last'>456</mn></math>";
        for mode in ["Enhanced", "Simple", "Character"] {
            init_default_prefs(mathml_str, mode)?;
            MATHML_INSTANCE.with(|package_instance| {
                let package_instance = package_instance.borrow();
                let mathml = get_element(&package_instance);
                test_command("ZoomIn", mathml, "first")?;
                assert_eq!("move right; 456", test_command("MoveNext", mathml, "last")?);
                assert_eq!("move left; 123", test_command("MovePrevious", mathml, "first")?);
                return Ok::<(), Error>( () );
            })?;
        }
        return Ok( () );
    }

    /// A run of silent letters between two that are spoken is skipped in both directions. Canonicalization puts an invisible times
    /// between all of them, which Enhanced mode normally stops on, but not when it is next to something silent.
    #[test]
    fn move_over_run_of_silent_letters() -> Result<()> {
        let mathml_str = "<math id='math'><mi id='x'>x</mi><mi intent=':silent'>a</mi><mi intent=':silent'>b</mi>
                <mi intent=':silent'>c</mi><mi intent=':silent'>d</mi><mi id='y'>y</mi></math>";
        for language in ["en", "fa"] {      // fa has its own version of the rules
            for mode in ["Enhanced", "Simple"] {
                init_default_prefs(mathml_str, mode)?;
                set_preference("Language", language)?;
                MATHML_INSTANCE.with(|package_instance| {
                    let package_instance = package_instance.borrow();
                    let mathml = get_element(&package_instance);
                    test_command("ZoomIn", mathml, "x")?;
                    test_command("MoveNext", mathml, "y")?;
                    test_command("MovePrevious", mathml, "x")?;
                    return Ok::<(), Error>( () );
                })?;
            }
        }
        return Ok( () );
    }

    #[test]
    fn determinant_speech() -> Result<()> {
        let mathml_str = "<math id='math'>
            <mrow id='mrow'>
            <mo id='open'>|</mo>
            <mtable columnspacing='1em' rowspacing='4pt' id='table'>
                <mtr id='row-1'>
                    <mtd id='1-1'><mn id='id-6'>9</mn></mtd>
                    <mtd id='1-2'><mrow id='id-8'><mo id='id-9'>-</mo><mn id='id-10'>13</mn></mrow></mtd>
                </mtr>
                <mtr id='row-2'>
                    <mtd id='2-1'><mn id='id-13'>5</mn></mtd>
                    <mtd id='2-2'><mrow id='row2-negative'><mo id='id-16'>-</mo><mn id='id-17'>6</mn></mrow></mtd>
                </mtr>
            </mtable>
            <mo id='close'>|</mo>
            </mrow>
        </math>";
        init_default_prefs(mathml_str, "Enhanced")?;
        set_preference("SpeechStyle", "ClearSpeak")?;
        return MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            let speech = test_command("ZoomIn", mathml, "row-1")?;
            assert_eq!(speech, "zoom in; row 1; 9, negative 13");
            let speech = test_command("MoveNext", mathml, "row-2")?;
            assert_eq!(speech, "move right; row 2; 5, negative 6");
            let speech = test_command("MoveNext", mathml, "row-2")?;
            assert_eq!(speech, "cannot move right; end of math");
            let speech = test_command("ZoomIn", mathml, "id-13")?;
            assert_eq!(speech, "zoom in; column 1; 5");
            let speech = test_command("MoveNext", mathml, "row2-negative")?;
            assert_eq!(speech, "move right; column 2; negative 6");
            let speech = test_command("ZoomOutAll", mathml, "table")?;
            assert_eq!(speech, "zoomed out all of the way; the 2 by 2 determinant; row 1; 9, negative 13; row 2; 5, negative 6");
            return Ok( () );
        });
    }

    #[test]
    fn cases_speech() -> Result<()> {
        let mathml_str = "<math id='id-0'>
        <mrow id='id-1'>
          <mo id='open'>{</mo>
          <mtable columnalign='left left' columnspacing='1em' displaystyle='false' rowspacing='.2em' id='table'>
            <mtr id='row-1'>
              <mtd id='id-5'><mrow id='id-6'><mrow id='id-7'><mo id='id-8'>-</mo><mi id='id-9'>x</mi></mrow><mo id='id-10'>,</mo></mrow></mtd>
              <mtd id='id-11'><mrow id='id-12'><mrow id='id-13'><mtext id='id-14'>if</mtext><mo id='id-15'>&#x2062;</mo><mi id='id-16'>x</mi></mrow><mo id='id-17'>&lt;</mo><mn id='id-18'>0</mn></mrow></mtd>
            </mtr>
            <mtr id='row-2'>
              <mtd id='id-20'><mrow id='id-21'><mrow id='id-22'><mo id='id-23'>+</mo><mi id='id-24'>x</mi></mrow><mo id='id-25'>,</mo></mrow></mtd>
              <mtd id='id-26'><mrow id='id-27'><mrow id='id-28'><mtext id='id-29'>if</mtext><mo id='id-30'>&#x2062;</mo><mi id='id-31'>x</mi></mrow><mo id='id-32'>≥</mo><mn id='id-33'>0</mn></mrow></mtd>
            </mtr>
          </mtable>
        </mrow>
       </math>";
        init_default_prefs(mathml_str, "Enhanced")?;
        set_preference("SpeechStyle", "ClearSpeak")?;
        return MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            test_command("ZoomIn", mathml, "row-1")?;
            let speech = test_command("MovePrevious", mathml, "row-1")?;
            assert_eq!(speech, "cannot move left; start of math");
            let speech = test_command("MoveNext", mathml, "row-2")?;
            assert_eq!(speech, "move right; case 2; positive x comma; if x, is greater than or equal to 0");
            let speech = test_command("ZoomOut", mathml, "table")?;
            assert_eq!(speech, "zoom out; 2 cases; case 1; negative x comma; if x is less than 0; case 2; positive x comma; if x, is greater than or equal to 0");
            let speech = test_command("ZoomIn", mathml, "row-1")?;
            assert_eq!(speech, "zoom in; case 1; negative x comma; if x is less than 0");
            set_preference("NavMode", "Character")?;
            let speech = test_command("MovePrevious", mathml, "open")?;
            assert_eq!(speech, "move left; open brace");
            return Ok( () );
        });
    }

    #[test]
    fn base_superscript() -> Result<()> {
        // bug #217 -- zoom into base of parenthesized script 
        let mathml_str = "<math display='block' id='id-0'>
            <msup id='id-1'>
                <mrow id='id-2'>
                    <mo stretchy='false' id='id-3'>(</mo>
                    <mrow id='id-4'>
                        <mn id='id-5'>2</mn>
                        <mo id='id-6'>&#x2062;</mo>
                        <mi id='id-7'>x</mi>
                    </mrow>
                    <mo stretchy='false' id='id-8'>)</mo>
                </mrow>
                <mn id='id-9'>2</mn>
            </msup>
        </math>";
        init_default_prefs(mathml_str, "Enhanced")?;
        set_preference("SpeechStyle", "ClearSpeak")?;
        return MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            let speech = test_command("ZoomIn", mathml, "id-4")?;
            assert_eq!(speech, "zoom in; in base; 2 x");
            let speech = test_command("MoveNext", mathml, "id-9")?;
            assert_eq!(speech, "move right; in exponent; 2");
            return Ok( () );
        });
    }

    #[test]
    fn binomial_intent() -> Result<()> {
        let mathml_str = "<math display='block' id='id-0'>
                    <mrow intent='binomial($n,$k)' id='id-1'>
                        <mo id='id-2'>(</mo>
                        <mfrac linethickness='0pt' id='id-3'>
                            <mi arg='n' id='id-4'>n</mi>
                            <mi arg='k' id='id-5'>k</mi>
                        </mfrac>
                    <mo id='id-6'>)</mo>
                    </mrow>
                </math>";
        init_default_prefs(mathml_str, "Character")?;
        set_preference("SpeechStyle", "ClearSpeak")?;
        return MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            debug!("Character mode");
            let speech = test_command("MoveStart", mathml, "id-2")?;
            assert_eq!(speech, "move to start of math; open paren");
            let speech = test_command("MoveNext", mathml, "id-4")?;
            // I'm not keen on the use of numerator/denominator here, but character mode turns off intent
            assert_eq!(speech, "move right; in numerator; n");
            let speech = test_command("MoveNext", mathml, "id-5")?;
            assert_eq!(speech, "move right; in denominator; k");
            debug!("before zoom out");
            let speech = test_command("ZoomOut", mathml, "id-3")?;
            assert_eq!(speech, "zoom out; out of denominator; n over k");
            // let speech = test_command("ZoomOut", mathml, "id-1")?;
            // assert_eq!(speech, "zoom out; open paren n over k, close paren");

            set_preference("NavMode", "Simple")?;
            debug!("Simple mode");
            let speech = test_command("ZoomIn", mathml, "id-4")?;
            assert_eq!(speech, "zoom in; in part 1; n");
            let speech = test_command("MoveNext", mathml, "id-5")?;
            assert_eq!(speech, "move right; in part 2; k");
            let speech = test_command("MoveNext", mathml, "id-5")?;
            assert_eq!(speech, "cannot move right; end of math");
            let speech = test_command_at("ZoomOut", mathml, "id-1", 0)?;
            assert_eq!(speech, "zoom out; out of part 2; n choose k");

            set_preference("NavMode", "Enhanced")?;
            debug!("Enhanced mode");
            let speech = test_command("ZoomIn", mathml, "id-4")?;
            assert_eq!(speech, "zoom in; in part 1; n");
            let speech = test_command("MoveNext", mathml, "id-5")?;
            assert_eq!(speech, "move right; in part 2; k");
            let speech = test_command("MoveNext", mathml, "id-5")?;
            assert_eq!(speech, "cannot move right; end of math");
            let speech = test_command_at("ZoomOut", mathml, "id-1", 0)?;
            assert_eq!(speech, "zoom out; out of part 2; n choose k");

            return Ok( () );
        });
    }

    #[test]
    fn matrix_literal_intent() -> Result<()> {
        let mathml_str = r#"<math display='block' id='id-0'>
            <mrow intent='$m' id='id-1'>
                <mo id='id-2'>(</mo>
                <mtable arg='m' intent='_diagonal:prefix(1,2,3)' id='id-3'>
                <mtr id='id-4'>
                    <mtd id='id-5'><mn id='id-6'>1</mn></mtd>
                    <mtd id='id-7'><mn id='id-8'>0</mn></mtd>
                    <mtd id='id-9'><mn id='id-10'>0</mn></mtd>
                </mtr>
                <mtr id='id-11'>
                    <mtd id='id-12'><mn id='id-13'>0</mn></mtd>
                    <mtd id='id-14'><mn id='id-15'>2</mn></mtd>
                    <mtd id='id-16'><mn id='id-17'>0</mn></mtd>
                </mtr>
                <mtr id='id-18'>
                    <mtd id='id-19'><mn id='id-20'>0</mn></mtd>
                    <mtd id='id-21'><mn id='id-22'>0</mn></mtd>
                    <mtd id='id-23'><mn id='id-24'>3</mn></mtd>
                </mtr>
                </mtable>
                <mo id='id-25'>)</mo>
            </mrow>
        </math>"#;
        init_default_prefs(mathml_str, "Simple")?;
        return MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            let speech = test_command_at("ZoomIn", mathml, "id-3", 1)?;
            assert_eq!(speech, "zoom in; 1");
            let speech = test_command_at("MoveNext", mathml, "id-3", 2)?;
            assert_eq!(speech, "move right; 2");
            let speech = test_command_at("MoveNext", mathml, "id-3", 3)?;
            assert_eq!(speech, "move right; 3");
            let speech = test_command_at("MoveNext", mathml, "id-3", 3)?;
            assert_eq!(speech, "cannot move right; end of math");
            let speech = test_command_at("ZoomOut", mathml, "id-3", 0)?;
            assert_eq!(speech, "zoom out; diagonal 1 2 3");

            return Ok( () );
        });
    }

    #[test]
    fn absolute_value() -> Result<()> {
        let mathml_str = "<math id='math'>
                <mrow id='expr'>
                    <mn id='2'>2</mn>
                    <mrow id='abs'>
                        <mo id='start'>|</mo>
                        <mi id='x'>x</mi>
                        <mo id='end'>|</mo>
                    </mrow>
                </mrow>
            </math>";
        init_default_prefs(mathml_str, "Enhanced")?;
        set_preference("SpeechStyle", "ClearSpeak")?;
        return MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            let speech = test_command("ZoomIn", mathml, "2")?;
            assert_eq!(speech, "zoom in; 2");
            let speech = test_command("MoveNext", mathml, "abs")?;
            assert_eq!(speech, "move right; the absolute value of x");
            let speech = test_command("ZoomIn", mathml, "x")?;
            assert_eq!(speech, "zoom in; in the absolute value; x");
            let speech = test_command("MoveNext", mathml, "x")?;
            assert_eq!(speech, "cannot move right; end of math");
            set_preference("NavMode", "Character")?;
            let speech = test_command("MoveNext", mathml, "end")?;
            assert_eq!(speech, "move right; vertical line");
            let speech = test_command("MoveLineStart", mathml, "2")?;
            assert_eq!(speech, "move to start of line; 2");
            let speech = test_command("MoveNext", mathml, "start")?;
            assert_eq!(speech, "move right; vertical line");
            return Ok( () );
        });
    }

    #[test]
    fn read_and_describe_fraction() -> Result<()> {
        let mathml_str = "<math id='math'>
            <mrow id='mrow'>
                <mfrac id='frac'>
                    <mrow id='numerator'><mi>b</mi><mo>+</mo><mn>1</mn></mrow>
                <mn id='denom'>3</mn>
                </mfrac>
                <mo id='minus'>-</mo>
                <mn id='3'>3</mn>
            </mrow>
        </math>";
        init_default_prefs(mathml_str, "Enhanced")?;
        set_preference("SpeechStyle", "SimpleSpeak")?;
        return MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            test_command("ZoomIn", mathml, "frac")?;
            let speech = test_command("ReadCurrent", mathml, "frac")?;
            assert_eq!(speech, "read current; fraction, b plus 1, over 3, end fraction");
            let speech = test_command("DescribeCurrent", mathml, "frac")?;
            assert_eq!(speech, "describe current; fraction");
            return Ok( () );
        });
    }

    #[test]
    fn describe_nested_fraction_ru() -> Result<()> {
        // Navigation should retain the Russian expression cue for a fraction inside a square root.
        let mathml_str = "<math id='math'>
            <mfrac id='frac'>
                <mrow id='num'>
                    <mi id='x1'>x</mi>
                    <mo id='plus'>+</mo>
                    <msqrt id='sqrt'>
                        <mfrac id='inner-frac'>
                            <mn id='one'>1</mn>
                            <mi id='y1'>y</mi>
                        </mfrac>
                    </msqrt>
                </mrow>
                <mrow id='den'>
                    <mi id='x2'>x</mi>
                    <mo id='minus'>-</mo>
                    <mi id='y2'>y</mi>
                </mrow>
            </mfrac>
        </math>";
        init_prefs(mathml_str, "Enhanced", "ru")?;
        return MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            let speech = test_command("ZoomIn", mathml, "")?;
            assert_eq!("переход внутрь; в числитель; икс плюс, квадратный корень из выражения 1 разделить на игрек, конец корня", speech);
            let speech = test_command("DescribeCurrent", mathml, "")?;
            assert_eq!("описать текущее; икс плюс; квадратный корень из выражения 1 разделить на игрек", speech);
            return Ok( () );
        });
    }


    #[test]
    fn read_and_describe_mrow() -> Result<()> {
        let mathml_str = "<math id='math'>
            <mrow id='mrow'>
                <mn>1</mn><mo>+</mo>
                <mn>2</mn><mo>+</mo>
                <mn>3</mn><mo>+</mo>
                <mn>4</mn><mo>+</mo>
                <mn>5</mn><mo>+</mo>
                <mn>6</mn><mo>+</mo>
                <mn>7</mn>
            </mrow>
        </math>";
        init_default_prefs(mathml_str, "Enhanced")?;
        set_preference("SpeechStyle", "SimpleSpeak")?;
        return MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            let speech = test_command("ZoomOutAll", mathml, "mrow")?;
            assert_eq!(speech, "zoomed out all of the way; 1 plus 2 plus 3 plus 4 plus 5 plus 6 plus 7");
            let speech = test_command("ReadCurrent", mathml, "mrow")?;
            assert_eq!(speech, "read current; 1 plus 2 plus 3 plus 4 plus 5 plus 6 plus 7");
            let speech = test_command("DescribeCurrent", mathml, "mrow")?;
            assert_eq!(speech, "describe current; 1 plus 2 plus 3 and so on");
            return Ok( () );
        });
    }


    #[test]
    fn read_next_invisible_char() -> Result<()> {
        let mathml_str = "<math id='id-0'>
            <mrow id='id-1'>
                <mi id='id-2'>x</mi>
                <mo id='id-3'>&#x2062;</mo>
                <mi id='id-4'>y</mi>
            </mrow>
            </math>";
        init_default_prefs(mathml_str, "Simple")?;
        set_preference("SpeechStyle", "SimpleSpeak")?;
        return MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            let speech = test_command("ZoomIn", mathml, "id-2")?;
            assert_eq!(speech, "zoom in; x");
            let speech = test_command("ToggleZoomLockUp", mathml, "id-2")?;
            assert_eq!(speech, "enhanced mode; x");
            let speech = test_command("ReadNext", mathml, "id-2")?;
            assert_eq!(speech, "read right; y");
            return Ok( () );
        });
    }

    
    #[test]
    fn basic_language_test() -> Result<()> {
        // this is basically a sanity check that all the language's navigation.yaml files are at least syntactically correct
        // FIX: should look through the Languages dir and figure this is out
        let mathml_str = "<math id='math'>
                <mrow id='contents'>
                    <mrow id='lhs'>
                        <mrow id='term'>
                            <mn id='2'>2</mn>
                            <mo id='invisible-times'>&#x2062;</mo>
                            <msup id='msup'>
                                <mi id='x'>x</mi>
                                <mn id='3'>3</mn>
                            </msup>
                        </mrow>
                        <mo id='plus'>+</mo>
                        <mn id='1'>1</mn>
                    </mrow>
                <mo id='id-11'>=</mo>
                <mi id='id-12'>y</mi>
                </mrow>
            </math>";
        
        set_rules_dir(super::super::abs_rules_dir_path())?;
        for lang in get_supported_languages().unwrap_or_default() {
            test_language(&lang, mathml_str)?;
        }
        return Ok( () );

        fn test_language(lang: &str, mathml_str: &str) -> Result<()> {
            init_default_prefs(mathml_str, "Enhanced")?;
            set_preference("Language", lang)?;

            set_preference("NavMode", "Enhanced")?;
            MATHML_INSTANCE.with(|package_instance| -> Result<()> {
                let package_instance = package_instance.borrow();
                let mathml = get_element(&package_instance);
                test_command("ZoomInAll", mathml, "2")?;
                test_command("MoveNext", mathml, "msup")?;
                test_command("MoveNext", mathml, "plus")?;
                test_command("MovePrevious", mathml, "term")?;
                test_command("MovePrevious", mathml, "term")?;
                test_command("ZoomOutAll", mathml, "contents")?;
                return Ok( () );
            })?;

            set_preference("NavMode", "Simple")?;
            MATHML_INSTANCE.with(|package_instance: &RefCell<Package>| -> Result<()> {
                let package_instance = package_instance.borrow();
                let mathml = get_element(&package_instance);
                test_command("ZoomInAll", mathml, "2")?;
                test_command("MoveNext", mathml, "msup")?;
                test_command("MoveNext", mathml, "plus")?;
                test_command("MovePrevious", mathml, "msup")?;
                test_command("MovePrevious", mathml, "2")?;
                test_command("MovePrevious", mathml, "2")?;
                test_command("ZoomOutAll", mathml, "contents")?;
                return Ok( () );
            })?;

            set_preference("NavMode", "Character")?;
            MATHML_INSTANCE.with(|package_instance| -> Result<()> {
                let package_instance = package_instance.borrow();
                let mathml = get_element(&package_instance);
                test_command("ZoomIn", mathml, "2")?;
                test_command("MoveNext", mathml, "x")?;
                test_command("MoveNext", mathml, "3")?;
                test_command("MoveNext", mathml, "plus")?;
                test_command("MovePrevious", mathml, "3")?;
                test_command("MovePrevious", mathml, "x")?;
                test_command("MovePrevious", mathml, "2")?;
                test_command("MovePrevious", mathml, "2")?;
                return Ok( () );
            })?;
            
            // simple sanity check that "overview.yaml" doesn't have a syntax error
            set_preference("Overview", "True")?;
            set_preference("NavMode", "Character")?;
            MATHML_INSTANCE.with(|package_instance| -> Result<()> {
                let package_instance = package_instance.borrow();
                let mathml = get_element(&package_instance);
                test_command("ZoomIn", mathml, "2")?;
                return Ok( () );
            })?;
            return Ok( () );
        }
    }

    /// ToggleSpeakMode must switch back on the second press (issue #531)
    #[test]
    fn toggle_speak_mode() -> Result<()> {
        let mathml_str = "<math id='math'><mfrac id='frac'>
                <mrow id='num'><mi id='x'>x</mi><mo id='plus'>+</mo><mn id='one'>1</mn></mrow>
                <mrow id='den'><mi id='y'>y</mi><mo id='minus'>-</mo><mn id='two'>2</mn></mrow>
            </mfrac></math>";
        init_default_prefs(mathml_str, "Enhanced")?;
        return MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            assert!(test_command("ToggleSpeakMode", mathml, "math")?.starts_with("overview of expression after move"));
            assert!(test_command("ToggleSpeakMode", mathml, "math")?.starts_with("speak expression after move"));
            test_command("ZoomIn", mathml, "num")?;
            assert!(test_command("ToggleSpeakMode", mathml, "num")?.starts_with("overview of expression after move"));
            assert!(test_command("ToggleSpeakMode", mathml, "num")?.starts_with("speak expression after move"));
            return Ok( () );
        });
    }

    // --- intent on <math> (keeps a math wrapper; leaf nav matches intent-on-mrow) ---

    // used to panic (EdgeNode) on MoveNext/MovePrevious when the intent tree root was not "math"
    #[test]
    fn intent_on_math_arguments() -> Result<()> {
        let mathml_str = "<math id='math' intent='wibble($x,$y)'>
                <mi id='x' arg='x'>x</mi><mo id='plus'>+</mo><mi id='y' arg='y'>y</mi>
            </math>";
        init_default_prefs(mathml_str, "Enhanced")?;
        set_preference("AutoZoomOut", "False")?;
        return MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            test_command("ZoomIn", mathml, "x")?;
            test_command("MoveNext", mathml, "y")?;
            test_command("MovePrevious", mathml, "x")?;
            test_command_at("ZoomOut", mathml, "math", 1)?;
            return Ok(());
        });
    }

    // Leaf navigation should match whether intent is on <math> or on a child <mrow>.
    #[test]
    fn intent_on_math_same_as_on_mrow() -> Result<()> {
        let on_math = "<math id='math' intent='wibble($x,$y)'>
                <mi id='x' arg='x'>a</mi><mo>+</mo><mi id='y' arg='y'>b</mi>
            </math>";
        let on_mrow = "<math id='math'>
                <mrow id='row' intent='wibble($x,$y)'>
                    <mi id='x' arg='x'>a</mi><mo>+</mo><mi id='y' arg='y'>b</mi>
                </mrow>
            </math>";
        let run = |mathml_str: &str| -> Result<Vec<String>> {
            init_default_prefs(mathml_str, "Enhanced")?;
            set_preference("AutoZoomOut", "False")?;
            return MATHML_INSTANCE.with(|package_instance| {
                let package_instance = package_instance.borrow();
                let mathml = get_element(&package_instance);
                let commands = ["ZoomIn", "MoveNext", "MoveNext", "MovePrevious", "ZoomInAll", "MoveNext", "MoveNext"];
                let mut ids = Vec::with_capacity(commands.len());
                for command in commands {
                    test_command(command, mathml, "")?;
                    ids.push(get_navigation_mathml_id()?.0);
                }
                return Ok(ids);
            });
        };
        assert_eq!(run(on_mrow)?, run(on_math)?);
        return Ok(());
    }

    // used to say nothing / fail to enter the postfix argument from a math-level intent
    #[test]
    fn intent_on_math_postfix() -> Result<()> {
        let mathml_str = "<math id='math' intent='_positivo:postfix($n)'>
                <mo id='plus'>+</mo><mn id='n' arg='n'>7</mn>
            </math>";
        init_default_prefs(mathml_str, "Enhanced")?;
        set_preference("AutoZoomOut", "False")?;
        return MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            test_command("ZoomIn", mathml, "n")?;
            test_command("MoveNext", mathml, "n")?; // at edge -- cannot move right
            test_command_at("ZoomOut", mathml, "math", 1)?;
            return Ok(());
        });
    }

    /// Everything is silent except the "6" that only Character mode sees (`intent="_-"` drops it in the other modes).
    /// When every place a command goes says nothing, the command doesn't move, and it says what it says when it can't be done.
    #[test]
    fn navigate_all_silent() -> Result<()> {
        let mathml_str = "<math id='math'><mi id='d' intent=':silent'>D</mi><mo id='open' intent=':silent'>(</mo>                <mrow id='inner' intent='_-'><mn id='six'>6</mn></mrow><mo id='close' intent=':silent'>)</mo></math>";
        for mode in ["Enhanced", "Simple"] {
            init_default_prefs(mathml_str, mode)?;
            MATHML_INSTANCE.with(|package_instance| {
                let package_instance = package_instance.borrow();
                let mathml = get_element(&package_instance);
                assert_eq!("zoomed in all of the way", test_command("ZoomIn", mathml, "math")?, "{mode}");
                assert_eq!("cannot move right; end of math", test_command("MoveNext", mathml, "math")?, "{mode}");
                return Ok::<(), Error>( () );
            })?;
        }
        init_default_prefs(mathml_str, "Character")?;
        // As an app would, speak it first (Character mode says "D" if navigation comes first -- a separate problem)
        crate::interface::get_spoken_text()?;
        return MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            assert_eq!("zoom in; 6", test_command("ZoomIn", mathml, "six")?);
            assert_eq!("cannot move right; end of math", test_command("MoveNext", mathml, "six")?);
            assert_eq!("cannot move left; start of math", test_command("MovePrevious", mathml, "six")?);
            // the moves that didn't happen aren't remembered: going back undoes the zoom in
            test_command("MoveLastLocation", mathml, "math")?;
            return Ok( () );
        });
    }

    /// msubsup becomes a power of a subscripted base in the intent tree: that base is not in the MathML.
    /// Switching to Character mode while on it must not fail (issue #444).
    #[test]
    fn switch_to_character_mode_on_inferred_node() -> Result<()> {
        let mathml_str = "<math id='math'><msubsup id='msubsup'><mi id='v'>v</mi><mn id='zero'>0</mn><mi id='x'>x</mi></msubsup></math>";
        init_default_prefs(mathml_str, "Enhanced")?;
        MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            test_command_at("ZoomIn", mathml, "msubsup", 1)?;
            test_command_at("ToggleZoomLockUp", mathml, "msubsup", 1)?;
            test_command("ZoomIn", mathml, "v")?;
            test_command("ZoomOutAll", mathml, "msubsup")?;

            // other commands start at the nearest node that is in the MathML (msubsup) too
            test_command("ToggleZoomLockDown", mathml, "msubsup")?;  // back to Enhanced
            test_command_at("ZoomIn", mathml, "msubsup", 1)?;
            test_command_at("ToggleZoomLockUp", mathml, "msubsup", 1)?;
            test_command("ZoomOut", mathml, "msubsup")?;
            return Ok::<(), Error>( () );
        })?;
        return Ok( () );
    }

    /// Zooming in goes past what says nothing to the next thing that says something; the silent parentheses around x
    /// are at the edges of the math, so moving left or right can't be done.
    #[test]
    fn navigate_past_silent() -> Result<()> {
        let mathml_str = "<math id='math'><mi id='d' intent=':silent'>D</mi><mo id='open' intent=':silent'>(</mo>                <mi id='x'>x</mi><mo id='close' intent=':silent'>)</mo></math>";
        init_default_prefs(mathml_str, "Enhanced")?;
        return MATHML_INSTANCE.with(|package_instance| {
            let package_instance = package_instance.borrow();
            let mathml = get_element(&package_instance);
            // skips "D" and the (added) function application, and lands on "(x)" (an added mrow)
            assert_eq!("zoom in; x", test_command("ZoomIn", mathml, "")?);
            assert_eq!("zoom in; x", test_command("ZoomIn", mathml, "x")?);
            assert_eq!("cannot move right; end of math", test_command("MoveNext", mathml, "x")?);
            assert_eq!("cannot move left; start of math", test_command("MovePrevious", mathml, "x")?);
            return Ok( () );
        });
    }
}
