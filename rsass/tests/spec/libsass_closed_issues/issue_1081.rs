//! Tests auto-converted from "sass-spec/spec/libsass-closed-issues/issue_1081.hrx"

fn runner() -> crate::TestRunner {
    super::runner()
        .with_cwd("issue_1081")
        .mock_file("_import.scss", "import-before {\n  foo: $foo;\n}\n\n$foo: baz !global !default;\n\nimport-after {\n  foo: $foo;\n}\n")
}

#[test]
#[ignore] // missing error
fn test() {
    assert_eq!(
        runner().err(
            "$foo: foo !global !default;\n\
             \ndefault {\
             \n  foo: $foo;\
             \n}\n\
             \n$foo: bar;\n\
             \nafter {\
             \n  @import \"import\";\
             \n  foo: $foo;\
             \n}\n"
        ),
        "DEPRECATION WARNING [import]: Sass @import rules are deprecated and will be removed in Dart Sass 3.0.0.\n\
         \nMore info and automated migrator: https://sass-lang.com/d/import\n\
         \n   ,\
         \n10 |   @import \"import\";\
         \n   |           ^^^^^^^^\
         \n   \'\
         \n    input.scss 10:11  root stylesheet\n\
         \nError: !global assignments may not declare new variables.\
         \n  ,\
         \n1 | $foo: foo !global !default;\
         \n  | ^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 1:1  root stylesheet",
    );
}
