//! 便利宏 `dialect!(Scf)`：给出注册了该方言全部 op 的方言值。
//!
//! 各方言在自己的 `mod.rs` 里实现 `XxxDialect::all()`（逐个 `register_op`），本宏只做聚合转调；
//! `Dialect::default()` 仍是空表（注册哪些 op 由使用者决定）。
//!
//! ```ignore
//! let mut ds = Dialects::new();
//! ds.add(dialect!(Builtin));
//! ds.add(dialect!(Scf));
//! ```
//!
//! 分支名是方言结构体去掉 `Dialect` 后缀（`ScfDialect` → `Scf`）。目标方言（`Aarch64` / `Riscv` / `X86`）的
//! `default()` 本来就带全部 op（含汇编 / 机器码），这里直接给出它。

#[macro_export]
macro_rules! dialect {
    (Affine) => {
        $crate::dialects::affine::AffineDialect::all()
    };
    (Amdgpu) => {
        $crate::dialects::amdgpu::AmdgpuDialect::all()
    };
    (Arm) => {
        $crate::dialects::arm::ArmDialect::all()
    };
    (Arith) => {
        $crate::dialects::arith::ArithDialect::all()
    };
    (Bufferization) => {
        $crate::dialects::bufferization::BufferizationDialect::all()
    };
    (Builtin) => {
        $crate::dialects::builtin::BuiltinDialect::all()
    };
    (Cf) => {
        $crate::dialects::cf::CfDialect::all()
    };
    (Complex) => {
        $crate::dialects::complex::ComplexDialect::all()
    };
    (Emitc) => {
        $crate::dialects::emitc::EmitcDialect::all()
    };
    (Quant) => {
        $crate::dialects::quant::QuantDialect::all()
    };
    (Mpi) => {
        $crate::dialects::mpi::MpiDialect::all()
    };
    (Shard) => {
        $crate::dialects::shard::ShardDialect::all()
    };
    (Shape) => {
        $crate::dialects::shape::ShapeDialect::all()
    };
    (Async) => {
        $crate::dialects::async_::AsyncDialect::all()
    };
    (Func) => {
        $crate::dialects::func::FuncDialect::all()
    };
    (Gpu) => {
        $crate::dialects::gpu::GpuDialect::all()
    };
    (Index) => {
        $crate::dialects::index::IndexDialect::all()
    };
    (Linalg) => {
        $crate::dialects::linalg::LinalgDialect::all()
    };
    (Llvm) => {
        $crate::dialects::llvm::LlvmDialect::all()
    };
    (MlProgram) => {
        $crate::dialects::ml_program::MlProgramDialect::all()
    };
    (Math) => {
        $crate::dialects::math::MathDialect::all()
    };
    (Memref) => {
        $crate::dialects::memref::MemrefDialect::all()
    };
    (Rocdl) => {
        $crate::dialects::rocdl::RocdlDialect::all()
    };
    (Nvgpu) => {
        $crate::dialects::nvgpu::NvgpuDialect::all()
    };
    (Nvvm) => {
        $crate::dialects::nvvm::NvvmDialect::all()
    };
    (Xevm) => {
        $crate::dialects::xevm::XevmDialect::all()
    };
    (Xegpu) => {
        $crate::dialects::xegpu::XegpuDialect::all()
    };
    (Scf) => {
        $crate::dialects::scf::ScfDialect::all()
    };
    (SparseTensor) => {
        $crate::dialects::sparse_tensor::SparseTensorDialect::all()
    };
    (Tensor) => {
        $crate::dialects::tensor::TensorDialect::all()
    };
    (Tosa) => {
        $crate::dialects::tosa::TosaDialect::all()
    };
    (Transform) => {
        $crate::dialects::transform::TransformDialect::all()
    };
    (Ub) => {
        $crate::dialects::ub::UbDialect::all()
    };
    (Vector) => {
        $crate::dialects::vector::VectorDialect::all()
    };
    (Aarch64) => {
        <$crate::dialects::aarch64::Aarch64 as ::core::default::Default>::default()
    };
    (Riscv) => {
        <$crate::dialects::riscv::Riscv as ::core::default::Default>::default()
    };
    (X86) => {
        <$crate::dialects::x86::X86 as ::core::default::Default>::default()
    };
}

#[cfg(test)]
mod tests {
    use crate::Dialect;

    #[test]
    fn registers_every_op() {
        assert_eq!(dialect!(Affine).ops().len(), 16);
        assert_eq!(dialect!(Amdgpu).ops().len(), 47);
        assert_eq!(dialect!(Arith).ops().len(), 54);
        assert_eq!(dialect!(Bufferization).ops().len(), 7);
        assert_eq!(dialect!(Builtin).ops().len(), 2);
        assert_eq!(dialect!(Cf).ops().len(), 4);
        assert_eq!(dialect!(Complex).ops().len(), 29);
        assert_eq!(dialect!(Func).ops().len(), 5);
        assert_eq!(dialect!(Gpu).ops().len(), 68);
        assert_eq!(dialect!(Index).ops().len(), 26);
        assert_eq!(dialect!(Linalg).ops().len(), 99);
        assert_eq!(dialect!(Math).ops().len(), 46);
        assert_eq!(dialect!(Memref).ops().len(), 32);
        assert_eq!(dialect!(MlProgram).ops().len(), 11);
        assert_eq!(dialect!(Rocdl).ops().len(), 373);
        assert_eq!(dialect!(Xevm).ops().len(), 26);
        assert_eq!(dialect!(Xegpu).ops().len(), 20);
        assert_eq!(dialect!(Nvvm).ops().len(), 208);
        assert_eq!(dialect!(Nvgpu).ops().len(), 26);
        assert_eq!(dialect!(Scf).ops().len(), 12);
        // 上游 SparseTensorOps.td 33 个，差 sparse_tensor.coiterate（带多个 region 的共迭代，未实现）
        assert_eq!(dialect!(SparseTensor).ops().len(), 32);
        assert_eq!(dialect!(Tensor).ops().len(), 21);
        assert_eq!(dialect!(Tosa).ops().len(), 102);
        assert_eq!(dialect!(Ub).ops().len(), 2);
        assert_eq!(dialect!(Vector).ops().len(), 39);
        assert_eq!(dialect!(Llvm).ops().len(), 296);
        assert_eq!(dialect!(Transform).ops().len(), 234);
        assert!(!dialect!(Aarch64).ops().is_empty());
        assert!(!dialect!(Riscv).ops().is_empty());
        assert!(!dialect!(X86).ops().is_empty());
    }
}
