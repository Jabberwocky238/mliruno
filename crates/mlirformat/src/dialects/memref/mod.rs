//! memref 方言（自旧 mliruno 搬入，op 由 `#[mlir::op]` 生成）。注册哪些 op 由使用者负责：
//! `MemrefDialect::default()` 后逐个 `register_op`。

#[allow(unused_imports)]
use mlircontext::{Attribute, BlockId, Context, IntoStatic, RegionId, Shaped, ShapedKind, Type, ValueId};

#[allow(unused_imports)]
use crate::{mlir, Cursor, IRParse, IRPrint, ParseError, Printer, SsaCfg};

#[mlir::dialect("memref")]
pub struct MemrefDialect;

/// `memref.atomic_rmw` 的运算（MLIR 的 `arith::AtomicRMWKind`）
#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[allow(non_camel_case_types)]
pub enum AtomicRMWKind {
    addf,
    addi,
    andi,
    assign,
    maximumf,
    maxnumf,
    maxs,
    maxu,
    minimumf,
    minnumf,
    mins,
    minu,
    mulf,
    muli,
    ori,
    xori,
}

mod alloca;
mod alloca_scope;
mod alloca_scope_return;
mod assume_alignment;
mod atomic_rmw;
mod atomic_yield;
mod cast;
mod collapse_shape;
mod copy;
mod dealloc;
mod dim;
mod distinct_objects;
mod dma_start;
mod dma_wait;
mod expand_shape;
mod extract_aligned_pointer_as_index;
mod extract_strided_metadata;
mod generic_atomic_rmw;
mod get_global;
mod global;
mod load;
mod memory_space_cast;
mod op_alloc;
mod op_rank;
mod prefetch;
mod realloc;
mod reinterpret_cast;
mod reshape;
mod store;
mod subview;
mod transpose;
mod view;

pub use alloca::AllocaOp;
pub use alloca_scope::AllocaScopeOp;
pub use alloca_scope_return::AllocaScopeReturnOp;
pub use assume_alignment::AssumeAlignmentOp;
pub use atomic_rmw::AtomicRMWOp;
pub use atomic_yield::AtomicYieldOp;
pub use cast::CastOp;
pub use collapse_shape::CollapseShapeOp;
pub use copy::CopyOp;
pub use dealloc::DeallocOp;
pub use dim::DimOp;
pub use distinct_objects::DistinctObjectsOp;
pub use dma_start::DmaStartOp;
pub use dma_wait::DmaWaitOp;
pub use expand_shape::ExpandShapeOp;
pub use extract_aligned_pointer_as_index::ExtractAlignedPointerAsIndexOp;
pub use extract_strided_metadata::ExtractStridedMetadataOp;
pub use generic_atomic_rmw::GenericAtomicRMWOp;
pub use get_global::GetGlobalOp;
pub use global::GlobalOp;
pub use load::LoadOp;
pub use memory_space_cast::MemorySpaceCastOp;
pub use op_alloc::AllocOp;
pub use op_rank::RankOp;
pub use prefetch::PrefetchOp;
pub use realloc::ReallocOp;
pub use reinterpret_cast::ReinterpretCastOp;
pub use reshape::ReshapeOp;
pub use store::StoreOp;
pub use subview::SubViewOp;
pub use transpose::TransposeOp;
pub use view::ViewOp;
