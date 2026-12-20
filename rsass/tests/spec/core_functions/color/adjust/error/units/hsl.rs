//! Tests auto-converted from "sass-spec/spec/core_functions/color/adjust/error/units/hsl.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("hsl")
}

mod alpha {
    use super::runner;

    #[test]
    #[ignore] // missing error
    fn unknown() {
        assert_eq!(
            runner().err(
                "@use \"sass:color\";\
             \na {b: color.adjust(red, $alpha: -0.3px)}\n"
            ),
            "Error: $alpha: Expected -0.3px to have unit \"%\" or no units.\
         \n  ,\
         \n2 | a {b: color.adjust(red, $alpha: -0.3px)}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 2:7  root stylesheet",
        );
    }
}
mod hue {
    use super::runner;

    #[test]
    #[ignore] // missing error
    fn unknown() {
        assert_eq!(
            runner().err(
                "@use \"sass:color\";\
             \na {b: color.adjust(red, $hue: 60in)}\n"
            ),
            "Error: $hue: Expected 60in to have an angle unit (deg, grad, rad, turn).\
         \n  ,\
         \n2 | a {b: color.adjust(red, $hue: 60in)}\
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
             \na {b: color.adjust(red, $lightness: 10in)}\n"
            ),
            "Error: $lightness: Expected 10in to have unit \"%\" or no units.\
         \n  ,\
         \n2 | a {b: color.adjust(red, $lightness: 10in)}\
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
             \na {b: color.adjust(red, $saturation: -10in)}\n"
            ),
            "Error: $saturation: Expected -10in to have unit \"%\" or no units.\
         \n  ,\
         \n2 | a {b: color.adjust(red, $saturation: -10in)}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 2:7  root stylesheet",
        );
    }
}
