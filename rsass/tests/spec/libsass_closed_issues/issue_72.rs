//! Tests auto-converted from "sass-spec/spec/libsass-closed-issues/issue_72.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("issue_72")
}

#[test]
fn test() {
    assert_eq!(
        runner().ok(
            "test {\
             \n  filter: progid:DXImageTransform.Microsoft.gradient( startColorstr=\'#223344\', endColorstr=\'#112233\',GradientType=0 );\
             \n}\n\
             \n@mixin opacity($opacity) {\
             \n    opacity: $opacity / 100;\
             \n    filter: alpha(opacity=$opacity);\
             \n}"
        ),
        "test {\
         \n  filter: progid:DXImageTransform.Microsoft.gradient( startColorstr=\'#223344\', endColorstr=\'#112233\',GradientType=0 );\
         \n}\n"
    );
}
