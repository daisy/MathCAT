# MathCAT: Math Capable Assistive Technology

<img src="logo-inline.png" style="height: 5.25em; vertical-align: -0.13em; margin-right: -0.25em;" alt="Logo for MathCAT. a brown cat sits upright. Its tail swoops down to form the capital letter C in the word MathCAT.">

## Information for AT and Other Library Users

When using MathCAT, the general ordering of calls is:

1. The location of the MathCAT `Rules` directory is set via `SetRulesDir`.
2. Whatever preferences the AT needs to set, it is done with calls to `SetPreference`. Typically the `Language` and `TTS` engine to use (if any -- strongly recommended) are given.
3. The MathML is sent over via `SetMathML`.
4. AT calls to get the speech `GetSpokenText` and calls `GetBraille` to get the (Unicode) braille. If the id of a node is given, then the corresponding braille cells will be highlighted.

Navigation can be done via calls to either:

* `DoNavigateKeyPress` (takes key events as input)
* `DoNavigateCommand` (takes the commands the key events internally map to)

Both return a string to speak.
To highlight the current navigation node, 'id's are used. If they weren't already present,
`SetMathML` returns a string representing MathML that contains 'id's for any node that doesn't already
have an 'id' set. To highlight the current node, call `GetNavigationHighlightIds`. It returns the 'id's of the
elements to highlight and the character to highlight in them (see below). You can get the current node with

* `GetNavigationMathMLId`
* `GetNavigationMathML` -- returns a string representing the MathML for the selected node

Note: a second integer, an offset, is returned by both of these calls. It is usually '0'. It is not '0' in two cases:

* For a leaf node, it can be the character in the leaf (starting at 1). This is used when navigating by character in
  multi-symbol leaf nodes such as "sin" and "1234".
* Navigation can be on a node that intent made, one that is not in the MathML. For example, `v₀²` (an `msubsup`) is
  the power of `v₀`: navigation can be on `v₀`, but there is no element for it in the MathML.
  A node that intent made has the `id` of the MathML element it came from (here, the `msubsup`), and the offset (1, 2, ...)
  tells it apart from that element. If the element is not a leaf, a non-zero offset always means a node that intent made.
  The id is always that of an element in the MathML, so a caller that ignores the offset highlights the element the node came from.
  (When an intent on a leaf has arguments, e.g., `<mi intent='f(a, b)'>`, the offset of `a` or `b` is not a character in the leaf.)

`GetNavigationMathML` returns the intent tree's node for a node that intent made. It has a `data-id-offset` attribute with the offset.

`GetNavigationHighlightIds` returns a list of 'id's and a character (starting at 1, or 0 to highlight all of the elements):

* Usually, the navigation node is a MathML element, and the list has just its `id`.
  When navigating by character in a leaf, the character is also returned.
* A node that intent made is not displayed, so there is nothing that is just it to highlight. What is displayed are the MathML
  elements in it, and the list has their `id`s, in document order. For `v₀` in `v₀²`, they are the `v` and the `0`,
  so the `²` is not highlighted. These elements might not be next to each other (e.g., if the intent changes the order of
  its arguments). If nothing in the node is displayed (e.g., the literal `first` in `intent='f($a, first)'`),
  the list has the `id` of the element it came from.
  Navigation can't move by character in a node that intent made, so the character is always 0 for one.

Unlike the offset from `GetNavigationMathMLId`, the character is never anything but a character, so callers don't need
to know whether intent made the navigation node.

It is also possible to find out what preferences are currently set by calling `GetPreference`.

All functions return a potential error code.

Note: MathCAT does a lot of work to clean up bad MathML. In particular, numbers with commas and periods are often split into pieces by MathML generators. MathCAT tries to put them back together, but to do that, it needs to know the locale's format for block separators and decimal separators. For example, in the US, "1,234.0" is a valid number, but in Europe, it is not a number because the `,` is a decimal separator. The locale is based on the country the document was authored for, not the language being used to speak the math. The two preferences that control what a legal number looks like are `BlockSeparators` and `DecimalSeparators`. Callers should set these values when they are known. They default to the US style of numbers. A third preference, `DigitGrouping`, controls which groups of digits are accepted in addition to groups of three: `Auto` (the default: based on the language), `3` (nothing else), `Indian` (12,34,567), or `4` (1,2345,6789). Set it to `Indian` for readers in India whose language is not set to one that includes the country (e.g., `en` rather than `en-IN`).

## Installing rules on disk

For a native build without `include-zip`, extract `Rules.zip` or `Rules-minimized.zip` once
into a clean location. Pass the resulting `Rules` directory to `SetRulesDir`. Check that
`Languages/en/unicode.yaml` is present inside it. MathCAT reads the YAML directly, so
the installed directory can be read-only. The minimized download has the same layout
with compact YAML. Use the standard download if you plan to edit rules.

