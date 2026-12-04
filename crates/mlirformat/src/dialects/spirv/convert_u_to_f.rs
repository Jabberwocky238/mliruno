#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.ConvertUToF`: Convert value numerically from unsigned integer to floating point.
///
/// Result Type must be a scalar or vector of floating-point type.
///
/// Unsigned Value must be a scalar or vector of integer type.  It must have
/// the same number of components as Result Type.
///
/// Results are computed per component.
///
/// #### Example:
///
/// ```mlir
/// %1 = spirv.ConvertUToF %0 : i32 to f32
/// %3 = spirv.ConvertUToF %2 : vector<3xi32> to vector<3xf32>
/// ```
#[mlir::op(
    "spirv.ConvertUToF",
    format = "$operand attr-dict `:` type($operand) `to` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        SameOperandsAndResultShape,
        UnsignedOp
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
            ]),
            Tp::Dialect("spirv.coopmatrix")
        ]),
        "result" = Tp::Or(&[
            Tp::Float(FloatKind::F16),
            Tp::Float(FloatKind::F32),
            Tp::Float(FloatKind::F64),
            Tp::Float(FloatKind::BF16),
            Tp::Float(FloatKind::F8E4M3FN),
            Tp::Float(FloatKind::F8E5M2),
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
                    Tp::Float(FloatKind::F16),
                    Tp::Float(FloatKind::F32),
                    Tp::Float(FloatKind::F64),
                    Tp::Float(FloatKind::BF16),
                    Tp::Float(FloatKind::F8E4M3FN),
                    Tp::Float(FloatKind::F8E5M2)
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
            ]),
            Tp::Dialect("spirv.coopmatrix")
        ])
    )
)]
pub struct ConvertUToFOp<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    pub operand_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept convertutof_accept_0 {
            input: r#"func.func @convert_u_to_f_scalar(%arg0 : i32) -> f32 {
  %0 = spirv.ConvertUToF %arg0 : i32 to f32
  spirv.ReturnValue %0 : f32
}
"#,
            custom: r#"module {
  func.func @convert_u_to_f_scalar(%arg0: i32) -> f32 {
    %0 = spirv.ConvertUToF %arg0 : i32 to f32
    spirv.ReturnValue %0 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> f32, sym_name = "convert_u_to_f_scalar"}> ({
  ^bb0(%arg0: i32):
    %0 = "spirv.ConvertUToF"(%arg0) : (i32) -> f32
    "spirv.ReturnValue"(%0) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept convertutof_accept_1 {
            input: r#"func.func @convert_u64_to_f32_scalar(%arg0 : i64) -> f32 {
  %0 = spirv.ConvertUToF %arg0 : i64 to f32
  spirv.ReturnValue %0 : f32
}
"#,
            custom: r#"module {
  func.func @convert_u64_to_f32_scalar(%arg0: i64) -> f32 {
    %0 = spirv.ConvertUToF %arg0 : i64 to f32
    spirv.ReturnValue %0 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i64) -> f32, sym_name = "convert_u64_to_f32_scalar"}> ({
  ^bb0(%arg0: i64):
    %0 = "spirv.ConvertUToF"(%arg0) : (i64) -> f32
    "spirv.ReturnValue"(%0) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept convertutof_accept_2 {
            input: r#"func.func @convert_u32_to_bf16_scalar(%arg0 : i32) -> bf16 {
  %0 = spirv.ConvertUToF %arg0 : i32 to bf16
  spirv.ReturnValue %0 : bf16
}
"#,
            custom: r#"module {
  func.func @convert_u32_to_bf16_scalar(%arg0: i32) -> bf16 {
    %0 = spirv.ConvertUToF %arg0 : i32 to bf16
    spirv.ReturnValue %0 : bf16
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> bf16, sym_name = "convert_u32_to_bf16_scalar"}> ({
  ^bb0(%arg0: i32):
    %0 = "spirv.ConvertUToF"(%arg0) : (i32) -> bf16
    "spirv.ReturnValue"(%0) : (bf16) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
