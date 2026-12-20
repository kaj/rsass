//! Tests auto-converted from "sass-spec/spec/core_functions/color/mix/error/rectangular_space_with_method.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("rectangular_space_with_method")
}

#[test]
#[ignore] // wrong error
fn test() {
    assert_eq!(
        runner().err("a {b: mix(red, blue, $method: srgb longer hue)}\n"),
        "DEPRECATION WARNING [global-builtin]: Global built-in functions are deprecated and will be removed in Dart Sass 3.0.0.\
         \nUse color.mix instead.\n\
         \nMore info and automated migrator: https://sass-lang.com/d/import\n\
         \n  ,\
         \n1 | a {b: mix(red, blue, $method: srgb longer hue)}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n    input.scss 1:7  root stylesheet\n\
         \nError: $method: Hue interpolation method \"HueInterpolationMethod.longer hue\" may not be set for rectangular color space srgb.\
         \n  ,\
         \n1 | a {b: mix(red, blue, $method: srgb longer hue)}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 1:7  root stylesheet",
    );
}
