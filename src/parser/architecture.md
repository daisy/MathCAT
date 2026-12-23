# Parser architecture

MathCAT's usual direction is MathML to speech and braille. The parsers go the other way: a notation string in, presentation MathML out. The public entry points are `Braille_to_MathML` and `Braille_to_Expr` in `src/parser/mod.rs`. `set_mathml_from_braille` in `src/interface.rs` parses and then runs the result through `set_mathml`, so canonicalize, speech, and braille all see the same tree as any other MathML.

Four notations are currently registered: UEB, Nemeth, ASCIIMath, and LaTeX. Each one has its own grammar. They do not share productions. All four are PEGs built by the `peg` crate. What they share is the `Expr` AST, the YAML symbol loader, the notation list, and the step limit.

## Shared pieces

All of the parsers share some common parts.

### Registry

`NOTATIONS` is the list of codes. Each entry is a braille code name, a `parse` function, and a function that drops that code's cached symbol table. `clear_symbol_caches` walks the list. Speech calls it when the rules directory or the braille code changes, so a stale table is not reused. Parser support is opt-in with `from-braille-ueb`, `from-braille-nemeth`, `from-braille-asciimath`, or `from-braille-latex`; `from-braille` enables all four. None are enabled by default. `build.rs` warns if these features do not match the parser modules in this directory.

Adding a notation is three steps, listed at the top of `mod.rs`: a parser module, a symbol table that reads that code's `unicode.yaml` through `symbols::collect_templates`, and one registry entry.

### `Expr`

`src/parser/expr.rs` is the presentation tree every parser builds. Leaves are numbers, identifiers, operators, and text. Structure covers rows, groups, scripts, fractions, roots, fences, tables, over/under scripts, prescripts, and `menclose`. `Expr::Missing` is the "not typed yet" slot and becomes `<mtext>&#xFFFD;</mtext>` (U+FFFD, the replacement character). An unclosed fence stores `close: None` and does not invent a closer. `Expr::Intent` puts an `intent` attribute on what it holds: on its element when it writes one element, and otherwise on an `mrow` around it. LaTeX uses it for `:unit` and `:chemical-equation`. An `mmultiscripts` with no prescripts has no `<mprescripts/>`.

`Expr::row` flattens a one-item list, folds a degree sign after a number into a superscript, folds a doubled tilde, and joins juxtaposed letter rows. Those folds exist so canonicalize does not merge `45°` into ℃/℉ or split a letter run that the braille treated as one word. LaTeX builds rows with `Expr::Row` directly when it must not apply those folds (a German degree sign stays an operator).

`to_mathml` wraps the tree in tags. A braille space becomes `<mo>&#xA0;</mo>` unless it is the automatic space the forward rules insert around a comparison operator. Non-ASCII characters are written as numeric character references so tests stay stable.

### Symbol tables

`src/parser/symbols.rs` reads the standard speech/braille unicode YAML files into `(print character, template)` pairs so that the mapping is reversed. Single-character keys contribute every translated string. Ranged alphabets (`translate('.', '…', 'a-z')`) are expanded with a digit cell and a letter cell. UEB uses the literary digit cells (1 is ⠁). Nemeth uses the lower digit cells (1 is ⠂). The letter cell is the same in both (a is ⠁).

Templates contain flag letters that are not part of the braille or the typed name. `𝐖` and `𝐰` are word-boundary markers. UEB and Nemeth also use `L`, `N`, `C`, and similar indicators. Each symbol module expands or strips those flags itself. The shared loader only collects the raw strings.

Tables are cached in a thread-local `RefCell`. A failed load stays cached so a missing file is not reread on every character. Lookup is longest match. Nemeth and UEB look up each start of the input in a hash map, longest first, and give back the matched braille as a slice of the input and the print as a shared `Rc<str>`, so a lookup copies nothing. ASCIIMath and LaTeX walk a trie to the longest key that is a complete token.

On an include-zip build the rules live in `rules.zip`, with each braille code inside `Rules/Braille/<Code>/<Code>.zip`. `read_to_string_shim` opens that archive on the first read. Parser tests call it before anything else has touched the zip, so the index has to be built there.

### Incomplete input

A parse does not fail because the user stopped typing. A missing argument, an unclosed fence, an unclosed fraction, or an unclosed radical stays in the tree. What "missing" looks like differs by code. UEB and Nemeth use `Expr::Missing` (U+FFFD) when a required item was announced and not typed. LaTeX uses an empty row for a slot that was never started (`\frac` is an empty fraction; `2^` is a superscript with an empty exponent). ASCIIMath uses `Expr::Missing` for a missing script or argument and leaves a fence open when the closer was not typed.

### Time and the step limit

A PEG tries the choices of a rule in order. When a choice reads a construct and then fails at its end, and the next choice reads the same construct again, the time doubles for each level of nesting. The grammars avoid that in three ways: a choice fails early, on a short lookahead, rather than after reading a construct; UEB's `construct` and `script_group` and Nemeth's `base` remember what they found at each position and `Ctx`; and the LaTeX grammar never goes back over a list it has read.

In case a rule was missed, the input of every grammar is `limit::Limited` (`src/parser/limit.rs`) rather than `str`. It counts the steps of a parse: each time a rule looks at the input is one. A parse may take 20,000 steps per character, and at least 200,000. In the tests, the most any parse took was 4,640 per character. When a parse reaches the limit, nothing matches any more, so it ends quickly, and the parser gives back the whole input as text (`limit::as_text`) and logs a warning. The tries for unfinished input and the recovery from mistakes share one limit. A definition that ASCIIMath reads in the middle of a parse takes its steps from the same limit.

`tests/from_braille_recovery.rs` has a `long_..._is_fast` test for each code. It reads long rows of items, and constructs nested 20 levels deep with and without mistakes. It fails when a parse takes more than a second or reaches the step limit, since 20 levels of doubling is a million times the work.

### The stack

