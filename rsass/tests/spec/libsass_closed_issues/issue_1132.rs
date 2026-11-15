//! Tests auto-converted from "sass-spec/spec/libsass-closed-issues/issue_1132.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("issue_1132")
}

#[test]
#[ignore] // missing error
fn test() {
    assert_eq!(
        runner().err(
            "@use \"sass:color\";\
             \nfoo {\
             \n  @for $i from 0 through 360 {\
             \n    i#{$i}: color.hue(hsl($i, 10%, 20%));\
             \n  }\
             \n}\n"
        ),
        "Error: color.hue() is no longer supported. Suggestion:\n\
         \ncolor.channel($color, \"hue\", $space: hsl)\n\
         \nMore info: https://sass-lang.com/d/color-functions\
         \n  ,\
         \n4 |     i#{$i}: color.hue(hsl($i, 10%, 20%));\
         \n  |             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 4:13  root stylesheet",
    );
}
