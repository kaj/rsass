//! Tests auto-converted from "sass-spec/spec/core_functions/color/mix/error/extra_character_start.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("extra_character_start")
}

#[test]
#[ignore] // wrong error
fn test() {
    assert_eq!(
        runner().err("a {b: mix(red, blue, $method: ,hsl longer hue)}\n"),
        "Error: Expected expression.\
         \n  ,\
         \n1 | a {b: mix(red, blue, $method: ,hsl longer hue)}\
         \n  |                               ^\
         \n  \'\
         \n  input.scss 1:31  root stylesheet",
    );
}
