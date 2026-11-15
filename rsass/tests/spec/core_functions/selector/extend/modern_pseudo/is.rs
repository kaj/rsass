//! Tests auto-converted from "sass-spec/spec/core_functions/selector/extend/modern_pseudo/is.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("is")
}

mod complex_target {
    use super::runner;

    #[test]
    #[ignore] // wrong result
    fn complex_extender() {
        assert_eq!(
            runner().ok("@use \"sass:selector\";\
             \na {b: selector.extend(\":is(.c .d)\", \".d\", \".e .f\")}\n"),
            "a {\
         \n  b: :is(.c :is(.d, .e .f));\
         \n}\n"
        );
    }
    #[test]
    #[ignore] // wrong result
    fn compound_extender() {
        assert_eq!(
            runner().ok("@use \"sass:selector\";\
             \na {b: selector.extend(\":is(.c .d)\", \".d\", \".e.f\")}\n"),
            "a {\
         \n  b: :is(.c :is(.d, .e.f));\
         \n}\n"
        );
    }
    #[test]
    #[ignore] // wrong result
    fn list_extender() {
        assert_eq!(
            runner().ok("@use \"sass:selector\";\
             \na {b: selector.extend(\":is(.c .d)\", \".d\", \".e, .f\")}\n"),
            "a {\
         \n  b: :is(.c :is(.d, .e, .f));\
         \n}\n"
        );
    }
    #[test]
    #[ignore] // wrong result
    fn single_extender() {
        assert_eq!(
            runner().ok("@use \"sass:selector\";\
             \na {b: selector.extend(\":is(.c .d)\", \".d\", \".e\")}\n"),
            "a {\
         \n  b: :is(.c :is(.d, .e));\
         \n}\n"
        );
    }
}
mod compound_target {
    use super::runner;

    #[test]
    #[ignore] // wrong result
    fn complex_extender() {
        assert_eq!(
            runner().ok("@use \"sass:selector\";\
             \na {b: selector.extend(\":is(.c.d)\", \".c\", \".e .f\")}\n"),
            "a {\
         \n  b: .d:is(.c, .e .f);\
         \n}\n"
        );
    }
    #[test]
    #[ignore] // wrong result
    fn compound_extender() {
        assert_eq!(
            runner().ok("@use \"sass:selector\";\
             \na {b: selector.extend(\":is(.c.d)\", \".c\", \".e.f\")}\n"),
            "a {\
         \n  b: .d:is(.c, .e.f);\
         \n}\n"
        );
    }
    #[test]
    #[ignore] // wrong result
    fn list_extender() {
        assert_eq!(
            runner().ok("@use \"sass:selector\";\
             \na {b: selector.extend(\":is(.c.d)\", \".c\", \".e, .f\")}\n"),
            "a {\
         \n  b: .d:is(.c, .e, .f);\
         \n}\n"
        );
    }
    #[test]
    #[ignore] // wrong result
    fn single_extender() {
        assert_eq!(
            runner().ok("@use \"sass:selector\";\
             \na {b: selector.extend(\":is(.c.d)\", \".c\", \".e\")}\n"),
            "a {\
         \n  b: .d:is(.c, .e);\
         \n}\n"
        );
    }
}
mod list_target {
    use super::runner;

    #[test]
    #[ignore] // wrong result
    fn complex_extender() {
        assert_eq!(
            runner().ok("@use \"sass:selector\";\
             \na {b: selector.extend(\":is(.c, .d)\", \".d\", \".e .f\")}\n"),
            "a {\
         \n  b: :is(.c, .d, .e .f);\
         \n}\n"
        );
    }
    #[test]
    #[ignore] // wrong result
    fn compound_extender() {
        assert_eq!(
            runner().ok("@use \"sass:selector\";\
             \na {b: selector.extend(\":is(.c, .d)\", \".d\", \".e.f\")}\n"),
            "a {\
         \n  b: :is(.c, .d, .e.f);\
         \n}\n"
        );
    }
    #[test]
    #[ignore] // wrong result
    fn list_extender() {
        assert_eq!(
        runner().ok(
            "@use \"sass:selector\";\
             \na {b: selector.extend(\":is(.c, .d)\", \".d\", \".e, .f\")}\n"
        ),
        "a {\
         \n  b: :is(.c, .d, .e, .f);\
         \n}\n"
    );
    }
    #[test]
    #[ignore] // wrong result
    fn single_extender() {
        assert_eq!(
            runner().ok("@use \"sass:selector\";\
             \na {b: selector.extend(\":is(.c, .d)\", \".d\", \".e\")}\n"),
            "a {\
         \n  b: :is(.c, .d, .e);\
         \n}\n"
        );
    }
}
mod simple_target {
    use super::runner;

    #[test]
    #[ignore] // wrong result
    fn complex_extender() {
        assert_eq!(
            runner().ok("@use \"sass:selector\";\
             \na {b: selector.extend(\":is(.c)\", \".c\", \".d .e\")}\n"),
            "a {\
         \n  b: :is(.c, .d .e);\
         \n}\n"
        );
    }
    #[test]
    #[ignore] // wrong result
    fn compound_extender() {
        assert_eq!(
            runner().ok("@use \"sass:selector\";\
             \na {b: selector.extend(\":is(.c)\", \".c\", \".d.e\")}\n"),
            "a {\
         \n  b: :is(.c, .d.e);\
         \n}\n"
        );
    }
    #[test]
    #[ignore] // wrong result
    fn list_extender() {
        assert_eq!(
            runner().ok("@use \"sass:selector\";\
             \na {b: selector.extend(\":is(.c)\", \".c\", \".d, .e\")}\n"),
            "a {\
         \n  b: :is(.c, .d, .e);\
         \n}\n"
        );
    }
    #[test]
    #[ignore] // wrong result
    fn single_extender() {
        assert_eq!(
            runner().ok("@use \"sass:selector\";\
             \na {b: selector.extend(\":is(.c)\", \".c\", \".d\")}\n"),
            "a {\
         \n  b: :is(.c, .d);\
         \n}\n"
        );
    }
}
