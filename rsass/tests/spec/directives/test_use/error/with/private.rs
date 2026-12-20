//! Tests auto-converted from "sass-spec/spec/directives/use/error/with/private.hrx"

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
        runner.err("@use \"other\" with ($-a: b);\n"),
        "Error: Private variables can\'t be configured.\
         \n  ,\
         \n1 | @use \"other\" with ($-a: b);\
         \n  |                    ^^^\
         \n  \'\
         \n  input.scss 1:20  root stylesheet",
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
            runner.err("@use \"other\" with ($-a: b);\n"),
            "Error: Private variables can\'t be configured.\
         \n  ,\
         \n1 | @use \"other\" with ($-a: b);\
         \n  |                    ^^^\
         \n  \'\
         \n  input.scss 1:20  root stylesheet",
        );
    }
    #[test]
    #[ignore] // missing error
    fn underscore() {
        let runner = runner().with_cwd("underscore");
        assert_eq!(
            runner.err("@use \"other\" with ($_a: b);\n"),
            "Error: Private variables can\'t be configured.\
         \n  ,\
         \n1 | @use \"other\" with ($_a: b);\
         \n  |                    ^^^\
         \n  \'\
         \n  input.scss 1:20  root stylesheet",
        );
    }
}
