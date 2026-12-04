#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Generic form only (no assembly format).
#[mlir::op(
    "llvm.intr.vector.deinterleave2",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(operands = [K::Vector])
)]
pub struct vector_deinterleave2<'a> {
    #[slot(vec_ty)]
    pub vec: ValueId,
    pub vec_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intr_vector_deinterleave2_written {
            input: r#"func.func @f(%a0: vector<4xf32>) {
  %r = "llvm.intr.vector.deinterleave2"(%a0) : (vector<4xf32>) -> vector<4xf32>
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: vector<4xf32>) {
    %0 = "llvm.intr.vector.deinterleave2"(%arg0) : (vector<4xf32>) -> vector<4xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<4xf32>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: vector<4xf32>):
    %0 = "llvm.intr.vector.deinterleave2"(%arg0) : (vector<4xf32>) -> vector<4xf32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
