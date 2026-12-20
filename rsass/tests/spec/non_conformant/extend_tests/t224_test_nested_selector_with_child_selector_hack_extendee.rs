//! Tests auto-converted from "sass-spec/spec/non_conformant/extend-tests/224_test_nested_selector_with_child_selector_hack_extendee.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd(
        "224_test_nested_selector_with_child_selector_hack_extendee",
    )
}

#[test]
#[ignore] // wrong error
fn test() {
    assert_eq!(
        runner().err(
            "> .foo {a: b}\
             \nfoo bar {@extend .foo}\n"
        ),
        "Error: This selector is invalid CSS.\
         \n  ,\
         \n1 | > .foo {a: b}\
         \n  | ^^^^^^\
         \n  \'\
         \n  input.scss 1:1  root stylesheet",
    );
}
