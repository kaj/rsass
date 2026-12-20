//! Tests auto-converted from "sass-spec/spec/core_functions/color/change/error/units/hwb.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("hwb")
}

mod wrong {
    use super::runner;

    #[test]
    #[ignore] // wrong error
    fn blackness() {
        assert_eq!(
            runner().err(
                "@use \"sass:color\";\
             \na {b: color.change(black, $blackness: 1px)}\n"
            ),
            "Error: $blackness: Expected 1px to have unit \"%\" or no units.\
         \n  ,\
         \n2 | a {b: color.change(black, $blackness: 1px)}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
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
             \na {b: color.change(white, $whiteness: 1px)}\n"
            ),
            "Error: $whiteness: Expected 1px to have unit \"%\" or no units.\
         \n  ,\
         \n2 | a {b: color.change(white, $whiteness: 1px)}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 2:7  root stylesheet",
        );
    }
}
