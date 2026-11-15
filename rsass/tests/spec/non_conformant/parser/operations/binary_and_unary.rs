//! Tests auto-converted from "sass-spec/spec/non_conformant/parser/operations/binary-and-unary.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("binary-and-unary")
}

#[test]
#[ignore] // unexepected error
fn test() {
    assert_eq!(
        runner().ok("foo {\
             \n  minus-before-minus: - 1 - 2;\
             \n  minus-after-minus:  1 - - 2;\
             \n  plus-before-minus:  + 1 - 2;\
             \n  plus-after-minus:   1 - + 2;\
             \n  not-before-plus:    not 1 + 2;\
             \n  not-after-plus:     1 + not 2;\n\
             \n  minus-after-comma:  (1, - 2);\
             \n  plus-after-comma:   (1, + 2);\
             \n  slash-after-comma:  (1, / 2);\
             \n  not-after-comma:    (1, not 2);\
             \n}\n"),
        "foo {\
         \n  minus-before-minus: -3;\
         \n  minus-after-minus: 3;\
         \n  plus-before-minus: -1;\
         \n  plus-after-minus: -1;\
         \n  not-before-plus: false2;\
         \n  not-after-plus: 1false;\
         \n  minus-after-comma: 1, -2;\
         \n  plus-after-comma: 1, 2;\
         \n  slash-after-comma: 1, /2;\
         \n  not-after-comma: 1, false;\
         \n}\n"
    );
}
