#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `amdgpu.permlane_var`: AMDGPU variable-selector permlane op (GFX12+)
///
/// High-level wrapper on `rocdl.permlane16.var` and `rocdl.permlanex16.var`
/// for per-lane variable-selector permutations within a wave32 subgroup.
///
/// Supports arbitrary int/float/vector types, which will be repacked to i32
/// and one or more ROCDL intrinsic calls during lowering.
///
/// - `cross = false`: intra-row permutation (each lane in a 16-lane row reads
///   from a lane in the same row, selected by `$selector`). Maps to
///   `rocdl.permlane16.var`.
/// - `cross = true`: cross-row permutation (each lane reads from the opposite
///   16-lane row, selected by `$selector`). Maps to `rocdl.permlanex16.var`.
///
/// `$selector` is an i32 VGPR providing the per-lane source-lane index.
///
/// Example:
/// ```mlir
/// %0 = amdgpu.permlane_var %src, %sel { cross = false } : f16
/// %1 = amdgpu.permlane_var %src, %sel { cross = true } : f32
/// ```
///
/// Note: Lowering is only supported on GFX12+.
#[mlir::op(
    "amdgpu.permlane_var",
    format = "$src `,` $selector attr-dict `:` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods(
        "cross" = C::Bool,
        "fetch_inactive" = C::Bool,
        "bound_ctrl" = C::Bool
    ),
    kinds(operands = [
        K::Any,
        K::Integer
    ]),
    types(
        "src" = Tp::Or(&[
            Tp::Int(
                None,
                Some(Sign::Signless)
            ),
            Tp::AnyFloat,
            Tp::And(&[
                Tp::FixedVector,
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        None,
                        Some(Sign::Signless)
                    ),
                    Tp::AnyFloat
                ])),
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Rank(
                    Cmp::Eq,
                    1
                )
            ])
        ]),
        "selector" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "result" = Tp::Or(&[
            Tp::Int(
                None,
                Some(Sign::Signless)
            ),
            Tp::AnyFloat,
            Tp::And(&[
                Tp::FixedVector,
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        None,
                        Some(Sign::Signless)
                    ),
                    Tp::AnyFloat
                ])),
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Rank(
                    Cmp::Eq,
                    1
                )
            ])
        ])
    ),
    matches("all of {result, src} have same type" = Same(
        What::Type,
        &[
            "result",
            "src"
        ]
    ))
)]
pub struct PermlaneVarOp<'a> {
    #[slot(result)]
    pub src: ValueId,
    #[slot(selector_ty)]
    pub selector: ValueId,
    #[attr(default = "false")]
    pub cross: Option<Attribute<'a>>,
    #[attr(default = "false")]
    pub fetch_inactive: Option<Attribute<'a>>,
    #[attr(default = "false")]
    pub bound_ctrl: Option<Attribute<'a>>,
    #[dtype(is = i32)]
    pub selector_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept permlane_var_accept_0 {
            input: r#"func.func @test_permlane_var_i32(%src : i32, %sel : i32) -> i32 {
  %0 = amdgpu.permlane_var %src, %sel : i32
  return %0 : i32
}

func.func @test_permlane_var_cross_i32(%src : i32, %sel : i32) -> i32 {
  %0 = amdgpu.permlane_var %src, %sel { cross = true } : i32
  return %0 : i32
}

func.func @test_permlane_var_f32(%src : f32, %sel : i32) -> f32 {
  %0 = amdgpu.permlane_var %src, %sel : f32
  return %0 : f32
}

func.func @test_permlane_var_f16(%src : f16, %sel : i32) -> f16 {
  %0 = amdgpu.permlane_var %src, %sel : f16
  return %0 : f16
}

func.func @test_permlane_var_cross_f16(%src : f16, %sel : i32) -> f16 {
  %0 = amdgpu.permlane_var %src, %sel { cross = true } : f16
  return %0 : f16
}

func.func @test_permlane_var_4xf16(%src : vector<4xf16>, %sel : i32) -> vector<4xf16> {
  %0 = amdgpu.permlane_var %src, %sel : vector<4xf16>
  return %0 : vector<4xf16>
}

