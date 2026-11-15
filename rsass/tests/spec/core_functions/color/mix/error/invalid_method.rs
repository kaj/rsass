//! Tests auto-converted from "sass-spec/spec/core_functions/color/mix/error/invalid_method.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("invalid_method")
}

#[test]
#[ignore] // wrong error
fn unsupported() {
    assert_eq!(
        runner().err(
            "// \"specified\" was a method in an earlier draft of CSS Colors 4, but it was\
             \n// dropped because it required implementations to lazily normalize hues.\
             \na {b: mix(red, blue, $method: hsl specified hue)}\n"
        ),
        "DEPRECATION WARNING [global-builtin]: Global built-in functions are deprecated and will be removed in Dart Sass 3.0.0.\
         \nUse color.mix instead.\n\
         \nMore info and automated migrator: https://sass-lang.com/d/import\n\
         \n  ,\
         \n3 | a {b: mix(red, blue, $method: hsl specified hue)}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n    input.scss 3:7  root stylesheet\n\
         \nError: $method: Unknown hue interpolation method specified.\
         \n  ,\
         \n3 | a {b: mix(red, blue, $method: hsl specified hue)}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 3:7  root stylesheet",
    );
}
#[test]
#[ignore] // wrong error
fn wrong_hue_keyword() {
    assert_eq!(
        runner().err("a {b: mix(red, blue, $method: hsl longer shade)}\n"),
        "DEPRECATION WARNING [global-builtin]: Global built-in functions are deprecated and will be removed in Dart Sass 3.0.0.\
         \nUse color.mix instead.\n\
         \nMore info and automated migrator: https://sass-lang.com/d/import\n\
         \n  ,\
         \n1 | a {b: mix(red, blue, $method: hsl longer shade)}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n    input.scss 1:7  root stylesheet\n\
         \nError: $method: Expected unquoted string \"hue\" at the end of (hsl longer shade), was shade.\
         \n  ,\
         \n1 | a {b: mix(red, blue, $method: hsl longer shade)}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 1:7  root stylesheet",
    );
}
