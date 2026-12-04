#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `x86.avx512.dot`: Dot BF16 op
///
/// The `dot` op is an AVX512-BF16 specific op that can lower to the proper
/// LLVMAVX512BF16 operation `llvm.dpbf16ps` depending on the width of MLIR
/// vectors it is applied to.
///
/// #### From the Intel Intrinsics Guide:
///
/// Compute dot-product of BF16 (16-bit) floating-point pairs in `a` and `b`,
/// accumulating the intermediate single-precision (32-bit) floating-point
/// elements with elements in `src`, and store the results in `dst`.
///
/// Example:
/// ```mlir
/// %dst = x86.avx512.dot %src, %a, %b : vector<32xbf16> -> vector<16xf32>
/// ```
#[mlir::op(
    "x86.avx512.dot",
    format = "$src `,` $a `,` $b attr-dict `:` type($a) `->` type($src)",
    results(dst),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        X86IntrinsicOp
    ),
    effects(),
    kinds(
        operands = [
            K::Vector,
            K::Vector,
            K::Vector
        ],
        results = [K::Vector]
    ),
    types(
        "src" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Float(FloatKind::F32)),
            Tp::Or(&[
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
        "a" = Tp::And(&[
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
                ),
                Tp::NumElements(
                    Cmp::Eq,
                    32
                )
            ])
        ]),
        "b" = Tp::And(&[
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
                ),
                Tp::NumElements(
                    Cmp::Eq,
                    32
                )
            ])
        ]),
        "dst" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Float(FloatKind::F32)),
            Tp::Or(&[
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
    matches(
        "all of {a, b} have same type" = Same(
            What::Type,
            &[
                "a",
                "b"
            ]
        ),
        "all of {src, dst} have same type" = Same(
            What::Type,
            &[
                "src",
                "dst"
            ]
        )
    )
)]
pub struct DotBF16Op<'a> {
    #[slot(dst)]
    pub src: ValueId,
    #[slot(a_ty)]
    pub a: ValueId,
    #[slot(a_ty)]
    pub b: ValueId,
    pub a_ty: Type<'a>,
    pub dst: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept avx512_dot_accept_0 {
            input: r#"func.func @avx512bf16_dot_128(%src: vector<4xf32>, %a: vector<8xbf16>,
    %b: vector<8xbf16>) -> vector<4xf32> {
  %0 = x86.avx512.dot %src, %a, %b : vector<8xbf16> -> vector<4xf32>
  return %0 : vector<4xf32>
}

func.func @avx512bf16_dot_256(%src: vector<8xf32>, %a: vector<16xbf16>,
    %b: vector<16xbf16>) -> vector<8xf32> {
  %0 = x86.avx512.dot %src, %a, %b : vector<16xbf16> -> vector<8xf32>
  return %0 : vector<8xf32>
}

func.func @avx512bf16_dot_512(%src: vector<16xf32>, %a: vector<32xbf16>,
    %b: vector<32xbf16>) -> vector<16xf32> {
  %0 = x86.avx512.dot %src, %a, %b : vector<32xbf16> -> vector<16xf32>
  return %0 : vector<16xf32>
}
"#,
            custom: r#"module {
  func.func @avx512bf16_dot_128(%arg0: vector<4xf32>, %arg1: vector<8xbf16>, %arg2: vector<8xbf16>) -> vector<4xf32> {
    %0 = x86.avx512.dot %arg0, %arg1, %arg2 : vector<8xbf16> -> vector<4xf32>
    return %0 : vector<4xf32>
  }
  func.func @avx512bf16_dot_256(%arg0: vector<8xf32>, %arg1: vector<16xbf16>, %arg2: vector<16xbf16>) -> vector<8xf32> {
    %0 = x86.avx512.dot %arg0, %arg1, %arg2 : vector<16xbf16> -> vector<8xf32>
    return %0 : vector<8xf32>
  }
  func.func @avx512bf16_dot_512(%arg0: vector<16xf32>, %arg1: vector<32xbf16>, %arg2: vector<32xbf16>) -> vector<16xf32> {
    %0 = x86.avx512.dot %arg0, %arg1, %arg2 : vector<32xbf16> -> vector<16xf32>
    return %0 : vector<16xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<4xf32>, vector<8xbf16>, vector<8xbf16>) -> vector<4xf32>, sym_name = "avx512bf16_dot_128"}> ({
  ^bb0(%arg6: vector<4xf32>, %arg7: vector<8xbf16>, %arg8: vector<8xbf16>):
    %2 = "x86.avx512.dot"(%arg6, %arg7, %arg8) : (vector<4xf32>, vector<8xbf16>, vector<8xbf16>) -> vector<4xf32>
    "func.return"(%2) : (vector<4xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<8xf32>, vector<16xbf16>, vector<16xbf16>) -> vector<8xf32>, sym_name = "avx512bf16_dot_256"}> ({
  ^bb0(%arg3: vector<8xf32>, %arg4: vector<16xbf16>, %arg5: vector<16xbf16>):
    %1 = "x86.avx512.dot"(%arg3, %arg4, %arg5) : (vector<8xf32>, vector<16xbf16>, vector<16xbf16>) -> vector<8xf32>
    "func.return"(%1) : (vector<8xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<16xf32>, vector<32xbf16>, vector<32xbf16>) -> vector<16xf32>, sym_name = "avx512bf16_dot_512"}> ({
  ^bb0(%arg0: vector<16xf32>, %arg1: vector<32xbf16>, %arg2: vector<32xbf16>):
    %0 = "x86.avx512.dot"(%arg0, %arg1, %arg2) : (vector<16xf32>, vector<32xbf16>, vector<32xbf16>) -> vector<16xf32>
    "func.return"(%0) : (vector<16xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
