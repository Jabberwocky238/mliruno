#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.ConvertFToU`: Convert value numerically from floating point to unsigned integer, with     round toward 0.0.
///
/// Result Type must be a scalar or vector of integer type, whose Signedness
/// operand is 0.
///
/// Float Value must be a scalar or vector of floating-point type.  It must
/// have the same number of components as Result Type.
///
/// Results are computed per component.
///
/// #### Example:
///
/// ```mlir
/// %1 = spirv.ConvertFToU %0 : f32 to i32
/// %3 = spirv.ConvertFToU %2 : vector<3xf32> to vector<3xi32>
/// ```
#[mlir::op(
    "spirv.ConvertFToU",
    format = "$operand attr-dict `:` type($operand) `to` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        SameOperandsAndResultShape
    ),
    effects(),
    types(
        "operand" = Tp::Or(&[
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
            ]),
            Tp::Dialect("spirv.coopmatrix")
        ])
    )
)]
pub struct ConvertFToUOp<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    pub operand_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept convertftou_accept_0 {
            input: r#"func.func @convert_f_to_u_scalar(%arg0 : f32) -> i32 {
  %0 = spirv.ConvertFToU %arg0 : f32 to i32
  spirv.ReturnValue %0 : i32
}
"#,
            custom: r#"module {
  func.func @convert_f_to_u_scalar(%arg0: f32) -> i32 {
    %0 = spirv.ConvertFToU %arg0 : f32 to i32
    spirv.ReturnValue %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> i32, sym_name = "convert_f_to_u_scalar"}> ({
  ^bb0(%arg0: f32):
    %0 = "spirv.ConvertFToU"(%arg0) : (f32) -> i32
    "spirv.ReturnValue"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept convertftou_accept_1 {
            input: r#"func.func @convert_f64_to_u32_scalar(%arg0 : f64) -> i32 {
  %0 = spirv.ConvertFToU %arg0 : f64 to i32
  spirv.ReturnValue %0 : i32
}
"#,
            custom: r#"module {
  func.func @convert_f64_to_u32_scalar(%arg0: f64) -> i32 {
    %0 = spirv.ConvertFToU %arg0 : f64 to i32
    spirv.ReturnValue %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f64) -> i32, sym_name = "convert_f64_to_u32_scalar"}> ({
  ^bb0(%arg0: f64):
    %0 = "spirv.ConvertFToU"(%arg0) : (f64) -> i32
    "spirv.ReturnValue"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept convertftou_accept_2 {
            input: r#"func.func @convert_bf16_to_u32_scalar(%arg0 : bf16) -> i32 {
  %0 = spirv.ConvertFToU %arg0 : bf16 to i32
  spirv.ReturnValue %0 : i32
}
"#,
            custom: r#"module {
  func.func @convert_bf16_to_u32_scalar(%arg0: bf16) -> i32 {
    %0 = spirv.ConvertFToU %arg0 : bf16 to i32
    spirv.ReturnValue %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (bf16) -> i32, sym_name = "convert_bf16_to_u32_scalar"}> ({
  ^bb0(%arg0: bf16):
    %0 = "spirv.ConvertFToU"(%arg0) : (bf16) -> i32
    "spirv.ReturnValue"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
