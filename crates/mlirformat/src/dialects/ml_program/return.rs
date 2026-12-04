#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `ml_program.return`: Returns values from a `func` function
///
/// The `return` operation terminates a `func` function by yielding values
/// to the caller.
/// The operation takes variable number of operands and produces no results.
/// The operand number and types must match the signature of the function
/// that contains the operation.
#[mlir::op("ml_program.return", format = "attr-dict ($operands^ `:` type($operands))?", traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, HasParent = [FuncOp], IsTerminator, ReturnLike), effects())]
pub struct ReturnOp<'a> {
    #[slot(operands_ty)]
    pub operands: Vec<ValueId>,
    pub operands_ty: Vec<Type<'a>>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept return_doc {
            input: r#"ml_program.func private @some_extern(i32) -> i32
ml_program.func @compute(%arg0 : i32) -> i32 {
  ml_program.return %arg0 : i32
}
"#,
            custom: r#"module {
  ml_program.func private @some_extern(i32) -> i32
  ml_program.func @compute(%arg0: i32) -> i32 {
    ml_program.return %arg0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "ml_program.func"() <{function_type = (i32) -> i32, sym_name = "some_extern", sym_visibility = "private"}> ({
  }) : () -> ()
  "ml_program.func"() <{function_type = (i32) -> i32, sym_name = "compute"}> ({
  ^bb0(%arg0: i32):
    "ml_program.return"(%arg0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
