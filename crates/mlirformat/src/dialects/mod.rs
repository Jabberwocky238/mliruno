#[cfg(feature = "dialect.arith")]
pub mod arith;
pub mod builtin;
#[cfg(feature = "dialect.cf")]
pub mod cf;
#[cfg(feature = "dialect.complex")]
pub mod complex;
#[cfg(feature = "dialect.func")]
pub mod func;
#[cfg(feature = "dialect.index")]
pub mod index;
#[cfg(feature = "dialect.math")]
pub mod math;
#[cfg(feature = "dialect.ub")]
pub mod ub;

#[cfg(feature = "dialect.affine")]
pub mod affine;
#[cfg(feature = "dialect.bufferization")]
pub mod bufferization;
#[cfg(feature = "dialect.async")]
pub mod r#async;
#[cfg(feature = "dialect.emitc")]
pub mod emitc;
#[cfg(feature = "dialect.gpu")]
pub mod gpu;
#[cfg(feature = "dialect.llvm")]
pub mod llvm;
#[cfg(feature = "dialect.linalg")]
pub mod linalg;
#[cfg(feature = "dialect.memref")]
pub mod memref;
#[cfg(feature = "dialect.pdl")]
pub mod pdl;
#[cfg(feature = "dialect.scf")]
pub mod scf;
#[cfg(feature = "dialect.shape")]
pub mod shape;
#[cfg(feature = "dialect.tensor")]
pub mod tensor;
#[cfg(feature = "dialect.spirv")]
pub mod spirv;
#[cfg(feature = "dialect.tosa")]
pub mod tosa;
#[cfg(feature = "dialect.vector")]
pub mod vector;
#[cfg(feature = "dialect.x86")]
pub mod x86;
#[cfg(feature = "dialect.amdgpu")]
pub mod amdgpu;
#[cfg(feature = "dialect.arm_neon")]
pub mod arm_neon;
#[cfg(feature = "dialect.arm_sme")]
pub mod arm_sme;
#[cfg(feature = "dialect.arm_sve")]
pub mod arm_sve;
#[cfg(feature = "dialect.nvgpu")]
pub mod nvgpu;
#[cfg(feature = "dialect.nvvm")]
pub mod nvvm;
#[cfg(feature = "dialect.rocdl")]
pub mod rocdl;
#[cfg(feature = "dialect.xegpu")]
pub mod xegpu;
#[cfg(feature = "dialect.xevm")]
pub mod xevm;
#[cfg(feature = "dialect.acc")]
pub mod acc;
#[cfg(feature = "dialect.irdl")]
pub mod irdl;
#[cfg(feature = "dialect.ml_program")]
pub mod ml_program;
#[cfg(feature = "dialect.mpi")]
pub mod mpi;
#[cfg(feature = "dialect.omp")]
pub mod omp;
#[cfg(feature = "dialect.pdl_interp")]
pub mod pdl_interp;
#[cfg(feature = "dialect.ptr")]
pub mod ptr;
#[cfg(feature = "dialect.quant")]
pub mod quant;
#[cfg(feature = "dialect.shard")]
pub mod shard;
#[cfg(feature = "dialect.smt")]
pub mod smt;
#[cfg(feature = "dialect.sparse_tensor")]
pub mod sparse_tensor;
#[cfg(feature = "dialect.transform")]
pub mod transform;
#[cfg(feature = "dialect.vcix")]
pub mod vcix;
#[cfg(feature = "dialect.wasmssa")]
pub mod wasmssa;

