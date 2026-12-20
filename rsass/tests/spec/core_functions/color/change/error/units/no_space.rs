//! Tests auto-converted from "sass-spec/spec/core_functions/color/change/error/units/no_space.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("no_space")
}

mod alpha {
    use super::runner;

    #[test]
    #[ignore] // missing error
    fn unknown() {
        assert_eq!(
            runner().err(
                "@use \"sass:color\";\
             \na {b: color.change(red, $alpha: 0.5px)}\n"
            ),
            "Error: $alpha: 0.5px must have no units or unit %\
         \n  ,\
         \n2 | a {b: color.change(red, $alpha: 0.5px)}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 2:7  root stylesheet",
        );
    }
}
