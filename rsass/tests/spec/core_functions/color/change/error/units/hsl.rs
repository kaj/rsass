//! Tests auto-converted from "sass-spec/spec/core_functions/color/change/error/units/hsl.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("hsl")
}

mod hue {
    use super::runner;

    #[test]
    #[ignore] // missing error
    fn unknown() {
        assert_eq!(
            runner().err(
                "@use \"sass:color\";\
             \na {b: color.change(red, $hue: 60in)}\n"
            ),
            "Error: Expected 60in to have an angle unit (deg, grad, rad, turn).\
         \n  ,\
         \n2 | a {b: color.change(red, $hue: 60in)}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 2:7  root stylesheet",
        );
    }
}
mod lightness {
    use super::runner;

    #[test]
    #[ignore] // missing error
    fn unknown() {
        assert_eq!(
            runner().err(
                "@use \"sass:color\";\
             \na {b: color.change(red, $lightness: 30in)}\n"
            ),
            "Error: $lightness: Expected 30in to have unit \"%\" or no units.\
         \n  ,\
         \n2 | a {b: color.change(red, $lightness: 30in)}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 2:7  root stylesheet",
        );
    }
}
mod saturation {
    use super::runner;

    #[test]
    #[ignore] // missing error
    fn unknown() {
        assert_eq!(
            runner().err(
                "@use \"sass:color\";\
             \na {b: color.change(red, $saturation: 50in)}\n"
            ),
            "Error: $saturation: Expected 50in to have unit \"%\" or no units.\
         \n  ,\
         \n2 | a {b: color.change(red, $saturation: 50in)}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 2:7  root stylesheet",
        );
    }
}
