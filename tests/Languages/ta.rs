//! Tamil (ta) speech and navigation tests.
//!
//! AI-generated (Claude Opus 5.5) for the initial Tamil seed. Every test NEEDS REVIEW by a native
//! Tamil speaker: the expected strings record what the unverified (`t:`) rules currently say.
//! Standard written Tamil with the school terms of Tamil Nadu.
//! Latin letters are said by their Tamil-script names (x is "எக்ஸ்"); numbers are spoken as written (digits).
#![allow(non_snake_case)]

mod SimpleSpeak {
    mod mfrac;
    mod msup;
    mod mroot;
    mod functions;
    mod sets;
    mod large_ops;
    mod subscripts;
    mod calculus;
}

mod ClearSpeak {
    mod mfrac;
    mod msup;
    mod mroot;
    mod sets;
}

mod shared;
mod alphabets;
mod units;
mod geometry;
mod mtable;
mod navigate;
