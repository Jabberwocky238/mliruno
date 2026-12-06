//! mliruno 上下文：`Context`（相对单例）与 `Op` / `Dialect` / `Type` / `Attr` 等基础 trait。

mod context;
mod dialect;
mod op;
mod operation;
mod value;

pub use context::Context;
pub use dialect::Dialect;
pub use op::Op;
pub use operation::Operation;
pub use value::{Attr, Type};
