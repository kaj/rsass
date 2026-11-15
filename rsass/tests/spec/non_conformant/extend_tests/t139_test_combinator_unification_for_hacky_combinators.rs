//! Tests auto-converted from "sass-spec/spec/non_conformant/extend-tests/139_test_combinator_unification_for_hacky_combinators.hrx"

fn runner() -> crate::TestRunner {
    super::runner()
        .with_cwd("139_test_combinator_unification_for_hacky_combinators")
}

#[test]
#[ignore] // wrong error
fn test() {
    assert_eq!(
        runner().err(
            ".a ~ > + .b > x {a: b}\
             \n.c > + .d > y {@extend x}\n"
        ),
        "Error: expected selector.\
         \n  ,\
         \n1 | .a ~ > + .b > x {a: b}\
         \n  |      ^\
         \n  \'\
         \n  input.scss 1:6  root stylesheet",
    );
}
