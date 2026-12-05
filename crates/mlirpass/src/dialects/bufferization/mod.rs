//! mlirpass's side of MLIR 23.1.5's `bufferization` dialect: the folds of `clone`, `to_buffer`
//! and `to_tensor`, the canonicalization patterns of its ops (one file per op, sharing
//! `_canonicalize.rs`, which has those rooted at `tensor.dim`, `memref.dim` and `memref.load`)

use mlirformat::bufferization::{AllocTensorOp, CloneOp, DeallocOp, ToBufferOp, ToTensorOp};

use crate::rewrite::{BothPatterns, Canonicalize, DialectRewrites, NoConstants};

mod _canonicalize;
mod _view_flow;
mod alloc_tensor;
mod clone;
mod dealloc;
#[cfg(all(feature = "dialect.func", feature = "dialect.memref", feature = "dialect.arith", feature = "dialect.scf"))]
mod promote_buffers;
#[cfg(all(feature = "dialect.func", feature = "dialect.memref", feature = "dialect.arith", feature = "dialect.scf"))]
mod buffer_hoisting;
#[cfg(all(feature = "dialect.func", feature = "dialect.memref", feature = "dialect.arith", feature = "dialect.scf"))]
mod lower_deallocations;
#[cfg(all(feature = "dialect.func", feature = "dialect.memref", feature = "dialect.arith", feature = "dialect.scf"))]
mod dealloc_simplification;
#[cfg(all(feature = "dialect.func", feature = "dialect.memref", feature = "dialect.arith", feature = "dialect.scf"))]
mod optimize_allocation_liveness;
#[cfg(all(feature = "dialect.func", feature = "dialect.memref", feature = "dialect.arith", feature = "dialect.scf", feature = "dialect.cf"))]
mod _liveness;
#[cfg(all(feature = "dialect.func", feature = "dialect.memref", feature = "dialect.arith", feature = "dialect.scf", feature = "dialect.cf"))]
mod ownership_dealloc;
#[cfg(all(feature = "dialect.func", feature = "dialect.memref", feature = "dialect.arith", feature = "dialect.scf", feature = "dialect.cf"))]
mod dealloc_pipeline;
#[cfg(all(feature = "dialect.func", feature = "dialect.memref"))]
mod buffer_results_to_out_params;
#[cfg(all(feature = "dialect.func", feature = "dialect.memref"))]
mod drop_equivalent_buffer_results;
#[cfg(feature = "dialect.tensor")]
mod empty_tensor_to_alloc_tensor;
mod to_buffer;
mod to_tensor;

use _canonicalize::BufferizationRegistry;
#[cfg(all(feature = "dialect.func", feature = "dialect.memref", feature = "dialect.arith", feature = "dialect.scf"))]
pub use promote_buffers::PromoteBuffersToStack;
#[cfg(all(feature = "dialect.func", feature = "dialect.memref", feature = "dialect.arith", feature = "dialect.scf"))]
pub use buffer_hoisting::{BufferHoisting, BufferLoopHoisting};
#[cfg(all(feature = "dialect.func", feature = "dialect.memref", feature = "dialect.arith", feature = "dialect.scf"))]
pub use lower_deallocations::LowerDeallocations;
#[cfg(all(feature = "dialect.func", feature = "dialect.memref", feature = "dialect.arith", feature = "dialect.scf"))]
pub use dealloc_simplification::BufferDeallocationSimplification;
#[cfg(all(feature = "dialect.func", feature = "dialect.memref", feature = "dialect.arith", feature = "dialect.scf"))]
pub use optimize_allocation_liveness::OptimizeAllocationLiveness;
#[cfg(all(feature = "dialect.func", feature = "dialect.memref", feature = "dialect.arith", feature = "dialect.scf", feature = "dialect.cf"))]
pub use ownership_dealloc::OwnershipBasedBufferDeallocation;
#[cfg(all(feature = "dialect.func", feature = "dialect.memref", feature = "dialect.arith", feature = "dialect.scf", feature = "dialect.cf"))]
pub use dealloc_pipeline::BufferDeallocationPipeline;
#[cfg(all(feature = "dialect.func", feature = "dialect.memref"))]
pub use buffer_results_to_out_params::BufferResultsToOutParams;
#[cfg(all(feature = "dialect.func", feature = "dialect.memref"))]
pub use drop_equivalent_buffer_results::DropEquivalentBufferResults;
#[cfg(feature = "dialect.tensor")]
pub use empty_tensor_to_alloc_tensor::EmptyTensorToAllocTensor;

impl<'a, O: BufferizationRegistry<'a>> DialectRewrites<'a, O> for mlirformat::bufferization::BufferizationDialect<'a> {
    type Folds = (CloneOp<'a>, (ToBufferOp<'a>, (ToTensorOp<'a>, ())));
    type Canonicalizations = BothPatterns<<AllocTensorOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<CloneOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<DeallocOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<ToBufferOp<'a> as Canonicalize<'a, O>>::Patterns, <ToTensorOp<'a> as Canonicalize<'a, O>>::Patterns>>>>;
    type Constants = NoConstants;

    // upstream's inliner interface of the dialect: its ops may be inlined anywhere

    fn is_legal_to_inline_op(_: &mlircontext::SSA<'a, O>, _: mlircontext::OpId, _: mlircontext::RegionId, _: bool) -> bool {
        true
    }

    fn is_legal_to_inline_region(_: &mlircontext::SSA<'a, O>, _: mlircontext::RegionId, _: mlircontext::RegionId, _: bool) -> bool {
        true
    }
}

// The dialect's ops of mlirpass's interfaces (none listed yet)
mlirpass::interfaces!(mlirformat::bufferization::BufferizationDialect {});
