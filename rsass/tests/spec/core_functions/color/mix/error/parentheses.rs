//! Tests auto-converted from "sass-spec/spec/core_functions/color/mix/error/parentheses.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("parentheses")
}

#[test]
#[ignore] // wrong error
fn test() {
    assert_eq!(
        runner()
            .err("a {b: mix(red, blue, $method: lch (decreasing hue))}\n"),
        "DEPRECATION WARNING [global-builtin]: Global built-in functions are deprecated and will be removed in Dart Sass 3.0.0.\
         \nUse color.mix instead.\n\
         \nMore info and automated migrator: https://sass-lang.com/d/import\n\
         \n  ,\
         \n1 | a {b: mix(red, blue, $method: lch (decreasing hue))}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n    input.scss 1:7  root stylesheet\n\
         \nError: $method: (decreasing hue) is not a string.\
         \n  ,\
         \n1 | a {b: mix(red, blue, $method: lch (decreasing hue))}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 1:7  root stylesheet",
    );
}
