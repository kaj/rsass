//! Tests auto-converted from "sass-spec/spec/core_functions/color/hsl/error/three_args.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("three_args")
}

mod test_type {
    use super::runner;

    #[test]
    fn hue() {
        assert_eq!(
            runner().err(
                "a {\
             \n  b: hsl(\"foo\", 100%, 50%);\
             \n}\n"
            ),
            "Error: $hue: \"foo\" is not a number.\
         \n  ,\
         \n2 |   b: hsl(\"foo\", 100%, 50%);\
         \n  |      ^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 2:6  root stylesheet",
        );
    }
    #[test]
    fn lightness() {
        assert_eq!(
            runner().err(
                "a {\
             \n  b: hsl(0, 100%, \"foo\");\
             \n}\n"
            ),
            "Error: $lightness: \"foo\" is not a number.\
         \n  ,\
         \n2 |   b: hsl(0, 100%, \"foo\");\
         \n  |      ^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 2:6  root stylesheet",
        );
    }
    #[test]
    fn saturation() {
        assert_eq!(
            runner().err(
                "a {\
             \n  b: hsl(0, \"foo\", 50%);\
             \n}\n"
            ),
            "Error: $saturation: \"foo\" is not a number.\
         \n  ,\
         \n2 |   b: hsl(0, \"foo\", 50%);\
         \n  |      ^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 2:6  root stylesheet",
        );
    }
}
mod units {
    use super::runner;

    mod hue {
        use super::runner;

        #[test]
        #[ignore] // missing error
        fn unknown() {
            assert_eq!(
                runner().err("a {b: hsl(60in, 100%, 50%)}\n"),
                "Error: Expected 60in to have an angle unit (deg, grad, rad, turn).\
         \n  ,\
         \n1 | a {b: hsl(60in, 100%, 50%)}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 1:7  root stylesheet",
            );
        }
    }
    mod lightness {
        use super::runner;

        #[test]
        #[ignore] // missing error
        fn unitless() {
            assert_eq!(
                runner().err("a {b: hsl(0, 100%, 50)}\n"),
                "Error: $lightness: Expected 50 to have unit %.\
         \n  ,\
         \n1 | a {b: hsl(0, 100%, 50)}\
         \n  |       ^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 1:7  root stylesheet",
            );
        }
        #[test]
        #[ignore] // missing error
        fn unknown() {
            assert_eq!(
                runner().err("a {b: hsl(0, 100%, 50in)}\n"),
                "Error: $lightness: Expected 50in to have unit %.\
         \n  ,\
         \n1 | a {b: hsl(0, 100%, 50in)}\
         \n  |       ^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 1:7  root stylesheet",
            );
        }
    }
    mod saturation {
        use super::runner;

        #[test]
        #[ignore] // missing error
        fn unitless() {
            assert_eq!(
                runner().err("a {b: hsl(0, 50, 50%)}\n"),
                "Error: $saturation: Expected 50 to have unit %.\
         \n  ,\
         \n1 | a {b: hsl(0, 50, 50%)}\
         \n  |       ^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 1:7  root stylesheet",
            );
        }
        #[test]
        #[ignore] // missing error
        fn unknown() {
            assert_eq!(
                runner().err("a {b: hsl(0, 50in, 50%)}\n"),
                "Error: $saturation: Expected 50in to have unit %.\
         \n  ,\
         \n1 | a {b: hsl(0, 50in, 50%)}\
         \n  |       ^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 1:7  root stylesheet",
            );
        }
    }
}
