#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `amdgpu.ext_packed_fp8`: Extend a fp8 value to a float or a vector of packed fp8 values to two floats
///
/// Extend one or two 8-bit floats in `source[index]` to a 32-bit float or
/// two floats and return them.
///
/// This rather unusual signature arises from the fact that AMD GPUs cannot
/// easily work with sub 32-bit quantities, so the compiler intrinsics for
/// extending 8-bit floats (which are, currently, the only way to work with
/// this operation) take packed vectors of 4 such floats.
///
/// If the passed-in vector has fewer than four elements, or the input is scalar,
/// the remaining values in the <4 x i8> will be filled with
/// undefined values as needed.
#[mlir::op(
    "amdgpu.ext_packed_fp8",
    format = "attr-dict $source `[` $index `]` `:` type($source) `to` type($res)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    types(
        "source" = Tp::Or(&[
            Tp::Float(FloatKind::F8E5M2FNUZ),
            Tp::Float(FloatKind::F8E4M3FNUZ),
            Tp::Float(FloatKind::F8E5M2),
            Tp::Float(FloatKind::F8E4M3FN),
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Elem(&Tp::Or(&[
                    Tp::Float(FloatKind::F8E5M2FNUZ),
                    Tp::Float(FloatKind::F8E4M3FNUZ),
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
            ])
        ]),
        "res" = Tp::Or(&[
            Tp::Float(FloatKind::F32),
            Tp::And(&[
                Tp::FixedVector,
                Tp::Elem(&Tp::Float(FloatKind::F32)),
                Tp::NumElements(
                    Cmp::Eq,
                    2
                )
            ])
        ])
    )
)]
pub struct ExtPackedFp8Op<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    #[attr(int = "i32")]
    pub index: Attribute<'a>,
    pub source_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept ext_packed_fp8_upstream {
            input: r#"func.func @ext_scalar(%v: f8E5M2) -> f32 {
  %ret = amdgpu.ext_packed_fp8 %v[0] : f8E5M2 to f32
  func.return %ret : f32
}
"#,
            custom: r#"module {
  func.func @ext_scalar(%arg0: f8E5M2) -> f32 {
    %0 = amdgpu.ext_packed_fp8 %arg0[0] : f8E5M2 to f32
    return %0 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f8E5M2) -> f32, sym_name = "ext_scalar"}> ({
  ^bb0(%arg0: f8E5M2):
    %0 = "amdgpu.ext_packed_fp8"(%arg0) <{index = 0 : i32}> : (f8E5M2) -> f32
    "func.return"(%0) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
