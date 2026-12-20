//! Tests auto-converted from "sass-spec/spec/values/lists/slash.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("slash")
}

mod functions {
    use super::runner;

    #[test]
    fn length() {
        assert_eq!(
            runner().ok("@use \"sass:list\";\
             \na {b: list.length(c / d / e / f / g)}\n"),
            "a {\
         \n  b: 5;\
         \n}\n"
        );
    }
    #[test]
    fn nth() {
        assert_eq!(
            runner().ok("@use \"sass:list\";\
             \na {b: list.nth(c / d / e / f / g, 3)}\n"),
            "a {\
         \n  b: e;\
         \n}\n"
        );
    }
}
mod output {
    use super::runner;

    #[test]
    fn bracketed_slash() {
        assert_eq!(
        runner().ok(
            "@use \"sass:list\";\
             \n// CSS doesn\'t use slash-separated bracketed lists, but Sass supports them in\
             \n// case one day that changes.\
             \na {b: [c / d / e / f]}\n"
        ),
        "a {\
         \n  b: [c / d / e / f];\
         \n}\n"
    );
    }
    mod nested {
        use super::runner;

        mod comma_in {
            use super::runner;

            #[test]
            fn slash() {
                assert_eq!(
                    runner().ok("@use \"sass:list\";\
             \na {b: (c, d) / (e, f)}\n"),
                    "a {\
         \n  b: c, d / e, f;\
         \n}\n"
                );
            }
        }
        mod test_in {
            use super::runner;

            #[test]
            fn comma() {
                assert_eq!(
                    runner().ok("@use \"sass:list\";\
             \n@use \"sass:meta\";\
             \na {\
             \n  $result: b / c, d / e;\
             \n  value: $result;\
             \n  inspect: meta.inspect($result);\
             \n}\n"),
                    "a {\
         \n  value: b / c, d / e;\
         \n  inspect: b / c, d / e;\
         \n}\n"
                );
            }
            #[test]
            fn slash() {
                assert_eq!(
                    runner().ok("@use \"sass:list\";\
             \na {b: (c / d) / (e / f)}\n"),
                    "a {\
         \n  b: c / d / e / f;\
         \n}\n"
                );
            }
            #[test]
            fn space() {
                assert_eq!(
                    runner().ok("@use \"sass:list\";\
             \na {b: (c / d) (e / f)}\n"),
                    "a {\
         \n  b: c / d e / f;\
         \n}\n"
                );
            }
        }
        mod outside {
            use super::runner;

            #[test]
            fn space() {
                assert_eq!(
                    runner().ok("@use \"sass:list\";\
             \n@use \"sass:meta\";\
             \na {\
             \n  $result: b c / d e;\
             \n  value: $result;\
             \n  inspect: meta.inspect($result);\
             \n}\n"),
                    "a {\
         \n  value: b c / d e;\
         \n  inspect: b c / d e;\
         \n}\n"
                );
            }
        }
    }
}
mod syntax {
    use super::runner;

    mod empty {
        use super::runner;

        #[test]
        #[ignore] // wrong result
        fn multiple_empty() {
            assert_eq!(
                runner().ok("a {b: c / / / / d}\n"),
                "a {\
         \n  b: c / / / / d;\
         \n}\n"
            );
        }
        #[test]
        #[ignore] // wrong result
        fn multiple_non_empty() {
            assert_eq!(
                runner().ok("a {b: c / / d / e /f}\n"),
                "a {\
         \n  b: c / / d / e / f;\
         \n}\n"
            );
        }
        #[test]
        #[ignore] // wrong result
        fn single() {
            assert_eq!(
                runner().ok("a {b: c / / d}\n"),
                "a {\
         \n  b: c / / d;\
         \n}\n"
            );
        }
    }
    mod error {
        use super::runner;

        mod empty {
            use super::runner;

            mod bracketed {
                use super::runner;

                mod comma {
                    use super::runner;

                    #[test]
                    #[ignore] // missing error
                    fn both() {
                        assert_eq!(
                            runner().err(
                                "a {\
             \n  b: [/, c];\
             \n}\n"
                            ),
                            "Error: Expected expression.\
         \n  ,\
         \n2 |   b: [/, c];\
         \n  |        ^\
         \n  \'\
         \n  input.scss 2:8  root stylesheet",
                        );
                    }
                    #[test]
                    #[ignore] // missing error
                    fn test_final() {
                        assert_eq!(
                            runner().err(
                                "a {\
             \n  b: [c /, d];\
             \n}\n"
                            ),
                            "Error: Expected expression.\
         \n  ,\
         \n2 |   b: [c /, d];\
         \n  |          ^\
         \n  \'\
         \n  input.scss 2:10  root stylesheet",
                        );
                    }
                }
                mod single {
                    use super::runner;

