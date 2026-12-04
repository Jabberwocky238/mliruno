#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use super::_verify::Spirv as Rules;
use crate::Attribute;

/// `spirv.VectorShuffle`: Select arbitrary components from two vectors to make a new vector.
///
/// Result Type must be an OpTypeVector. The number of components in Result
/// Type must be the same as the number of Component operands.
///
/// Vector 1 and Vector 2 must both have vector types, with the same
/// Component Type as Result Type. They do not have to have the same number
/// of components as Result Type or with each other. They are logically
/// concatenated, forming a single vector with Vector 1's components
/// appearing before Vector 2's. The components of this logical vector are
/// logically numbered with a single consecutive set of numbers from 0 to N
/// - 1, where N is the total number of components.
///
/// Components are these logical numbers (see above), selecting which of the
/// logically numbered components form the result. Each component is an
/// unsigned 32-bit integer.  They can select the components in any order
/// and can repeat components. The first component of the result is selected
/// by the first Component operand,  the second component of the result is
/// selected by the second Component operand, etc. A Component literal may
/// also be FFFFFFFF, which means the corresponding result component has no
/// source and is undefined. All Component literals must either be FFFFFFFF
/// or in [0, N - 1] (inclusive).
///
/// Note: A vector “swizzle” can be done by using the vector for both Vector
/// operands, or using an OpUndef for one of the Vector operands.
///
/// <!-- End of AutoGen section -->
///
/// #### Example:
///
/// ```mlir
/// %0 = spirv.VectorShuffle [1: i32, 3: i32, 5: i32] %vector1, %vector2 :
///   vector<4xf32>, vector<2xf32> -> vector<3xf32>
/// ```
#[mlir::op(
    "spirv.VectorShuffle",
    format = "attr-dict $components $vector1 `,` $vector2 `:` type($vector1) `,` type($vector2) `->` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(
        operands = [
            K::Vector,
            K::Vector
        ],
        results = [K::Vector]
    ),
    types(
        "vector1" = Tp::And(&[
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
        "vector2" = Tp::And(&[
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
        "result" = Tp::And(&[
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
        ])
    ),
    matches("all of {vector1, vector2, result} have same element type" = Same(
        What::Elem,
        &[
            "vector1",
            "vector2",
            "result"
        ]
    )),
    verifier
)]
pub struct VectorShuffleOp<'a> {
    #[slot(vector1_ty)]
    pub vector1: ValueId,
    #[slot(vector2_ty)]
    pub vector2: ValueId,
    pub components: Attribute<'a>,
    pub vector1_ty: Type<'a>,
    pub vector2_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(any())] // phase 4 2c: gated
impl<'a> crate::VerifyOp<'a> for VectorShuffleOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let __outputs: alloc::vec::Vec<crate::Type<'_>> = v.ssa().results(op).iter().map(|x| v.ssa().value_type(*x).clone()).collect();
            let __inputs: alloc::vec::Vec<crate::Type<'_>> = v.ssa().operands(op).iter().map(|x| v.ssa().value_type(*x).clone()).collect();
            let typed = __inputs.len() == v.ssa().operands(op).len() && __outputs.len() == v.ssa().results(op).len();
            let (ins, outs) = (&__inputs, &__outputs);
            if typed {
                let __components = crate::Op::prop(self, "components");

                let Some(Attribute::Array(cs)) = __components.as_ref() else { return Ok(()) };
                if let Some(k) = outs.first().and_then(Rules::lanes)
                    && k != cs.len()
                {
                    return Err(alloc::format!("result type element count ({k}) mismatch with the number of component selectors ({})", cs.len()));
                }
                if let [a, b] = ins.as_slice()
                    && let (Some(x), Some(y)) = (Rules::lanes(a), Rules::lanes(b))
                {
                    for c in cs {
                        if let Attribute::Int { lit, .. } = c
                            && let Ok(i) = lit.trim().parse::<i64>()
                            && i >= (x + y) as i64
                            && i != 0xffff_ffff
                            && i != -1
                        {
                            return Err(alloc::format!("component selector {i} out of range: expected to be in [0, {}) or 0xffffffff", x + y));
                        }
                    }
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
        accept vectorshuffle_accept_0 {
            input: r#"func.func @vector_shuffle(%vector1: vector<4xf32>, %vector2: vector<2xf32>) -> vector<3xf32> {
  %0 = spirv.VectorShuffle [1: i32, 3: i32, 0xffffffff: i32] %vector1, %vector2 : vector<4xf32>, vector<2xf32> -> vector<3xf32>
  return %0: vector<3xf32>
}

func.func @vector_shuffle_bf16(%vector1: vector<4xbf16>, %vector2: vector<2xbf16>) -> vector<3xbf16> {
  %0 = spirv.VectorShuffle [1: i32, 3: i32, 0xffffffff: i32] %vector1, %vector2 : vector<4xbf16>, vector<2xbf16> -> vector<3xbf16>
  return %0: vector<3xbf16>
}

func.func @vector_shuffle_f8E5M2(%vector1: vector<4xf8E5M2>, %vector2: vector<2xf8E5M2>) -> vector<3xf8E5M2> {
  %0 = spirv.VectorShuffle [1: i32, 3: i32, 0xffffffff: i32] %vector1, %vector2 : vector<4xf8E5M2>, vector<2xf8E5M2> -> vector<3xf8E5M2>
  return %0: vector<3xf8E5M2>
}

func.func @vector_shuffle_f8E4M3FN(%vector1: vector<4xf8E4M3FN>, %vector2: vector<2xf8E4M3FN>) -> vector<3xf8E4M3FN> {
  %0 = spirv.VectorShuffle [1: i32, 3: i32, 0xffffffff: i32] %vector1, %vector2 : vector<4xf8E4M3FN>, vector<2xf8E4M3FN> -> vector<3xf8E4M3FN>
  return %0: vector<3xf8E4M3FN>
}
"#,
            custom: r#"module {
  func.func @vector_shuffle(%arg0: vector<4xf32>, %arg1: vector<2xf32>) -> vector<3xf32> {
    %0 = spirv.VectorShuffle [1 : i32, 3 : i32, -1 : i32] %arg0, %arg1 : vector<4xf32>, vector<2xf32> -> vector<3xf32>
    return %0 : vector<3xf32>
  }
  func.func @vector_shuffle_bf16(%arg0: vector<4xbf16>, %arg1: vector<2xbf16>) -> vector<3xbf16> {
    %0 = spirv.VectorShuffle [1 : i32, 3 : i32, -1 : i32] %arg0, %arg1 : vector<4xbf16>, vector<2xbf16> -> vector<3xbf16>
    return %0 : vector<3xbf16>
  }
  func.func @vector_shuffle_f8E5M2(%arg0: vector<4xf8E5M2>, %arg1: vector<2xf8E5M2>) -> vector<3xf8E5M2> {
    %0 = spirv.VectorShuffle [1 : i32, 3 : i32, -1 : i32] %arg0, %arg1 : vector<4xf8E5M2>, vector<2xf8E5M2> -> vector<3xf8E5M2>
    return %0 : vector<3xf8E5M2>
  }
  func.func @vector_shuffle_f8E4M3FN(%arg0: vector<4xf8E4M3FN>, %arg1: vector<2xf8E4M3FN>) -> vector<3xf8E4M3FN> {
    %0 = spirv.VectorShuffle [1 : i32, 3 : i32, -1 : i32] %arg0, %arg1 : vector<4xf8E4M3FN>, vector<2xf8E4M3FN> -> vector<3xf8E4M3FN>
    return %0 : vector<3xf8E4M3FN>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<4xf32>, vector<2xf32>) -> vector<3xf32>, sym_name = "vector_shuffle"}> ({
  ^bb0(%arg6: vector<4xf32>, %arg7: vector<2xf32>):
    %3 = "spirv.VectorShuffle"(%arg6, %arg7) <{components = [1 : i32, 3 : i32, -1 : i32]}> : (vector<4xf32>, vector<2xf32>) -> vector<3xf32>
    "func.return"(%3) : (vector<3xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xbf16>, vector<2xbf16>) -> vector<3xbf16>, sym_name = "vector_shuffle_bf16"}> ({
  ^bb0(%arg4: vector<4xbf16>, %arg5: vector<2xbf16>):
    %2 = "spirv.VectorShuffle"(%arg4, %arg5) <{components = [1 : i32, 3 : i32, -1 : i32]}> : (vector<4xbf16>, vector<2xbf16>) -> vector<3xbf16>
    "func.return"(%2) : (vector<3xbf16>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xf8E5M2>, vector<2xf8E5M2>) -> vector<3xf8E5M2>, sym_name = "vector_shuffle_f8E5M2"}> ({
  ^bb0(%arg2: vector<4xf8E5M2>, %arg3: vector<2xf8E5M2>):
    %1 = "spirv.VectorShuffle"(%arg2, %arg3) <{components = [1 : i32, 3 : i32, -1 : i32]}> : (vector<4xf8E5M2>, vector<2xf8E5M2>) -> vector<3xf8E5M2>
    "func.return"(%1) : (vector<3xf8E5M2>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xf8E4M3FN>, vector<2xf8E4M3FN>) -> vector<3xf8E4M3FN>, sym_name = "vector_shuffle_f8E4M3FN"}> ({
  ^bb0(%arg0: vector<4xf8E4M3FN>, %arg1: vector<2xf8E4M3FN>):
    %0 = "spirv.VectorShuffle"(%arg0, %arg1) <{components = [1 : i32, 3 : i32, -1 : i32]}> : (vector<4xf8E4M3FN>, vector<2xf8E4M3FN>) -> vector<3xf8E4M3FN>
    "func.return"(%0) : (vector<3xf8E4M3FN>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept vectorshuffle_accept_1 {
            input: r#"spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader, Linkage], []> {
  spirv.func @composite_insert(%arg0 : !spirv.struct<(f32, !spirv.struct<(!spirv.array<4xf32>, f32)>)>, %arg1: !spirv.array<4xf32>) -> !spirv.struct<(f32, !spirv.struct<(!spirv.array<4xf32>, f32)>)> "None" {
    %0 = spirv.CompositeInsert %arg1, %arg0[1 : i32, 0 : i32] : !spirv.array<4xf32> into !spirv.struct<(f32, !spirv.struct<(!spirv.array<4xf32>, f32)>)>
    spirv.ReturnValue %0: !spirv.struct<(f32, !spirv.struct<(!spirv.array<4xf32>, f32)>)>
  }
  spirv.func @composite_construct_vector(%arg0: f32, %arg1: f32, %arg2 : f32) -> vector<3xf32> "None" {
    %0 = spirv.CompositeConstruct %arg0, %arg1, %arg2 : (f32, f32, f32) -> vector<3xf32>
    spirv.ReturnValue %0: vector<3xf32>
  }
  spirv.func @vector_dynamic_extract(%vec: vector<4xf32>, %id : i32) -> f32 "None" {
    %0 = spirv.VectorExtractDynamic %vec[%id] : vector<4xf32>, i32
    spirv.ReturnValue %0: f32
  }
  spirv.func @vector_dynamic_insert(%val: f32, %vec: vector<4xf32>, %id : i32) -> vector<4xf32> "None" {
    %0 = spirv.VectorInsertDynamic %val, %vec[%id] : vector<4xf32>, i32
    spirv.ReturnValue %0: vector<4xf32>
  }
  spirv.func @vector_shuffle(%vector1: vector<4xf32>, %vector2: vector<2xf32>) -> vector<3xf32> "None" {
    %0 = spirv.VectorShuffle [1: i32, 3: i32, 0xffffffff: i32] %vector1, %vector2 : vector<4xf32>, vector<2xf32> -> vector<3xf32>
    spirv.ReturnValue %0: vector<3xf32>
  }
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader, Linkage], []> {
    spirv.func @composite_insert(%arg0: !spirv.struct<(f32, !spirv.struct<(!spirv.array<4 x f32>, f32)>)>, %arg1: !spirv.array<4 x f32>) -> !spirv.struct<(f32, !spirv.struct<(!spirv.array<4 x f32>, f32)>)> "None" {
      %0 = spirv.CompositeInsert %arg1, %arg0[1 : i32, 0 : i32] : !spirv.array<4 x f32> into !spirv.struct<(f32, !spirv.struct<(!spirv.array<4 x f32>, f32)>)>
      spirv.ReturnValue %0 : !spirv.struct<(f32, !spirv.struct<(!spirv.array<4 x f32>, f32)>)>
    }
    spirv.func @composite_construct_vector(%arg0: f32, %arg1: f32, %arg2: f32) -> vector<3xf32> "None" {
      %0 = spirv.CompositeConstruct %arg0, %arg1, %arg2 : (f32, f32, f32) -> vector<3xf32>
      spirv.ReturnValue %0 : vector<3xf32>
    }
    spirv.func @vector_dynamic_extract(%arg0: vector<4xf32>, %arg1: i32) -> f32 "None" {
      %0 = spirv.VectorExtractDynamic %arg0[%arg1] : vector<4xf32>, i32
      spirv.ReturnValue %0 : f32
    }
    spirv.func @vector_dynamic_insert(%arg0: f32, %arg1: vector<4xf32>, %arg2: i32) -> vector<4xf32> "None" {
      %0 = spirv.VectorInsertDynamic %arg0, %arg1[%arg2] : vector<4xf32>, i32
      spirv.ReturnValue %0 : vector<4xf32>
    }
    spirv.func @vector_shuffle(%arg0: vector<4xf32>, %arg1: vector<2xf32>) -> vector<3xf32> "None" {
      %0 = spirv.VectorShuffle [1 : i32, 3 : i32, -1 : i32] %arg0, %arg1 : vector<4xf32>, vector<2xf32> -> vector<3xf32>
      spirv.ReturnValue %0 : vector<3xf32>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>, vce_triple = #spirv.vce<v1.0, [Shader, Linkage], []>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (!spirv.struct<(f32, !spirv.struct<(!spirv.array<4 x f32>, f32)>)>, !spirv.array<4 x f32>) -> !spirv.struct<(f32, !spirv.struct<(!spirv.array<4 x f32>, f32)>)>, sym_name = "composite_insert"}> ({
    ^bb0(%arg10: !spirv.struct<(f32, !spirv.struct<(!spirv.array<4 x f32>, f32)>)>, %arg11: !spirv.array<4 x f32>):
      %4 = "spirv.CompositeInsert"(%arg11, %arg10) <{indices = [1 : i32, 0 : i32]}> : (!spirv.array<4 x f32>, !spirv.struct<(f32, !spirv.struct<(!spirv.array<4 x f32>, f32)>)>) -> !spirv.struct<(f32, !spirv.struct<(!spirv.array<4 x f32>, f32)>)>
      "spirv.ReturnValue"(%4) : (!spirv.struct<(f32, !spirv.struct<(!spirv.array<4 x f32>, f32)>)>) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32, f32, f32) -> vector<3xf32>, sym_name = "composite_construct_vector"}> ({
    ^bb0(%arg7: f32, %arg8: f32, %arg9: f32):
      %3 = "spirv.CompositeConstruct"(%arg7, %arg8, %arg9) : (f32, f32, f32) -> vector<3xf32>
      "spirv.ReturnValue"(%3) : (vector<3xf32>) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<4xf32>, i32) -> f32, sym_name = "vector_dynamic_extract"}> ({
    ^bb0(%arg5: vector<4xf32>, %arg6: i32):
      %2 = "spirv.VectorExtractDynamic"(%arg5, %arg6) : (vector<4xf32>, i32) -> f32
      "spirv.ReturnValue"(%2) : (f32) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (f32, vector<4xf32>, i32) -> vector<4xf32>, sym_name = "vector_dynamic_insert"}> ({
    ^bb0(%arg2: f32, %arg3: vector<4xf32>, %arg4: i32):
      %1 = "spirv.VectorInsertDynamic"(%arg3, %arg2, %arg4) : (vector<4xf32>, f32, i32) -> vector<4xf32>
      "spirv.ReturnValue"(%1) : (vector<4xf32>) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<4xf32>, vector<2xf32>) -> vector<3xf32>, sym_name = "vector_shuffle"}> ({
    ^bb0(%arg0: vector<4xf32>, %arg1: vector<2xf32>):
      %0 = "spirv.VectorShuffle"(%arg0, %arg1) <{components = [1 : i32, 3 : i32, -1 : i32]}> : (vector<4xf32>, vector<2xf32>) -> vector<3xf32>
      "spirv.ReturnValue"(%0) : (vector<3xf32>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify vectorshuffle_reject_verify_2 {
            input: r#"func.func @vector_shuffle_extra_selector(%vector1: vector<4xf32>, %vector2: vector<2xf32>) -> vector<3xf32> {
  %0 = spirv.VectorShuffle [1: i32, 7: i32, 5: i32] %vector1, %vector2 : vector<4xf32>, vector<2xf32> -> vector<3xf32>
  return %0: vector<3xf32>
}
"#,
            error: r#"'spirv.VectorShuffle' op component selector 7 out of range: expected to be in [0, 6) or 0xffffffff"#,
        }
        reject_verify vectorshuffle_reject_verify_3 {
            input: r#"func.func @vector_shuffle_extra_selector(%vector1: vector<4xf32>, %vector2: vector<2xf32>) -> vector<3xf32> {
  %0 = spirv.VectorShuffle [1: i32, 3: i32, 5: i32, 2: i32] %vector1, %vector2 : vector<4xf32>, vector<2xf32> -> vector<3xf32>
  return %0: vector<3xf32>
}
"#,
            error: r#"'spirv.VectorShuffle' op result type element count (3) mismatch with the number of component selectors (4)"#,
        }
    }
}

// phase 4 2c: gated placeholder
impl<'a> crate::VerifyOp<'a> for VectorShuffleOp<'a> {}
