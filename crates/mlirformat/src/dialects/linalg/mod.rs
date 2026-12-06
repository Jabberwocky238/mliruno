//! linalg 方言（自旧 mliruno 搬入）。命名 op（matmul、fill、copy ..）由专用宏 `#[mlir::linalg_named]` 生成，
//! 其余 op 用标准 `#[mlir::op]`。注册哪些 op 由使用者负责。

#[allow(unused_imports)]
use mlircontext::{Attribute, Context, Extended, IntoStatic, NamedAttr, RegionId, Str, Type, ValueId};

#[allow(unused_imports)]
use crate::{join_types, mlir, Cursor, IRParse, IRPrint, ParseError, Printer, SsaCfg};

#[mlir::dialect("linalg")]
pub struct LinalgDialect;

mod builder;
mod named;

mod batch_matmul;
mod batch_matvec;
mod batch_mmt4d;
mod batch_reduce_matmul;
mod batch_vecmat;
mod copy;
mod dot;
mod fill;
mod generic;
mod matmul;
mod matvec;
mod mmt4d;
mod quantized_batch_matmul;
mod quantized_matmul;
mod vecmat;
mod yield_;

pub use builder::{RegionBuilder, Typed};
pub use named::{is_default_maps, maps_attr, parse as parse_named, parse_ins_outs, print as print_named, Named};

pub use batch_matmul::BatchMatmul;
pub use batch_matvec::BatchMatvec;
pub use batch_mmt4d::BatchMmt4D;
pub use batch_reduce_matmul::BatchReduceMatmul;
pub use batch_vecmat::BatchVecmat;
pub use copy::Copy;
pub use dot::Dot;
pub use fill::Fill;
pub use generic::Generic;
pub use matmul::Matmul;
pub use matvec::Matvec;
pub use mmt4d::Mmt4D;
pub use quantized_batch_matmul::QuantizedBatchMatmul;
pub use quantized_matmul::QuantizedMatmul;
pub use vecmat::Vecmat;
pub use yield_::Yield;
