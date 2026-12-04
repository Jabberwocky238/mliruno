#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use super::_verify::Spirv as Rules;
use alloc::string::ToString;
use crate::Type;

/// `spirv.SDotAccSat`: Signed integer dot product of Vector 1 and Vector 2 and signed     saturating addition of the result with Accumulator.
///
/// Result Type must be an integer type whose Width must be greater than or
/// equal to that of the components of Vector 1 and Vector 2.
///
/// Vector 1 and Vector 2 must have the same type.
///
/// Vector 1 and Vector 2 must be either 32-bit integers (enabled by the
/// DotProductInput4x8BitPacked capability) or vectors of integer type
/// (enabled by the DotProductInput4x8Bit or DotProductInputAll capability).
///
/// The type of Accumulator must be the same as Result Type.
///
/// When Vector 1 and Vector 2 are scalar integer types, Packed Vector
/// Format must be specified to select how the integers are to be
/// interpreted as vectors.
///
/// All components of the input vectors are sign-extended to the bit width
/// of the result's type. The sign-extended input vectors are then
/// multiplied component-wise and all components of the vector resulting
/// from the component-wise multiplication are added together. Finally, the
/// resulting sum is added to the input accumulator. This final addition is
/// saturating.
///
/// If any of the multiplications or additions, with the exception of the
/// final accumulation, overflow or underflow, the result of the instruction
/// is undefined.
///
/// <!-- End of AutoGen section -->
///
/// #### Example:
///
/// ```mlir
/// %r = spirv.SDotAccSat %a, %b, %acc, <PackedVectorFormat4x8Bit> : i32 -> i32
/// %r = spirv.SDotAccSat %a, %b, %acc, <PackedVectorFormat4x8Bit> : i32 -> i64
/// %r = spirv.SDotAccSat %a, %b, %acc : vector<4xi8> -> i32
/// ```
#[mlir::op(
    "spirv.SDotAccSat",
    format = "$vector1 `,` $vector2 `,` $accumulator (`,` $format^)? attr-dict `:` type($vector1) `->` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        SignedOp
    ),
    effects(),
    ods("format" = C::DialectCases(
        "spirv.packed_vector_format",
        Pick::OneOf(&["PackedVectorFormat4x8Bit"])
    )),
    kinds(
        operands = [
            K::Any,
            K::Any,
            K::Integer
        ],
        results = [K::Integer]
    ),
    types(
        "vector1" = Tp::Or(&[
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
        "vector2" = Tp::Or(&[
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
        "accumulator" = Tp::Or(&[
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
            )
        ])
    ),
    matches(
        "all of {vector1, vector2} have same type" = Same(
            What::Type,
            &[
                "vector1",
                "vector2"
            ]
        ),
        "all of {accumulator, result} have same type" = Same(
            What::Type,
            &[
                "accumulator",
                "result"
            ]
        )
    ),
    verifier
)]
pub struct SDotAccSatOp<'a> {
    #[slot(vector1_ty)]
    pub vector1: ValueId,
    #[slot(vector1_ty)]
    pub vector2: ValueId,
    #[slot(result)]
    pub accumulator: ValueId,
    #[attr(dialect = "spirv.packed_vector_format")]
    pub format: Option<Attribute<'a>>,
    pub vector1_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(any())] // phase 4 2c: gated
