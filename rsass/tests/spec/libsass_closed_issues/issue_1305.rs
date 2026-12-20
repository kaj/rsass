//! Tests auto-converted from "sass-spec/spec/libsass-closed-issues/issue_1305.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("issue_1305")
}

#[test]
#[ignore] // missing error
fn test() {
    assert_eq!(
        runner().err(
            "@use \"sass:meta\";\
             \n.foo {\
             \n    content: meta.call(\'unquote\', \'foo\', ()...);\
             \n}\n"
        ),
        "Error: $function: \"unquote\" is not a function reference.\
         \nCall meta.get-function() to get a reference for a function name.\
         \n  ,\
         \n3 |     content: meta.call(\'unquote\', \'foo\', ()...);\
         \n  |              ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 3:14  root stylesheet",
    );
}
