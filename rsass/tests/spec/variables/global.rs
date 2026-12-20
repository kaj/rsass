//! Tests auto-converted from "sass-spec/spec/variables/global.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("global")
}

mod error {
    use super::runner;

    mod first_declaration {
        use super::runner;

        #[test]
        #[ignore] // missing error
        fn function() {
            assert_eq!(
                runner().err(
                    "@function a() {\
             \n  $b: c !global;\
             \n  @return null;\
             \n}\
             \n$_: a();\n"
                ),
                "Error: !global assignments may not declare new variables.\
         \n  ,\
         \n2 |   $b: c !global;\
         \n  |   ^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 2:3  a()\
         \n  input.scss 5:5  root stylesheet",
            );
        }
        #[test]
        #[ignore] // missing error
        fn mixin() {
            assert_eq!(
                runner().err(
                    "@mixin a {\
             \n  $b: c !global;\
             \n}\
             \n@include a;\n"
                ),
                "Error: !global assignments may not declare new variables.\
         \n  ,\
         \n2 |   $b: c !global;\
         \n  |   ^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 2:3  a()\
         \n  input.scss 4:1  root stylesheet",
            );
        }
        #[test]
        #[ignore] // missing error
        fn rule() {
            assert_eq!(
                runner().err(
                    "a {\
             \n  $b: c !global;\
             \n}\n"
                ),
                "Error: !global assignments may not declare new variables.\
         \n  ,\
         \n2 |   $b: c !global;\
         \n  |   ^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 2:3  root stylesheet",
            );
        }
        #[test]
        #[ignore] // missing error
        fn top_level() {
            assert_eq!(
                runner().err("$a: b !global;\n"),
                "Error: !global assignments may not declare new variables.\
         \n  ,\
         \n1 | $a: b !global;\
         \n  | ^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 1:1  root stylesheet",
            );
        }
    }
}
mod overwrites_top_level {
    use super::runner;

    #[test]
    fn function() {
        assert_eq!(
            runner().ok("$a: outer;\
             \n@function b() {\
             \n  $a: inner !global;\
             \n  @return null;\
             \n}\
             \n$_: b();\
             \nc {d: $a}\n"),
            "c {\
         \n  d: inner;\
         \n}\n"
        );
    }
    #[test]
    fn global() {
        assert_eq!(
            runner().ok("$a: first;\n\
             \n// There\'s no point to this !global but it is valid.\
             \n$a: second !global;\
             \nb {c: $a}\n"),
            "b {\
         \n  c: second;\
         \n}\n"
        );
    }
    #[test]
    fn mixin() {
        assert_eq!(
            runner().ok("$a: outer;\
             \n@mixin b {$a: inner !global}\
             \n@include b;\
             \nc {d: $a}\n"),
            "c {\
         \n  d: inner;\
         \n}\n"
        );
    }
    #[test]
    fn rule() {
        assert_eq!(
            runner().ok("$a: outer;\
             \nb {$a: inner !global}\
             \nc {d: $a}\n"),
            "c {\
         \n  d: inner;\
         \n}\n"
        );
    }
}
