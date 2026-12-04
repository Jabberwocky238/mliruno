#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `amdgpu.packed_scaled_trunc`: Round two floats into a packed vector of floats
///
/// Scale and round the inputs `source` (which is undefined if not
/// specified) into the low or high word (bottom two or top two) elements
/// of the returned vector, keeping the other two elements of `existing`
/// unchanged if present (or undefined if it was not passed in).
///
/// The reason for this odd signature is that AMD GPUs cannot easily work with
/// sub-registers, and so the conversion intrinsics take 32-bit wide
/// packed vectors of float values.
#[mlir::op(
    "amdgpu.packed_scaled_trunc",
    format = "attr-dict $source `into` ($existing^):(`undef`)? `[` $index `]` `,` $scale `:` type($source) `to` type($res) (`into` type($existing)^)?",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    types(
        "source" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Or(&[
                Tp::Float(FloatKind::F32),
                Tp::Float(FloatKind::F16),
                Tp::Float(FloatKind::BF16)
            ])),
            Tp::Or(&[
                Tp::NumElements(
                    Cmp::Eq,
                    1
                ),
                Tp::NumElements(
                    Cmp::Eq,
                    2
                )
            ])
        ]),
        "scale" = Tp::Float(FloatKind::F32),
        "existing" = Tp::Or(&[
            Tp::And(&[
                Tp::FixedVector,
                Tp::Elem(&Tp::Or(&[
                    Tp::Float(FloatKind::F8E5M2),
                    Tp::Float(FloatKind::F8E4M3FN)
                ])),
                Tp::NumElements(
                    Cmp::Eq,
                    4
                )
            ]),
            Tp::And(&[
                Tp::FixedVector,
                Tp::Elem(&Tp::Float(FloatKind::F4E2M1FN)),
                Tp::NumElements(
                    Cmp::Eq,
                    8
                )
            ])
        ]),
        "res" = Tp::Or(&[
            Tp::And(&[
                Tp::FixedVector,
                Tp::Elem(&Tp::Or(&[
                    Tp::Float(FloatKind::F8E5M2),
                    Tp::Float(FloatKind::F8E4M3FN)
                ])),
                Tp::NumElements(
                    Cmp::Eq,
                    4
                )
            ]),
            Tp::And(&[
                Tp::FixedVector,
                Tp::Elem(&Tp::Float(FloatKind::F4E2M1FN)),
                Tp::NumElements(
                    Cmp::Eq,
                    8
                )
            ])
        ])
    )
)]
pub struct PackedScaledTruncOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    #[slot(scale_ty)]
    pub scale: ValueId,
    #[slot(existing_ty)]
    pub existing: Vec<ValueId>,
    #[attr(int = "i32")]
    pub index: Attribute<'a>,
    pub source_ty: Type<'a>,
    #[dtype(is = f32)]
    pub scale_ty: Type<'a>,
    pub existing_ty: Vec<Type<'a>>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept packed_scaled_trunc_upstream {
            input: r#"func.func @packed_scaled_trunc_f8e5m2_f32(%v: vector<2xf32>, %scale: f32) -> vector<4xf8E5M2> {
  %ret = amdgpu.packed_scaled_trunc %v into undef[0], %scale : vector<2xf32> to vector<4xf8E5M2>
  func.return %ret : vector<4xf8E5M2>
}
"#,
            custom: r#"module {
  func.func @packed_scaled_trunc_f8e5m2_f32(%arg0: vector<2xf32>, %arg1: f32) -> vector<4xf8E5M2> {
    %0 = amdgpu.packed_scaled_trunc %arg0 into undef[0], %arg1 : vector<2xf32> to vector<4xf8E5M2>
    return %0 : vector<4xf8E5M2>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<2xf32>, f32) -> vector<4xf8E5M2>, sym_name = "packed_scaled_trunc_f8e5m2_f32"}> ({
  ^bb0(%arg0: vector<2xf32>, %arg1: f32):
    %0 = "amdgpu.packed_scaled_trunc"(%arg0, %arg1) <{index = 0 : i32}> : (vector<2xf32>, f32) -> vector<4xf8E5M2>
    "func.return"(%0) : (vector<4xf8E5M2>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept packed_scaled_trunc_cover_0 {
            input: r#"func.func @packed_scaled_trunc_into_f8e5m2_f32(%v: vector<2xf32>, %existing: vector<4xf8E5M2>, %scale: f32) -> vector<4xf8E5M2> {
  %ret = amdgpu.packed_scaled_trunc %v into %existing[0], %scale : vector<2xf32> to vector<4xf8E5M2> into vector<4xf8E5M2>
  func.return %ret : vector<4xf8E5M2>
}
"#,
            custom: r#"module {
  func.func @packed_scaled_trunc_into_f8e5m2_f32(%arg0: vector<2xf32>, %arg1: vector<4xf8E5M2>, %arg2: f32) -> vector<4xf8E5M2> {
    %0 = amdgpu.packed_scaled_trunc %arg0 into %arg1[0], %arg2 : vector<2xf32> to vector<4xf8E5M2> into vector<4xf8E5M2>
    return %0 : vector<4xf8E5M2>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<2xf32>, vector<4xf8E5M2>, f32) -> vector<4xf8E5M2>, sym_name = "packed_scaled_trunc_into_f8e5m2_f32"}> ({
  ^bb0(%arg0: vector<2xf32>, %arg1: vector<4xf8E5M2>, %arg2: f32):
    %0 = "amdgpu.packed_scaled_trunc"(%arg0, %arg2, %arg1) <{index = 0 : i32}> : (vector<2xf32>, f32, vector<4xf8E5M2>) -> vector<4xf8E5M2>
    "func.return"(%0) : (vector<4xf8E5M2>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
