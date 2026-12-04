#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use super::_verify::Spirv as Rules;

/// `spirv.Bitcast`: Bit pattern-preserving type conversion.
///
/// Result Type must be an OpTypePointer, cooperative matrix, or a scalar or
/// vector of numerical-type.
///
/// Operand must have a type of OpTypePointer, cooperative matrix, or a scalar
/// or vector of numerical-type. It must be a different type than Result Type.
///
/// If either Result Type or Operand is a pointer, the other must be a
/// pointer (diverges from the SPIR-V spec).
///
/// If Result Type has a different number of components than Operand, the
/// total number of bits in Result Type must equal the total number of bits
/// in Operand. Let L be the type, either Result Type or Operand's type,
/// that has the larger number of components. Let S be the other type, with
/// the smaller number of components. The number of components in L must be
/// an integer multiple of the number of components in S. The first
/// component (that is, the only or lowest-numbered component) of S maps to
/// the first components of L, and so on,  up to the last component of S
/// mapping to the last components of L. Within this mapping, any single
/// component of S (mapping to multiple components of L) maps its lower-
/// ordered bits to the lower-numbered components of L.
///
/// #### Example:
///
/// ```mlir
/// %1 = spirv.Bitcast %0 : f32 to i32
/// %1 = spirv.Bitcast %0 : vector<2xf32> to i64
/// %1 = spirv.Bitcast %0 : !spirv.ptr<f32, Function> to !spirv.ptr<i32, Function>
/// ```
#[mlir::op(
    "spirv.Bitcast",
    format = "$operand attr-dict `:` type($operand) `to` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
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
            Tp::Float(FloatKind::F16),
            Tp::Float(FloatKind::F32),
            Tp::Float(FloatKind::F64),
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
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        Some(1),
                        Some(Sign::Signless)
                    ),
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
                    Tp::Float(FloatKind::F16),
                    Tp::Float(FloatKind::F32),
                    Tp::Float(FloatKind::F64)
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
            Tp::Dialect("spirv.ptr"),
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
            Tp::Float(FloatKind::F16),
            Tp::Float(FloatKind::F32),
            Tp::Float(FloatKind::F64),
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
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        Some(1),
                        Some(Sign::Signless)
                    ),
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
                    Tp::Float(FloatKind::F16),
                    Tp::Float(FloatKind::F32),
                    Tp::Float(FloatKind::F64)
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
            Tp::Dialect("spirv.ptr"),
            Tp::Dialect("spirv.coopmatrix")
        ])
    ),
    verifier
)]
pub struct BitcastOp<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    pub operand_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(any())] // phase 4 2c: gated
impl<'a> crate::VerifyOp<'a> for BitcastOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let __outputs: alloc::vec::Vec<crate::Type<'_>> = v.ssa().results(op).iter().map(|x| v.ssa().value_type(*x).clone()).collect();
            let __inputs: alloc::vec::Vec<crate::Type<'_>> = v.ssa().operands(op).iter().map(|x| v.ssa().value_type(*x).clone()).collect();
            let typed = __inputs.len() == v.ssa().operands(op).len() && __outputs.len() == v.ssa().results(op).len();
            let (ins, outs) = (&__inputs, &__outputs);
            if typed {
                if let (Some(a), Some(b)) = (ins.first(), outs.first())
                    && let (Some(x), Some(y)) = (Rules::bits(a), Rules::bits(b))
                    && x != y
                {
                    return Err(alloc::format!("mismatch in result type bitwidth {y} and operand type bitwidth {x}"));
                }
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept bitcast_accept_0 {
            input: r#"func.func @convert_bitcast_roundtip(%arg0 : i64) -> i64 {
  %0 = spirv.Bitcast %arg0 : i64 to f64
  %1 = spirv.Bitcast %0 : f64 to i64
  spirv.ReturnValue %1 : i64
}
"#,
            custom: r#"module {
  func.func @convert_bitcast_roundtip(%arg0: i64) -> i64 {
    %0 = spirv.Bitcast %arg0 : i64 to f64
    %1 = spirv.Bitcast %0 : f64 to i64
    spirv.ReturnValue %1 : i64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i64) -> i64, sym_name = "convert_bitcast_roundtip"}> ({
  ^bb0(%arg0: i64):
    %0 = "spirv.Bitcast"(%arg0) : (i64) -> f64
    %1 = "spirv.Bitcast"(%0) : (f64) -> i64
    "spirv.ReturnValue"(%1) : (i64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept bitcast_accept_1 {
            input: r#"func.func @convert_bitcast_full(%arg0 : vector<2xf32>) -> f64 {
  %0 = spirv.Bitcast %arg0 : vector<2xf32> to vector<2xi32>
  %1 = spirv.Bitcast %0 : vector<2xi32> to i64
  %2 = spirv.Bitcast %1 : i64 to f64
  spirv.ReturnValue %2 : f64
}
"#,
            custom: r#"module {
  func.func @convert_bitcast_full(%arg0: vector<2xf32>) -> f64 {
    %0 = spirv.Bitcast %arg0 : vector<2xf32> to vector<2xi32>
    %1 = spirv.Bitcast %0 : vector<2xi32> to i64
    %2 = spirv.Bitcast %1 : i64 to f64
    spirv.ReturnValue %2 : f64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<2xf32>) -> f64, sym_name = "convert_bitcast_full"}> ({
  ^bb0(%arg0: vector<2xf32>):
    %0 = "spirv.Bitcast"(%arg0) : (vector<2xf32>) -> vector<2xi32>
    %1 = "spirv.Bitcast"(%0) : (vector<2xi32>) -> i64
    %2 = "spirv.Bitcast"(%1) : (i64) -> f64
    "spirv.ReturnValue"(%2) : (f64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept bitcast_accept_2 {
            input: r#"func.func @convert_bitcast_multi_use(%arg0 : vector<2xf32>, %arg1 : !spirv.ptr<i64, Uniform>) -> f64 {
  %0 = spirv.Bitcast %arg0 : vector<2xf32> to i64
  %1 = spirv.Bitcast %0 : i64 to f64
  spirv.Store "Uniform" %arg1, %0 : i64
  spirv.ReturnValue %1 : f64
}
"#,
            custom: r#"module {
  func.func @convert_bitcast_multi_use(%arg0: vector<2xf32>, %arg1: !spirv.ptr<i64, Uniform>) -> f64 {
    %0 = spirv.Bitcast %arg0 : vector<2xf32> to i64
    %1 = spirv.Bitcast %0 : i64 to f64
    spirv.Store "Uniform" %arg1, %0 : i64
    spirv.ReturnValue %1 : f64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<2xf32>, !spirv.ptr<i64, Uniform>) -> f64, sym_name = "convert_bitcast_multi_use"}> ({
  ^bb0(%arg0: vector<2xf32>, %arg1: !spirv.ptr<i64, Uniform>):
    %0 = "spirv.Bitcast"(%arg0) : (vector<2xf32>) -> i64
    %1 = "spirv.Bitcast"(%0) : (i64) -> f64
    "spirv.Store"(%arg1, %0) : (!spirv.ptr<i64, Uniform>, i64) -> ()
    "spirv.ReturnValue"(%1) : (f64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify bitcast_reject_verify_3 {
            input: r#"func.func @cast1(%arg0 : f32) {
  %0 = spirv.Bitcast %arg0 : f32 to i64
  return
}
"#,
            error: r#"'spirv.Bitcast' op mismatch in result type bitwidth 64 and operand type bitwidth 32"#,
        }
        reject_verify bitcast_reject_verify_4 {
            input: r#"func.func @cast1(%arg0 : vector<2xf32>) {
  %0 = spirv.Bitcast %arg0 : vector<2xf32> to vector<3xf32>
  return
}
"#,
            error: r#"'spirv.Bitcast' op mismatch in result type bitwidth 96 and operand type bitwidth 64"#,
        }
    }
}

// phase 4 2c: gated placeholder
impl<'a> crate::VerifyOp<'a> for BitcastOp<'a> {}
