//! Tests auto-converted from "sass-spec/spec/core_functions/color/mix/error"

fn runner() -> crate::TestRunner {
    super::runner().with_cwd("error")
}

mod bounds;

mod color_interpolation_method;

mod extra_character_end;

mod extra_character_start;

mod interpolation;

mod interpolation_list;

mod invalid_method;

mod missing_hue_string;

mod null_method;

mod parentheses;

mod rectangular_space_with_method;

mod too_few_args;

mod too_many_args;

mod test_type;

mod units;

mod unknown_interpolation;