Older downloads contained separate ZIPs for each language and braille code. Save any local
edits before upgrading. Install the new package in a fresh directory, then reapply your
edits. If you have to keep the older rules, extract every inner ZIP into its own containing
directory and remove the inner archives after verifying the extracted files.

## Rust Users

MathCAT is written in Rust, so all you need to do is build MathCAT and in your project's Cargo.toml file add something like

```toml
[dependencies.MathCAT]
mathcat = 0.8.0    # check for what the latest version is and use that
```

The exact function signatures are (with comments):

```rust
/// Set the Rules directory
/// IMPORTANT: this should be the very first call to MathCAT unless the environment var MathCATRulesDir is set
pub fn set_rules_dir(dir: String) -> Result<()>

/// Returns the version number (from Cargo.toml) of the build
pub fn get_version() -> String

/// This will override any previous MathML that was set.
/// This returns canonical MathML with 'id's set on any node that doesn't have an id.
/// The ids can be used for sync highlighting if the `Bookmark` API preference is true.
pub fn set_mathml(mathml_str: String) -> Result<String>

/// Get the spoken text of the MathML that was set.
/// The speech takes into account any AT or user preferences.
pub fn get_spoken_text() -> Result<String>

/// Get the spoken text for an overview of the MathML that was set.
/// The speech takes into account any AT or user preferences.
/// Note: this implementation for is currently minimal and should not be used.
pub fn get_overview_text() -> Result<String>

/// Get the value of the named preference.
/// None is returned if `name` is not a known preference.
pub fn get_preference(name: impl AsRef<str>) -> Result<String>

/// Set a MathCAT preference. The preference name should be a known preference name.
/// The value should either be a string or a number (depending upon the preference being set)
/// The list of known user preferences is in the MathCAT user documentation.
/// Here are common preferences set by programs (not settable by the user):
/// * TTS -- SSML, SAPI5, None
///      Use SSML with any speech engine that accepts it: the IPA for a pronunciation is only in the SSML output.
///      Windows SAPI5 voices also accept SSML if the program puts the speech inside of a `<speak>` element.
/// * Pitch -- percentage change from the voice's pitch (default 0: no change)
/// * Rate -- words per minute (should match current speech rate).
///       There is a separate "MathRate" that is user settable that causes a relative percentage change from this rate.
/// * Volume -- default 100
/// * Voice -- set a voice to use (not implemented)
/// * Gender -- set pick any voice of the given gender (not implemented)
/// * Bookmark -- set to `true` if a `mark`/`bookmark` should be part of the returned speech (used for sync highlighting)
/// * CheckRuleFiles -- check to see if the rules files have changed since the last call. Values are "All", "Prefs"  (default) (only the system and user prefs.yaml files), and "None". There is about a 40% speedup changing from "All" to "None" and about a 10% speedup changing from "Prefs" to "None". 
///
/// These are use to control speech and pitch changes for capital letters:
/// * CapitalLetters_UseWord -- say "cap" (or whatever is appropriate for the language) [default: true]
/// * CapitalLetters_Pitch -- percentage change in pitch around a capital letter, e.g. 30 raises it 30% (default 0: no change)
/// * CapitalLetters_Beep -- generates a fake SSML audio take with audio src='beep.mp4' -- used as a flag to beep in NVDA
///
/// * IntentErrorRecovery -- determines what should happen if the MathML contains illegal `intent` values. Options are a "Error" and "IgnoreIntent" (default)
///
/// Important: both the preference name and value are case-sensitive
/// 
/// This function can be called multiple times to set different values.
/// The values are persistent and extend beyond calls to [`set_mathml`].
/// A value can be overwritten by calling this function again with a different value.
/// 
/// FIX: Some preferences are both API and user preferences and something such as '!name' should be used for overrides. Not implemented yet.
pub fn set_preference(name: impl AsRef<str>, value: impl AsRef<str>) -> Result<()>

/// Given a key code along with the modifier keys, the current node is moved accordingly (or value reported in some cases).
/// `key` is the [keycode](https://developer.mozilla.org/en-US/docs/Web/API/KeyboardEvent/keyCode#constants_for_keycode_value) for the key (in JavaScript, `ev.key_code`)
/// The spoken text for the new current node is returned.
pub fn do_navigate_keypress(key: usize, shift_key: bool, control_key: bool, alt_key: bool, meta_key: bool) -> Result<String>

/// Given a navigation command, the current node is moved accordingly.
/// This is a higher level interface than `do_navigate_keypress` for applications that want to interpret the keys themselves.
/// The valid commands are:
/// * Standard move commands:
/// `MovePrevious`, `MoveNext`, `MoveStart`, `MoveEnd`, `MoveLineStart`, `MoveLineEnd`
/// * Movement in a table or elementary math:
/// `MoveCellPrevious`, `MoveCellNext`, `MoveCellUp`, `MoveCellDown`, `MoveColumnStart`, `MoveColumnEnd`
/// * Moving into children or out to parents:
/// `ZoomIn`, `ZoomOut`, `ZoomOutAll`, `ZoomInAll`
/// * Undo the last movement command:
/// `MoveLastLocation`
/// * Read commands (standard speech):
/// `ReadPrevious`, `ReadNext`, `ReadCurrent`, `ReadCellCurrent`, `ReadStart`, `ReadEnd`, `ReadLineStart`, `ReadLineEnd`
/// * Describe commands (overview):
/// `DescribePrevious`, `DescribeNext`, `DescribeCurrent`
/// * Location information:
/// `WhereAmI`, `WhereAmIAll`
/// * Change navigation modes (circle up/down):
///  `ToggleZoomLockUp`, `ToggleZoomLockDown`
/// * Speak the current navigation mode
/// `ToggleSpeakMode`
/// 
/// There are 10 place markers that can be set/read/described or moved to.
/// * Setting:
/// `SetPlacemarker0`, `SetPlacemarker1`, `SetPlacemarker2`, `SetPlacemarker3`, `SetPlacemarker4`, `SetPlacemarker5`, `SetPlacemarker6`, `SetPlacemarker7`, `SetPlacemarker8`, `SetPlacemarker9`
/// * Reading:
/// `Read0`, `Read1`, `Read2`, `Read3`, `Read4`, `Read5`, `Read6`, `Read7`, `Read8`, `Read9`
/// * Describing:
/// `Describe0`, `Describe1`, `Describe2`, `Describe3`, `Describe4`, `Describe5`, `Describe6`, `Describe7`, `Describe8`, `Describe9`
/// * Moving:
/// `MoveTo0`, `MoveTo1`, `MoveTo2`, `MoveTo3`, `MoveTo4`, `MoveTo5`, `MoveTo6`, `MoveTo7`, `MoveTo8`, `MoveTo9`
/// 
/// When done with Navigation, call with `Exit`
pub fn do_navigate_command(command: impl AsRef<str>) -> Result<String>

/// Return the MathML associated with the current (navigation) node and the offset (see `get_navigation_mathml_id`).
/// If intent made the node, it isn't in the MathML: the intent node is returned (with a `data-id-offset` attribute).
pub fn get_navigation_mathml() -> Result<(String, usize)>

/// Return the `id` and `offset` associated with the current (navigation) node.
/// The offset is usually 0. For a leaf, it can be the character in the leaf (starting at 1).
/// A node that intent made (one that is not in the MathML) has the `id` of the MathML element it came from, and
/// the offset (1, 2, ...) tells it apart from that element.
pub fn get_navigation_mathml_id() -> Result<(String, usize)>

/// Return the ids of the MathML elements to highlight for the current (navigation) node, and the character to highlight.
/// The character (starting at 1) is only given when there is one id and it is a leaf: 0 means all of the elements.
/// The navigation node is usually a MathML element, and then its id is returned.
/// A node that intent made (e.g., `v₀` in `v₀²`) is not displayed: the MathML elements in it are returned (`v` and `0`),
/// in document order. If there are none (e.g., a literal in an intent), the id of the element it came from is returned.
/// Unless intent made the navigation node, this is the same as `get_navigation_mathml_id` with the id in a list
/// (always when its offset is 0; for a non-zero offset, the node is a character in a leaf or a node that intent made).
pub fn get_navigation_highlight_ids() -> Result<(Vec<String>, usize)>

/// Convert the returned error from set_mathml, etc., to a useful string for display
pub fn errors_to_string(e:&Error) -> String
```

