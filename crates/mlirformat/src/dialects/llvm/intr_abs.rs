#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Generic form only (no assembly format).
#[mlir::op(
    "llvm.intr.abs",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods("is_int_min_poison" = C::Int {
        width: 1,
        sign: Sign::Signless,
        min: None,
        cases: None
    }),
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
pub struct AbsOp<'a> {
    #[slot(in_ty, name = "in")]
    pub in_: ValueId,
    #[attr(int = "i1")]
    pub is_int_min_poison: Attribute<'a>,
    pub in_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intr_abs_written {
            input: r#"func.func @f(%a0: i32) {
  %r = "llvm.intr.abs"(%a0) <{is_int_min_poison = 0 : i1}> : (i32) -> i32
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: i32) {
    %0 = "llvm.intr.abs"(%arg0) <{is_int_min_poison = false}> : (i32) -> i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: i32):
    %0 = "llvm.intr.abs"(%arg0) <{is_int_min_poison = false}> : (i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
