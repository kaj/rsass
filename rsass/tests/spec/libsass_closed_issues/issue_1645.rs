//! Tests auto-converted from "sass-spec/spec/libsass-closed-issues/issue_1645.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("issue_1645")
}

#[test]
#[ignore] // missing error
fn test() {
    assert_eq!(
        runner().err(
            "@use \"sass:list\";\
             \n@use \"sass:meta\";\
             \n@function foo($a, $should-be-empty...) {\
             \n  @return list.length($should-be-empty);\
             \n}\n\
             \n@function bar($args...) {\
             \n  @return meta.call(foo, $args...);\
             \n}\n\
             \n@function args($args...) {\
             \n  @return $args;\
             \n}\n\
             \n$a: args(1, 2, 3);\n\
             \ntest {\
             \n  test: bar($a);\
             \n}\n"
        ),
        "Error: $function: foo is not a function reference.\
         \nCall meta.get-function() to get a reference for a function name.\
         \n  ,\
         \n8 |   @return meta.call(foo, $args...);\
         \n  |           ^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 8:11  bar()\
         \n  input.scss 18:9  root stylesheet",
    );
}