Each level of nesting in the input takes some of the thread's stack, so input nested a few hundred levels deep would overflow it, which ends the process. `Limited` also notes where the stack was when the parse started. A rule that every level of nesting goes through (`stack_room()` in LaTeX's `atom`, `scoped`, and `text_in_braces`, ASCIIMath's `simple`, UEB's `line`, and Nemeth's `piece`; mhchem's `go`) asks `Limited::has_stack` whether the parse has used more than 512KB of the stack. When it has, no steps are left, so the parse ends as it does at the step limit and the input comes back as text. Bytes are counted rather than levels because a level takes more stack in some builds than in others, and some levels (siunitx, which reads its argument with the grammar again) take more than others. 512KB is about 160 levels of `{…}` in LaTeX, and leaves half of the 1MB that the main thread has on Windows to the caller. `deeply_nested_input_is_safe` in `tests/from_braille_recovery.rs` parses input nested 5,000 levels deep on a 1MB stack.

A list that goes on after something such as `\bf` is read as a nested list, so a few hundred `\bf` in a row in LaTeX also come back as text.

### Round trip

A round trip is notation to MathML to notation again. The audit is opt-in:

```text
cargo test --features from-braille --test from_braille_roundtrip -- --nocapture
```

It does not fail the build. It writes `notes/_from_braille_roundtrip.json` with a category for each mismatch. The FromBraille tests (`tests/FromBraille/`, included from `tests/from_braille.rs`) are stricter: both the original MathML and the parsed MathML go through `set_mathml`, then the trees are compared while ignoring presentation-only attributes (`FROM_BRAILLE_IGNORE_ATTRS` in `tests/common/mod.rs`: `mathvariant`, `stretchy`, `accent`, spacing, and the `data-*` bookkeeping). The expected MathML is the MathML of the test with the same name in `tests/braille`. Where braille can't show a difference, it can be an equivalent, with the reason in a comment that starts with `// equivalent:`. It is never the parser's output just because that is what the parser gives. `tests/from_braille_expected.rs` checks this.

Two kinds of mismatch show up for every code.

- **Indicators and spacing are not in the MathML.** Grade-1, numeric, and capital indicators, and the spaces the forward rules insert around operators, are decided again when braille is generated. The regenerated string can be a correct reading of the same MathML and still differ in those cells.
- **Canonicalize rewrites the tree.** Invisible operators (U+2062 versus U+2063), empty slots, and merged digits are applied on the way back. The parser cannot put the original attribute soup back.

U+FFFD, when the parser does emit it, is brailled as that code's omission sign (UEB `⠬`, Nemeth `⠿`, and so on). Codes with no omission sign (LaTeX, ASCIIMath, and Russian's general blank) contribute an empty cell, or nothing in the text codes. See `tests/braille/omission.rs`.

## UEB

`src/parser/ueb.rs` implements the ICEB Guidelines for Technical Material (GTM) and the parts of the Rules of UEB (RUEB) that math needs. The symbol table is `src/parser/ueb_symbols.rs`.

