//! Tests auto-converted from "sass-spec/spec/core_functions/global/color/alpha.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("alpha")
}

#[test]
fn color() {
    assert_eq!(
        runner().ok("a {b: alpha(#abcdef)}\n"),
        "a {\
         \n  b: 1;\
         \n}\n"
    );
}
mod error {
    use super::runner;

    #[test]
    #[ignore] // wrong error
    fn quoted_string() {
        assert_eq!(
            runner().err(
                "@use \"sass:color\";\
             \na {b: alpha(\"c=d\")}\n"
            ),
            "DEPRECATION WARNING [global-builtin]: Global built-in functions are deprecated and will be removed in Dart Sass 3.0.0.\
         \nUse color.alpha instead.\n\
         \nMore info and automated migrator: https://sass-lang.com/d/import\n\
         \n  ,\
         \n2 | a {b: alpha(\"c=d\")}\
         \n  |       ^^^^^^^^^^^^\
         \n  \'\
         \n    input.scss 2:7  root stylesheet\n\
         \nDEPRECATION WARNING [color-opacity]: alpha() is deprecated. Suggestion:\n\
         \ncolor.channel($color, \"alpha\")\n\
         \nMore info: https://sass-lang.com/d/color-opacity\n\
         \n  ,\
         \n2 | a {b: alpha(\"c=d\")}\
         \n  |       ^^^^^^^^^^^^\
         \n  \'\
         \n    input.scss 2:7  root stylesheet\n\
         \nError: $color: \"c=d\" is not a color.\
         \n  ,\
         \n2 | a {b: alpha(\"c=d\")}\
         \n  |       ^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 2:7  root stylesheet",
        );
    }
    mod unquoted_string {
        use super::runner;

        #[test]
        #[ignore] // wrong error
        fn no_equals() {
            assert_eq!(
                runner().err(
                    "@use \"sass:color\";\
             \na {b: alpha(cd)}\n"
                ),
                "DEPRECATION WARNING [global-builtin]: Global built-in functions are deprecated and will be removed in Dart Sass 3.0.0.\
         \nUse color.alpha instead.\n\
         \nMore info and automated migrator: https://sass-lang.com/d/import\n\
         \n  ,\
         \n2 | a {b: alpha(cd)}\
         \n  |       ^^^^^^^^^\
         \n  \'\
         \n    input.scss 2:7  root stylesheet\n\
         \nDEPRECATION WARNING [color-opacity]: alpha() is deprecated. Suggestion:\n\
         \ncolor.channel($color, \"alpha\")\n\
         \nMore info: https://sass-lang.com/d/color-opacity\n\
         \n  ,\
         \n2 | a {b: alpha(cd)}\
         \n  |       ^^^^^^^^^\
         \n  \'\
         \n    input.scss 2:7  root stylesheet\n\
         \nError: $color: cd is not a color.\
         \n  ,\
         \n2 | a {b: alpha(cd)}\
         \n  |       ^^^^^^^^^\
         \n  \'\
         \n  input.scss 2:7  root stylesheet",
            );
        }
        #[test]
        #[ignore] // wrong error
        fn non_identifier_before_equals() {
            assert_eq!(
                runner().err(
                    "@use \"sass:color\";\
             \n@use \"sass:string\";\
             \na {b: alpha(string.unquote(\"1=c\"))}\n"
                ),
                "DEPRECATION WARNING [global-builtin]: Global built-in functions are deprecated and will be removed in Dart Sass 3.0.0.\
         \nUse color.alpha instead.\n\
         \nMore info and automated migrator: https://sass-lang.com/d/import\n\
         \n  ,\
         \n3 | a {b: alpha(string.unquote(\"1=c\"))}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n    input.scss 3:7  root stylesheet\n\
         \nDEPRECATION WARNING [color-opacity]: alpha() is deprecated. Suggestion:\n\
         \ncolor.channel($color, \"alpha\")\n\
         \nMore info: https://sass-lang.com/d/color-opacity\n\
         \n  ,\
         \n3 | a {b: alpha(string.unquote(\"1=c\"))}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n    input.scss 3:7  root stylesheet\n\
         \nError: $color: 1=c is not a color.\
         \n  ,\
         \n3 | a {b: alpha(string.unquote(\"1=c\"))}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 3:7  root stylesheet",
            );
        }
    }
}
mod filter {
    use super::runner;

    #[test]
    fn multi_args() {
        assert_eq!(
            runner().ok("a {b: alpha(c=d, e=f, g=h)}\n"),
            "a {\
         \n  b: alpha(c=d, e=f, g=h);\
         \n}\n"
        );
    }
    #[test]
    fn one_arg() {
        assert_eq!(
            runner().ok("a {b: alpha(c=d)}\n"),
            "a {\
         \n  b: alpha(c=d);\
         \n}\n"
        );
    }
    #[test]
    fn space_before_equals() {
        assert_eq!(
            runner().ok("@use \"sass:color\";\
             \n@use \"sass:string\";\
             \na {b: alpha(string.unquote(\"c = d\"))}\n"),
            "a {\
         \n  b: alpha(c = d);\
         \n}\n"
        );
    }
}
