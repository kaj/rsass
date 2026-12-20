//! Tests auto-converted from "sass-spec/spec/libsass-closed-issues/issue_893.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("issue_893")
}

#[test]
#[ignore] // missing error
fn test() {
    assert_eq!(
        runner().err(
            "$gutter: 20px;\n\
             \n.row {\
             \n  margin: 0 -$gutter;\
             \n}"
        ),
        "Error: This operation could either be parsed as:\n\
         \n    0 - $gutter\n\
         \nor:\n\
         \n    0 (-$gutter)\n\
         \nAdd a space after - to make it a binary operation or wrap it in parentheses to\
         \nmake it a unary operation.\n\
         \nMore info and automated migrator: https://sass-lang.com/d/strict-unary\
         \n  ,\
         \n4 |   margin: 0 -$gutter;\
         \n  |           ^^^^^^^^^^\
         \n  \'\
         \n  input.scss 4:11  root stylesheet",
    );
}
