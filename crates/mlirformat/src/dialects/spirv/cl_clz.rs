#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.CL.clz`: Count leading zeros in operand
///
/// Returns the number of most-significant 0-bits in x.
///
/// Result Type and x must be integer or vector(2,3,4,8,16) of
/// integer values.
///
/// All of the operands, including the Result Type operand, must be of the
/// same type.
///
/// #### Example:
///
/// ```mlir
/// %2 = spirv.CL.clz %0 : i32
/// %3 = spirv.CL.clz %1 : vector<3xi16>
/// ```
#[mlir::op(
    "spirv.CL.clz",
    format = "$operand `:` type($operand) attr-dict",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        SameOperandsAndResultType
    ),
    effects(),
    types(
        "operand" = Tp::Or(&[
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
    )
)]
pub struct CLClzOp<'a> {
    #[slot(result)]
    pub operand: ValueId,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept cl_clz_accept_0 {
            input: r#"func.func @clz(%arg0 : i32) -> () {
  %2 = spirv.CL.clz %arg0 : i32
  return
}

func.func @clzvec(%arg0 : vector<3xi16>) -> () {
  %2 = spirv.CL.clz %arg0 : vector<3xi16>
  return
}
"#,
            custom: r#"module {
  func.func @clz(%arg0: i32) {
    %0 = spirv.CL.clz %arg0 : i32
    return
  }
  func.func @clzvec(%arg0: vector<3xi16>) {
    %0 = spirv.CL.clz %arg0 : vector<3xi16>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> (), sym_name = "clz"}> ({
  ^bb0(%arg1: i32):
    %1 = "spirv.CL.clz"(%arg1) : (i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<3xi16>) -> (), sym_name = "clzvec"}> ({
  ^bb0(%arg0: vector<3xi16>):
    %0 = "spirv.CL.clz"(%arg0) : (vector<3xi16>) -> vector<3xi16>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify cl_clz_reject_verify_1 {
            input: r#"func.func @clz(%arg0 : f32) -> () {
  %2 = spirv.CL.clz %arg0 : f32
  return
}
"#,
            error: r#"'spirv.CL.clz' op operand #0 must be 8/16/32/64-bit integer or fixed-length vector of 8/16/32/64-bit integer values of length 2/3/4/8/16 of ranks 1, but got 'f32'"#,
        }
        reject_verify cl_clz_reject_verify_2 {
            input: r#"func.func @clz(%arg0 : vector<5xi32>) -> () {
  %2 = spirv.CL.clz %arg0 : vector<5xi32>
  return
}
"#,
            error: r#"'spirv.CL.clz' op operand #0 must be 8/16/32/64-bit integer or fixed-length vector of 8/16/32/64-bit integer values of length 2/3/4/8/16 of ranks 1, but got 'vector<5xi32>'"#,
        }
    }
}
