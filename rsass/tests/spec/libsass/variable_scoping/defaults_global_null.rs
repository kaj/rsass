//! Tests auto-converted from "sass-spec/spec/libsass/variable-scoping/defaults-global-null.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("defaults-global-null")
}

#[test]
#[ignore] // missing error
fn test() {
    assert_eq!(
        runner().err(
            "div {\
             \n  $foo: null !default !global;\
             \n  $foo: inner !default !global;\
             \n  $foo: null !default !global;\
             \n  $foo: lexical;\
             \n  inner { foo: $foo; }\
             \n}\n\
             \n$foo: null !default !global;\
             \n$foo: outer !default !global;\
             \n$foo: null !default !global;\
             \nouter { foo: $foo; }\n\
             \ndiv {\
             \n  $foo: null !default !global;\
             \n  $foo: footer !default !global;\
             \n  $foo: null !default !global;\
             \n  $foo: lexical;\
             \n  inner { foo: $foo; }\
             \n}\n"
        ),
        "Error: !global assignments may not declare new variables.\
         \n  ,\
         \n2 |   $foo: null !default !global;\
         \n  |   ^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 2:3  root stylesheet",
    );
}
