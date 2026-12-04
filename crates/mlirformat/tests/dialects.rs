//! Each dialect's chunks of the upstream corpus: read with every upstream dialect and printed, they
//! are `mlir-opt`'s custom form (P1-5, dialect by dialect)

mod common;

use common::Fixtures;

#[cfg(feature = "dialect.affine")]
#[test]
fn affine() {
    Fixtures::check_dialect("affine");
}

#[cfg(feature = "dialect.amdgpu")]
#[test]
fn amdgpu() {
    Fixtures::check_dialect("amdgpu");
}

#[cfg(feature = "dialect.arm_neon")]
#[test]
fn arm_neon() {
    Fixtures::check_dialect("arm_neon");
}

#[cfg(feature = "dialect.arm_sme")]
#[test]
fn arm_sme() {
    Fixtures::check_dialect("arm_sme");
}

#[cfg(feature = "dialect.arm_sve")]
#[test]
fn arm_sve() {
    Fixtures::check_dialect("arm_sve");
}

#[cfg(feature = "dialect.async")]
#[test]
fn r#async() {
    Fixtures::check_dialect("async");
}

#[cfg(feature = "dialect.bufferization")]
#[test]
fn bufferization() {
    Fixtures::check_dialect("bufferization");
}

#[cfg(feature = "dialect.emitc")]
#[test]
fn emitc() {
    Fixtures::check_dialect("emitc");
}

#[cfg(feature = "dialect.gpu")]
#[test]
fn gpu() {
    Fixtures::check_dialect("gpu");
}

#[cfg(feature = "dialect.linalg")]
#[test]
fn linalg() {
    Fixtures::check_dialect("linalg");
}

#[cfg(feature = "dialect.llvm")]
#[test]
fn llvm() {
    Fixtures::check_dialect("llvm");
}

#[cfg(feature = "dialect.memref")]
#[test]
fn memref() {
    Fixtures::check_dialect("memref");
}

#[cfg(feature = "dialect.nvgpu")]
#[test]
fn nvgpu() {
    Fixtures::check_dialect("nvgpu");
}

#[cfg(feature = "dialect.nvvm")]
#[test]
fn nvvm() {
    Fixtures::check_dialect("nvvm");
}

#[cfg(feature = "dialect.rocdl")]
#[test]
fn rocdl() {
    Fixtures::check_dialect("rocdl");
}

#[cfg(feature = "dialect.pdl")]
#[test]
fn pdl() {
    Fixtures::check_dialect("pdl");
}

#[cfg(feature = "dialect.scf")]
#[test]
fn scf() {
    Fixtures::check_dialect("scf");
}

#[cfg(feature = "dialect.shape")]
#[test]
fn shape() {
    Fixtures::check_dialect("shape");
}

#[cfg(feature = "dialect.spirv")]
#[test]
fn spirv() {
    Fixtures::check_dialect("spirv");
}

#[cfg(feature = "dialect.tensor")]
#[test]
fn tensor() {
    Fixtures::check_dialect("tensor");
}

#[cfg(feature = "dialect.tosa")]
#[test]
fn tosa() {
    Fixtures::check_dialect("tosa");
}

#[cfg(feature = "dialect.vector")]
#[test]
fn vector() {
    Fixtures::check_dialect("vector");
}

#[cfg(feature = "dialect.x86")]
#[test]
fn x86() {
    Fixtures::check_dialect("x86");
}

#[cfg(feature = "dialect.xegpu")]
#[test]
fn xegpu() {
    Fixtures::check_dialect("xegpu");
}

#[cfg(feature = "dialect.xevm")]
#[test]
fn xevm() {
    Fixtures::check_dialect("xevm");
}
