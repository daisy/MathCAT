#![allow(non_snake_case)]
#![allow(clippy::doc_lazy_continuation, clippy::module_inception, clippy::needless_return)]

mod common;

mod Languages {
    mod intent;
    mod ta;
    mod zh;
    mod en;
    mod hu;
    mod ru;
    mod fi;
    mod pl;
    mod sv;
    mod pt;
    mod nb;
    mod de;
    mod fa;
    mod fr;
    mod ja {
        mod ja;
        mod navigate;
        mod elem_math;
    }
    mod vi {
        mod vi;
        mod elem_math;
    }
    mod id {
        mod shared;
        mod units;
        mod elem_math;
    }
    mod el {
        mod shared;
        mod elem_math;
        mod chemistry;
    }
    mod es;
    mod uz;
}
