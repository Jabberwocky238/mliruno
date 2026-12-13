use super::*;

/// gets the number of threads in the threadpool from the runtime
#[mlir::op(
    "async.runtime.num_worker_threads",
    format = "attr-dict `:` type($result)"
)]
pub struct RuntimeNumWorkerThreadsOp {
    pub result: Type<'static>,
}
