//! Tests auto-converted from "sass-spec/spec/core_functions/selector/extend/error.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("error")
}

mod extendee {
    use super::runner;

    #[test]
    #[ignore] // wrong error
    fn combinator_only() {
        assert_eq!(
            runner().err(
                "@use \"sass:selector\";\
             \na {b: selector.extend(\".c\", \">\", \".a\")}\n"
            ),
            "Error: $extendee: Selectors that aren\'t valid on their own aren\'t allowed in this function.\
         \n  ,\
         \n1 | >\
         \n  | ^ \
         \n  \'\
         \n  ,--> input.scss\
         \n2 | a {b: selector.extend(\".c\", \">\", \".a\")}\
         \n  |       ================================ invocation\
         \n  \'\
         \n  - 1:1  root stylesheet",
        );
    }
    mod complex {
        use super::runner;

        #[test]
        fn list() {
            assert_eq!(
                runner().err(
                    "@use \"sass:selector\";\
             \na {b: selector.extend(\"c\", d e, \"f\")}\n"
                ),
                "Error: Can\'t extend complex selector d e.\
         \n  ,\
         \n2 | a {b: selector.extend(\"c\", d e, \"f\")}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 2:7  root stylesheet",
            );
        }
        #[test]
        fn string() {
            assert_eq!(
                runner().err(
                    "@use \"sass:selector\";\
             \na {b: selector.extend(\"c\", \"d e\", \"f\")}\n"
                ),
                "Error: Can\'t extend complex selector d e.\
         \n  ,\
         \n2 | a {b: selector.extend(\"c\", \"d e\", \"f\")}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 2:7  root stylesheet",
            );
        }
    }
    #[test]
    #[ignore] // wrong error
    fn invalid() {
        assert_eq!(
            runner().err(
                "@use \"sass:selector\";\
             \na {b: selector.extend(\"c\", \"[d\", \"e\")}\n"
            ),
            "Error: $extendee: expected more input.\
         \n  ,\
         \n1 | [d\
         \n  |   ^ \
         \n  \'\
         \n  ,--> input.scss\
         \n2 | a {b: selector.extend(\"c\", \"[d\", \"e\")}\
         \n  |       =============================== invocation\
         \n  \'\
         \n  - 1:3  root stylesheet",
        );
    }
    #[test]
    #[ignore] // wrong error
    fn leading_combinator() {
        assert_eq!(
            runner().err(
                "@use \"sass:selector\";\
             \na {b: selector.extend(\".c\", \"> .c\", \".a\")}\n"
            ),
            "Error: $extendee: Selectors that aren\'t valid on their own aren\'t allowed in this function.\
         \n  ,\
         \n1 | > .c\
         \n  | ^^^^ \
         \n  \'\
         \n  ,--> input.scss\
         \n2 | a {b: selector.extend(\".c\", \"> .c\", \".a\")}\
         \n  |       =================================== invocation\
         \n  \'\
         \n  - 1:1  root stylesheet",
        );
    }
    #[test]
    #[ignore] // wrong error
    fn parent() {
        assert_eq!(
            runner().err(
                "@use \"sass:selector\";\
             \na {b: selector.extend(\"c\", \"&\", \"d\")}\n"
            ),
            "Error: $extendee: Parent selectors aren\'t allowed here.\
         \n  ,\
         \n1 | &\
         \n  | ^ \
         \n  \'\
         \n  ,--> input.scss\
         \n2 | a {b: selector.extend(\"c\", \"&\", \"d\")}\
         \n  |       ============================== invocation\
         \n  \'\
         \n  - 1:1  root stylesheet",
        );
    }
    #[test]
    #[ignore] // wrong error
    fn trailing_combinator() {
        assert_eq!(
            runner().err(
                "@use \"sass:selector\";\
             \na {b: selector.extend(\".c\", \".c >\", \".a\")}\n"
            ),
            "Error: $extendee: Selectors that aren\'t valid on their own aren\'t allowed in this function.\
         \n  ,\
         \n1 | .c >\
         \n  | ^^^^ \
         \n  \'\
         \n  ,--> input.scss\
         \n2 | a {b: selector.extend(\".c\", \".c >\", \".a\")}\
         \n  |       =================================== invocation\
         \n  \'\
         \n  - 1:1  root stylesheet",
        );
    }
    #[test]
    fn test_type() {
        assert_eq!(
            runner().err(
                "@use \"sass:selector\";\
             \na {b: selector.extend(\"c\", 1, \"d\")}\n"
            ),
            "Error: $extendee: 1 is not a valid selector: it must be a string,\
         \na list of strings, or a list of lists of strings.\
         \n  ,\
         \n2 | a {b: selector.extend(\"c\", 1, \"d\")}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 2:7  root stylesheet",
        );
    }
}
mod extender {
    use super::runner;

