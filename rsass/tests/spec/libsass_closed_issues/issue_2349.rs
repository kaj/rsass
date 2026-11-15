//! Tests auto-converted from "sass-spec/spec/libsass-closed-issues/issue_2349.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("issue_2349")
}

#[test]
#[ignore] // wrong result
fn test() {
    assert_eq!(
        runner().ok("$path1: assets/images; // no errors thrown\
             \n$path2: /images;       // errors thrown\
             \n.test {\
             \n  background: url(#{$path1}/image.png);\
             \n  background: url(#{$path2}/image.png);\
             \n}"),
        ".test {\
         \n  background: url(assets / images/image.png);\
         \n  background: url(/images/image.png);\
         \n}\n"
    );
}
