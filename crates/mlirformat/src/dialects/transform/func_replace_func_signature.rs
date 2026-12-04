#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// This transform takes a module and a function name, and replaces the
/// signature of the function by reordering the arguments and results
/// according to the interchange arrays. The function is expected to be
/// defined in the module, and the interchange arrays must match the number
/// of arguments and results of the function.
///
/// The `adjust_func_calls` attribute indicates whether the function calls
/// should be adjusted to match the new signature. If set to `true`, the
/// function calls will be adjusted to match the new signature, otherwise
/// they will not be adjusted.
///
/// This transform will emit a silenceable failure if:
///  - The function with the given name does not exist in the module.
///  - The interchange arrays do not match the number of arguments/results.
///  - The interchange arrays contain out of bound indices.
#[mlir::op(
    "transform.func.replace_func_signature",
    format = "$function_name `args_interchange` `=` $args_interchange `results_interchange` `=` $results_interchange `at` $module attr-dict `:` functional-type($module, $transformed_module $transformed_function)",
    results(
        transformed_module,
        transformed_function
    )
)]
pub struct ReplaceFuncSignatureOp<'a> {
    #[slot(module_ty)]
    pub module: ValueId,
    pub function_name: Attribute<'a>,
    #[attr(dense = "i32")]
    pub args_interchange: Attribute<'a>,
    #[attr(dense = "i32")]
    pub results_interchange: Attribute<'a>,
    pub adjust_func_calls: bool,
    pub module_ty: Type<'a>,
    pub transformed_module: Type<'a>,
    pub transformed_function: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept func_replace_func_signature_accept_0 {
            input: r#"module {
  func.func private @func_with_reverse_order_no_result_no_calls(%arg0: memref<1xi8, 1>, %arg1: memref<2xi8, 1>, %arg2: memref<3xi8, 1>) {
    %c0 = arith.constant 0 : index
    %view = memref.view %arg0[%c0][] : memref<1xi8, 1> to memref<1xi8, 1>
    %view0 = memref.view %arg1[%c0][] : memref<2xi8, 1> to memref<2xi8, 1>
    %view1 = memref.view %arg2[%c0][] : memref<3xi8, 1> to memref<3xi8, 1>
    return
  }
}

