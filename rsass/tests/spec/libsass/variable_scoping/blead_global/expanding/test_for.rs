//! Tests auto-converted from "sass-spec/spec/libsass/variable-scoping/blead-global/expanding/for.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("for")
}

#[test]
#[ignore] // missing error
fn test() {
    assert_eq!(
        runner().err(
            "@use \"sass:meta\";\
             \n$continue: true;\
             \n$root_default: initial;\
             \n$root_implicit: initial;\
             \n$root_explicit: initial !global;\n\
             \n@for $outer from 1 to 2 {\
             \n  $root_implicit: outer;\
             \n  $root_explicit: outer !global;\
             \n  $root_default: outer !default;\
             \n  $local_implicit: outer;\
             \n  $local_explicit: outer !global;\
             \n  $local_default: outer !default;\
             \n  @for $inner from 3 to 4 {\
             \n    $root_implicit: inner;\
             \n    $root_explicit: inner !global;\
             \n    $root_default: inner !default;\
             \n    $local_implicit: inner;\
             \n    $local_explicit: inner !global;\
             \n    $local_default: inner !default;\
             \n  }\
             \n}\n\
             \nresult {\
             \n  @if meta.variable-exists(outer) {\
             \n    outer: $outer;\
             \n  }\
             \n  @if meta.variable-exists(inner) {\
             \n    inner: $inner;\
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
         \n5 | $root_explicit: initial !global;\
         \n  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 5:1  root stylesheet",
    );
}
