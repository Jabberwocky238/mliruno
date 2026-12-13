//! The conversions between dialects (upstream `mlir/lib/Conversion`): each pass and its patterns
//! in one file, `<source>_to_<target>.rs`, built when both dialects are; what several share in
//! `_<name>.rs`

#[cfg(any(all(feature = "dialect.math", feature = "dialect.func", feature = "dialect.arith", feature = "dialect.vector"), all(feature = "dialect.complex", feature = "dialect.func")))]
mod _libm;
#[cfg(all(feature = "dialect.complex", feature = "dialect.func"))]
mod complex_to_libm;
#[cfg(all(feature = "dialect.math", feature = "dialect.func", feature = "dialect.arith", feature = "dialect.vector"))]
mod math_to_libm;

#[cfg(all(feature = "dialect.math", feature = "dialect.func", feature = "dialect.arith", feature = "dialect.vector"))]
pub use math_to_libm::ConvertMathToLibm;
#[cfg(all(feature = "dialect.complex", feature = "dialect.func"))]
pub use complex_to_libm::ConvertComplexToLibm;
#[cfg(all(feature = "dialect.complex", feature = "dialect.arith", feature = "dialect.math"))]
mod complex_to_standard;
#[cfg(all(feature = "dialect.complex", feature = "dialect.arith", feature = "dialect.math"))]
pub use complex_to_standard::ConvertComplexToStandard;
#[cfg(all(feature = "dialect.arith", feature = "dialect.amdgpu", feature = "dialect.rocdl", feature = "dialect.llvm", feature = "dialect.vector"))]
mod _chipset;
#[cfg(all(feature = "dialect.arith", feature = "dialect.amdgpu", feature = "dialect.rocdl", feature = "dialect.llvm", feature = "dialect.vector"))]
mod arith_to_amdgpu;
#[cfg(all(feature = "dialect.arith", feature = "dialect.amdgpu", feature = "dialect.rocdl", feature = "dialect.llvm", feature = "dialect.vector"))]
pub use arith_to_amdgpu::ConvertArithToAmdgpu;
#[cfg(all(feature = "dialect.math", feature = "dialect.func", feature = "dialect.arith", feature = "dialect.cf", feature = "dialect.scf", feature = "dialect.vector"))]
mod math_to_funcs;
#[cfg(all(feature = "dialect.math", feature = "dialect.func", feature = "dialect.arith", feature = "dialect.cf", feature = "dialect.scf", feature = "dialect.vector"))]
pub use math_to_funcs::ConvertMathToFuncs;
#[cfg(all(feature = "dialect.shape", feature = "dialect.arith", feature = "dialect.scf", feature = "dialect.tensor"))]
mod shape_to_standard;
#[cfg(all(feature = "dialect.shape", feature = "dialect.arith", feature = "dialect.scf", feature = "dialect.tensor"))]
pub use shape_to_standard::ConvertShapeToStd;
#[cfg(all(feature = "dialect.shape", feature = "dialect.cf"))]
mod shape_constraints;
#[cfg(all(feature = "dialect.shape", feature = "dialect.cf"))]
pub use shape_constraints::ConvertShapeConstraints;
#[cfg(all(feature = "dialect.complex", feature = "dialect.func", feature = "dialect.arith"))]
mod complex_to_rocdl_library_calls;
#[cfg(all(feature = "dialect.complex", feature = "dialect.func", feature = "dialect.arith"))]
pub use complex_to_rocdl_library_calls::ConvertComplexToRocdlLibraryCalls;
#[cfg(all(feature = "dialect.acc", feature = "dialect.arith", feature = "dialect.scf"))]
mod openacc_to_scf;
#[cfg(all(feature = "dialect.acc", feature = "dialect.arith", feature = "dialect.scf"))]
pub use openacc_to_scf::ConvertOpenAccToScf;
#[cfg(all(feature = "dialect.arm_neon", feature = "dialect.vector"))]
mod arm_neon_2d_to_intr;
#[cfg(all(feature = "dialect.arm_neon", feature = "dialect.vector"))]
pub use arm_neon_2d_to_intr::ConvertArmNeon2dToIntr;
#[cfg(all(feature = "dialect.arm_sme", feature = "dialect.arith", feature = "dialect.scf", feature = "dialect.vector"))]
mod _arm_sme;
#[cfg(all(feature = "dialect.arm_sme", feature = "dialect.arith", feature = "dialect.scf", feature = "dialect.vector"))]
mod arith_to_arm_sme;
#[cfg(all(feature = "dialect.arm_sme", feature = "dialect.arith", feature = "dialect.scf", feature = "dialect.vector"))]
pub use arith_to_arm_sme::ConvertArithToArmSme;
#[cfg(all(feature = "dialect.arm_sme", feature = "dialect.arith", feature = "dialect.scf", feature = "dialect.vector"))]
mod arm_sme_to_scf;
#[cfg(all(feature = "dialect.arm_sme", feature = "dialect.arith", feature = "dialect.scf", feature = "dialect.vector"))]
pub use arm_sme_to_scf::ConvertArmSmeToScf;
#[cfg(all(feature = "dialect.linalg", feature = "dialect.memref", feature = "dialect.func"))]
mod linalg_to_std;
#[cfg(all(feature = "dialect.linalg", feature = "dialect.memref", feature = "dialect.func"))]
pub use linalg_to_std::ConvertLinalgToStandard;
#[cfg(all(feature = "dialect.vector", feature = "dialect.x86", feature = "dialect.memref", feature = "dialect.tensor", feature = "dialect.arith", feature = "dialect.ub"))]
mod vector_to_amx;
#[cfg(all(feature = "dialect.vector", feature = "dialect.x86", feature = "dialect.memref", feature = "dialect.tensor", feature = "dialect.arith", feature = "dialect.ub"))]
pub use vector_to_amx::ConvertVectorToAmx;
#[cfg(all(feature = "dialect.scf", feature = "dialect.omp", feature = "dialect.llvm", feature = "dialect.memref", feature = "dialect.arith"))]
mod scf_to_openmp;
#[cfg(all(feature = "dialect.scf", feature = "dialect.omp", feature = "dialect.llvm", feature = "dialect.memref", feature = "dialect.arith"))]
pub use scf_to_openmp::ConvertScfToOpenMp;
#[cfg(all(feature = "dialect.arm_sme", feature = "dialect.arm_sve", feature = "dialect.arith", feature = "dialect.scf", feature = "dialect.vector", feature = "dialect.memref"))]
mod vector_to_arm_sme;
#[cfg(all(feature = "dialect.arm_sme", feature = "dialect.arm_sve", feature = "dialect.arith", feature = "dialect.scf", feature = "dialect.vector", feature = "dialect.memref"))]
pub use vector_to_arm_sme::ConvertVectorToArmSme;
#[cfg(all(feature = "dialect.vector", feature = "dialect.scf", feature = "dialect.memref", feature = "dialect.tensor", feature = "dialect.arith", feature = "dialect.affine"))]
mod vector_to_scf;
#[cfg(all(feature = "dialect.vector", feature = "dialect.scf", feature = "dialect.memref", feature = "dialect.tensor", feature = "dialect.arith", feature = "dialect.affine"))]
pub use vector_to_scf::ConvertVectorToScf;
#[cfg(all(feature = "dialect.vector", feature = "dialect.xegpu", feature = "dialect.memref", feature = "dialect.arith", feature = "dialect.gpu"))]
mod vector_to_xegpu;
#[cfg(all(feature = "dialect.vector", feature = "dialect.xegpu", feature = "dialect.memref", feature = "dialect.arith", feature = "dialect.gpu"))]
pub use vector_to_xegpu::ConvertVectorToXegpu;
#[cfg(all(feature = "dialect.vector", feature = "dialect.gpu", feature = "dialect.nvgpu", feature = "dialect.memref", feature = "dialect.arith", feature = "dialect.scf", feature = "dialect.affine"))]
mod vector_to_gpu;
#[cfg(all(feature = "dialect.vector", feature = "dialect.gpu", feature = "dialect.nvgpu", feature = "dialect.memref", feature = "dialect.arith", feature = "dialect.scf", feature = "dialect.affine"))]
pub use vector_to_gpu::ConvertVectorToGpu;
#[cfg(all(feature = "dialect.tosa", feature = "dialect.ml_program"))]
mod tosa_to_ml_program;
#[cfg(all(feature = "dialect.tosa", feature = "dialect.ml_program"))]
pub use tosa_to_ml_program::TosaToMlProgram;
#[cfg(all(feature = "dialect.tosa", feature = "dialect.scf", feature = "dialect.tensor", feature = "dialect.arith"))]
mod tosa_to_scf;
#[cfg(all(feature = "dialect.tosa", feature = "dialect.scf", feature = "dialect.tensor", feature = "dialect.arith"))]
pub use tosa_to_scf::TosaToScf;
#[cfg(all(feature = "dialect.tosa", feature = "dialect.arith"))]
mod tosa_to_arith;
#[cfg(all(feature = "dialect.tosa", feature = "dialect.arith"))]
pub use tosa_to_arith::TosaToArith;
#[cfg(all(feature = "dialect.tosa", feature = "dialect.tensor", feature = "dialect.arith"))]
mod tosa_to_tensor;
#[cfg(all(feature = "dialect.tosa", feature = "dialect.tensor", feature = "dialect.arith"))]
pub use tosa_to_tensor::TosaToTensor;
#[cfg(all(feature = "dialect.tosa", feature = "dialect.linalg", feature = "dialect.tensor", feature = "dialect.arith"))]
mod _linalg;
#[cfg(all(feature = "dialect.tosa", feature = "dialect.linalg", feature = "dialect.tensor", feature = "dialect.arith", feature = "dialect.math"))]
mod tosa_to_linalg_named;
#[cfg(all(feature = "dialect.tosa", feature = "dialect.linalg", feature = "dialect.tensor", feature = "dialect.arith", feature = "dialect.math"))]
pub use tosa_to_linalg_named::TosaToLinalgNamed;
#[cfg(all(feature = "dialect.tosa", feature = "dialect.linalg", feature = "dialect.tensor", feature = "dialect.arith", feature = "dialect.math", feature = "dialect.scf", feature = "dialect.index"))]
mod tosa_to_linalg;
#[cfg(all(feature = "dialect.tosa", feature = "dialect.linalg", feature = "dialect.tensor", feature = "dialect.arith", feature = "dialect.math", feature = "dialect.scf", feature = "dialect.index"))]
pub use tosa_to_linalg::TosaToLinalg;
#[cfg(all(feature = "dialect.tensor", feature = "dialect.arith", feature = "dialect.func", feature = "dialect.spirv"))]
mod tensor_to_spirv;
#[cfg(all(feature = "dialect.tensor", feature = "dialect.arith", feature = "dialect.func", feature = "dialect.spirv"))]
pub use tensor_to_spirv::ConvertTensorToSpirv;
#[cfg(all(feature = "dialect.vector", feature = "dialect.arith", feature = "dialect.memref", feature = "dialect.ub", feature = "dialect.spirv"))]
mod vector_to_spirv;
#[cfg(all(feature = "dialect.vector", feature = "dialect.arith", feature = "dialect.memref", feature = "dialect.ub", feature = "dialect.spirv"))]
pub use vector_to_spirv::ConvertVectorToSpirv;
#[cfg(all(feature = "dialect.gpu", feature = "dialect.scf", feature = "dialect.arith", feature = "dialect.index", feature = "dialect.func", feature = "dialect.memref", feature = "dialect.vector", feature = "dialect.ub", feature = "dialect.spirv"))]
mod gpu_to_spirv;
#[cfg(all(feature = "dialect.gpu", feature = "dialect.scf", feature = "dialect.arith", feature = "dialect.index", feature = "dialect.func", feature = "dialect.memref", feature = "dialect.vector", feature = "dialect.ub", feature = "dialect.spirv"))]
pub use gpu_to_spirv::ConvertGpuToSpirv;
#[cfg(all(feature = "dialect.tosa", feature = "dialect.func", feature = "dialect.spirv"))]
mod tosa_to_spirv_tosa;
#[cfg(all(feature = "dialect.tosa", feature = "dialect.func", feature = "dialect.spirv"))]
pub use tosa_to_spirv_tosa::TosaToSpirvTosaMarkGraphConstants;
#[cfg(all(feature = "dialect.tosa", feature = "dialect.func", feature = "dialect.spirv"))]
pub use tosa_to_spirv_tosa::TosaToSpirvTosa;
#[cfg(all(feature = "dialect.complex", feature = "dialect.spirv"))]
mod complex_to_spirv;
#[cfg(all(feature = "dialect.complex", feature = "dialect.spirv"))]
pub use complex_to_spirv::ConvertComplexToSpirv;
#[cfg(all(feature = "dialect.math", feature = "dialect.spirv"))]
mod math_to_spirv;
#[cfg(all(feature = "dialect.math", feature = "dialect.spirv"))]
pub use math_to_spirv::ConvertMathToSpirv;
#[cfg(all(feature = "dialect.memref", feature = "dialect.spirv"))]
mod memref_to_spirv;
#[cfg(all(feature = "dialect.memref", feature = "dialect.spirv"))]
pub use memref_to_spirv::ConvertMemrefToSpirv;
#[cfg(all(feature = "dialect.arith", feature = "dialect.spirv"))]
mod arith_to_spirv;
#[cfg(all(feature = "dialect.arith", feature = "dialect.spirv"))]
pub use arith_to_spirv::ConvertArithToSpirv;
#[cfg(all(feature = "dialect.scf", feature = "dialect.arith", feature = "dialect.index", feature = "dialect.func", feature = "dialect.memref", feature = "dialect.spirv"))]
mod scf_to_spirv;
#[cfg(all(feature = "dialect.scf", feature = "dialect.arith", feature = "dialect.index", feature = "dialect.func", feature = "dialect.memref", feature = "dialect.spirv"))]
pub use scf_to_spirv::ConvertScfToSpirv;
#[cfg(all(feature = "dialect.func", feature = "dialect.spirv"))]
mod func_to_spirv;
#[cfg(all(feature = "dialect.func", feature = "dialect.spirv"))]
pub use func_to_spirv::ConvertFuncToSpirv;
#[cfg(all(feature = "dialect.cf", feature = "dialect.spirv"))]
mod cf_to_spirv;
#[cfg(all(feature = "dialect.cf", feature = "dialect.spirv"))]
pub use cf_to_spirv::ConvertCfToSpirv;
#[cfg(all(feature = "dialect.ub", feature = "dialect.spirv"))]
mod ub_to_spirv;
#[cfg(all(feature = "dialect.ub", feature = "dialect.spirv"))]
pub use ub_to_spirv::ConvertUbToSpirv;
#[cfg(all(feature = "dialect.index", feature = "dialect.spirv"))]
mod index_to_spirv;
#[cfg(all(feature = "dialect.index", feature = "dialect.spirv"))]
pub use index_to_spirv::ConvertIndexToSpirv;
#[cfg(all(feature = "dialect.math", feature = "dialect.emitc"))]
mod math_to_emitc;
#[cfg(all(feature = "dialect.math", feature = "dialect.emitc"))]
pub use math_to_emitc::ConvertMathToEmitc;
#[cfg(all(feature = "dialect.emitc", any(feature = "dialect.arith", feature = "dialect.func", feature = "dialect.scf", feature = "dialect.memref")))]
mod _emitc;
#[cfg(all(feature = "dialect.arith", feature = "dialect.emitc"))]
mod arith_to_emitc;
#[cfg(all(feature = "dialect.arith", feature = "dialect.emitc"))]
pub use arith_to_emitc::ConvertArithToEmitc;
#[cfg(all(feature = "dialect.func", feature = "dialect.emitc"))]
mod func_to_emitc;
#[cfg(all(feature = "dialect.func", feature = "dialect.emitc"))]
pub use func_to_emitc::ConvertFuncToEmitc;
#[cfg(all(feature = "dialect.scf", feature = "dialect.emitc"))]
mod scf_to_emitc;
#[cfg(all(feature = "dialect.scf", feature = "dialect.emitc"))]
pub use scf_to_emitc::ConvertScfToEmitc;
#[cfg(all(feature = "dialect.memref", feature = "dialect.emitc"))]
mod memref_to_emitc;
#[cfg(all(feature = "dialect.memref", feature = "dialect.emitc"))]
pub use memref_to_emitc::ConvertMemrefToEmitc;
#[cfg(all(feature = "dialect.wasmssa", feature = "dialect.func", feature = "dialect.arith", feature = "dialect.math", feature = "dialect.memref"))]
mod wasmssa_to_standard;
#[cfg(all(feature = "dialect.wasmssa", feature = "dialect.func", feature = "dialect.arith", feature = "dialect.math", feature = "dialect.memref"))]
pub use wasmssa_to_standard::RaiseWasmMlir;
#[cfg(all(feature = "dialect.bufferization", feature = "dialect.scf"))]
mod bufferization_to_memref;
#[cfg(all(feature = "dialect.bufferization", feature = "dialect.scf"))]
pub use bufferization_to_memref::ConvertBufferizationToMemref;
#[cfg(all(feature = "dialect.emitc", feature = "dialect.arith", feature = "dialect.func", feature = "dialect.memref", feature = "dialect.scf"))]
mod to_emitc;
#[cfg(all(feature = "dialect.emitc", feature = "dialect.arith", feature = "dialect.func", feature = "dialect.memref", feature = "dialect.scf"))]
pub use to_emitc::ConvertToEmitc;
#[cfg(all(feature = "dialect.scf", feature = "dialect.cf", feature = "dialect.arith"))]
mod scf_to_cf;
#[cfg(all(feature = "dialect.scf", feature = "dialect.cf", feature = "dialect.arith"))]
pub use scf_to_cf::ConvertScfToCf;
#[cfg(all(feature = "dialect.scf", feature = "dialect.cf", feature = "dialect.arith"))]
pub(crate) use scf_to_cf::{ScfCfRegistry, ScfToCfPatterns};
