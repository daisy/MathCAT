#![allow(non_snake_case)]
#![allow(clippy::needless_return)]

mod common;

mod braille {
    mod elem_math;
    mod highlight;
    mod Nemeth {
        mod rules;
        mod other;
        mod chemistry;
        mod SRE_Nemeth72;
        mod SRE_NemethBase;
        mod AataNemeth;
        mod nemeth_2022;
        mod nemeth_2022_mathjax;
        mod nemeth_2022_katex;
    }
    mod UEB {
        mod iceb;
        mod other;
    }

    mod CMU {
        mod once;
    }

    mod Finnish {
        mod spec;
    }

    mod Vietnam {
        mod vi;
    }

    mod Russian {
        mod russian;
    }

    mod Swedish {
        mod swedish;
    }

    mod Japanese {
        mod japanese;
    }

    mod LaTeX {
        mod augenbit;
        mod other;
    }

    mod ASCIIMath {
        mod augenbit;
        mod other;
    }

    mod Polish {
        mod spec;
        mod other;
    }

    mod French {
        mod french;
        mod chemistry;
        mod other;
    }
}

