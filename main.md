## What's changed since 0.7.9

Everything in [0.7.9](https://github.com/daisy/MathCATForPython/releases/tag/rc-0.7.9) is also in this build, so it isn't listed here.

### User-facing highlights

* **Speech**
  * New language: Uzbek (SimpleSpeak)
  * Numbers with units or currency symbols are read as amounts
  * Numbers written with another country's decimal mark keep their value
  * Expressions written with d, ∂, or ⅆ are read as derivatives in all languages
  * More chemical notation is recognized across languages and braille codes
* **Braille**
  * A large Nemeth update, tested with the examples in the 2022 Nemeth code book
  * Equilibrium arrows have spaces around them in several braille codes
  * CMU supports chemistry braille from the ONCE linear chemistry guide
  * New Japanese math braille follows the 2019 Japanese code
  * New Polish braille is available for math, physics, and chemistry
* **Navigation**
  * You can zoom in to chemical formulas and move past silent items without an error
  * Shift+Home and Shift+End move to the first and last cell of a table column
* **Reliability**
  * Braille is generated faster, and navigation commands do less repeated work

### Speech

* **Digit grouping** — Groups other than threes are read as one number. (#1404)
  * By default this depends on the language: 12,34,567 for languages such as Hindi and Tamil and for Indian English, and 1,2345,6789 for Chinese, Japanese and Korean.
  * The new preference `DigitGrouping` (Auto, 3, Indian, 4) changes this. It is not in the NVDA settings dialog yet.
* **Decimal marks** — A number written with another country's marks keeps its value. For example, "2.5" was read as "25" in German. The Arabic decimal and group marks (٫ and ٬) are recognized in every language. (#1404)
* **"∃!"** — Read as "there exists a unique" instead of "there exists factorial". Most of the translations still need to be checked by a speaker of the language. (#1406)
* **Units and currencies** — A number and its unit or currency symbol written together, such as "5 kg", "1 €" or "-$5" in one element, are read as an amount. (#1408, #1419, #1502)
  * Abbreviations with periods are recognized as units: "2 yd." is "2 yards" and "10 m.p.h." is "10 miles per hour".
  * "5 Å" is "5 angstroms".
  * “kWh” is recognized as a unit in English and Polish speech.
* **Probability** — "P(Y = 1 | X = 2)" is no longer mistaken for chemistry, so the bar is read as "given" instead of "divides". (#1401)
* **Bars** — A line drawn above or below an expression with `menclose` is read the same way as a bar over or under it. (#1407)
* **Chains of relations** — "x &lt; y = z" is treated as one chain, as "x = y = z" already was, so there are fewer pauses. (#1413)
* **Derivatives** — Expressions written with d, ∂, or ⅆ are read as derivatives in all languages. ∂ₓ y and ∂ₓ² y use the same wording as ∂y/∂x and ∂²y/∂x². (#1411, #1448, #1453)
  * This includes forms such as dy/dx, d/dx y, ∂y/∂x, and ∂²/∂x² y, with or without an expression after the derivative.
  * d/dx + y is not mistaken for the derivative of y in English, Spanish, Hungarian, Norwegian and Swedish.
  * Spanish no longer says an extra “por” in expressions such as d/dx (x² + 1).
  * Finnish uses Finnish words for gradient, divergence and curl.
* **Ratios** — ":" is read as a ratio in lists such as "15:9, 10:6". (#1408)
* **Long division** — A problem with no quotient no longer says "none". (#1371)
* **Chemical equilibrium arrows** — Equilibrium arrows have their chemical names in all languages, including outside chemical equations. They are treated as relations, giving expressions such as “3 H₂ ⇌ 2 NH₃” clearer pauses. (#1457, #1477)
  * A labeled equilibrium arrow is no longer spoken with “with” twice.
* **Chemical notation** — More chemical notation is recognized across languages and braille codes, including formulas embedded in other math. (#1477, #1489, #1494)
  * A plus sign, minus sign, or bar over an element or formula is recognized as a charge; a charge bar is spoken as “minus”.
  * Longer dashes and “═” are recognized as bonds, “·” in a superscript as a radical, and “(aq)” and similar subscripts as states.
  * SO₄²⁻ written with subscript and superscript together is spoken with “sub” and “super” rather than as a power.
  * Formulas such as NaCl are recognized in subscripts, parentheses or brackets, and beside commas, semicolons or colons. For example, NaCl in a subscript is read as element names rather than as a word.
  * General formulas such as CₙH₂ₙ₊₂, oxidation states written above elements, and nuclear particles with mass and charge numbers are recognized.
  * An element written with only its atomic number, such as ₁₁Na, is recognized. In “Al − 3e⁻”, the minus sign is not treated as a bond.
  * Known units after a number, such as “7.4 MeV,” stay whole instead of being read as element names. Reactions with energy units such as “+ 572 kJ” are recognized as chemistry; Nemeth and CMU leave a space before units in reactions.
* **Math with an intent** — Math with an author's `intent` is spoken even when it has the wrong number of parts, and no parts are left out. (#1497)
  * When an intent has too few parts, it is spoken like a name with the available parts instead of producing no speech. Extra parts are spoken too.
  * Single-part `minus` and `plus` intents are read as “negative” and “positive”.
  * In Greek, Finnish, French, Indonesian, Polish, Portuguese, Russian, Vietnamese and Traditional Chinese, “real part” and “imaginary part” intents include the variable.
  * A matrix intent applied to a table is spoken as a matrix, not mistaken for a row matrix.
  * Indonesian and Vietnamese SimpleSpeak now reads intervals such as (0, 1].
* **Letters in integrals** — The letters in integrals such as "∫ x y dy" are read one by one ("x y d y") instead of as a word ("xydy"). (#1500)
* **Greek-letter products** — Products with Greek letters, such as “2π”, are spoken as simply as those with other letters, such as “2x”. For example, 2π/n is “2 pi over n” in ClearSpeak, and f(2π) is “f of 2 pi”. (#1511)
* **Roots** — In literal speech, nth roots have the index and the number under the root spoken in the right order, and the end is announced correctly in German, Greek, English, Persian, Finnish, Hungarian, Polish, Swedish and Vietnamese. (#1508)

### Languages

* **French** — With SAPI5 voices, speech no longer fails for expressions such as xⁿ (“x à la n-ième”). (#1476)
* **German** — Several expressions are read more completely or more naturally. (#1350, #1431, #1432, #1433, #1434, #1435)
  * Definite integrals say their domain or bounds.
  * "real part" and "imaginary part" say what they are the part of.
  * Negative exponents say "hoch" once.
  * Tables without brackets say their size.
  * A literal "!" is "Ausrufezeichen".
  * Bold symbols, arrows and quotation marks have correct names.
* **Hungarian** — Fixed the wording for something above and below an expression. (#1409)
* **Japanese** — Names and word order are more natural. (#1364, #1365, #1367, #1410, #1459, #1503, #1504, #1505, #1509)
  * Function names such as max, min, sup, inf and det have Japanese names instead of being spelled out.
  * ft², in³ and similar units use 平方 and 立方.
  * Roots read literally say the index first.
  * The word order for something above or below an expression is natural.
  * Words that the Open JTalk voice misread are fixed.
  * In Verbose, partial derivatives with one variable say the order only once: ∂²y/∂x² is “y の x に関する 2 階 偏導関数”.
  * Square roots such as √5 are read as “ルート 5”; longer radicands use “オブ” and end with “根号終了”, as in √(x+1): “ルート オブ x プラス 1, 根号終了”.
  * “オブ” is used before longer function arguments when their parentheses are not spoken, as in log(xy), and before longer absolute-value contents. It is omitted for short arguments and when spoken parentheses enclose them, as in sin(x+1).
  * ClearSpeak omits “オブ” in simple cases such as sin 2x; Terse still omits it after f, and logarithms with a base are unchanged.
  * Integrals and sums with only a domain use “オブ”; it is omitted after both limits are spoken.
  * Expressions and numeric fractions in exponents are read as powers: x^(n+1) is “x の n プラス 1 乗”.
* **Polish** — Accents, bars, arrows, and things above or below an expression are read with the right position and grammar. Boxes and partial borders are read better. (#1412, #1414)
* **Spanish** — Several expressions and many names of symbols are read better. (#1347, #1355, #1394, #1395, #1398)
  * A chain of relations is read as "0 es menor o igual que x, que es menor que 1".
  * "mcd" and "mcm" are only abbreviated in Terse.
  * Roots read literally say the index first.
  * Styled capital thetas are no longer read as a final sigma.
  * Names of superscripts, accents, technical symbols, Greek letters and enclosed characters were reviewed.
* **Uzbek** — New: speech (SimpleSpeak) and navigation in the Latin alphabet. It still needs to be listened to and reviewed by native speakers. (#1302, #1424)

### Navigation

* **Table columns** — Shift+Home and Shift+End move to the first and last cell of a table column. (#1298)
* **Negative numbers** — Zooming into a negative number such as -13 goes to the minus sign first, instead of straight to 13. (#1366)
* **Undo** — Undoing the last move also goes back to the same character. (#1298)
* **Leaving navigation** — Forgets where you were but keeps your placemarkers. (#1298)
* **Reading to a place** — Ctrl+Shift+Home and Ctrl+Shift+End, which are not implemented yet, give an error message instead of crashing. (#1298)
* **Chemical formulas and silent items** — You can zoom in to chemical formulas such as “O²⁻” and move past several silent items in a row without an error. (#1457)
  * In chemical formulas, navigation says “in base” and “in superscript” instead of “in part 1”.

### Braille

* **Chemical equilibrium arrows** — Equilibrium arrows have spaces around them, as for ⇌, in UEB, Nemeth, Swedish and LaTeX. CMU has braille signs for the arrows, and Russian has entries for them. (#1457)
  * In French braille, labels on equilibrium arrows are written in the two zones used by the chemistry code, including when there is only one label.
* **CMU** — Supports chemistry braille from the ONCE linear chemistry guide and fixes many CMU math examples. (#1477)
  * Chemistry includes formulas, isotopes, states, reaction arrows and bonds, radicals, hydrates, electron configurations, orbitals, and electron spin.
  * A new number starts after a digit, so “2 1/x” is not written as “21/x”.
  * Fractions with ∂ or ∆ are grouped as in the guide; line breaks in the MathML no longer add newlines to braille.
  * More symbols from the CMU math guide are supported, including the complement and upper and lower integrals.
* **French** — An empty subscript or superscript in a math expression or chemical formula no longer appears as “empty unknown math m l element none” in braille. (#1469, #1484, #1490)
  * Chemical formulas such as H₂O are written the same way when their subscripts use different MathML markup.
  * A condition above a reaction arrow is written in parentheses after the arrow.
  * “·” and “…” have braille signs, and arccos has the correct short form.
  * A period used as a multiplication sign, as in “m.s⁻¹”, is written as a multiplication sign.
  * More characters are supported, including quotation marks and ∼; Fraktur and sans-serif letters use the typeface-change sign.
* **Japanese** — Japanese math braille is available, following the 2019 Japanese mathematics and information-processing braille code. (#1485)
  * It covers numbers, letters, operators, fractions, roots, scripts, sums, integrals, matrices, sets, geometry, functions, arrows, units and blanks to fill in.
  * Kana are written in Japanese braille; kanji are written as full cells because their readings are not known.
  * Chemistry braille is not included.
* **LaTeX and ASCIIMath** — When something is both above and below an expression, the part above is no longer left out. (#1407)
* **Navigation highlighting** — Highlighting the current position no longer changes the braille in any code. If a single cell has an indicator before it, both the indicator and the cell are highlighted. (#1506)
* **Nemeth** — Checked against more than 1,000 examples from the 2022 Nemeth code book, using the MathML that Temml, MathJax and KaTeX each make for them. A few examples do not pass, mostly because the MathML does not say enough or the code is unclear. (#1375, #1376, #1408)
  * **Numbers**: numbers grouped with spaces, numerals that use letters as digits, and typeform changes inside a number
  * **Words and abbreviations**: abbreviations with periods, punctuation, possessives and plurals, and phrases in scripts
  * **Typeforms**: bold and italic words, phrases and expressions; italics are only shown when they mean something
  * **Spacing**: ellipses and long dashes, shapes used as signs, function names with scripts, and units
  * **Scripts**: level indicators after spaces, ellipses and left scripts
  * **Things above and below**: bars, dots, arrows and comparison signs over or under other signs, and more than one level of them
  * **Vertical bars**: "such that" and "given" bars, and bars next to each other
  * **Long division**: uses the division sign
  * **Characters**: hundreds of accented Latin letters, accented Greek letters, đ, ħ, ß, æ, œ and þ, more shapes, arrows and negated signs; many of these came out as hex codes
* **Polish** — Polish braille is available for math, physics, and chemistry. (#1502, #1506)
* **Russian** — More characters from the Russian braille code are supported. (#1490)
* **Swedish** — Straight quotation marks and hyphens in text have braille signs. (#1490)

### Reliability

* **Speed** — Braille is generated faster, because most characters now take a shortcut. Navigation commands do less repeated work. (#1343, #1357)
* **KaTeX** — "|x|" was read as "divides x divides", accented words such as "café" were split into letters and accents, and expressions such as `\overset{a=3}{x}` were read as plain text. These are fixed, as are double bars such as "‖x‖". (#1408)
* **Norms** — "∥x∥ + ∥y∥" could be read as just "norm of x"; the rest of the expression is no longer lost. (#1408)
* **Pauses** — Merging pauses no longer removes the space before the next word in the text sent to the voice. (#1294)

### API

* **Highlighting** — New `GetNavigationHighlightIds()` returns `(ids, character)`: the ids of the elements to highlight for the navigation node, and the character to highlight in a leaf (0 means all of it). (#1366)
  * If navigation is on something that has no element of its own, such as v₀ in v₀², it returns the elements in it (the "v" and the "0").
* **Ids** — Every id that MathCAT returns is now an id in the MathML. (#1366)
  * A node that intent made has the id of the element it came from plus an offset (1, 2, ...), instead of a made-up id such as `msubsup-indexed-by`.
  * `GetNavigationMathMLId()` and `GetNavigationMathML()` return that offset, which was always 0 for such a node. `GetNavigationMathML()` returns the intent node for one.
* **Read commands** — The navigation commands `ReadStart`, `ReadEnd`, `ReadLineStart` and `ReadLineEnd` work. (#1298)
* **Rule files** — Use the `Rules` directory that comes with this build. Embedded rules load faster; programs reading `ZIPPED_RULE_FILES` should look up full paths such as `Rules/Languages/en/definitions.yaml` directly, instead of opening `en.zip` first. (#1389)
* **Rust** — MathCAT needs Rust 1.95 or later. (#1382)
* **Preferences without a config directory** — On Android, the language and other preferences set by a program are kept instead of going back to the defaults. (#1480)
* **Polish braille level** — `Polish_BrailleLevel` sets how short Polish braille forms are: Beginner (default), Intermediate, or Advanced. (#1502)

### Contributors

Thanks to DanielMSK1202, hammera, jay23606, joevk, michaldziwisz, moritz-gross, NSoiffer, opetron, pablgonz, pando-b, yasumorishima.

<!-- Pull requests that are done: 1153 1173 1174 1189 1193 1194 1197 1209 1211 1221 1242 1262 1266 1267 1268 1269 1270 1271 1273 1274 1275 1281 1294 1295 1296 1298 1299 1300 1302 1303 1307 1310 1324 1329 1330 1338 1339 1341 1343 1344 1347 1350 1354 1355 1357 1358 1360 1361 1362 1363 1364 1365 1366 1367 1369 1370 1371 1372 1374 1375 1376 1378 1381 1382 1389 1391 1394 1395 1397 1398 1399 1401 1404 1406 1407 1408 1409 1410 1411 1412 1413 1414 1419 1421 1423 1424 1425 1427 1429 1431 1432 1433 1434 1435 1437 1439 1441 1443 1446 1448 1449 1450 1451 1453 1454 1455 1457 1458 1459 1460 1463 1464 1466 1469 1474 1476 1477 1479 1480 1483 1484 1485 1489 1490 1492 1494 1495 1497 1498 1500 1502 1503 1504 1505 1506 1508 1509 1510 1511 1512 -->
