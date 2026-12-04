#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `async.runtime.num_worker_threads`: gets the number of threads in the threadpool from the runtime
///
/// The `async.runtime.num_worker_threads` operation gets the number of threads
/// in the threadpool from the runtime.
#[mlir::op(
    "async.runtime.num_worker_threads",
    format = "attr-dict `:` type($result)",
    results(result),
    kinds(results = [K::Index]),
    types("result" = Tp::Index)
)]
pub struct RuntimeNumWorkerThreadsOp<'a> {
    #[dtype(is = index)]
    pub result: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept runtime_num_worker_threads_written {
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
    }
}
