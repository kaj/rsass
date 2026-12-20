//! Tests auto-converted from "sass-spec/spec/core_functions/global/obsolete.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("obsolete")
}

#[test]
fn feature_exists() {
    assert_eq!(
        runner().ok("a {b: feature-exists(at-error)}\n"),
        "a {\
         \n  b: feature-exists(at-error);\
         \n}\n"
    );
}
