//! Tests auto-converted from "sass-spec/spec/non_conformant/basic/59_if_expression.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("59_if_expression")
}

#[test]
#[ignore] // wrong result
fn test() {
    assert_eq!(
        runner().ok(
            "@use \"sass:string\";\
             \n$x: 0;\
             \n$if-false: whatever;\n\
             \ndiv {\
             \n  foo: if($if-true: hey, $if-false: ho, $condition: true);\
             \n  foo: if($if-true: hey, $if-false: ho, $condition: false);\
             \n  foo: if($x != 0, if($x, true, false), string.unquote(\"x is zero\"));\
             \n  foo: if(false, 1/0, $if-false: $if-false);\
             \n}"
        ),
        "div {\
         \n  foo: hey;\
         \n  foo: ho;\
         \n  foo: x is zero;\
         \n  foo: whatever;\
         \n}\n"
    );
}
