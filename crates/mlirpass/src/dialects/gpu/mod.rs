//! mlirpass's side of MLIR 23.1.5's `gpu` dialect: the folds of its ops and its canonicalization
//! patterns (one file per op, sharing `_canonicalize.rs`); its folds make no constants

use mlirformat::gpu::{AllReduceOp, BarrierOp, LaunchOp, MemcpyOp, MemsetOp, SubgroupBroadcastOp, SubgroupReduceOp, WaitOp};

use crate::rewrite::{BothPatterns, Canonicalize, DialectRewrites, NoConstants};

mod _canonicalize;
mod all_reduce;
mod barrier;
mod launch;
mod memcpy;
mod memset;
mod subgroup_broadcast;
mod subgroup_reduce;
mod wait;
mod transforms;

use _canonicalize::{GpuRegistry, SimplifyDimOfAllocOp};
#[cfg(all(feature = "dialect.memref", feature = "dialect.affine"))]
pub use transforms::GpuDecomposeMemrefs;
#[cfg(feature = "dialect.memref")]
pub use transforms::GpuLaunchSinkIndexComputations;
#[cfg(feature = "dialect.arith")]
pub use transforms::GpuKernelOutlining;
pub use transforms::{NvvmAttachTarget, SpirvAttachTarget, XevmAttachTarget};
#[cfg(all(feature = "dialect.memref", feature = "dialect.scf", feature = "dialect.vector"))]
pub use transforms::GpuEliminateBarriers;

impl<'a, O: GpuRegistry<'a>> DialectRewrites<'a, O> for mlirformat::gpu::GpuDialect<'a> {
    type Folds = (AllReduceOp<'a>, (SubgroupReduceOp<'a>, (SubgroupBroadcastOp<'a>, (MemcpyOp<'a>, (MemsetOp<'a>, ())))));
    type Canonicalizations = BothPatterns<
        <LaunchOp<'a> as Canonicalize<'a, O>>::Patterns,
        BothPatterns<<BarrierOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<MemcpyOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<WaitOp<'a> as Canonicalize<'a, O>>::Patterns, (SimplifyDimOfAllocOp, ())>>>,
    >;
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
mlirpass::interfaces!(mlirformat::gpu::GpuDialect {});
