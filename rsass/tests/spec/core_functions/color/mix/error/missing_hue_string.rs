//! Tests auto-converted from "sass-spec/spec/core_functions/color/mix/error/missing_hue_string.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("missing_hue_string")
}

#[test]
#[ignore] // wrong error
fn test() {
    assert_eq!(
        runner().err("a {b: mix(red, blue, $method: lch decreasing)}\n"),
        "DEPRECATION WARNING [global-builtin]: Global built-in functions are deprecated and will be removed in Dart Sass 3.0.0.\
         \nUse color.mix instead.\n\
         \nMore info and automated migrator: https://sass-lang.com/d/import\n\
         \n  ,\
         \n1 | a {b: mix(red, blue, $method: lch decreasing)}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n    input.scss 1:7  root stylesheet\n\
         \nError: $method: Expected unquoted string \"hue\" after (lch decreasing).\
         \n  ,\
         \n1 | a {b: mix(red, blue, $method: lch decreasing)}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 1:7  root stylesheet",
    );
}
