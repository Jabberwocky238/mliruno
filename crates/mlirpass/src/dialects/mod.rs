//! mlirpass's side of each dialect of mlirformat, one directory each, under its feature
//! (`builtin` always: every module's root)

#[cfg(any(feature = "dialect.memref", feature = "dialect.tensor"))]
mod _reshape;
#[cfg(any(feature = "dialect.memref", feature = "dialect.tensor"))]
pub(crate) use _reshape::Reshape;
#[cfg(any(feature = "dialect.memref", feature = "dialect.tensor"))]
mod _slice;
#[cfg(any(feature = "dialect.memref", feature = "dialect.tensor"))]
pub(crate) use _slice::{const_index, ofr_dropped, ofr_parts, ofr_split, ofr_subview_type, subview, value_of, SliceRegistry};
#[cfg(feature = "dialect.acc")]
mod acc;
#[cfg(feature = "dialect.affine")]
mod affine;
#[cfg(feature = "dialect.amdgpu")]
mod amdgpu;
#[cfg(feature = "dialect.arith")]
mod arith;
#[cfg(feature = "dialect.arith")]
pub(crate) use arith::Fmf;
#[cfg(feature = "dialect.arm_neon")]
mod arm_neon;
#[cfg(feature = "dialect.arm_sme")]
mod arm_sme;
#[cfg(feature = "dialect.arm_sve")]
mod arm_sve;
#[cfg(feature = "dialect.async")]
mod r#async;
#[cfg(feature = "dialect.bufferization")]
mod bufferization;
mod builtin;
#[cfg(feature = "dialect.cf")]
mod cf;
#[cfg(feature = "dialect.complex")]
mod complex;
#[cfg(feature = "dialect.emitc")]
mod emitc;
#[cfg(feature = "dialect.func")]
mod func;
#[cfg(feature = "dialect.gpu")]
mod gpu;
#[cfg(feature = "dialect.index")]
mod index;
#[cfg(feature = "dialect.irdl")]
mod irdl;
#[cfg(feature = "dialect.linalg")]
mod linalg;
#[cfg(feature = "dialect.llvm")]
mod llvm;
#[cfg(feature = "dialect.llvm")]
pub(crate) use llvm::{subelement_index_map as llvm_subelement_index_map, type_at_index as llvm_type_at_index};
#[cfg(feature = "dialect.math")]
mod math;
#[cfg(feature = "dialect.memref")]
mod memref;
#[cfg(feature = "dialect.memref")]
pub(crate) use memref::{subelement_index_map as memref_subelement_index_map, type_at_index as memref_type_at_index};
#[cfg(feature = "dialect.ml_program")]
mod ml_program;
#[cfg(feature = "dialect.mpi")]
mod mpi;
#[cfg(feature = "dialect.nvgpu")]
mod nvgpu;
#[cfg(feature = "dialect.nvvm")]
mod nvvm;
#[cfg(feature = "dialect.omp")]
mod omp;
#[cfg(feature = "dialect.pdl")]
mod pdl;
#[cfg(feature = "dialect.pdl_interp")]
mod pdl_interp;
#[cfg(feature = "dialect.ptr")]
mod ptr;
#[cfg(feature = "dialect.quant")]
mod quant;
#[cfg(feature = "dialect.rocdl")]
mod rocdl;
#[cfg(feature = "dialect.scf")]
mod scf;
#[cfg(feature = "dialect.shape")]
mod shape;
#[cfg(feature = "dialect.shard")]
mod shard;
#[cfg(feature = "dialect.smt")]
mod smt;
#[cfg(feature = "dialect.sparse_tensor")]
mod sparse_tensor;
#[cfg(feature = "dialect.spirv")]
mod spirv;
#[cfg(feature = "dialect.spirv")]
pub(crate) use spirv::{map_memref_storage, SpirvConfig, SpirvDefaults, SpirvEmulation, SpirvGpu, SpirvMemref, SpirvTypes, TargetEnv};
#[cfg(feature = "dialect.spirv")]
pub use spirv::SpirvCanonicalizeGl;
#[cfg(feature = "dialect.spirv")]
pub use spirv::SpirvRewriteInserts;
#[cfg(feature = "dialect.spirv")]
pub use spirv::SpirvUnifyAliasedResource;
#[cfg(feature = "dialect.spirv")]
pub use spirv::MapMemrefSpirvStorageClass;
#[cfg(feature = "dialect.spirv")]
pub use spirv::SpirvWebgpuPrepare;
#[cfg(feature = "dialect.spirv")]
pub use spirv::SpirvLowerAbiAttrs;
#[cfg(all(feature = "dialect.spirv", feature = "dialect.cf"))]
pub use spirv::ConvertSpirvCfToCf;
#[cfg(feature = "dialect.spirv")]
pub use spirv::DecorateSpirvCompositeTypeLayout;
#[cfg(feature = "dialect.spirv")]
pub use spirv::SpirvPromoteToReplicatedConstants;
#[cfg(all(feature = "dialect.gpu", feature = "dialect.memref", feature = "dialect.affine"))]
pub use gpu::GpuDecomposeMemrefs;
#[cfg(all(feature = "dialect.bufferization", feature = "dialect.tensor"))]
pub use bufferization::EmptyTensorToAllocTensor;
#[cfg(all(feature = "dialect.async", feature = "dialect.cf", feature = "dialect.func", feature = "dialect.arith", feature = "dialect.scf"))]
pub use r#async::AsyncToAsyncRuntime;
#[cfg(all(feature = "dialect.cf", feature = "dialect.scf", feature = "dialect.func", feature = "dialect.arith", feature = "dialect.ub"))]
pub use cf::LiftCfToScf;
#[cfg(all(feature = "dialect.bufferization", feature = "dialect.func"))]
pub use bufferization::DropEquivalentBufferResults;
#[cfg(all(feature = "dialect.bufferization", feature = "dialect.func", feature = "dialect.arith", feature = "dialect.scf"))]
pub use bufferization::PromoteBuffersToStack;
#[cfg(all(feature = "dialect.bufferization", feature = "dialect.func", feature = "dialect.arith", feature = "dialect.scf"))]
pub use bufferization::{BufferHoisting, BufferLoopHoisting};
#[cfg(all(feature = "dialect.bufferization", feature = "dialect.func", feature = "dialect.memref", feature = "dialect.arith", feature = "dialect.scf"))]
pub use bufferization::LowerDeallocations;
#[cfg(all(feature = "dialect.bufferization", feature = "dialect.func", feature = "dialect.memref", feature = "dialect.arith", feature = "dialect.scf"))]
pub use bufferization::OptimizeAllocationLiveness;
#[cfg(all(feature = "dialect.bufferization", feature = "dialect.func", feature = "dialect.memref", feature = "dialect.arith", feature = "dialect.scf", feature = "dialect.cf"))]
pub use bufferization::BufferDeallocationPipeline;
#[cfg(all(feature = "dialect.memref", feature = "dialect.arith", feature = "dialect.scf"))]
pub use memref::ExpandRealloc;
#[cfg(all(feature = "dialect.memref", feature = "dialect.arith"))]
pub use memref::{ExpandOps, MemRefReshapeOpConverter};
#[cfg(all(feature = "dialect.bufferization", feature = "dialect.func", feature = "dialect.memref", feature = "dialect.arith", feature = "dialect.scf"))]
pub use bufferization::BufferDeallocationSimplification;
#[cfg(all(feature = "dialect.bufferization", feature = "dialect.func", feature = "dialect.memref", feature = "dialect.arith", feature = "dialect.scf", feature = "dialect.cf"))]
pub use bufferization::OwnershipBasedBufferDeallocation;
#[cfg(all(feature = "dialect.bufferization", feature = "dialect.func"))]
pub use bufferization::BufferResultsToOutParams;
#[cfg(all(feature = "dialect.gpu", feature = "dialect.memref"))]
pub use gpu::GpuLaunchSinkIndexComputations;
#[cfg(all(feature = "dialect.gpu", feature = "dialect.arith"))]
pub use gpu::GpuKernelOutlining;
#[cfg(feature = "dialect.gpu")]
pub use gpu::{NvvmAttachTarget, SpirvAttachTarget, XevmAttachTarget};
#[cfg(all(feature = "dialect.gpu", feature = "dialect.memref", feature = "dialect.scf", feature = "dialect.vector"))]
pub use gpu::GpuEliminateBarriers;
#[cfg(feature = "dialect.tensor")]
mod tensor;
#[cfg(feature = "dialect.tosa")]
mod tosa;
#[cfg(feature = "dialect.transform")]
mod transform;
#[cfg(feature = "dialect.ub")]
mod ub;
#[cfg(feature = "dialect.vcix")]
mod vcix;
#[cfg(feature = "dialect.vector")]
mod vector;
#[cfg(feature = "dialect.wasmssa")]
mod wasmssa;
#[cfg(feature = "dialect.x86")]
mod x86;
#[cfg(feature = "dialect.xegpu")]
mod xegpu;
#[cfg(feature = "dialect.xevm")]
mod xevm;
