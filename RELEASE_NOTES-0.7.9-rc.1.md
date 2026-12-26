# MathCAT 0.7.9-rc.1 -- release candidate

> **These notes were written with AI help (Claude) from the MathCAT commit history since
> 0.7.7**, including changes that were pushed directly as well as pull requests. The
> [commits in daisy/MathCAT](https://github.com/daisy/MathCAT/commits/rc-0.7.9) are the source of truth.

This is the `rc-0.7.9` branch of MathCAT (version `0.7.9-rc.1`). The NVDA add-on built from it is
[MathCATForPython's rc-0.7.9 release](https://github.com/daisy/MathCATForPython/releases/tag/rc-0.7.9).

## What's changed since 0.7.7

### User-facing highlights

* **Speech**
  * New languages: **Japanese**, **Simplified Chinese** and **Persian**
  * Big updates to **Spanish**, **Norwegian**, **Russian**, **Polish**, **Hungarian** and **Swedish**
  * Units and currencies are recognized and spoken much better
  * Long division and stacked addition/subtraction are spoken in every language
* **Braille**
  * Many **Nemeth** fixes, checked against the 2022 Nemeth code examples
  * **UEB** updated to the latest Guidance for Technical Material (GTM)
  * Much better **CMU** coverage
  * Script letters fixed in every braille code
* **Navigation**
  * Systems of equations are navigated one equation at a time
  * Things that say nothing are skipped
  * Long division and stacked arithmetic can be navigated by digit, row and column
* **Reliability**
  * Very large or deeply nested math can no longer make MathCAT hang or crash

### Speech (all languages)

* **Elementary math** — long division and stacked addition, subtraction and multiplication (`mstack` and `mlongdiv`) are spoken, with carries, borrows and repeating decimals.
* **Congruences** — "a ≡ b (mod n)" and "a ≡ b mod n" are spoken as congruences ("a is congruent to b modulo n").
* **Inverse functions** — f⁻¹(x) is read as an inverse function for any function name. "arc" is only said for trig functions, so "arc f" and "arc the log of x" are gone.
* **Functions** — (g/f)(x), (fg)(x) and (sin² + cos²)(θ) are read as a function applied to the argument. ISO names such as arsinh are read like arcsinh.
* **Units and currencies** — recognized in more places, with the right plural (and, in languages that need it, the right gender), including in compound units such as "kilometres per hour". Brackets around units are silent, as in 5 J/(kg·K). "μ" works as a unit prefix. Currency amounts such as "$x" are read in the right order and number. There is no extra "times" before a unit, so "(1.2 ± 0.1) m" no longer says "times metres".
* **Scripts** — when there is only one pair of scripts before or after the base, an empty script is no longer read as "none".
* **Italic h** — read as "h", not as the Planck constant.
* **Greek letters** — many bold, italic and other styled Greek letters were read as the wrong letter; Greek Σ and Π used as sum and product are read as sum and product.
* **Arrays** — an array is read as "array with ..." instead of "table with ...".
* **Chemistry** — every equilibrium arrow is spoken, including the new Unicode 17 arrows and the ones MathJax 4 makes; "(ac)" is recognized as aqueous in Spanish and Portuguese.
* **Tables** — the number of rows and columns comes from the table itself, so row labels are not counted as a column.
* **SAPI 5 voices** — pause tags are now correct, which fixes speech problems with some SAPI 5 voices.
* **Language: Auto** — the detected language is used for language-specific choices, such as whether "/" means "such that"; switching between languages that share rule files is faster.

### Speech (by language)

* **Persian** — new: speech and navigation for ClearSpeak and SimpleSpeak, with Persian and Arabic-Indic digits.
* **Japanese** — new: speech reviewed for the Open JTalk voice; elementary math, calculus, Roman numerals, units (including US customary units), set names and trig names.
* **Simplified Chinese** — new: complete speech and navigation, using Mainland terms.
* **English** — "!!" is "double factorial"; unfenced tables no longer say "comma" between rows; "1 columns" is now "1 column"; the AM and PM symbols are read as "am" and "pm"; derivatives, partial derivatives and other calculus are read better.
* **Spanish** — a large update: units and currencies ("$" is "peso"), ordinals and fractions, dates and times, chemistry, function names used in the CMU, "de el" becomes "del", the decimal separator is said as a word ("1 coma 5"), and "mod" is "módulo".
* **Norwegian** — a large update: units and currencies, matrix row and column separators, calculus and derivatives.
* **Russian** — the Russian rules were merged and extended: calculus, repeating decimals such as 0,58(003), one-sided limits, currencies, chemistry, and the letter ё.
* **Polish** — derivatives, repeating decimals, tables, and the ClearSpeak functions setting.
* **Hungarian** — brought up to date with English: elementary math, calculus, congruences and units.
* **Swedish** — most rule files updated; a crash was fixed.
* **French** — navigation rules reviewed.
* **Chinese (Traditional)** — inverse functions are read as inverse functions.
* **Vietnamese** — units after a number are read correctly.

### Navigation

* Each language's navigation words now come from one shared set of navigation rules.
* A system of equations is navigated one equation at a time, and zooming into an aligned equation goes one level at a time.
* Things that say nothing (such as invisible operators) are skipped when zooming and moving.
* In Simple mode, zooming into a table row no longer says the column twice.
* Zooming into a currency amount such as $3, and into things with an author intent such as gcd, works; the intent name is said when zooming in and out.
* Switching to Character mode keeps your place; the second press of "toggle speech mode" turns speech back on; a new expression clears the placemarkers.
* The braille highlight follows the navigation node more accurately.

### Braille

* **Nemeth** — checked against the 2022 Nemeth code examples (characters, units and abbreviations, omissions, print spaces, negated signs); bold signs, styled letters (Greek, Russian, italic, Fraktur) and arrows are fixed.
* **UEB** — updated to GTM Section 3 (2018 update), GTM 1.7, BANA 2026 guidance and the 2025 UEB update: where grade 1 indicators go, function names such as sin are not treated as words, the ellipsis, arrows, script letters, and tables without brackets on both sides.
* **CMU** — many additions: a space between a number and its unit, more symbols (angles, °C, negated relations, aleph, the universal set), ordinals, "/" as "such that", and abbreviated forms.
* **Script letters** — fixed in Vietnamese, French, CMU, Russian and Swedish braille (some came out as hex codes).
* **Russian** — spaces become braille blanks.
* **LaTeX and ASCIIMath** — chemistry scripts such as H₂O and Na⁺ are written correctly; "mod" is spaced from its operands; tables without brackets and invisible brackets `{: :}` are supported; "~" is written correctly; single characters are no longer put in quotes.
* An undefined character is written as `\xhhhh`.

### Reliability and canonicalization

* Very large or deeply nested math could make MathCAT take an extremely long time. Speech and braille are now limited relative to the size of the MathML, and chemistry recognition no longer slows down on deeply nested math. Very long rows are spoken and navigated much faster: one test took about 15 seconds and now takes less than one.
* Two problems that closed the program using MathCAT, such as NVDA, are fixed. Math that is nested too deeply (more than about 128 levels) now gives an error message, and math that already has MathCAT's own `data-from-mathml` attribute is read correctly.
* An "f" followed by a group of primes, such as f″, no longer makes MathCAT hang.
* An intent without arguments inside another intent, and `mprescripts` with nothing after it, no longer cause a crash.
* "∣" (`\mid`) is read as "|" in set builders and in P(A ∣ B).
* Function names such as "mcd" are no longer read as Roman numerals; "Fe^{III}" reads "3".
* A prime with an author intent, a ":" in a time, and "arc" followed by a trig name are handled correctly.
* Vector arrows from KaTeX are recognized as vectors, and the arrows MathJax 4 uses are handled.
* MathCAT no longer replaces an author's intent with its own guess, and an intent on the `math` element no longer causes a crash.

### Internals

* Many internal clean-ups and dependency updates.

### Docs

* The Pitch preferences are documented correctly (a percentage change, default 0).
* Translators can mark entries as unverified or verified, and can define contractions such as Spanish "del".

