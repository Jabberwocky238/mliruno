#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `x86.avx512.cvt.packed.f32_to_bf16`: Convert packed F32 to packed BF16 Data.
///
/// The `convert_f32_to_bf16` op is an AVX512-BF16 specific op that can lower
/// to the proper LLVMAVX512BF16 operation `llvm.cvtneps2bf16` depending on
/// the width of MLIR vectors it is applied to.
///
/// #### From the Intel Intrinsics Guide:
///
/// Convert packed single-precision (32-bit) floating-point elements in `a` to
/// packed BF16 (16-bit) floating-point elements, and store the results in `dst`.
///
/// Example:
/// ```mlir
/// %dst = x86.avx512.cvt.packed.f32_to_bf16 %a : vector<8xf32> -> vector<8xbf16>
/// ```
#[mlir::op(
    "x86.avx512.cvt.packed.f32_to_bf16",
    format = "$a attr-dict `:` type($a) `->` type($dst)",
    results(dst),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        X86IntrinsicOp
    ),
    effects(),
    kinds(
        operands = [K::Vector],
        results = [K::Vector]
    ),
    types(
        "a" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Float(FloatKind::F32)),
            Tp::Or(&[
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
        "dst" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Float(FloatKind::BF16)),
            Tp::Or(&[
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
    )
)]
pub struct CvtPackedF32ToBF16Op<'a> {
    #[slot(a_ty)]
    pub a: ValueId,
    pub a_ty: Type<'a>,
    pub dst: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept avx512_cvt_packed_f32_to_bf16_accept_0 {
            input: r#"func.func @avx512bf16_cvt_packed_f32_to_bf16_256(
    %a: vector<8xf32>) -> vector<8xbf16> {
  %0 = x86.avx512.cvt.packed.f32_to_bf16 %a : vector<8xf32> -> vector<8xbf16>
  return %0 : vector<8xbf16>
}

func.func @avx512bf16_cvt_packed_f32_to_bf16_512(
    %a: vector<16xf32>) -> vector<16xbf16> {
  %0 = x86.avx512.cvt.packed.f32_to_bf16 %a : vector<16xf32> -> vector<16xbf16>
  return %0 : vector<16xbf16>
}
"#,
            custom: r#"module {
  func.func @avx512bf16_cvt_packed_f32_to_bf16_256(%arg0: vector<8xf32>) -> vector<8xbf16> {
    %0 = x86.avx512.cvt.packed.f32_to_bf16 %arg0 : vector<8xf32> -> vector<8xbf16>
    return %0 : vector<8xbf16>
  }
  func.func @avx512bf16_cvt_packed_f32_to_bf16_512(%arg0: vector<16xf32>) -> vector<16xbf16> {
    %0 = x86.avx512.cvt.packed.f32_to_bf16 %arg0 : vector<16xf32> -> vector<16xbf16>
    return %0 : vector<16xbf16>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<8xf32>) -> vector<8xbf16>, sym_name = "avx512bf16_cvt_packed_f32_to_bf16_256"}> ({
  ^bb0(%arg1: vector<8xf32>):
    %1 = "x86.avx512.cvt.packed.f32_to_bf16"(%arg1) : (vector<8xf32>) -> vector<8xbf16>
    "func.return"(%1) : (vector<8xbf16>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<16xf32>) -> vector<16xbf16>, sym_name = "avx512bf16_cvt_packed_f32_to_bf16_512"}> ({
  ^bb0(%arg0: vector<16xf32>):
    %0 = "x86.avx512.cvt.packed.f32_to_bf16"(%arg0) : (vector<16xf32>) -> vector<16xbf16>
    "func.return"(%0) : (vector<16xbf16>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
