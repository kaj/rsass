//! Tests auto-converted from "sass-spec/spec/libsass-closed-issues/issue_1648.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("issue_1648")
}

#[test]
#[ignore] // missing error
fn test() {
    assert_eq!(
        runner().err(
            "$x: 3px;\
             \n/* comment 1 */\
             \n@if/* pre 1 */$x == 3px/* post 1 */{\
             \n    /* if 1 */\
             \n}\
             \n/* comment 2 */\
             \n@elseif/* pre 2 */$x == 2px/* post 2 */{\
             \n    /* else if 2 */\
             \n}\
             \n/* comment 3 */\
             \n@else/* middle 3 */if/* pre 3  */$x == 3px/* post 3 */{\
             \n    /* else if 3 */\
             \n}\
             \n/* comment 4 */\
             \n@else/* post 4 */{\
             \n    /* else 4 */\
             \n}\
             \n/* comment 5 */"
        ),
        "Error: This at-rule is not allowed here.\
         \n   ,\
         \n11 | @else/* middle 3 */if/* pre 3  */$x == 3px/* post 3 */{\
         \n   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^\
         \n   \'\
         \n  input.scss 11:1  root stylesheet",
    );
}
