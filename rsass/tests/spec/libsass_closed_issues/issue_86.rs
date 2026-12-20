//! Tests auto-converted from "sass-spec/spec/libsass-closed-issues/issue_86.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("issue_86")
}

#[test]
#[ignore] // missing error
fn test() {
    assert_eq!(
        runner().err(
            "@use \"sass:color\";\
             \n@use \"sass:math\";\
             \n@use \"sass:meta\";\
             \n.color-functions {\
             \n    $color: red;\
             \n    hue: color.hue($color);\
             \n    hue-type: meta.type-of(color.hue($color));\
             \n    hue-unit: math.unit(color.hue($color));\
             \n    hue-comparable: math.compatible(color.hue($color), color.hue($color));\
             \n\ttest-1: math.compatible(color.lightness(red), 1%);\
             \n\ttest-2: math.compatible(color.saturation(red), 1%);\
             \n}"
        ),
        "Error: color.hue() is no longer supported. Suggestion:\n\
         \ncolor.channel($color, \"hue\", $space: hsl)\n\
         \nMore info: https://sass-lang.com/d/color-functions\
         \n  ,\
         \n6 |     hue: color.hue($color);\
         \n  |          ^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 6:10  root stylesheet",
    );
}
