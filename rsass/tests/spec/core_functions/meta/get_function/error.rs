//! Tests auto-converted from "sass-spec/spec/core_functions/meta/get_function/error.hrx"

fn runner() -> crate::TestRunner {
    super::runner()
        .with_cwd("error")
        .mock_file(
            "conflict/other1.scss",
            "@function member() {@return from other1}\n",
        )
        .mock_file(
            "conflict/other2.scss",
            "@function member() {@return from other2}\n",
        )
        .mock_file(
            "through_forward/hide/_midstream.scss",
            "@forward \"upstream\" hide c;\n",
        )
        .mock_file(
            "through_forward/hide/_upstream.scss",
            "@function c() {@return c}\n",
        )
        .mock_file(
            "through_forward/show/_midstream.scss",
            "@forward \"upstream\" show c;\n",
        )
        .mock_file(
            "through_forward/show/_upstream.scss",
            "@function d() {@return c}\n",
        )
}

mod argument {
    fn runner() -> crate::TestRunner {
        super::runner().with_cwd("argument")
    }

    #[test]
    fn function_ref() {
        let runner = runner().with_cwd("function_ref");
        assert_eq!(
            runner.err(
                "@use \"sass:meta\";\
             \n@function foo() {\
             \n  @return null;\
             \n}\n\
             \n$foo-ref: meta.get-function(foo);\
             \na {b: meta.get-function($foo-ref)}\n"
            ),
            "Error: $name: get-function(\"foo\") is not a string.\
         \n  ,\
         \n7 | a {b: meta.get-function($foo-ref)}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 7:7  root stylesheet",
        );
    }
    #[test]
    fn too_few() {
        let runner = runner().with_cwd("too_few");
        assert_eq!(
            runner.err("a {b: get-function()}\n"),
            "Error: Missing argument $name.\
         \n  ,--> input.scss\
         \n1 | a {b: get-function()}\
         \n  |       ^^^^^^^^^^^^^^ invocation\
         \n  \'\
         \n  ,--> sass:meta\
         \n1 | @function get-function($name, $css: false, $module: null) {\
         \n  |           =============================================== declaration\
         \n  \'\
         \n  input.scss 1:7  root stylesheet",
        );
    }
    #[test]
    fn too_many() {
        let runner = runner().with_cwd("too_many");
        assert_eq!(
            runner.err("a {b: get-function(c, true, d, e)}\n"),
            "Error: Only 3 arguments allowed, but 4 were passed.\
         \n  ,--> input.scss\
         \n1 | a {b: get-function(c, true, d, e)}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^ invocation\
         \n  \'\
         \n  ,--> sass:meta\
         \n1 | @function get-function($name, $css: false, $module: null) {\
         \n  |           =============================================== declaration\
         \n  \'\
         \n  input.scss 1:7  root stylesheet",
        );
    }
    mod test_type {
        fn runner() -> crate::TestRunner {
            super::runner().with_cwd("type")
        }

        #[test]
        #[ignore] // wrong error
        fn module() {
            let runner = runner().with_cwd("module");
            assert_eq!(
                runner.err(
                    "@use \"sass:meta\";\
             \na {b: meta.get-function(c, $module: 1)}\n"
                ),
                "Error: $module: 1 is neither a string nor a module reference.\
         \n  ,\
         \n2 | a {b: meta.get-function(c, $module: 1)}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 2:7  root stylesheet",
            );
        }
        #[test]
        fn name() {
            let runner = runner().with_cwd("name");
            assert_eq!(
                runner.err(
                    "@use \"sass:meta\";\
             \na {b: meta.get-function(2px)}\n"
                ),
                "Error: $name: 2px is not a string.\
         \n  ,\
         \n2 | a {b: meta.get-function(2px)}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 2:7  root stylesheet",
            );
        }
    }
}
#[test]
#[ignore] // wrong error
fn conflict() {
    let runner = runner().with_cwd("conflict");
    assert_eq!(
        runner.err(
            "@use \"sass:meta\";\
             \n@use \"other1\" as *;\
             \n@use \"other2\" as *;\n\
             \na {b: meta.get-function(member)}\n"
        ),
        "Error: This function is available from multiple global modules.\
         \n    ,\
         \n2   | @use \"other1\" as *;\
         \n    | ================== includes function\
         \n3   | @use \"other2\" as *;\
         \n    | ================== includes function\
         \n... |\
         \n5   | a {b: meta.get-function(member)}\
         \n    |       ^^^^^^^^^^^^^^^^^^^^^^^^^ function use\
         \n    \'\
         \n  input.scss 5:7  root stylesheet",
    );
}
#[test]
fn division() {
    let runner = runner().with_cwd("division");
    assert_eq!(
        runner.err(
            "@use \"sass:meta\";\
             \na {b: meta.get-function(rgb) / meta.get-function(rgb)}\n"
        ),
        "Error: get-function(\"rgb\") isn\'t a valid CSS value.\
         \n  ,\
         \n2 | a {b: meta.get-function(rgb) / meta.get-function(rgb)}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 2:7  root stylesheet",
    );
}
mod escape {
    fn runner() -> crate::TestRunner {
        super::runner().with_cwd("escape")
    }

