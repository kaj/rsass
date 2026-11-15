//! Tests auto-converted from "sass-spec/spec/operators/minus.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("minus")
}

mod error {
    use super::runner;

    mod syntax {
        use super::runner;

        mod whitespace {
            use super::runner;

            mod left {
                use super::runner;

                #[test]
                #[ignore] // missing error
                fn newline() {
                    assert_eq!(
                        runner().err(
                            "a {b: c\
             \n-(d)}\n"
                        ),
                        "Error: This operation could either be parsed as:\n\
         \n    c - (d)\n\
         \nor:\n\
         \n    c (-(d))\n\
         \nAdd a space after - to make it a binary operation or wrap it in parentheses to\
         \nmake it a unary operation.\n\
         \nMore info and automated migrator: https://sass-lang.com/d/strict-unary\
         \n  ,\
         \n1 |   a {b: c\
         \n  | ,-------^\
         \n2 | | -(d)}\
         \n  | \'----^\
         \n  \'\
         \n  input.scss 1:7  root stylesheet",
                    );
                }
                #[test]
                #[ignore] // missing error
                fn space() {
                    assert_eq!(
                        runner().err("a {b: c -(d)}\n"),
                        "Error: This operation could either be parsed as:\n\
         \n    c - (d)\n\
         \nor:\n\
         \n    c (-(d))\n\
         \nAdd a space after - to make it a binary operation or wrap it in parentheses to\
         \nmake it a unary operation.\n\
         \nMore info and automated migrator: https://sass-lang.com/d/strict-unary\
         \n  ,\
         \n1 | a {b: c -(d)}\
         \n  |       ^^^^^^\
         \n  \'\
         \n  input.scss 1:7  root stylesheet",
                    );
                }
                #[test]
                #[ignore] // missing error
                fn tab() {
                    assert_eq!(
                        runner().err("a {b: c\t-(d)}\n"),
                        "Error: This operation could either be parsed as:\n\
         \n    c - (d)\n\
         \nor:\n\
         \n    c (-(d))\n\
         \nAdd a space after - to make it a binary operation or wrap it in parentheses to\
         \nmake it a unary operation.\n\
         \nMore info and automated migrator: https://sass-lang.com/d/strict-unary\
         \n  ,\
         \n1 | a {b: c    -(d)}\
         \n  |       ^^^^^^^^^\
         \n  \'\
         \n  input.scss 1:7  root stylesheet",
                    );
                }
            }
        }
    }
}
mod syntax {
    use super::runner;

    mod comment {
        use super::runner;

        #[test]
        fn both() {
            assert_eq!(
                runner().ok("a {b: c/**/-/**/d}\n"),
                "a {\
         \n  b: c-d;\
         \n}\n"
            );
        }
        #[test]
        fn left() {
            assert_eq!(
                runner().ok("a {b: c/**/-(d)}\n"),
                "a {\
         \n  b: c-d;\
         \n}\n"
            );
        }
        #[test]
        fn right() {
            assert_eq!(
                runner().ok("a {b: (c)-/**/d}\n"),
                "a {\
         \n  b: c-d;\
         \n}\n"
            );
        }
    }
    mod whitespace {
        use super::runner;

        #[test]
        fn both() {
            assert_eq!(
                runner().ok("a {b: c - d}\n"),
                "a {\
         \n  b: c-d;\
         \n}\n"
            );
        }
        #[test]
        fn neither() {
            assert_eq!(
                runner().ok("a {b: (c)-(d)}\n"),
                "a {\
         \n  b: c-d;\
         \n}\n"
            );
        }
        #[test]
        fn right() {
            assert_eq!(
                runner().ok("a {b: (c)- d}\n"),
                "a {\
         \n  b: c-d;\
         \n}\n"
            );
        }
    }
}
