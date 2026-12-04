#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "llvm.intr.ssa.copy",
    format = "$operand attr-dict `:` type($operand)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        SameOperandsAndResultType
    ),
    effects(),
    types("operand" = Tp::Not(&Tp::Token))
)]
pub struct SSACopyOp<'a> {
    #[slot(res)]
    pub operand: ValueId,
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intr_ssa_copy_written {
            input: r#"func.func @f(%a0: i32) {
  %r = "llvm.intr.ssa.copy"(%a0) : (i32) -> i32
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: i32) {
    %0 = llvm.intr.ssa.copy %arg0 : i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: i32):
    %0 = "llvm.intr.ssa.copy"(%arg0) : (i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
