//! Tests auto-converted from "sass-spec/spec/core_functions/color/mix/error/null_method.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("null_method")
}

mod non_legacy {
    use super::runner;

    #[test]
    #[ignore] // wrong error
    fn color1() {
        assert_eq!(
            runner().err("a {b: mix(lch(20% -20 0), red)}\n"),
            "DEPRECATION WARNING [global-builtin]: Global built-in functions are deprecated and will be removed in Dart Sass 3.0.0.\
         \nUse color.mix instead.\n\
         \nMore info and automated migrator: https://sass-lang.com/d/import\n\
         \n  ,\
         \n1 | a {b: mix(lch(20% -20 0), red)}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n    input.scss 1:7  root stylesheet\n\
         \nError: $color1: To use color.mix() with non-legacy color lch(20% 0 0deg), you must provide a $method.\
         \n  ,\
         \n1 | a {b: mix(lch(20% -20 0), red)}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 1:7  root stylesheet",
        );
    }
    #[test]
    #[ignore] // wrong error
    fn color2() {
        assert_eq!(
            runner().err("a {b: mix(red, lch(20% -20 0))}\n"),
            "DEPRECATION WARNING [global-builtin]: Global built-in functions are deprecated and will be removed in Dart Sass 3.0.0.\
         \nUse color.mix instead.\n\
         \nMore info and automated migrator: https://sass-lang.com/d/import\n\
         \n  ,\
         \n1 | a {b: mix(red, lch(20% -20 0))}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n    input.scss 1:7  root stylesheet\n\
         \nError: $color2: To use color.mix() with non-legacy color lch(20% 0 0deg), you must provide a $method.\
         \n  ,\
         \n1 | a {b: mix(red, lch(20% -20 0))}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 1:7  root stylesheet",
        );
    }
}
