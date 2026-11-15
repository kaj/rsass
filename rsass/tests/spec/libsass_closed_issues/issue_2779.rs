//! Tests auto-converted from "sass-spec/spec/libsass-closed-issues/issue_2779.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("issue_2779")
}

#[test]
#[ignore] // wrong error
fn test() {
    assert_eq!(
        runner().err(
            "@use \"sass:selector\";\
             \n@debug(selector.extend(\".a .b\", \"&b\", ndll));\n"
        ),
        "Error: $extendee: Parent selectors aren\'t allowed here.\
         \n  ,\
         \n1 | &b\
         \n  | ^^ \
         \n  \'\
         \n  ,--> input.scss\
         \n2 | @debug(selector.extend(\".a .b\", \"&b\", ndll));\
         \n  |        ==================================== invocation\
         \n  \'\
         \n  - 1:1  root stylesheet",
    );
}
