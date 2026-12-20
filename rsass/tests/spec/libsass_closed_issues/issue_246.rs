//! Tests auto-converted from "sass-spec/spec/libsass-closed-issues/issue_246.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("issue_246")
}

#[test]
#[ignore] // wrong result
fn test() {
    assert_eq!(
        runner().ok("$content-width: 960px;\n\
             \n/* demo.css: */\
             \n.selector {\
             \n  padding: 0 calc(100%/2 - #{$content-width/2})\
             \n}\n\n\
             \n/* bin/sassc demo.scss */\
             \n.selector {\
             \n  padding: 0 calc(100%/2 - #{$content-width/2}); }"),
        "/* demo.css: */\
         \n.selector {\
         \n  padding: 0 calc(50% - 960px / 2);\
         \n}\
         \n/* bin/sassc demo.scss */\
         \n.selector {\
         \n  padding: 0 calc(50% - 960px / 2);\
         \n}\n"
    );
}
