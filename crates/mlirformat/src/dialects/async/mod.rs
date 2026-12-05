//! The `async` dialect, as upstream's `AsyncOps.td` define it.

#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]

use crate::Extended;
use crate::op::Op;
use crate::op::Parse;
use crate::op::Print;
use crate::Type;
use crate::mlir;
use crate::parse::Parser;
use crate::parse::R;
use crate::print::Printer;
use crate::Sep;
use crate::RegionId;
use crate::ValueId;
use alloc::boxed::Box;
use alloc::vec::Vec;
use core::fmt;
use core::fmt::Write;
use mlirformat::Attribute;
use mlirformat::BlockId;
use mlirformat::Str;

mod _verify;
pub(crate) use _verify::Async as Rules;
mod add_to_group;
pub use add_to_group::*;
mod r#await;
pub use r#await::*;
mod await_all;
pub use await_all::*;
mod call;
pub use call::*;
mod coro_begin;
pub use coro_begin::*;
mod coro_end;
pub use coro_end::*;
mod coro_free;
pub use coro_free::*;
mod coro_id;
pub use coro_id::*;
mod coro_save;
pub use coro_save::*;
mod coro_suspend;
pub use coro_suspend::*;
mod create_group;
pub use create_group::*;
mod execute;
pub use execute::*;
mod func;
pub use func::*;
mod r#return;
pub use r#return::*;
mod runtime_add_ref;
pub use runtime_add_ref::*;
mod runtime_add_to_group;
pub use runtime_add_to_group::*;
mod runtime_await;
pub use runtime_await::*;
mod runtime_await_and_resume;
pub use runtime_await_and_resume::*;
mod runtime_create;
pub use runtime_create::*;
mod runtime_create_group;
pub use runtime_create_group::*;
mod runtime_drop_ref;
pub use runtime_drop_ref::*;
mod runtime_is_error;
pub use runtime_is_error::*;
mod runtime_load;
pub use runtime_load::*;
mod runtime_num_worker_threads;
pub use runtime_num_worker_threads::*;
mod runtime_resume;
pub use runtime_resume::*;
mod runtime_set_available;
pub use runtime_set_available::*;
mod runtime_set_error;
pub use runtime_set_error::*;
mod runtime_store;
pub use runtime_store::*;
mod r#yield;
pub use r#yield::*;

/// The `async` dialect.
#[mlir::dialect(
    "async",
    ops = [
        AddToGroupOp<'a>,
        AwaitAllOp<'a>,
        AwaitOp<'a>,
        CallOp<'a>,
        CoroBeginOp<'a>,
        CoroEndOp<'a>,
        CoroFreeOp<'a>,
        CoroIdOp<'a>,
        CoroSaveOp<'a>,
        CoroSuspendOp<'a>,
        CreateGroupOp<'a>,
        crate::dialects::r#async::ExecuteOp<'a>,
        FuncOp<'a>,
        ReturnOp<'a>,
        RuntimeAddRefOp<'a>,
        RuntimeAddToGroupOp<'a>,
        RuntimeAwaitAndResumeOp<'a>,
        RuntimeAwaitOp<'a>,
        RuntimeCreateGroupOp<'a>,
        RuntimeCreateOp<'a>,
        RuntimeDropRefOp<'a>,
        RuntimeIsErrorOp<'a>,
        RuntimeLoadOp<'a>,
        RuntimeNumWorkerThreadsOp<'a>,
        RuntimeResumeOp<'a>,
        RuntimeSetAvailableOp<'a>,
        RuntimeSetErrorOp<'a>,
        RuntimeStoreOp<'a>,
        YieldOp<'a>
    ],
    interfaces = [
        SymbolOpInterface(
            FuncOp
        ),
        CallOpInterface(
            CallOp
        ),
        CallableOpInterface(
            FuncOp
        ),
        FunctionOpInterface(
            FuncOp
        )
    ]
)]
pub enum AsyncDialect<'a> {}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept async_combined_0 {
            input: r#"func.func @coro_id() {
  %0 = async.coro.id
  return
}

func.func @coro_begin() {
  %0 = async.coro.id
  %1 = async.coro.begin %0
  return
}

func.func @coro_free() {
  %0 = async.coro.id
  %1 = async.coro.begin %0
  async.coro.free %0, %1
  return
}

func.func @coro_end() {
  %0 = async.coro.id
  %1 = async.coro.begin %0
  async.coro.end %1
  return
}

func.func @coro_save() {
  %0 = async.coro.id
  %1 = async.coro.begin %0
  %2 = async.coro.save %1
  return
}

