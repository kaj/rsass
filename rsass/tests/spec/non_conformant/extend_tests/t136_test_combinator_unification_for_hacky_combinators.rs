//! Tests auto-converted from "sass-spec/spec/non_conformant/extend-tests/136_test_combinator_unification_for_hacky_combinators.hrx"

fn runner() -> crate::TestRunner {
    super::runner()
        .with_cwd("136_test_combinator_unification_for_hacky_combinators")
}

#[test]
#[ignore] // wrong error
fn test() {
    assert_eq!(
        runner().err(
            ".a ~ > + x {a: b}\
             \n.b > + y {@extend x}\n"
        ),
        "Error: expected selector.\
         \n  ,\
         \n1 | .a ~ > + x {a: b}\
         \n  |      ^\
         \n  \'\
         \n  input.scss 1:6  root stylesheet",
    );
}
