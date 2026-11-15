//! Tests auto-converted from "sass-spec/spec/core_functions/selector/replace/complex.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("complex")
}

#[test]
fn test() {
    assert_eq!(
        runner().ok("@use \"sass:selector\";\
             \na {b: selector.replace(\"c d\", \"d\", \"e f\")}\n"),
        "a {\
         \n  b: c e f, e c f;\
         \n}\n"
    );
}