    mod quoted {
        fn runner() -> crate::TestRunner {
            super::runner().with_cwd("quoted")
        }

        #[test]
        #[ignore] // wrong error
        fn dash_insensitive() {
            let runner = runner().with_cwd("dash_insensitive");
            assert_eq!(
                runner.err(
                    "@use \"sass:meta\";\
             \n@function a-b($arg) {@return $arg + 1}\
             \nc {d: meta.get-function(\"a\\\\5f b\")}\n"
                ),
                "DEPRECATION WARNING [meta-escape]: meta.get-function() will interpret the\
         \nquoted string \"a\\\\5f b\" as the semantic value of an identifier\
         \nin Dart Sass 3.0.0. For forwards-compatibility, use an unquoted string instead:\n\
         \nSuggestion: meta.get-function(a\\\\5f\\ b))\n\
         \nMore info: https://sass-lang.com/d/meta-escape\n\
         \n  ,\
         \n3 | c {d: meta.get-function(\"a\\\\5f b\")}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n    input.scss 3:7  root stylesheet\n\
         \nError: Function not found: \"a\\\\5f b\"\
         \n  ,\
         \n3 | c {d: meta.get-function(\"a\\\\5f b\")}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 3:7  root stylesheet",
            );
        }
        #[test]
        #[ignore] // wrong error
        fn non_normalized() {
            let runner = runner().with_cwd("non_normalized");
            assert_eq!(
                runner.err(
                    "@use \"sass:meta\";\
             \n@function \\$($arg) {@return $arg + 1}\
             \na {b: meta.get-function(\"\\\\24\")}\n"
                ),
                "DEPRECATION WARNING [meta-escape]: meta.get-function() will interpret the\
         \nquoted string \"\\\\24\" as the semantic value of an identifier\
         \nin Dart Sass 3.0.0. For forwards-compatibility, use an unquoted string instead:\n\
         \nSuggestion: meta.get-function(\\\\24))\n\
         \nMore info: https://sass-lang.com/d/meta-escape\n\
         \n  ,\
         \n3 | a {b: meta.get-function(\"\\\\24\")}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n    input.scss 3:7  root stylesheet\n\
         \nError: Function not found: \"\\\\24\"\
         \n  ,\
         \n3 | a {b: meta.get-function(\"\\\\24\")}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 3:7  root stylesheet",
            );
        }
        #[test]
        #[ignore] // wrong error
        fn semantic() {
            let runner = runner().with_cwd("semantic");
            assert_eq!(
                runner.err(
                    "@use \"sass:meta\";\
             \n@function \\$($arg) {@return $arg + 1}\
             \na {b: meta.get-function(\"$\")}\n"
                ),
                "DEPRECATION WARNING [meta-escape]: meta.get-function() will interpret the\
         \nquoted string \"$\" as the semantic value of an identifier\
         \nin Dart Sass 3.0.0. For forwards-compatibility, use an unquoted string instead:\n\
         \nSuggestion: meta.get-function(\\$))\n\
         \nMore info: https://sass-lang.com/d/meta-escape\n\
         \n  ,\
         \n3 | a {b: meta.get-function(\"$\")}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n    input.scss 3:7  root stylesheet\n\
         \nError: Function not found: \"$\"\
         \n  ,\
         \n3 | a {b: meta.get-function(\"$\")}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 3:7  root stylesheet",
            );
        }
    }
    mod unquoted {
        fn runner() -> crate::TestRunner {
            super::runner().with_cwd("unquoted")
        }

