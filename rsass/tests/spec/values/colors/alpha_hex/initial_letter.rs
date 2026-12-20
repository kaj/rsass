//! Tests auto-converted from "sass-spec/spec/values/colors/alpha_hex/initial_letter.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("initial_letter").set_precision(10)
}

#[test]
#[ignore] // unexepected error
fn test() {
    let runner = runner().set_precision(10);
    assert_eq!(
        runner.ok("@use \"sass:color\";\
             \na {\
             \n  four-digit: #AbCd;\
             \n  eight-digit: #aBcDeF12;\n\
             \n  // Verify that the color channels are set correctly.\
             \n  four-digit-red: color.channel(#abcd, \"red\");\
             \n  four-digit-green: color.channel(#abcd, \"green\");\
             \n  four-digit-blue: color.channel(#abcd, \"blue\");\
             \n  four-digit-alpha: color.channel(#abcd, \"alpha\");\n\
             \n  eight-digit-red: color.channel(#ABCDEF12, \"red\");\
             \n  eight-digit-green: color.channel(#ABCDEF12, \"green\");\
             \n  eight-digit-blue: color.channel(#ABCDEF12, \"blue\");\
             \n  eight-digit-alpha: color.channel(#ABCDEF12, \"alpha\");\
             \n}\n"),
        "a {\
         \n  four-digit: rgba(170, 187, 204, 0.8666666667);\
         \n  eight-digit: rgba(171, 205, 239, 0.0705882353);\
         \n  four-digit-red: 170;\
         \n  four-digit-green: 187;\
         \n  four-digit-blue: 204;\
         \n  four-digit-alpha: 0.8666666667;\
         \n  eight-digit-red: 171;\
         \n  eight-digit-green: 205;\
         \n  eight-digit-blue: 239;\
         \n  eight-digit-alpha: 0.0705882353;\
         \n}\n"
    );
}
