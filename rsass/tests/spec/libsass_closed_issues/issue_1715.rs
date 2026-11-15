//! Tests auto-converted from "sass-spec/spec/libsass-closed-issues/issue_1715.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("issue_1715")
}

#[test]
#[ignore] // unexepected error
fn test() {
    assert_eq!(
        runner().ok("div {\
             \n  color: red(blue, purple);\
             \n}"),
        "div {\
         \n  color: red(blue, purple);\
         \n}\n"
    );
}
