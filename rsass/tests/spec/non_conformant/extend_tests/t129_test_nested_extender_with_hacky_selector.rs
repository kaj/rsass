//! Tests auto-converted from "sass-spec/spec/non_conformant/extend-tests/129_test_nested_extender_with_hacky_selector.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("129_test_nested_extender_with_hacky_selector")
}

#[test]
#[ignore] // wrong error
fn test() {
    assert_eq!(
        runner().err(
            ".baz .foo {a: b}\
             \nfoo + > > + bar {@extend .foo}\n"
        ),
        "Error: expected selector.\
         \n  ,\
         \n2 | foo + > > + bar {@extend .foo}\
         \n  |       ^\
         \n  \'\
         \n  input.scss 2:7  root stylesheet",
    );
}
