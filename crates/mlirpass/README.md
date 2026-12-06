# mlirpass

English | [中文](README.zh-CN.md)

The IR transformation layer of mliruno; depends on `mlircontext`, `mlirformat` and `moremath`. It covers IR
transformations of any shape.

- `Pass`: each pass is a struct that runs on one op; `PassManager` is itself a `Pass` and can be nested.
- Native parallelism: `PassManager::nest` runs an inner pipeline on a kind of child op; those children are lent out
  as independent IR, processed in parallel by the executor, then returned. Nested ops must be isolated from above
  (as MLIR's `IsolatedFromAbove`).
- Executors: the entry point passes any `moremath::Executor` (`ThreadSingle` / `ThreadMulti`).
