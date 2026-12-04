#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `x86.avx512.mask.compress`: Masked compress op
///
/// The mask.compress op is an AVX512 specific op that can lower to the
/// `llvm.mask.compress` instruction. Instead of `src`, a constant vector
/// vector attribute `constant_src` may be specified. If neither `src` nor
/// `constant_src` is specified, the remaining elements in the result vector are
/// set to zero.
///
/// #### From the Intel Intrinsics Guide:
///
/// Contiguously store the active integer/floating-point elements in `a` (those
/// with their respective bit set in writemask `k`) to `dst`, and pass through the
/// remaining elements from `src`.
#[mlir::op(
    "x86.avx512.mask.compress",
    format = "$k `,` $a (`,` $src^)? attr-dict `:` type($dst) (`,` type($src)^)?",
    results(dst),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        X86IntrinsicOp
    ),
    effects(),
    kinds(results = [K::Vector]),
    types(
        "k" = Tp::And(&[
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
        "a" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Or(&[
                Tp::Float(FloatKind::F32),
                Tp::Int(
                    Some(32),
                    Some(Sign::Signless)
                ),
                Tp::Float(FloatKind::F64),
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
        "src" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Or(&[
                Tp::Float(FloatKind::F32),
                Tp::Int(
                    Some(32),
                    Some(Sign::Signless)
                ),
                Tp::Float(FloatKind::F64),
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
        "dst" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Or(&[
                Tp::Float(FloatKind::F32),
                Tp::Int(
                    Some(32),
                    Some(Sign::Signless)
                ),
                Tp::Float(FloatKind::F64),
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
        ])
    ),
    matches("all of {a, dst} have same type" = Same(
        What::Type,
        &[
            "a",
            "dst"
        ]
    ))
)]
pub struct MaskCompressOp<'a> {
    #[slot(k_ty)]
    pub k: ValueId,
    #[slot(dst)]
    pub a: ValueId,
    #[slot(src_ty)]
    pub src: Vec<ValueId>,
    pub constant_src: Option<Attribute<'a>>,
    #[dtype(i1 = dst)]
    pub k_ty: Type<'a>,
    pub src_ty: Vec<Type<'a>>,
    pub dst: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept avx512_mask_compress_accept_0 {
            input: r#"func.func @entry() -> i32 {
  %i0 = arith.constant 0 : i32

  %a = arith.constant dense<[1., 0., 0., 2., 4., 3., 5., 7., 8., 1., 5., 5., 3., 1., 0., 7.]> : vector<16xf32>
  %k = arith.constant dense<[1,  0,  1,  1,  1,  0,  0,  0,  0,  0,  1,  1,  1,  1,  1,  0]> : vector<16xi1>
  %r1 = x86.avx512.mask.compress %k, %a : vector<16xf32>
  %r2 = x86.avx512.mask.compress %k, %a {constant_src = dense<5.0> : vector<16xf32>} : vector<16xf32>

  vector.print %r1 : vector<16xf32>

  vector.print %r2 : vector<16xf32>

  %src = arith.constant dense<[0., 2., 1., 8., 6., 4., 4., 3., 2., 8., 5., 6., 3., 7., 6., 9.]> : vector<16xf32>
  %r3 = x86.avx512.mask.compress %k, %a, %src : vector<16xf32>, vector<16xf32>

  vector.print %r3 : vector<16xf32>

  return %i0 : i32
}
"#,
            custom: r#"module {
  func.func @entry() -> i32 {
    %c0_i32 = arith.constant 0 : i32
    %cst = arith.constant dense<[1.000000e+00, 0.000000e+00, 0.000000e+00, 2.000000e+00, 4.000000e+00, 3.000000e+00, 5.000000e+00, 7.000000e+00, 8.000000e+00, 1.000000e+00, 5.000000e+00, 5.000000e+00, 3.000000e+00, 1.000000e+00, 0.000000e+00, 7.000000e+00]> : vector<16xf32>
    %cst_0 = arith.constant dense<[true, false, true, true, true, false, false, false, false, false, true, true, true, true, true, false]> : vector<16xi1>
    %0 = x86.avx512.mask.compress %cst_0, %cst : vector<16xf32>
    %1 = x86.avx512.mask.compress %cst_0, %cst {constant_src = dense<5.000000e+00> : vector<16xf32>} : vector<16xf32>
    vector.print %0 : vector<16xf32>
    vector.print %1 : vector<16xf32>
    %cst_1 = arith.constant dense<[0.000000e+00, 2.000000e+00, 1.000000e+00, 8.000000e+00, 6.000000e+00, 4.000000e+00, 4.000000e+00, 3.000000e+00, 2.000000e+00, 8.000000e+00, 5.000000e+00, 6.000000e+00, 3.000000e+00, 7.000000e+00, 6.000000e+00, 9.000000e+00]> : vector<16xf32>
    %2 = x86.avx512.mask.compress %cst_0, %cst, %cst_1 : vector<16xf32>, vector<16xf32>
    vector.print %2 : vector<16xf32>
    return %c0_i32 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> i32, sym_name = "entry"}> ({
    %0 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "arith.constant"() <{value = dense<[1.000000e+00, 0.000000e+00, 0.000000e+00, 2.000000e+00, 4.000000e+00, 3.000000e+00, 5.000000e+00, 7.000000e+00, 8.000000e+00, 1.000000e+00, 5.000000e+00, 5.000000e+00, 3.000000e+00, 1.000000e+00, 0.000000e+00, 7.000000e+00]> : vector<16xf32>}> : () -> vector<16xf32>
    %2 = "arith.constant"() <{value = dense<[true, false, true, true, true, false, false, false, false, false, true, true, true, true, true, false]> : vector<16xi1>}> : () -> vector<16xi1>
    %3 = "x86.avx512.mask.compress"(%2, %1) : (vector<16xi1>, vector<16xf32>) -> vector<16xf32>
    %4 = "x86.avx512.mask.compress"(%2, %1) <{constant_src = dense<5.000000e+00> : vector<16xf32>}> : (vector<16xi1>, vector<16xf32>) -> vector<16xf32>
    "vector.print"(%3) <{punctuation = #vector.punctuation<newline>}> : (vector<16xf32>) -> ()
    "vector.print"(%4) <{punctuation = #vector.punctuation<newline>}> : (vector<16xf32>) -> ()
    %5 = "arith.constant"() <{value = dense<[0.000000e+00, 2.000000e+00, 1.000000e+00, 8.000000e+00, 6.000000e+00, 4.000000e+00, 4.000000e+00, 3.000000e+00, 2.000000e+00, 8.000000e+00, 5.000000e+00, 6.000000e+00, 3.000000e+00, 7.000000e+00, 6.000000e+00, 9.000000e+00]> : vector<16xf32>}> : () -> vector<16xf32>
    %6 = "x86.avx512.mask.compress"(%2, %1, %5) : (vector<16xi1>, vector<16xf32>, vector<16xf32>) -> vector<16xf32>
    "vector.print"(%6) <{punctuation = #vector.punctuation<newline>}> : (vector<16xf32>) -> ()
    "func.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
