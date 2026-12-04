#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `x86.avx.dot.i8`: Dot Int8 op
///
/// The `dot` op is an AVX2-Int8 specific op that can lower to the proper
/// LLVMAVX2-INT8 operation `llvm.vpdpbssd` depending on the width of MLIR
/// vectors it is applied to.
///
/// #### From the Intel Intrinsics Guide:
///
/// Multiply groups of 4 adjacent pairs of signed 8-bit integers in `a` with
/// corresponding signed 8-bit integers in `b`, producing 4 intermediate signed 16-bit
/// results. Sum these 4 results with the corresponding 32-bit integer in `w`, and
/// store the packed 32-bit results in `dst`.
///
/// Example:
/// ```mlir
/// %dst = x86.avx.dot.i8 %w, %a, %b : vector<32xi8> -> vector<8xi32>
/// ```
#[mlir::op(
    "x86.avx.dot.i8",
    format = "$w `,` $a `,` $b attr-dict `:` type($a) `->` type($w)",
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
        "w" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Int(
                Some(32),
                Some(Sign::Signless)
            )),
            Tp::Or(&[
                Tp::NumElements(
                    Cmp::Eq,
                    4
                ),
                Tp::NumElements(
                    Cmp::Eq,
                    8
                )
            ])
        ]),
        "a" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Int(
                Some(8),
                Some(Sign::Signless)
            )),
            Tp::Or(&[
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
            Tp::Elem(&Tp::Int(
                Some(8),
                Some(Sign::Signless)
            )),
            Tp::Or(&[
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
            Tp::Elem(&Tp::Int(
                Some(32),
                Some(Sign::Signless)
            )),
            Tp::Or(&[
                Tp::NumElements(
                    Cmp::Eq,
                    4
                ),
                Tp::NumElements(
                    Cmp::Eq,
                    8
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
        "all of {w, dst} have same type" = Same(
            What::Type,
            &[
                "w",
                "dst"
            ]
        )
    )
)]
pub struct DotInt8Op<'a> {
    #[slot(dst)]
    pub w: ValueId,
    #[slot(a_ty)]
    pub a: ValueId,
    #[slot(a_ty)]
    pub b: ValueId,
    pub a_ty: Type<'a>,
    pub dst: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept avx_dot_i8_doc {
            input: r#"func.func @f(%w: vector<8xi32>, %a: vector<32xi8>, %b: vector<32xi8>) {
  %dst = x86.avx.dot.i8 %w, %a, %b : vector<32xi8> -> vector<8xi32>
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: vector<8xi32>, %arg1: vector<32xi8>, %arg2: vector<32xi8>) {
    %0 = x86.avx.dot.i8 %arg0, %arg1, %arg2 : vector<32xi8> -> vector<8xi32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<8xi32>, vector<32xi8>, vector<32xi8>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: vector<8xi32>, %arg1: vector<32xi8>, %arg2: vector<32xi8>):
    %0 = "x86.avx.dot.i8"(%arg0, %arg1, %arg2) : (vector<8xi32>, vector<32xi8>, vector<32xi8>) -> vector<8xi32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
