//! Tests auto-converted from "sass-spec/spec/libsass-closed-issues/issue_1060.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("issue_1060")
}

#[test]
#[ignore] // missing error
fn test() {
    assert_eq!(
        runner().err(
            "foo {\
             \n  @if true {\
             \n    foo: true;\
             \n  } @elseif true {\
             \n    foo: false;\
             \n  } @else {\
             \n    foo: false;\
             \n  }\n\
             \n  @if true {\
             \n    bar: true;\
             \n  } @else if true {\
             \n    bar: false;\
             \n  } @else {\
             \n    bar: false;\
             \n  }\
             \n}\n"
        ),
        "Error: This at-rule is not allowed here.\
         \n  ,\
         \n6 |   } @else {\
         \n  |     ^^^^^^\
         \n  \'\
         \n  input.scss 6:5  root stylesheet",
    );
}
