#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `rocdl.ballot`: Vote across thread group
///
/// Ballot provides a bit mask containing the 1-bit predicate value from each lane.
/// The nth bit of the result contains the 1 bit contributed by the nth warp lane.
///
/// Example:
/// ```mlir
/// // Ballot across thread group.
/// %0 = rocdl.ballot %pred : i64
/// ```
#[mlir::op(
    "rocdl.ballot",
    format = "$pred attr-dict `:` type($res)",
    results(res),
    kinds(operands = [K::Integer]),
    types("pred" = Tp::Int(
        Some(1),
        Some(Sign::Signless)
    ))
)]
pub struct BallotOp<'a> {
    #[slot(pred_ty)]
    pub pred: ValueId,
    #[dtype(is = i1)]
    pub pred_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept ballot_written {
            input: r#"func.func @f(%a0: i1) {
  %r = "rocdl.ballot"(%a0) : (i1) -> i1
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: i1) {
    %0 = rocdl.ballot %arg0 : i1
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i1) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: i1):
    %0 = "rocdl.ballot"(%arg0) : (i1) -> i1
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
