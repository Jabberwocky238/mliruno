//! linalg 方言（自旧 mliruno 搬入）。命名 op（matmul、fill、copy ..）由专用宏 `#[mlir::linalg_named]` 生成，
//! 其余 op 用标准 `#[mlir::op]`。注册哪些 op 由使用者负责。

#[allow(unused_imports)]
use mlircontext::{Attribute, Context, IntoStatic, RegionId, Type, ValueId};

#[allow(unused_imports)]
use crate::{mlir, Cursor, IRParse, IRPrint, ParseError, Printer, SsaCfg};

#[mlir::dialect("linalg")]
pub struct LinalgDialect;

mod builder;
mod named;

mod copy;
mod fill;
mod matmul;
mod yield_;

pub use builder::{RegionBuilder, Typed};
pub use named::{is_default_maps, maps_attr, parse as parse_named, print as print_named, Named};

pub use copy::Copy;
pub use fill::Fill;
pub use matmul::Matmul;
pub use yield_::Yield;
