//! Tests auto-converted from "sass-spec/spec/core_functions/global/math.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("math")
}

#[test]
fn abs() {
    assert_eq!(
        runner().ok("a {b: abs(-1)}\n"),
        "a {\
         \n  b: 1;\
         \n}\n"
    );
}
#[test]
fn ceil() {
    assert_eq!(
        runner().ok("a {b: ceil(0.5)}\n"),
        "a {\
         \n  b: 1;\
         \n}\n"
    );
}
#[test]
fn comparable() {
    assert_eq!(
        runner().ok("a {b: comparable(1px, 1in)}\n"),
        "a {\
         \n  b: true;\
         \n}\n"
    );
}
#[test]
fn floor() {
    assert_eq!(
        runner().ok("a {b: floor(0.5)}\n"),
        "a {\
         \n  b: 0;\
         \n}\n"
    );
}
#[test]
fn max() {
    assert_eq!(
        runner().ok("a {b: max(1, 2, 3)}\n"),
        "a {\
         \n  b: 3;\
         \n}\n"
    );
}
#[test]
fn min() {
    assert_eq!(
        runner().ok("a {b: min(1, 2, 3)}\n"),
        "a {\
         \n  b: 1;\
         \n}\n"
    );
}
#[test]
fn percentage() {
    assert_eq!(
        runner().ok("a {b: percentage(0.5)}\n"),
        "a {\
         \n  b: 50%;\
         \n}\n"
    );
}
mod random {
    use super::runner;

    mod error {
        use super::runner;

        #[test]
        #[ignore] // wrong error
        fn named() {
            assert_eq!(
                runner().err("a {b: random($unknown: 5)}\n"),
                "Error: No parameter named $unknown.\
         \n  ,--> input.scss\
         \n1 | a {b: random($unknown: 5)}\
         \n  |       ^^^^^^^^^^^^^^^^^^^ invocation\
         \n  \'\
         \n  ,\
         \n1 | @function random($args...) {\
         \n  |           ================ declaration\
         \n  \'\
         \n  input.scss 1:7  root stylesheet",
            );
        }
    }
    #[test]
    fn four_args() {
        assert_eq!(
            runner().ok("a {b: random(property-scoped, 0, 100, 10)}\n"),
            "a {\
         \n  b: random(property-scoped, 0, 100, 10);\
         \n}\n"
        );
    }
    mod one_arg {
        use super::runner;

        #[test]
        fn named() {
            assert_eq!(
                runner().ok("a {b: random($limit: 5) <= 5}\n"),
                "a {\
         \n  b: true;\
         \n}\n"
            );
        }
        #[test]
        fn positional() {
            assert_eq!(
                runner().ok("a {b: random(5) <= 5}\n"),
                "a {\
         \n  b: true;\
         \n}\n"
            );
        }
    }
    #[test]
    fn three_args() {
        assert_eq!(
            runner().ok("a {b: random(0, 100, 10)}\n"),
            "a {\
         \n  b: random(0, 100, 10);\
         \n}\n"
        );
    }
    #[test]
    fn two_args() {
        assert_eq!(
            runner().ok("a {b: random(0, 100)}\n"),
            "a {\
         \n  b: random(0, 100);\
         \n}\n"
        );
    }
    #[test]
    fn zero_args() {
        assert_eq!(
            runner().ok("a {b: random() <= 1}\n"),
            "a {\
         \n  b: true;\
         \n}\n"
        );
    }
}
#[test]
fn round() {
    assert_eq!(
        runner().ok("a {b: round(0.5)}\n"),
        "a {\
         \n  b: 1;\
         \n}\n"
    );
}
#[test]
fn unit() {
    assert_eq!(
        runner().ok("a {b: unit(5px)}\n"),
        "a {\
         \n  b: \"px\";\
         \n}\n"
    );
}
#[test]
fn unitless() {
    assert_eq!(
        runner().ok("a {b: unitless(1)}\n"),
        "a {\
         \n  b: true;\
         \n}\n"
    );
}