        #[test]
        #[ignore] // wrong error
        fn dash_insensitive() {
            let runner = runner().with_cwd("dash_insensitive");
            assert_eq!(
                runner.err(
                    "@use \"sass:meta\";\
             \n@use \"sass:string\";\
             \n@function a-b($arg) {@return $arg + 1}\
             \nc {d: meta.get-function(string.unquote(\"a\\\\5f b\"))}\n"
                ),
                "DEPRECATION WARNING [meta-escape]: meta.get-function() will interpret the\
         \nunquoted string `a\\5f b` as its value with escapes resolved in Dart Sass 3.0.0. For forwards-compatibility, use an unquoted string in canonical form instead:\n\
         \nSuggestion: meta.get-function(a_b)\n\
         \nMore info: https://sass-lang.com/d/meta-escape\n\
         \n  ,\
         \n4 | c {d: meta.get-function(string.unquote(\"a\\\\5f b\"))}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n    input.scss 4:7  root stylesheet\n\
         \nError: Function not found: a\\5f b\
         \n  ,\
         \n4 | c {d: meta.get-function(string.unquote(\"a\\\\5f b\"))}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 4:7  root stylesheet",
            );
        }
        #[test]
        #[ignore] // wrong error
        fn non_normalized() {
            let runner = runner().with_cwd("non_normalized");
            assert_eq!(
                runner.err(
                    "@use \"sass:meta\";\
             \n@use \"sass:string\";\
             \n@function \\$($arg) {@return $arg + 1}\
             \na {b: meta.get-function(string.unquote(\"\\\\24\"))}\n"
                ),
                "DEPRECATION WARNING [meta-escape]: meta.get-function() will interpret the\
         \nunquoted string `\\24` as its value with escapes resolved in Dart Sass 3.0.0. For forwards-compatibility, use an unquoted string in canonical form instead:\n\
         \nSuggestion: meta.get-function(\\$)\n\
         \nMore info: https://sass-lang.com/d/meta-escape\n\
         \n  ,\
         \n4 | a {b: meta.get-function(string.unquote(\"\\\\24\"))}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n    input.scss 4:7  root stylesheet\n\
         \nError: Function not found: \\24\
         \n  ,\
         \n4 | a {b: meta.get-function(string.unquote(\"\\\\24\"))}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 4:7  root stylesheet",
            );
        }
        #[test]
        #[ignore] // wrong error
        fn semantic() {
            let runner = runner().with_cwd("semantic");
            assert_eq!(
                runner.err(
                    "@use \"sass:meta\";\
             \n@use \"sass:string\";\
             \n@function \\$($arg) {@return $arg + 1}\
             \na {b: meta.get-function(string.unquote(\"$\"))}\n"
                ),
                "DEPRECATION WARNING [meta-escape]: meta.get-function() will throw an error or\
         \nthe unquoted string `$` in Dart Sass 3.0.0 because it\
         \nisn\'t a valid CSS identifier.\n\
         \nMore info: https://sass-lang.com/d/meta-escape\n\
         \n  ,\
         \n4 | a {b: meta.get-function(string.unquote(\"$\"))}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n    input.scss 4:7  root stylesheet\n\
         \nError: Function not found: $\
         \n  ,\
         \n4 | a {b: meta.get-function(string.unquote(\"$\"))}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 4:7  root stylesheet",
            );
        }
    }
}
#[test]
#[ignore] // wrong error
fn function_exists() {
    let runner = runner().with_cwd("function_exists");
    assert_eq!(
        runner.err(
            "@use \"sass:meta\";\n\
             \n@function add-two($v) {\
             \n  @return $v + 2;\
             \n}\n\
             \n$add-two-fn: meta.get-function(add-two);\n\
             \n.error {\
             \n  error: meta.get-function($add-two-fn);\
             \n}\n"
        ),
        "Error: $name: get-function(\"add-two\") is not a string.\
         \n   ,\
         \n10 |   error: meta.get-function($add-two-fn);\
         \n   |          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n   \'\
         \n  input.scss 10:10  root stylesheet",
    );
}
mod module {
    fn runner() -> crate::TestRunner {
        super::runner().with_cwd("module")
    }

