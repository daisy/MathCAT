//! Telugu (te) speech and navigation tests.
//!
//! AI-generated (Claude Opus 5.5) for the initial Telugu seed. Every test NEEDS REVIEW by a native
//! Telugu speaker: the expected strings record what the unverified (`t:`) rules currently say.
//! Standard written Telugu with the school terms of Andhra Pradesh and Telangana.
//! Latin letters are said by their Telugu-script names (x is "ఎక్స్"); numbers are spoken as written (digits).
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
