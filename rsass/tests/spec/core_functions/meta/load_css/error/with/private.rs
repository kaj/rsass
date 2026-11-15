//! Tests auto-converted from "sass-spec/spec/core_functions/meta/load_css/error/with/private.hrx"

fn runner() -> crate::TestRunner {
    super::runner()
        .with_cwd("private")
        .mock_file("different/_other.scss", "$_a: c !default;\nd {e: $_a}\n")
        .mock_file(
            "matching/dash/_other.scss",
            "$-a: c !default;\nd {e: $-a}\n",
        )
        .mock_file(
            "matching/underscore/_other.scss",
            "$_a: c !default;\nd {e: $_a}\n",
        )
}

#[test]
#[ignore] // missing error
fn different() {
    let runner = runner().with_cwd("different");
    assert_eq!(
        runner.err(
            "@use \"sass:meta\";\
             \n@include meta.load-css(\"other\", $with: (\"-a\": b));\n"
        ),
        "Error: Private variable $-a can\'t be configured.\
         \n  ,\
         \n2 | @include meta.load-css(\"other\", $with: (\"-a\": b));\
         \n  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 2:1  root stylesheet",
    );
}
mod matching {
    fn runner() -> crate::TestRunner {
        super::runner().with_cwd("matching")
    }

    #[test]
    #[ignore] // missing error
    fn dash() {
        let runner = runner().with_cwd("dash");
        assert_eq!(
            runner.err(
                "@use \"sass:meta\";\
             \n@include meta.load-css(\"other\", $with: (\"-a\": b));\n"
            ),
            "Error: Private variable $-a can\'t be configured.\
         \n  ,\
         \n2 | @include meta.load-css(\"other\", $with: (\"-a\": b));\
         \n  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 2:1  root stylesheet",
        );
    }
    #[test]
    #[ignore] // missing error
    fn underscore() {
        let runner = runner().with_cwd("underscore");
        assert_eq!(
            runner.err(
                "@use \"sass:meta\";\
             \n@include meta.load-css(\"other\", $with: (\"_a\": b));\n"
            ),
            "Error: Private variable $-a can\'t be configured.\
         \n  ,\
         \n2 | @include meta.load-css(\"other\", $with: (\"_a\": b));\
         \n  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 2:1  root stylesheet",
        );
    }
}
