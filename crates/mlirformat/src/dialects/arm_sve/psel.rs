#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `arm_sve.psel`: Predicate select
///
/// This operation returns the input predicate `p1` or an all-false predicate
/// based on the bit at `p2[index]`. Informally, the semantics are:
/// ```text
/// if p2[index % num_elements(p2)] == 1:
///   return p1 : type(p1)
/// return all-false : type(p1)
/// ```
///
/// Example:
/// ```mlir
/// // Note: p1 and p2 can have different sizes.
/// %pd = arm_sve.psel %p1, %p2[%index] : vector<[4]xi1>, vector<[8]xi1>
/// ```
///
/// Note: This requires SME or SVE2.1 (`+sme` or `+sve2p1` in LLVM target features).
#[mlir::op(
    "arm_sve.psel",
    format = "$p1 `,` $p2 `[` $index `]` attr-dict `:` type($p1) `,` type($p2)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(
        operands = [
            K::Vector,
            K::Vector,
            K::Index
        ],
        results = [K::Vector]
    ),
    types(
        "p1" = Tp::And(&[
            Tp::ScalableVector,
            Tp::Rank(
                Cmp::Eq,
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
                ),
                Tp::NumElements(
                    Cmp::Eq,
                    4
                ),
                Tp::NumElements(
                    Cmp::Eq,
                    2
                ),
                Tp::NumElements(
                    Cmp::Eq,
                    1
                )
            ])
        ]),
        "p2" = Tp::And(&[
            Tp::ScalableVector,
            Tp::Rank(
                Cmp::Eq,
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
                ),
                Tp::NumElements(
                    Cmp::Eq,
                    4
                ),
                Tp::NumElements(
                    Cmp::Eq,
                    2
                ),
                Tp::NumElements(
                    Cmp::Eq,
                    1
                )
            ])
        ]),
        "index" = Tp::Index,
        "result" = Tp::And(&[
            Tp::ScalableVector,
            Tp::Rank(
                Cmp::Eq,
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
                ),
                Tp::NumElements(
                    Cmp::Eq,
                    4
                ),
                Tp::NumElements(
                    Cmp::Eq,
                    2
                ),
                Tp::NumElements(
                    Cmp::Eq,
                    1
                )
            ])
        ])
    ),
    matches("all of {p1, result} have same type" = Same(
        What::Type,
        &[
            "p1",
            "result"
        ]
    ))
)]
pub struct PselOp<'a> {
    #[slot(result)]
    pub p1: ValueId,
    #[slot(p2_ty)]
    pub p2: ValueId,
    #[slot(index_ty)]
    pub index: ValueId,
    pub p2_ty: Type<'a>,
    #[dtype(is = index)]
    pub index_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept psel_accept_0 {
            input: r#"func.func @arm_sve_psel_mixed_predicate_types(%p0: vector<[8]xi1>, %p1: vector<[16]xi1>, %index: index) -> vector<[8]xi1>
{
  %0 = arm_sve.psel %p0, %p1[%index] : vector<[8]xi1>, vector<[16]xi1>
  return %0 : vector<[8]xi1>
}
"#,
            custom: r#"module {
  func.func @arm_sve_psel_mixed_predicate_types(%arg0: vector<[8]xi1>, %arg1: vector<[16]xi1>, %arg2: index) -> vector<[8]xi1> {
    %0 = arm_sve.psel %arg0, %arg1[%arg2] : vector<[8]xi1>, vector<[16]xi1>
    return %0 : vector<[8]xi1>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[8]xi1>, vector<[16]xi1>, index) -> vector<[8]xi1>, sym_name = "arm_sve_psel_mixed_predicate_types"}> ({
  ^bb0(%arg0: vector<[8]xi1>, %arg1: vector<[16]xi1>, %arg2: index):
    %0 = "arm_sve.psel"(%arg0, %arg1, %arg2) : (vector<[8]xi1>, vector<[16]xi1>, index) -> vector<[8]xi1>
    "func.return"(%0) : (vector<[8]xi1>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept psel_accept_1 {
            input: r#"func.func @arm_sve_psel_matching_predicate_types(%p0: vector<[4]xi1>, %p1: vector<[4]xi1>, %index: index) -> vector<[4]xi1>
{
  %0 = arm_sve.psel %p0, %p1[%index] : vector<[4]xi1>, vector<[4]xi1>
  return %0 : vector<[4]xi1>
}
"#,
            custom: r#"module {
  func.func @arm_sve_psel_matching_predicate_types(%arg0: vector<[4]xi1>, %arg1: vector<[4]xi1>, %arg2: index) -> vector<[4]xi1> {
    %0 = arm_sve.psel %arg0, %arg1[%arg2] : vector<[4]xi1>, vector<[4]xi1>
    return %0 : vector<[4]xi1>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[4]xi1>, vector<[4]xi1>, index) -> vector<[4]xi1>, sym_name = "arm_sve_psel_matching_predicate_types"}> ({
  ^bb0(%arg0: vector<[4]xi1>, %arg1: vector<[4]xi1>, %arg2: index):
    %0 = "arm_sve.psel"(%arg0, %arg1, %arg2) : (vector<[4]xi1>, vector<[4]xi1>, index) -> vector<[4]xi1>
    "func.return"(%0) : (vector<[4]xi1>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept psel_accept_2 {
            input: r#"func.func @arm_sve_psel(
  %p0: vector<[2]xi1>,
  %p1: vector<[4]xi1>,
  %p2: vector<[8]xi1>,
  %p3: vector<[16]xi1>,
  %index: index
) {
  %0 = arm_sve.psel %p0, %p0[%index] : vector<[2]xi1>, vector<[2]xi1>
  %1 = arm_sve.psel %p1, %p1[%index] : vector<[4]xi1>, vector<[4]xi1>
  %2 = arm_sve.psel %p2, %p2[%index] : vector<[8]xi1>, vector<[8]xi1>
  %3 = arm_sve.psel %p3, %p3[%index] : vector<[16]xi1>, vector<[16]xi1>
  %4 = arm_sve.psel %p0, %p1[%index] : vector<[2]xi1>, vector<[4]xi1>
  %5 = arm_sve.psel %p1, %p2[%index] : vector<[4]xi1>, vector<[8]xi1>
  %6 = arm_sve.psel %p2, %p3[%index] : vector<[8]xi1>, vector<[16]xi1>
  %7 = arm_sve.psel %p3, %p0[%index] : vector<[16]xi1>, vector<[2]xi1>
  return
}
"#,
            custom: r#"module {
  func.func @arm_sve_psel(%arg0: vector<[2]xi1>, %arg1: vector<[4]xi1>, %arg2: vector<[8]xi1>, %arg3: vector<[16]xi1>, %arg4: index) {
    %0 = arm_sve.psel %arg0, %arg0[%arg4] : vector<[2]xi1>, vector<[2]xi1>
    %1 = arm_sve.psel %arg1, %arg1[%arg4] : vector<[4]xi1>, vector<[4]xi1>
    %2 = arm_sve.psel %arg2, %arg2[%arg4] : vector<[8]xi1>, vector<[8]xi1>
    %3 = arm_sve.psel %arg3, %arg3[%arg4] : vector<[16]xi1>, vector<[16]xi1>
    %4 = arm_sve.psel %arg0, %arg1[%arg4] : vector<[2]xi1>, vector<[4]xi1>
    %5 = arm_sve.psel %arg1, %arg2[%arg4] : vector<[4]xi1>, vector<[8]xi1>
    %6 = arm_sve.psel %arg2, %arg3[%arg4] : vector<[8]xi1>, vector<[16]xi1>
    %7 = arm_sve.psel %arg3, %arg0[%arg4] : vector<[16]xi1>, vector<[2]xi1>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[2]xi1>, vector<[4]xi1>, vector<[8]xi1>, vector<[16]xi1>, index) -> (), sym_name = "arm_sve_psel"}> ({
  ^bb0(%arg0: vector<[2]xi1>, %arg1: vector<[4]xi1>, %arg2: vector<[8]xi1>, %arg3: vector<[16]xi1>, %arg4: index):
    %0 = "arm_sve.psel"(%arg0, %arg0, %arg4) : (vector<[2]xi1>, vector<[2]xi1>, index) -> vector<[2]xi1>
    %1 = "arm_sve.psel"(%arg1, %arg1, %arg4) : (vector<[4]xi1>, vector<[4]xi1>, index) -> vector<[4]xi1>
    %2 = "arm_sve.psel"(%arg2, %arg2, %arg4) : (vector<[8]xi1>, vector<[8]xi1>, index) -> vector<[8]xi1>
    %3 = "arm_sve.psel"(%arg3, %arg3, %arg4) : (vector<[16]xi1>, vector<[16]xi1>, index) -> vector<[16]xi1>
    %4 = "arm_sve.psel"(%arg0, %arg1, %arg4) : (vector<[2]xi1>, vector<[4]xi1>, index) -> vector<[2]xi1>
    %5 = "arm_sve.psel"(%arg1, %arg2, %arg4) : (vector<[4]xi1>, vector<[8]xi1>, index) -> vector<[4]xi1>
    %6 = "arm_sve.psel"(%arg2, %arg3, %arg4) : (vector<[8]xi1>, vector<[16]xi1>, index) -> vector<[8]xi1>
    %7 = "arm_sve.psel"(%arg3, %arg0, %arg4) : (vector<[16]xi1>, vector<[2]xi1>, index) -> vector<[16]xi1>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify psel_reject_verify_3 {
            input: r#"func.func @arm_sve_psel_bad_vector_type(%a : vector<[7]xi1>, %index: index) {
  arm_sve.psel %a, %a[%index] : vector<[7]xi1>, vector<[7]xi1>
  return
}
"#,
            error: r#"'arm_sve.psel' op operand #0 must be vector<[1]xi1>, vector<[2]xi1>, vector<[4]xi1>, vector<[8]xi1>, or vector<[16]xi1>, but got 'vector<[7]xi1>'"#,
        }
    }
}
