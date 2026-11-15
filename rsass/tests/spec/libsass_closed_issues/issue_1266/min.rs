//! Tests auto-converted from "sass-spec/spec/libsass-closed-issues/issue_1266/min.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("min")
}

#[test]
#[ignore] // wrong error
fn test() {
    assert_eq!(
        runner().err(
            "@use \"sass:meta\";\
             \n$foo: 1 2 3 blah 4;\
             \nfoo {\
             \n  bar: meta.call(min, $foo...);\
             \n}\n"
        ),
        "Error: $function: min is not a function reference.\
         \nCall meta.get-function() to get a reference for a function name.\
         \n  ,\
         \n4 |   bar: meta.call(min, $foo...);\
         \n  |        ^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 4:8  root stylesheet",
    );
}
