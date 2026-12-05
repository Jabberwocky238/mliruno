//! mlirpass's side of MLIR 23.1.5's `amdgpu` dialect: the canonicalization patterns of its ops
//! (one file each, sharing `_canonicalize.rs`); no folds, no constants made

use mlircontext::Contains;
use mlirformat::amdgpu::{RawBufferLoadOp, RawBufferStoreOp, RawBufferAtomicFaddOp, RawBufferAtomicFmaxOp, RawBufferAtomicSmaxOp, RawBufferAtomicUminOp, RawBufferAtomicCmpswapOp, LDSBarrierOp, MemoryCounterWaitOp, GatherToLDSOp, GlobalLoadAsyncToLDSOp, ScaledMFMAOp};
use mlirformat::{memref, vector};

use crate::rewrite::{BothPatterns, Canonicalize, DialectRewrites, NoConstants};

mod _canonicalize;
mod gather_to_lds;
mod global_load_async_to_lds;
mod lds_barrier;
mod memory_counter_wait;
mod raw_buffer_atomic_cmpswap;
mod raw_buffer_atomic_fadd;
mod raw_buffer_atomic_fmax;
mod raw_buffer_atomic_smax;
mod raw_buffer_atomic_umin;
mod raw_buffer_load;
mod raw_buffer_store;
mod scaled_mfma;

use _canonicalize::AmdgpuRegistry;

impl<'a, O> DialectRewrites<'a, O> for mlirformat::amdgpu::AmdgpuDialect<'a>
where
    O: AmdgpuRegistry<'a> + Contains<RawBufferLoadOp<'a>> + Contains<RawBufferStoreOp<'a>> + Contains<RawBufferAtomicFaddOp<'a>> + Contains<RawBufferAtomicFmaxOp<'a>> + Contains<RawBufferAtomicSmaxOp<'a>> + Contains<RawBufferAtomicUminOp<'a>> + Contains<RawBufferAtomicCmpswapOp<'a>> + Contains<LDSBarrierOp<'a>> + Contains<MemoryCounterWaitOp<'a>> + Contains<GatherToLDSOp<'a>> + Contains<GlobalLoadAsyncToLDSOp<'a>> + Contains<ScaledMFMAOp<'a>> + Contains<memref::CastOp<'a>> + Contains<vector::InsertOp<'a>> + Contains<vector::ExtractOp<'a>> + Contains<vector::ShapeCastOp<'a>> + Contains<vector::ExtractStridedSliceOp<'a>>,
{
    type Folds = ();
    type Canonicalizations = BothPatterns<<RawBufferLoadOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<RawBufferStoreOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<RawBufferAtomicFaddOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<RawBufferAtomicFmaxOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<RawBufferAtomicSmaxOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<RawBufferAtomicUminOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<RawBufferAtomicCmpswapOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<LDSBarrierOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<MemoryCounterWaitOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<GatherToLDSOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<GlobalLoadAsyncToLDSOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<ScaledMFMAOp<'a> as Canonicalize<'a, O>>::Patterns, ()>>>>>>>>>>>>;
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
mlirpass::interfaces!(mlirformat::amdgpu::AmdgpuDialect {});
