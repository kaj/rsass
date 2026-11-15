//! Tests auto-converted from "sass-spec/spec/core_functions/selector/is_superselector/error.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("error")
}

mod sub {
    use super::runner;

    #[test]
    #[ignore] // wrong error
    fn invalid() {
        assert_eq!(
            runner().err(
                "@use \"sass:selector\";\
             \na {b: selector.is-superselector(\"c\", \"[d\")}\n"
            ),
            "Error: $sub: expected more input.\
         \n  ,\
         \n1 | [d\
         \n  |   ^ \
         \n  \'\
         \n  ,--> input.scss\
         \n2 | a {b: selector.is-superselector(\"c\", \"[d\")}\
         \n  |       ==================================== invocation\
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
             \na {b: selector.is-superselector(\"c\", \"> c\")}\n"
            ),
            "Error: $sub: Selectors that aren\'t valid on their own aren\'t allowed in this function.\
         \n  ,\
         \n1 | > c\
         \n  | ^^^ \
         \n  \'\
         \n  ,--> input.scss\
         \n2 | a {b: selector.is-superselector(\"c\", \"> c\")}\
         \n  |       ===================================== invocation\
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
             \na {b: selector.is-superselector(\"c\", \"&\")}\n"
            ),
            "Error: $sub: Parent selectors aren\'t allowed here.\
         \n  ,\
         \n1 | &\
         \n  | ^ \
         \n  \'\
         \n  ,--> input.scss\
         \n2 | a {b: selector.is-superselector(\"c\", \"&\")}\
         \n  |       =================================== invocation\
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
             \na {b: selector.is-superselector(\"c\", \"c >\")}\n"
            ),
            "Error: $sub: Selectors that aren\'t valid on their own aren\'t allowed in this function.\
         \n  ,\
         \n1 | c >\
         \n  | ^^^ \
         \n  \'\
         \n  ,--> input.scss\
         \n2 | a {b: selector.is-superselector(\"c\", \"c >\")}\
         \n  |       ===================================== invocation\
         \n  \'\
         \n  - 1:1  root stylesheet",
        );
    }
    #[test]
    fn test_type() {
        assert_eq!(
            runner().err(
                "@use \"sass:selector\";\
             \na {b: selector.is-superselector(\"c\", 1)}\n"
            ),
            "Error: $sub: 1 is not a valid selector: it must be a string,\
         \na list of strings, or a list of lists of strings.\
         \n  ,\
         \n2 | a {b: selector.is-superselector(\"c\", 1)}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 2:7  root stylesheet",
        );
    }
}
mod test_super {
    use super::runner;

    #[test]
    #[ignore] // wrong error
    fn invalid() {
        assert_eq!(
            runner().err(
                "@use \"sass:selector\";\
             \na {b: selector.is-superselector(\"[c\", \"d\")}\n"
            ),
            "Error: $super: expected more input.\
         \n  ,\
         \n1 | [c\
         \n  |   ^ \
         \n  \'\
         \n  ,--> input.scss\
         \n2 | a {b: selector.is-superselector(\"[c\", \"d\")}\
         \n  |       ==================================== invocation\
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
             \na {b: selector.is-superselector(\"> c\", \"c\")}\n"
            ),
            "Error: $super: Selectors that aren\'t valid on their own aren\'t allowed in this function.\
         \n  ,\
         \n1 | > c\
         \n  | ^^^ \
         \n  \'\
         \n  ,--> input.scss\
         \n2 | a {b: selector.is-superselector(\"> c\", \"c\")}\
         \n  |       ===================================== invocation\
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
             \na {b: selector.is-superselector(\"&\", \"c\")}\n"
            ),
            "Error: $super: Parent selectors aren\'t allowed here.\
         \n  ,\
         \n1 | &\
         \n  | ^ \
         \n  \'\
         \n  ,--> input.scss\
         \n2 | a {b: selector.is-superselector(\"&\", \"c\")}\
         \n  |       =================================== invocation\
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
             \na {b: selector.is-superselector(\"c >\", \"c\")}\n"
            ),
            "Error: $super: Selectors that aren\'t valid on their own aren\'t allowed in this function.\
         \n  ,\
         \n1 | c >\
         \n  | ^^^ \
         \n  \'\
         \n  ,--> input.scss\
         \n2 | a {b: selector.is-superselector(\"c >\", \"c\")}\
         \n  |       ===================================== invocation\
         \n  \'\
         \n  - 1:1  root stylesheet",
        );
    }
    #[test]
    fn test_type() {
        assert_eq!(
            runner().err(
                "@use \"sass:selector\";\
             \na {b: selector.is-superselector(1, \"c\")}\n"
            ),
            "Error: $super: 1 is not a valid selector: it must be a string,\
         \na list of strings, or a list of lists of strings.\
         \n  ,\
         \n2 | a {b: selector.is-superselector(1, \"c\")}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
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
             \na {b: selector.is-superselector(\"c\")}\n"
        ),
        "Error: Missing argument $sub.\
         \n  ,--> input.scss\
         \n2 | a {b: selector.is-superselector(\"c\")}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ invocation\
         \n  \'\
         \n  ,--> sass:selector\
         \n1 | @function is-superselector($super, $sub) {\
         \n  |           ============================== declaration\
         \n  \'\
         \n  input.scss 2:7  root stylesheet",
    );
}
#[test]
fn too_many_args() {
    assert_eq!(
        runner().err(
            "@use \"sass:selector\";\
             \na {b: selector.is-superselector(\"c\", \"d\", \"e\")}\n"
        ),
        "Error: Only 2 arguments allowed, but 3 were passed.\
         \n  ,--> input.scss\
         \n2 | a {b: selector.is-superselector(\"c\", \"d\", \"e\")}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ invocation\
         \n  \'\
         \n  ,--> sass:selector\
         \n1 | @function is-superselector($super, $sub) {\
         \n  |           ============================== declaration\
         \n  \'\
         \n  input.scss 2:7  root stylesheet",
    );
}
