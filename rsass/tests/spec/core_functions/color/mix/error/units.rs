//! Tests auto-converted from "sass-spec/spec/core_functions/color/mix/error/units.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("units")
}

mod weight {
    use super::runner;

    #[test]
    #[ignore] // missing error
    fn unitless() {
        assert_eq!(
            runner().err(
                "@use \"sass:color\";\
             \na {b: color.mix(#91e16f, #0144bf, 50)}\n"
            ),
            "Error: $weight: Expected 50 to have unit %.\
         \n  ,\
         \n2 | a {b: color.mix(#91e16f, #0144bf, 50)}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 2:7  root stylesheet",
        );
    }
    #[test]
    #[ignore] // missing error
    fn unknown() {
        assert_eq!(
            runner().err(
                "@use \"sass:color\";\
             \na {b: color.mix(#91e16f, #0144bf, 50px)}\n"
            ),
            "Error: $weight: Expected 50px to have unit %.\
         \n  ,\
         \n2 | a {b: color.mix(#91e16f, #0144bf, 50px)}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 2:7  root stylesheet",
        );
    }
}
