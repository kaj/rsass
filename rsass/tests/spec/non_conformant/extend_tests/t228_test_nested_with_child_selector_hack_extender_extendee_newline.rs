//! Tests auto-converted from "sass-spec/spec/non_conformant/extend-tests/228_test_nested_with_child_selector_hack_extender_extendee_newline.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd(
        "228_test_nested_with_child_selector_hack_extender_extendee_newline",
    )
}

#[test]
#[ignore] // wrong error
fn test() {
    assert_eq!(
        runner().err(
            "> .foo {a: b}\
             \nflip,\
             \n> foo bar {@extend .foo}\n"
        ),
        "Error: This selector is invalid CSS.\
         \n  ,\
         \n1 | > .foo {a: b}\
         \n  | ^^^^^^\
         \n  \'\
         \n  input.scss 1:1  root stylesheet",
    );
}
