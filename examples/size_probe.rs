//! Measures how big MathCAT is once linked into a program, for the Library Size CI workflow.
//!
//! The `cdylib` is no use for this: MathCAT exports no `extern "C"` functions, so LTO removes
//! almost all of the library from it. This program calls the public API instead, which keeps
//! that code in the binary. Every input comes from the command line, so the compiler can't
//! work out the results and remove the calls. Running it is never needed; CI only builds it.
//!
//! Build it the way CI does:
//! `cargo build --release --example size_probe --features include-zip`

use libmathcat::interface::*;
use std::hint::black_box;

/// Hides a result from the optimizer, so the call that produced it stays in the binary.
fn keep<T>(value: T) {
    black_box(value);
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let arg = |i: usize| args.get(i).cloned().unwrap_or_default();
    let number = arg(4).parse::<usize>().unwrap_or_default();
    let flag = number % 2 == 1;

    keep(get_version());
    keep(set_rules_dir(arg(1)));
    keep(set_preference(arg(2), arg(3)));
    keep(get_preference(arg(2)));
    keep(get_supported_languages());
    keep(get_supported_braille_codes());
    keep(get_supported_speech_styles(arg(3)));

    keep(set_mathml(arg(5)));
    keep(get_spoken_text());
    keep(get_overview_text());
    keep(get_braille(arg(6)));
    keep(get_navigation_braille());

    keep(do_navigate_command(arg(7)));
    keep(do_navigate_keypress(number, flag, flag, flag, flag));
    keep(set_navigation_node(arg(6), number));
    keep(get_navigation_mathml());
    keep(get_navigation_mathml_id());
    keep(get_braille_position());
    keep(get_navigation_node_from_braille_position(number));
}
