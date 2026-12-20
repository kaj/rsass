//! Tests auto-converted from "sass-spec/spec/css/functions/special/prefixed/uppercase.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("uppercase")
}

mod calc {
    use super::runner;

    #[test]
    #[ignore] // wrong result
    fn interpolation() {
        assert_eq!(
            runner().ok("a {b: -A-CALC(#{0})}\n"),
            "a {\
         \n  b: -a-calc(0);\
         \n}\n"
        );
    }
    #[test]
    #[ignore] // wrong result
    fn number() {
        assert_eq!(
            runner().ok("a {b: -A-CALC(0)}\n"),
            "a {\
         \n  b: -a-calc(0);\
         \n}\n"
        );
    }
    #[test]
    #[ignore] // unexepected error
    fn punctuation() {
        assert_eq!(
            runner().ok(
                "a {b: -A-CALC(@#$%^&*({[]})_-+=|\\\\:\"\"\'\'<>,.?/)}\n"
            ),
            "a {\
         \n  b: -a-calc(@#$%^&*({[]})_-+=|\\\\:\"\"\'\'<>,.?/);\
         \n}\n"
        );
    }
    #[test]
    #[ignore] // unexepected error
    fn script_like() {
        assert_eq!(
            runner().ok("a {b: -A-CALC($c)}\n"),
            "a {\
         \n  b: -a-calc($c);\
         \n}\n"
        );
    }
}
mod element {
    use super::runner;

    #[test]
    #[ignore] // wrong result
    fn interpolation() {
        assert_eq!(
            runner().ok("a {b: -C-ELEMENT(#{0})}\n"),
            "a {\
         \n  b: -c-element(0);\
         \n}\n"
        );
    }
    #[test]
    #[ignore] // wrong result
    fn number() {
        assert_eq!(
            runner().ok("a {b: -C-ELEMENT(0)}\n"),
            "a {\
         \n  b: -c-element(0);\
         \n}\n"
        );
    }
    #[test]
    #[ignore] // unexepected error
    fn punctuation() {
        assert_eq!(
            runner().ok(
                "a {b: -C-ELEMENT(@#$%^&*({[]})_-+=|\\\\:\"\"\'\'<>,.?/)}\n"
            ),
            "a {\
         \n  b: -c-element(@#$%^&*({[]})_-+=|\\\\:\"\"\'\'<>,.?/);\
         \n}\n"
        );
    }
    #[test]
    #[ignore] // unexepected error
    fn script_like() {
        assert_eq!(
            runner().ok("a {b: -C-ELEMENT($d)}\n"),
            "a {\
         \n  b: -c-element($d);\
         \n}\n"
        );
    }
}
mod url {
    use super::runner;

    #[test]
    fn interpolation() {
        assert_eq!(
            runner().ok("a {b: -C-URL(#{0})}\n"),
            "a {\
         \n  b: -C-URL(0);\
         \n}\n"
        );
    }
    #[test]
    fn number() {
        assert_eq!(
            runner().ok("a {b: -C-URL(0)}\n"),
            "a {\
         \n  b: -C-URL(0);\
         \n}\n"
        );
    }
    #[test]
    fn script() {
        assert_eq!(
            runner().ok("$a: b;\
             \nc {d: -E-URL($a)}\n"),
            "c {\
         \n  d: -E-URL(b);\
         \n}\n"
        );
    }
}
