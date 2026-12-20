//! Tests auto-converted from "sass-spec/spec/core_functions/color/alpha.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("alpha")
}

mod color {
    use super::runner;

    #[test]
    fn max() {
        assert_eq!(
            runner().ok("@use \"sass:color\";\
             \na {b: color.alpha(red)}\n"),
            "a {\
         \n  b: 1;\
         \n}\n"
        );
    }
    #[test]
    fn middle() {
        assert_eq!(
            runner().ok("@use \"sass:color\";\
             \na {b: color.alpha(rgba(red, 0.42))}\n"),
            "a {\
         \n  b: 0.42;\
         \n}\n"
        );
    }
    #[test]
    fn min() {
        assert_eq!(
            runner().ok("@use \"sass:color\";\
             \na {b: color.alpha(rgba(red, 0))}\n"),
            "a {\
         \n  b: 0;\
         \n}\n"
        );
    }
    #[test]
    fn named() {
        assert_eq!(
            runner().ok("@use \"sass:color\";\
             \na {b: color.alpha($color: rgba(red, 0.73))}\n"),
            "a {\
         \n  b: 0.73;\
         \n}\n"
        );
    }
}
mod error {
    use super::runner;

    #[test]
    #[ignore] // missing error
    fn filter() {
        assert_eq!(
            runner().err(
                "@use \"sass:color\";\
             \na {b: color.alpha(c=d)}\n"
            ),
            "DEPRECATION WARNING [color-opacity]: color.alpha() is deprecated. Suggestion:\n\
         \ncolor.channel($color, \"alpha\")\n\
         \nMore info: https://sass-lang.com/d/color-opacity\n\
         \n  ,\
         \n2 | a {b: color.alpha(c=d)}\
         \n  |       ^^^^^^^^^^^^^^^^\
         \n  \'\
         \n    input.scss 2:7  root stylesheet\n\
         \nError: $color: c=d is not a color.\
         \n  ,\
         \n2 | a {b: color.alpha(c=d)}\
         \n  |       ^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 2:7  root stylesheet",
        );
    }
    #[test]
    #[ignore] // wrong error
    fn non_legacy() {
        assert_eq!(
            runner().err(
                "@use \"sass:color\";\
             \na {b: color.alpha(color(srgb 1 1 1))}\n"
            ),
            "Error: color.alpha() is only supported for legacy colors. Please use color.channel() instead.\
         \n  ,\
         \n2 | a {b: color.alpha(color(srgb 1 1 1))}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 2:7  root stylesheet",
        );
    }
    mod opacity {
        use super::runner;

        #[test]
        #[ignore] // missing error
        fn number() {
            assert_eq!(
                runner().err(
                    "@use \"sass:color\";\
             \na {b: color.opacity(1)}\n"
                ),
                "DEPRECATION WARNING [color-opacity]: color.opacity() is deprecated. Suggestion:\n\
         \ncolor.channel($color, \"alpha\")\n\
         \nMore info: https://sass-lang.com/d/color-opacity\n\
         \n  ,\
         \n2 | a {b: color.opacity(1)}\
         \n  |       ^^^^^^^^^^^^^^^^\
         \n  \'\
         \n    input.scss 2:7  root stylesheet\n\
         \nError: $color: 1 is not a color.\
         \n  ,\
         \n2 | a {b: color.opacity(1)}\
         \n  |       ^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 2:7  root stylesheet",
            );
        }
    }
    #[test]
    #[ignore] // wrong error
    fn too_few_args() {
        assert_eq!(
            runner().err(
                "@use \"sass:color\";\
             \na {b: color.alpha()}\n"
            ),
            "Error: Missing argument $color.\
         \n  ,--> input.scss\
         \n2 | a {b: color.alpha()}\
         \n  |       ^^^^^^^^^^^^^ invocation\
         \n  \'\
         \n  ,\
         \n1 | @function alpha($color) {\
         \n  |           ============= declaration\
         \n  \'\
         \n  input.scss 2:7  root stylesheet",
        );
    }
    #[test]
    #[ignore] // wrong error
    fn too_many_args() {
        assert_eq!(
            runner().err("a {b: alpha(red, green)}\n"),
            "Error: Only 1 argument allowed, but 2 were passed.\
         \n  ,\
         \n1 | a {b: alpha(red, green)}\
         \n  |       ^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 1:7  root stylesheet",
        );
    }
    #[test]
    #[ignore] // wrong error
    fn test_type() {
        assert_eq!(
            runner().err(
                "@use \"sass:color\";\
             \na {b: color.alpha(1)}\n"
            ),
            "DEPRECATION WARNING [color-opacity]: color.alpha() is deprecated. Suggestion:\n\
         \ncolor.channel($color, \"alpha\")\n\
         \nMore info: https://sass-lang.com/d/color-opacity\n\
         \n  ,\
         \n2 | a {b: color.alpha(1)}\
         \n  |       ^^^^^^^^^^^^^^\
         \n  \'\
         \n    input.scss 2:7  root stylesheet\n\
         \nError: $color: 1 is not a color.\
         \n  ,\
         \n2 | a {b: color.alpha(1)}\
         \n  |       ^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 2:7  root stylesheet",
        );
    }
    mod with_module {
        use super::runner;

        #[test]
        #[ignore] // missing error
        fn test_type() {
            assert_eq!(
                runner().err(
                    "@use \"sass:color\";\
             \na {b: color.opacity(var(--c))}\n"
                ),
                "DEPRECATION WARNING [color-opacity]: color.opacity() is deprecated. Suggestion:\n\
         \ncolor.channel($color, \"alpha\")\n\
         \nMore info: https://sass-lang.com/d/color-opacity\n\
         \n  ,\
         \n2 | a {b: color.opacity(var(--c))}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n    input.scss 2:7  root stylesheet\n\
         \nError: $color: var(--c) is not a color.\
         \n  ,\
         \n2 | a {b: color.opacity(var(--c))}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 2:7  root stylesheet",
            );
        }
    }
}
mod opacity {
    use super::runner;

    #[test]
    fn filter() {
        assert_eq!(
            runner().ok("a {b: opacity(10%)}\n"),
            "a {\
         \n  b: opacity(10%);\
         \n}\n"
        );
    }
    #[test]
    fn named() {
        assert_eq!(
            runner().ok("@use \"sass:color\";\
             \na {b: color.opacity($color: rgba(red, 0.2))}\n"),
            "a {\
         \n  b: 0.2;\
         \n}\n"
        );
    }
    #[test]
    fn positional() {
        assert_eq!(
            runner().ok("@use \"sass:color\";\
             \na {b: color.opacity(rgba(red, 0.2))}\n"),
            "a {\
         \n  b: 0.2;\
         \n}\n"
        );
    }
    #[test]
    fn with_calc() {
        assert_eq!(
            runner().ok("a {b: opacity(calc(1 + 2))}\n"),
            "a {\
         \n  b: opacity(3);\
         \n}\n"
        );
    }
    #[test]
    fn with_css_var() {
        assert_eq!(
            runner().ok("a {b: opacity(var(--c))}\n"),
            "a {\
         \n  b: opacity(var(--c));\
         \n}\n"
        );
    }
    #[test]
    fn with_unquoted_calc() {
        assert_eq!(
            runner().ok("@use \"sass:string\";\
             \na {b: opacity(string.unquote(\'calc(1)\'))}\n"),
            "a {\
         \n  b: opacity(calc(1));\
         \n}\n"
        );
    }
}
