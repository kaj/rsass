//! Tests auto-converted from "sass-spec/spec/core_functions/meta/load_css/error/with/unquoted.hrx"

fn runner() -> crate::TestRunner {
    super::runner()
        .with_cwd("unquoted")
        .mock_file(
            "dash_insensitive/_other.scss",
            "$a-b: original !default;\nc {d: $a-b}\n",
        )
        .mock_file(
            "non_normalized/_other.scss",
            "$\\$: original !default;\na {b: $\\$}\n",
        )
        .mock_file(
            "semantic/_other.scss",
            "$\\$: original !default;\na {b: $\\$}\n",
        )
}

#[test]
#[ignore] // missing error
fn dash_insensitive() {
    let runner = runner().with_cwd("dash_insensitive");
    assert_eq!(
        runner.err(
            "@use \"sass:meta\";\
             \n@use \"sass:string\";\
             \n@include meta.load-css(\"other\", $with: (string.unquote(\"a\\\\5f b\"): override));\n"
        ),
        "DEPRECATION WARNING [meta-escape]: meta.load-css() will interpret the\
         \nunquoted string `a\\5f b` as its value with escapes resolved in Dart Sass 3.0.0. For forwards-compatibility, use an unquoted string in canonical form instead:\n\
         \nSuggestion: meta.load-css(..., $with: (a_b: ...))\n\
         \nMore info: https://sass-lang.com/d/meta-escape\n\
         \n  ,\
         \n3 | @include meta.load-css(\"other\", $with: (string.unquote(\"a\\\\5f b\"): override));\
         \n  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n    input.scss 3:1  root stylesheet\n\
         \nError: $a\\5f b was not declared with !default in the @used module.\
         \n  ,\
         \n3 | @include meta.load-css(\"other\", $with: (string.unquote(\"a\\\\5f b\"): override));\
         \n  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 3:1  root stylesheet",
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
             \n@include meta.load-css(\"other\", $with: (string.unquote(\"\\\\24\"): override));\n"
        ),
        "DEPRECATION WARNING [meta-escape]: meta.load-css() will interpret the\
         \nunquoted string `\\24` as its value with escapes resolved in Dart Sass 3.0.0. For forwards-compatibility, use an unquoted string in canonical form instead:\n\
         \nSuggestion: meta.load-css(..., $with: (\\$: ...))\n\
         \nMore info: https://sass-lang.com/d/meta-escape\n\
         \n  ,\
         \n3 | @include meta.load-css(\"other\", $with: (string.unquote(\"\\\\24\"): override));\
         \n  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n    input.scss 3:1  root stylesheet\n\
         \nError: $\\24 was not declared with !default in the @used module.\
         \n  ,\
         \n3 | @include meta.load-css(\"other\", $with: (string.unquote(\"\\\\24\"): override));\
         \n  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 3:1  root stylesheet",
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
             \n@include meta.load-css(\"other\", $with: (string.unquote(\"$\"): override));\n"
        ),
        "DEPRECATION WARNING [meta-escape]: meta.load-css() will throw an error or\
         \nthe unquoted string `$` in Dart Sass 3.0.0 because it\
         \nisn\'t a valid CSS identifier.\n\
         \nMore info: https://sass-lang.com/d/meta-escape\n\
         \n  ,\
         \n3 | @include meta.load-css(\"other\", $with: (string.unquote(\"$\"): override));\
         \n  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n    input.scss 3:1  root stylesheet\n\
         \nError: $$ was not declared with !default in the @used module.\
         \n  ,\
         \n3 | @include meta.load-css(\"other\", $with: (string.unquote(\"$\"): override));\
         \n  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 3:1  root stylesheet",
    );
}
