//! 只一个方言用的静态约束，一个方言一个文件；名字同 ODS，跨方言重名的加方言名作前缀（`TensorExpandShape`）。

#[cfg(feature = "dialect-aarch64")]
mod aarch64;
mod affine;
mod amdgpu;
mod arith;
mod arm_neon;
mod arm_sme;
mod arm_sve;
mod async_;
mod bufferization;
mod complex;
mod func;
mod gpu;
mod index;
mod linalg;
mod llvm;
mod memref;
mod ml_program;
mod mpi;
mod nvgpu;
mod nvvm;
mod quant;
#[cfg(feature = "dialect-riscv")]
mod riscv;
mod rocdl;
mod shape;
mod shard;
mod sparse_tensor;
mod tensor;
mod tosa;
mod transform;
mod vector;
mod xegpu;
mod xevm;

#[cfg(feature = "dialect-aarch64")]
pub(crate) use aarch64::*;
pub(crate) use affine::*;
pub(crate) use amdgpu::*;
pub(crate) use arith::*;
pub(crate) use arm_neon::*;
pub(crate) use arm_sme::*;
pub(crate) use arm_sve::*;
pub(crate) use async_::*;
pub(crate) use bufferization::*;
pub(crate) use complex::*;
pub(crate) use func::*;
pub(crate) use gpu::*;
pub(crate) use index::*;
pub(crate) use linalg::*;
pub(crate) use llvm::*;
pub(crate) use memref::*;
pub(crate) use ml_program::*;
pub(crate) use mpi::*;
pub(crate) use nvgpu::*;
pub(crate) use nvvm::*;
pub(crate) use quant::*;
#[cfg(feature = "dialect-riscv")]
pub(crate) use riscv::*;
pub(crate) use rocdl::*;
pub(crate) use shape::*;
pub(crate) use shard::*;
pub(crate) use sparse_tensor::*;
pub(crate) use tensor::*;
pub(crate) use tosa::*;
pub(crate) use transform::*;
pub(crate) use vector::*;
pub(crate) use xegpu::*;
pub(crate) use xevm::*;
