#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `async.yield`: terminator for Async execute operation
///
/// The `async.yield` is a special terminator operation for the block inside
/// `async.execute` operation.
#[mlir::op(
    "async.yield",
    format = "($operands^ `:` type($operands))? attr-dict",
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        HasParent = [crate::dialects::r#async::ExecuteOp],
        IsTerminator,
        ReturnLike
    ),
    effects(),
    types("operands" = Tp::Not(&Tp::Token))
)]
pub struct YieldOp<'a> {
    #[slot(operands_ty)]
    pub operands: Vec<ValueId>,
    pub operands_ty: Vec<Type<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept yield_accept_0 {
            input: r#"func.func @empty_execute() {
  %token = async.execute {
    async.yield
  }
  return
}
"#,
            custom: r#"module {
  func.func @empty_execute() {
    %token = async.execute {
      async.yield
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "empty_execute"}> ({
    %0 = "async.execute"() <{operandSegmentSizes = array<i32: 0, 0>}> ({
      "async.yield"() : () -> ()
    }) : () -> !async.token
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept yield_accept_1 {
            input: r#"func.func @execute_assertion(%arg0: i1) {
  %token = async.execute {
    cf.assert %arg0, "error"
    async.yield
  }
  async.await %token : !async.token
  return
}
"#,
            custom: r#"module {
  func.func @execute_assertion(%arg0: i1) {
    %token = async.execute {
      cf.assert %arg0, "error"
      async.yield
    }
    async.await %token : !async.token
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i1) -> (), sym_name = "execute_assertion"}> ({
  ^bb0(%arg0: i1):
    %0 = "async.execute"() <{operandSegmentSizes = array<i32: 0, 0>}> ({
      "cf.assert"(%arg0) <{msg = "error"}> : (i1) -> ()
      "async.yield"() : () -> ()
    }) : () -> !async.token
    "async.await"(%0) : (!async.token) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept yield_accept_2 {
            input: r#"func.func @execute_and_return_f32() -> f32 {
  %token, %result = async.execute -> !async.value<f32> {
    %c0 = arith.constant 123.0 : f32
    async.yield %c0 : f32
  }

  %0 = async.await %result : !async.value<f32>

  return %0 : f32
}
"#,
            custom: r#"module {
  func.func @execute_and_return_f32() -> f32 {
    %token, %bodyResults = async.execute -> !async.value<f32> {
      %cst = arith.constant 1.230000e+02 : f32
      async.yield %cst : f32
    }
    %0 = async.await %bodyResults : !async.value<f32>
    return %0 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> f32, sym_name = "execute_and_return_f32"}> ({
    %0:2 = "async.execute"() <{operandSegmentSizes = array<i32: 0, 0>}> ({
      %2 = "arith.constant"() <{value = 1.230000e+02 : f32}> : () -> f32
      "async.yield"(%2) : (f32) -> ()
    }) : () -> (!async.token, !async.value<f32>)
    %1 = "async.await"(%0#1) : (!async.value<f32>) -> f32
    "func.return"(%1) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
