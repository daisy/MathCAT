//! Arabic (ar) speech and navigation tests.
//!
//! AI-generated (Claude) for the initial Arabic seed. Every test NEEDS REVIEW by a native
//! Arabic speaker: the expected strings record what the unverified (`t:`) rules currently say.
//! The rules use Modern Standard Arabic with the school terms used in the Mashriq, and say
//! Latin letters by their Arabic-script names (x is "إكس").
//! Numbers in `mn` are spoken as written (digits), so the expected strings contain ASCII digits.
#![allow(non_snake_case)]

mod ClearSpeak {
    mod mfrac;
    mod mroot;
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
mod elem_math;
