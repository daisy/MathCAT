//! MathCAT leaves the panic hook of the program that uses it alone. Only the `ffi` feature,
//! for programs that call MathCAT through FFI, lets it install its own.
//!
//! These tests are in a file of their own because a panic hook is global to the process:
//! each integration test file runs in its own process, so no other test sees the hook they set.

#![cfg(not(feature = "ffi"))]
#![allow(clippy::needless_return)]

mod common;

use common::abs_rules_dir_path;
use libmathcat::interface::*;
use std::panic;
use std::sync::atomic::{AtomicBool, Ordering};

static PROGRAM_HOOK_RAN: AtomicBool = AtomicBool::new(false);

/// A program that sets its own panic hook, for example to log crashes, still has it after MathCAT is set up.
/// Its panics outside MathCAT go through its hook, as they did before, and are not swallowed by MathCAT's.
/// With the `ffi` feature MathCAT installs its hook on purpose, so this file only runs without it.
#[test]
fn keeps_the_programs_panic_hook() {
    let previous = panic::take_hook();
    panic::set_hook(Box::new(|_| PROGRAM_HOOK_RAN.store(true, Ordering::SeqCst)));
    set_rules_dir(abs_rules_dir_path()).expect("set the rules directory");
    let _ = panic::catch_unwind(|| panic!("a panic in the program, outside MathCAT"));
    panic::set_hook(previous);
    assert!(PROGRAM_HOOK_RAN.load(Ordering::SeqCst), "MathCAT replaced the program's panic hook");
}
