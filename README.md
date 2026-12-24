# MathCAT

<table role="presentation">
  <tr>
    <td width="76">
      <img src="logo-inline.png" width="76" alt="A cat curls its tail into the C in MathCAT.">
    </td>
    <td>
      <strong>Read math aloud, follow it in braille, and explore it one part at a time.</strong><br>
      MathCAT (Math Capable Assistive Technology) is an open-source Rust library that turns <strong>MathML</strong> into text for speech synthesizers and Unicode braille. It lets readers navigate the structure of an equation, from a whole fraction down to a single digit.
    </td>
  </tr>
</table>

**[Try the browser demo](https://daisy.github.io/MathCATDemo/)** · [Screen reader guide](https://daisy.github.io/MathCAT/users.html) · [Integrate MathCAT](#integrate-mathcat) · [Contribute](#contribute) · [Documentation](https://daisy.github.io/MathCAT/) · [Mailing list](https://www.surveymonkey.com/r/HXTLXGN)

## What readers can explore

Using the simple example **1 / (x + 1)**, the reader can hear the whole fraction, revisit just the denominator, or follow the matching cells on a braille display.

| Output | Example |
| --- | --- |
| English ClearSpeak | the fraction with numerator 1; and denominator x plus 1 |
| Nemeth braille | ⠹⠂⠌⠭⠬⠂⠼ |
| Numerator alone | in numerator; 1 |
| Denominator alone | in denominator; x plus 1 |

The [browser demo](https://daisy.github.io/MathCATDemo/) lets you try your own expressions in MathML, TeX, or ASCIIMath and compare the results across languages, speech styles, and braille codes.

## Use MathCAT with a screen reader

**NVDA and JAWS include MathCAT.** The optional [NVDA add-on](https://addonstore.nvaccess.org/?addonId=MathCAT) can provide newer features and fixes. [Other applications that use MathCAT](https://daisy.github.io/MathCAT/) include Orca and BrailleBlaster.

The [user guide](https://daisy.github.io/MathCAT/users.html) covers ClearSpeak and SimpleSpeak, speech rate, verbosity, and braille settings. The [navigation reference](https://daisy.github.io/MathCAT/nav-commands.html) explains how to explore expressions, matrices, and tables.

### Languages and braille

**Speech and navigation** are available in *Chinese (Simplified and Traditional)*, *English*, *Finnish*, *French*, *German*, *Greek*, *Hungarian*, *Indonesian*, *Japanese*, *Norwegian*, *Persian*, *Polish*, *Portuguese*, *Russian*, *Spanish*, *Swedish*, and *Vietnamese*.

**Braille** options include *Nemeth*, *UEB Technical*, *CMU*, *French*, *Russian*, *Swedish*, and *Vietnamese*. On a refreshable display, dots 7 and 8 can mark the part you’re exploring.

## Integrate MathCAT

Your app sends MathML to MathCAT and passes the result to a speech synthesizer or braille display. MathCAT also handles navigation commands and provides element IDs so your app can highlight the part being read. See the [API guide](https://daisy.github.io/MathCAT/callers.html) for the call sequence.

| Platform | Starting point |
| --- | --- |
| Rust | [mathcat on crates.io](https://crates.io/crates/mathcat) and [Rust API reference](https://docs.rs/mathcat/latest/libmathcat/) |
| Python | [MathCATForPython](https://github.com/daisy/MathCATForPython), including the NVDA add-on |
| C and C++ | [MathCATForC](https://github.com/daisy/MathCATForC) |
| Java | [MathCAT4J](https://github.com/mwhapples/MathCAT4J) |
| WebAssembly | [Browser demo source](https://github.com/daisy/MathCATDemo) |

### Rust quick start

Create a project with [Rust and Cargo](https://rust-lang.org/tools/install/). The `include-zip` feature embeds the language and braille rules in your binary.

```sh
cargo new mathcat-example
cd mathcat-example
cargo add mathcat --features include-zip
```

Replace `src/main.rs` with the following code, then run `cargo run` to reproduce the [four outputs above](#what-readers-can-explore).

```rust
use libmathcat::{
    do_navigate_command, get_braille, get_spoken_text, set_mathml,
    set_preference, set_rules_dir,
};

fn main() -> libmathcat::errors::Result<()> {
    set_rules_dir("Rules")?;
    set_preference("Language", "en")?;
    set_preference("BrailleCode", "Nemeth")?;
    set_mathml("<math>
        <mfrac>
            <mn>1</mn>
            <mrow><mi>x</mi><mo>+</mo><mn>1</mn></mrow>
        </mfrac>
    </math>")?;

    println!("{}", get_spoken_text()?);
    println!("{}", get_braille("")?);
    println!("{}", do_navigate_command("ZoomIn")?);
    println!("{}", do_navigate_command("MoveNext")?);
    return Ok(());
}
```

### Run from this repository

With Rust 1.95 or later, run these commands from the repository root to print the built-in example in English and Nemeth braille.

```sh
cargo run --bin mathml2text
cargo run --bin mathml2text -- --output braille
```

Pass a MathML file or use `--mathml` to try your own expression. This example prints “x al cuadrado” in Spanish.

```sh
cargo run --bin mathml2text -- --language es --mathml '<math><msup><mi>x</mi><mn>2</mn></msup></math>'
```

## Contribute

- **Found a problem with speech, braille, or navigation?** [Report an issue](https://github.com/daisy/MathCAT/issues/new/choose) with the MathML, your language or braille code, what you got, and what you expected.
- **Know how math is taught in your language?** [Review translations and speech rules](https://daisy.github.io/MathCAT/helpers.html). To start a new language or braille code, [open an issue](https://github.com/daisy/MathCAT/issues) first.
- **Want to work on the code?** The [contributing guide](CONTRIBUTING.md) covers setup, tests, and pull requests.

Work is underway on Arabic, Catalan, Italian, Tamil, Telugu, Turkish, Urdu, and Uzbek. Join the [DAISY MathCAT working group mailing list](https://www.surveymonkey.com/r/HXTLXGN) or learn how your organization can [support the MathCAT initiative](https://daisy.org/activities/projects/mathcat-initiative/).

MathCAT is available under the [MIT License](LICENSE).
