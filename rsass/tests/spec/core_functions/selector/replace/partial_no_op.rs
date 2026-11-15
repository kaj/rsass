//! Tests auto-converted from "sass-spec/spec/core_functions/selector/replace/partial_no_op.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("partial_no_op")
}

#[test]
fn test() {
    assert_eq!(
        runner().ok("@use \"sass:selector\";\
             \na {b: selector.replace(\"c, d\", \"d\", \"e\")}\n"),
        "a {\
         \n  b: c, e;\
         \n}\n"
    );
}