    #[test]
    fn and_css() {
        let runner = runner().with_cwd("and_css");
        assert_eq!(
        runner.err(
            "@use \"sass:color\";\
             \n@use \"sass:meta\";\
             \na {b: meta.get-function(\"red\", $css: true, $module: \"color\")}\n"
        ),
        "Error: $css and $module may not both be passed at once.\
         \n  ,\
         \n3 | a {b: meta.get-function(\"red\", $css: true, $module: \"color\")}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 3:7  root stylesheet",
    );
    }
    #[test]
    #[ignore] // wrong error
    fn built_in_but_not_loaded() {
        let runner = runner().with_cwd("built_in_but_not_loaded");
        assert_eq!(
            runner.err(
                "@use \"sass:meta\";\
             \na {b: meta.get-function(\"red\", $module: \"color\")}\n"
            ),
            "Error: There is no module with namespace \"color\".\
         \n  ,\
         \n2 | a {b: meta.get-function(\"red\", $module: \"color\")}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 2:7  root stylesheet",
        );
    }
    #[test]
    #[ignore] // wrong error
    fn dash_sensitive() {
        let runner = runner().with_cwd("dash_sensitive");
        assert_eq!(
            runner.err(
                "@use \"sass:color\" as a-b;\
             \n@use \"sass:meta\";\
             \nc {d: meta.get-function(\"c\", $module: \"a_b\")}\n"
            ),
            "Error: There is no module with namespace \"a_b\".\
         \n  ,\
         \n3 | c {d: meta.get-function(\"c\", $module: \"a_b\")}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 3:7  root stylesheet",
        );
    }
    #[test]
    #[ignore] // wrong error
    fn non_existent() {
        let runner = runner().with_cwd("non_existent");
        assert_eq!(
            runner.err(
                "@use \"sass:meta\";\
             \na {b: meta.get-function(\"c\", $module: \"d\")}\n"
            ),
            "Error: There is no module with namespace \"d\".\
         \n  ,\
         \n2 | a {b: meta.get-function(\"c\", $module: \"d\")}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 2:7  root stylesheet",
        );
    }
    #[test]
    fn undefined() {
        let runner = runner().with_cwd("undefined");
        assert_eq!(
            runner.err(
                "@use \"sass:color\";\
             \n@use \"sass:meta\";\
             \na {b: meta.get-function(\"c\", $module: \"color\")}\n"
            ),
            "Error: Function not found: \"c\"\
         \n  ,\
         \n3 | a {b: meta.get-function(\"c\", $module: \"color\")}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 3:7  root stylesheet",
        );
    }
}
#[test]
fn non_existent() {
    let runner = runner().with_cwd("non_existent");
    assert_eq!(
        runner.err(
            "@use \"sass:meta\";\
             \na {b: meta.get-function(does-not-exist)}\n"
        ),
        "Error: Function not found: does-not-exist\
         \n  ,\
         \n2 | a {b: meta.get-function(does-not-exist)}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 2:7  root stylesheet",
    );
}
mod through_forward {
    fn runner() -> crate::TestRunner {
        super::runner().with_cwd("through_forward")
    }

    #[test]
    fn hide() {
        let runner = runner().with_cwd("hide");
        assert_eq!(
            runner.err(
                "@use \"sass:meta\";\
             \n@use \"midstream\" as *;\
             \na {\
             \n  b: meta.call(meta.get-function(c));\
             \n}\n"
            ),
            "Error: Function not found: c\
         \n  ,\
         \n4 |   b: meta.call(meta.get-function(c));\
         \n  |                ^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 4:16  root stylesheet",
        );
    }
    #[test]
    fn show() {
        let runner = runner().with_cwd("show");
        assert_eq!(
            runner.err(
                "@use \"sass:meta\";\
             \n@use \"midstream\" as *;\
             \na {\
             \n  b: meta.call(meta.get-function(d));\
             \n}\n"
            ),
            "Error: Function not found: d\
         \n  ,\
         \n4 |   b: meta.call(meta.get-function(d));\
         \n  |                ^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 4:16  root stylesheet",
        );
    }
}
