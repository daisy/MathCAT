//! Persian (fa) speech and navigation tests.
//!
//! AI-generated (Claude) for the initial Persian seed. Every test NEEDS REVIEW by a native
//! Persian speaker: the expected strings record what the unverified (`t:`) rules currently say.
//! Note: some expected strings contain an invisible ZWNJ (U+200C), e.g. in "کوچک‌تر" and "می‌کند".
//! Numbers in `mn` are spoken as written (digits), so the expected strings contain ASCII digits.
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
