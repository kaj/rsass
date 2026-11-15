//! Tests auto-converted from "sass-spec/spec/core_functions/color/obsolete.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("obsolete")
}

#[test]
#[ignore] // wrong result
fn adjust_hue() {
    assert_eq!(
        runner().ok("a {b: adjust-hue(red, 10deg)}\n"),
        "a {\
         \n  b: adjust-hue(red, 10deg);\
         \n}\n"
    );
}
#[test]
fn blackness() {
    assert_eq!(
        runner().ok("a {b: blackness(red)}\n"),
        "a {\
         \n  b: blackness(red);\
         \n}\n"
    );
}
#[test]
#[ignore] // wrong result
fn blue() {
    assert_eq!(
        runner().ok("a {b: blue(red)}\n"),
        "a {\
         \n  b: blue(red);\
         \n}\n"
    );
}
#[test]
#[ignore] // wrong result
fn darken() {
    assert_eq!(
        runner().ok("a {b: darken(red, 10%)}\n"),
        "a {\
         \n  b: darken(red, 10%);\
         \n}\n"
    );
}
mod error {
    use super::runner;

    #[test]
    #[ignore] // missing error
    fn blackness() {
        assert_eq!(
            runner().err(
                "@use \'sass:color\';\
             \na {b: color.blackness(red)}\n"
            ),
            "Error: color.blackness() is no longer supported. Suggestion:\n\
         \ncolor.channel($color, \"blackness\", $space: hwb)\n\
         \nMore info: https://sass-lang.com/d/color-functions\
         \n  ,\
         \n2 | a {b: color.blackness(red)}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 2:7  root stylesheet",
        );
    }
    #[test]
    #[ignore] // missing error
    fn blue() {
        assert_eq!(
            runner().err(
                "@use \'sass:color\';\
             \na {b: color.blue(red)}\n"
            ),
            "Error: color.blue() is no longer supported. Suggestion:\n\
         \ncolor.channel($color, \"blue\", $space: rgb)\n\
         \nMore info: https://sass-lang.com/d/color-functions\
         \n  ,\
         \n2 | a {b: color.blue(red)}\
         \n  |       ^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 2:7  root stylesheet",
        );
    }
    #[test]
    #[ignore] // missing error
    fn green() {
        assert_eq!(
            runner().err(
                "@use \'sass:color\';\
             \na {b: color.green(red)}\n"
            ),
            "Error: color.green() is no longer supported. Suggestion:\n\
         \ncolor.channel($color, \"green\", $space: rgb)\n\
         \nMore info: https://sass-lang.com/d/color-functions\
         \n  ,\
         \n2 | a {b: color.green(red)}\
         \n  |       ^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 2:7  root stylesheet",
        );
    }
    #[test]
    #[ignore] // missing error
    fn hue() {
        assert_eq!(
            runner().err(
                "@use \'sass:color\';\
             \na {b: color.hue(red)}\n"
            ),
            "Error: color.hue() is no longer supported. Suggestion:\n\
         \ncolor.channel($color, \"hue\", $space: hsl)\n\
         \nMore info: https://sass-lang.com/d/color-functions\
         \n  ,\
         \n2 | a {b: color.hue(red)}\
         \n  |       ^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 2:7  root stylesheet",
        );
    }
    #[test]
    #[ignore] // missing error
    fn lightness() {
        assert_eq!(
            runner().err(
                "@use \'sass:color\';\
             \na {b: color.lightness(red)}\n"
            ),
            "Error: color.lightness() is no longer supported. Suggestion:\n\
         \ncolor.channel($color, \"lightness\", $space: hsl)\n\
         \nMore info: https://sass-lang.com/d/color-functions\
         \n  ,\
         \n2 | a {b: color.lightness(red)}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 2:7  root stylesheet",
        );
    }
    #[test]
    #[ignore] // missing error
    fn red() {
        assert_eq!(
            runner().err(
                "@use \'sass:color\';\
             \na {b: color.red(red)}\n"
            ),
            "Error: color.red() is no longer supported. Suggestion:\n\
         \ncolor.channel($color, \"red\", $space: rgb)\n\
         \nMore info: https://sass-lang.com/d/color-functions\
         \n  ,\
         \n2 | a {b: color.red(red)}\
         \n  |       ^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 2:7  root stylesheet",
        );
    }
    #[test]
    #[ignore] // missing error
    fn saturation() {
        assert_eq!(
            runner().err(
                "@use \'sass:color\';\
             \na {b: color.saturation(red)}\n"
            ),
            "Error: color.saturation() is no longer supported. Suggestion:\n\
         \ncolor.channel($color, \"saturation\", $space: hsl)\n\
         \nMore info: https://sass-lang.com/d/color-functions\
         \n  ,\
         \n2 | a {b: color.saturation(red)}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 2:7  root stylesheet",
        );
    }
    #[test]
    #[ignore] // missing error
    fn whiteness() {
        assert_eq!(
            runner().err(
                "@use \'sass:color\';\
             \na {b: color.whiteness(red)}\n"
            ),
            "Error: color.whiteness() is no longer supported. Suggestion:\n\
         \ncolor.channel($color, \"whiteness\", $space: hwb)\n\
         \nMore info: https://sass-lang.com/d/color-functions\
         \n  ,\
         \n2 | a {b: color.whiteness(red)}\
         \n  |       ^^^^^^^^^^^^^^^^^^^^\
         \n  \'\
         \n  input.scss 2:7  root stylesheet",
        );
    }
}
#[test]
#[ignore] // unexepected error
fn fade_in() {
    assert_eq!(
        runner().ok("a {b: fade-in(red, 10%)}\n"),
        "a {\
         \n  b: fade-in(red, 10%);\
         \n}\n"
    );
}
#[test]
#[ignore] // unexepected error
fn fade_out() {
    assert_eq!(
        runner().ok("a {b: fade-out(red, 10%)}\n"),
        "a {\
         \n  b: fade-out(red, 10%);\
         \n}\n"
    );
}
#[test]
#[ignore] // wrong result
fn green() {
    assert_eq!(
        runner().ok("a {b: green(red)}\n"),
        "a {\
         \n  b: green(red);\
         \n}\n"
    );
}
#[test]
#[ignore] // wrong result
fn hue() {
    assert_eq!(
        runner().ok("a {b: hue(red)}\n"),
        "a {\
         \n  b: hue(red);\
         \n}\n"
    );
}
#[test]
#[ignore] // wrong result
fn lighten() {
    assert_eq!(
        runner().ok("a {b: lighten(red, 10%)}\n"),
        "a {\
         \n  b: lighten(red, 10%);\
         \n}\n"
    );
}
#[test]
#[ignore] // wrong result
fn lightness() {
    assert_eq!(
        runner().ok("a {b: lightness(red)}\n"),
        "a {\
         \n  b: lightness(red);\
         \n}\n"
    );
}
#[test]
#[ignore] // unexepected error
fn opacify() {
    assert_eq!(
        runner().ok("a {b: opacify(red, 10%)}\n"),
        "a {\
         \n  b: opacify(red, 10%);\
         \n}\n"
    );
}
#[test]
#[ignore] // wrong result
fn red() {
    assert_eq!(
        runner().ok("a {b: red(red)}\n"),
        "a {\
         \n  b: red(red);\
         \n}\n"
    );
}
#[test]
#[ignore] // wrong result
fn saturation() {
    assert_eq!(
        runner().ok("a {b: saturation(red)}\n"),
        "a {\
         \n  b: saturation(red);\
         \n}\n"
    );
}
#[test]
#[ignore] // unexepected error
fn transparentize() {
    assert_eq!(
        runner().ok("a {b: transparentize(red, 10%)}\n"),
        "a {\
         \n  b: transparentize(red, 10%);\
         \n}\n"
    );
}
#[test]
fn whiteness() {
    assert_eq!(
        runner().ok("a {b: whiteness(red)}\n"),
        "a {\
         \n  b: whiteness(red);\
         \n}\n"
    );
}
