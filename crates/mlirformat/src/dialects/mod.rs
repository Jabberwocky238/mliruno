//! 方言：一个方言一个文件夹，一个 op 一个文件（见 SPEC 6.6 / 6.7）。

pub mod aarch64;
pub mod arm;
pub mod affine;
pub mod amdgpu;
pub mod arith;
pub mod bufferization;
pub mod builtin;
pub mod scf;
pub mod cf;
pub mod complex;
pub mod func;
pub mod sparse_tensor;
pub mod llvm;
pub mod gpu;
pub mod index;
pub mod linalg;
pub mod math;
pub mod memref;
pub mod riscv;
pub mod rocdl;
pub mod x86;
pub mod tensor;
pub mod tosa;
pub mod transform;
pub mod ub;
pub mod vector;
