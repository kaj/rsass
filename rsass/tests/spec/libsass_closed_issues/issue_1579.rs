//! Tests auto-converted from "sass-spec/spec/libsass-closed-issues/issue_1579.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("issue_1579")
}

#[test]
#[ignore] // missing error
fn test() {
    assert_eq!(
        runner().err(
            "@use \"sass:meta\";\
             \n@function foo($a, $b: null, $c: false) {\
             \n  @return $c;\
             \n}\n\
             \n@function bar($args...) {\
             \n  @return meta.call(foo, $args...);\
             \n}\n\
             \ntest {\
             \n  test: bar(3, $c: true);\
             \n}\n"
        ),
        "Error: $function: foo is not a function reference.\
         \nCall meta.get-function() to get a reference for a function name.\
         \n  ,\
         \n7 |   @return meta.call(foo, $args...);\
         \n  |           ^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 7:11  bar()\
         \n  input.scss 11:9  root stylesheet",
    );
}
