//! Tests auto-converted from "sass-spec/spec/core_functions/selector/replace"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("replace")
}

mod complex;

mod compound;

mod error;

mod format;

mod in_is;

mod named;

mod no_op;

mod partial_no_op;

mod selector_pseudo;

mod simple;
