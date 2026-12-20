//! Tests auto-converted from "sass-spec/spec/libsass/variable-scoping/defaults-global.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("defaults-global")
}

#[test]
#[ignore] // missing error
fn test() {
    assert_eq!(
        runner().err(
            "div {\
             \n  $foo: inner !default !global;\
             \n  $foo: lexical;\
             \n  inner { foo: $foo; }\
             \n}\n\
             \n$foo: outer !default !global;\
             \nouter { foo: $foo; }\n\
             \ndiv {\
             \n  $foo: footer !default !global;\
             \n  $foo: lexical;\
             \n  inner { foo: $foo; }\
             \n}\n"
        ),
        "Error: !global assignments may not declare new variables.\
         \n  ,\
         \n2 |   $foo: inner !default !global;\
         \n  |   ^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 2:3  root stylesheet",
    );
}
