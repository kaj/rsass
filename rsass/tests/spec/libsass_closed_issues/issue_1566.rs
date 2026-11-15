//! Tests auto-converted from "sass-spec/spec/libsass-closed-issues/issue_1566.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("issue_1566")
}

#[test]
#[ignore] // missing error
fn test() {
    assert_eq!(
        runner().err(
            "@use \"sass:meta\";\
             \n@function foo($predicate) {\
             \n  @return meta.call(\'bar\', $predicate);\
             \n}\n\
             \n@function bar($predicate) {\
             \n  @return meta.type-of($predicate);\
             \n}\n\
             \ntest {\
             \n  test: foo(1 2 3);\
             \n}\n"
        ),
        "Error: $function: \"bar\" is not a function reference.\
         \nCall meta.get-function() to get a reference for a function name.\
         \n  ,\
         \n3 |   @return meta.call(\'bar\', $predicate);\
         \n  |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 3:11  foo()\
         \n  input.scss 11:9  root stylesheet",
    );
}
