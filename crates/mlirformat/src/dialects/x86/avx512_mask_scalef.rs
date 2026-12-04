#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `x86.avx512.mask.scalef`: ScaleF op
///
/// The `mask.scalef` op is an AVX512 specific op that can lower to the proper
/// LLVMAVX512 operation: `llvm.mask.scalef.ps.512` or
/// `llvm.mask.scalef.pd.512` depending on the type of MLIR vectors it is
/// applied to.
///
/// #### From the Intel Intrinsics Guide:
///
/// Scale the packed floating-point elements in `a` using values from `b`, and
/// store the results in `dst` using writemask `k` (elements are copied from src
/// when the corresponding mask bit is not set).
#[mlir::op(
    "x86.avx512.mask.scalef",
    format = "$src `,` $a `,` $b `,` $k `,` $rounding attr-dict `:` type($dst)",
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
        "b" = Tp::And(&[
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
        "k" = Tp::Or(&[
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
    matches("all of {src, a, b, dst} have same type" = Same(
        What::Type,
        &[
            "src",
            "a",
            "b",
            "dst"
        ]
    ))
)]
pub struct MaskScaleFOp<'a> {
    #[slot(dst)]
    pub src: ValueId,
    #[slot(dst)]
    pub a: ValueId,
    #[slot(dst)]
    pub b: ValueId,
    #[slot(k_ty)]
    pub k: ValueId,
    #[slot(rounding_ty)]
    pub rounding: ValueId,
    #[dtype(width = dst)]
    pub k_ty: Type<'a>,
    #[dtype(is = i32)]
    pub rounding_ty: Type<'a>,
    pub dst: Type<'a>,
}
