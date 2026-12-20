//! Tests auto-converted from "sass-spec/spec/values/colors/alpha_hex/initial_digit.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("initial_digit").set_precision(10)
}

#[test]
#[ignore] // unexepected error
fn test() {
    let runner = runner().set_precision(10);
    assert_eq!(
        runner.ok("@use \"sass:color\";\
             \na {\
             \n  four-digit: #0123;\
             \n  eight-digit: #98765432;\n\
             \n  // Verify that the color channels are set correctly.\
             \n  four-digit-red: color.channel(#0123, \"red\");\
             \n  four-digit-green: color.channel(#0123, \"green\");\
             \n  four-digit-blue: color.channel(#0123, \"blue\");\
             \n  four-digit-alpha: color.channel(#0123, \"alpha\");\n\
             \n  eight-digit-red: color.channel(#98765432, \"red\");\
             \n  eight-digit-green: color.channel(#98765432, \"green\");\
             \n  eight-digit-blue: color.channel(#98765432, \"blue\");\
             \n  eight-digit-alpha: color.channel(#98765432, \"alpha\");\
             \n}\n"),
        "a {\
         \n  four-digit: rgba(0, 17, 34, 0.2);\
         \n  eight-digit: rgba(152, 118, 84, 0.1960784314);\
         \n  four-digit-red: 0;\
         \n  four-digit-green: 17;\
         \n  four-digit-blue: 34;\
         \n  four-digit-alpha: 0.2;\
         \n  eight-digit-red: 152;\
         \n  eight-digit-green: 118;\
         \n  eight-digit-blue: 84;\
         \n  eight-digit-alpha: 0.1960784314;\
         \n}\n"
    );
}