/// Every upstream dialect this crate has, each behind its feature: what the op files' cases
/// (`mlir_cases!`) read with, as `mlir-opt` knows them. In this crate's own tests only: the library
/// has no type of the upstream dialects (SPEC phase 4, P4-2; user 2026-12-04)
#[cfg(test)]
#[crate::mlir::registry]
pub(crate) enum Upstream<'a> {
    Builtin(builtin::BuiltinDialect<'a>),
    #[cfg(feature = "dialect.acc")]
    Acc(acc::AccDialect<'a>),
    #[cfg(feature = "dialect.affine")]
    Affine(affine::AffineDialect<'a>),
    #[cfg(feature = "dialect.amdgpu")]
    Amdgpu(amdgpu::AmdgpuDialect<'a>),
    #[cfg(feature = "dialect.arith")]
    Arith(arith::ArithDialect<'a>),
    #[cfg(feature = "dialect.arm_neon")]
    ArmNeon(arm_neon::ArmNeonDialect<'a>),
    #[cfg(feature = "dialect.arm_sme")]
    ArmSme(arm_sme::ArmSmeDialect<'a>),
    #[cfg(feature = "dialect.arm_sve")]
    ArmSve(arm_sve::ArmSveDialect<'a>),
    #[cfg(feature = "dialect.async")]
    Async(r#async::AsyncDialect<'a>),
    #[cfg(feature = "dialect.bufferization")]
    Bufferization(bufferization::BufferizationDialect<'a>),
    #[cfg(feature = "dialect.cf")]
    Cf(cf::CfDialect<'a>),
    #[cfg(feature = "dialect.complex")]
    Complex(complex::ComplexDialect<'a>),
    #[cfg(feature = "dialect.emitc")]
    Emitc(emitc::EmitcDialect<'a>),
    #[cfg(feature = "dialect.func")]
    Func(func::FuncDialect<'a>),
    #[cfg(feature = "dialect.gpu")]
    Gpu(gpu::GpuDialect<'a>),
    #[cfg(feature = "dialect.index")]
    Index(index::IndexDialect<'a>),
    #[cfg(feature = "dialect.irdl")]
    Irdl(irdl::IrdlDialect<'a>),
    #[cfg(feature = "dialect.linalg")]
    Linalg(linalg::LinalgDialect<'a>),
    #[cfg(feature = "dialect.llvm")]
    Llvm(llvm::LlvmDialect<'a>),
    #[cfg(feature = "dialect.math")]
    Math(math::MathDialect<'a>),
    #[cfg(feature = "dialect.memref")]
    Memref(memref::MemrefDialect<'a>),
    #[cfg(feature = "dialect.ml_program")]
    MlProgram(ml_program::MlProgramDialect<'a>),
    #[cfg(feature = "dialect.mpi")]
    Mpi(mpi::MpiDialect<'a>),
    #[cfg(feature = "dialect.nvgpu")]
    Nvgpu(nvgpu::NvgpuDialect<'a>),
    #[cfg(feature = "dialect.nvvm")]
    Nvvm(nvvm::NvvmDialect<'a>),
    #[cfg(feature = "dialect.omp")]
    Omp(omp::OmpDialect<'a>),
    #[cfg(feature = "dialect.pdl")]
    Pdl(pdl::PdlDialect<'a>),
    #[cfg(feature = "dialect.pdl_interp")]
    PdlInterp(pdl_interp::PdlInterpDialect<'a>),
    #[cfg(feature = "dialect.ptr")]
    Ptr(ptr::PtrDialect<'a>),
    #[cfg(feature = "dialect.quant")]
    Quant(quant::QuantDialect<'a>),
    #[cfg(feature = "dialect.rocdl")]
    Rocdl(rocdl::RocdlDialect<'a>),
    #[cfg(feature = "dialect.scf")]
    Scf(scf::ScfDialect<'a>),
    #[cfg(feature = "dialect.shape")]
    Shape(shape::ShapeDialect<'a>),
    #[cfg(feature = "dialect.shard")]
    Shard(shard::ShardDialect<'a>),
    #[cfg(feature = "dialect.smt")]
    Smt(smt::SmtDialect<'a>),
    #[cfg(feature = "dialect.sparse_tensor")]
    SparseTensor(sparse_tensor::SparseTensorDialect<'a>),
    #[cfg(feature = "dialect.spirv")]
    Spirv(spirv::SpirvDialect<'a>),
    #[cfg(feature = "dialect.tensor")]
    Tensor(tensor::TensorDialect<'a>),
    #[cfg(feature = "dialect.tosa")]
    Tosa(tosa::TosaDialect<'a>),
    #[cfg(feature = "dialect.transform")]
    Transform(transform::TransformDialect<'a>),
    #[cfg(feature = "dialect.ub")]
    Ub(ub::UbDialect<'a>),
    #[cfg(feature = "dialect.vcix")]
    Vcix(vcix::VcixDialect<'a>),
    #[cfg(feature = "dialect.vector")]
    Vector(vector::VectorDialect<'a>),
    #[cfg(feature = "dialect.wasmssa")]
    Wasmssa(wasmssa::WasmssaDialect<'a>),
    #[cfg(feature = "dialect.x86")]
    X86(x86::X86Dialect<'a>),
    #[cfg(feature = "dialect.xegpu")]
    Xegpu(xegpu::XegpuDialect<'a>),
    #[cfg(feature = "dialect.xevm")]
    Xevm(xevm::XevmDialect<'a>),
}
