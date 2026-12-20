//! Tests auto-converted from "sass-spec/spec/libsass-closed-issues/issue_590.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("issue_590")
}

#[test]
#[ignore] // wrong result
fn test() {
    assert_eq!(
        runner().ok("foo {\
             \n  foo: 1/2;\
             \n  foo: 0.5;\
             \n  foo: (1/2);\
             \n  foo: 1/2 == 0.5;\
             \n  foo: (1/2) == 0.5;\
             \n}\n"),
        "foo {\
         \n  foo: 1 / 2;\
         \n  foo: 0.5;\
         \n  foo: 1 / 2;\
         \n  foo: 1 / false;\
         \n  foo: false;\
         \n}\n"
    );
}