    #[test]
    #[ignore] // missing error
    fn combinator_only() {
        assert_eq!(
            runner().err(
                "@use \"sass:selector\";\
             \na {b: selector.extend(\".c\", \".c\", \">\")}\n"
            ),
            "Error: $extender: Selectors that aren\'t valid on their own aren\'t allowed in this function.\
         \n  ,\
         \n1 | >\
         \n  | ^ \
         \n  \'\
         \n  ,--> input.scss\
         \n2 | a {b: selector.extend(\".c\", \".c\", \">\")}\
         \n  |       ================================ invocation\
         \n  \'\
         \n  - 1:1  root stylesheet",
        );
    }
    #[test]
    #[ignore] // wrong error
    fn invalid() {
        assert_eq!(
            runner().err(
                "@use \"sass:selector\";\
             \na {b: selector.extend(\"c\", \"d\", \"[e\")}\n"
            ),
            "Error: $extender: expected more input.\
         \n  ,\
         \n1 | [e\
         \n  |   ^ \
         \n  \'\
         \n  ,--> input.scss\
         \n2 | a {b: selector.extend(\"c\", \"d\", \"[e\")}\
         \n  |       =============================== invocation\
         \n  \'\
         \n  - 1:3  root stylesheet",
        );
    }
    #[test]
    #[ignore] // missing error
    fn leading_combinator() {
        assert_eq!(
            runner().err(
                "@use \"sass:selector\";\
             \na {b: selector.extend(\".c\", \".c\", \"> .a\")}\n"
            ),
            "Error: $extender: Selectors that aren\'t valid on their own aren\'t allowed in this function.\
         \n  ,\
         \n1 | > .a\
         \n  | ^^^^ \
         \n  \'\
         \n  ,--> input.scss\
         \n2 | a {b: selector.extend(\".c\", \".c\", \"> .a\")}\
         \n  |       =================================== invocation\
         \n  \'\
         \n  - 1:1  root stylesheet",
        );
    }
    #[test]
    #[ignore] // wrong error
    fn parent() {
        assert_eq!(
            runner().err(
                "@use \"sass:selector\";\
             \na {b: selector.extend(\"c\", \"d\", \"&\")}\n"
            ),
            "Error: $extender: Parent selectors aren\'t allowed here.\
         \n  ,\
         \n1 | &\
         \n  | ^ \
         \n  \'\
         \n  ,--> input.scss\
         \n2 | a {b: selector.extend(\"c\", \"d\", \"&\")}\
         \n  |       ============================== invocation\
         \n  \'\
         \n  - 1:1  root stylesheet",
        );
    }
    #[test]
    #[ignore] // missing error
    fn trailing_combinator() {
        assert_eq!(
            runner().err(
                "@use \"sass:selector\";\
             \na {b: selector.extend(\".c\", \".c\", \".a >\")}\n"
            ),
            "Error: $extender: Selectors that aren\'t valid on their own aren\'t allowed in this function.\
         \n  ,\
         \n1 | .a >\
         \n  | ^^^^ \
         \n  \'\
         \n  ,--> input.scss\
         \n2 | a {b: selector.extend(\".c\", \".c\", \".a >\")}\
         \n  |       =================================== invocation\
         \n  \'\
         \n  - 1:1  root stylesheet",
        );
    }
    #[test]
    fn test_type() {
        assert_eq!(
            runner().err(
                "@use \"sass:selector\";\
             \na {b: selector.extend(\"c\", \"d\", 1)}\n"
            ),
            "Error: $extender: 1 is not a valid selector: it must be a string,\
         \na list of strings, or a list of lists of strings.\
         \n  ,\
         \n2 | a {b: selector.extend(\"c\", \"d\", 1)}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 2:7  root stylesheet",
        );
    }
}
mod selector {
    use super::runner;

