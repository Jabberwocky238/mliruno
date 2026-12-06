//! tensor 方言（自旧 mliruno 搬入，op 由 `#[mlir::op]` 生成）。注册哪些 op 由使用者负责：
//! `TensorDialect::default()` 后逐个 `register_op`。

#[allow(unused_imports)]
use mlircontext::{Attribute, BlockId, Context, IntoStatic, RegionId, Type, ValueId};

#[allow(unused_imports)]
use crate::{mlir, Cursor, IRParse, IRPrint, ParseError, Printer, SsaCfg};

#[mlir::dialect("tensor")]
pub struct TensorDialect;

mod bitcast;
mod cast;
mod collapse_shape;
mod concat;
mod dim;
mod empty;
mod expand_shape;
mod extract;
mod extract_slice;
mod from_elements;
mod gather;
mod generate;
mod insert;
mod insert_slice;
mod pad;
mod parallel_insert_slice;
mod rank;
mod reshape;
mod scatter;
mod splat;
mod yield_;

pub use bitcast::BitcastOp;
pub use cast::CastOp;
pub use collapse_shape::CollapseShapeOp;
pub use concat::ConcatOp;
pub use dim::DimOp;
pub use empty::EmptyOp;
pub use expand_shape::ExpandShapeOp;
pub use extract::ExtractOp;
pub use extract_slice::ExtractSliceOp;
pub use from_elements::FromElementsOp;
pub use gather::GatherOp;
pub use generate::GenerateOp;
pub use insert::InsertOp;
pub use insert_slice::InsertSliceOp;
pub use pad::PadOp;
pub use parallel_insert_slice::ParallelInsertSliceOp;
pub use rank::RankOp;
pub use reshape::ReshapeOp;
pub use scatter::ScatterOp;
pub use splat::SplatOp;
pub use yield_::YieldOp;
