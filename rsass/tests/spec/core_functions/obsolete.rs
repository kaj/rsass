//! Tests auto-converted from "sass-spec/spec/core_functions/obsolete.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("obsolete")
}

mod meta {
    use super::runner;

    #[test]
    fn feature_exists() {
        assert_eq!(
            runner().err(
                "@use \"sass:meta\";\
             \na {b: meta.feature-exists(c)}\n"
            ),
            "Error: Undefined function.\
         \n  ,\
         \n2 | a {b: meta.feature-exists(c)}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 2:7  root stylesheet",
        );
    }
}
