//! Tests auto-converted from "sass-spec/spec/non_conformant/extend-tests/130_test_nested_extender_with_hacky_selector.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("130_test_nested_extender_with_hacky_selector")
}

#[test]
#[ignore] // wrong error
fn test() {
    assert_eq!(
        runner().err(
            ".baz .foo {a: b}\
             \n> > bar {@extend .foo}\n"
        ),
        "Error: expected selector.\
         \n  ,\
         \n2 | > > bar {@extend .foo}\
         \n  |   ^\
         \n  \'\
         \n  input.scss 2:3  root stylesheet",
    );
}
