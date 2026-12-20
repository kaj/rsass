//! Tests auto-converted from "sass-spec/spec/core_functions/meta/load/error/with.hrx"

fn runner() -> crate::TestRunner {
    super::runner()
        .with_cwd("with")
        .mock_file("conflict/_left.scss", "$a: left;\n")
        .mock_file("conflict/_midstream.scss", "@use \"left\" as *;\n@use \"right\" as *;\n\n$a: c !default;\n")
        .mock_file("conflict/_right.scss", "$a: right;\n")
        .mock_file("multi_configuration/double_load/both_configured/_other.scss", "$a: c !default;\n")
        .mock_file("multi_configuration/double_load/through_forward/_forwarded.scss", "// This only throws an error because it defines a configurable variable.\n$c: f !default;\n")
        .mock_file("multi_configuration/double_load/through_forward/_midstream.scss", "@forward \"forwarded\";\n\n$a: e !default;\n")
        .mock_file("multi_configuration/double_load/unconfigured_first/_other.scss", "$a: c !default;\n")
        .mock_file("multi_configuration/use_and_load/both_configured/_other.scss", "$a: c !default;\n")
        .mock_file("multi_configuration/use_and_load/load_first/_loads.scss", "@use \"sass:meta\";\n$_: @include meta.load-css(\"other\", $with: (a: b));\n")
        .mock_file("multi_configuration/use_and_load/load_first/_other.scss", "$a: c !default;\n")
        .mock_file("multi_configuration/use_and_load/through_forward/_forwarded.scss", "// This only throws an error because it defines a configurable variable.\n$c: f !default;\n")
        .mock_file("multi_configuration/use_and_load/through_forward/_midstream.scss", "@forward \"forwarded\";\n\n$a: e !default;\n")
        .mock_file("multi_configuration/use_and_load/unconfigured_first/_other.scss", "$a: c !default;\n")
        .mock_file("namespace/_midstream.scss", "@use \"upstream\";\nupstream.$a: c !default;\n")
        .mock_file("namespace/_upstream.scss", "$a: d;\n")
        .mock_file("nested/_other.scss", "c {$a: d !default}\n")
        .mock_file("not_default/_other.scss", "$a: c;\n")
        .mock_file("private/different/_other.scss", "$_a: c !default;\nd {e: $_a}\n")
        .mock_file("private/matching/dash/_other.scss", "$-a: c !default;\nd {e: $-a}\n")
        .mock_file("private/matching/underscore/_other.scss", "$_a: c !default;\nd {e: $_a}\n")
        .mock_file("repeated_variable/_other.scss", "$a-b: c !default;\n")
        .mock_file("through_forward/as/_forwarded.scss", "$a: d !default;\n")
        .mock_file("through_forward/as/_used.scss", "@forward \"forwarded\" as c-*;\n")
        .mock_file("through_forward/hide/_forwarded.scss", "$a: c !default;\n")
        .mock_file("through_forward/hide/_used.scss", "@forward \"forwarded\" hide $a;\n")
        .mock_file("through_forward/show/_forwarded.scss", "$a: d !default;\n")
        .mock_file("through_forward/show/_used.scss", "@forward \"forwarded\" show $c;\n")
        .mock_file("through_forward/with/_forwarded.scss", "$a: d !default;\n")
        .mock_file("through_forward/with/_used.scss", "@forward \"forwarded\" with ($a: c);\n")
        .mock_file("undefined/_other.scss", "// This file defines no variables.\n")
}

