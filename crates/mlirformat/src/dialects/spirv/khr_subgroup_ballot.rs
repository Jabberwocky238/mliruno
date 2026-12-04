#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.KHR.SubgroupBallot`: See extension SPV_KHR_shader_ballot
///
/// Computes a bitfield value combining the Predicate value from all invocations
/// in the current Subgroup that execute the same dynamic instance of this
/// instruction. The bit is set to one if the corresponding invocation is active
/// and the predicate is evaluated to true; otherwise, it is set to zero.
///
/// Predicate must be a Boolean type.
///
/// Result Type must be a 4 component vector of 32 bit integer types.
///
/// Result is a set of bitfields where the first invocation is represented in bit
/// 0 of the first vector component and the last (up to SubgroupSize) is the
/// higher bit number of the last bitmask needed to represent all bits of the
/// subgroup invocations.
///
/// <!-- End of AutoGen section -->
///
/// ```text
/// subgroup-ballot-op ::= ssa-id `=` `spirv.KHR.SubgroupBallot`
///                             ssa-use `:` `vector` `<` 4 `x` `i32` `>`
/// ```
///
/// #### Example:
///
/// ```mlir
/// %0 = spirv.KHR.SubgroupBallot %predicate : vector<4xi32>
/// ```
#[mlir::op(
    "spirv.KHR.SubgroupBallot",
    format = "$predicate attr-dict `:` type($result)",
    results(result),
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
            Tp::Elem(&Tp::Int(
                Some(32),
                None
            )),
            Tp::NumElements(
                Cmp::Eq,
                4
            )
        ])
    )
)]
pub struct KHRSubgroupBallotOp<'a> {
    #[slot(predicate_ty)]
    pub predicate: ValueId,
    #[dtype(is = i1)]
    pub predicate_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept khr_subgroupballot_doc {
            input: r#"func.func @f(%predicate: i1) {
  %0 = spirv.KHR.SubgroupBallot %predicate : vector<4xi32>
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: i1) {
    %0 = spirv.KHR.SubgroupBallot %arg0 : vector<4xi32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i1) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: i1):
    %0 = "spirv.KHR.SubgroupBallot"(%arg0) : (i1) -> vector<4xi32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
