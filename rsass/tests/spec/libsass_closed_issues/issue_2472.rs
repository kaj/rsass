//! Tests auto-converted from "sass-spec/spec/libsass-closed-issues/issue_2472.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("issue_2472")
}

#[test]
#[ignore] // missing error
fn test() {
    assert_eq!(
        runner().err(
            "@function dark(\
             \n  $color,\
             \n  $args...\
             \n) {\
             \n  @return call(\'darken\', $color, $args...);\
             \n}\n\
             \n@function dark2(\
             \n  $args...\
             \n) {\
             \n  @return call(\'darken\', $args...);\
             \n}\n\
             \n$arg: join((), 5%);\n\
             \n.single {\
             \n  direct: darken(#102030, 5%);\
             \n  arg: darken(#102030, $arg...);\
             \n  call: call(\'darken\', #102030, $arg...);\
             \n  function: dark(#102030, 5%);\
             \n  function2: dark2(#102030, 5%);\
             \n}"
        ),
        "DEPRECATION WARNING [global-builtin]: Global built-in functions are deprecated and will be removed in Dart Sass 3.0.0.\
         \nUse list.join instead.\n\
         \nMore info and automated migrator: https://sass-lang.com/d/import\n\
         \n   ,\
         \n14 | $arg: join((), 5%);\
         \n   |       ^^^^^^^^^^^^\
         \n   \'\
         \n    input.scss 14:7  root stylesheet\n\
         \nDEPRECATION WARNING [global-builtin]: Global built-in functions are deprecated and will be removed in Dart Sass 3.0.0.\
         \nUse meta.call instead.\n\
         \nMore info and automated migrator: https://sass-lang.com/d/import\n\
         \n   ,\
         \n19 |   call: call(\'darken\', #102030, $arg...);\
         \n   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n   \'\
         \n    input.scss 19:9  root stylesheet\n\
         \nError: $function: \"darken\" is not a function reference.\
         \nCall meta.get-function() to get a reference for a function name.\
         \n   ,\
         \n19 |   call: call(\'darken\', #102030, $arg...);\
         \n   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n   \'\
         \n  input.scss 19:9  root stylesheet",
    );
}
