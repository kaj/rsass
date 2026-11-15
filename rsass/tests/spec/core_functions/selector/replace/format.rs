//! Tests auto-converted from "sass-spec/spec/core_functions/selector/replace/format.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("format")
}

mod input {
    use super::runner;

    mod multiple_extendees {
        use super::runner;

        #[test]
        fn compound() {
            assert_eq!(
                runner().ok("@use \"sass:selector\";\
             \na {b: selector.replace(\"c.d\", \"c.d\", \".e\")}\n"),
                "a {\
         \n  b: .e;\
         \n}\n"
            );
        }
        #[test]
        fn list() {
            assert_eq!(
                runner().ok("@use \"sass:selector\";\
             \na {b: selector.replace(\"c.d\", \"c, .d\", \".e\")}\n"),
                "a {\
         \n  b: .e;\
         \n}\n"
            );
        }
        #[test]
        fn list_of_compound() {
            assert_eq!(
        runner().ok(
            "@use \"sass:selector\";\
             \na {b: selector.replace(\"c.d.e.f\", \"c.d, .e.f\", \".g\")}\n"
        ),
        "a {\
         \n  b: .g;\
         \n}\n"
    );
        }
    }
    mod non_string {
        use super::runner;

        #[test]
        fn extendee() {
            assert_eq!(
                runner().ok("@use \"sass:selector\";\
             \na {b: selector.replace(\"c.d\", (c, \".d\"), \".e\")}\n"),
                "a {\
         \n  b: .e;\
         \n}\n"
            );
        }
        #[test]
        fn extender() {
            assert_eq!(
                runner().ok("@use \"sass:selector\";\
             \na {b: selector.replace(\"c\", \"c\", (d, e f))}\n"),
                "a {\
         \n  b: d, e f;\
         \n}\n"
            );
        }
        #[test]
        fn selector() {
            assert_eq!(
                runner().ok("@use \"sass:selector\";\
             \na {b: selector.replace((c, d c), \"c\", \"e\")}\n"),
                "a {\
         \n  b: e, d e;\
         \n}\n"
            );
        }
    }
}
#[test]
fn output() {
    assert_eq!(
        runner().ok("@use \"sass:selector\";\
             \n$result: selector.replace(\"c d, e f\", \"g\", \"g\");\
             \na {\
             \n  result: $result;\
             \n  structure: $result == (\"c\" \"d\", \"e\" \"f\");\
             \n}\n"),
        "a {\
         \n  result: c d, e f;\
         \n  structure: true;\
         \n}\n"
    );
}