#[test]
#[ignore] // wrong error
fn conflict() {
    let runner = runner().with_cwd("conflict");
    assert_eq!(
        runner.err(
            "@use \"sass:meta\";\
             \n$_: meta.load(\"midstream\", $with: (a: b));\n"
        ),
        "Error: This variable is available from multiple global modules.\
         \n    ,--> _midstream.scss\
         \n1   | @use \"left\" as *;\
         \n    | ================ includes variable\
         \n2   | @use \"right\" as *;\
         \n    | ================= includes variable\
         \n... |\
         \n4   | $a: c !default;\
         \n    | ^^^^^^^^^^^^^^ variable use\
         \n    \'\
         \n    ,--> input.scss\
         \n2   | $_: meta.load(\"midstream\", $with: (a: b));\
         \n    |     ===================================== invocation\
         \n    \'\
         \n  _midstream.scss 4:1  load()\
         \n  input.scss 2:5       root stylesheet",
    );
}
#[test]
#[ignore] // wrong error
fn core_module() {
    let runner = runner().with_cwd("core_module");
    assert_eq!(
        runner.err(
            "@use \"sass:meta\";\
             \n$_: meta.load(\"sass:color\", $with: (a: b));\n"
        ),
        "Error: Built-in module sass:color can\'t be configured.\
         \n  ,\
         \n2 | $_: meta.load(\"sass:color\", $with: (a: b));\
         \n  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 2:5  root stylesheet",
    );
}
mod multi_configuration {
    fn runner() -> crate::TestRunner {
        super::runner().with_cwd("multi_configuration")
    }

    mod double_load {
        fn runner() -> crate::TestRunner {
            super::runner().with_cwd("double_load")
        }

        #[test]
        #[ignore] // wrong error
        fn both_configured() {
            let runner = runner().with_cwd("both_configured");
            assert_eq!(
                runner.err(
                    "@use \"sass:meta\";\
             \n$_: meta.load(\"other\", $with: (a: b));\
             \n$_: meta.load(\"other\", $with: (a: b));\n"
                ),
                "Error: _other.scss was already loaded, so it can\'t be configured using \"with\".\
         \n  ,\
         \n2 | $_: meta.load(\"other\", $with: (a: b));\
         \n  |     ================================= original load\
         \n3 | $_: meta.load(\"other\", $with: (a: b));\
         \n  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ new load\
         \n  \'\
         \n  input.scss 3:5  root stylesheet",
            );
        }
        #[test]
        #[ignore] // wrong error
        fn through_forward() {
            let runner = runner().with_cwd("through_forward");
            assert_eq!(
                runner.err(
                    "@use \"sass:meta\";\
             \n$_: meta.load(\"forwarded\");\
             \n$_: meta.load(\"midstream\", $with: (a: b, c: d));\n"
                ),
                "Error: This module was already loaded, so it can\'t be configured using \"with\".\
         \n  ,--> _midstream.scss\
         \n1 | @forward \"forwarded\";\
         \n  | ^^^^^^^^^^^^^^^^^^^^ new load\
         \n  \'\
         \n  ,--> input.scss\
         \n2 | $_: meta.load(\"forwarded\");\
         \n  |     ====================== original load\
         \n3 | $_: meta.load(\"midstream\", $with: (a: b, c: d));\
         \n  |     =========================================== configuration\
         \n  \'\
         \n  _midstream.scss 1:1  load()\
         \n  input.scss 3:5       root stylesheet",
            );
        }
        #[test]
        #[ignore] // wrong error
        fn unconfigured_first() {
            let runner = runner().with_cwd("unconfigured_first");
            assert_eq!(
                runner.err(
                    "@use \"sass:meta\";\
             \n$_: meta.load(\"other\");\
             \n$_: meta.load(\"other\", $with: (a: b));\n"
                ),
                "Error: _other.scss was already loaded, so it can\'t be configured using \"with\".\
         \n  ,\
         \n2 | $_: meta.load(\"other\");\
         \n  |     ================== original load\
         \n3 | $_: meta.load(\"other\", $with: (a: b));\
         \n  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ new load\
         \n  \'\
         \n  input.scss 3:5  root stylesheet",
            );
        }
    }
    mod use_and_load {
        fn runner() -> crate::TestRunner {
            super::runner().with_cwd("use_and_load")
        }