                    #[test]
                    #[ignore] // wrong error
                    fn both() {
                        assert_eq!(
                            runner().err(
                                "a {\
             \n  b: [/];\
             \n}\n"
                            ),
                            "Error: Expected expression.\
         \n  ,\
         \n2 |   b: [/];\
         \n  |        ^\
         \n  \'\
         \n  input.scss 2:8  root stylesheet",
                        );
                    }
                    #[test]
                    #[ignore] // missing error
                    fn test_final() {
                        assert_eq!(
                            runner().err(
                                "a {\
             \n  b: [c /];\
             \n}\n"
                            ),
                            "Error: Expected expression.\
         \n  ,\
         \n2 |   b: [c /];\
         \n  |          ^\
         \n  \'\
         \n  input.scss 2:10  root stylesheet",
                        );
                    }
                }
            }
            #[test]
            #[ignore] // wrong error
            fn no_whitespace() {
                assert_eq!(
        runner().err(
            "// This is parsed as a silent comment in SCSS, although it\'s allowed in plain\
             \n// CSS.\
             \na {\
             \n  b: [c // d];\
             \n}\n"
        ),
        "Error: expected \"]\".\
         \n  ,\
         \n4 |   b: [c // d];\
         \n  |               ^\
         \n  \'\
         \n  input.scss 4:15  root stylesheet",
    );
            }
            mod parens {
                use super::runner;

                mod comma {
                    use super::runner;

                    #[test]
                    #[ignore] // missing error
                    fn both() {
                        assert_eq!(
                            runner().err(
                                "a {\
             \n  b: (/, c);\
             \n}\n"
                            ),
                            "Error: Expected expression.\
         \n  ,\
         \n2 |   b: (/, c);\
         \n  |        ^\
         \n  \'\
         \n  input.scss 2:8  root stylesheet",
                        );
                    }
                    #[test]
                    #[ignore] // missing error
                    fn test_final() {
                        assert_eq!(
                            runner().err(
                                "a {\
             \n  b: (c /, d);\
             \n}\n"
                            ),
                            "Error: Expected expression.\
         \n  ,\
         \n2 |   b: (c /, d);\
         \n  |          ^\
         \n  \'\
         \n  input.scss 2:10  root stylesheet",
                        );
                    }
                }
                mod single {
                    use super::runner;

                    #[test]
                    #[ignore] // wrong error
                    fn both() {
                        assert_eq!(
                            runner().err(
                                "a {\
             \n  b: (/);\
             \n}\n"
                            ),
                            "Error: Expected expression.\
         \n  ,\
         \n2 |   b: (/);\
         \n  |        ^\
         \n  \'\
         \n  input.scss 2:8  root stylesheet",
                        );
                    }
                    #[test]
                    #[ignore] // missing error
                    fn test_final() {
                        assert_eq!(
                            runner().err(
                                "a {\
             \n  b: (c /);\
             \n}\n"
                            ),
                            "Error: Expected expression.\
         \n  ,\
         \n2 |   b: (c /);\
         \n  |          ^\
         \n  \'\
         \n  input.scss 2:10  root stylesheet",
                        );
                    }
                }
            }
            mod unbracketed {
                use super::runner;

                mod comma {
                    use super::runner;

                    #[test]
                    #[ignore] // missing error
                    fn both() {
                        assert_eq!(
                            runner().err(
                                "a {\
             \n  b: /, c;\
             \n}\n"
                            ),
                            "Error: Expected expression.\
         \n  ,\
         \n2 |   b: /, c;\
         \n  |       ^\
         \n  \'\
         \n  input.scss 2:7  root stylesheet",
                        );
                    }
                    #[test]
                    #[ignore] // missing error
                    fn test_final() {
                        assert_eq!(
                            runner().err(
                                "a {\
             \n  b: c /, d;\
             \n}\n"
                            ),
                            "Error: Expected expression.\
         \n  ,\
         \n2 |   b: c /, d;\
         \n  |         ^\
         \n  \'\
         \n  input.scss 2:9  root stylesheet",
                        );
                    }
                }
                mod single {
                    use super::runner;

                    #[test]
                    #[ignore] // wrong error
                    fn both() {
                        assert_eq!(
                            runner().err(
                                "a {\
             \n  b: /;\
             \n}\n"
                            ),
                            "Error: Expected expression.\
         \n  ,\
         \n2 |   b: /;\
         \n  |       ^\
         \n  \'\
         \n  input.scss 2:7  root stylesheet",
                        );
                    }
                    #[test]
                    #[ignore] // missing error
                    fn test_final() {
                        assert_eq!(
                            runner().err(
                                "a {\
             \n  b: c /;\
             \n}\n"
                            ),
                            "Error: Expected expression.\
         \n  ,\
         \n2 |   b: c /;\
         \n  |         ^\
         \n  \'\
         \n  input.scss 2:9  root stylesheet",
                        );
                    }
                }
            }
        }
    }
}
