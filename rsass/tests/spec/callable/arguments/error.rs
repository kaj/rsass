//! Tests auto-converted from "sass-spec/spec/callable/arguments/error.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("error")
}

mod keyword {
    use super::runner;

    mod escape {
        use super::runner;

        mod rest {
            use super::runner;

            mod quoted {
                use super::runner;

                #[test]
                #[ignore] // wrong error
                fn dash_insensitive() {
                    assert_eq!(
                        runner().err(
                            "@function a($b-c) {@return $b-c}\
             \nd {e: a((\"b\\\\5F c\": f)...)}\n"
                        ),
                        "DEPRECATION WARNING [meta-escape]: Function calls will interpret the quoted\
         \nstring \"b\\\\5F c\" as the semantic value of an argument name in Dart\
         \nSass 3.0.0. For forwards-compatibility, use an unquoted string instead:\n\
         \nSuggestion: b\\\\5F\\ c: ...\n\
         \nMore info: https://sass-lang.com/d/meta-escape\n\
         \n  ,\
         \n2 | d {e: a((\"b\\\\5F c\": f)...)}\
         \n  |         ^^^^^^^^^^^^^^\
         \n  \'\
         \n    input.scss 2:9  root stylesheet\n\
         \nError: Missing argument $b-c.\
         \n  ,\
         \n1 | @function a($b-c) {@return $b-c}\
         \n  |           ======= declaration\
         \n2 | d {e: a((\"b\\\\5F c\": f)...)}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^ invocation\
         \n  \'\
         \n  input.scss 2:7  a()\
         \n  input.scss 2:7  root stylesheet",
                    );
                }
                #[test]
                #[ignore] // wrong error
                fn non_normalized() {
                    assert_eq!(
                        runner().err(
                            "@function a($\\$) {@return $\\$}\
             \nb {c: a((\"\\\\24\": d)...)}\n"
                        ),
                        "DEPRECATION WARNING [meta-escape]: Function calls will interpret the quoted\
         \nstring \"\\\\24\" as the semantic value of an argument name in Dart\
         \nSass 3.0.0. For forwards-compatibility, use an unquoted string instead:\n\
         \nSuggestion: \\\\24: ...\n\
         \nMore info: https://sass-lang.com/d/meta-escape\n\
         \n  ,\
         \n2 | b {c: a((\"\\\\24\": d)...)}\
         \n  |         ^^^^^^^^^^^\
         \n  \'\
         \n    input.scss 2:9  root stylesheet\n\
         \nError: Missing argument $\\$.\
         \n  ,\
         \n1 | @function a($\\$) {@return $\\$}\
         \n  |           ====== declaration\
         \n2 | b {c: a((\"\\\\24\": d)...)}\
         \n  |       ^^^^^^^^^^^^^^^^^ invocation\
         \n  \'\
         \n  input.scss 2:7  a()\
         \n  input.scss 2:7  root stylesheet",
                    );
                }
                #[test]
                #[ignore] // wrong error
                fn semantic() {
                    assert_eq!(
                        runner().err(
                            "@function a($\\$) {@return $\\$}\
             \nb {c: a((\"$\": d)...)}\n"
                        ),
                        "DEPRECATION WARNING [meta-escape]: Function calls will interpret the quoted\
         \nstring \"$\" as the semantic value of an argument name in Dart\
         \nSass 3.0.0. For forwards-compatibility, use an unquoted string instead:\n\
         \nSuggestion: \\$: ...\n\
         \nMore info: https://sass-lang.com/d/meta-escape\n\
         \n  ,\
         \n2 | b {c: a((\"$\": d)...)}\
         \n  |         ^^^^^^^^\
         \n  \'\
         \n    input.scss 2:9  root stylesheet\n\
         \nError: Missing argument $\\$.\
         \n  ,\
         \n1 | @function a($\\$) {@return $\\$}\
         \n  |           ====== declaration\
         \n2 | b {c: a((\"$\": d)...)}\
         \n  |       ^^^^^^^^^^^^^^ invocation\
         \n  \'\
         \n  input.scss 2:7  a()\
         \n  input.scss 2:7  root stylesheet",
                    );
                }
            }
            mod unquoted {
                use super::runner;

                #[test]
                #[ignore] // wrong error
                fn dash_insensitive() {
                    assert_eq!(
                        runner().err(
                            "@use \'sass:string\';\
             \n@function a($b-c) {@return $b-c}\
             \nd {e: a((string.unquote(\"b\\\\5f c\"): f)...)}\n"
                        ),
                        "DEPRECATION WARNING [meta-escape]: Function calls will interpret the unquoted\
         \nstring `b\\5f c` as its value with escapes resolved in Dart Sass\
         \n3.0.0. For forwards-compatibility, use an unquoted string in canonical form\
         \ninstead:\n\
         \nSuggestion: b_c: ...\n\
         \nMore info: https://sass-lang.com/d/meta-escape\n\
         \n  ,\
         \n3 | d {e: a((string.unquote(\"b\\\\5f c\"): f)...)}\
         \n  |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n    input.scss 3:9  root stylesheet\n\
         \nError: Missing argument $b-c.\
         \n  ,\
         \n2 | @function a($b-c) {@return $b-c}\
         \n  |           ======= declaration\
         \n3 | d {e: a((string.unquote(\"b\\\\5f c\"): f)...)}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ invocation\
         \n  \'\
         \n  input.scss 3:7  a()\
         \n  input.scss 3:7  root stylesheet",
                    );
                }
                #[test]
                #[ignore] // wrong error
                fn non_normalized() {
                    assert_eq!(
                        runner().err(
                            "@use \'sass:string\';\
             \n@function a($\\$) {@return $\\$}\
             \nb {c: a((string.unquote(\"\\\\24\"): d)...)}\n"
                        ),
                        "DEPRECATION WARNING [meta-escape]: Function calls will interpret the unquoted\
         \nstring `\\24` as its value with escapes resolved in Dart Sass\
         \n3.0.0. For forwards-compatibility, use an unquoted string in canonical form\
         \ninstead:\n\
         \nSuggestion: \\$: ...\n\
         \nMore info: https://sass-lang.com/d/meta-escape\n\
         \n  ,\
         \n3 | b {c: a((string.unquote(\"\\\\24\"): d)...)}\
         \n  |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n    input.scss 3:9  root stylesheet\n\
         \nError: Missing argument $\\$.\
         \n  ,\
         \n2 | @function a($\\$) {@return $\\$}\
         \n  |           ====== declaration\
         \n3 | b {c: a((string.unquote(\"\\\\24\"): d)...)}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ invocation\
         \n  \'\
         \n  input.scss 3:7  a()\
         \n  input.scss 3:7  root stylesheet",
                    );
                }
                #[test]
                #[ignore] // wrong error
                fn semantic() {
                    assert_eq!(
                        runner().err(
                            "@use \'sass:string\';\
             \n@function a($\\$) {@return $\\$}\
             \nb {c: a((string.unquote(\"$\"): d)...)}\n"
                        ),
                        "Error: Missing argument $\\$.\
         \n  ,\
         \n2 | @function a($\\$) {@return $\\$}\
         \n  |           ====== declaration\
         \n3 | b {c: a((string.unquote(\"$\"): d)...)}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ invocation\
         \n  \'\
         \n  input.scss 3:7  a()\
         \n  input.scss 3:7  root stylesheet",
                    );
                }
            }
        }
    }
}
