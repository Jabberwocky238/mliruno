#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.EXT.ConstantCompositeReplicate`: Declare a new replicated composite constant op.
///
/// Represents a splat composite constant i.e., all elements of composite constant
/// have the same value.
///
/// #### Example:
///
/// ```mlir
/// %0 = spirv.EXT.ConstantCompositeReplicate [1 : i32] : vector<2xi32>
/// %1 = spirv.EXT.ConstantCompositeReplicate [1 : i32] : !spirv.array<2 x vector<2xi32>>
/// %2 = spirv.EXT.ConstantCompositeReplicate [dense<[1, 2]> : vector<2xi32>] : !spirv.array<2 x vector<2xi32>>
/// ```
#[mlir::op(
    "spirv.EXT.ConstantCompositeReplicate",
    format = "` ` `[` $value `]` `:` type($replicated_constant) attr-dict",
    results(replicated_constant),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    types("replicated_constant" = Tp::Or(&[
        Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Rank(
                Cmp::Eq,
                1
            ),
            Tp::Elem(&Tp::Or(&[
                Tp::Int(
                    Some(1),
                    Some(Sign::Signless)
                ),
                Tp::Int(
                    Some(8),
                    None
                ),
                Tp::Int(
                    Some(16),
                    None
                ),
                Tp::Int(
                    Some(32),
                    None
                ),
                Tp::Int(
                    Some(64),
                    None
                ),
                Tp::Float(FloatKind::F16),
                Tp::Float(FloatKind::F32),
                Tp::Float(FloatKind::F64)
            ])),
            Tp::Or(&[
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
                    8
                ),
                Tp::NumElements(
                    Cmp::Eq,
                    16
                )
            ])
        ]),
        Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Rank(
                Cmp::Eq,
                1
            ),
            Tp::Elem(&Tp::Or(&[
                Tp::Float(FloatKind::BF16),
                Tp::Float(FloatKind::F8E4M3FN),
                Tp::Float(FloatKind::F8E5M2)
            ])),
            Tp::Or(&[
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
                    8
                ),
                Tp::NumElements(
                    Cmp::Eq,
                    16
                )
            ])
        ]),
        Tp::Dialect("spirv.array"),
        Tp::Dialect("spirv.rtarray"),
        Tp::Dialect("spirv.struct"),
        Tp::Dialect("spirv.coopmatrix"),
        Tp::Dialect("spirv.matrix"),
        Tp::Dialect("spirv.arm.tensor")
    ]))
)]
pub struct EXTConstantCompositeReplicateOp<'a> {
    pub value: Attribute<'a>,
    pub replicated_constant: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        reject_verify ext_constantcompositereplicate_reject_verify_0 {
            input: r#"func.func @ccr_result_not_composite() -> () {
  %0 = spirv.EXT.ConstantCompositeReplicate [1 : i32] : i32
  return
}
"#,
            error: r#"'spirv.EXT.ConstantCompositeReplicate' op result #0 must be vector of bool or 8/16/32/64-bit integer or 16/32/64-bit float values of length 2/3/4/8/16 of ranks 1 or vector of BFloat16 or Float8E4M3 or Float8E5M2 values of length 2/3/4/8/16 of ranks 1 or any SPIR-V array type or any SPIR-V runtime array type or any SPIR-V struct type or any SPIR-V cooperative matrix type or any SPIR-V matrix type or any SPIR-V tensorArm type, but got 'i32'"#,
        }
    }
}
