//! Tests auto-converted from "sass-spec/spec/libsass-closed-issues/issue_1739/interpolate/both.hrx"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("both")
}

#[test]
#[ignore] // wrong error
fn test() {
    assert_eq!(
        runner().err(
            "div {\
             \n  baz: #{1/2}/#{1/2};\
             \n  baz: #{1/  2}/  #{1/  2};\
             \n  baz: #{1  /2}  /#{1  /2};\
             \n  baz: #{1  /  2}  /  #{1  /  2};\
             \n}\n\
             \nadd {\
             \n  baz: #{1+2}+#{1+2};\
             \n  baz: #{1+  2}+  #{1+  2};\
             \n  baz: #{1  +2}  +#{1  +2};\
             \n  baz: #{1  +  2}  +  #{1  +  2};\
             \n}\n\
             \nsub {\
             \n  baz: #{1-2}-#{1-2};\
             \n  baz: #{1-  2}-  #{1-  2};\
             \n  baz: #{1  -2}  -#{1  -2};\
             \n  baz: #{1  -  2}  -  #{1  -  2};\
             \n}\n\
             \nmul {\
             \n  baz: #{1*2}*#{1*2};\
             \n  baz: #{1*  2}*  #{1*  2};\
             \n  baz: #{1  *2}  *#{1  *2};\
             \n  baz: #{1  *  2}  *  #{1  *  2};\
             \n}\n\
             \nmod {\
             \n  baz: #{1%2}%#{1%2};\
             \n  baz: #{1%  2}%  #{1%  2};\
             \n  baz: #{1  %2}  %#{1  %2};\
             \n  baz: #{1  %  2}  %  #{1  %  2};\
             \n}"
        ),
        "Error: This operation could either be parsed as:\n\
         \n    1 + 2\n\
         \nor:\n\
         \n    1 (+2)\n\
         \nAdd a space after + to make it a binary operation or wrap it in parentheses to\
         \nmake it a unary operation.\n\
         \nMore info and automated migrator: https://sass-lang.com/d/strict-unary\
         \n   ,\
         \n11 |   baz: #{1  +2}  +#{1  +2};\
         \n   |          ^^^^^\
         \n   \'\
         \n  input.scss 11:10  root stylesheet",
    );
}
