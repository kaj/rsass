//! Tests auto-converted from "sass-spec/spec/libsass-closed-issues/issue_1706.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("issue_1706")
}

#[test]
#[ignore] // wrong error
fn test() {
    assert_eq!(
        runner().err(
            "@function calc($e) { @return custom; }\
             \n@function -foo-calc($e) { @return custom; }\n\
             \n.test {\
             \n    a: calc(1px * 1%);\
             \n    b: -foo-calc(2px * 2%);\
             \n    c: call(calc, 3px * 3%);\
             \n}\n"
        ),
        "DEPRECATION WARNING [global-builtin]: Global built-in functions are deprecated and will be removed in Dart Sass 3.0.0.\
         \nUse meta.call instead.\n\
         \nMore info and automated migrator: https://sass-lang.com/d/import\n\
         \n  ,\
         \n7 |     c: call(calc, 3px * 3%);\
         \n  |        ^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n    input.scss 7:8  root stylesheet\n\
         \nError: $function: calc is not a function reference.\
         \nCall meta.get-function() to get a reference for a function name.\
         \n  ,\
         \n7 |     c: call(calc, 3px * 3%);\
         \n  |        ^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 7:8  root stylesheet",
    );
}
