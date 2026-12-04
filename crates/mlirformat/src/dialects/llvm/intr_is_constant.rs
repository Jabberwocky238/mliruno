#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Generic form only (no assembly format).
#[mlir::op(
    "llvm.intr.is.constant",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(results = [K::Integer]),
    types("res" = Tp::Int(
        Some(1),
        Some(Sign::Signless)
    ))
)]
pub struct IsConstantOp<'a> {
    #[slot(val_ty)]
    pub val: ValueId,
    pub val_ty: Type<'a>,
    #[dtype(is = i1)]
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intr_is_constant_written {
            input: r#"func.func @f(%a0: i1) {
  %r = "llvm.intr.is.constant"(%a0) : (i1) -> i1
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: i1) {
    %0 = "llvm.intr.is.constant"(%arg0) : (i1) -> i1
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i1) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: i1):
    %0 = "llvm.intr.is.constant"(%arg0) : (i1) -> i1
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
