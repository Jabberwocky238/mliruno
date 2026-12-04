#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// This transform takes a module and a function name, and deduplicates
/// the arguments of the function. The function is expected to be defined in
/// the module.
///
/// This transform will emit a silenceable failure if:
///  - The function with the given name does not exist in the module.
///  - The function does not have duplicate arguments.
///  - The function does not have a single call.
#[mlir::op(
    "transform.func.deduplicate_func_args",
    format = "$function_name `at` $module attr-dict `:` functional-type($module, $transformed_module $transformed_function)",
    results(
        transformed_module,
        transformed_function
    )
)]
pub struct DeduplicateFuncArgsOp<'a> {
    #[slot(module_ty)]
    pub module: ValueId,
    pub function_name: Attribute<'a>,
    pub module_ty: Type<'a>,
    pub transformed_module: Type<'a>,
    pub transformed_function: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept func_deduplicate_func_args_accept_0 {
            input: r#"func.func private @func_with_duplicate_args(%arg0: memref<1xi8, 1>, %arg1: memref<2xi8, 1>, %arg2: memref<1xi8, 1>) {
  %c0 = arith.constant 0 : index
  %view = memref.view %arg0[%c0][] : memref<1xi8, 1> to memref<1xi8, 1>
  %view0 = memref.view %arg1[%c0][] : memref<2xi8, 1> to memref<2xi8, 1>
  %view1 = memref.view %arg2[%c0][] : memref<1xi8, 1> to memref<1xi8, 1>
  return
}

func.func @func_with_duplicate_args_caller(%arg0: memref<1xi8, 1>, %arg1: memref<2xi8, 1>) {
  call @func_with_duplicate_args(%arg0, %arg1, %arg0) : (memref<1xi8, 1>, memref<2xi8, 1>, memref<1xi8, 1>) -> ()
  return
}

module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%module: !transform.any_op) {
    transform.func.deduplicate_func_args @func_with_duplicate_args at %module : (!transform.any_op) -> (!transform.any_op, !transform.any_op)
    transform.yield
  }
}
"#,
            custom: r#"module {
  func.func private @func_with_duplicate_args(%arg0: memref<1xi8, 1>, %arg1: memref<2xi8, 1>, %arg2: memref<1xi8, 1>) {
    %c0 = arith.constant 0 : index
    %view = memref.view %arg0[%c0][] : memref<1xi8, 1> to memref<1xi8, 1>
    %view_0 = memref.view %arg1[%c0][] : memref<2xi8, 1> to memref<2xi8, 1>
    %view_1 = memref.view %arg2[%c0][] : memref<1xi8, 1> to memref<1xi8, 1>
    return
  }
  func.func @func_with_duplicate_args_caller(%arg0: memref<1xi8, 1>, %arg1: memref<2xi8, 1>) {
    call @func_with_duplicate_args(%arg0, %arg1, %arg0) : (memref<1xi8, 1>, memref<2xi8, 1>, memref<1xi8, 1>) -> ()
    return
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op) {
      %transformed_module, %transformed_function = transform.func.deduplicate_func_args @func_with_duplicate_args at %arg0 : (!transform.any_op) -> (!transform.any_op, !transform.any_op)
      transform.yield 
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<1xi8, 1>, memref<2xi8, 1>, memref<1xi8, 1>) -> (), sym_name = "func_with_duplicate_args", sym_visibility = "private"}> ({
  ^bb0(%arg3: memref<1xi8, 1>, %arg4: memref<2xi8, 1>, %arg5: memref<1xi8, 1>):
    %1 = "arith.constant"() <{value = 0 : index}> : () -> index
    %2 = "memref.view"(%arg3, %1) : (memref<1xi8, 1>, index) -> memref<1xi8, 1>
    %3 = "memref.view"(%arg4, %1) : (memref<2xi8, 1>, index) -> memref<2xi8, 1>
    %4 = "memref.view"(%arg5, %1) : (memref<1xi8, 1>, index) -> memref<1xi8, 1>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<1xi8, 1>, memref<2xi8, 1>) -> (), sym_name = "func_with_duplicate_args_caller"}> ({
  ^bb0(%arg1: memref<1xi8, 1>, %arg2: memref<2xi8, 1>):
    "func.call"(%arg1, %arg2, %arg1) <{callee = @func_with_duplicate_args}> : (memref<1xi8, 1>, memref<2xi8, 1>, memref<1xi8, 1>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      %0:2 = "transform.func.deduplicate_func_args"(%arg0) <{function_name = @func_with_duplicate_args}> : (!transform.any_op) -> (!transform.any_op, !transform.any_op)
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()

"#,
        }
    }
}
