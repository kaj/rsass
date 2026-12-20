//! Tests auto-converted from "sass-spec/spec/libsass-closed-issues/issue_1162.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("issue_1162")
}

#[test]
#[ignore] // wrong result
fn test() {
    assert_eq!(
        runner().ok("div {\
             \n  content: #{0/0} a;\
             \n}"),
        "div {\
         \n  content: 0 / 0 a;\
         \n}\n"
    );
}