func.func @coro_suspend() {
  %0 = async.coro.id
  %1 = async.coro.begin %0
  %2 = async.coro.save %1

  async.coro.suspend %2, ^suspend, ^resume, ^cleanup
^resume:
  return { coro.resume }
^cleanup:
  return { coro.cleanup }
^suspend:
  return { coro.suspend }
}
"#,
            custom: r#"module {
  func.func @coro_id() {
    %0 = async.coro.id
    return
  }
  func.func @coro_begin() {
    %0 = async.coro.id
    %1 = async.coro.begin %0
    return
  }
  func.func @coro_free() {
    %0 = async.coro.id
    %1 = async.coro.begin %0
    async.coro.free %0, %1
    return
  }
  func.func @coro_end() {
    %0 = async.coro.id
    %1 = async.coro.begin %0
    async.coro.end %1
    return
  }
  func.func @coro_save() {
    %0 = async.coro.id
    %1 = async.coro.begin %0
    %2 = async.coro.save %1
    return
  }
  func.func @coro_suspend() {
    %0 = async.coro.id
    %1 = async.coro.begin %0
    %2 = async.coro.save %1
    async.coro.suspend %2, ^bb3, ^bb1, ^bb2
  ^bb1:  // pred: ^bb0
    return {coro.resume}
  ^bb2:  // pred: ^bb0
    return {coro.cleanup}
  ^bb3:  // pred: ^bb0
    return {coro.suspend}
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "coro_id"}> ({
    %12 = "async.coro.id"() : () -> !async.coro.id
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "coro_begin"}> ({
    %10 = "async.coro.id"() : () -> !async.coro.id
    %11 = "async.coro.begin"(%10) : (!async.coro.id) -> !async.coro.handle
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "coro_free"}> ({
    %8 = "async.coro.id"() : () -> !async.coro.id
    %9 = "async.coro.begin"(%8) : (!async.coro.id) -> !async.coro.handle
    "async.coro.free"(%8, %9) : (!async.coro.id, !async.coro.handle) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "coro_end"}> ({
    %6 = "async.coro.id"() : () -> !async.coro.id
    %7 = "async.coro.begin"(%6) : (!async.coro.id) -> !async.coro.handle
    "async.coro.end"(%7) : (!async.coro.handle) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "coro_save"}> ({
    %3 = "async.coro.id"() : () -> !async.coro.id
    %4 = "async.coro.begin"(%3) : (!async.coro.id) -> !async.coro.handle
    %5 = "async.coro.save"(%4) : (!async.coro.handle) -> !async.coro.state
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "coro_suspend"}> ({
    %0 = "async.coro.id"() : () -> !async.coro.id
    %1 = "async.coro.begin"(%0) : (!async.coro.id) -> !async.coro.handle
    %2 = "async.coro.save"(%1) : (!async.coro.handle) -> !async.coro.state
    "async.coro.suspend"(%2)[^bb3, ^bb1, ^bb2] : (!async.coro.state) -> ()
  ^bb1:  // pred: ^bb0
    "func.return"() {coro.resume} : () -> ()
  ^bb2:  // pred: ^bb0
    "func.return"() {coro.cleanup} : () -> ()
  ^bb3:  // pred: ^bb0
    "func.return"() {coro.suspend} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept async_combined_1 {
            input: r#"func.func @coro_id() -> !async.coro.id {
  %0 = async.coro.id
  return %0 : !async.coro.id
}

func.func @coro_handle(%arg0: !async.coro.id) -> !async.coro.handle {
  %0 = async.coro.begin %arg0
  return %0 : !async.coro.handle
}

func.func @coro_free(%arg0: !async.coro.id, %arg1: !async.coro.handle) {
  async.coro.free %arg0, %arg1
  return
}

func.func @coro_end(%arg0: !async.coro.handle) {
  async.coro.end %arg0
  return
}

func.func @coro_save(%arg0: !async.coro.handle) -> !async.coro.state {
  %0 = async.coro.save %arg0
  return %0 : !async.coro.state
}

func.func @coro_suspend(%arg0: !async.coro.state) {
  async.coro.suspend %arg0, ^suspend, ^resume, ^cleanup
^resume:
  return { coro.resume }
^cleanup:
  return { coro.cleanup }
^suspend:
  return { coro.suspend }
}
"#,
            custom: r#"module {
  func.func @coro_id() -> !async.coro.id {
    %0 = async.coro.id
    return %0 : !async.coro.id
  }
  func.func @coro_handle(%arg0: !async.coro.id) -> !async.coro.handle {
    %0 = async.coro.begin %arg0
    return %0 : !async.coro.handle
  }
  func.func @coro_free(%arg0: !async.coro.id, %arg1: !async.coro.handle) {
    async.coro.free %arg0, %arg1
    return
  }
  func.func @coro_end(%arg0: !async.coro.handle) {
    async.coro.end %arg0
    return
  }
  func.func @coro_save(%arg0: !async.coro.handle) -> !async.coro.state {
    %0 = async.coro.save %arg0
    return %0 : !async.coro.state
  }
  func.func @coro_suspend(%arg0: !async.coro.state) {
    async.coro.suspend %arg0, ^bb3, ^bb1, ^bb2
  ^bb1:  // pred: ^bb0
    return {coro.resume}
  ^bb2:  // pred: ^bb0
    return {coro.cleanup}
  ^bb3:  // pred: ^bb0
    return {coro.suspend}
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> !async.coro.id, sym_name = "coro_id"}> ({
    %2 = "async.coro.id"() : () -> !async.coro.id
    "func.return"(%2) : (!async.coro.id) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!async.coro.id) -> !async.coro.handle, sym_name = "coro_handle"}> ({
  ^bb0(%arg5: !async.coro.id):
    %1 = "async.coro.begin"(%arg5) : (!async.coro.id) -> !async.coro.handle
    "func.return"(%1) : (!async.coro.handle) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!async.coro.id, !async.coro.handle) -> (), sym_name = "coro_free"}> ({
  ^bb0(%arg3: !async.coro.id, %arg4: !async.coro.handle):
    "async.coro.free"(%arg3, %arg4) : (!async.coro.id, !async.coro.handle) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!async.coro.handle) -> (), sym_name = "coro_end"}> ({
  ^bb0(%arg2: !async.coro.handle):
    "async.coro.end"(%arg2) : (!async.coro.handle) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!async.coro.handle) -> !async.coro.state, sym_name = "coro_save"}> ({
  ^bb0(%arg1: !async.coro.handle):
    %0 = "async.coro.save"(%arg1) : (!async.coro.handle) -> !async.coro.state
    "func.return"(%0) : (!async.coro.state) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!async.coro.state) -> (), sym_name = "coro_suspend"}> ({
  ^bb0(%arg0: !async.coro.state):
    "async.coro.suspend"(%arg0)[^bb3, ^bb1, ^bb2] : (!async.coro.state) -> ()
  ^bb1:  // pred: ^bb0
    "func.return"() {coro.resume} : () -> ()
  ^bb2:  // pred: ^bb0
    "func.return"() {coro.cleanup} : () -> ()
  ^bb3:  // pred: ^bb0
    "func.return"() {coro.suspend} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept async_combined_2 {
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
        accept async_dialect_cover_0 {
            input: r#"func.func @create_token() -> !async.token {
  %0 = async.runtime.create : !async.token
  return %0 : !async.token
}

func.func @create_value() -> !async.value<f32> {
  %0 = async.runtime.create : !async.value<f32>
  return %0 : !async.value<f32>
}

func.func @create_group() -> !async.group {
  %c = arith.constant 10 : index
  %0 = async.runtime.create_group %c : !async.group
  return %0 : !async.group
}

func.func @set_token_available(%arg0: !async.token) {
  async.runtime.set_available %arg0 : !async.token
  return
}

func.func @set_value_available(%arg0: !async.value<f32>) {
  async.runtime.set_available %arg0 : !async.value<f32>
  return
}

func.func @set_token_error(%arg0: !async.token) {
  async.runtime.set_error %arg0 : !async.token
  return
}

func.func @set_value_error(%arg0: !async.value<f32>) {
  async.runtime.set_error %arg0 : !async.value<f32>
  return
}

func.func @is_token_error(%arg0: !async.token) -> i1 {
  %0 = async.runtime.is_error %arg0 : !async.token
  return %0 : i1
}

func.func @is_value_error(%arg0: !async.value<f32>) -> i1 {
  %0 = async.runtime.is_error %arg0 : !async.value<f32>
  return %0 : i1
}

func.func @is_group_error(%arg0: !async.group) -> i1 {
  %0 = async.runtime.is_error %arg0 : !async.group
  return %0 : i1
}

func.func @await_token(%arg0: !async.token) {
  async.runtime.await %arg0 : !async.token
  return
}

func.func @await_value(%arg0: !async.value<f32>) {
  async.runtime.await %arg0 : !async.value<f32>
  return
}

func.func @await_group(%arg0: !async.group) {
  async.runtime.await %arg0 : !async.group
  return
}

func.func @await_and_resume_token(%arg0: !async.token,
                             %arg1: !async.coro.handle) {
  async.runtime.await_and_resume %arg0, %arg1 : !async.token
  return
}

func.func @await_and_resume_value(%arg0: !async.value<f32>,
                             %arg1: !async.coro.handle) {
  async.runtime.await_and_resume %arg0, %arg1 : !async.value<f32>
  return
}

func.func @await_and_resume_group(%arg0: !async.group,
                             %arg1: !async.coro.handle) {
  async.runtime.await_and_resume %arg0, %arg1 : !async.group
  return
}

func.func @resume(%arg0: !async.coro.handle) {
  async.runtime.resume %arg0
  return
}

func.func @store(%arg0: f32, %arg1: !async.value<f32>) {
  async.runtime.store %arg0, %arg1 : <f32>
  return
}

func.func @load(%arg0: !async.value<f32>) -> f32 {
  %0 = async.runtime.load %arg0 : <f32>
  return %0 : f32
}

func.func @add_to_group(%arg0: !async.token, %arg1: !async.value<f32>,
                   %arg2: !async.group) {
  async.runtime.add_to_group %arg0, %arg2 : !async.token
  async.runtime.add_to_group %arg1, %arg2 : !async.value<f32>
  return
}

func.func @add_ref(%arg0: !async.token) {
  async.runtime.add_ref %arg0 {count = 1 : i64} : !async.token
  return
}

func.func @drop_ref(%arg0: !async.token) {
  async.runtime.drop_ref %arg0 {count = 1 : i64} : !async.token
  return
}
"#,
            custom: r#"module {
  func.func @create_token() -> !async.token {
    %0 = async.runtime.create : !async.token
    return %0 : !async.token
  }
  func.func @create_value() -> !async.value<f32> {
    %0 = async.runtime.create : !async.value<f32>
    return %0 : !async.value<f32>
  }
  func.func @create_group() -> !async.group {
    %c10 = arith.constant 10 : index
    %0 = async.runtime.create_group %c10 : !async.group
    return %0 : !async.group
  }
  func.func @set_token_available(%arg0: !async.token) {
    async.runtime.set_available %arg0 : !async.token
    return
  }
  func.func @set_value_available(%arg0: !async.value<f32>) {
    async.runtime.set_available %arg0 : !async.value<f32>
    return
  }
  func.func @set_token_error(%arg0: !async.token) {
    async.runtime.set_error %arg0 : !async.token
    return
  }
  func.func @set_value_error(%arg0: !async.value<f32>) {
    async.runtime.set_error %arg0 : !async.value<f32>
    return
  }
  func.func @is_token_error(%arg0: !async.token) -> i1 {
    %0 = async.runtime.is_error %arg0 : !async.token
    return %0 : i1
  }
  func.func @is_value_error(%arg0: !async.value<f32>) -> i1 {
    %0 = async.runtime.is_error %arg0 : !async.value<f32>
    return %0 : i1
  }
  func.func @is_group_error(%arg0: !async.group) -> i1 {
    %0 = async.runtime.is_error %arg0 : !async.group
    return %0 : i1
  }
  func.func @await_token(%arg0: !async.token) {
    async.runtime.await %arg0 : !async.token
    return
  }
  func.func @await_value(%arg0: !async.value<f32>) {
    async.runtime.await %arg0 : !async.value<f32>
    return
  }
  func.func @await_group(%arg0: !async.group) {
    async.runtime.await %arg0 : !async.group
    return
  }
  func.func @await_and_resume_token(%arg0: !async.token, %arg1: !async.coro.handle) {
    async.runtime.await_and_resume %arg0, %arg1 : !async.token
    return
  }
  func.func @await_and_resume_value(%arg0: !async.value<f32>, %arg1: !async.coro.handle) {
    async.runtime.await_and_resume %arg0, %arg1 : !async.value<f32>
    return
  }
  func.func @await_and_resume_group(%arg0: !async.group, %arg1: !async.coro.handle) {
    async.runtime.await_and_resume %arg0, %arg1 : !async.group
    return
  }
  func.func @resume(%arg0: !async.coro.handle) {
    async.runtime.resume %arg0
    return
  }
  func.func @store(%arg0: f32, %arg1: !async.value<f32>) {
    async.runtime.store %arg0, %arg1 : <f32>
    return
  }
  func.func @load(%arg0: !async.value<f32>) -> f32 {
    %0 = async.runtime.load %arg0 : <f32>
    return %0 : f32
  }
  func.func @add_to_group(%arg0: !async.token, %arg1: !async.value<f32>, %arg2: !async.group) {
    %0 = async.runtime.add_to_group %arg0, %arg2 : !async.token
    %1 = async.runtime.add_to_group %arg1, %arg2 : !async.value<f32>
    return
  }
  func.func @add_ref(%arg0: !async.token) {
    async.runtime.add_ref %arg0 {count = 1 : i64} : !async.token
    return
  }
  func.func @drop_ref(%arg0: !async.token) {
    async.runtime.drop_ref %arg0 {count = 1 : i64} : !async.token
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> !async.token, sym_name = "create_token"}> ({
    %9 = "async.runtime.create"() : () -> !async.token
    "func.return"(%9) : (!async.token) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> !async.value<f32>, sym_name = "create_value"}> ({
    %8 = "async.runtime.create"() : () -> !async.value<f32>
    "func.return"(%8) : (!async.value<f32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> !async.group, sym_name = "create_group"}> ({
    %6 = "arith.constant"() <{value = 10 : index}> : () -> index
    %7 = "async.runtime.create_group"(%6) : (index) -> !async.group
    "func.return"(%7) : (!async.group) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!async.token) -> (), sym_name = "set_token_available"}> ({
  ^bb0(%arg24: !async.token):
    "async.runtime.set_available"(%arg24) : (!async.token) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!async.value<f32>) -> (), sym_name = "set_value_available"}> ({
  ^bb0(%arg23: !async.value<f32>):
    "async.runtime.set_available"(%arg23) : (!async.value<f32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!async.token) -> (), sym_name = "set_token_error"}> ({
  ^bb0(%arg22: !async.token):
    "async.runtime.set_error"(%arg22) : (!async.token) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!async.value<f32>) -> (), sym_name = "set_value_error"}> ({
  ^bb0(%arg21: !async.value<f32>):
    "async.runtime.set_error"(%arg21) : (!async.value<f32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!async.token) -> i1, sym_name = "is_token_error"}> ({
  ^bb0(%arg20: !async.token):
    %5 = "async.runtime.is_error"(%arg20) : (!async.token) -> i1
    "func.return"(%5) : (i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!async.value<f32>) -> i1, sym_name = "is_value_error"}> ({
  ^bb0(%arg19: !async.value<f32>):
    %4 = "async.runtime.is_error"(%arg19) : (!async.value<f32>) -> i1
    "func.return"(%4) : (i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!async.group) -> i1, sym_name = "is_group_error"}> ({
  ^bb0(%arg18: !async.group):
    %3 = "async.runtime.is_error"(%arg18) : (!async.group) -> i1
    "func.return"(%3) : (i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!async.token) -> (), sym_name = "await_token"}> ({
  ^bb0(%arg17: !async.token):
    "async.runtime.await"(%arg17) : (!async.token) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!async.value<f32>) -> (), sym_name = "await_value"}> ({
  ^bb0(%arg16: !async.value<f32>):
    "async.runtime.await"(%arg16) : (!async.value<f32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!async.group) -> (), sym_name = "await_group"}> ({
  ^bb0(%arg15: !async.group):
    "async.runtime.await"(%arg15) : (!async.group) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!async.token, !async.coro.handle) -> (), sym_name = "await_and_resume_token"}> ({
  ^bb0(%arg13: !async.token, %arg14: !async.coro.handle):
    "async.runtime.await_and_resume"(%arg13, %arg14) : (!async.token, !async.coro.handle) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!async.value<f32>, !async.coro.handle) -> (), sym_name = "await_and_resume_value"}> ({
  ^bb0(%arg11: !async.value<f32>, %arg12: !async.coro.handle):
    "async.runtime.await_and_resume"(%arg11, %arg12) : (!async.value<f32>, !async.coro.handle) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!async.group, !async.coro.handle) -> (), sym_name = "await_and_resume_group"}> ({
  ^bb0(%arg9: !async.group, %arg10: !async.coro.handle):
    "async.runtime.await_and_resume"(%arg9, %arg10) : (!async.group, !async.coro.handle) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!async.coro.handle) -> (), sym_name = "resume"}> ({
  ^bb0(%arg8: !async.coro.handle):
    "async.runtime.resume"(%arg8) : (!async.coro.handle) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32, !async.value<f32>) -> (), sym_name = "store"}> ({
  ^bb0(%arg6: f32, %arg7: !async.value<f32>):
    "async.runtime.store"(%arg6, %arg7) : (f32, !async.value<f32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!async.value<f32>) -> f32, sym_name = "load"}> ({
  ^bb0(%arg5: !async.value<f32>):
    %2 = "async.runtime.load"(%arg5) : (!async.value<f32>) -> f32
    "func.return"(%2) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!async.token, !async.value<f32>, !async.group) -> (), sym_name = "add_to_group"}> ({
  ^bb0(%arg2: !async.token, %arg3: !async.value<f32>, %arg4: !async.group):
    %0 = "async.runtime.add_to_group"(%arg2, %arg4) : (!async.token, !async.group) -> index
    %1 = "async.runtime.add_to_group"(%arg3, %arg4) : (!async.value<f32>, !async.group) -> index
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!async.token) -> (), sym_name = "add_ref"}> ({
  ^bb0(%arg1: !async.token):
    "async.runtime.add_ref"(%arg1) <{count = 1 : i64}> : (!async.token) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!async.token) -> (), sym_name = "drop_ref"}> ({
  ^bb0(%arg0: !async.token):
    "async.runtime.drop_ref"(%arg0) <{count = 1 : i64}> : (!async.token) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept async_dialect_cover_1 {
            input: r#"func.func @identity_token(%arg0: !async.token) -> !async.token {
  return %arg0 : !async.token
}

func.func @identity_value(%arg0 : !async.value<f32>) -> !async.value<f32> {
  return %arg0 : !async.value<f32>
}

func.func @empty_async_execute() -> !async.token {
  %token = async.execute {
    async.yield
  }

  return %token : !async.token
}

func.func @return_async_value() -> !async.value<f32> {
  %token, %bodyResults = async.execute -> !async.value<f32> {
    %cst = arith.constant 1.000000e+00 : f32
    async.yield %cst : f32
  }

  return %bodyResults : !async.value<f32>
}

func.func @return_captured_value() -> !async.token {
  %cst = arith.constant 1.000000e+00 : f32
  %token, %results = async.execute -> !async.value<f32> {
    async.yield %cst : f32
  }

  return %token : !async.token
}

func.func @return_async_values() -> (!async.value<f32>, !async.value<f32>) {
  %token, %bodyResults:2 = async.execute -> (!async.value<f32>, !async.value<f32>) {
    %cst1 = arith.constant 1.000000e+00 : f32
    %cst2 = arith.constant 2.000000e+00 : f32
    async.yield %cst1, %cst2 : f32, f32
  }

  return %bodyResults#0, %bodyResults#1 : !async.value<f32>, !async.value<f32>
}

func.func @async_token_dependencies(%arg0: !async.token) -> !async.token {
  %token = async.execute [%arg0] {
    async.yield
  }

  return %token : !async.token
}

func.func @async_value_operands(%arg0: !async.value<f32>) -> !async.token {
  %token, %results = async.execute (%arg0 as %arg1: !async.value<f32>) -> !async.value<f32> {
    async.yield %arg1 : f32
  }

  return %token : !async.token
}

func.func @async_token_and_value_operands(%arg0: !async.token, %arg1: !async.value<f32>) -> !async.token {
  %token, %results = async.execute [%arg0] (%arg1 as %arg2: !async.value<f32>) -> !async.value<f32> {
    async.yield %arg2 : f32
  }

  return %token : !async.token
}

func.func @empty_tokens_or_values_operands() {
  %token0 = async.execute [] () -> () { async.yield }
  %token1 = async.execute () -> () { async.yield }
  %token2 = async.execute -> () { async.yield }
  %token3 = async.execute () { async.yield }
  %token4 = async.execute [] { async.yield }
  return
}

func.func @await_token(%arg0: !async.token) {
  async.await %arg0 : !async.token
  return
}

func.func @await_value(%arg0: !async.value<f32>) -> f32 {
  %0 = async.await %arg0 : !async.value<f32>
  return %0 : f32
}

func.func @create_group_and_await_all(%arg0: !async.token,
                                 %arg1: !async.value<f32>) -> index {
  %c = arith.constant 2 : index
  %0 = async.create_group %c : !async.group

  %1 = async.add_to_group %arg0, %0 : !async.token
  %2 = async.add_to_group %arg1, %0 : !async.value<f32>
  async.await_all %0

  %3 = arith.addi %1, %2 : index
  return %3 : index
}

async.func @async_func_return_token() -> !async.token {
  return
}

async.func @async_func_return_value() -> !async.value<i32> {
  %0 = arith.constant 42 : i32
  return %0 : i32
}

async.func @async_func_return_optional_token() -> (!async.token, !async.value<i32>) {
  %0 = arith.constant 42 : i32
  return %0 : i32
}

func.func @async_call() {
  %0 = async.call @async_func_return_token() : () -> !async.token
  %1 = async.call @async_func_return_value() : () -> !async.value<i32>
  %2, %3 = async.call @async_func_return_optional_token() : () -> (!async.token, !async.value<i32>)
  return
}
"#,
            custom: r#"module {
  func.func @identity_token(%arg0: !async.token) -> !async.token {
    return %arg0 : !async.token
  }
  func.func @identity_value(%arg0: !async.value<f32>) -> !async.value<f32> {
    return %arg0 : !async.value<f32>
  }
  func.func @empty_async_execute() -> !async.token {
    %token = async.execute {
      async.yield
    }
    return %token : !async.token
  }
  func.func @return_async_value() -> !async.value<f32> {
    %token, %bodyResults = async.execute -> !async.value<f32> {
      %cst = arith.constant 1.000000e+00 : f32
      async.yield %cst : f32
    }
    return %bodyResults : !async.value<f32>
  }
  func.func @return_captured_value() -> !async.token {
    %cst = arith.constant 1.000000e+00 : f32
    %token, %bodyResults = async.execute -> !async.value<f32> {
      async.yield %cst : f32
    }
    return %token : !async.token
  }
  func.func @return_async_values() -> (!async.value<f32>, !async.value<f32>) {
    %token, %bodyResults:2 = async.execute -> (!async.value<f32>, !async.value<f32>) {
      %cst = arith.constant 1.000000e+00 : f32
      %cst_0 = arith.constant 2.000000e+00 : f32
      async.yield %cst, %cst_0 : f32, f32
    }
    return %bodyResults#0, %bodyResults#1 : !async.value<f32>, !async.value<f32>
  }
  func.func @async_token_dependencies(%arg0: !async.token) -> !async.token {
    %token = async.execute [%arg0] {
      async.yield
    }
    return %token : !async.token
  }
  func.func @async_value_operands(%arg0: !async.value<f32>) -> !async.token {
    %token, %bodyResults = async.execute (%arg0 as %arg1: !async.value<f32>) -> !async.value<f32> {
      async.yield %arg1 : f32
    }
    return %token : !async.token
  }
  func.func @async_token_and_value_operands(%arg0: !async.token, %arg1: !async.value<f32>) -> !async.token {
    %token, %bodyResults = async.execute [%arg0] (%arg1 as %arg2: !async.value<f32>) -> !async.value<f32> {
      async.yield %arg2 : f32
    }
    return %token : !async.token
  }
  func.func @empty_tokens_or_values_operands() {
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
    return
  }
  func.func @await_token(%arg0: !async.token) {
    async.await %arg0 : !async.token
    return
  }
  func.func @await_value(%arg0: !async.value<f32>) -> f32 {
    %0 = async.await %arg0 : !async.value<f32>
    return %0 : f32
  }
  func.func @create_group_and_await_all(%arg0: !async.token, %arg1: !async.value<f32>) -> index {
    %c2 = arith.constant 2 : index
    %0 = async.create_group %c2 : !async.group
    %1 = async.add_to_group %arg0, %0 : !async.token
    %2 = async.add_to_group %arg1, %0 : !async.value<f32>
    async.await_all %0
    %3 = arith.addi %1, %2 : index
    return %3 : index
  }
  async.func @async_func_return_token() -> !async.token {
    return
  }
  async.func @async_func_return_value() -> !async.value<i32> {
    %c42_i32 = arith.constant 42 : i32
    return %c42_i32 : i32
  }
  async.func @async_func_return_optional_token() -> (!async.token, !async.value<i32>) {
    %c42_i32 = arith.constant 42 : i32
    return %c42_i32 : i32
  }
  func.func @async_call() {
    %0 = async.call @async_func_return_token() : () -> !async.token
    %1 = async.call @async_func_return_value() : () -> !async.value<i32>
    %2:2 = async.call @async_func_return_optional_token() : () -> (!async.token, !async.value<i32>)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!async.token) -> !async.token, sym_name = "identity_token"}> ({
  ^bb0(%arg11: !async.token):
    "func.return"(%arg11) : (!async.token) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!async.value<f32>) -> !async.value<f32>, sym_name = "identity_value"}> ({
  ^bb0(%arg10: !async.value<f32>):
    "func.return"(%arg10) : (!async.value<f32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> !async.token, sym_name = "empty_async_execute"}> ({
    %26 = "async.execute"() <{operandSegmentSizes = array<i32: 0, 0>}> ({
      "async.yield"() : () -> ()
    }) : () -> !async.token
    "func.return"(%26) : (!async.token) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> !async.value<f32>, sym_name = "return_async_value"}> ({
    %24:2 = "async.execute"() <{operandSegmentSizes = array<i32: 0, 0>}> ({
      %25 = "arith.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
      "async.yield"(%25) : (f32) -> ()
    }) : () -> (!async.token, !async.value<f32>)
    "func.return"(%24#1) : (!async.value<f32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> !async.token, sym_name = "return_captured_value"}> ({
    %22 = "arith.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
    %23:2 = "async.execute"() <{operandSegmentSizes = array<i32: 0, 0>}> ({
      "async.yield"(%22) : (f32) -> ()
    }) : () -> (!async.token, !async.value<f32>)
    "func.return"(%23#0) : (!async.token) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (!async.value<f32>, !async.value<f32>), sym_name = "return_async_values"}> ({
    %19:3 = "async.execute"() <{operandSegmentSizes = array<i32: 0, 0>}> ({
      %20 = "arith.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
      %21 = "arith.constant"() <{value = 2.000000e+00 : f32}> : () -> f32
      "async.yield"(%20, %21) : (f32, f32) -> ()
    }) : () -> (!async.token, !async.value<f32>, !async.value<f32>)
    "func.return"(%19#1, %19#2) : (!async.value<f32>, !async.value<f32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!async.token) -> !async.token, sym_name = "async_token_dependencies"}> ({
  ^bb0(%arg9: !async.token):
    %18 = "async.execute"(%arg9) <{operandSegmentSizes = array<i32: 1, 0>}> ({
      "async.yield"() : () -> ()
    }) : (!async.token) -> !async.token
    "func.return"(%18) : (!async.token) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!async.value<f32>) -> !async.token, sym_name = "async_value_operands"}> ({
  ^bb0(%arg7: !async.value<f32>):
    %17:2 = "async.execute"(%arg7) <{operandSegmentSizes = array<i32: 0, 1>}> ({
    ^bb0(%arg8: f32):
      "async.yield"(%arg8) : (f32) -> ()
    }) : (!async.value<f32>) -> (!async.token, !async.value<f32>)
    "func.return"(%17#0) : (!async.token) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!async.token, !async.value<f32>) -> !async.token, sym_name = "async_token_and_value_operands"}> ({
  ^bb0(%arg4: !async.token, %arg5: !async.value<f32>):
    %16:2 = "async.execute"(%arg4, %arg5) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg6: f32):
      "async.yield"(%arg6) : (f32) -> ()
    }) : (!async.token, !async.value<f32>) -> (!async.token, !async.value<f32>)
    "func.return"(%16#0) : (!async.token) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "empty_tokens_or_values_operands"}> ({
    %11 = "async.execute"() <{operandSegmentSizes = array<i32: 0, 0>}> ({
      "async.yield"() : () -> ()
    }) : () -> !async.token
    %12 = "async.execute"() <{operandSegmentSizes = array<i32: 0, 0>}> ({
      "async.yield"() : () -> ()
    }) : () -> !async.token
    %13 = "async.execute"() <{operandSegmentSizes = array<i32: 0, 0>}> ({
      "async.yield"() : () -> ()
    }) : () -> !async.token
    %14 = "async.execute"() <{operandSegmentSizes = array<i32: 0, 0>}> ({
      "async.yield"() : () -> ()
    }) : () -> !async.token
    %15 = "async.execute"() <{operandSegmentSizes = array<i32: 0, 0>}> ({
      "async.yield"() : () -> ()
    }) : () -> !async.token
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!async.token) -> (), sym_name = "await_token"}> ({
  ^bb0(%arg3: !async.token):
    "async.await"(%arg3) : (!async.token) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!async.value<f32>) -> f32, sym_name = "await_value"}> ({
  ^bb0(%arg2: !async.value<f32>):
    %10 = "async.await"(%arg2) : (!async.value<f32>) -> f32
    "func.return"(%10) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!async.token, !async.value<f32>) -> index, sym_name = "create_group_and_await_all"}> ({
  ^bb0(%arg0: !async.token, %arg1: !async.value<f32>):
    %5 = "arith.constant"() <{value = 2 : index}> : () -> index
    %6 = "async.create_group"(%5) : (index) -> !async.group
    %7 = "async.add_to_group"(%arg0, %6) : (!async.token, !async.group) -> index
    %8 = "async.add_to_group"(%arg1, %6) : (!async.value<f32>, !async.group) -> index
    "async.await_all"(%6) : (!async.group) -> ()
    %9 = "arith.addi"(%7, %8) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
    "func.return"(%9) : (index) -> ()
  }) : () -> ()
  "async.func"() <{function_type = () -> !async.token, sym_name = "async_func_return_token"}> ({
    "async.return"() : () -> ()
  }) : () -> ()
  "async.func"() <{function_type = () -> !async.value<i32>, sym_name = "async_func_return_value"}> ({
    %4 = "arith.constant"() <{value = 42 : i32}> : () -> i32
    "async.return"(%4) : (i32) -> ()
  }) : () -> ()
  "async.func"() <{function_type = () -> (!async.token, !async.value<i32>), sym_name = "async_func_return_optional_token"}> ({
    %3 = "arith.constant"() <{value = 42 : i32}> : () -> i32
    "async.return"(%3) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "async_call"}> ({
    %0 = "async.call"() <{callee = @async_func_return_token}> : () -> !async.token
    %1 = "async.call"() <{callee = @async_func_return_value}> : () -> !async.value<i32>
    %2:2 = "async.call"() <{callee = @async_func_return_optional_token}> : () -> (!async.token, !async.value<i32>)
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept async_dialect_cover_2 {
            input: r#"func.func @f() {
  %r = "async.runtime.num_worker_threads"() : () -> index
  return
}
"#,
            custom: r#"module {
  func.func @f() {
    %0 = async.runtime.num_worker_threads : index
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "f"}> ({
    %0 = "async.runtime.num_worker_threads"() : () -> index
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify async_rule_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, memref<1xf32>) -> (), sym_name = "async_group_await_all"}> ({
  ^bb0(%arg0: f32, %arg1: memref<1xf32>):
    %0 = "arith.constant"() <{value = 1 : index}> : () -> index
    %1 = "async.create_group"(%0) : (index) -> !async.group
    %2 = "async.execute"() <{operandSegmentSizes = array<i32: 0, 0>}> ({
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
            error: r#"'async.execute' op region #0 ('bodyRegion') failed to verify constraint: region with 1 blocks"#,
        }
        reject_verify async_rule_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, memref<1xf32>) -> (), sym_name = "async_group_await_all"}> ({
  ^bb0(%arg0: f32, %arg1: memref<1xf32>):
    %0 = "arith.constant"() <{value = 1 : index}> : () -> index
    %1 = "async.create_group"(%0) : (index) -> !async.group
    "async.yield"() : () -> ()
    %2 = "async.execute"() <{operandSegmentSizes = array<i32: 0, 0>}> ({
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
            error: r#"'async.yield' op expects parent op 'async.execute'"#,
        }
        reject_verify async_rule_cover_2 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!async.token) -> !async.token, sym_name = "identity_token"}> ({
  ^bb0(%arg11: !async.token):
    "func.return"(%arg11) : (!async.token) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!async.value<f32>) -> !async.value<f32>, sym_name = "identity_value"}> ({
  ^bb0(%arg10: !async.value<f32>):
    "func.return"(%arg10) : (!async.value<f32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> !async.token, sym_name = "empty_async_execute"}> ({
    %26 = "async.execute"() <{operandSegmentSizes = array<i32: 0, 0>}> ({
      "async.yield"() : () -> ()
    }) : () -> !async.token
    "func.return"(%26) : (!async.token) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> !async.value<f32>, sym_name = "return_async_value"}> ({
    %24:2 = "async.execute"() <{operandSegmentSizes = array<i32: 0, 0>}> ({
      %25 = "arith.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
      "async.yield"(%25) : (f32) -> ()
    }) : () -> (!async.token, !async.value<f32>)
    "func.return"(%24#1) : (!async.value<f32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> !async.token, sym_name = "return_captured_value"}> ({
    %22 = "arith.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
    %23:2 = "async.execute"() <{operandSegmentSizes = array<i32: 0, 0>}> ({
      "async.yield"(%22) : (f32) -> ()
    }) : () -> (!async.token, !async.value<f32>)
    "func.return"(%23#0) : (!async.token) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (!async.value<f32>, !async.value<f32>), sym_name = "return_async_values"}> ({
    %19:3 = "async.execute"() <{operandSegmentSizes = array<i32: 0, 0>}> ({
      %20 = "arith.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
      %21 = "arith.constant"() <{value = 2.000000e+00 : f32}> : () -> f32
      "async.yield"(%20, %21) : (f32, f32) -> ()
    }) : () -> (!async.token, !async.value<f32>, !async.value<f32>)
    "func.return"(%19#1, %19#2) : (!async.value<f32>, !async.value<f32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!async.token) -> !async.token, sym_name = "async_token_dependencies"}> ({
  ^bb0(%arg9: !async.token):
    %18 = "async.execute"(%arg9) <{operandSegmentSizes = array<i32: 1, 0>}> ({
      "async.yield"() : () -> ()
    }) : (!async.token) -> !async.token
    "func.return"(%18) : (!async.token) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!async.value<f32>) -> !async.token, sym_name = "async_value_operands"}> ({
  ^bb0(%arg7: !async.value<f32>):
    %17:2 = "async.execute"(%arg7) <{operandSegmentSizes = array<i32: 0, 1>}> ({
    ^bb0(%arg8: f32):
      "async.yield"(%arg8) : (f32) -> ()
    }) : (!async.value<f32>) -> (!async.token, !async.value<f32>)
    "func.return"(%17#0) : (!async.token) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!async.token, !async.value<f32>) -> !async.token, sym_name = "async_token_and_value_operands"}> ({
  ^bb0(%arg4: !async.token, %arg5: !async.value<f32>):
    %16:2 = "async.execute"(%arg4, %arg5) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg6: f32):
      "async.yield"(%arg6) : (f32) -> ()
    }) : (!async.token, !async.value<f32>) -> (!async.token, !async.value<f32>)
    "func.return"(%16#0) : (!async.token) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "empty_tokens_or_values_operands"}> ({
    %11 = "async.execute"() <{operandSegmentSizes = array<i32: 0, 0>}> ({
      "async.yield"() : () -> ()
    }) : () -> !async.token
    %12 = "async.execute"() <{operandSegmentSizes = array<i32: 0, 0>}> ({
      "async.yield"() : () -> ()
    }) : () -> !async.token
    %13 = "async.execute"() <{operandSegmentSizes = array<i32: 0, 0>}> ({
      "async.yield"() : () -> ()
    }) : () -> !async.token
    %14 = "async.execute"() <{operandSegmentSizes = array<i32: 0, 0>}> ({
      "async.yield"() : () -> ()
    }) : () -> !async.token
    %15 = "async.execute"() <{operandSegmentSizes = array<i32: 0, 0>}> ({
      "async.yield"() : () -> ()
    }) : () -> !async.token
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!async.token) -> (), sym_name = "await_token"}> ({
  ^bb0(%arg3: !async.token):
    "async.await"(%arg3) : (!async.token) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!async.value<f32>) -> f32, sym_name = "await_value"}> ({
  ^bb0(%arg2: !async.value<f32>):
    %10 = "async.await"(%arg2) : (!async.value<f32>) -> f32
    "func.return"(%10) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!async.token, !async.value<f32>) -> index, sym_name = "create_group_and_await_all"}> ({
  ^bb0(%arg0: !async.token, %arg1: !async.value<f32>):
    %5 = "arith.constant"() <{value = 2 : index}> : () -> index
    %6 = "async.create_group"(%5) : (index) -> !async.group
    %7 = "async.add_to_group"(%arg0, %6) : (!async.token, !async.group) -> index
    %8 = "async.add_to_group"(%arg1, %6) : (!async.value<f32>, !async.group) -> index
    "async.await_all"(%6) : (!async.group) -> ()
    %9 = "arith.addi"(%7, %8) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
    "func.return"(%9) : (index) -> ()
  }) : () -> ()
  "async.func"() <{function_type = () -> !async.token, sym_name = "async_func_return_token"}> ({
  }) : () -> ()
  "async.func"() <{function_type = () -> !async.value<i32>, sym_name = "async_func_return_value"}> ({
    %4 = "arith.constant"() <{value = 42 : i32}> : () -> i32
    "async.return"(%4) : (i32) -> ()
  }) : () -> ()
  "async.func"() <{function_type = () -> (!async.token, !async.value<i32>), sym_name = "async_func_return_optional_token"}> ({
    %3 = "arith.constant"() <{value = 42 : i32}> : () -> i32
    "async.return"(%3) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "async_call"}> ({
    %0 = "async.call"() <{callee = @async_func_return_token}> : () -> !async.token
    %1 = "async.call"() <{callee = @async_func_return_value}> : () -> !async.value<i32>
    %2:2 = "async.call"() <{callee = @async_func_return_optional_token}> : () -> (!async.token, !async.value<i32>)
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'async.func' op symbol declaration cannot have public visibility"#,
        }
        reject_verify async_rule_cover_3 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!async.token) -> !async.token, sym_name = "identity_token"}> ({
  ^bb0(%arg11: !async.token):
    "func.return"(%arg11) : (!async.token) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!async.value<f32>) -> !async.value<f32>, sym_name = "identity_value"}> ({
  ^bb0(%arg10: !async.value<f32>):
    "func.return"(%arg10) : (!async.value<f32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> !async.token, sym_name = "empty_async_execute"}> ({
    %26 = "async.execute"() <{operandSegmentSizes = array<i32: 0, 0>}> ({
      "async.yield"() : () -> ()
    }) : () -> !async.token
    "func.return"(%26) : (!async.token) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> !async.value<f32>, sym_name = "return_async_value"}> ({
    %24:2 = "async.execute"() <{operandSegmentSizes = array<i32: 0, 0>}> ({
      %25 = "arith.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
      "async.yield"(%25) : (f32) -> ()
    }) : () -> (!async.token, !async.value<f32>)
    "func.return"(%24#1) : (!async.value<f32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> !async.token, sym_name = "return_captured_value"}> ({
    %22 = "arith.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
    %23:2 = "async.execute"() <{operandSegmentSizes = array<i32: 0, 0>}> ({
      "async.yield"(%22) : (f32) -> ()
    }) : () -> (!async.token, !async.value<f32>)
    "func.return"(%23#0) : (!async.token) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (!async.value<f32>, !async.value<f32>), sym_name = "return_async_values"}> ({
    %19:3 = "async.execute"() <{operandSegmentSizes = array<i32: 0, 0>}> ({
      %20 = "arith.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
      %21 = "arith.constant"() <{value = 2.000000e+00 : f32}> : () -> f32
      "async.yield"(%20, %21) : (f32, f32) -> ()
    }) : () -> (!async.token, !async.value<f32>, !async.value<f32>)
    "func.return"(%19#1, %19#2) : (!async.value<f32>, !async.value<f32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!async.token) -> !async.token, sym_name = "async_token_dependencies"}> ({
  ^bb0(%arg9: !async.token):
    %18 = "async.execute"(%arg9) <{operandSegmentSizes = array<i32: 1, 0>}> ({
      "async.yield"() : () -> ()
    }) : (!async.token) -> !async.token
    "func.return"(%18) : (!async.token) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!async.value<f32>) -> !async.token, sym_name = "async_value_operands"}> ({
  ^bb0(%arg7: !async.value<f32>):
    %17:2 = "async.execute"(%arg7) <{operandSegmentSizes = array<i32: 0, 1>}> ({
    ^bb0(%arg8: f32):
      "async.yield"(%arg8) : (f32) -> ()
    }) : (!async.value<f32>) -> (!async.token, !async.value<f32>)
    "func.return"(%17#0) : (!async.token) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!async.token, !async.value<f32>) -> !async.token, sym_name = "async_token_and_value_operands"}> ({
  ^bb0(%arg4: !async.token, %arg5: !async.value<f32>):
    %16:2 = "async.execute"(%arg4, %arg5) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg6: f32):
      "async.yield"(%arg6) : (f32) -> ()
    }) : (!async.token, !async.value<f32>) -> (!async.token, !async.value<f32>)
    "func.return"(%16#0) : (!async.token) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "empty_tokens_or_values_operands"}> ({
    %11 = "async.execute"() <{operandSegmentSizes = array<i32: 0, 0>}> ({
      "async.yield"() : () -> ()
    }) : () -> !async.token
    %12 = "async.execute"() <{operandSegmentSizes = array<i32: 0, 0>}> ({
      "async.yield"() : () -> ()
    }) : () -> !async.token
    %13 = "async.execute"() <{operandSegmentSizes = array<i32: 0, 0>}> ({
      "async.yield"() : () -> ()
    }) : () -> !async.token
    %14 = "async.execute"() <{operandSegmentSizes = array<i32: 0, 0>}> ({
      "async.yield"() : () -> ()
    }) : () -> !async.token
    %15 = "async.execute"() <{operandSegmentSizes = array<i32: 0, 0>}> ({
      "async.yield"() : () -> ()
    }) : () -> !async.token
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!async.token) -> (), sym_name = "await_token"}> ({
  ^bb0(%arg3: !async.token):
    "async.await"(%arg3) : (!async.token) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!async.value<f32>) -> f32, sym_name = "await_value"}> ({
  ^bb0(%arg2: !async.value<f32>):
    %10 = "async.await"(%arg2) : (!async.value<f32>) -> f32
    "func.return"(%10) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!async.token, !async.value<f32>) -> index, sym_name = "create_group_and_await_all"}> ({
  ^bb0(%arg0: !async.token, %arg1: !async.value<f32>):
    %5 = "arith.constant"() <{value = 2 : index}> : () -> index
    %6 = "async.create_group"(%5) : (index) -> !async.group
    %7 = "async.add_to_group"(%arg0, %6) : (!async.token, !async.group) -> index
    %8 = "async.add_to_group"(%arg1, %6) : (!async.value<f32>, !async.group) -> index
    "async.await_all"(%6) : (!async.group) -> ()
    %9 = "arith.addi"(%7, %8) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
    "func.return"(%9) : (index) -> ()
  }) : () -> ()
  %outer_v = "arith.constant"() <{value = 0 : i32}> : () -> i32
  "async.func"() <{function_type = () -> !async.token, sym_name = "async_func_return_token"}> ({
    %outer_u = "arith.addi"(%outer_v, %outer_v) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
    "async.return"() : () -> ()
  }) : () -> ()
  "async.func"() <{function_type = () -> !async.value<i32>, sym_name = "async_func_return_value"}> ({
    %4 = "arith.constant"() <{value = 42 : i32}> : () -> i32
    "async.return"(%4) : (i32) -> ()
  }) : () -> ()
  "async.func"() <{function_type = () -> (!async.token, !async.value<i32>), sym_name = "async_func_return_optional_token"}> ({
    %3 = "arith.constant"() <{value = 42 : i32}> : () -> i32
    "async.return"(%3) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "async_call"}> ({
    %0 = "async.call"() <{callee = @async_func_return_token}> : () -> !async.token
    %1 = "async.call"() <{callee = @async_func_return_value}> : () -> !async.value<i32>
    %2:2 = "async.call"() <{callee = @async_func_return_optional_token}> : () -> (!async.token, !async.value<i32>)
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'arith.addi' op using value defined outside the region"#,
        }
    }
}
