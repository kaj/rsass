//! Tests auto-converted from "sass-spec/spec/core_functions/math/div.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("div")
}

mod error {
    use super::runner;

    mod non_numeric {
        use super::runner;

        mod both {
            use super::runner;

            #[test]
            #[ignore] // missing error
            fn color() {
                assert_eq!(
                    runner().err(
                        "@use \"sass:math\";\
             \na {b: math.div(red, blue)}\n"
                    ),
                    "Error: Undefined operation \"red / blue\".\
         \n  ,\
         \n2 | a {b: math.div(red, blue)}\
         \n  |       ^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 2:7  root stylesheet",
                );
            }
        }
        mod denominator {
            use super::runner;

            #[test]
            #[ignore] // missing error
            fn color() {
                assert_eq!(
                    runner().err(
                        "@use \"sass:math\";\
             \na {b: math.div(6, red)}\n"
                    ),
                    "Error: Undefined operation \"6 / red\".\
         \n  ,\
         \n2 | a {b: math.div(6, red)}\
         \n  |       ^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 2:7  root stylesheet",
                );
            }
        }
        mod numerator {
            use super::runner;

            #[test]
            #[ignore] // missing error
            fn color() {
                assert_eq!(
                    runner().err(
                        "@use \"sass:math\";\
             \na {b: math.div(red, 3)}\n"
                    ),
                    "Error: Undefined operation \"red / 3\".\
         \n  ,\
         \n2 | a {b: math.div(red, 3)}\
         \n  |       ^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 2:7  root stylesheet",
                );
            }
            #[test]
            fn string() {
                assert_eq!(
                    runner().ok("@use \"sass:math\";\
             \na {b: math.div(b, 3)}\n"),
                    "a {\
         \n  b: b/3;\
         \n}\n"
                );
            }
        }
    }
    #[test]
    fn too_few_args() {
        assert_eq!(
            runner().err(
                "@use \"sass:math\";\
             \na {b: math.div(6)}\n"
            ),
            "Error: Missing argument $number2.\
         \n  ,--> input.scss\
         \n2 | a {b: math.div(6)}\
         \n  |       ^^^^^^^^^^^ invocation\
         \n  \'\
         \n  ,--> sass:math\
         \n1 | @function div($number1, $number2) {\
         \n  |           ======================= declaration\
         \n  \'\
         \n  input.scss 2:7  root stylesheet",
        );
    }
    #[test]
    fn too_many_args() {
        assert_eq!(
            runner().err(
                "@use \"sass:math\";\
             \na {b: math.div(6, 3, 1)}\n"
            ),
            "Error: Only 2 arguments allowed, but 3 were passed.\
         \n  ,--> input.scss\
         \n2 | a {b: math.div(6, 3, 1)}\
         \n  |       ^^^^^^^^^^^^^^^^^ invocation\
         \n  \'\
         \n  ,--> sass:math\
         \n1 | @function div($number1, $number2) {\
         \n  |           ======================= declaration\
         \n  \'\
         \n  input.scss 2:7  root stylesheet",
        );
    }
}
mod non_numeric {
    use super::runner;

    mod denominator {
        use super::runner;

        #[test]
        fn calculation() {
            assert_eq!(
                runner().ok("@use \"sass:math\";\
             \na {b: math.div(6, calc(1px + 1%))}\n"),
                "a {\
         \n  b: 6/calc(1px + 1%);\
         \n}\n"
            );
        }
        #[test]
        fn string() {
            assert_eq!(
                runner().ok("@use \"sass:math\";\
             \na {b: math.div(6, b)}\n"),
                "a {\
         \n  b: 6/b;\
         \n}\n"
            );
        }
    }
    mod numerator {
        use super::runner;

        #[test]
        fn calculation() {
            assert_eq!(
                runner().ok("@use \"sass:math\";\
             \na {b: math.div(calc(1px + 1%), 3)}\n"),
                "a {\
         \n  b: calc(1px + 1%)/3;\
         \n}\n"
            );
        }
    }
}
mod unit {
    use super::runner;

    #[test]
    fn compatible() {
        assert_eq!(
            runner().ok("@use \"sass:math\";\
             \na {b: math.div(6in, 3px)}\n"),
            "a {\
         \n  b: 192;\
         \n}\n"
        );
    }
    #[test]
    fn denominator() {
        assert_eq!(
            runner().ok("@use \"sass:math\";\
             \na {b: math.div(6, 3px) * 1px}\n"),
            "a {\
         \n  b: 2;\
         \n}\n"
        );
    }
    #[test]
    fn incompatible() {
        assert_eq!(
            runner().ok("@use \"sass:math\";\
             \na {b: math.div(6in, 3s) * 1s}\n"),
            "a {\
         \n  b: 2in;\
         \n}\n"
        );
    }
    #[test]
    fn numerator() {
        assert_eq!(
            runner().ok("@use \"sass:math\";\
             \na {b: math.div(6px, 3)}\n"),
            "a {\
         \n  b: 2px;\
         \n}\n"
        );
    }
    #[test]
    fn same() {
        assert_eq!(
            runner().ok("@use \"sass:math\";\
             \na {b: math.div(6px, 3px)}\n"),
            "a {\
         \n  b: 2;\
         \n}\n"
        );
    }
    #[test]
    fn unknown() {
        assert_eq!(
            runner().ok("@use \"sass:math\";\
             \na {b: math.div(6c, 3d) * 1d}\n"),
            "a {\
         \n  b: 2c;\
         \n}\n"
        );
    }
}
mod unitless {
    use super::runner;

    #[test]
    fn fraction() {
        assert_eq!(
            runner().ok("@use \"sass:math\";\
             \na {b: math.div(6, 5)}\n"),
            "a {\
         \n  b: 1.2;\
         \n}\n"
        );
    }
    #[test]
    fn named() {
        assert_eq!(
            runner().ok("@use \"sass:math\";\
             \na {b: math.div($number2: 3, $number1: 6)}\n"),
            "a {\
         \n  b: 2;\
         \n}\n"
        );
    }
    #[test]
    fn whole() {
        assert_eq!(
            runner().ok("@use \"sass:math\";\
             \na {b: math.div(6, 3)}\n"),
            "a {\
         \n  b: 2;\
         \n}\n"
        );
    }
}
