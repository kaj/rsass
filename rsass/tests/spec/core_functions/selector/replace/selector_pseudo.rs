//! Tests auto-converted from "sass-spec/spec/core_functions/selector/replace/selector_pseudo.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("selector_pseudo")
}

#[test]
#[ignore] // wrong result
fn is() {
    assert_eq!(
        runner().ok("@use \"sass:selector\";\
             \na {b: selector.replace(\":is(c)\", \"c\", \"d\")}\n"),
        "a {\
         \n  b: d;\
         \n}\n"
    );
}
#[test]
fn matches() {
    assert_eq!(
        runner().ok("@use \"sass:selector\";\
             \na {b: selector.replace(\":matches(c)\", \"c\", \"d\")}\n"),
        "a {\
         \n  b: :matches(d);\
         \n}\n"
    );
}
#[test]
fn not() {
    assert_eq!(
        runner().ok("@use \"sass:selector\";\
             \na {b: selector.replace(\":not(c)\", \"c\", \"d\")}\n"),
        "a {\
         \n  b: :not(d);\
         \n}\n"
    );
}
#[test]
fn test_where() {
    assert_eq!(
        runner().ok("@use \"sass:selector\";\
             \na {b: selector.replace(\":where(c)\", \"c\", \"d\")}\n"),
        "a {\
         \n  b: :where(d);\
         \n}\n"
    );
}
