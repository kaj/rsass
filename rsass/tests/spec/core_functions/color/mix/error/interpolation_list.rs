//! Tests auto-converted from "sass-spec/spec/core_functions/color/mix/error/interpolation_list.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("interpolation_list")
}

#[test]
#[ignore] // wrong error
fn quoted() {
    assert_eq!(
        runner().err("a {b: mix(red, blue, $method: \"hsl longer hue\")}\n"),
        "DEPRECATION WARNING [global-builtin]: Global built-in functions are deprecated and will be removed in Dart Sass 3.0.0.\
         \nUse color.mix instead.\n\
         \nMore info and automated migrator: https://sass-lang.com/d/import\n\
         \n  ,\
         \n1 | a {b: mix(red, blue, $method: \"hsl longer hue\")}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n    input.scss 1:7  root stylesheet\n\
         \nError: $method: Expected \"hsl longer hue\" to be an unquoted string.\
         \n  ,\
         \n1 | a {b: mix(red, blue, $method: \"hsl longer hue\")}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 1:7  root stylesheet",
    );
}
#[test]
#[ignore] // wrong error
fn separator() {
    assert_eq!(
        runner().err("a {b: mix(red, blue, $method: hsl, longer hue)}\n"),
        "Error: Positional arguments must come before keyword arguments.\
         \n  ,\
         \n1 | a {b: mix(red, blue, $method: hsl, longer hue)}\
         \n  |                                    ^^^^^^^^^^\
         \n  \'\
         \n  input.scss 1:36  root stylesheet",
    );
}
#[test]
#[ignore] // wrong error
fn slash() {
    assert_eq!(
        runner().err("a {b: mix(red, blue, $method: hsl/longer/hue)}\n"),
        "DEPRECATION WARNING [global-builtin]: Global built-in functions are deprecated and will be removed in Dart Sass 3.0.0.\
         \nUse color.mix instead.\n\
         \nMore info and automated migrator: https://sass-lang.com/d/import\n\
         \n  ,\
         \n1 | a {b: mix(red, blue, $method: hsl/longer/hue)}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n    input.scss 1:7  root stylesheet\n\
         \nError: $method: Expected a space-separated list, was (hsl / longer / hue)\
         \n  ,\
         \n1 | a {b: mix(red, blue, $method: hsl/longer/hue)}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 1:7  root stylesheet",
    );
}
