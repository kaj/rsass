//! Tests auto-converted from "sass-spec/spec/libsass/variable-scoping/feature-test.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("feature-test")
}

#[test]
fn test() {
    assert_eq!(
        runner().err(
            "@use \"sass:meta\";\
             \n@if meta.feature-exists(global-variable-shadowing) {\
             \n  div {\
             \n    feature: true;\
             \n  }\
             \n}"
        ),
        "Error: Undefined function.\
         \n  ,\
         \n2 | @if meta.feature-exists(global-variable-shadowing) {\
         \n  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 2:5  root stylesheet",
    );
}
