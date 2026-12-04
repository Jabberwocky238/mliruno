#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

// The async ops of custom forms MLIR's C++ reads and prints: `async.execute`


// ---- from async.gen.rs ----

/// `async.add_to_group`: adds an async token or value to the group
///
/// The `async.add_to_group` adds an async token or value to the async group.
/// Returns the rank of the added element in the group. This rank is fixed
/// for the group lifetime.
///
/// Example:
///
/// ```mlir
/// %0 = async.create_group %size : !async.group
/// %1 = ... : !async.token
/// %2 = async.add_to_group %1, %0 : !async.token
/// ```
#[mlir::op(
    "async.add_to_group",
    format = "$operand `,` $group `:` type($operand) attr-dict",
    results(rank),
    kinds(results = [K::Index]),
    types(
        "operand" = Tp::Or(&[
            Tp::Dialect("async.value"),
            Tp::Dialect("async.token")
        ]),
        "group" = Tp::Dialect("async.group"),
        "rank" = Tp::Index
    )
)]
pub struct AddToGroupOp<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    #[slot(group_ty)]
    pub group: ValueId,
    pub operand_ty: Type<'a>,
    #[dtype(is = "!async.group")]
    pub group_ty: Type<'a>,
    #[dtype(is = index)]
    pub rank: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept add_to_group_accept_0 {
            input: r#"func.func @async_group_await_all(%arg0: f32, %arg1: memref<1xf32>) {
  %c = arith.constant 1 : index
  %0 = async.create_group %c : !async.group

  %token = async.execute { async.yield }
  async.add_to_group %token, %0 : !async.token

  async.execute {
    async.await_all %0
    async.yield
  }

  async.await_all %0
  return
}
"#,
            custom: r#"module {
  func.func @async_group_await_all(%arg0: f32, %arg1: memref<1xf32>) {
    %c1 = arith.constant 1 : index
    %0 = async.create_group %c1 : !async.group
    %token = async.execute {
      async.yield
    }
    %1 = async.add_to_group %token, %0 : !async.token
    %token_0 = async.execute {
      async.await_all %0
      async.yield
    }
    async.await_all %0
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, memref<1xf32>) -> (), sym_name = "async_group_await_all"}> ({
  ^bb0(%arg0: f32, %arg1: memref<1xf32>):
    %0 = "arith.constant"() <{value = 1 : index}> : () -> index
    %1 = "async.create_group"(%0) : (index) -> !async.group
    %2 = "async.execute"() <{operandSegmentSizes = array<i32: 0, 0>}> ({
      "async.yield"() : () -> ()
    }) : () -> !async.token
    %3 = "async.add_to_group"(%2, %1) : (!async.token, !async.group) -> index
    %4 = "async.execute"() <{operandSegmentSizes = array<i32: 0, 0>}> ({
      "async.await_all"(%1) : (!async.group) -> ()
      "async.yield"() : () -> ()
    }) : () -> !async.token
    "async.await_all"(%1) : (!async.group) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept add_to_group_accept_1 {
            input: r#"func.func @async_group_await_all(%arg0: f32, %arg1: memref<1xf32>) {
  %c = arith.constant 1 : index
  %0 = async.create_group %c : !async.group

  %token = async.execute { async.yield }
  async.add_to_group %token, %0 : !async.token

  async.execute {
    async.await_all %0
    async.yield
  }

  async.await_all %0

  return
}
"#,
            custom: r#"module {
  func.func @async_group_await_all(%arg0: f32, %arg1: memref<1xf32>) {
    %c1 = arith.constant 1 : index
    %0 = async.create_group %c1 : !async.group
    %token = async.execute {
      async.yield
    }
    %1 = async.add_to_group %token, %0 : !async.token
    %token_0 = async.execute {
      async.await_all %0
      async.yield
    }
    async.await_all %0
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, memref<1xf32>) -> (), sym_name = "async_group_await_all"}> ({
  ^bb0(%arg0: f32, %arg1: memref<1xf32>):
    %0 = "arith.constant"() <{value = 1 : index}> : () -> index
    %1 = "async.create_group"(%0) : (index) -> !async.group
    %2 = "async.execute"() <{operandSegmentSizes = array<i32: 0, 0>}> ({
      "async.yield"() : () -> ()
    }) : () -> !async.token
    %3 = "async.add_to_group"(%2, %1) : (!async.token, !async.group) -> index
    %4 = "async.execute"() <{operandSegmentSizes = array<i32: 0, 0>}> ({
      "async.await_all"(%1) : (!async.group) -> ()
      "async.yield"() : () -> ()
    }) : () -> !async.token
    "async.await_all"(%1) : (!async.group) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept add_to_group_accept_2 {
            input: r#"func.func @main() {
  %c1 = arith.constant 1 : index
  %c5 = arith.constant 5 : index

  %group = async.create_group %c5 : !async.group

  %token0 = async.execute { async.yield }
  %token1 = async.execute { async.yield }
  %token2 = async.execute { async.yield }
  %token3 = async.execute { async.yield }
  %token4 = async.execute { async.yield }

  %0 = async.add_to_group %token0, %group : !async.token
  %1 = async.add_to_group %token1, %group : !async.token
  %2 = async.add_to_group %token2, %group : !async.token
  %3 = async.add_to_group %token3, %group : !async.token
  %4 = async.add_to_group %token4, %group : !async.token

  %token5 = async.execute {
    async.await_all %group
    async.yield
  }

  %group0 = async.create_group %c1 : !async.group
  %5 = async.add_to_group %token5, %group0 : !async.token
  async.await_all %group0

  call @mlirAsyncRuntimePrintCurrentThreadId(): () -> ()

  return
}

func.func private @mlirAsyncRuntimePrintCurrentThreadId() -> ()
"#,
            custom: r#"module {
  func.func @main() {
    %c1 = arith.constant 1 : index
    %c5 = arith.constant 5 : index
    %0 = async.create_group %c5 : !async.group
    %token = async.execute {
      async.yield
    }
    %token_0 = async.execute {
      async.yield
    }
    %token_1 = async.execute {
      async.yield
    }
    %token_2 = async.execute {
      async.yield
    }
    %token_3 = async.execute {
      async.yield
    }
    %1 = async.add_to_group %token, %0 : !async.token
    %2 = async.add_to_group %token_0, %0 : !async.token
    %3 = async.add_to_group %token_1, %0 : !async.token
    %4 = async.add_to_group %token_2, %0 : !async.token
    %5 = async.add_to_group %token_3, %0 : !async.token
    %token_4 = async.execute {
      async.await_all %0
      async.yield
    }
    %6 = async.create_group %c1 : !async.group
    %7 = async.add_to_group %token_4, %6 : !async.token
    async.await_all %6
    call @mlirAsyncRuntimePrintCurrentThreadId() : () -> ()
    return
  }
  func.func private @mlirAsyncRuntimePrintCurrentThreadId()
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "main"}> ({
    %0 = "arith.constant"() <{value = 1 : index}> : () -> index
    %1 = "arith.constant"() <{value = 5 : index}> : () -> index
    %2 = "async.create_group"(%1) : (index) -> !async.group
    %3 = "async.execute"() <{operandSegmentSizes = array<i32: 0, 0>}> ({
      "async.yield"() : () -> ()
    }) : () -> !async.token
    %4 = "async.execute"() <{operandSegmentSizes = array<i32: 0, 0>}> ({
      "async.yield"() : () -> ()
    }) : () -> !async.token
    %5 = "async.execute"() <{operandSegmentSizes = array<i32: 0, 0>}> ({
      "async.yield"() : () -> ()
    }) : () -> !async.token
    %6 = "async.execute"() <{operandSegmentSizes = array<i32: 0, 0>}> ({
      "async.yield"() : () -> ()
    }) : () -> !async.token
    %7 = "async.execute"() <{operandSegmentSizes = array<i32: 0, 0>}> ({
      "async.yield"() : () -> ()
    }) : () -> !async.token
    %8 = "async.add_to_group"(%3, %2) : (!async.token, !async.group) -> index
    %9 = "async.add_to_group"(%4, %2) : (!async.token, !async.group) -> index
    %10 = "async.add_to_group"(%5, %2) : (!async.token, !async.group) -> index
    %11 = "async.add_to_group"(%6, %2) : (!async.token, !async.group) -> index
    %12 = "async.add_to_group"(%7, %2) : (!async.token, !async.group) -> index
    %13 = "async.execute"() <{operandSegmentSizes = array<i32: 0, 0>}> ({
      "async.await_all"(%2) : (!async.group) -> ()
      "async.yield"() : () -> ()
    }) : () -> !async.token
    %14 = "async.create_group"(%0) : (index) -> !async.group
    %15 = "async.add_to_group"(%13, %14) : (!async.token, !async.group) -> index
    "async.await_all"(%14) : (!async.group) -> ()
    "func.call"() <{callee = @mlirAsyncRuntimePrintCurrentThreadId}> : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "mlirAsyncRuntimePrintCurrentThreadId", sym_visibility = "private"}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
