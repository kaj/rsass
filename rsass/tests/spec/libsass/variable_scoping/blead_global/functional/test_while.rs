//! Tests auto-converted from "sass-spec/spec/libsass/variable-scoping/blead-global/functional/while.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("while")
}

#[test]
#[ignore] // missing error
fn test() {
    assert_eq!(
        runner().err(
            "@use \"sass:meta\";\
             \n$continue_inner: true;\
             \n$continue_outer: true;\
             \n$root_default: initial;\
             \n$root_implicit: initial;\
             \n$root_explicit: initial !global;\n\
             \n@function fn() {\
             \n  @while $continue_outer {\
             \n    $root_implicit: outer;\
             \n    $root_explicit: outer !global;\
             \n    $root_default: outer !default;\
             \n    $local_implicit: outer;\
             \n    $local_explicit: outer !global;\
             \n    $local_default: outer !default;\
             \n    @while $continue_inner {\
             \n      $root_implicit: inner;\
             \n      $root_explicit: inner !global;\
             \n      $root_default: inner !default;\
             \n      $local_implicit: inner;\
             \n      $local_explicit: inner !global;\
             \n      $local_default: inner !default;\
             \n      $continue_inner: false;\
             \n    }\
             \n    $continue_outer: false;\
             \n  }\
             \n  $check_implicit: $root_implicit !global;\
             \n  $check_explicit: $root_explicit !global;\
             \n  $check_default: $root_default !global;\
             \n  @return null;\
             \n}\n\
             \nresult {\
             \n  fn: fn();\
             \n  @if meta.variable-exists(continue_outer) {\
             \n    continue_outer: $continue_outer;\
             \n  }\
             \n  @if meta.variable-exists(continue_inner) {\
             \n    continue_inner: $continue_inner;\
             \n  }\
             \n  @if meta.variable-exists(check_implicit) {\
             \n    check_implicit: $check_implicit;\
             \n  }\
             \n  @if meta.variable-exists(check_explicit) {\
             \n    check_explicit: $check_explicit;\
             \n  }\
             \n  @if meta.variable-exists(check_default) {\
             \n    check_default: $check_default;\
             \n  }\
             \n  root_default: $root_default;\
             \n  root_implicit: $root_implicit;\
             \n  root_explicit: $root_explicit;\
             \n  @if meta.variable-exists(local_default) {\
             \n    local_default: $local_default;\
             \n  }\
             \n  @if meta.variable-exists(local_implicit) {\
             \n    local_implicit: $local_implicit;\
             \n  }\
             \n  @if meta.variable-exists(local_explicit) {\
             \n    local_explicit: $local_explicit;\
             \n  }\
             \n}\n"
        ),
        "Error: !global assignments may not declare new variables.\
         \n  ,\
         \n6 | $root_explicit: initial !global;\
         \n  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 6:1  root stylesheet",
    );
}