func.func @test_permlane_var_attrs(%src : i32, %sel : i32) -> i32 {
  %0 = amdgpu.permlane_var %src, %sel { cross = true, fetch_inactive = true, bound_ctrl = true } : i32
  return %0 : i32
}
"#,
            custom: r#"module {
  func.func @test_permlane_var_i32(%arg0: i32, %arg1: i32) -> i32 {
    %0 = amdgpu.permlane_var %arg0, %arg1 : i32
    return %0 : i32
  }
  func.func @test_permlane_var_cross_i32(%arg0: i32, %arg1: i32) -> i32 {
    %0 = amdgpu.permlane_var %arg0, %arg1 {cross = true} : i32
    return %0 : i32
  }
  func.func @test_permlane_var_f32(%arg0: f32, %arg1: i32) -> f32 {
    %0 = amdgpu.permlane_var %arg0, %arg1 : f32
    return %0 : f32
  }
  func.func @test_permlane_var_f16(%arg0: f16, %arg1: i32) -> f16 {
    %0 = amdgpu.permlane_var %arg0, %arg1 : f16
    return %0 : f16
  }
  func.func @test_permlane_var_cross_f16(%arg0: f16, %arg1: i32) -> f16 {
    %0 = amdgpu.permlane_var %arg0, %arg1 {cross = true} : f16
    return %0 : f16
  }
  func.func @test_permlane_var_4xf16(%arg0: vector<4xf16>, %arg1: i32) -> vector<4xf16> {
    %0 = amdgpu.permlane_var %arg0, %arg1 : vector<4xf16>
    return %0 : vector<4xf16>
  }
  func.func @test_permlane_var_attrs(%arg0: i32, %arg1: i32) -> i32 {
    %0 = amdgpu.permlane_var %arg0, %arg1 {bound_ctrl = true, cross = true, fetch_inactive = true} : i32
    return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, i32) -> i32, sym_name = "test_permlane_var_i32"}> ({
  ^bb0(%arg12: i32, %arg13: i32):
    %6 = "amdgpu.permlane_var"(%arg12, %arg13) <{bound_ctrl = false, cross = false, fetch_inactive = false}> : (i32, i32) -> i32
    "func.return"(%6) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> i32, sym_name = "test_permlane_var_cross_i32"}> ({
  ^bb0(%arg10: i32, %arg11: i32):
    %5 = "amdgpu.permlane_var"(%arg10, %arg11) <{bound_ctrl = false, cross = true, fetch_inactive = false}> : (i32, i32) -> i32
    "func.return"(%5) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32, i32) -> f32, sym_name = "test_permlane_var_f32"}> ({
  ^bb0(%arg8: f32, %arg9: i32):
    %4 = "amdgpu.permlane_var"(%arg8, %arg9) <{bound_ctrl = false, cross = false, fetch_inactive = false}> : (f32, i32) -> f32
    "func.return"(%4) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f16, i32) -> f16, sym_name = "test_permlane_var_f16"}> ({
  ^bb0(%arg6: f16, %arg7: i32):
    %3 = "amdgpu.permlane_var"(%arg6, %arg7) <{bound_ctrl = false, cross = false, fetch_inactive = false}> : (f16, i32) -> f16
    "func.return"(%3) : (f16) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f16, i32) -> f16, sym_name = "test_permlane_var_cross_f16"}> ({
  ^bb0(%arg4: f16, %arg5: i32):
    %2 = "amdgpu.permlane_var"(%arg4, %arg5) <{bound_ctrl = false, cross = true, fetch_inactive = false}> : (f16, i32) -> f16
    "func.return"(%2) : (f16) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xf16>, i32) -> vector<4xf16>, sym_name = "test_permlane_var_4xf16"}> ({
  ^bb0(%arg2: vector<4xf16>, %arg3: i32):
    %1 = "amdgpu.permlane_var"(%arg2, %arg3) <{bound_ctrl = false, cross = false, fetch_inactive = false}> : (vector<4xf16>, i32) -> vector<4xf16>
    "func.return"(%1) : (vector<4xf16>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> i32, sym_name = "test_permlane_var_attrs"}> ({
  ^bb0(%arg0: i32, %arg1: i32):
    %0 = "amdgpu.permlane_var"(%arg0, %arg1) <{bound_ctrl = true, cross = true, fetch_inactive = true}> : (i32, i32) -> i32
    "func.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
