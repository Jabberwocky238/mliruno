#[cfg(feature = "dialect.affine")]
mod affine;
#[cfg(feature = "dialect.amdgpu")]
mod amdgpu;
#[cfg(feature = "dialect.arith")]
mod arith;
#[cfg(feature = "dialect.bufferization")]
mod bufferization;
mod canonicalize;
#[cfg(feature = "dialect.cf")]
mod cf;
#[cfg(feature = "dialect.complex")]
mod complex;
#[cfg(feature = "dialect.func")]
mod func;
#[cfg(feature = "dialect.nir")]
mod nir;
#[cfg(feature = "dialect.gpu")]
mod gpu;
#[cfg(feature = "dialect.index")]
mod index;
#[cfg(feature = "dialect.acc")]
mod acc;
#[cfg(feature = "dialect.mpi")]
mod mpi;
#[cfg(feature = "dialect.omp")]
mod omp;
#[cfg(feature = "dialect.ptr")]
mod ptr;
#[cfg(feature = "dialect.sparse_tensor")]
mod sparse_tensor;
#[cfg(feature = "dialect.quant")]
mod quant;
#[cfg(feature = "dialect.linalg")]
mod linalg;
#[cfg(feature = "dialect.llvm")]
mod llvm;
#[cfg(feature = "dialect.math")]
mod math;
#[cfg(feature = "dialect.memref")]
mod memref;
mod broadcast;
mod build;
#[cfg(any(feature = "dialect.math", feature = "dialect.complex"))]
mod libm;
mod chipset;
mod fastmath;
pub(crate) mod reshape;
pub(crate) mod slice;
#[cfg(feature = "dialect.scf")]
mod scf;
#[cfg(feature = "dialect.shape")]
mod shape;
#[cfg(feature = "dialect.spirv")]
mod spirv;
#[cfg(feature = "dialect.tensor")]
mod tensor;
#[cfg(feature = "dialect.tosa")]
mod tosa;
#[cfg(feature = "dialect.vector")]
mod vector;
#[cfg(feature = "dialect.xegpu")]
mod xegpu;
#[cfg(all(feature = "dialect.arith", feature = "dialect.math", feature = "dialect.func", feature = "dialect.vector"))]
mod apfloat;
#[cfg(all(feature = "dialect.arith", feature = "dialect.math", feature = "dialect.func", feature = "dialect.vector"))]
pub use apfloat::{ApFloatKind, ApFloatLowering};
#[cfg(all(feature = "dialect.x86", feature = "dialect.vector", feature = "dialect.scf", feature = "dialect.arith", feature = "dialect.ub"))]
mod x86;

pub use broadcast::Broadcast;
pub use canonicalize::{fold, implement_folds, FoldFn, OpFold, memref_cast_compatible, memref_cast_foldable, patterns as canonicalization_patterns, Fold, Folded, IntRange};
#[cfg(any(all(feature = "dialect.tensor", feature = "dialect.linalg"), feature = "dialect.tosa"))]
pub(crate) use build::{Named, RegionLocs};
#[cfg(feature = "dialect.tosa")]
pub(crate) use build::i64_elements;
#[cfg(any(feature = "dialect.math", feature = "dialect.complex"))]
pub(crate) use libm::Libm;
pub use chipset::Chipset as AmdChipset;
pub use fastmath::Fmf;
pub use reshape::{reassoc_of, Reshape, ComposeCollapseOfExpand, ComposeExpandOfCollapse, ComposeReassociative, Reassoc, Shapes};
#[cfg(feature = "dialect.affine")]
pub use affine::*;
#[cfg(feature = "dialect.nir")]
pub use nir::*;
#[cfg(feature = "dialect.amdgpu")]
pub use amdgpu::*;
#[cfg(feature = "dialect.arith")]
pub use arith::*;
#[cfg(feature = "dialect.bufferization")]
pub use bufferization::*;
#[cfg(feature = "dialect.cf")]
pub use cf::*;
#[cfg(feature = "dialect.complex")]
pub use complex::*;
#[cfg(feature = "dialect.func")]
pub use func::*;
#[cfg(feature = "dialect.gpu")]
pub use gpu::*;
#[cfg(feature = "dialect.index")]
pub use index::*;
#[cfg(feature = "dialect.acc")]
pub use acc::*;
#[cfg(feature = "dialect.mpi")]
pub use mpi::*;
#[cfg(feature = "dialect.omp")]
pub use omp::*;
#[cfg(feature = "dialect.ptr")]
pub use ptr::*;
#[cfg(feature = "dialect.sparse_tensor")]
pub use sparse_tensor::*;
#[cfg(feature = "dialect.quant")]
pub use quant::*;
#[cfg(feature = "dialect.linalg")]
pub use linalg::*;
#[cfg(feature = "dialect.llvm")]
pub use llvm::*;
#[cfg(feature = "dialect.math")]
pub use math::*;
#[cfg(feature = "dialect.memref")]
pub use memref::*;
#[cfg(feature = "dialect.scf")]
pub use scf::*;
#[cfg(feature = "dialect.shape")]
pub use shape::*;
#[cfg(feature = "dialect.spirv")]
pub use spirv::*;
#[cfg(feature = "dialect.tensor")]
pub use tensor::*;
#[cfg(feature = "dialect.tosa")]
pub use tosa::*;
#[cfg(feature = "dialect.vector")]
pub use vector::*;
#[cfg(all(feature = "dialect.x86", feature = "dialect.vector", feature = "dialect.scf", feature = "dialect.arith", feature = "dialect.ub"))]
pub use x86::{ShuffleVectorFmaOps, SinkVectorProducerOps, VectorContractBf16ToFma, VectorContractToAmxDotProduct, VectorContractToFma, VectorContractToPackedTypeDotProduct};
#[cfg(feature = "dialect.xegpu")]
pub use xegpu::*;