impl<'a> crate::VerifyOp<'a> for SDotAccSatOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let __outputs: alloc::vec::Vec<crate::Type<'_>> = v.ssa().results(op).iter().map(|x| v.ssa().value_type(*x).clone()).collect();
            let __inputs: alloc::vec::Vec<crate::Type<'_>> = v.ssa().operands(op).iter().map(|x| v.ssa().value_type(*x).clone()).collect();
            let typed = __inputs.len() == v.ssa().operands(op).len() && __outputs.len() == v.ssa().results(op).len();
            let (ins, outs) = (&__inputs, &__outputs);
            if typed {
                let (Some(f), Some(r)) = (ins.first(), outs.first()) else { return Ok(()) };
                let __format = crate::Op::prop(self, "format");
                let format = __format.as_ref();
                if let Type::Integer { width, .. } = f {
                    let Some(fmt) = format else { return Err("requires Packed Vector Format attribute for integer vector operands".into()) };
                    if *width != 32 {
                        let text = fmt.to_string();
                        let name = text.rsplit(['<', ' ']).next().unwrap_or("").trim_end_matches('>');
                        return Err(alloc::format!("with specified Packed Vector Format ({name}) requires integer vector operands to be 32-bits wide"));
                    }
                } else if format.is_some() {
                    return Err(alloc::format!("with invalid format attribute for vector operands of type '{f}'"));
                }
                if let (Some(x), Some(y)) = (Rules::bits(f), Rules::bits(r))
                    && x > y
                {
                    return Err(alloc::format!("result type has insufficient bit-width ({y} bits) for the specified vector operand type ({x} bits)"));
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
        accept sdotaccsat_accept_0 {
            input: r#"func.func @sdot_acc_sat_scalar_i32(%a: i32, %b: i32, %acc : i32) -> i32 {
  %r = spirv.SDotAccSat %a, %b, %acc, <PackedVectorFormat4x8Bit> : i32 -> i32
  return %r : i32
}

func.func @sdot_acc_sat_scalar_i64(%a: i32, %b: i32, %acc : i64) -> i64 {
  %r = spirv.SDotAccSat %a, %b, %acc, <PackedVectorFormat4x8Bit> : i32 -> i64
  return %r : i64
}

func.func @sdot_acc_sat_vector_4xi8(%a: vector<4xi8>, %b: vector<4xi8>, %acc : i32) -> i32 {
  %r = spirv.SDotAccSat %a, %b, %acc : vector<4xi8> -> i32
  return %r : i32
}

func.func @sdot_acc_sat_vector_4xi16(%a: vector<4xi16>, %b: vector<4xi16>, %acc : i64) -> i64 {
  %r = spirv.SDotAccSat %a, %b, %acc : vector<4xi16> -> i64
  return %r : i64
}

func.func @sdot_acc_sat_vector_8xi8(%a: vector<8xi8>, %b: vector<8xi8>, %acc : i64) -> i64 {
  %r = spirv.SDotAccSat %a, %b, %acc : vector<8xi8> -> i64
  return %r : i64
}
"#,
            custom: r#"module {
  func.func @sdot_acc_sat_scalar_i32(%arg0: i32, %arg1: i32, %arg2: i32) -> i32 {
    %0 = spirv.SDotAccSat %arg0, %arg1, %arg2, <PackedVectorFormat4x8Bit> : i32 -> i32
    return %0 : i32
  }
  func.func @sdot_acc_sat_scalar_i64(%arg0: i32, %arg1: i32, %arg2: i64) -> i64 {
    %0 = spirv.SDotAccSat %arg0, %arg1, %arg2, <PackedVectorFormat4x8Bit> : i32 -> i64
    return %0 : i64
  }
  func.func @sdot_acc_sat_vector_4xi8(%arg0: vector<4xi8>, %arg1: vector<4xi8>, %arg2: i32) -> i32 {
    %0 = spirv.SDotAccSat %arg0, %arg1, %arg2 : vector<4xi8> -> i32
    return %0 : i32
  }
  func.func @sdot_acc_sat_vector_4xi16(%arg0: vector<4xi16>, %arg1: vector<4xi16>, %arg2: i64) -> i64 {
    %0 = spirv.SDotAccSat %arg0, %arg1, %arg2 : vector<4xi16> -> i64
    return %0 : i64
  }
  func.func @sdot_acc_sat_vector_8xi8(%arg0: vector<8xi8>, %arg1: vector<8xi8>, %arg2: i64) -> i64 {
    %0 = spirv.SDotAccSat %arg0, %arg1, %arg2 : vector<8xi8> -> i64
    return %0 : i64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, i32, i32) -> i32, sym_name = "sdot_acc_sat_scalar_i32"}> ({
  ^bb0(%arg12: i32, %arg13: i32, %arg14: i32):
    %4 = "spirv.SDotAccSat"(%arg12, %arg13, %arg14) <{format = #spirv.packed_vector_format<PackedVectorFormat4x8Bit>}> : (i32, i32, i32) -> i32
    "func.return"(%4) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32, i64) -> i64, sym_name = "sdot_acc_sat_scalar_i64"}> ({
  ^bb0(%arg9: i32, %arg10: i32, %arg11: i64):
    %3 = "spirv.SDotAccSat"(%arg9, %arg10, %arg11) <{format = #spirv.packed_vector_format<PackedVectorFormat4x8Bit>}> : (i32, i32, i64) -> i64
    "func.return"(%3) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xi8>, vector<4xi8>, i32) -> i32, sym_name = "sdot_acc_sat_vector_4xi8"}> ({
  ^bb0(%arg6: vector<4xi8>, %arg7: vector<4xi8>, %arg8: i32):
    %2 = "spirv.SDotAccSat"(%arg6, %arg7, %arg8) : (vector<4xi8>, vector<4xi8>, i32) -> i32
    "func.return"(%2) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xi16>, vector<4xi16>, i64) -> i64, sym_name = "sdot_acc_sat_vector_4xi16"}> ({
  ^bb0(%arg3: vector<4xi16>, %arg4: vector<4xi16>, %arg5: i64):
    %1 = "spirv.SDotAccSat"(%arg3, %arg4, %arg5) : (vector<4xi16>, vector<4xi16>, i64) -> i64
    "func.return"(%1) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<8xi8>, vector<8xi8>, i64) -> i64, sym_name = "sdot_acc_sat_vector_8xi8"}> ({
  ^bb0(%arg0: vector<8xi8>, %arg1: vector<8xi8>, %arg2: i64):
    %0 = "spirv.SDotAccSat"(%arg0, %arg1, %arg2) : (vector<8xi8>, vector<8xi8>, i64) -> i64
    "func.return"(%0) : (i64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify sdotaccsat_reject_verify_1 {
            input: r#"func.func @sdot_acc_sat_scalar_bad_types(%a: i32, %b: i32, %acc : i16) -> i16 {
  %r = spirv.SDotAccSat %a, %b, %acc, <PackedVectorFormat4x8Bit> : i32 -> i16
  return %r : i16
}
"#,
            error: r#"'spirv.SDotAccSat' op result type has insufficient bit-width (16 bits) for the specified vector operand type (32 bits)"#,
        }
        reject_verify sdotaccsat_reject_verify_2 {
            input: r#"func.func @sdot_acc_sat_scalar_bad_types(%a: i64, %b: i64, %acc : i64) -> i64 {
  %r = spirv.SDotAccSat %a, %b, %acc, <PackedVectorFormat4x8Bit> : i64 -> i64
  return %r : i64
}
"#,
            error: r#"'spirv.SDotAccSat' op with specified Packed Vector Format (PackedVectorFormat4x8Bit) requires integer vector operands to be 32-bits wide"#,
        }
    }
}

// phase 4 2c: gated placeholder
impl<'a> crate::VerifyOp<'a> for SDotAccSatOp<'a> {}
