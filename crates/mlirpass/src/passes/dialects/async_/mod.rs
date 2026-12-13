//! async 方言的 pass

mod parallel_for;
mod to_runtime;

pub use parallel_for::AsyncParallelFor;
pub use to_runtime::{AsyncFuncToAsyncRuntime, AsyncToAsyncRuntime};
