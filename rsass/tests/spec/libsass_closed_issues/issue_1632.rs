//! Tests auto-converted from "sass-spec/spec/libsass-closed-issues/issue_1632.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("issue_1632")
}

#[test]
#[ignore] // missing error
fn test() {
    assert_eq!(
        runner().err(
            "$foo: \\/ !global;\
             \n.foo#{$foo}bar { a: b; }\n"
        ),
        "Error: !global assignments may not declare new variables.\
         \n  ,\
         \n1 | $foo: \\/ !global;\
         \n  | ^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 1:1  root stylesheet",
    );
}
