//! Tests auto-converted from "sass-spec/spec/non_conformant/scss/css_selector_hacks.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("css_selector_hacks")
}

#[test]
#[ignore] // missing error
fn test() {
    assert_eq!(
        runner().err(
            "> > E {\
             \n  a: b; }\n"
        ),
        "Error: expected selector.\
         \n  ,\
         \n1 | > > E {\
         \n  |   ^\
         \n  \'\
         \n  input.scss 1:3  root stylesheet",
    );
}
