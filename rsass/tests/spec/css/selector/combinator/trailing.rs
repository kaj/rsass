//! Tests auto-converted from "sass-spec/spec/css/selector/combinator/trailing.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("trailing")
}

#[test]
#[ignore] // wrong result
fn nested() {
    assert_eq!(
        runner().ok("a > {\
             \n  b {c: d}\
             \n}\n"),
        "a > b {\
         \n  c: d;\
         \n}\n"
    );
}
