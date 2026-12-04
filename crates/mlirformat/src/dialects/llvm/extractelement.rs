#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `llvm.extractelement`: Extract an element from an LLVM vector.
#[mlir::op(
    "llvm.extractelement",
    format = "$vector `[` $position `:` type($position) `]` attr-dict `:` type($vector)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(operands = [
        K::Vector,
        K::Integer
    ]),
    types("position" = Tp::Int(
        None,
        Some(Sign::Signless)
    )),
    matches("result type matches vector element type" = With(
        "vector",
        "res",
        Xf::Elem
    ))
)]
pub struct ExtractElementOp<'a> {
    #[slot(vector_ty)]
    pub vector: ValueId,
    #[slot(position_ty)]
    pub position: ValueId,
    pub vector_ty: Type<'a>,
    pub position_ty: Type<'a>,
    #[dtype(el = vector_ty)]
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept extractelement_written {
            input: r#"func.func @f(%a0: vector<4xf32>, %a1: i32) {
  %r = "llvm.extractelement"(%a0, %a1) : (vector<4xf32>, i32) -> f32
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: vector<4xf32>, %arg1: i32) {
    %0 = llvm.extractelement %arg0[%arg1 : i32] : vector<4xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<4xf32>, i32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: vector<4xf32>, %arg1: i32):
    %0 = "llvm.extractelement"(%arg0, %arg1) : (vector<4xf32>, i32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
