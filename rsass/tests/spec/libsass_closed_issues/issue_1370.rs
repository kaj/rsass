//! Tests auto-converted from "sass-spec/spec/libsass-closed-issues/issue_1370.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("issue_1370")
}

#[test]
#[ignore] // wrong result
fn test() {
    assert_eq!(
        runner().ok("@mixin ico-common($imgUrl){\
             \n    display: inline-block;\
             \n    background: url(i/$imgUrl);\
             \n    background-repeat: no-repeat;\
             \n}\n\
             \n@mixin ico-size($width,$height){\
             \n    width: $width;\
             \n    height: $height;\
             \n}\n\
             \n.test{\
             \n    @include ico-common(\"icon.png\");\n\
             \n    @include ico-size(100px, 100px);\
             \n}"),
        ".test {\
         \n  display: inline-block;\
         \n  background: url(i / \"icon.png\");\
         \n  background-repeat: no-repeat;\
         \n  width: 100px;\
         \n  height: 100px;\
         \n}\n"
    );
}
