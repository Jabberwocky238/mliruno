#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.KHR.Expect`: Provides a hint to the optimizer that the value is likely to equal the expected value.
///
/// Result Type must be a scalar or vector of integer type or Boolean type.
///
/// Value and Expected Value must be of Result Type. Result is the same as
/// Value.
///
/// <!-- End of AutoGen section -->
///
/// #### Example:
///
/// ```mlir
/// %2 = spirv.KHR.Expect %0, %1 : i32
/// %5 = spirv.KHR.Expect %3, %4 : vector<4xi1>
/// ```
#[mlir::op(
    "spirv.KHR.Expect",
    format = "$value `,` $expectedValue attr-dict `:` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    types(
        "value" = Tp::Or(&[
            Tp::Int(
                Some(8),
                None
            ),
            Tp::Int(
                Some(16),
                None
            ),
            Tp::Int(
                Some(32),
                None
            ),
            Tp::Int(
                Some(64),
                None
            ),
            Tp::Int(
                Some(1),
                Some(Sign::Signless)
            ),
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Rank(
                    Cmp::Eq,
                    1
                ),
                Tp::FixedVector,
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        Some(8),
                        None
                    ),
                    Tp::Int(
                        Some(16),
                        None
                    ),
                    Tp::Int(
                        Some(32),
                        None
                    ),
                    Tp::Int(
                        Some(64),
                        None
                    ),
                    Tp::Int(
                        Some(1),
                        Some(Sign::Signless)
                    )
                ])),
                Tp::Or(&[
                    Tp::NumElements(
                        Cmp::Eq,
                        2
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        3
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        4
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        8
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        16
                    )
                ])
            ])
        ]),
        "expectedValue" = Tp::Or(&[
            Tp::Int(
                Some(8),
                None
            ),
            Tp::Int(
                Some(16),
                None
            ),
            Tp::Int(
                Some(32),
                None
            ),
            Tp::Int(
                Some(64),
                None
            ),
            Tp::Int(
                Some(1),
                Some(Sign::Signless)
            ),
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Rank(
                    Cmp::Eq,
                    1
                ),
                Tp::FixedVector,
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        Some(8),
                        None
                    ),
                    Tp::Int(
                        Some(16),
                        None
                    ),
                    Tp::Int(
                        Some(32),
                        None
                    ),
                    Tp::Int(
                        Some(64),
                        None
                    ),
                    Tp::Int(
                        Some(1),
                        Some(Sign::Signless)
                    )
                ])),
                Tp::Or(&[
                    Tp::NumElements(
                        Cmp::Eq,
                        2
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        3
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        4
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        8
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        16
                    )
                ])
            ])
        ]),
        "result" = Tp::Or(&[
            Tp::Int(
                Some(8),
                None
            ),
            Tp::Int(
                Some(16),
                None
            ),
            Tp::Int(
                Some(32),
                None
            ),
            Tp::Int(
                Some(64),
                None
            ),
            Tp::Int(
                Some(1),
                Some(Sign::Signless)
            ),
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Rank(
                    Cmp::Eq,
                    1
                ),
                Tp::FixedVector,
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        Some(8),
                        None
                    ),
                    Tp::Int(
                        Some(16),
                        None
                    ),
                    Tp::Int(
                        Some(32),
                        None
                    ),
                    Tp::Int(
                        Some(64),
                        None
                    ),
                    Tp::Int(
                        Some(1),
                        Some(Sign::Signless)
                    )
                ])),
                Tp::Or(&[
                    Tp::NumElements(
                        Cmp::Eq,
                        2
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        3
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        4
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        8
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        16
                    )
                ])
            ])
        ])
    ),
    matches("all of {value, expectedValue, result} have same type" = Same(
        What::Type,
        &[
            "value",
            "expectedValue",
            "result"
        ]
    ))
)]
pub struct KHRExpectOp<'a> {
    #[slot(result)]
    pub value: ValueId,
    #[slot(result, name = "expectedValue")]
    pub expected_value: ValueId,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept khr_expect_accept_0 {
            input: r#"func.func @expect_scalar_bool(%val : i1, %expected : i1) -> i1 {
  %0 = spirv.KHR.Expect %val, %expected : i1
  spirv.ReturnValue %0 : i1
}
"#,
            custom: r#"module {
  func.func @expect_scalar_bool(%arg0: i1, %arg1: i1) -> i1 {
    %0 = spirv.KHR.Expect %arg0, %arg1 : i1
    spirv.ReturnValue %0 : i1
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i1, i1) -> i1, sym_name = "expect_scalar_bool"}> ({
  ^bb0(%arg0: i1, %arg1: i1):
    %0 = "spirv.KHR.Expect"(%arg0, %arg1) : (i1, i1) -> i1
    "spirv.ReturnValue"(%0) : (i1) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept khr_expect_accept_1 {
            input: r#"func.func @expect_scalar_int(%val : i32, %expected : i32) -> i32 {
  %0 = spirv.KHR.Expect %val, %expected : i32
  spirv.ReturnValue %0 : i32
}
"#,
            custom: r#"module {
  func.func @expect_scalar_int(%arg0: i32, %arg1: i32) -> i32 {
    %0 = spirv.KHR.Expect %arg0, %arg1 : i32
    spirv.ReturnValue %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, i32) -> i32, sym_name = "expect_scalar_int"}> ({
  ^bb0(%arg0: i32, %arg1: i32):
    %0 = "spirv.KHR.Expect"(%arg0, %arg1) : (i32, i32) -> i32
    "spirv.ReturnValue"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept khr_expect_accept_2 {
            input: r#"func.func @expect_vector_bool(%val : vector<4xi1>, %expected : vector<4xi1>) -> vector<4xi1> {
  %0 = spirv.KHR.Expect %val, %expected : vector<4xi1>
  spirv.ReturnValue %0 : vector<4xi1>
}
"#,
            custom: r#"module {
  func.func @expect_vector_bool(%arg0: vector<4xi1>, %arg1: vector<4xi1>) -> vector<4xi1> {
    %0 = spirv.KHR.Expect %arg0, %arg1 : vector<4xi1>
    spirv.ReturnValue %0 : vector<4xi1>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<4xi1>, vector<4xi1>) -> vector<4xi1>, sym_name = "expect_vector_bool"}> ({
  ^bb0(%arg0: vector<4xi1>, %arg1: vector<4xi1>):
    %0 = "spirv.KHR.Expect"(%arg0, %arg1) : (vector<4xi1>, vector<4xi1>) -> vector<4xi1>
    "spirv.ReturnValue"(%0) : (vector<4xi1>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify khr_expect_reject_verify_3 {
            input: r#"func.func @expect_type_mismatch(%val : i32, %expected : i64) -> i32 {
  %0 = "spirv.KHR.Expect"(%val, %expected) : (i32, i64) -> i32
  spirv.ReturnValue %0 : i32
}
"#,
            error: r#"'spirv.KHR.Expect' op failed to verify that all of {value, expectedValue, result} have same type"#,
        }
        reject_verify khr_expect_reject_verify_4 {
            input: r#"func.func @expect_float_invalid(%val : f32, %expected : f32) -> f32 {
  %0 = "spirv.KHR.Expect"(%val, %expected) : (f32, f32) -> f32
  spirv.ReturnValue %0 : f32
}
"#,
            error: r#"'spirv.KHR.Expect' op operand #0 must be 8/16/32/64-bit integer or bool or fixed-length vector of 8/16/32/64-bit integer or bool values of length 2/3/4/8/16 of ranks 1, but got 'f32'"#,
        }
    }
}
