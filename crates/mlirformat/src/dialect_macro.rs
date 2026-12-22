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
//! `default()` 本来就带全部 op（含汇编 / 机器码），这里直接给出它；
//! 要开对应的特性（`dialect-aarch64` / `dialect-riscv` / `dialect-x86`，缺省不开）。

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
