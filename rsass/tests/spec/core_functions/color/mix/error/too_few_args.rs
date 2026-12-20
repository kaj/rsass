//! Tests auto-converted from "sass-spec/spec/core_functions/color/mix/error/too_few_args.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("too_few_args")
}

#[test]
#[ignore] // wrong error
fn test() {
    assert_eq!(
        runner().err("a {b: mix(red)}\n"),
        "Error: Missing argument $color2.\
         \n  ,--> input.scss\
         \n1 | a {b: mix(red)}\
         \n  |       ^^^^^^^^ invocation\
         \n  \'\
         \n  ,--> sass:color\
         \n1 | @function mix($color1, $color2, $weight: 50%, $method: null) {\
         \n  |           ================================================== declaration\
         \n  \'\
         \n  input.scss 1:7  root stylesheet",
    );
}
