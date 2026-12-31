//! MathCAT's panic hook must pass on panics that aren't in a MathCAT call to the hook that was there before it
//! (e.g., the one that prints a failed assert in a test, or a program's own hook).
//! This is its own test file (process) because a panic hook is process-wide.
//! Run: `cargo test --test panic_hook`
#![allow(clippy::needless_return)]

mod common;
use common::abs_rules_dir_path;
use libmathcat::interface::*;
use std::sync::Mutex;

/// The messages of the panics the program's own hook was given.
static PANICS_SEEN: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// The program's hook is installed before MathCAT's (set_rules_dir installs it).
/// A panic outside a MathCAT call still reaches the program's hook; MathCAT calls still work.
#[test]
fn panic_outside_mathcat_reaches_previous_hook() {
    std::panic::set_hook(Box::new(|info| {
        let message = info.payload().downcast_ref::<&str>().map(|s| s.to_string()).unwrap_or_default();
        PANICS_SEEN.lock().unwrap().push(message);
    }));
    set_rules_dir(abs_rules_dir_path()).unwrap();
    set_mathml("<math><mi>x</mi></math>").unwrap();

    let result = std::panic::catch_unwind(|| panic!("not a MathCAT panic"));
    assert!(result.is_err());
    assert!(PANICS_SEEN.lock().unwrap().iter().any(|message| message == "not a MathCAT panic"),
            "the program's hook didn't get the panic: {:?}", PANICS_SEEN.lock().unwrap());
    assert_eq!(get_spoken_text().unwrap(), "x");
}
