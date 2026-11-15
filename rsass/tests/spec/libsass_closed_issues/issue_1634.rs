//! Tests auto-converted from "sass-spec/spec/libsass-closed-issues/issue_1634.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("issue_1634")
}

#[test]
#[ignore] // missing error
fn test() {
    assert_eq!(
        runner().err(
            "@use \"sass:list\";\
             \n@use \"sass:meta\";\
             \n$empty-list: ();\n\
             \n@function foo($args...) {\
             \n    @return meta.call(bar, $args...);\
             \n}\n\
             \n@function bar($list) {\
             \n    @return list.length($list);\
             \n}\n\
             \ntest {\
             \n  test: foo($empty-list);\
             \n}"
        ),
        "Error: $function: bar is not a function reference.\
         \nCall meta.get-function() to get a reference for a function name.\
         \n  ,\
         \n6 |     @return meta.call(bar, $args...);\
         \n  |             ^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 6:13  foo()\
         \n  input.scss 14:9  root stylesheet",
    );
}
