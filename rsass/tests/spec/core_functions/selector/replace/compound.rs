//! Tests auto-converted from "sass-spec/spec/core_functions/selector/replace/compound.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("compound")
}

#[test]
fn test() {
    assert_eq!(
        runner().ok("@use \"sass:selector\";\
             \na {b: selector.replace(\"c.d\", \"c\", \"e\")}\n"),
        "a {\
         \n  b: e.d;\
         \n}\n"
    );
}
