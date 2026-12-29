//! async 方言（按上游 AsyncOps.td 由 td_dialect.py 生成；上游手写 parse/print 的 op 手写在各自文件里）。
//! 注册哪些 op 由使用者负责。模块名 `async_` 避开关键字，方言名是 `async`。

#[allow(unused_imports)]
use alloc::string::String;
#[allow(unused_imports)]
use alloc::vec::Vec;

#[allow(unused_imports)]
use mlircontext::{BlockId, RegionId, Ty, ValueId, TypeTrait};

#[allow(unused_imports)]
use crate::mlir;

mod types;
pub use types::{CoroHandleType, CoroIdType, CoroStateType, GroupType, TokenType, ValueType};

#[mlir::dialect(
    "async",
    types(
        CoroHandleType,
        CoroIdType,
        CoroStateType,
        GroupType,
        TokenType,
        ValueType
    )
)]
pub struct AsyncDialect;

impl AsyncDialect {
    /// 注册了本方言全部 op 的方言（`dialect!(Async)` 转调这里）；`default()` 是空表。
    pub fn all() -> Self {
        use crate::Dialect as _;
        let mut d = Self::default();
        d.register_op::<AddToGroupOp>();
        d.register_op::<AwaitAllOp>();
        d.register_op::<AwaitOp>();
        d.register_op::<CallOp>();
        d.register_op::<CoroBeginOp>();
        d.register_op::<CoroEndOp>();
        d.register_op::<CoroFreeOp>();
        d.register_op::<CoroIdOp>();
        d.register_op::<CoroSaveOp>();
        d.register_op::<CoroSuspendOp>();
        d.register_op::<CreateGroupOp>();
        d.register_op::<ExecuteOp>();
        d.register_op::<FuncOp>();
        d.register_op::<ReturnOp>();
        d.register_op::<RuntimeAddRefOp>();
        d.register_op::<RuntimeAddToGroupOp>();
        d.register_op::<RuntimeAwaitAndResumeOp>();
        d.register_op::<RuntimeAwaitOp>();
        d.register_op::<RuntimeCreateGroupOp>();
        d.register_op::<RuntimeCreateOp>();
        d.register_op::<RuntimeDropRefOp>();
        d.register_op::<RuntimeIsErrorOp>();
        d.register_op::<RuntimeLoadOp>();
        d.register_op::<RuntimeNumWorkerThreadsOp>();
        d.register_op::<RuntimeResumeOp>();
        d.register_op::<RuntimeSetAvailableOp>();
        d.register_op::<RuntimeSetErrorOp>();
        d.register_op::<RuntimeStoreOp>();
        d.register_op::<YieldOp>();
        d
    }
}

mod add_to_group;
mod await_all;
mod await_;
mod call;
mod coro_begin;
mod coro_end;
mod coro_free;
mod coro_id;
mod coro_save;
mod coro_suspend;
mod create_group;
mod execute;
mod func;
mod return_;
mod runtime_add_ref;
mod runtime_add_to_group;
mod runtime_await_and_resume;
mod runtime_await;
mod runtime_create_group;
mod runtime_create;
mod runtime_drop_ref;
mod runtime_is_error;
mod runtime_load;
mod runtime_num_worker_threads;
mod runtime_resume;
mod runtime_set_available;
mod runtime_set_error;
mod runtime_store;
mod yield_;

pub use add_to_group::AddToGroupOp;
pub use await_all::AwaitAllOp;
pub use await_::AwaitOp;
pub use call::CallOp;
pub use coro_begin::CoroBeginOp;
pub use coro_end::CoroEndOp;
pub use coro_free::CoroFreeOp;
pub use coro_id::CoroIdOp;
pub use coro_save::CoroSaveOp;
pub use coro_suspend::CoroSuspendOp;
pub use create_group::CreateGroupOp;
pub use execute::ExecuteOp;
pub use func::FuncOp;
pub use return_::ReturnOp;
pub use runtime_add_ref::RuntimeAddRefOp;
pub use runtime_add_to_group::RuntimeAddToGroupOp;
pub use runtime_await_and_resume::RuntimeAwaitAndResumeOp;
pub use runtime_await::RuntimeAwaitOp;
pub use runtime_create_group::RuntimeCreateGroupOp;
pub use runtime_create::RuntimeCreateOp;
pub use runtime_drop_ref::RuntimeDropRefOp;
pub use runtime_is_error::RuntimeIsErrorOp;
pub use runtime_load::RuntimeLoadOp;
pub use runtime_num_worker_threads::RuntimeNumWorkerThreadsOp;
pub use runtime_resume::RuntimeResumeOp;
pub use runtime_set_available::RuntimeSetAvailableOp;
pub use runtime_set_error::RuntimeSetErrorOp;
pub use runtime_store::RuntimeStoreOp;
pub use yield_::YieldOp;

use crate::traits::{AsyncFunc, Async_AnyAsyncType, Async_AnyValueOrTokenType, Async_CoroHandleType, Async_CoroIdType, Async_CoroStateType, Async_GroupType, Async_ValueType, Await, ValueOfStorage};
use crate::verifys::AsyncReturn;
#[allow(unused_imports)]
#[cfg(test)]
mod test_verify;
