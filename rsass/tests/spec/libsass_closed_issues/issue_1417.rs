//! Tests auto-converted from "sass-spec/spec/libsass-closed-issues/issue_1417.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("issue_1417")
}

#[test]
#[ignore] // missing error
fn test() {
    assert_eq!(
        runner().err(
            "@use \"sass:math\";\
             \n@use \"sass:meta\";\
             \n@function foo($a, $b) {\
             \n  @return ($a $b);\
             \n}\n\
             \nfoo {\
             \n  foo: 1px / 2px;\
             \n  foo: 1px / math.round(1.5);\
             \n  foo: foo(1px / 2px, 1px / math.round(1.5));\
             \n  foo: missing(1px / 2px, 1px / math.round(1.5));\
             \n  foo: meta.call(missing, 1px / 2px, 1px / math.round(1.5));\
             \n}\n"
        ),
        "Error: $function: missing is not a function reference.\
         \nCall meta.get-function() to get a reference for a function name.\
         \n   ,\
         \n12 |   foo: meta.call(missing, 1px / 2px, 1px / math.round(1.5));\
         \n   |        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n   \'\
         \n  input.scss 12:8  root stylesheet",
    );
}
