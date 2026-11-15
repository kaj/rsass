//! Tests auto-converted from "sass-spec/spec/non_conformant/scss/weird-selectors.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("weird-selectors")
}

#[test]
#[ignore] // missing error
fn test() {
    assert_eq!(
        runner().err(
            "> > E {\
             \n  color: red;\
             \n}\n\
             \nE > > {\
             \n  color: red;\
             \n}\n\
             \n> > E > > {\
             \n  > > F > > {\
             \n    color: red;\
             \n  }\
             \n}"
        ),
        "Error: expected selector.\
         \n  ,\
         \n1 | > > E {\
         \n  |   ^\
         \n  \'\
         \n  input.scss 1:3  root stylesheet",
    );
}
