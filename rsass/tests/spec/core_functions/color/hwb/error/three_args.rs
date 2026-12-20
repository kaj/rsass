//! Tests auto-converted from "sass-spec/spec/core_functions/color/hwb/error/three_args.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("three_args")
}

mod test_type {
    use super::runner;

    #[test]
    #[ignore] // wrong error
    fn blackness() {
        assert_eq!(
            runner().err(
                "@use \"sass:color\";\
             \na {b: color.hwb(0, 100%, \"foo\")}\n"
            ),
            "Error: Expected blackness channel to be a number, was \"foo\".\
         \n  ,\
         \n2 | a {b: color.hwb(0, 100%, \"foo\")}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 2:7  root stylesheet",
        );
    }
    #[test]
    #[ignore] // wrong error
    fn hue() {
        assert_eq!(
            runner().err(
                "@use \"sass:color\";\
             \na {b: color.hwb(\"foo\", 100%, 50%)}\n"
            ),
            "Error: Expected hue channel to be a number, was \"foo\".\
         \n  ,\
         \n2 | a {b: color.hwb(\"foo\", 100%, 50%)}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 2:7  root stylesheet",
        );
    }
    #[test]
    #[ignore] // wrong error
    fn whiteness() {
        assert_eq!(
            runner().err(
                "@use \"sass:color\";\
             \na {b: color.hwb(0, \"foo\", 50%)}\n"
            ),
            "Error: Expected whiteness channel to be a number, was \"foo\".\
         \n  ,\
         \n2 | a {b: color.hwb(0, \"foo\", 50%)}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 2:7  root stylesheet",
        );
    }
}
mod units {
    use super::runner;

    mod hue {
        use super::runner;

        #[test]
        #[ignore] // wrong error
        fn non_angle() {
            assert_eq!(
                runner().err(
                    "@use \"sass:color\";\
             \na {b: color.hwb(1in, 30%, 40%)}\n"
                ),
                "Error: Expected 1in to have an angle unit (deg, grad, rad, turn).\
         \n  ,\
         \n2 | a {b: color.hwb(1in, 30%, 40%)}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 2:7  root stylesheet",
            );
        }
    }
}
