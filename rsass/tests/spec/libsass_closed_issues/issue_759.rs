//! Tests auto-converted from "sass-spec/spec/libsass-closed-issues/issue_759.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("issue_759")
}

#[test]
#[ignore] // missing error
fn test() {
    assert_eq!(
        runner().err(
            "$a: 10px !global !default;\
             \n$b: 20px !default !global;\
             \n$c: 30px !default !default !default !global !global !global;\
             \n$d: 40px !global !global !global !default !default !default;\
             \n$e: 50px !global !default !global !default !global !default;\n\
             \nfoo {\
             \n  a: $a;\
             \n  b: $b;\
             \n  c: $c;\
             \n  d: $d;\
             \n  e: $e;\
             \n}\n"
        ),
        "Error: Only one !default is allowed per declaration.\
         \n  ,\
         \n3 | $c: 30px !default !default !default !global !global !global;\
         \n  |                   ^^^^^^^^\
         \n  \'\
         \n  input.scss 3:19  root stylesheet",
    );
}
