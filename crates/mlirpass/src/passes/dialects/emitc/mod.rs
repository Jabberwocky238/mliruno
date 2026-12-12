//! emitc 方言的 pass（MLIR `mlir/lib/Dialect/EmitC/Transforms`）

mod wrap_func_in_class;

pub use wrap_func_in_class::WrapFuncInClass;
