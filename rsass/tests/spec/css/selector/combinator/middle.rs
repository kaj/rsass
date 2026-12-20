//! Tests auto-converted from "sass-spec/spec/css/selector/combinator/middle.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("middle")
}

mod single {
    use super::runner;

    #[test]
    fn child() {
        assert_eq!(
            runner().ok("a > b {c: d}\n"),
            "a > b {\
         \n  c: d;\
         \n}\n"
        );
    }
    #[test]
    fn next_sibling() {
        assert_eq!(
            runner().ok("a + b {c: d}\n"),
            "a + b {\
         \n  c: d;\
         \n}\n"
        );
    }
    #[test]
    fn sibling() {
        assert_eq!(
            runner().ok("a ~ b {c: d}\n"),
            "a ~ b {\
         \n  c: d;\
         \n}\n"
        );
    }
}