        #[test]
        #[ignore] // wrong error
        fn both_configured() {
            let runner = runner().with_cwd("both_configured");
            assert_eq!(
                runner.err(
                    "@use \"sass:meta\";\
             \n@use \"other\" with ($a: b);\
             \n$_: @include meta.load-css(\"other\", $with: (a: b));\n"
                ),
                "Error: Expected expression.\
         \n  ,\
         \n3 | $_: @include meta.load-css(\"other\", $with: (a: b));\
         \n  |     ^\
         \n  \'\
         \n  input.scss 3:5  root stylesheet",
            );
        }
        #[test]
        #[ignore] // wrong error
        fn load_first() {
            let runner = runner().with_cwd("load_first");
            assert_eq!(
        runner.err(
            "// This indirection is necessary so that we can execute `meta.load-css()` before\
             \n// we begin loading `used`.\
             \n@use \"loads\";\
             \n@use \"other\" with ($a: b);\n"
        ),
        "Error: Expected expression.\
         \n  ,\
         \n2 | $_: @include meta.load-css(\"other\", $with: (a: b));\
         \n  |     ^\
         \n  \'\
         \n  _loads.scss 2:5  @use\
         \n  input.scss 3:1   root stylesheet",
    );
        }
        #[test]
        fn through_forward() {
            let runner = runner().with_cwd("through_forward");
            assert_eq!(
                runner.err(
                    "@use \"sass:meta\";\
             \n@use \"forwarded\";\
             \n$_: meta.load-css(\"midstream\", $with: (a: b, c: d));\n"
                ),
                "Error: Undefined function.\
         \n  ,\
         \n3 | $_: meta.load-css(\"midstream\", $with: (a: b, c: d));\
         \n  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 3:5  root stylesheet",
            );
        }
        #[test]
        fn unconfigured_first() {
            let runner = runner().with_cwd("unconfigured_first");
            assert_eq!(
                runner.err(
                    "@use \"sass:meta\";\
             \n@use \"other\";\
             \n$_: meta.load-css(\"other\", $with: (a: b));\n"
                ),
                "Error: Undefined function.\
         \n  ,\
         \n3 | $_: meta.load-css(\"other\", $with: (a: b));\
         \n  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 3:5  root stylesheet",
            );
        }
    }
}
#[test]
#[ignore] // wrong error
fn namespace() {
    let runner = runner().with_cwd("namespace");
    assert_eq!(
        runner.err(
            "@use \"sass:meta\";\
             \n$_: meta.load(\"midstream\", $with: (a: b));\n"
        ),
        "Error: $a was not declared with !default in the @used module.\
         \n  ,\
         \n2 | $_: meta.load(\"midstream\", $with: (a: b));\
         \n  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 2:5  root stylesheet",
    );
}
#[test]
#[ignore] // wrong error
fn nested() {
    let runner = runner().with_cwd("nested");
    assert_eq!(
        runner.err(
            "@use \"sass:meta\";\
             \n$_: meta.load(\"other\", $with: (a: b));\n"
        ),
        "Error: $a was not declared with !default in the @used module.\
         \n  ,\
         \n2 | $_: meta.load(\"other\", $with: (a: b));\
         \n  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 2:5  root stylesheet",
    );
}
#[test]
#[ignore] // wrong error
fn not_default() {
    let runner = runner().with_cwd("not_default");
    assert_eq!(
        runner.err(
            "@use \"sass:meta\";\
             \n$_: meta.load(\"other\", $with: (a: b));\n"
        ),
        "Error: $a was not declared with !default in the @used module.\
         \n  ,\
         \n2 | $_: meta.load(\"other\", $with: (a: b));\
         \n  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 2:5  root stylesheet",
    );
}
mod private {
    fn runner() -> crate::TestRunner {
        super::runner().with_cwd("private")
    }

    #[test]
    #[ignore] // wrong error
    fn different() {
        let runner = runner().with_cwd("different");
        assert_eq!(
            runner.err(
                "@use \"sass:meta\";\
             \n$module: meta.load(\"other\", $with: (\"-a\": b));\
             \n@include meta.css($module);\n"
            ),
            "Error: Private variable $-a can\'t be configured.\
         \n  ,\
         \n2 | $module: meta.load(\"other\", $with: (\"-a\": b));\
         \n  |          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 2:10  root stylesheet",
        );
    }
    mod matching {
        fn runner() -> crate::TestRunner {
            super::runner().with_cwd("matching")
        }

