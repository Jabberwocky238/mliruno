#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `async.call`: async call operation
///
/// The `async.call` operation represents a direct call to an async function
/// that is within the same symbol scope as the call. The operands and result
/// types of the call must match the specified async function type. The callee
/// is encoded as a symbol reference attribute named "callee".
///
/// Example:
///
/// ```mlir
/// %2 = async.call @my_add(%0, %1) : (f32, f32) -> !async.value<f32>
/// ```
#[mlir::op(
    "async.call",
    format = "$callee `(` $operands `)` attr-dict `:` functional-type($operands, $result)",
    results(result),
    ods("callee" = C::FlatSymbolRef),
    types("operands" = Tp::Not(&Tp::Token))
)]
pub struct CallOp<'a> {
    #[slot(operands_ty)]
    pub operands: Vec<ValueId>,
    pub callee: Attribute<'a>,
    pub arg_attrs: Option<Attribute<'a>>,
    pub res_attrs: Option<Attribute<'a>>,
    pub operands_ty: Vec<Type<'a>>,
    pub result: Vec<Type<'a>>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept call_upstream {
            input: r#"async.func @async_func_assert() -> !async.token {
  %false = arith.constant 0 : i1
  cf.assert %false, "error"
  return
}
async.func @async_func_nested_assert() -> !async.token {
  %token0 = async.call @async_func_assert() : () -> !async.token
  async.await %token0 : !async.token
  return
}
"#,
            custom: r#"module {
  async.func @async_func_assert() -> !async.token {
    %false = arith.constant false
    cf.assert %false, "error"
    return
  }
  async.func @async_func_nested_assert() -> !async.token {
    %0 = call @async_func_assert() : () -> !async.token
    await %0 : !async.token
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "async.func"() <{function_type = () -> !async.token, sym_name = "async_func_assert"}> ({
    %1 = "arith.constant"() <{value = false}> : () -> i1
    "cf.assert"(%1) <{msg = "error"}> : (i1) -> ()
    "async.return"() : () -> ()
  }) : () -> ()
  "async.func"() <{function_type = () -> !async.token, sym_name = "async_func_nested_assert"}> ({
    %0 = "async.call"() <{callee = @async_func_assert}> : () -> !async.token
    "async.await"(%0) : (!async.token) -> ()
    "async.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept call_cover_0 {
            input: r#""builtin.module"() ({
  "async.func"() <{function_type = () -> !async.token, sym_name = "async_func_assert"}> ({
    %1 = "arith.constant"() <{value = false}> : () -> i1
    "cf.assert"(%1) <{msg = "error"}> : (i1) -> ()
    "async.return"() : () -> ()
  }) : () -> ()
  "async.func"() <{function_type = () -> !async.token, sym_name = "async_func_nested_assert"}> ({
    %0 = "async.call"() <{callee = @async_func_assert, arg_attrs = []}> : () -> !async.token
    "async.await"(%0) : (!async.token) -> ()
    "async.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  async.func @async_func_assert() -> !async.token {
    %false = arith.constant false
    cf.assert %false, "error"
    return
  }
  async.func @async_func_nested_assert() -> !async.token {
    %0 = call @async_func_assert() {arg_attrs = []} : () -> !async.token
    await %0 : !async.token
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "async.func"() <{function_type = () -> !async.token, sym_name = "async_func_assert"}> ({
    %1 = "arith.constant"() <{value = false}> : () -> i1
    "cf.assert"(%1) <{msg = "error"}> : (i1) -> ()
    "async.return"() : () -> ()
  }) : () -> ()
  "async.func"() <{function_type = () -> !async.token, sym_name = "async_func_nested_assert"}> ({
    %0 = "async.call"() <{arg_attrs = [], callee = @async_func_assert}> : () -> !async.token
    "async.await"(%0) : (!async.token) -> ()
    "async.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept call_cover_1 {
            input: r#""builtin.module"() ({
  "async.func"() <{function_type = () -> !async.token, sym_name = "async_func_assert"}> ({
    %1 = "arith.constant"() <{value = false}> : () -> i1
    "cf.assert"(%1) <{msg = "error"}> : (i1) -> ()
    "async.return"() : () -> ()
  }) : () -> ()
  "async.func"() <{function_type = () -> !async.token, sym_name = "async_func_nested_assert"}> ({
    %0 = "async.call"() <{callee = @async_func_assert, res_attrs = []}> : () -> !async.token
    "async.await"(%0) : (!async.token) -> ()
    "async.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  async.func @async_func_assert() -> !async.token {
    %false = arith.constant false
    cf.assert %false, "error"
    return
  }
  async.func @async_func_nested_assert() -> !async.token {
    %0 = call @async_func_assert() {res_attrs = []} : () -> !async.token
    await %0 : !async.token
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "async.func"() <{function_type = () -> !async.token, sym_name = "async_func_assert"}> ({
    %1 = "arith.constant"() <{value = false}> : () -> i1
    "cf.assert"(%1) <{msg = "error"}> : (i1) -> ()
    "async.return"() : () -> ()
  }) : () -> ()
  "async.func"() <{function_type = () -> !async.token, sym_name = "async_func_nested_assert"}> ({
    %0 = "async.call"() <{callee = @async_func_assert, res_attrs = []}> : () -> !async.token
    "async.await"(%0) : (!async.token) -> ()
    "async.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept call_variant_hand_cover_0 {
            input: r#"async.func @g(%x: i32) -> !async.token {
  async.return
}
func.func @f(%x: i32) {
  %0 = async.call @g(%x) : (i32) -> !async.token
  return
}
"#,
            custom: r#"module {
  async.func @g(%arg0: i32) -> !async.token {
    return
  }
  func.func @f(%arg0: i32) {
    %0 = async.call @g(%arg0) : (i32) -> !async.token
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "async.func"() <{function_type = (i32) -> !async.token, sym_name = "g"}> ({
  ^bb0(%arg1: i32):
    "async.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: i32):
    %0 = "async.call"(%arg0) <{callee = @g}> : (i32) -> !async.token
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

impl<'a> crate::ArgAndResultAttrsOpInterface<'a> for CallOp<'a> {}

impl<'a> crate::CallOpInterface<'a> for CallOp<'a> {}
