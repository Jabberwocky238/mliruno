#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `x86.avx512.mask.rndscale`: Masked roundscale op
///
/// The mask.rndscale op is an AVX512 specific op that can lower to the proper
/// LLVMAVX512 operation: `llvm.mask.rndscale.ps.512` or
/// `llvm.mask.rndscale.pd.512` instruction depending on the type of vectors it
/// is applied to.
///
/// #### From the Intel Intrinsics Guide:
///
/// Round packed floating-point elements in `a` to the number of fraction bits
/// specified by `imm`, and store the results in `dst` using writemask `k`
/// (elements are copied from src when the corresponding mask bit is not set).
#[mlir::op(
    "x86.avx512.mask.rndscale",
    format = "$src `,` $k `,` $a `,` $imm `,` $rounding attr-dict `:` type($dst)",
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
            K::Integer,
            K::Vector,
            K::Any,
            K::Integer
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
            Tp::Elem(&Tp::Or(&[
                Tp::Float(FloatKind::F32),
                Tp::Float(FloatKind::F64)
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
        "k" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "a" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Or(&[
                Tp::Float(FloatKind::F32),
                Tp::Float(FloatKind::F64)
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
        "imm" = Tp::Or(&[
            Tp::Int(
                Some(16),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(8),
                Some(Sign::Signless)
            )
        ]),
        "rounding" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "dst" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Or(&[
                Tp::Float(FloatKind::F32),
                Tp::Float(FloatKind::F64)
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
    matches("all of {src, a, dst} have same type" = Same(
        What::Type,
        &[
            "src",
            "a",
            "dst"
        ]
    ))
)]
pub struct MaskRndScaleOp<'a> {
    #[slot(dst)]
    pub src: ValueId,
    #[slot(k_ty)]
    pub k: ValueId,
    #[slot(dst)]
    pub a: ValueId,
    #[slot(imm_ty)]
    pub imm: ValueId,
    #[slot(rounding_ty)]
    pub rounding: ValueId,
    #[dtype(is = i32)]
    pub k_ty: Type<'a>,
    #[dtype(width = dst)]
    pub imm_ty: Type<'a>,
    #[dtype(is = i32)]
    pub rounding_ty: Type<'a>,
    pub dst: Type<'a>,
}
