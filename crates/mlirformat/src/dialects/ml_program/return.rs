#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `ml_program.return`: Returns values from a `func` function
///
/// The `return` operation terminates a `func` function by yielding values
/// to the caller.
/// The operation takes variable number of operands and produces no results.
/// The operand number and types must match the signature of the function
/// that contains the operation.
#[mlir::op(
    "ml_program.return",
    format = "attr-dict ($operands^ `:` type($operands))?",
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        HasParent = [FuncOp],
        IsTerminator,
        ReturnLike
    ),
    effects(),
    types("operands" = Tp::Not(&Tp::Token))
)]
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
        accept return_cover_0 {
            input: r#"ml_program.global private mutable @global_mutable_undef : tensor<?xi32>
ml_program.func @global_load_store() {
  %0 = ml_program.global_load @global_mutable_undef : tensor<?xi32>
  ml_program.global_store @global_mutable_undef = %0 : tensor<?xi32>
  ml_program.return
}
"#,
            custom: r#"module {
  ml_program.global private mutable @global_mutable_undef : tensor<?xi32>
  ml_program.func @global_load_store() {
    %global_mutable_undef = ml_program.global_load @global_mutable_undef : tensor<?xi32>
    ml_program.global_store @global_mutable_undef = %global_mutable_undef : tensor<?xi32>
    ml_program.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "ml_program.global"() <{is_mutable, sym_name = "global_mutable_undef", sym_visibility = "private", type = tensor<?xi32>}> : () -> ()
  "ml_program.func"() <{function_type = () -> (), sym_name = "global_load_store"}> ({
    %0 = "ml_program.global_load"() <{global = @global_mutable_undef}> : () -> tensor<?xi32>
    "ml_program.global_store"(%0) <{global = @global_mutable_undef}> : (tensor<?xi32>) -> ()
    "ml_program.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
