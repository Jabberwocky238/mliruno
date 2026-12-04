#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `gpu.rotate`: Rotate values within a subgroup.
///
/// The "rotate" op moves values across lanes in a subgroup (a.k.a., local
/// invocations) within the same subgroup. The `width` attribute specifies the
/// number of lanes that participate in the rotation, and must be uniform across
/// all participating lanes. Further, the first `width` lanes of the subgroup
/// must be active.
///
/// `width` must be a power of two, and `offset` must be in the range
/// `[0, width)`.
///
/// Return the `rotateResult` of the invocation whose id within the group is
/// calculated as follows:
///
/// ```mlir
/// Invocation ID = ((LaneId + offset) & (width - 1)) + (LaneId & ~(width - 1))
/// ```
///
/// Returns the `rotateResult` and `true` if the current lane id is smaller than
/// `width`, and poison value and `false` otherwise.
///
/// example:
///
/// ```mlir
/// %1, %2 = gpu.rotate %0, 1, 16 : f32
/// ```
///
/// For lane `k`, returns the value from lane `(k + cst1) % width`.
#[mlir::op(
    "gpu.rotate",
    format = "$value `,` $offset `,` $width attr-dict `:` type($value)",
    results(
        rotate_result,
        valid
    ),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(results = [
        K::Any,
        K::Integer
    ]),
    types(
        "value" = Tp::Or(&[
            Tp::Int(
                None,
                Some(Sign::Signless)
            ),
            Tp::AnyFloat,
            Tp::And(&[
                Tp::FixedVector,
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        None,
                        Some(Sign::Signless)
                    ),
                    Tp::AnyFloat
                ])),
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Rank(
                    Cmp::Eq,
                    1
                )
            ])
        ]),
        "rotateResult" = Tp::Or(&[
            Tp::Int(
                None,
                Some(Sign::Signless)
            ),
            Tp::AnyFloat,
            Tp::And(&[
                Tp::FixedVector,
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        None,
                        Some(Sign::Signless)
                    ),
                    Tp::AnyFloat
                ])),
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Rank(
                    Cmp::Eq,
                    1
                )
            ])
        ]),
        "valid" = Tp::Int(
            Some(1),
            Some(Sign::Signless)
        )
    ),
    matches("all of {value, rotateResult} have same type" = Same(
        What::Type,
        &[
            "value",
            "rotateResult"
        ]
    ))
)]
pub struct RotateOp<'a> {
    #[slot(rotate_result)]
    pub value: ValueId,
    #[attr(int = "i32")]
    pub offset: Attribute<'a>,
    #[attr(int = "i32")]
    pub width: Attribute<'a>,
    #[dtype(name = "rotateResult")]
    pub rotate_result: Type<'a>,
    #[dtype(is = i1)]
    pub valid: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept rotate_doc {
            input: r#"func.func @f(%0: f32) {
  %1, %2 = gpu.rotate %0, 1, 16 : f32
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: f32) {
    %rotateResult, %valid = gpu.rotate %arg0, 1, 16 : f32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: f32):
    %0:2 = "gpu.rotate"(%arg0) <{offset = 1 : i32, width = 16 : i32}> : (f32) -> (f32, i1)
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
