#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Generic form only (no assembly format).
#[mlir::op(
    "llvm.intr.vector.reduce.smin",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        SameOperandsAndResultElementType
    ),
    effects(),
    kinds(operands = [K::Vector]),
    types("in" = Tp::Elem(&Tp::Int(
        None,
        Some(Sign::Signless)
    )))
)]
pub struct vector_reduce_smin<'a> {
    #[slot(in_ty, name = "in")]
    pub in_: ValueId,
    pub in_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intr_vector_reduce_smin_written {
            input: r#"func.func @f(%a0: vector<4xi32>) {
  %r = "llvm.intr.vector.reduce.smin"(%a0) : (vector<4xi32>) -> vector<4xi32>
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: vector<4xi32>) {
    %0 = "llvm.intr.vector.reduce.smin"(%arg0) : (vector<4xi32>) -> vector<4xi32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<4xi32>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: vector<4xi32>):
    %0 = "llvm.intr.vector.reduce.smin"(%arg0) : (vector<4xi32>) -> vector<4xi32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
