#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "llvm.intr.bitreverse",
    format = "`(` $in `)` attr-dict `:` functional-type($in, $res)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        SameOperandsAndResultType
    ),
    effects(),
    types("in" = Tp::Or(&[
        Tp::Int(
            None,
            Some(Sign::Signless)
        ),
        Tp::Elem(&Tp::Int(
            None,
            Some(Sign::Signless)
        ))
    ]))
)]
pub struct BitReverseOp<'a> {
    #[slot(res, name = "in")]
    pub in_: ValueId,
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intr_bitreverse_written {
            input: r#"func.func @f(%a0: i32) {
  %r = "llvm.intr.bitreverse"(%a0) : (i32) -> i32
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: i32) {
    %0 = llvm.intr.bitreverse(%arg0) : (i32) -> i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: i32):
    %0 = "llvm.intr.bitreverse"(%arg0) : (i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
