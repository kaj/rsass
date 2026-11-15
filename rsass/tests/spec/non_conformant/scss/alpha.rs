//! Tests auto-converted from "sass-spec/spec/non_conformant/scss/alpha.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("alpha")
}

#[test]
#[ignore] // missing error
fn test() {
    assert_eq!(
        runner().err(
            "@use \"sass:color\";\
             \n$x: rgb(0, 255, 255);\n\
             \ndiv {\
             \n  color: rgb(255, $blue: 0, $green: 255);\
             \n  background: rgb(123, 45, 6);\
             \n//  flah: rgba(0, 0, 0, 1) + #111;\
             \n  grah: rgba(#f0e, $alpha: .5);\
             \n//  blah: rgba(1,2,3,.6);\
             \n  \
             \n  floo: $x;\
             \n//  bloo: rgba($x, 0.7);\
             \n  groo: $x;\
             \n  \
             \n  $x: rgb(123, 45, 6);\
             \n  \
             \n  hoo: color.red($x);\
             \n  moo: color.green($x);\
             \n  poo: color.blue($x);\
             \n  \
             \n//  goo: mix(rgba(255, 0, 0, 0.5), #00f);\
             \n  \
             \n  boo: color.invert(#123456);\
             \n}\n"
        ),
        "Error: color.red() is no longer supported. Suggestion:\n\
         \ncolor.channel($color, \"red\", $space: rgb)\n\
         \nMore info: https://sass-lang.com/d/color-functions\
         \n   ,\
         \n17 |   hoo: color.red($x);\
         \n   |        ^^^^^^^^^^^^^\
         \n   \'\
         \n  input.scss 17:8  root stylesheet",
    );
}
