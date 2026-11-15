//! Tests auto-converted from "sass-spec/spec/libsass-closed-issues/issue_2560.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("issue_2560")
}

#[test]
fn test() {
    assert_eq!(
        runner().ok("$x: 10px / 5px;\n\
             \ntest {\
             \n    font-size: $x;\
             \n    font-size: #{$x};\
             \n}"),
        "test {\
         \n  font-size: 10px / 5px;\
         \n  font-size: 10px / 5px;\
         \n}\n"
    );
}
