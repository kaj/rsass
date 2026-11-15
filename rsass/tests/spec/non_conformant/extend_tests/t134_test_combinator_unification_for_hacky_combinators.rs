//! Tests auto-converted from "sass-spec/spec/non_conformant/extend-tests/134_test_combinator_unification_for_hacky_combinators.hrx"

fn runner() -> crate::TestRunner {
    super::runner()
        .with_cwd("134_test_combinator_unification_for_hacky_combinators")
}

#[test]
#[ignore] // wrong error
fn test() {
    assert_eq!(
        runner().err(
            ".a x {a: b}\
             \n.b > + y {@extend x}\n"
        ),
        "Error: expected selector.\
         \n  ,\
         \n2 | .b > + y {@extend x}\
         \n  |      ^\
         \n  \'\
         \n  input.scss 2:6  root stylesheet",
    );
}
