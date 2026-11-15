//! Tests auto-converted from "sass-spec/spec/css/selector/combinator/selector_pseudo.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("selector_pseudo")
}

mod middle {
    use super::runner;

    mod single {
        use super::runner;

        #[test]
        fn child() {
            assert_eq!(
                runner().ok(":is(a > b) {c: d}\n"),
                ":is(a > b) {\
         \n  c: d;\
         \n}\n"
            );
        }
        #[test]
        fn next_sibling() {
            assert_eq!(
                runner().ok(":is(a + b) {c: d}\n"),
                ":is(a + b) {\
         \n  c: d;\
         \n}\n"
            );
        }
        #[test]
        fn sibling() {
            assert_eq!(
                runner().ok(":is(a ~ b) {c: d}\n"),
                ":is(a ~ b) {\
         \n  c: d;\
         \n}\n"
            );
        }
    }
}
