//! Tests auto-converted from "sass-spec/spec/libsass/at-error/feature-test.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("feature-test")
}

#[test]
fn test() {
    assert_eq!(
        runner().err(
            "@use \"sass:meta\";\
             \n@if meta.feature-exists(at-error) {\
             \n  div {\
             \n    feature: true;\
             \n  }\
             \n}\n"
        ),
        "Error: Undefined function.\
         \n  ,\
         \n2 | @if meta.feature-exists(at-error) {\
         \n  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 2:5  root stylesheet",
    );
}
