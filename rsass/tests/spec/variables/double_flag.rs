//! Tests auto-converted from "sass-spec/spec/variables/double_flag.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("double_flag")
}

#[test]
#[ignore] // missing error
fn default() {
    assert_eq!(
        runner().err(
            "$a: b !default !default;\n\
             \nc {d: $a}\n"
        ),
        "Error: Only one !default is allowed per declaration.\
         \n  ,\
         \n1 | $a: b !default !default;\
         \n  |                ^^^^^^^^\
         \n  \'\
         \n  input.scss 1:16  root stylesheet",
    );
}
#[test]
#[ignore] // missing error
fn global() {
    assert_eq!(
        runner().err(
            "$a: b;\
             \nc {\
             \n  $a: d !global !global;\
             \n  e: $a\
             \n}\n"
        ),
        "Error: Only one !global is allowed per declaration.\
         \n  ,\
         \n3 |   $a: d !global !global;\
         \n  |                 ^^^^^^^\
         \n  \'\
         \n  input.scss 3:17  root stylesheet",
    );
}