Like the Nemeth parser, it is a PEG built by the `peg` crate, so the order of the choices in a rule matters. It has the same three readings for correct, unfinished, and wrong braille (see [Unfinished or wrong input](#unfinished-or-wrong-input)). Unlike Nemeth, it has a step before the grammar.

### Modes

What a UEB cell means depends on modes, which can begin and end in the middle of any construct. A grammar can't describe that well, so `BrailleCells::new` first goes through the braille and takes out the indicators for words and passages: grade 1 (`⠰⠰`, `⠰⠰⠰`, ended by `⠰⠄`), capitals (`⠠⠠`, `⠠⠠⠠`, ended by `⠠⠄`), and typeforms (RUEB 9: a prefix such as `⠘` for bold, then `⠂` for a word, `⠶` for a passage, or `⠄` for the end). `BrailleCells::mode` gives the modes at each cell that is left. `⠼` also sets grade 1 until a blank, a hyphen, or a dash (GTM 1.2.2).

Indicators for one symbol (`⠰`, `⠠`, and a typeform prefix with `⠆`) stay in the cells. The rule `marks` reads them. The rule `grade1` matches where the next cell has its grade 1 meaning, with a `⠰` or because of the mode.

Some signs contain the cells of an indicator, such as – (`⠠⠤`), ∴ (`⠰⠠⠡`), and É (`⠠⠘⠌⠑`). `BrailleCells::new` skips signs as a whole.

An indicator with nothing to apply to becomes `<mtext>`, and so does any cell that can't be read. A redundant `⠰`, such as one before an operator, is dropped.

### `Ctx`

`Ctx` has the innermost construct in which some cells have another meaning (`near`), the closers that are open (`open`), and which reading this is (`unfinished`, `recover`). The rule `construct` remembers its result for each position and `Ctx`, as `base` does for Nemeth, so that a construct inside a construct isn't read again for each choice.

### Rules that need explaining

- **Scripts.** A script is one item (GTM 7.1): a number, something with its own indicators around it, or else one letter or sign (`script_item`). A script is on the item before it if there is one that can have it (`is_item_sign` for signs), and is otherwise a left script of the next item (GTM 7.8). A subscript with the superscript after it are one `msubsup`.
- **Modifiers.** `⠨⠔` and `⠨⠢` are over and under (GTM 12). A bar, hat, dot, or arrow right after an item is over it. Π, ∪, ∩, ∨, and ∧ have the cells of the large operators, so with something over or under them they are those (`big`).
- **Groups.** `⠣` … `⠜` in grade 1 are `Expr::Group`. They aren't in print.
- **Bars.** `⠸⠳` is both the left and the right bar. `is_left_bar` and `Near::Bars` decide. One with no partner, or with blanks around it, is a sign.
- **Angle brackets.** `⠈⠣` and `⠈⠜` are also < and >. With blanks around them they are those, and a pair without the blanks is ⟨ ⟩.
- **`⠬`** ends a radical, is a blank to fill in (GTM 3.6), or is "ing".
- **Matrices.** The fences of a row have a `⠠` before them, and `⠸⠀` is between the rows (GTM 15). A table without fences is the whole input, or has `⠠⠀` before and after each row, which is what MathCAT writes.
- **Letters.** `BrailleCells::names` decides what letters are. They are variables, each in its own `<mi>`, unless something shows that they aren't:
  - A function name or a unit in `definitions.yaml` is one `<mi>`, as for Nemeth. A trig name can have variables right after it, because a missing blank is a common mistake. A unit needs a blank with a number, letter, or closer before it, or another unit next to it.
  - Letters are a word if they are a likely word (`is_likely_word`), or if they have a vowel and stand alone between blanks. Two or more words are one `<mtext>`.
  - A letter, `⠂`, and a letter that are all that is in a fence are two letters and a comma, even when they spell a word with "ea" (`⠐⠣⠍⠂⠝⠐⠜` is (m, n), not "(mean)"). A letter, `⠒`, and a letter are never a word with "cc".
  - Separate capitals are variables. A word in capitals can be a Roman numeral, but not letters in a capitals passage.
- **Contractions.** `CONTRACTIONS` has the ones that are part of a word. A letter that stands for a whole word (`⠭` for "it") and shortforms (`⠁⠃` for "about") look the same as variables and are never read as words. Most contractions also have a meaning in math, so they are read only if that gives a word or a name. The current rules don't allow contractions in function names, but ones with a contraction are read too.
- **Missing `⠰`.** `⠾`, `⠬`, and `⠜` close what is open also without their `⠰`. `⠔` and `⠢` right before a number or a group are level indicators, and the group after one is a group (`script_group`). `⠷` with a fraction line and `⠾` after it is a fraction, not "of" and "with". An arrow with blanks around it is an arrow.
- **Colons.** `⠒` between numbers is a plain `:`, because the GTM writes a ratio without blanks too (GTM 3.1.11). Nothing shows if it is a ratio or a time. Canonicalization makes it a ratio.
- **Typefaces.** By default, `⠈` is the prefix for script, fraktur, and double-struck. It is double-struck for digits and for the letters that name sets of numbers (ℂ ℍ ℕ ℙ ℚ ℝ ℤ), and script for other letters. Digits with and without a typeform are joined in one `<mn>` (`⠼⠋⠛⠘⠆⠼⠓⠙⠑` is 67𝟖45).
- **Arrows.** An arrow with no shaft cells has a medium shaft (GTM 13.3), so one with `⠒⠒` written out is read as the arrow in the table without it (`medium_shaft_arrow`). An arrow that still isn't in the symbol table stays as braille text (`unknown_arrow`).
- **Characters with no braille.** MathCAT writes these as `⠸⠡⠭` and four hexadecimal digits, or `⠸⠡⠽` and six above U+FFFF (`hex_character` in `src/parser/symbols.rs`, which Nemeth uses too). The number of digits is fixed, so a letter after them isn't part of the code. A letter is an `<mi>` and anything else an `<mo>`.

### Where a UEB round trip fails

The saved audit in `notes/_from_braille_roundtrip.json` is a UEB snapshot (the `iceb.rs` cases). The categories the audit assigns are the ones that still matter:

- **Grade-1, numeric, and capital indicators.** Stripping `⠰` / `⠼` / `⠠` from both strings often makes them equal. The MathML has no place to store "this letter needed a grade-1 indicator." The forward rules place indicators from standing-alone and word context, which the parse does not reconstruct. Contractions and passage indicators (`⠰⠰⠰` … `⠰⠄`) move for the same reason.
- **Spacing.** The same non-space cells with `⠀` in different places. Forward rules insert spaces around operators and in mixed text; the parser keeps only the spaces that were actually in the input, and drops the ones that match the automatic-space rule.
- **Script order and nesting.** UEB writes superscript then subscript in some constructions (`x^2_k` versus `x_k^2`). The tree records one `msubsup`. Regenerating follows the MathML child order, not the original cell order.
- **Chemistry and prescripts.** A prescript plus a postscript becomes `mmultiscripts`. The forward rules sometimes use a different nesting (a subscript of a multiscript, or a grade-1 wrapper around the prescript). The cells differ even though the print is the same.
- **Typeform on digits.** Bold or script digit runs can be split in the source MathML (`67` and `845` as two `mn`s with a typeform indicator between them). The parser joins the digits into one `mn` after a symbol indicator (`⠼⠋⠛⠘⠆⠼⠓⠙⠑` is 67𝟖45) and keeps a bold word as its own `mn`. Underlining has no MathML equivalent, so those indicators are gone on the way back.
- **Shapes, accents, and omission.** A shape or an accent that was a single modified item may be regenerated with grouping indicators. A wide space that the forward rules treated as omission `⠬` can come back as an ordinary space, because the parse saw a space and the MathML no longer says "this space was an omission."

## Nemeth

`src/parser/nemeth.rs` implements BANA Nemeth (2022). The symbol table is `src/parser/nemeth_symbols.rs`.

The parser is a PEG (parsing expression grammar) built by the `peg` crate. The choices in a rule are tried in order and the first one that matches is used, so their order matters. There is no lexer, because the meaning of a Nemeth cell depends on where it is: `⠨⠅` is `=` where a comparison sign can be and κ where a letter can be, and `⠼` starts a number or closes a fraction. Each rule asks for cells only where they can have that meaning.

`Ctx` is what a rule knows about where it is: the script level (`level`), whether it is between bars (`in_bars`) or in a fraction with the line `⠸⠌` (`in_fraction`), the order of the radical whose index is being read (`index_order`), and which closers are open around it (`open`). To read something in a new construct, pass a changed `Ctx` (`c.inside()`, `c.bars()`, `c.fraction(k)`).

Signs other than letters and digits come from YAML at run time. Ordinary functions such as `symbol` look them up, and the rules at the end of the grammar call those functions. `symbol` gives the meaning where an item can be, and `comparison_cells` the meaning where a comparison sign can be.

### Unfinished or wrong input

`parse` reads the input up to three times. Each time accepts more:

1. Correct braille. Nearly all input needs only this.
2. Unfinished braille (`Ctx::unfinished`). The end of the input can be in place of anything that is missing. A missing item is `Expr::Missing` and a missing closer is `close: None`. `⠹⠁⠌⠜⠭⠬⠂` is a fraction with a and √(x+1). Indicators at the end that don't belong to anything yet stay as `<mtext>`.
3. Wrong braille (`Ctx::recover`). A cell that can't be read stays as `<mtext>` and reading goes on in the same construct. A construct with no closer ends where one around it closes: `⠷⠹⠁⠌⠃⠾` is a fraction in parentheses.

The rules for 2 and 3 are `missing`, `closer`, `stray`, `contents`, and the ones that start with `unclosed`. `closer` uses `Ctx::open`, so a rule that opens something has to add its bit with `closes`, in the ordinary rule and in the `unclosed` one.

A grammar that tries choices in order can take exponential time, because it can read the same cells again for each choice. The rule `base` prevents that: it remembers its result for each position and `Ctx`. Anything added to `Ctx` makes fewer of those results usable, so don't add to it without measuring. `long_braille_is_fast` in `tests/from_braille_recovery.rs` fails if the time stops growing in step with the length. That file also checks every beginning of the braille in the Nemeth and UEB tests, and that one wrong cell doesn't lose the rest. What the MathML must be for unfinished and wrong input is in `tests/FromBraille/Nemeth/partial.rs`.

### Rules that need explaining

- **Comparison signs.** Only the `comparison` rule gives `=`. A longer sign that starts with the cells of another one is read whole (≔ is `⠐⠂⠨⠅`). `⠌` before any comparison sign negates it (Rule 21.1): it is the negated character if Unicode has one, and otherwise the sign with U+0338. A negated boldface sign stays bold (`⠌⠸⠨⠅` is a bold ≠). The code book has no example of one, and MathCAT doesn't write one. It needs a blank before the sign, and a blank, the end of the input, or punctuation after it. `SPACE_SENSITIVE_RELATIONS` in `src/parser/nemeth_symbols.rs` lists the cells that are a different character anywhere else: κ for `=`, € for ∈, `~` for ∼, and 𝔩 for ≡. The cells for ∶ and ∷ are something else entirely without blanks (`⠐⠂` and `⠰⠆`). After a comparison sign and a blank there must be an item, so `⠭⠀⠨⠅⠀⠨⠅` is x = κ. Other places for a comparison sign are a list of them (`relation_list`, Rule 151.16), one that is modified (`modified_sign`), and a modifier (`mark`).
- **Levels.** A level indicator is the whole run of `⠘` and `⠰`, and it counts from the baseline of the expression, also inside parentheses, fractions, and radicals (`⠭⠘⠷⠽⠘⠘⠆⠘⠾` is x to the (y²)). An indicator for one level more than `Ctx::level` starts a script. One for the same level continues what is being read (`back`). Any other one ends the script. On the baseline `back` is `⠐`, which is also the multipurpose indicator.
- **Blanks and punctuation in scripts.** A blank ends a script, so `⠭⠘⠝⠬⠂⠀⠨⠅⠀⠼⠒` is an equation. So does the punctuation indicator (`⠭⠘⠆⠸⠲` is x² and a period), unless a level indicator is right before it (`ends_script`). `stays` and `applied` have the exceptions (Rules 14.8.4 to 14.8.7 and 119).
- **Left scripts.** Scripts that are followed by a return to the level and then an item are left scripts of that item. The rules `right_scripts`, `later_scripts`, and `next_has_left_script` decide whose scripts they are when they come after another item.
- **Digits with no subscript indicator** are a subscript after a letter, a function name, an element, or a big operator (`takes_low_digits`, Rule 77).
- **Bars.** `⠳` closes the bars when the parser is between bars. Otherwise it opens a pair if there is a second bar for it, so a script after the second bar is on all of it (`⠳⠭⠳⠘⠆` is |x|²). With no second bar it is "evaluated at" before a level indicator (`⠋⠷⠭⠾⠳⠰⠁`) and otherwise the operation sign ∣ (`⠁⠳⠃`). With blanks around it, it is "such that" (Rule 21.7). In `a∣b, c∣d` the bars aren't a pair.
- **Fractions.** The number of `⠠` is the order, and it must be the same on all three signs. `⠸⠌` is a bevelled line in a simple fraction and a slash in a complex one.
- **Radicals.** The number of `⠨` is the order. `√` with no closer is read as a sign only before a fence that is closed (Rule 103.b).
- **Chemistry.** A charge after a numeric subscript is on the elements with no subscript right before it too (`on_whole_formula`). `electron_dots` reads `⠹` next to an element as a pair of electrons when it doesn't start a fraction.
- **Letters.** Nothing in `⠁⠃` shows if it is a times b, a name, or a word. Small letters are separate variables, each in its own `<mi>`, unless something shows that they aren't:
  - A function name or a unit in `definitions.yaml` is one `<mi>` (`is_function_name` and `is_known_unit` in `src/definitions.rs`, which the output side uses too).
  - A trig name can have variables right after it, and any name right before it, because a missing blank is a common mistake (`⠎⠊⠝⠁⠃` is sin a b). `are_variables` decides.
  - `word_at` decides if the letters are a word. `is_likely_word` is the test that canonicalization uses too. The code book also shows it in some places: letters with a digit right after them or the punctuation indicator are separate (Rules 14.6 and 8.2.8), and ones with `⠰` and a number are a word (Example 14-45). A blank that nothing else explains also makes a word (`stands_alone`).
  - `⠠⠠` is for an abbreviation or a Roman numeral in capitals. Separate capitals each have a `⠠` (Rule 3.11.1).
- **Units.** Rule 10 has a blank before a unit, so `can_be_unit` looks for that blank with something in front of it that can have a unit, or for another unit that it is multiplied or divided by. The blank is before a cancellation indicator (Rule 12.1.2). `⠲` after a unit, or after a letter with `⠰`, is a period and not a 4 (`abbreviation`). `⠡` with a blank before it after a unit is the multiplication dot, not a bullet (Example 10-51).
- **Hyphens.** A number after a minus sign has no `⠼` unless the minus sign is first, so `⠤⠼` after a unit is a hyphen (Example 3-44).
- **Nondecimal numerals.** `⠼` with a letter right after it is a numeral in a base over ten (Rule 3.6). Its letters are capitals if all of them can be hexadecimal digits. One that starts with a digit can't be told from a number and variables, so `⠼⠆⠁` is 2a.
- **Decimal commas.** `⠨` in a number is the decimal mark and `⠠` is between groups of digits, whichever characters print uses (NFB lessons 1.13 and 1.14). `DecimalSeparators` decides if they are `.` and `,` or `,` and `.` (`NumberMarks`). A decimal comma with no digits next to it is an `<mn>`, because a comma in an `<mo>` separates the items of a list.
- **Omitted operations.** A square or circle with an operand right before and after it has `intent="blank"` (Rule 17.4). A shape that is part of a name has a blank after it.
- **Words in scripts.** The level is restated before each word of a script after the first (Rule 14.9.3). `script_words` makes them one `<mtext>`.
- **Question marks.** `⠸⠦` with nothing after it is a question mark, and otherwise it is an opening quotation mark.
- **Cancellation.** `⠪` … `⠻` is `menclose` with `updiagonalstrike` (Rule 12). It needs the `⠻`, because in a script `⠪` is a comma (Rule 78).
- **Words.** Two or more words with blanks between them are one `<mtext>` (`words`). Quoted words are one `<mtext>` with their quotation marks (`quoted`). `⠲` after a word is a period, and after variables it is the subscript 4 (`punctuated_word`).
- **Colons.** `⠸⠒` with a number on each side and no blanks is a time, so it has `intent="time"`. Otherwise canonicalization would make it a ratio. A ratio is `⠐⠂` with a blank on each side (Rule 21). `⠸⠒` with a blank on each side is a ratio too. A colon has no blank before it.
- **Boldface signs** (Rules 7.5, 19, 20, and 22) are operators with `mathvariant="bold"`, not the Unicode characters that have the same cells. `⠸⠳` is ∎ when it isn't one of a pair of bold bars and has no script. In a bold arrow the `⠸` comes after the shape and direction indicators, so `bold_arrow` removes it to look up the regular arrow.
- **Arrows and large operators** are the ones in `Arrows` and `LargeOperators` in `definitions.yaml`. The Unicode arrow blocks also have shapes, so don't use ranges of characters.
- **Which character.** When several characters have the same cells, `preference_rank` in `src/parser/nemeth_symbols.rs` picks one.

### Where a Nemeth round trip fails

Many different MathML expressions have the same braille. The comments that start with `// equivalent:` in `tests/FromBraille/Nemeth` show the kinds:

- All signs of omission have the same cells, so a blank space, `-?-`, and `?` all become `?`.
- A name or word can be one `mi` or several, and a sign can be in an `mi`, `mo`, `mn`, or `mtext`.
- Some characters look the same in braille, such as ∆ and Δ.
- Electron dots and states such as `(aq)` can be scripts in MathML, but they have no level indicator in braille.
- A table with one row or a binomial made with a table doesn't differ from blanks between entries or a binomial.

## ASCIIMath

`src/parser/asciimath.rs` follows the grammar at <https://asciimath.org/>, the one that ASCIIMathML.js reads. Like the Nemeth and UEB parsers, it is a PEG built by the `peg` crate, so the order of the choices in a rule matters. The symbol table is `src/parser/asciimath_symbols.rs`.

Built-in names (`sin`, `frac`, `sum`, `hat`, …) are fixed at a rank the YAML cannot override, so a unicode file cannot change a function into a constant. New names loaded from YAML are constants. Load order is LaTeX `unicode-full.yaml`, LaTeX `unicode.yaml`, ASCIIMath `unicode-full.yaml`, ASCIIMath `unicode.yaml`. The short file wins. `𝐖` / `𝐰` are stripped. A template with an internal space or with braces (other than `\{` and `\}`) is not a single name. Apostrophe-only names are skipped so `f'` stays a superscript.

Lookup is longest match. `succeq` beats `succ`, and `\partialmeetcontraction` beats `\partial`. A leading backslash is optional: `\sin` matches the builtin `sin` by stripping the slash, and the direct hit is kept when it consumes more of the input than the stripped one (`\cancel` beats a short LaTeX `\c`).

The rules follow the published grammar: `expression` (E, with `fraction` for I/I) over `item` (I, scripts and the argument of a function with scripts) over `simple` (S). A simple expression is a number, a constant, brackets, bars, `text`, a unary or binary symbol and its arguments, or prescripts. There is no lexer: `Symbols::at` finds the longest symbol at a place and remembers it, because the rules ask for the symbol at the same place many times. Each choice in `simple_here` starts with a symbol of its own `Kind`.

`Ctx` says whether a rule is in brackets (`nested`), where a right bracket closes the group, and whether it is between bars (`stop_bar`), where a second `|` closes them. At the top a right bracket with nothing open is an operator, so the whole input is always read.

Special cases:

- **Decimals.** The separator comes from `DecimalSeparators`. A comma is the decimal mark only when the preference contains `,` and not `.` (`is_decimal_comma` in `src/prefs.rs`). A comma followed by a space is a list separator even then.
- **Matrices.** Comma-separated fenced rows that all use `()` or all use `[]`, with more than one row or more than one cell, become `Expr::Table`. One parenthesized group is not a matrix.
- **Fonts.** `bb`, `bbb`, and the other font commands map letters into the Mathematical Alphanumeric block, with the same BMP holes as `shift_char` in `canonicalize.rs`.
- **Prescripts.** A leading `_` or `^` with no base is `Expr::Prescripts`.
- **Minus after an infix.** A `-` right after `^`, `_`, or `/` belongs to the item after it (`x^-1`, `a/-b`, `/-b`). The rules pass this down as `after_infix`. (The parser before the PEG kept the last symbol in a variable, so `-` after an item that ended with a lone `/`, as in `x^/-b`, did this too. The PEG doesn't.)
- **Definitions.** A definition, such as `dx` or `divide`, is read as the text it stands for followed by the rest of the input (`definition_at`). None is defined with another one, so this can't loop.
- **Functions.** `sin^2 x` takes `x` as the argument. `f` and `g` take an argument only when it is parenthesized.
- **Large operators.** `sum`, `lim`, `prod`, and the under/over accents attach scripts as `munder` / `mover` / `munderover`.
- **`text` and `mbox`** take `(…)`, `[…]`, or `{…}`. With none of those after them, the name is an identifier, so a word isn't lost while someone is typing.
- Incomplete input stays in the tree: an unclosed `(` is a fence with `close: None`, and a missing script item is `Expr::Missing`. `tests/from_braille_recovery.rs` reads every beginning of the ASCIIMath in the tests, and each with one character deleted or replaced.

### Where an ASCIIMath round trip fails

These are the kinds of MathML that the parser does not reproduce.

- **`menclose`.** ASCIIMath has `cancel` and bar characters, not MathML's notation list. A strike becomes `cancel` or is dropped. A box, a circle, or a stack of arrows is a bar, an underline, or the bare body. The `notation` attribute cannot be rebuilt, so the regenerated ASCIIMath is whatever those replacement operators emit.
- **Binomials.** `((n),(k))` is a column of two parenthesized cells. The forward golden is a parenthesized fraction with `linethickness="0"`. The parser keeps the table. Regenerating prints the table, not `binom`.
- **Comma and the decimal preference.** `0,1` with a dot decimal preference is `0`, a comma, and `1`, not one number. The forward MathML had a single `mn`. The regenerated text has a comma and a space.
- **Mixed numbers.** A mixed fraction in the source is a number beside a fraction. The ASCIIMath encoding is juxtaposition. Canonicalize may insert an invisible plus or join them differently on the way back.
- **Invisible operators and fonts.** Juxtaposition becomes U+2062 or U+2063. The comparison normalizes 2062 to 2063, so the FromBraille test passes, but the regenerated ASCIIMath has no character for that operator. Fonts that went through the alphanumeric block can come back as a font command plus a letter, or as the literal Unicode letter, depending on which YAML entry is the forward spelling.

## LaTeX

`src/parser/latex.rs` accepts the LaTeX that `Rules/Braille/LaTeX` emits, not a full TeX grammar. The symbol table is `src/parser/latex_symbols.rs`.

Like the other parsers, it is a PEG built by the `peg` crate. Unlike them, it never needs more than one reading: every input is read as something, and a closer that was not typed is just the end of the input. The rules for a list (`scoped`, `item`, `tail`) read items until something ends the list: the list's closer, an infix command such as `\over`, `\buildrel`, a declaration such as `\bf`, or a script with no base. `tail` handles that thing and reads the rest of the list. So no choice reads an item and then gives it up. `Ctx` has the declaration's face, whether the parser is in `\begin{CD}`, and what ends the list.

The table is every template that is one token after `𝐖` / `𝐰` are turned into spaces and trimmed. Grouped composites (`\acute{\eta}`) are skipped; the pieces are parsed on their own. A backslash command that ends in a letter does not match inside a longer command (`\in` does not consume `\infty`). Both the long form and the short form are loaded, so `\frac` and `\f`, `\pi` and `~p`, `\le` and `<=`, `\mathbb Z` and `\Z` are all accepted regardless of `LaTeX_UseShortName`. `\mathbb Z` includes the space and the letter in one key. `\not=` is one key for ≠.

Function names (`\sin`, `\log`, `\lim`, …) come from `FUNC_NAMES` in the parser, which is nearly the same as `LateXFunctionNames` in `definitions.yaml` but is not read from it. They are identifiers, except the limit names (`lim`, `max`, `min`, `sup`, `inf`, and the `liminf` / `limsup` pair), which are operators so that scripts on them become under/over. A bare word such as `cos` or `log` is the same function when the next character is not a letter, which is how the short-name output (`cos^2`) is read. Any other letter is one identifier.

Numbers are digits with an optional `.` or `,` glued to more digits. A comma with a space after it is a separator (`1, 2`), which matches LaTeX cleanup: list commas gain a space and commas inside a number do not.

The structural commands, recognized when `{` or `[` follows, or when the command is one of these even with no argument yet:

- `\frac` / `\f`, `\sqrt` / `\s` with an optional `[index]`, `\binom`
- Accents: `\overline` / `\ol`, `\underline`, `\vec`, `\hat`, `\dot`, `\ddot`, `\tilde`, `\overbrace`, `\underbrace`, `\overset`, `\underset`
- `\boxed`, `\circle`, `\overwrite{body}{symbol}`
- `\begin{env}` … `\end{env}` for `pmatrix`, `bmatrix`, `vmatrix`, `Vmatrix`, `Bmatrix`, `matrix`, `array`, and the short names `bpm`, `bbm`, `bvm`, `bVm`, `bBm`
- `\left` / `\right`, `\text`

`\mkern`, `\mskip`, and `\hspace{length}` are a sign, a decimal, and `mu` / `em` / `ex` / `pt` (1 em = 18 mu, 1 ex = 9 mu, 1 pt = 1.8 mu), then the same spaces as `\,` and `\quad`. At least 14 mu is an em space, 9–13 an en, 4.5–8 a three-per-em, 3.5–4.5 a medium space, 2–3.5 a thin space, and anything smaller, zero, or negative a zero-width space. Past 18 mu, one em space is emitted per whole em. `\rm`, `\bf`, `\it`, `\cal`, `\frak`, `\sf`, and `\tt` apply to later letters until the list they are in ends: a `{…}` group, a matrix cell, `\left` … `\right`, `\sqrt[…]`, or the top of `\buildrel`. TeX ends them at the same places. An argument font such as `\mathbf` ignores an outer declaration, so `{\it \mathbf{x}}` is bold.

`\bra` and `\ket` are the fences ⟨ ∣ and ∣ ⟩. `[\![`, `]\!]`, and `\lbrack\!\lbrack` / `\rbrack\!\rbrack` (including after `\left` / `\right`) are ⟦ and ⟧, read before `\!` becomes a zero-width space. `\cr` is a row break. `\begin{cases}` puts `{` before the table and `\begin{rcases}` puts `}` after it. `array`, `matrix`, `smallmatrix`, `pmatrix`, and `bmatrix` set `intent=":matrix"`. `cases` sets `intent=":piecewise"`. `align`, `alignat`, `flalign`, `xalignat`, `xxalignat`, and `eqnarray` set `intent=":system-of-equations"`. `gather` sets `intent=":lines"`. A trailing `*` does not change the intent. `split`, `gathered`, `aligned`, and `multline` are bare tables. `alignat`, `xalignat`, and `xxalignat` drop the `{n}` column spec the way `array` drops `{cc}`. `equation` and `equation*` are that one cell, or a bare table when the body has more than one cell. `\eqalign{...}` is the same table inside one group. `\xrightarrow[below]{above}` and `\xleftarrow` are under, over, or underover on → or ←. `\genfrac{left}{right}{thick}{style}{num}{den}` is a fraction (linethickness 0 when the thickness is 0) inside those fences; the style is ignored. `\root n \of expr` is an `mroot`. `\color` and `\textcolor` parse and drop the color.

`\over`, `\atop`, `\choose`, `\brace`, and `\brack` are infix. The current group is the scope (`{a \choose b}c` leaves `c` outside): the items already parsed are the numerator and the rest of the group is the denominator. A second keyword splits that denominator. `\atop` is linethickness 0. `\choose` adds parentheses, `\brace` adds braces, and `\brack` adds brackets. `\buildrel top \over base` is `\overset`. Inside `\begin{CD}` only, `@>>>`, `@<<<`, `@VVV`, and `@AAA` (three or more marks) are arrows; `&` and `\\` still split the table. Other math in those cells is unchanged.

`\sum`, `\int`, `\prod`, and the limit names take `_` and `^` as under and over scripts. Other bases take them as sub and sup. A `_` or `^` with no base, at the start of a list or after something that is not an item (`{}`, `\displaystyle`), is an empty-base `msubsup` followed by the next atom, which is how `_{95}^{238}U` and `y+{}_7^{14}N` are emitted. `^` and `_` are always scripts: `\hat{}` and `\_` write the characters. (Canonicalization makes `x{}^2` a script of `x`.) Primes are a superscript of `'`.

Special cases:

- **Empty slots, not U+FFFD.** A `{` that was never typed is an empty row. `\frac` is an empty fraction. `2^` and `2_{` are a script with an empty script. `\sqrt` and `\sqrt{` are an empty square root. `\sqrt[3]{` is a cube root whose radicand is empty. `\binom` with a missing argument leaves that part empty. An opened group keeps what was typed (`2^{x` is `x` in the exponent).
- **Arrays.** Cells are split on `&`, rows on `\\` or `\cr`. A stray `\end` in `\substack` ends its rows. A trailing `&` or `\\` starts an empty cell or an empty row. `\begin{array}{cc}` and `\begin{alignat}{2}` treat the following group as a column spec and do not put it in a cell. The environment name supplies the fences even when `\end` was not typed.
- **`\left` without `\right`** is a fence with `close: None`. No closer is invented.
- **`\binom`** is emitted with parentheses around the linethickness-0 fraction, because the forward rule only writes `\binom` for a parenthesized binomial.
- **Large-operator scripts** on `∑` and `lim` are `munder` / `mover` / `munderover`, matching the movable-limits rule.
- A stray `}`, `&`, `]`, or `\\` outside the construct that owns it is kept as an operator or dropped, so the parse cannot loop on a closer it did not expect.

### siunitx

`src/parser/latex/siunitx.rs` reads the siunitx commands: `\num`, `\numlist`, `\numrange`, `\numproduct`, `\unit`, `\qty`, `\qtylist`, `\qtyrange`, `\qtyproduct`, `\ang`, `\complexnum`, `\complexqty`, `\tablenum`, and the version 2 names `\SI`, `\si`, `\SIlist`, and `\SIrange`. `\sisetup{…}` is dropped. The grammar finds the command (`Structural::Siunitx`) and a custom rule gives the text after its name to `siunitx::read`, which reads `[options]` and the `{…}` arguments with balanced braces. An argument that wasn't closed goes to the end of the input, and one that wasn't typed is left out, so `\qty{3}{\kilo` is the number 3. What is math, such as an exponent `^{1/2}` or a number that siunitx would not accept (`\num{x}`), is read by the grammar again on the same step limit (`nested_math`). Each argument is read once, so the time is linear.

- **Numbers.** A comparator, a sign, digits with `.` or `,`, an uncertainty, an imaginary part with `i` or `j`, and an exponent after `e`, `E`, `d`, or `D`. Spaces, `\,`, `~`, and braces are dropped, and the digits are one `mn`. `1.2e3` is 1.2 × 10³ and `e3` is 10³. An uncertainty in parentheses stays as it was typed (`1.23(4)`). A number with an uncertainty after ± (`1.2 \pm 0.1`), or with real and imaginary parts, is in parentheses when it has an exponent or a unit.
- **Units.** The symbols of the unit, prefix, and abbreviation commands are `SiunitxUnits`, `SiunitxPrefixes`, and `SiunitxAbbreviations` in `Rules/Braille/LaTeX/definitions.yaml`. `PythonScripts/siunitx_units.py` makes those lists from the English unit names in `Rules/Languages/en/definitions.yaml`, so that every symbol is a unit that speech knows (the `siunitx_lists_agree_with_speech` test checks this). A prefix and a unit are one `mi` (`km`) with `mathvariant="normal"`. `\square`, `\cubic`, `\squared`, `\cubed`, `\tothe`, and `\raiseto` are powers, and `\of` is a subscript. Units typed as they print (`kg.m/s^2`) are read too: `.` and `~` separate units, and `/`, `^`, and `_` stay as they are. A space after a command name only ends the name, as in TeX (`\mu m` is µm). Other symbol commands, such as `\Omega`, are part of the unit being typed, and so is what is in `\mathrm{…}` or `\text{…}`. The symbol has the characters siunitx prints (µ U+00B5, Ω U+03A9, °C, K, Å), however they were typed, so that MathCAT's LaTeX braille output of a unit (`\qty{3}{\mathrm{\mu}m}`, see `LaTeX_Rules.yaml`) reads back as the same unit. All the units of a command are one `mrow` (or one element) with `intent=":unit"`. `\percent` is an `mo` after the number, not a unit. `\ang{1;2;3}` is each number followed by °, ′, or ″ as a unit, which speech reads as degrees, minutes, and seconds.
- **`\per`.** The `per-mode` option of the command decides, and otherwise the `LaTeX_PerMode` preference: `NegativeExponent` (m s⁻¹, the siunitx default), `Slash` (m/s, with parentheses around more than one unit after the slash, and 1 when nothing is before it), or `Fraction` (an `mfrac`).
- **Lists and ranges.** `\numlist{1;2;3}` is `1, 2 and 3` and `\numrange{1}{2}` is `1 to 2`, with the words as `mtext`. The quantity versions repeat the unit after each number. `\numproduct` and `\qtyproduct` put × between the numbers (`x` or `\times` separates them).

### mhchem

`src/parser/latex/mhchem.rs` reads mhchem's `\ce{…}` and `\pu{…}`. The grammar finds the command (`Structural::Ce`, `Structural::Pu`) and a custom rule gives what follows to `mhchem::read` (`read_pu`), which reads the `{…}` argument with balanced braces (one that wasn't closed goes to the end of the input). The reading is a port of the parse stage of mhchemParser 4.2.2 (Apache-2.0; the file has the attribution), so that `\ce` and `\pu` read as they do in MathJax and KaTeX: its state machines (`ce`, `a`, `o`, `text`, `pq`, `bd`, `oxidation`, `tex-math`, `tex-math tight`, `9,9`, and for `\pu` `pu`, `pu-2`, `pu-9,9`), their transitions in the same order, its patterns, and its actions. The patterns are Rust functions and anchored regexes; the lookaheads, which the `regex` crate doesn't have, are checked by hand. mhchem's `findObserveGroups` is `Reader::groups`. Where mhchem reports an error (a `}` with no `{`, a state where nothing matches), the pattern doesn't match, or what is left is TeX. Each pattern that is tried, and each character that `groups` looks at, is a step of the LaTeX parse's limit (`Limited::spend_steps`); a group that isn't closed is scanned to the end from each place it starts, so that case is quadratic and the limit bounds it.

mhchem turns its nodes into TeX with phantoms and kerns. Here they become an `Expr` directly. An element is an upright `mi`, one for each element (`NaCl` is Na and Cl). Its scripts are an `mmultiscripts` in mhchem's pairs (`SO4^2-` has the pairs 4/none and none/2−; an isotope's numbers are prescripts), because that is what canonicalize makes from MathJax's MathML for mhchem, and the chemistry speech is made for it (it reads an `msubsup` as a power, and `[…]^{2+}` with an `msup` as a concentration). Arrows are `mo`s (→ ← ↔ ⇄ ⇌, and U+1F8D2 / U+1F8D3 for `<=>>` / `<<=>`) with their text in `mover`/`munder`/`munderover`. Operators, bonds, and the other characters, and any TeX in the formula (`$…$`, `\alpha`, `\frac`), are read by the grammar again on the same step limit (`nested_math`); TeX next to TeX is read together, so `0,5` is one number. The whole is an `mrow` (or the one element) with `intent=":chemical-equation"`, which `chemistry.rs` takes from the one child of `math` as well as from `math`. `\pu` (also inside a `\ce`) is a number and then units. mhchem doesn't know units; they are the letters as typed (`kJ mol-1`), each an upright `mi` with its power, and all of them are one `mrow` (or element) with `intent=":unit"`, as siunitx makes them, so speech says "kilo-joules". `\mu` is µ, `\Omega` is Ω, and `^oC` is °C, the symbols siunitx uses; `%` is an `mo` without the intent. A `/` stays a `/`, and `//` is an `mfrac`. `1.2e3` is 1.2⋅10³ (mhchem's ⋅), and digits are not grouped. Left out: colors (the colored part is kept), the look of the bonds `~`, `~-`, … (they are `∼`), and spacing.

### Where a LaTeX round trip fails

In the LaTeX FromBraille tests, only some `menclose` cases need an equivalent.

- **`menclose` notation is not in the LaTeX.** `\boxed{x}` is what the rules emit both for `notation="box"` and for all four sides. The parser reports `box`. Nested `\overwrite` stores the strike and arrow names in the order the braces nest, which is not the order of the `notation` attribute (`uparrow downarrow leftarrow rightarrow` comes back as `leftarrow rightarrow uparrow downarrow`). A trailing space in the attribute is not in the LaTeX at all. `|x|` plus `\overline{\underline{x}}` is fences and accents, not `notation="left right"` and `notation="top bottom"`.
- **Short names and spacing.** The parser accepts both spellings. Regenerating uses the current `LaTeX_UseShortName` and the current cleanup, which inserts `𝐖` as spaces and then deletes the space before `^`, `_`, and commas. The text can differ by those spaces even when the MathML matches.
- **Empty slots versus the original tree.** An incomplete command becomes an empty `<mrow>`, which canonicalize turns into an empty-content `mtext`. The forward rules then emit nothing (LaTeX has no omission sign). A tree that originally used U+FFFD in that slot brailles as nothing, not as the omission dots some other code would use.
- **Binomials and matrices.** `\binom` always gains parentheses. A `pmatrix` is parentheses around an `mtable`. The source may have been `mfenced` or a pair of `mo`s with `minsize`. Canonicalize usually erases that difference; when it does not, the regenerated LaTeX follows the parser's fences.
