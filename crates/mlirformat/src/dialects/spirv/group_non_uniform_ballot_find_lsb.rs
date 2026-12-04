#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GroupNonUniformBallotFindLSB`: Find the least significant bit set to 1 in Value, considering only the     bits in Value required to represent all bits of the group's invocations.     If none of the considered bits is set to 1, the resulting value is     undefined.
///
/// Result Type must be a scalar of integer type, whose Signedness operand
/// is 0.
///
/// Execution is a Scope that identifies the group of invocations affected
/// by this command. It must be Subgroup.
///
/// Value must be a vector of four components of integer type scalar, whose
/// Width operand is 32 and whose Signedness operand is 0.
///
/// Value is a set of bitfields where the first invocation is represented in
/// the lowest bit of the first vector component and the last (up to the
/// size of the group) is the higher bit number of the last bitmask needed
/// to represent all bits of the group invocations.
///
/// <!-- End of AutoGen section -->
///
/// #### Example:
///
/// ```mlir
/// %vector = ... : vector<4xi32>
/// %0 = spirv.GroupNonUniformBallotFindLSB <Subgroup> %vector : vector<4xi32>, i32
/// ```
#[mlir::op(
    "spirv.GroupNonUniformBallotFindLSB",
    format = "$execution_scope $value attr-dict `:` type($value) `,` type($result)",
    results(result),
    ods("execution_scope" = C::DialectCases(
        "spirv.scope",
        Pick::OneOf(&[
            "Workgroup",
            "Subgroup"
        ])
    )),
    kinds(operands = [K::Vector]),
    types(
        "value" = Tp::And(&[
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
                    Some(8),
                    Some(Sign::Signless)
                ),
                Tp::Int(
                    Some(8),
                    Some(Sign::Unsigned)
                ),
                Tp::Int(
                    Some(16),
                    Some(Sign::Signless)
                ),
                Tp::Int(
                    Some(16),
                    Some(Sign::Unsigned)
                ),
                Tp::Int(
                    Some(32),
                    Some(Sign::Signless)
                ),
                Tp::Int(
                    Some(32),
                    Some(Sign::Unsigned)
                ),
                Tp::Int(
                    Some(64),
                    Some(Sign::Signless)
                ),
                Tp::Int(
                    Some(64),
                    Some(Sign::Unsigned)
                )
            ])),
            Tp::NumElements(
                Cmp::Eq,
                4
            )
        ]),
        "result" = Tp::Or(&[
            Tp::Int(
                Some(8),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(8),
                Some(Sign::Unsigned)
            ),
            Tp::Int(
                Some(16),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(16),
                Some(Sign::Unsigned)
            ),
            Tp::Int(
                Some(32),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(32),
                Some(Sign::Unsigned)
            ),
            Tp::Int(
                Some(64),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(64),
                Some(Sign::Unsigned)
            )
        ])
    )
)]
pub struct GroupNonUniformBallotFindLSBOp<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    #[attr(dialect = "spirv.scope")]
    pub execution_scope: Attribute<'a>,
    pub value_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept groupnonuniformballotfindlsb_accept_0 {
            input: r#"func.func @group_non_uniform_ballot_find_lsb(%value : vector<4xi32>) -> i32 {
  %0 = spirv.GroupNonUniformBallotFindLSB <Subgroup> %value : vector<4xi32>, i32
  return %0: i32
}
"#,
            custom: r#"module {
  func.func @group_non_uniform_ballot_find_lsb(%arg0: vector<4xi32>) -> i32 {
    %0 = spirv.GroupNonUniformBallotFindLSB <Subgroup> %arg0 : vector<4xi32>, i32
    return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<4xi32>) -> i32, sym_name = "group_non_uniform_ballot_find_lsb"}> ({
  ^bb0(%arg0: vector<4xi32>):
    %0 = "spirv.GroupNonUniformBallotFindLSB"(%arg0) <{execution_scope = #spirv.scope<Subgroup>}> : (vector<4xi32>) -> i32
    "func.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify groupnonuniformballotfindlsb_reject_verify_1 {
            input: r#"func.func @group_non_uniform_ballot_find_lsb(%value : vector<4xi32>) -> i32 {
  %0 = spirv.GroupNonUniformBallotFindLSB <Device> %value : vector<4xi32>, i32
  return %0: i32
}
"#,
            error: r#"'spirv.GroupNonUniformBallotFindLSB' op failed to verify that execution_scope must be 'Workgroup' or 'Subgroup'"#,
        }
        reject_verify groupnonuniformballotfindlsb_reject_verify_2 {
            input: r#"func.func @group_non_uniform_ballot_find_lsb(%value : vector<4xi32>) -> si32 {
  %0 = spirv.GroupNonUniformBallotFindLSB <Subgroup> %value : vector<4xi32>, si32
  return %0: si32
}
"#,
            error: r#"'spirv.GroupNonUniformBallotFindLSB' op result #0 must be 8/16/32/64-bit signless/unsigned integer, but got 'si32'"#,
        }
    }
}
