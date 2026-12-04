#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `x86.avx512.vp2intersect`: Vp2Intersect op
///
/// The `vp2intersect` op is an AVX512 specific op that can lower to the proper
/// LLVMAVX512 operation: `llvm.vp2intersect.d.512` or
/// `llvm.vp2intersect.q.512` depending on the type of MLIR vectors it is
/// applied to.
///
/// #### From the Intel Intrinsics Guide:
///
/// Compute intersection of packed integer vectors `a` and `b`, and store
/// indication of match in the corresponding bit of two mask registers
/// specified by `k1` and `k2`. A match in corresponding elements of `a` and
/// `b` is indicated by a set bit in the corresponding bit of the mask
/// registers.
#[mlir::op(
    "x86.avx512.vp2intersect",
    format = "$a `,` $b attr-dict `:` type($a)",
    results(
        k1,
        k2
    ),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        X86IntrinsicOp
    ),
    effects(),
    kinds(
        operands = [
            K::Vector,
            K::Vector
        ],
        results = [
            K::Vector,
            K::Vector
        ]
    ),
    types(
        "a" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Or(&[
                Tp::Int(
                    Some(32),
                    Some(Sign::Signless)
                ),
                Tp::Int(
                    Some(64),
                    Some(Sign::Signless)
                )
            ])),
            Tp::Or(&[
                Tp::NumElements(
                    Cmp::Eq,
                    16
                ),
                Tp::NumElements(
                    Cmp::Eq,
                    8
                )
            ])
        ]),
        "b" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Or(&[
                Tp::Int(
                    Some(32),
                    Some(Sign::Signless)
                ),
                Tp::Int(
                    Some(64),
                    Some(Sign::Signless)
                )
            ])),
            Tp::Or(&[
                Tp::NumElements(
                    Cmp::Eq,
                    16
                ),
                Tp::NumElements(
                    Cmp::Eq,
                    8
                )
            ])
        ]),
        "k1" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Int(
                Some(1),
                Some(Sign::Signless)
            )),
            Tp::Or(&[
                Tp::NumElements(
                    Cmp::Eq,
                    16
                ),
                Tp::NumElements(
                    Cmp::Eq,
                    8
                )
            ])
        ]),
        "k2" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Int(
                Some(1),
                Some(Sign::Signless)
            )),
            Tp::Or(&[
                Tp::NumElements(
                    Cmp::Eq,
                    16
                ),
                Tp::NumElements(
                    Cmp::Eq,
                    8
                )
            ])
        ])
    ),
    matches("all of {a, b} have same type" = Same(
        What::Type,
        &[
            "a",
            "b"
        ]
    ))
)]
pub struct Vp2IntersectOp<'a> {
    #[slot(a_ty)]
    pub a: ValueId,
    #[slot(a_ty)]
    pub b: ValueId,
    pub a_ty: Type<'a>,
    #[dtype(i1 = a_ty)]
    pub k1: Type<'a>,
    #[dtype(i1 = a_ty)]
    pub k2: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept avx512_vp2intersect_upstream {
            input: r#"func.func @entry() -> i32 {
  %i0 = arith.constant 0 : i32
  %i1 = arith.constant 1: i32
  %i2 = arith.constant 2: i32
  %i3 = arith.constant 7: i32
  %i4 = arith.constant 12: i32
  %i5 = arith.constant -10: i32
  %i6 = arith.constant -219: i32

  %v0 = vector.broadcast %i1 : i32 to vector<16xi32>
  %v1 = vector.insert %i2, %v0[1] : i32 into vector<16xi32>
  %v2 = vector.insert %i3, %v1[4] : i32 into vector<16xi32>
  %v3 = vector.insert %i4, %v2[6] : i32 into vector<16xi32>
  %v4 = vector.insert %i5, %v3[7] : i32 into vector<16xi32>
  %v5 = vector.insert %i0, %v4[10] : i32 into vector<16xi32>
  %v6 = vector.insert %i0, %v5[12] : i32 into vector<16xi32>
  %v7 = vector.insert %i3, %v6[13] : i32 into vector<16xi32>
  %v8 = vector.insert %i3, %v7[14] : i32 into vector<16xi32>
  %v9 = vector.insert %i0, %v8[15] : i32 into vector<16xi32>
  vector.print %v9 : vector<16xi32>

  %w0 = vector.broadcast %i1 : i32 to vector<16xi32>
  %w1 = vector.insert %i2, %w0[4] : i32 into vector<16xi32>
  %w2 = vector.insert %i6, %w1[7] : i32 into vector<16xi32>
  %w3 = vector.insert %i4, %w2[8] : i32 into vector<16xi32>
  %w4 = vector.insert %i4, %w3[9] : i32 into vector<16xi32>
  %w5 = vector.insert %i4, %w4[10] : i32 into vector<16xi32>
  %w6 = vector.insert %i0, %w5[11] : i32 into vector<16xi32>
  %w7 = vector.insert %i0, %w6[12] : i32 into vector<16xi32>
  %w8 = vector.insert %i0, %w7[13] : i32 into vector<16xi32>
  %w9 = vector.insert %i0, %w8[15] : i32 into vector<16xi32>
  vector.print %w9 : vector<16xi32>

  %k1, %k2 = x86.avx512.vp2intersect %v9, %w9 : vector<16xi32>

  vector.print %k1 : vector<16xi1>

  vector.print %k2 : vector<16xi1>

  return %i0 : i32
}
"#,
            custom: r#"module {
  func.func @entry() -> i32 {
    %c0_i32 = arith.constant 0 : i32
    %c1_i32 = arith.constant 1 : i32
    %c2_i32 = arith.constant 2 : i32
    %c7_i32 = arith.constant 7 : i32
    %c12_i32 = arith.constant 12 : i32
    %c-10_i32 = arith.constant -10 : i32
    %c-219_i32 = arith.constant -219 : i32
    %0 = vector.broadcast %c1_i32 : i32 to vector<16xi32>
    %1 = vector.insert %c2_i32, %0 [1] : i32 into vector<16xi32>
    %2 = vector.insert %c7_i32, %1 [4] : i32 into vector<16xi32>
    %3 = vector.insert %c12_i32, %2 [6] : i32 into vector<16xi32>
    %4 = vector.insert %c-10_i32, %3 [7] : i32 into vector<16xi32>
    %5 = vector.insert %c0_i32, %4 [10] : i32 into vector<16xi32>
    %6 = vector.insert %c0_i32, %5 [12] : i32 into vector<16xi32>
    %7 = vector.insert %c7_i32, %6 [13] : i32 into vector<16xi32>
    %8 = vector.insert %c7_i32, %7 [14] : i32 into vector<16xi32>
    %9 = vector.insert %c0_i32, %8 [15] : i32 into vector<16xi32>
    vector.print %9 : vector<16xi32>
    %10 = vector.broadcast %c1_i32 : i32 to vector<16xi32>
    %11 = vector.insert %c2_i32, %10 [4] : i32 into vector<16xi32>
    %12 = vector.insert %c-219_i32, %11 [7] : i32 into vector<16xi32>
    %13 = vector.insert %c12_i32, %12 [8] : i32 into vector<16xi32>
    %14 = vector.insert %c12_i32, %13 [9] : i32 into vector<16xi32>
    %15 = vector.insert %c12_i32, %14 [10] : i32 into vector<16xi32>
    %16 = vector.insert %c0_i32, %15 [11] : i32 into vector<16xi32>
    %17 = vector.insert %c0_i32, %16 [12] : i32 into vector<16xi32>
    %18 = vector.insert %c0_i32, %17 [13] : i32 into vector<16xi32>
    %19 = vector.insert %c0_i32, %18 [15] : i32 into vector<16xi32>
    vector.print %19 : vector<16xi32>
    %k1, %k2 = x86.avx512.vp2intersect %9, %19 : vector<16xi32>
    vector.print %k1 : vector<16xi1>
    vector.print %k2 : vector<16xi1>
    return %c0_i32 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> i32, sym_name = "entry"}> ({
    %0 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "arith.constant"() <{value = 1 : i32}> : () -> i32
    %2 = "arith.constant"() <{value = 2 : i32}> : () -> i32
    %3 = "arith.constant"() <{value = 7 : i32}> : () -> i32
    %4 = "arith.constant"() <{value = 12 : i32}> : () -> i32
    %5 = "arith.constant"() <{value = -10 : i32}> : () -> i32
    %6 = "arith.constant"() <{value = -219 : i32}> : () -> i32
    %7 = "vector.broadcast"(%1) : (i32) -> vector<16xi32>
    %8 = "vector.insert"(%2, %7) <{static_position = array<i64: 1>}> : (i32, vector<16xi32>) -> vector<16xi32>
    %9 = "vector.insert"(%3, %8) <{static_position = array<i64: 4>}> : (i32, vector<16xi32>) -> vector<16xi32>
    %10 = "vector.insert"(%4, %9) <{static_position = array<i64: 6>}> : (i32, vector<16xi32>) -> vector<16xi32>
    %11 = "vector.insert"(%5, %10) <{static_position = array<i64: 7>}> : (i32, vector<16xi32>) -> vector<16xi32>
    %12 = "vector.insert"(%0, %11) <{static_position = array<i64: 10>}> : (i32, vector<16xi32>) -> vector<16xi32>
    %13 = "vector.insert"(%0, %12) <{static_position = array<i64: 12>}> : (i32, vector<16xi32>) -> vector<16xi32>
    %14 = "vector.insert"(%3, %13) <{static_position = array<i64: 13>}> : (i32, vector<16xi32>) -> vector<16xi32>
    %15 = "vector.insert"(%3, %14) <{static_position = array<i64: 14>}> : (i32, vector<16xi32>) -> vector<16xi32>
    %16 = "vector.insert"(%0, %15) <{static_position = array<i64: 15>}> : (i32, vector<16xi32>) -> vector<16xi32>
    "vector.print"(%16) <{punctuation = #vector.punctuation<newline>}> : (vector<16xi32>) -> ()
    %17 = "vector.broadcast"(%1) : (i32) -> vector<16xi32>
    %18 = "vector.insert"(%2, %17) <{static_position = array<i64: 4>}> : (i32, vector<16xi32>) -> vector<16xi32>
    %19 = "vector.insert"(%6, %18) <{static_position = array<i64: 7>}> : (i32, vector<16xi32>) -> vector<16xi32>
    %20 = "vector.insert"(%4, %19) <{static_position = array<i64: 8>}> : (i32, vector<16xi32>) -> vector<16xi32>
    %21 = "vector.insert"(%4, %20) <{static_position = array<i64: 9>}> : (i32, vector<16xi32>) -> vector<16xi32>
    %22 = "vector.insert"(%4, %21) <{static_position = array<i64: 10>}> : (i32, vector<16xi32>) -> vector<16xi32>
    %23 = "vector.insert"(%0, %22) <{static_position = array<i64: 11>}> : (i32, vector<16xi32>) -> vector<16xi32>
    %24 = "vector.insert"(%0, %23) <{static_position = array<i64: 12>}> : (i32, vector<16xi32>) -> vector<16xi32>
    %25 = "vector.insert"(%0, %24) <{static_position = array<i64: 13>}> : (i32, vector<16xi32>) -> vector<16xi32>
    %26 = "vector.insert"(%0, %25) <{static_position = array<i64: 15>}> : (i32, vector<16xi32>) -> vector<16xi32>
    "vector.print"(%26) <{punctuation = #vector.punctuation<newline>}> : (vector<16xi32>) -> ()
    %27:2 = "x86.avx512.vp2intersect"(%16, %26) : (vector<16xi32>, vector<16xi32>) -> (vector<16xi1>, vector<16xi1>)
    "vector.print"(%27#0) <{punctuation = #vector.punctuation<newline>}> : (vector<16xi1>) -> ()
    "vector.print"(%27#1) <{punctuation = #vector.punctuation<newline>}> : (vector<16xi1>) -> ()
    "func.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
