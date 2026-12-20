//! Tests auto-converted from "sass-spec/spec/css/functions/special/error.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("error")
}

mod lowercase {
    use super::runner;

    mod prefixed {
        use super::runner;

        mod expression {
            use super::runner;

            #[test]
            #[ignore] // wrong error
            fn punctuation() {
                assert_eq!(
        runner().err(
            "a {b: -c-expression(@#$%^&*({[]})_-+=|\\\\:\"\"\'\'<>,.?/)}\n"
        ),
        "Error: expected \")\".\
         \n  ,\
         \n1 | a {b: -c-expression(@#$%^&*({[]})_-+=|\\\\:\"\"\'\'<>,.?/)}\
         \n  |                     ^\
         \n  \'\
         \n  input.scss 1:21  root stylesheet",
    );
            }
        }
        #[test]
        #[ignore] // missing error
        fn progid() {
            assert_eq!(
                runner().err("a {b: -c-progid:d(0)}\n"),
                "Error: expected \";\".\
         \n  ,\
         \n1 | a {b: -c-progid:d(0)}\
         \n  |                ^\
         \n  \'\
         \n  input.scss 1:16  root stylesheet",
            );
        }
    }
    mod url {
        use super::runner;

        #[test]
        #[ignore] // wrong error
        fn punctuation() {
            assert_eq!(
                runner().err("a {b: -c-url(http://d.e/f!g)}\n"),
                "Error: expected \")\".\
         \n  ,\
         \n1 | a {b: -c-url(http://d.e/f!g)}\
         \n  |                  ^\
         \n  \'\
         \n  input.scss 1:18  root stylesheet",
            );
        }
    }
}
mod uppercase {
    use super::runner;

    mod prefixed {
        use super::runner;

        mod expression {
            use super::runner;

            #[test]
            fn punctuation() {
                assert_eq!(
        runner().err(
            "a {b: -c-EXPRESSIOn(@#$%^&*({[]})_-+=|\\\\:\"\"\'\'<>,.?/)}\n"
        ),
        "Error: expected \")\".\
         \n  ,\
         \n1 | a {b: -c-EXPRESSIOn(@#$%^&*({[]})_-+=|\\\\:\"\"\'\'<>,.?/)}\
         \n  |                     ^\
         \n  \'\
         \n  input.scss 1:21  root stylesheet",
    );
            }
        }
        #[test]
        #[ignore] // missing error
        fn progid() {
            assert_eq!(
                runner().err("a {b: -c-PROGID:d(0)}\n"),
                "Error: expected \";\".\
         \n  ,\
         \n1 | a {b: -c-PROGID:d(0)}\
         \n  |                ^\
         \n  \'\
         \n  input.scss 1:16  root stylesheet",
            );
        }
    }
    mod url {
        use super::runner;

        #[test]
        #[ignore] // wrong error
        fn punctuation() {
            assert_eq!(
                runner().err("a {b: -c-URL(http://d.e/f!g)}\n"),
                "Error: expected \")\".\
         \n  ,\
         \n1 | a {b: -c-URL(http://d.e/f!g)}\
         \n  |                  ^\
         \n  \'\
         \n  input.scss 1:18  root stylesheet",
            );
        }
    }
}
