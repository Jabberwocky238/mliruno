//! The registry of every upstream dialect this crate has, each behind its feature: what
//! `mlir-opt` knows, for the tests that compare with it (SPEC phase 4: a registry in place of
//! `MlirOpt::upstream()`; no such type in `src`)

use mlirformat::mlir;

#[mlir::registry]
pub enum Upstream<'a> {
    Builtin(mlirformat::builtin::BuiltinDialect<'a>),
    #[cfg(feature = "dialect.acc")]
    Acc(mlirformat::acc::AccDialect<'a>),
    #[cfg(feature = "dialect.affine")]
    Affine(mlirformat::affine::AffineDialect<'a>),
    #[cfg(feature = "dialect.amdgpu")]
    Amdgpu(mlirformat::amdgpu::AmdgpuDialect<'a>),
    #[cfg(feature = "dialect.arith")]
    Arith(mlirformat::arith::ArithDialect<'a>),
    #[cfg(feature = "dialect.arm_neon")]
    ArmNeon(mlirformat::arm_neon::ArmNeonDialect<'a>),
    #[cfg(feature = "dialect.arm_sme")]
    ArmSme(mlirformat::arm_sme::ArmSmeDialect<'a>),
    #[cfg(feature = "dialect.arm_sve")]
    ArmSve(mlirformat::arm_sve::ArmSveDialect<'a>),
    #[cfg(feature = "dialect.async")]
    Async(mlirformat::r#async::AsyncDialect<'a>),
    #[cfg(feature = "dialect.bufferization")]
    Bufferization(mlirformat::bufferization::BufferizationDialect<'a>),
    #[cfg(feature = "dialect.cf")]
    Cf(mlirformat::cf::CfDialect<'a>),
    #[cfg(feature = "dialect.complex")]
    Complex(mlirformat::complex::ComplexDialect<'a>),
    #[cfg(feature = "dialect.emitc")]
    Emitc(mlirformat::emitc::EmitcDialect<'a>),
    #[cfg(feature = "dialect.func")]
    Func(mlirformat::func::FuncDialect<'a>),
    #[cfg(feature = "dialect.gpu")]
    Gpu(mlirformat::gpu::GpuDialect<'a>),
    #[cfg(feature = "dialect.index")]
    Index(mlirformat::index::IndexDialect<'a>),
    #[cfg(feature = "dialect.irdl")]
    Irdl(mlirformat::irdl::IrdlDialect<'a>),
    #[cfg(feature = "dialect.linalg")]
    Linalg(mlirformat::linalg::LinalgDialect<'a>),
    #[cfg(feature = "dialect.llvm")]
    Llvm(mlirformat::llvm::LlvmDialect<'a>),
    #[cfg(feature = "dialect.math")]
    Math(mlirformat::math::MathDialect<'a>),
    #[cfg(feature = "dialect.memref")]
    Memref(mlirformat::memref::MemrefDialect<'a>),
    #[cfg(feature = "dialect.ml_program")]
    MlProgram(mlirformat::ml_program::MlProgramDialect<'a>),
    #[cfg(feature = "dialect.mpi")]
    Mpi(mlirformat::mpi::MpiDialect<'a>),
    #[cfg(feature = "dialect.nvgpu")]
    Nvgpu(mlirformat::nvgpu::NvgpuDialect<'a>),
    #[cfg(feature = "dialect.nvvm")]
    Nvvm(mlirformat::nvvm::NvvmDialect<'a>),
    #[cfg(feature = "dialect.omp")]
    Omp(mlirformat::omp::OmpDialect<'a>),
    #[cfg(feature = "dialect.pdl")]
    Pdl(mlirformat::pdl::PdlDialect<'a>),
    #[cfg(feature = "dialect.pdl_interp")]
    PdlInterp(mlirformat::pdl_interp::PdlInterpDialect<'a>),
    #[cfg(feature = "dialect.ptr")]
    Ptr(mlirformat::ptr::PtrDialect<'a>),
    #[cfg(feature = "dialect.quant")]
    Quant(mlirformat::quant::QuantDialect<'a>),
    #[cfg(feature = "dialect.rocdl")]
    Rocdl(mlirformat::rocdl::RocdlDialect<'a>),
    #[cfg(feature = "dialect.scf")]
    Scf(mlirformat::scf::ScfDialect<'a>),
    #[cfg(feature = "dialect.shape")]
    Shape(mlirformat::shape::ShapeDialect<'a>),
    #[cfg(feature = "dialect.shard")]
    Shard(mlirformat::shard::ShardDialect<'a>),
    #[cfg(feature = "dialect.smt")]
    Smt(mlirformat::smt::SmtDialect<'a>),
    #[cfg(feature = "dialect.sparse_tensor")]
    SparseTensor(mlirformat::sparse_tensor::SparseTensorDialect<'a>),
    #[cfg(feature = "dialect.spirv")]
    Spirv(mlirformat::spirv::SpirvDialect<'a>),
    #[cfg(feature = "dialect.tensor")]
    Tensor(mlirformat::tensor::TensorDialect<'a>),
    #[cfg(feature = "dialect.tosa")]
    Tosa(mlirformat::tosa::TosaDialect<'a>),
    #[cfg(feature = "dialect.transform")]
    Transform(mlirformat::transform::TransformDialect<'a>),
    #[cfg(feature = "dialect.ub")]
    Ub(mlirformat::ub::UbDialect<'a>),
    #[cfg(feature = "dialect.vcix")]
    Vcix(mlirformat::vcix::VcixDialect<'a>),
    #[cfg(feature = "dialect.vector")]
    Vector(mlirformat::vector::VectorDialect<'a>),
    #[cfg(feature = "dialect.wasmssa")]
    Wasmssa(mlirformat::wasmssa::WasmssaDialect<'a>),
    #[cfg(feature = "dialect.x86")]
    X86(mlirformat::x86::X86Dialect<'a>),
    #[cfg(feature = "dialect.xegpu")]
    Xegpu(mlirformat::xegpu::XegpuDialect<'a>),
    #[cfg(feature = "dialect.xevm")]
    Xevm(mlirformat::xevm::XevmDialect<'a>),
}
