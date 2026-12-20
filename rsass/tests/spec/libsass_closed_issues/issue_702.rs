//! Tests auto-converted from "sass-spec/spec/libsass-closed-issues/issue_702.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("issue_702")
}

#[test]
fn test() {
    assert_eq!(
        runner().err(
            "@use \"sass:meta\";\
             \n.foo {\
             \n  content: meta.function-exists(\"feature-exists\");\
             \n  content: meta.feature-exists(\"foo\");\
             \n}\n"
        ),
        "Error: Undefined function.\
         \n  ,\
         \n4 |   content: meta.feature-exists(\"foo\");\
         \n  |            ^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 4:12  root stylesheet",
    );
}
