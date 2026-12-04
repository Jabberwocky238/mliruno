#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GroupNonUniformBallotBitCount`: Result is the number of bits that are set to 1 in Value, considering     only the bits in Value required to represent all bits of the scope     restricted tangle.
///
/// Result Type must be a scalar of integer type, whose Signedness operand
/// is 0.
///
/// Execution is the scope defining the scope restricted tangle affected by
/// this command. It must be Subgroup.
///
/// The identity I for Operation is 0.
///
/// Value must be a vector of four components of integer type scalar, whose
/// Width operand is 32 and whose Signedness operand is 0.
///
/// Value is a set of bitfields where the first invocation is represented in
/// the lowest bit of the first vector component and the last (up to the
/// size of the scope) is the higher bit number of the last bitmask needed
/// to represent all bits of the invocations in the scope restricted tangle.
///
/// An invocation will not execute a dynamic instance of this instruction
/// (X') until all invocations in its scope restricted tangle have executed
/// all dynamic instances that are program-ordered before X'.
///
/// <!-- End of AutoGen section -->
///
/// #### Example:
///
/// ```mlir
/// %count = spirv.GroupNonUniformBallotBitCount <Subgroup> <Reduce> %val : vector<4xi32> -> i32
/// ```
#[mlir::op(
    "spirv.GroupNonUniformBallotBitCount",
    format = "$execution_scope $group_operation $value attr-dict `:` type($value) `->` type($result)",
    results(result),
    ods(
        "execution_scope" = C::DialectCases(
            "spirv.scope",
            Pick::OneOf(&["Subgroup"])
        ),
        "group_operation" = C::DialectCases(
            "spirv.group_operation",
            Pick::OneOf(&[
                "Reduce",
                "InclusiveScan",
                "ExclusiveScan",
                "ClusteredReduce",
                "PartitionedReduceNV",
                "PartitionedInclusiveScanNV",
                "PartitionedExclusiveScanNV"
            ])
        )
    ),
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
                    Some(32),
                    Some(Sign::Signless)
                ),
                Tp::Int(
                    Some(32),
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
pub struct GroupNonUniformBallotBitCountOp<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    #[attr(dialect = "spirv.scope")]
    pub execution_scope: Attribute<'a>,
    #[attr(dialect = "spirv.group_operation")]
    pub group_operation: Attribute<'a>,
    pub value_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept groupnonuniformballotbitcount_accept_0 {
            input: r#"func.func @group_non_uniform_ballot_bit_count(%value: vector<4xi32>) -> i32 {
  %0 = spirv.GroupNonUniformBallotBitCount <Subgroup> <Reduce> %value : vector<4xi32> -> i32
  return %0: i32
}
"#,
            custom: r#"module {
  func.func @group_non_uniform_ballot_bit_count(%arg0: vector<4xi32>) -> i32 {
    %0 = spirv.GroupNonUniformBallotBitCount <Subgroup> <Reduce> %arg0 : vector<4xi32> -> i32
    return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<4xi32>) -> i32, sym_name = "group_non_uniform_ballot_bit_count"}> ({
  ^bb0(%arg0: vector<4xi32>):
    %0 = "spirv.GroupNonUniformBallotBitCount"(%arg0) <{execution_scope = #spirv.scope<Subgroup>, group_operation = #spirv.group_operation<Reduce>}> : (vector<4xi32>) -> i32
    "func.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept groupnonuniformballotbitcount_accept_1 {
            input: r#"spirv.module Logical GLSL450 requires #spirv.vce<v1.3, [Shader, GroupNonUniformBallot, Linkage], []> {
  spirv.func @group_non_uniform_ballot_bit_count(%value: vector<4xi32>) -> i32 "None" {
    %0 = spirv.GroupNonUniformBallotBitCount <Subgroup> <Reduce> %value : vector<4xi32> -> i32
    spirv.ReturnValue %0 : i32
  }
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 requires #spirv.vce<v1.3, [Shader, GroupNonUniformBallot, Linkage], []> {
    spirv.func @group_non_uniform_ballot_bit_count(%arg0: vector<4xi32>) -> i32 "None" {
      %0 = spirv.GroupNonUniformBallotBitCount <Subgroup> <Reduce> %arg0 : vector<4xi32> -> i32
      spirv.ReturnValue %0 : i32
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>, vce_triple = #spirv.vce<v1.3, [Shader, GroupNonUniformBallot, Linkage], []>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<4xi32>) -> i32, sym_name = "group_non_uniform_ballot_bit_count"}> ({
    ^bb0(%arg0: vector<4xi32>):
      %0 = "spirv.GroupNonUniformBallotBitCount"(%arg0) <{execution_scope = #spirv.scope<Subgroup>, group_operation = #spirv.group_operation<Reduce>}> : (vector<4xi32>) -> i32
      "spirv.ReturnValue"(%0) : (i32) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify groupnonuniformballotbitcount_reject_verify_2 {
            input: r#"func.func @group_non_uniform_ballot_bit_count_wrong_scope(%value: vector<4xi32>) -> i32 {
  %0 = spirv.GroupNonUniformBallotBitCount <Workgroup> <Reduce> %value : vector<4xi32> -> i32
  return %0: i32
}
"#,
            error: r#"'spirv.GroupNonUniformBallotBitCount' op failed to verify that execution_scope must be 'Subgroup'"#,
        }
        reject_verify groupnonuniformballotbitcount_reject_verify_3 {
            input: r#"func.func @group_non_uniform_ballot_bit_count_value_sign(%value: vector<4xsi32>) -> i32 {
  %0 = spirv.GroupNonUniformBallotBitCount <Subgroup> <InclusiveScan> %value : vector<4xsi32> -> i32
  return %0: i32
}
"#,
            error: r#"'spirv.GroupNonUniformBallotBitCount' op operand #0 must be vector of 32-bit signless/unsigned integer values of length 4 of ranks 1, but got 'vector<4xsi32>'"#,
        }
    }
}
