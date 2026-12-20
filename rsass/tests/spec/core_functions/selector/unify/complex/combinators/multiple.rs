//! Tests auto-converted from "sass-spec/spec/core_functions/selector/unify/complex/combinators/multiple.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("multiple")
}

#[test]
fn test() {
    assert_eq!(
        runner().ok("@use \"sass:selector\";\
             \na {b: selector.unify(\".c > .d + .e\", \".f .g ~ .h\")}\n"),
        "a {\
         \n  b: .f .c > .g ~ .d + .e.h, .f .c > .g.d + .e.h;\
         \n}\n"
    );
}
