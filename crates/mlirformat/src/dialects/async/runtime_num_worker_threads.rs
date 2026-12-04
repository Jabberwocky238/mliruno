#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `async.runtime.num_worker_threads`: gets the number of threads in the threadpool from the runtime
///
/// The `async.runtime.num_worker_threads` operation gets the number of threads
/// in the threadpool from the runtime.
#[mlir::op("async.runtime.num_worker_threads", format = "attr-dict `:` type($result)", results(result), kinds(results = [K::Index]))]
pub struct RuntimeNumWorkerThreadsOp<'a> {
    #[dtype(is = index)]
    pub result: Type<'a>,
}
