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
        mod units;
        mod elem_math;
    }
    mod el {
        mod elem_math;
        mod chemistry;
    }
    mod es;
    mod uz;
}
