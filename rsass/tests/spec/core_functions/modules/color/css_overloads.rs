//! Tests auto-converted from "sass-spec/spec/core_functions/modules/color/css_overloads.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("css_overloads")
}

#[test]
fn grayscale() {
    assert_eq!(
        runner().ok("@use \"sass:color\";\
             \na {b: color.grayscale(1)}\n"),
        "a {\
         \n  b: grayscale(1);\
         \n}\n"
    );
}
#[test]
fn invert() {
    assert_eq!(
        runner().ok("@use \"sass:color\";\
             \na {b: color.invert(1)}\n"),
        "a {\
         \n  b: invert(1);\
         \n}\n"
    );
}
