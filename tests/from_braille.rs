#![allow(non_snake_case)]
#![allow(clippy::needless_return)]

mod common;

mod FromBraille {
    mod UEB {
        mod iceb;
        mod other;
        mod partial;
        mod typeface;
    }
    mod Nemeth {
        mod rules;
        mod other;
        mod chemistry;
        mod partial;
        mod typeface;
        mod AataNemeth;
        mod SRE_Nemeth72;
        mod SRE_NemethBase;
    }
    mod ASCIIMath {
        mod augenbit;
        mod other;
    }
    mod LaTeX {
        mod augenbit;
        mod other;
    }
}
