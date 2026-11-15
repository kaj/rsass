//! Tests auto-converted from "sass-spec/spec/libsass-closed-issues/issue_1075.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("issue_1075")
}

#[test]
#[ignore] // missing error
fn test() {
    assert_eq!(
        runner().err(
            "@use \"sass:meta\";\
             \n$name: \"lighten\";\
             \n$args: (\"color\": #ff0000, \"amount\": 10%);\
             \nfoo {\
             \n  bar: meta.call($name, $args...);\
             \n}\n"
        ),
        "Error: $function: \"lighten\" is not a function reference.\
         \nCall meta.get-function() to get a reference for a function name.\
         \n  ,\
         \n5 |   bar: meta.call($name, $args...);\
         \n  |        ^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 5:8  root stylesheet",
    );
}