    #[test]
    #[ignore] // missing error
    fn combinator_only() {
        assert_eq!(
            runner().err(
                "@use \"sass:selector\";\
             \na {b: selector.extend(\"+\", \".c\", \".d\")}\n"
            ),
            "Error: $selector: Selectors that aren\'t valid on their own aren\'t allowed in this function.\
         \n  ,\
         \n1 | +\
         \n  | ^ \
         \n  \'\
         \n  ,--> input.scss\
         \n2 | a {b: selector.extend(\"+\", \".c\", \".d\")}\
         \n  |       ================================ invocation\
         \n  \'\
         \n  - 1:1  root stylesheet",
        );
    }
    #[test]
    #[ignore] // wrong error
    fn invalid() {
        assert_eq!(
            runner().err(
                "@use \"sass:selector\";\
             \na {b: selector.extend(\"[c\", \"d\", \"e\")}\n"
            ),
            "Error: $selector: expected more input.\
         \n  ,\
         \n1 | [c\
         \n  |   ^ \
         \n  \'\
         \n  ,--> input.scss\
         \n2 | a {b: selector.extend(\"[c\", \"d\", \"e\")}\
         \n  |       =============================== invocation\
         \n  \'\
         \n  - 1:3  root stylesheet",
        );
    }
    #[test]
    #[ignore] // wrong error
    fn parent() {
        assert_eq!(
            runner().err(
                "@use \"sass:selector\";\
             \na {b: selector.extend(\"&\", \"c\", \"d\")}\n"
            ),
            "Error: $selector: Parent selectors aren\'t allowed here.\
         \n  ,\
         \n1 | &\
         \n  | ^ \
         \n  \'\
         \n  ,--> input.scss\
         \n2 | a {b: selector.extend(\"&\", \"c\", \"d\")}\
         \n  |       ============================== invocation\
         \n  \'\
         \n  - 1:1  root stylesheet",
        );
    }
    #[test]
    #[ignore] // missing error
    fn trailing_combinator() {
        assert_eq!(
            runner().err(
                "@use \"sass:selector\";\
             \na {b: selector.extend(\".a +\", \".c\", \".d\")}\n"
            ),
            "Error: $selector: Selectors that aren\'t valid on their own aren\'t allowed in this function.\
         \n  ,\
         \n1 | .a +\
         \n  | ^^^^ \
         \n  \'\
         \n  ,--> input.scss\
         \n2 | a {b: selector.extend(\".a +\", \".c\", \".d\")}\
         \n  |       =================================== invocation\
         \n  \'\
         \n  - 1:1  root stylesheet",
        );
    }
    #[test]
    fn test_type() {
        assert_eq!(
            runner().err(
                "@use \"sass:selector\";\
             \na {b: selector.extend(1, \"c\", \"d\")}\n"
            ),
            "Error: $selector: 1 is not a valid selector: it must be a string,\
         \na list of strings, or a list of lists of strings.\
         \n  ,\
         \n2 | a {b: selector.extend(1, \"c\", \"d\")}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 2:7  root stylesheet",
        );
    }
}
#[test]
fn too_few_args() {
    assert_eq!(
        runner().err(
            "@use \"sass:selector\";\
             \na {b: selector.extend(\"c\", \"d\")}\n"
        ),
        "Error: Missing argument $extender.\
         \n  ,--> input.scss\
         \n2 | a {b: selector.extend(\"c\", \"d\")}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^^^^ invocation\
         \n  \'\
         \n  ,--> sass:selector\
         \n1 | @function extend($selector, $extendee, $extender) {\
         \n  |           ======================================= declaration\
         \n  \'\
         \n  input.scss 2:7  root stylesheet",
    );
}
#[test]
fn too_many_args() {
    assert_eq!(
        runner().err(
            "@use \"sass:selector\";\
             \na {b: selector.extend(\"c\", \"d\", \"e\", \"f\")}\n"
        ),
        "Error: Only 3 arguments allowed, but 4 were passed.\
         \n  ,--> input.scss\
         \n2 | a {b: selector.extend(\"c\", \"d\", \"e\", \"f\")}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ invocation\
         \n  \'\
         \n  ,--> sass:selector\
         \n1 | @function extend($selector, $extendee, $extender) {\
         \n  |           ======================================= declaration\
         \n  \'\
         \n  input.scss 2:7  root stylesheet",
    );
}
#[test]
fn wrong_name() {
    assert_eq!(
        runner().err(
            "@use \"sass:selector\";\
             \na {b: selector.selector-extend(c, c, d)}\n"
        ),
        "Error: Undefined function.\
         \n  ,\
         \n2 | a {b: selector.selector-extend(c, c, d)}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 2:7  root stylesheet",
    );
}