        #[test]
        #[ignore] // wrong error
        fn dash() {
            let runner = runner().with_cwd("dash");
            assert_eq!(
                runner.err(
                    "@use \"sass:meta\";\
             \n$module: meta.load(\"other\", $with: (\"-a\": b));\
             \n@include meta.css($module);\n"
                ),
                "Error: Private variable $-a can\'t be configured.\
         \n  ,\
         \n2 | $module: meta.load(\"other\", $with: (\"-a\": b));\
         \n  |          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 2:10  root stylesheet",
            );
        }
        #[test]
        #[ignore] // wrong error
        fn underscore() {
            let runner = runner().with_cwd("underscore");
            assert_eq!(
                runner.err(
                    "@use \"sass:meta\";\
             \n$module: meta.load(\"other\", $with: (\"_a\": b));\
             \n@include meta.css($module);\n"
                ),
                "Error: Private variable $-a can\'t be configured.\
         \n  ,\
         \n2 | $module: meta.load(\"other\", $with: (\"_a\": b));\
         \n  |          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 2:10  root stylesheet",
            );
        }
    }
}
#[test]
#[ignore] // wrong error
fn repeated_variable() {
    let runner = runner().with_cwd("repeated_variable");
    assert_eq!(
        runner.err(
            "@use \"sass:meta\";\
             \n$_: meta.load(\"other\", $with: (a-b: c, a_b: c));\n"
        ),
        "Error: The variable $a_b was configured twice.\
         \n  ,\
         \n2 | $_: meta.load(\"other\", $with: (a-b: c, a_b: c));\
         \n  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 2:5  root stylesheet",
    );
}
mod through_forward {
    fn runner() -> crate::TestRunner {
        super::runner().with_cwd("through_forward")
    }

    #[test]
    #[ignore] // wrong error
    fn test_as() {
        let runner = runner().with_cwd("as");
        assert_eq!(
            runner.err(
                "@use \"sass:meta\";\
             \n$_: meta.load(\"used\", $with: (a: b));\n"
            ),
            "Error: $a was not declared with !default in the @used module.\
         \n  ,\
         \n2 | $_: meta.load(\"used\", $with: (a: b));\
         \n  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 2:5  root stylesheet",
        );
    }
    #[test]
    #[ignore] // wrong error
    fn hide() {
        let runner = runner().with_cwd("hide");
        assert_eq!(
            runner.err(
                "@use \"sass:meta\";\
             \n$_: meta.load(\"used\", $with: (a: b));\n"
            ),
            "Error: $a was not declared with !default in the @used module.\
         \n  ,\
         \n2 | $_: meta.load(\"used\", $with: (a: b));\
         \n  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 2:5  root stylesheet",
        );
    }
    #[test]
    #[ignore] // wrong error
    fn show() {
        let runner = runner().with_cwd("show");
        assert_eq!(
            runner.err(
                "@use \"sass:meta\";\
             \n$_: meta.load(\"used\", $with: (a: b));\n"
            ),
            "Error: $a was not declared with !default in the @used module.\
         \n  ,\
         \n2 | $_: meta.load(\"used\", $with: (a: b));\
         \n  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 2:5  root stylesheet",
        );
    }
    #[test]
    #[ignore] // wrong error
    fn with() {
        let runner = runner().with_cwd("with");
        assert_eq!(
            runner.err(
                "@use \"sass:meta\";\
             \n$_: meta.load(\"used\", $with: (a: b));\n"
            ),
            "Error: $a was not declared with !default in the @used module.\
         \n  ,\
         \n2 | $_: meta.load(\"used\", $with: (a: b));\
         \n  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 2:5  root stylesheet",
        );
    }
}
#[test]
#[ignore] // wrong error
fn undefined() {
    let runner = runner().with_cwd("undefined");
    assert_eq!(
        runner.err(
            "@use \"sass:meta\";\
             \n$_: meta.load(\"other\", $with: (a: b));\n"
        ),
        "Error: $a was not declared with !default in the @used module.\
         \n  ,\
         \n2 | $_: meta.load(\"other\", $with: (a: b));\
         \n  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 2:5  root stylesheet",
    );
}
