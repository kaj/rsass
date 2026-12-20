//! Tests auto-converted from "sass-spec/spec/libsass/conversions.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("conversions")
}

#[test]
#[ignore] // wrong error
fn test() {
    assert_eq!(
        runner().err(
            "div {\
             \n  width: 3cm * 2in * 2in / 1cm / 1cm;\
             \n  width: 3cm * 2in / 1cm;\
             \n  width: 4cm * (12in / 3in);\
             \n}"
        ),
        "Error: Undefined operation \"4cm * (12in / 3in)\".\
         \n  ,\
         \n4 |   width: 4cm * (12in / 3in);\
         \n  |          ^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 4:10  root stylesheet",
    );
}
