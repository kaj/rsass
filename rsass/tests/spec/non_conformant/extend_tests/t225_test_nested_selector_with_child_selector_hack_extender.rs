//! Tests auto-converted from "sass-spec/spec/non_conformant/extend-tests/225_test_nested_selector_with_child_selector_hack_extender.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd(
        "225_test_nested_selector_with_child_selector_hack_extender",
    )
}

#[test]
#[ignore] // wrong error
fn test() {
    assert_eq!(
        runner().err(
            ".foo .bar {a: b}\
             \n> foo bar {@extend .bar}\n"
        ),
        "Error: This selector is invalid CSS and can\'t be an extender.\
         \n  ,\
         \n2 | > foo bar {@extend .bar}\
         \n  | ^^^^^^^^^ invalid selector\
         \n  |            ============ @extend rule\
         \n  \'\
         \n  input.scss 2:1  root stylesheet",
    );
}