module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %func = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %module = transform.get_parent_op %func : (!transform.any_op) -> !transform.any_op
    transform.func.replace_func_signature @func_with_reverse_order_no_result_no_calls args_interchange = [0, 2, 1] results_interchange = [] at %module : (!transform.any_op) -> (!transform.any_op, !transform.any_op)
    transform.yield
  }
}
"#,
            custom: r#"module {
  module {
    func.func private @func_with_reverse_order_no_result_no_calls(%arg0: memref<1xi8, 1>, %arg1: memref<2xi8, 1>, %arg2: memref<3xi8, 1>) {
      %c0 = arith.constant 0 : index
      %view = memref.view %arg0[%c0][] : memref<1xi8, 1> to memref<1xi8, 1>
      %view_0 = memref.view %arg1[%c0][] : memref<2xi8, 1> to memref<2xi8, 1>
      %view_1 = memref.view %arg2[%c0][] : memref<3xi8, 1> to memref<3xi8, 1>
      return
    }
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      %1 = transform.get_parent_op %0 : (!transform.any_op) -> !transform.any_op
      %transformed_module, %transformed_function = transform.func.replace_func_signature @func_with_reverse_order_no_result_no_calls args_interchange = [0, 2, 1] results_interchange = [] at %1 : (!transform.any_op) -> (!transform.any_op, !transform.any_op)
      transform.yield 
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "builtin.module"() ({
    "func.func"() <{function_type = (memref<1xi8, 1>, memref<2xi8, 1>, memref<3xi8, 1>) -> (), sym_name = "func_with_reverse_order_no_result_no_calls", sym_visibility = "private"}> ({
    ^bb0(%arg1: memref<1xi8, 1>, %arg2: memref<2xi8, 1>, %arg3: memref<3xi8, 1>):
      %3 = "arith.constant"() <{value = 0 : index}> : () -> index
      %4 = "memref.view"(%arg1, %3) : (memref<1xi8, 1>, index) -> memref<1xi8, 1>
      %5 = "memref.view"(%arg2, %3) : (memref<2xi8, 1>, index) -> memref<2xi8, 1>
      %6 = "memref.view"(%arg3, %3) : (memref<3xi8, 1>, index) -> memref<3xi8, 1>
      "func.return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      %0 = "transform.structured.match"(%arg0) <{ops = ["func.func"]}> : (!transform.any_op) -> !transform.any_op
      %1 = "transform.get_parent_op"(%0) <{nth_parent = 1 : i64}> : (!transform.any_op) -> !transform.any_op
      %2:2 = "transform.func.replace_func_signature"(%1) <{args_interchange = array<i32: 0, 2, 1>, function_name = @func_with_reverse_order_no_result_no_calls, results_interchange = array<i32>}> : (!transform.any_op) -> (!transform.any_op, !transform.any_op)
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()

"#,
        }
        accept func_replace_func_signature_accept_1 {
            input: r#"module {
  func.func private @func_with_reverse_order_no_result(%arg0: memref<1xi8, 1>, %arg1: memref<2xi8, 1>, %arg2: memref<3xi8, 1>) {
    %c0 = arith.constant 0 : index
    %view = memref.view %arg0[%c0][] : memref<1xi8, 1> to memref<1xi8, 1>
    %view0 = memref.view %arg1[%c0][] : memref<2xi8, 1> to memref<2xi8, 1>
    %view1 = memref.view %arg2[%c0][] : memref<3xi8, 1> to memref<3xi8, 1>
    return
  }

  func.func @func_with_reverse_order_no_result_caller(%arg0: memref<1xi8, 1>, %arg1: memref<2xi8, 1>, %arg2: memref<3xi8, 1>) {
    call @func_with_reverse_order_no_result(%arg0, %arg1, %arg2) : (memref<1xi8, 1>, memref<2xi8, 1>, memref<3xi8, 1>) -> ()
    return
  }
}

module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %funcs = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
    %f:2 = transform.split_handle %funcs : (!transform.any_op) -> (!transform.any_op, !transform.any_op)
    %module = transform.get_parent_op %f#0 : (!transform.any_op) -> !transform.any_op
    transform.func.replace_func_signature @func_with_reverse_order_no_result args_interchange = [0, 2, 1] results_interchange = [] at %module {adjust_func_calls} : (!transform.any_op) -> (!transform.any_op, !transform.any_op)
    transform.yield
  }
}
"#,
            custom: r#"module {
  module {
    func.func private @func_with_reverse_order_no_result(%arg0: memref<1xi8, 1>, %arg1: memref<2xi8, 1>, %arg2: memref<3xi8, 1>) {
      %c0 = arith.constant 0 : index
      %view = memref.view %arg0[%c0][] : memref<1xi8, 1> to memref<1xi8, 1>
      %view_0 = memref.view %arg1[%c0][] : memref<2xi8, 1> to memref<2xi8, 1>
      %view_1 = memref.view %arg2[%c0][] : memref<3xi8, 1> to memref<3xi8, 1>
      return
    }
    func.func @func_with_reverse_order_no_result_caller(%arg0: memref<1xi8, 1>, %arg1: memref<2xi8, 1>, %arg2: memref<3xi8, 1>) {
      call @func_with_reverse_order_no_result(%arg0, %arg1, %arg2) : (memref<1xi8, 1>, memref<2xi8, 1>, memref<3xi8, 1>) -> ()
      return
    }
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      %1:2 = transform.split_handle %0 : (!transform.any_op) -> (!transform.any_op, !transform.any_op)
      %2 = transform.get_parent_op %1#0 : (!transform.any_op) -> !transform.any_op
      %transformed_module, %transformed_function = transform.func.replace_func_signature @func_with_reverse_order_no_result args_interchange = [0, 2, 1] results_interchange = [] at %2 {adjust_func_calls} : (!transform.any_op) -> (!transform.any_op, !transform.any_op)
      transform.yield 
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "builtin.module"() ({
    "func.func"() <{function_type = (memref<1xi8, 1>, memref<2xi8, 1>, memref<3xi8, 1>) -> (), sym_name = "func_with_reverse_order_no_result", sym_visibility = "private"}> ({
    ^bb0(%arg4: memref<1xi8, 1>, %arg5: memref<2xi8, 1>, %arg6: memref<3xi8, 1>):
      %4 = "arith.constant"() <{value = 0 : index}> : () -> index
      %5 = "memref.view"(%arg4, %4) : (memref<1xi8, 1>, index) -> memref<1xi8, 1>
      %6 = "memref.view"(%arg5, %4) : (memref<2xi8, 1>, index) -> memref<2xi8, 1>
      %7 = "memref.view"(%arg6, %4) : (memref<3xi8, 1>, index) -> memref<3xi8, 1>
      "func.return"() : () -> ()
    }) : () -> ()
    "func.func"() <{function_type = (memref<1xi8, 1>, memref<2xi8, 1>, memref<3xi8, 1>) -> (), sym_name = "func_with_reverse_order_no_result_caller"}> ({
    ^bb0(%arg1: memref<1xi8, 1>, %arg2: memref<2xi8, 1>, %arg3: memref<3xi8, 1>):
      "func.call"(%arg1, %arg2, %arg3) <{callee = @func_with_reverse_order_no_result}> : (memref<1xi8, 1>, memref<2xi8, 1>, memref<3xi8, 1>) -> ()
      "func.return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      %0 = "transform.structured.match"(%arg0) <{ops = ["func.func"]}> : (!transform.any_op) -> !transform.any_op
      %1:2 = "transform.split_handle"(%0) <{fail_on_payload_too_small = true, pass_through_empty_handle = true}> : (!transform.any_op) -> (!transform.any_op, !transform.any_op)
      %2 = "transform.get_parent_op"(%1#0) <{nth_parent = 1 : i64}> : (!transform.any_op) -> !transform.any_op
      %3:2 = "transform.func.replace_func_signature"(%2) <{adjust_func_calls, args_interchange = array<i32: 0, 2, 1>, function_name = @func_with_reverse_order_no_result, results_interchange = array<i32>}> : (!transform.any_op) -> (!transform.any_op, !transform.any_op)
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()

"#,
        }
    }
}
