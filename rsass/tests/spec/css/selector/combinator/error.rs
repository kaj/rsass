//! Tests auto-converted from "sass-spec/spec/css/selector/combinator/error.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("error")
}

mod leading {
    use super::runner;

    mod multiple {
        use super::runner;

        #[test]
        #[ignore] // missing error
        fn direct() {
            assert_eq!(
                runner().err("+ ~ a {b: c}\n"),
                "Error: expected selector.\
         \n  ,\
         \n1 | + ~ a {b: c}\
         \n  |   ^\
         \n  \'\
         \n  input.scss 1:3  root stylesheet",
            );
        }
        #[test]
        #[ignore] // missing error
        fn nested() {
            assert_eq!(
                runner().err(
                    "+ {\
             \n  ~ a {b: c}\
             \n}\n"
                ),
                "Error: The selector \"+ ~ a\" is invalid CSS.\
         \n  ,\
         \n1 | + {\
         \n  | = outer selector\
         \n2 |   ~ a {b: c}\
         \n  |   ^^^ inner selector\
         \n  \'\
         \n  input.scss 2:3  root stylesheet",
            );
        }
    }
    mod single {
        use super::runner;

        #[test]
        #[ignore] // missing error
        fn direct() {
            assert_eq!(
                runner().err("+ a {b: c}\n"),
                "Error: This selector is invalid CSS.\
         \n  ,\
         \n1 | + a {b: c}\
         \n  | ^^^\
         \n  \'\
         \n  input.scss 1:1  root stylesheet",
            );
        }
        #[test]
        #[ignore] // missing error
        fn nested() {
            assert_eq!(
                runner().err(
                    "+ {\
             \n  a {b: c}\
             \n}\n"
                ),
                "Error: This selector is invalid CSS.\
         \n  ,\
         \n2 |   a {b: c}\
         \n  |   ^\
         \n  \'\
         \n  input.scss 2:3  root stylesheet",
            );
        }
    }
}
mod middle {
    use super::runner;

    mod multiple {
        use super::runner;

        #[test]
        #[ignore] // missing error
        fn direct() {
            assert_eq!(
                runner().err("a > + b {c: d}\n"),
                "Error: expected selector.\
         \n  ,\
         \n1 | a > + b {c: d}\
         \n  |     ^\
         \n  \'\
         \n  input.scss 1:5  root stylesheet",
            );
        }
        #[test]
        #[ignore] // missing error
        fn nested() {
            assert_eq!(
                runner().err(
                    "a > {\
             \n  + b {c: d}\
             \n}\n"
                ),
                "Error: The selector \"a > + b\" is invalid CSS.\
         \n  ,\
         \n1 | a > {\
         \n  | === outer selector\
         \n2 |   + b {c: d}\
         \n  |   ^^^ inner selector\
         \n  \'\
         \n  input.scss 2:3  root stylesheet",
            );
        }
    }
}
#[test]
#[ignore] // missing error
fn only_one_bogus() {
    assert_eq!(
        runner().err("a, + b {c: d}\n"),
        "Error: This selector is invalid CSS.\
         \n  ,\
         \n1 | a, + b {c: d}\
         \n  |    ^^^\
         \n  \'\
         \n  input.scss 1:4  root stylesheet",
    );
}
mod selector_pseudo {
    use super::runner;

    mod has {
        use super::runner;

        #[test]
        #[ignore] // missing error
        fn multiple() {
            assert_eq!(
                runner().err(
                    "~ a {\
             \n  :has(+ &) {b: c}\
             \n}\n"
                ),
                "Error: The selector \"+ ~ a\" is invalid CSS.\
         \n  ,\
         \n1 | ~ a {\
         \n  | === outer selector\
         \n2 |   :has(+ &) {b: c}\
         \n  |        ^^^ inner selector\
         \n  \'\
         \n  input.scss 2:8  root stylesheet",
            );
        }
        #[test]
        #[ignore] // missing error
        fn trailing() {
            assert_eq!(
                runner().err(":has(a +) {b: c}\n"),
                "Error: expected selector.\
         \n  ,\
         \n1 | :has(a +) {b: c}\
         \n  |         ^\
         \n  \'\
         \n  input.scss 1:9  root stylesheet",
            );
        }
    }
    #[test]
    #[ignore] // missing error
    fn leading() {
        assert_eq!(
            runner().err(":is(+ a) {b: c}\n"),
            "Error: expected selector.\
         \n  ,\
         \n1 | :is(+ a) {b: c}\
         \n  |     ^\
         \n  \'\
         \n  input.scss 1:5  root stylesheet",
        );
    }
    #[test]
    #[ignore] // missing error
    fn trailing() {
        assert_eq!(
            runner().err(":is(a +) {b: c}\n"),
            "Error: expected selector.\
         \n  ,\
         \n1 | :is(a +) {b: c}\
         \n  |        ^\
         \n  \'\
         \n  input.scss 1:8  root stylesheet",
        );
    }
}
mod trailing {
    use super::runner;

    mod multiple {
        use super::runner;

        #[test]
        #[ignore] // missing error
        fn direct() {
            assert_eq!(
                runner().err("a > + {b: c}\n"),
                "Error: expected selector.\
         \n  ,\
         \n1 | a > + {b: c}\
         \n  |     ^\
         \n  \'\
         \n  input.scss 1:5  root stylesheet",
            );
        }
        #[test]
        #[ignore] // missing error
        fn nested() {
            assert_eq!(
                runner().err(
                    "a > {\
             \n  + {b: c}\
             \n}\n"
                ),
                "Error: The selector \"a > +\" is invalid CSS.\
         \n  ,\
         \n1 | a > {\
         \n  | === outer selector\
         \n2 |   + {b: c}\
         \n  |   ^ inner selector\
         \n  \'\
         \n  input.scss 2:3  root stylesheet",
            );
        }
    }
    mod single {
        use super::runner;

        #[test]
        #[ignore] // missing error
        fn direct() {
            assert_eq!(
                runner().err("a + {b: c}\n"),
                "Error: This selector is only valid for nesting and shouldn\'t have children other than\
         \nstyle rules.\
         \n  ,\
         \n1 | a + {b: c}\
         \n  | ^^^ invalid selector\
         \n  |      ==== this is not a style rule\
         \n  \'\
         \n  input.scss 1:1  root stylesheet",
            );
        }
        #[test]
        #[ignore] // missing error
        fn nested() {
            assert_eq!(
                runner().err(
                    "a {\
             \n  + {b: c}\
             \n}\n"
                ),
                "Error: This selector is only valid for nesting and shouldn\'t have children other than\
         \nstyle rules.\
         \n  ,\
         \n2 |   + {b: c}\
         \n  |   ^ invalid selector\
         \n  |      ==== this is not a style rule\
         \n  \'\
         \n  input.scss 2:3  root stylesheet",
            );
        }
    }
}
