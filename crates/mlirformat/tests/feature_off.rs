//! P1-8: with a dialect's feature off, reading its op is `unregistered op`. Each test is built
//! only where its dialect is off:
//! `cargo test -p mlirformat --no-default-features --features std,dialect.<other> --test feature_off`.
//! Written by `scripts/accept/feature_off_tests.py`.

#[allow(unused_imports)]
use mlirformat::MlirOpt;

/// Reading the generic op `name` is `unregistered op `name``
#[allow(dead_code)]
fn unregistered(name: &str) {
    let opt = MlirOpt::upstream();
    let src = format!("\"{name}\"() : () -> ()");
    let e = opt.parse_op(&[], &src, &moremath::ThreadSingle).err().unwrap_or_else(|| panic!("`{name}` read with its dialect off"));
    assert_eq!(e.msg, format!("unregistered op `{name}`"));
}

#[cfg(not(feature = "dialect.acc"))]
#[test]
fn acc_off() {
    unregistered("acc.atomic.capture");
}

#[cfg(not(feature = "dialect.affine"))]
#[test]
fn affine_off() {
    unregistered("affine.apply");
}

#[cfg(not(feature = "dialect.amdgpu"))]
#[test]
fn amdgpu_off() {
    unregistered("amdgpu.dot");
}

#[cfg(not(feature = "dialect.arith"))]
#[test]
fn arith_off() {
    unregistered("arith.addf");
}

#[cfg(not(feature = "dialect.arm_neon"))]
#[test]
fn arm_neon_off() {
    unregistered("arm_neon.intr.bfmmla");
}

#[cfg(not(feature = "dialect.arm_sme"))]
#[test]
fn arm_sme_off() {
    unregistered("arm_sme.copy_tile");
}

#[cfg(not(feature = "dialect.arm_sve"))]
#[test]
fn arm_sve_off() {
    unregistered("arm_sve.convert_from_svbool");
}

#[cfg(not(feature = "dialect.async"))]
#[test]
fn async_off() {
    unregistered("async.add_to_group");
}

#[cfg(not(feature = "dialect.bufferization"))]
#[test]
fn bufferization_off() {
    unregistered("bufferization.alloc_tensor");
}

#[cfg(not(feature = "dialect.cf"))]
#[test]
fn cf_off() {
    unregistered("cf.assert");
}

#[cfg(not(feature = "dialect.complex"))]
#[test]
fn complex_off() {
    unregistered("complex.abs");
}

#[cfg(not(feature = "dialect.emitc"))]
#[test]
fn emitc_off() {
    unregistered("emitc.add");
}

#[cfg(not(feature = "dialect.func"))]
#[test]
fn func_off() {
    unregistered("func.call");
}

#[cfg(not(feature = "dialect.gpu"))]
#[test]
fn gpu_off() {
    unregistered("gpu.all_reduce");
}

#[cfg(not(feature = "dialect.index"))]
#[test]
fn index_off() {
    unregistered("index.add");
}

#[cfg(not(feature = "dialect.irdl"))]
#[test]
fn irdl_off() {
    unregistered("irdl.all_of");
}

#[cfg(not(feature = "dialect.linalg"))]
#[test]
fn linalg_off() {
    unregistered("linalg.abs");
}

#[cfg(not(feature = "dialect.llvm"))]
#[test]
fn llvm_off() {
    unregistered("llvm.add");
}

#[cfg(not(feature = "dialect.math"))]
#[test]
fn math_off() {
    unregistered("math.absf");
}

#[cfg(not(feature = "dialect.memref"))]
#[test]
fn memref_off() {
    unregistered("memref.alloca");
}

#[cfg(not(feature = "dialect.ml_program"))]
#[test]
fn ml_program_off() {
    unregistered("ml_program.func");
}

#[cfg(not(feature = "dialect.mpi"))]
#[test]
fn mpi_off() {
    unregistered("mpi.allgather");
}

#[cfg(not(feature = "dialect.nvgpu"))]
#[test]
fn nvgpu_off() {
    unregistered("nvgpu.device_async_copy");
}

#[cfg(not(feature = "dialect.nvvm"))]
#[test]
fn nvvm_off() {
    unregistered("nvvm.addf");
}

#[cfg(not(feature = "dialect.omp"))]
#[test]
fn omp_off() {
    unregistered("omp.affinity_entry");
}

#[cfg(not(feature = "dialect.pdl"))]
#[test]
fn pdl_off() {
    unregistered("pdl.apply_native_constraint");
}

#[cfg(not(feature = "dialect.pdl_interp"))]
#[test]
fn pdl_interp_off() {
    unregistered("pdl_interp.apply_constraint");
}

#[cfg(not(feature = "dialect.ptr"))]
#[test]
fn ptr_off() {
    unregistered("ptr.constant");
}

#[cfg(not(feature = "dialect.quant"))]
#[test]
fn quant_off() {
    unregistered("quant.dcast");
}

#[cfg(not(feature = "dialect.rocdl"))]
#[test]
fn rocdl_off() {
    unregistered("rocdl.asyncmark");
}

#[cfg(not(feature = "dialect.scf"))]
#[test]
fn scf_off() {
    unregistered("scf.condition");
}

#[cfg(not(feature = "dialect.shape"))]
#[test]
fn shape_off() {
    unregistered("shape.add");
}

#[cfg(not(feature = "dialect.shard"))]
#[test]
fn shard_off() {
    unregistered("shard.all_gather");
}

#[cfg(not(feature = "dialect.smt"))]
#[test]
fn smt_off() {
    unregistered("smt.and");
}

#[cfg(not(feature = "dialect.sparse_tensor"))]
#[test]
fn sparse_tensor_off() {
    unregistered("sparse_tensor.assemble");
}

#[cfg(not(feature = "dialect.spirv"))]
#[test]
fn spirv_off() {
    unregistered("spirv.AccessChain");
}

#[cfg(not(feature = "dialect.tensor"))]
#[test]
fn tensor_off() {
    unregistered("tensor.bitcast");
}

#[cfg(not(feature = "dialect.tosa"))]
#[test]
fn tosa_off() {
    unregistered("tosa.abs");
}

#[cfg(not(feature = "dialect.transform"))]
#[test]
fn transform_off() {
    unregistered("transform.affine.simplify_bounded_affine_ops");
}

#[cfg(not(feature = "dialect.ub"))]
#[test]
fn ub_off() {
    unregistered("ub.poison");
}

#[cfg(not(feature = "dialect.vcix"))]
#[test]
fn vcix_off() {
    unregistered("vcix.v.iv");
}

#[cfg(not(feature = "dialect.vector"))]
#[test]
fn vector_off() {
    unregistered("vector.bitcast");
}

#[cfg(not(feature = "dialect.wasmssa"))]
#[test]
fn wasmssa_off() {
    unregistered("wasmssa.abs");
}

#[cfg(not(feature = "dialect.x86"))]
#[test]
fn x86_off() {
    unregistered("x86.amx.tile_load");
}

#[cfg(not(feature = "dialect.xegpu"))]
#[test]
fn xegpu_off() {
    unregistered("xegpu.alloc_nbarrier");
}

#[cfg(not(feature = "dialect.xevm"))]
#[test]
fn xevm_off() {
    unregistered("xevm.blockload");
}
