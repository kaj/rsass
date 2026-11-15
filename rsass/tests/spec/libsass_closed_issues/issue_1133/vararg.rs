//! Tests auto-converted from "sass-spec/spec/libsass-closed-issues/issue_1133/vararg.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("vararg")
}

#[test]
#[ignore] // missing error
fn test() {
    assert_eq!(
        runner().err(
            "@use \"sass:meta\";\
             \n@function foo($this, $my) {\
             \n  @return (this: $this, my: $my);\
             \n}\n\
             \na {\
             \n  $map: foo((this: is, my: map)...);\
             \n  @each $k, $v in $map {\
             \n    #{$k}: $v;\
             \n  }\
             \n}\n\
             \nb {\
             \n  $map: meta.call(\"foo\", (this: is, my: map)...);\
             \n  @each $k, $v in $map {\
             \n    #{$k}: $v;\
             \n  }\
             \n}\n"
        ),
        "Error: $function: \"foo\" is not a function reference.\
         \nCall meta.get-function() to get a reference for a function name.\
         \n   ,\
         \n14 |   $map: meta.call(\"foo\", (this: is, my: map)...);\
         \n   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n   \'\
         \n  input.scss 14:9  root stylesheet",
    );
}
