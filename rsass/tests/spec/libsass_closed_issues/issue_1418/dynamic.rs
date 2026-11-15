//! Tests auto-converted from "sass-spec/spec/libsass-closed-issues/issue_1418/dynamic.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("dynamic")
}

#[test]
#[ignore] // missing error
fn test() {
    assert_eq!(
        runner().err(
            "@use \"sass:meta\";\
             \nfoo {\
             \n    color: meta.call(missing, $a: b);\
             \n}\n"
        ),
        "Error: $function: missing is not a function reference.\
         \nCall meta.get-function() to get a reference for a function name.\
         \n  ,\
         \n3 |     color: meta.call(missing, $a: b);\
         \n  |            ^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 3:12  root stylesheet",
    );
}
