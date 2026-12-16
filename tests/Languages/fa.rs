//! Persian (fa) speech and navigation tests.
//!
//! The initial Persian seed was generated with Claude. The suite also includes
//! subsequent regression tests. Seed cases marked for native review remain unverified.
//! Preserve the ZWNJ (U+200C) in Persian words and the digit script in numeric examples.
#![allow(non_snake_case)]

mod ClearSpeak {
    mod mfrac;
    mod msup;
    mod sets;
}

mod SimpleSpeak {
    mod functions;
    mod large_ops;
    mod mfrac;
    mod mroot;
    mod msup;
    mod sets;
    mod subscripts;
}
mod shared;
mod alphabets;
mod units;
mod mtable;
mod navigate;
