#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `amdgpu.scaled_ext_packed`: Extend a vector of packed floating point values
///
/// Extend and scale two packed floats in `source[index]` to two floats and
/// return them.
///
/// This rather unusual signature arises from the fact that AMD GPUs cannot
/// easily work with sub 32-bit quantities, so the compiler intrinsics for
/// extending 8-bit floats (which are, currently, the only way to work with
/// this operation) take packed vectors of 2 such floats.
///
/// If the passed-in vector has fewer than two elements, or the input is scalar,
/// the remaining values in the <2 x i8> will be filled with
/// undefined values as needed.
#[mlir::op(
    "amdgpu.scaled_ext_packed",
    format = "attr-dict $source `[` $index `]` `,` $scale `:` type($source) `to` type($res)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(operands = [
        K::Any,
        K::Float
    ]),
    types(
        "source" = Tp::Or(&[
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Elem(&Tp::Or(&[
                    Tp::Float(FloatKind::F8E5M2),
                    Tp::Float(FloatKind::F8E4M3FN)
                ])),
                Tp::Or(&[
                    Tp::NumElements(
                        Cmp::Eq,
                        1
                    ),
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
                    )
                ])
            ]),
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Elem(&Tp::Float(FloatKind::F4E2M1FN)),
                Tp::Or(&[
                    Tp::NumElements(
                        Cmp::Eq,
                        1
                    ),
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
                        5
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        6
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        7
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        8
                    )
                ])
            ])
        ]),
        "scale" = Tp::Float(FloatKind::F32),
        "res" = Tp::Or(&[
            Tp::And(&[
                Tp::FixedVector,
                Tp::Elem(&Tp::Float(FloatKind::F32)),
                Tp::NumElements(
                    Cmp::Eq,
                    2
                )
            ]),
            Tp::And(&[
                Tp::FixedVector,
                Tp::Elem(&Tp::Float(FloatKind::F16)),
                Tp::NumElements(
                    Cmp::Eq,
                    2
                )
            ]),
            Tp::And(&[
                Tp::FixedVector,
                Tp::Elem(&Tp::Float(FloatKind::BF16)),
                Tp::NumElements(
                    Cmp::Eq,
                    2
                )
            ])
        ])
    )
)]
pub struct ScaledExtPackedOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    #[slot(scale_ty)]
    pub scale: ValueId,
    #[attr(int = "i32")]
    pub index: Attribute<'a>,
    pub source_ty: Type<'a>,
    #[dtype(is = f32)]
    pub scale_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept scaled_ext_packed_upstream {
            input: r#"func.func @scaled_ext_one_f8e5m2_f32(%v: vector<1xf8E5M2>, %scale: f32) -> vector<2xf32> {
  %ret = amdgpu.scaled_ext_packed %v[0], %scale : vector<1xf8E5M2> to vector<2xf32>
  func.return %ret : vector<2xf32>
}
"#,
            custom: r#"module {
  func.func @scaled_ext_one_f8e5m2_f32(%arg0: vector<1xf8E5M2>, %arg1: f32) -> vector<2xf32> {
    %0 = amdgpu.scaled_ext_packed %arg0[0], %arg1 : vector<1xf8E5M2> to vector<2xf32>
    return %0 : vector<2xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<1xf8E5M2>, f32) -> vector<2xf32>, sym_name = "scaled_ext_one_f8e5m2_f32"}> ({
  ^bb0(%arg0: vector<1xf8E5M2>, %arg1: f32):
    %0 = "amdgpu.scaled_ext_packed"(%arg0, %arg1) <{index = 0 : i32}> : (vector<1xf8E5M2>, f32) -> vector<2xf32>
    "func.return"(%0) : (vector<2xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
