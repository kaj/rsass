//! Tests auto-converted from "sass-spec/spec/core_functions/selector/unify/complex/combinators/initial.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("initial")
}

mod only_one {
    use super::runner;

    #[test]
    fn selector1() {
        assert_eq!(
            runner().ok("@use \"sass:selector\";\
             \na {b: selector.unify(\"> .c\", \".d\")}\n"),
            "a {\
         \n  b: > .c.d;\
         \n}\n"
        );
    }
    #[test]
    fn selector2() {
        assert_eq!(
            runner().ok("@use \"sass:selector\";\
             \na {b: selector.unify(\".c\", \"~ .d\")}\n"),
            "a {\
         \n  b: ~ .c.d;\
         \n}\n"
        );
    }
}
#[test]
fn same() {
    assert_eq!(
        runner().ok("@use \"sass:selector\";\
             \na {b: selector.unify(\"+ .c\", \"+ .d\")}\n"),
        "a {\
         \n  b: + .c.d;\
         \n}\n"
    );
}
