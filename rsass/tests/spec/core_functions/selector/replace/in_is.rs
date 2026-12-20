//! Tests auto-converted from "sass-spec/spec/core_functions/selector/replace/in_is.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("in_is")
}

mod complex_target {
    use super::runner;

    #[test]
    #[ignore] // wrong result
    fn complex_extender() {
        assert_eq!(
            runner().ok("@use \"sass:selector\";\
             \na {b: selector.replace(\":is(.c .d)\", \".d\", \".e .f\")}\n"),
            "a {\
         \n  b: :is(.c :is(.e .f));\
         \n}\n"
        );
    }
    #[test]
    fn compound_extender() {
        assert_eq!(
            runner().ok("@use \"sass:selector\";\
             \na {b: selector.replace(\":is(.c .d)\", \".d\", \".e.f\")}\n"),
            "a {\
         \n  b: :is(.c .e.f);\
         \n}\n"
        );
    }
    #[test]
    #[ignore] // wrong result
    fn list_extender() {
        assert_eq!(
        runner().ok(
            "@use \"sass:selector\";\
             \na {b: selector.replace(\":is(.c .d)\", \".d\", \".e, .f\")}\n"
        ),
        "a {\
         \n  b: :is(.c :is(.e, .f));\
         \n}\n"
    );
    }
    #[test]
    fn single_extender() {
        assert_eq!(
            runner().ok("@use \"sass:selector\";\
             \na {b: selector.replace(\":is(.c .d)\", \".d\", \".e\")}\n"),
            "a {\
         \n  b: :is(.c .e);\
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
             \na {b: selector.replace(\":is(.c.d)\", \".c\", \".e .f\")}\n"),
            "a {\
         \n  b: .d:is(.e .f);\
         \n}\n"
        );
    }
    #[test]
    #[ignore] // wrong result
    fn compound_extender() {
        assert_eq!(
            runner().ok("@use \"sass:selector\";\
             \na {b: selector.replace(\":is(.c.d)\", \".c\", \".e.f\")}\n"),
            "a {\
         \n  b: .e.f.d;\
         \n}\n"
        );
    }
    #[test]
    #[ignore] // wrong result
    fn list_extender() {
        assert_eq!(
            runner().ok("@use \"sass:selector\";\
             \na {b: selector.replace(\":is(.c.d)\", \".c\", \".e, .f\")}\n"),
            "a {\
         \n  b: .d:is(.e, .f);\
         \n}\n"
        );
    }
    #[test]
    #[ignore] // wrong result
    fn single_extender() {
        assert_eq!(
            runner().ok("@use \"sass:selector\";\
             \na {b: selector.replace(\":is(.c.d)\", \".c\", \".e\")}\n"),
            "a {\
         \n  b: .e.d;\
         \n}\n"
        );
    }
}
mod list_target {
    use super::runner;

    #[test]
    fn complex_extender() {
        assert_eq!(
        runner().ok(
            "@use \"sass:selector\";\
             \na {b: selector.replace(\":is(.c, .d)\", \".d\", \".e .f\")}\n"
        ),
        "a {\
         \n  b: :is(.c, .e .f);\
         \n}\n"
    );
    }
    #[test]
    fn compound_extender() {
        assert_eq!(
            runner().ok("@use \"sass:selector\";\
             \na {b: selector.replace(\":is(.c, .d)\", \".d\", \".e.f\")}\n"),
            "a {\
         \n  b: :is(.c, .e.f);\
         \n}\n"
        );
    }
    #[test]
    fn list_extender() {
        assert_eq!(
        runner().ok(
            "@use \"sass:selector\";\
             \na {b: selector.replace(\":is(.c, .d)\", \".d\", \".e, .f\")}\n"
        ),
        "a {\
         \n  b: :is(.c, .e, .f);\
         \n}\n"
    );
    }
    #[test]
    fn single_extender() {
        assert_eq!(
            runner().ok("@use \"sass:selector\";\
             \na {b: selector.replace(\":is(.c, .d)\", \".d\", \".e\")}\n"),
            "a {\
         \n  b: :is(.c, .e);\
         \n}\n"
        );
    }
}
mod simple_target {
    use super::runner;

    #[test]
    fn complex_extender() {
        assert_eq!(
            runner().ok("@use \"sass:selector\";\
             \na {b: selector.replace(\":is(.c)\", \".c\", \".d .e\")}\n"),
            "a {\
         \n  b: :is(.d .e);\
         \n}\n"
        );
    }
    #[test]
    #[ignore] // wrong result
    fn compound_extender() {
        assert_eq!(
            runner().ok("@use \"sass:selector\";\
             \na {b: selector.replace(\":is(.c)\", \".c\", \".d.e\")}\n"),
            "a {\
         \n  b: .d.e;\
         \n}\n"
        );
    }
    #[test]
    fn list_extender() {
        assert_eq!(
            runner().ok("@use \"sass:selector\";\
             \na {b: selector.replace(\":is(.c)\", \".c\", \".d, .e\")}\n"),
            "a {\
         \n  b: :is(.d, .e);\
         \n}\n"
        );
    }
    #[test]
    #[ignore] // wrong result
    fn single_extender() {
        assert_eq!(
            runner().ok("@use \"sass:selector\";\
             \na {b: selector.replace(\":is(.c)\", \".c\", \".d\")}\n"),
            "a {\
         \n  b: .d;\
         \n}\n"
        );
    }
}
