//! 只一个方言用的、要看上下文的约束，一个方言一个文件；名字同 ODS，跨方言重名的加方言名作前缀（`TensorExpandShape`）。

mod affine;
mod async_;
mod func;
mod gpu;
mod linalg;
mod llvm;
mod memref;
mod ml_program;
mod scf;
mod shape;
mod sparse_tensor;
mod tensor;
mod tosa;
mod transform;
mod xevm;

pub(crate) use affine::*;
pub(crate) use async_::*;
pub(crate) use func::*;
pub(crate) use gpu::*;
pub(crate) use linalg::*;
pub(crate) use llvm::*;
pub(crate) use memref::*;
pub(crate) use ml_program::*;
pub(crate) use scf::*;
pub(crate) use shape::*;
pub(crate) use sparse_tensor::*;
pub(crate) use tensor::*;
pub(crate) use tosa::*;
pub(crate) use transform::*;
pub(crate) use xevm::*;
