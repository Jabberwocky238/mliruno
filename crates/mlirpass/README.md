# mlirpass

English | [中文](README.zh-CN.md)

The IR transformation layer of mliruno; depends on `mlircontext`, `mlirformat`, `moremath` and the
register allocator `unoalloc`. It covers IR
transformations of any shape.

- `Pass`: each pass is a struct that runs on one op; `PassManager` is itself a `Pass` and can be nested.
- Native parallelism: `PassManager::nest` runs an inner pipeline on a kind of child op; those children are lent out
  as independent IR, processed in parallel by the executor, then returned. Nested ops must be isolated from above
  (as MLIR's `IsolatedFromAbove`).
- Behaviors (`Fold`, `Branch`, `Select`, ...) are traits implemented per op struct and dispatched statically.
- Contents: upstream-style transforms and conversions, an LLVM-style mid-end for the `llvm` dialect (SROA, GVN, loop passes,
  vectorizers, ...), instruction selection, scheduling and register allocation for aarch64, riscv and x86-64.
- Executors: the entry point passes any `functable::Executor` (`SingleThreadExecutor` / `MultiThreadExecutor`).

The x86, aarch64 and riscv instruction selection, scheduling and register allocation are behind the features `dialect-x86`, `dialect-aarch64` and `dialect-riscv`, all off by default.
