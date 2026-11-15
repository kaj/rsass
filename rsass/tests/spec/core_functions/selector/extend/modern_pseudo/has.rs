//! Tests auto-converted from "sass-spec/spec/core_functions/selector/extend/modern_pseudo/has.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("has")
}

mod complex_target {
    use super::runner;

    #[test]
    #[ignore] // wrong result
    fn complex_extender() {
        assert_eq!(
            runner().ok("@use \"sass:selector\";\
             \na {b: selector.extend(\":has(.c .d)\", \".d\", \".e .f\")}\n"),
            "a {\
         \n  b: :has(.c :is(.d, .e .f));\
         \n}\n"
        );
    }
    #[test]
    #[ignore] // wrong result
    fn compound_extender() {
        assert_eq!(
            runner().ok("@use \"sass:selector\";\
             \na {b: selector.extend(\":has(.c .d)\", \".d\", \".e.f\")}\n"),
            "a {\
         \n  b: :has(.c :is(.d, .e.f));\
         \n}\n"
        );
    }
    #[test]
    #[ignore] // wrong result
    fn list_extender() {
        assert_eq!(
        runner().ok(
            "@use \"sass:selector\";\
             \na {b: selector.extend(\":has(.c .d)\", \".d\", \".e, .f\")}\n"
        ),
        "a {\
         \n  b: :has(.c :is(.d, .e, .f));\
         \n}\n"
    );
    }
    #[test]
    #[ignore] // wrong result
    fn single_extender() {
        assert_eq!(
            runner().ok("@use \"sass:selector\";\
             \na {b: selector.extend(\":has(.c .d)\", \".d\", \".e\")}\n"),
            "a {\
         \n  b: :has(.c :is(.d, .e));\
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
             \na {b: selector.extend(\":has(.c.d)\", \".c\", \".e .f\")}\n"),
            "a {\
         \n  b: :has(.d:is(.c, .e .f));\
         \n}\n"
        );
    }
    #[test]
    #[ignore] // wrong result
    fn compound_extender() {
        assert_eq!(
            runner().ok("@use \"sass:selector\";\
             \na {b: selector.extend(\":has(.c.d)\", \".c\", \".e.f\")}\n"),
            "a {\
         \n  b: :has(.d:is(.c, .e.f));\
         \n}\n"
        );
    }
    #[test]
    #[ignore] // wrong result
    fn list_extender() {
        assert_eq!(
            runner().ok("@use \"sass:selector\";\
             \na {b: selector.extend(\":has(.c.d)\", \".c\", \".e, .f\")}\n"),
            "a {\
         \n  b: :has(.d:is(.c, .e, .f));\
         \n}\n"
        );
    }
    #[test]
    #[ignore] // wrong result
    fn single_extender() {
        assert_eq!(
            runner().ok("@use \"sass:selector\";\
             \na {b: selector.extend(\":has(.c.d)\", \".c\", \".e\")}\n"),
            "a {\
         \n  b: :has(.d:is(.c, .e));\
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
        runner().ok(
            "@use \"sass:selector\";\
             \na {b: selector.extend(\":has(.c, .d)\", \".d\", \".e .f\")}\n"
        ),
        "a {\
         \n  b: :has(.c, .d, .e .f);\
         \n}\n"
    );
    }
    #[test]
    #[ignore] // wrong result
    fn compound_extender() {
        assert_eq!(
            runner().ok("@use \"sass:selector\";\
             \na {b: selector.extend(\":has(.c, .d)\", \".d\", \".e.f\")}\n"),
            "a {\
         \n  b: :has(.c, .d, .e.f);\
         \n}\n"
        );
    }
    #[test]
    #[ignore] // wrong result
    fn list_extender() {
        assert_eq!(
        runner().ok(
            "@use \"sass:selector\";\
             \na {b: selector.extend(\":has(.c, .d)\", \".d\", \".e, .f\")}\n"
        ),
        "a {\
         \n  b: :has(.c, .d, .e, .f);\
         \n}\n"
    );
    }
    #[test]
    #[ignore] // wrong result
    fn single_extender() {
        assert_eq!(
            runner().ok("@use \"sass:selector\";\
             \na {b: selector.extend(\":has(.c, .d)\", \".d\", \".e\")}\n"),
            "a {\
         \n  b: :has(.c, .d, .e);\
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
             \na {b: selector.extend(\":has(.c)\", \".c\", \".d .e\")}\n"),
            "a {\
         \n  b: :has(.c, .d .e);\
         \n}\n"
        );
    }
    #[test]
    #[ignore] // wrong result
    fn compound_extender() {
        assert_eq!(
            runner().ok("@use \"sass:selector\";\
             \na {b: selector.extend(\":has(.c)\", \".c\", \".d.e\")}\n"),
            "a {\
         \n  b: :has(.c, .d.e);\
         \n}\n"
        );
    }
    #[test]
    #[ignore] // wrong result
    fn list_extender() {
        assert_eq!(
            runner().ok("@use \"sass:selector\";\
             \na {b: selector.extend(\":has(.c)\", \".c\", \".d, .e\")}\n"),
            "a {\
         \n  b: :has(.c, .d, .e);\
         \n}\n"
        );
    }
    #[test]
    #[ignore] // wrong result
    fn single_extender() {
        assert_eq!(
            runner().ok("@use \"sass:selector\";\
             \na {b: selector.extend(\":has(.c)\", \".c\", \".d\")}\n"),
            "a {\
         \n  b: :has(.c, .d);\
         \n}\n"
        );
    }
}
