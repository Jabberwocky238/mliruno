#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GroupNonUniformBallot`: Result is a bitfield value combining the Predicate value from all     invocations in the group that execute the same dynamic instance of this     instruction. The bit is set to one if the corresponding invocation is     active and the Predicate for that invocation evaluated to true;     otherwise, it is set to zero.
///
/// Result Type  must be a vector of four components of integer type scalar,
/// whose Signedness operand is 0.
///
/// Result is a set of bitfields where the first invocation is represented
/// in the lowest bit of the first vector component and the last (up to the
/// size of the group) is the higher bit number of the last bitmask needed
/// to represent all bits of the group invocations.
///
/// Execution must be Workgroup or Subgroup Scope.
///
/// Predicate must be a Boolean type.
///
/// #### Example:
///
/// ```mlir
/// %0 = spirv.GroupNonUniformBallot <Subgroup> %predicate : vector<4xi32>
/// ```
#[mlir::op(
    "spirv.GroupNonUniformBallot",
    format = "$execution_scope $predicate attr-dict `:` type($result)",
    results(result),
    ods("execution_scope" = C::DialectCases(
        "spirv.scope",
        Pick::OneOf(&[
            "Workgroup",
            "Subgroup"
        ])
    )),
    kinds(
        operands = [K::Bool],
        results = [K::Vector]
    ),
    types(
        "predicate" = Tp::Int(
            Some(1),
            Some(Sign::Signless)
        ),
        "result" = Tp::And(&[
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
        ])
    )
)]
pub struct GroupNonUniformBallotOp<'a> {
    #[slot(predicate_ty)]
    pub predicate: ValueId,
    #[attr(dialect = "spirv.scope")]
    pub execution_scope: Attribute<'a>,
    #[dtype(is = i1)]
    pub predicate_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept groupnonuniformballot_accept_0 {
            input: r#"func.func @group_non_uniform_ballot(%predicate: i1) -> vector<4xi32> {
  %0 = spirv.GroupNonUniformBallot <Workgroup> %predicate : vector<4xi32>
  return %0: vector<4xi32>
}
"#,
            custom: r#"module {
  func.func @group_non_uniform_ballot(%arg0: i1) -> vector<4xi32> {
    %0 = spirv.GroupNonUniformBallot <Workgroup> %arg0 : vector<4xi32>
    return %0 : vector<4xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i1) -> vector<4xi32>, sym_name = "group_non_uniform_ballot"}> ({
  ^bb0(%arg0: i1):
    %0 = "spirv.GroupNonUniformBallot"(%arg0) <{execution_scope = #spirv.scope<Workgroup>}> : (i1) -> vector<4xi32>
    "func.return"(%0) : (vector<4xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify groupnonuniformballot_reject_verify_1 {
            input: r#"func.func @group_non_uniform_ballot(%predicate: i1) -> vector<4xi32> {
  %0 = spirv.GroupNonUniformBallot <Device> %predicate : vector<4xi32>
  return %0: vector<4xi32>
}
"#,
            error: r#"'spirv.GroupNonUniformBallot' op failed to verify that execution_scope must be 'Workgroup' or 'Subgroup'"#,
        }
        reject_verify groupnonuniformballot_reject_verify_2 {
            input: r#"func.func @group_non_uniform_ballot(%predicate: i1) -> vector<4xsi32> {
  %0 = spirv.GroupNonUniformBallot <Workgroup> %predicate : vector<4xsi32>
  return %0: vector<4xsi32>
}
"#,
            error: r#"'spirv.GroupNonUniformBallot' op result #0 must be vector of 8/16/32/64-bit signless/unsigned integer values of length 4 of ranks 1, but got 'vector<4xsi32>'"#,
        }
    }
}
