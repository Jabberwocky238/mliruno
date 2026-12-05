//! mlirpass's side of MLIR 23.1.5's `memref` dialect: the folds of its ops and its canonicalization
//! patterns (one file per op, sharing `_canonicalize.rs`); its constants are arith's

use mlirformat::memref;

use crate::dialects::arith::ArithConstants;
use crate::rewrite::{BothPatterns, Canonicalize, DialectRewrites};

mod _canonicalize;
mod _cast_consumer;
mod _slots;
mod alloca;
mod alloca_scope;
mod assume_alignment;
mod atomic_rmw;
mod cast;
mod collapse_shape;
mod copy;
mod dealloc;
mod dim;
mod expand_shape;
#[cfg(all(feature = "dialect.arith", feature = "dialect.scf"))]
mod expand_realloc;
#[cfg(feature = "dialect.arith")]
mod expand_ops;
mod extract_strided_metadata;
mod load;
mod memory_space_cast;
mod op_alloc;
mod op_rank;
mod prefetch;
mod realloc;
mod reinterpret_cast;
mod store;
mod subview;
mod transpose;
mod view;

use _canonicalize::MemrefRegistry;
#[cfg(all(feature = "dialect.arith", feature = "dialect.scf"))]
pub use expand_realloc::ExpandRealloc;
#[cfg(feature = "dialect.arith")]
pub use expand_ops::{ExpandOps, MemRefReshapeOpConverter};
pub(crate) use _slots::{subelement_index_map, type_at_index};
pub(super) use _cast_consumer::bubble_down_in_place;

impl<'a, O: MemrefRegistry<'a>> DialectRewrites<'a, O> for mlirformat::memref::MemrefDialect<'a> {
    type Folds = (memref::AssumeAlignmentOp<'a>, (memref::LoadOp<'a>, (memref::CastOp<'a>, (memref::DeallocOp<'a>, (memref::PrefetchOp<'a>, (memref::StoreOp<'a>, (memref::AtomicRMWOp<'a>, (memref::CopyOp<'a>, (memref::DimOp<'a>, (memref::RankOp<'a>, (memref::MemorySpaceCastOp<'a>, (memref::ReinterpretCastOp<'a>, (memref::ExpandShapeOp<'a>, (memref::CollapseShapeOp<'a>, (memref::SubViewOp<'a>, (memref::ViewOp<'a>, (memref::ExtractStridedMetadataOp<'a>, (memref::TransposeOp<'a>, ()))))))))))))))))));
    type Canonicalizations = BothPatterns<<memref::AllocaOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<memref::AllocaScopeOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<memref::CollapseShapeOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<memref::CopyOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<memref::DimOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<memref::ExpandShapeOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<memref::AllocOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<memref::ReallocOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<memref::ReinterpretCastOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<memref::SubViewOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<memref::ViewOp<'a> as Canonicalize<'a, O>>::Patterns, ()>>>>>>>>>>>;
    type Constants = ArithConstants;

    // upstream's inliner interface of the dialect: its ops may be inlined anywhere

    fn is_legal_to_inline_op(_: &mlircontext::SSA<'a, O>, _: mlircontext::OpId, _: mlircontext::RegionId, _: bool) -> bool {
        true
    }

    fn is_legal_to_inline_region(_: &mlircontext::SSA<'a, O>, _: mlircontext::RegionId, _: mlircontext::RegionId, _: bool) -> bool {
        true
    }
}

// The dialect's ops of mlirpass's interfaces
mlirpass::interfaces!(mlirformat::memref::MemrefDialect {
    PromotableAllocationOpInterface(AllocaOp),
    PromotableMemOpInterface(LoadOp, StoreOp),
    DestructurableAllocationOpInterface(AllocaOp),
    SafeMemorySlotAccessOpInterface(LoadOp, StoreOp),
    DestructurableAccessorOpInterface(LoadOp, StoreOp),
    MemorySpaceCastConsumerOpInterface(LoadOp, StoreOp, AssumeAlignmentOp, CastOp, ReinterpretCastOp, ExpandShapeOp, CollapseShapeOp, ReshapeOp, SubViewOp, TransposeOp, ViewOp, AtomicRMWOp)
});
