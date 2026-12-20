//! Tests auto-converted from "sass-spec/spec/libsass/variable-scoping/defaults.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("defaults")
}

#[test]
#[ignore] // missing error
fn test() {
    assert_eq!(
        runner().err(
            "$i: 9;\
             \n$z: 3 !default;\
             \ndiv {\
             \n  asd: $i;\
             \n  $i: 99 !global;\
             \n  $n: 42 !global;\
             \n  qwe: $i;\
             \n  zapf: $z;\
             \n  $z: 84;\
             \n  ding: $z;\
             \n}\
             \ndiv {\
             \n  foo: $n;\
             \n  foo: $i;\
             \n  $i: 999;\
             \n  $n: 999;\
             \n  foo: $n;\
             \n  foo: $i;\
             \n  div {\
             \n    $i: 9999;\
             \n    $n: 9999 !default;\
             \n    bar: $i;\
             \n    bar: $n;\
             \n  }\
             \n  baz: $i;\
             \n}\
             \ndiv {\
             \n  asd: $i;\
             \n  qwe: $n;\
             \n  zap: $z;\
             \n}"
        ),
        "Error: !global assignments may not declare new variables.\
         \n  ,\
         \n6 |   $n: 42 !global;\
         \n  |   ^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 6:3  root stylesheet",
    );
}