## Python Users

You can build your own Python interface, or use the one that is built with the related project [MathCATForPython](https://github.com/NSoiffer/MathCATForPython). This uses the Rust package pyo3.

The Python interface is basically the same as the Rust interface. The Python interface uses CamelCase rather than Rust's snake_case. For example, `set_rules_dir` is `SetRulesDir` in the Python interface. When calling a function, it should be wrapped in

```python
try:
    ...
except Exception as e:
    ...  # log the error 'e'
```

## Web Users

I built a web assembly version. Has a few compromises and requires some hand tweaks during the build process. Those need to be automated. It can be found at [MathCatDemo](https://github.com/NSoiffer/MathCATDemo). This builds a web page for demo purposes, so it is not a pure build for the Web. Nonetheless, it does demonstrate how that can be done.

## C/C++ Users

There is a C/C++ interface. It can be found at the related project [MathCatForC](https://github.com/NSoiffer/MathCATForC). Rust and C have separate memory managers, and so the interface is a little clunky because the memory needs to be free'd. That can be hidden by wrapping the calls in a small function as demonstrated by `SetMathCatPreference` in the [sample code](https://github.com/NSoiffer/MathCATForC/blob/main/c-example/test.cpp). Otherwise, it is easy to use. If someone knows a better way to deal with the memory issues, please let me know or submit a PR. This is new territory for me as a Rust programmer.