use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::Ty;

use crate::mlir;

/// target 扩展类型 `!llvm.target<"spirv.Image", void, 1, 0>`
#[mlir::ty(
    "llvm.target",
    format = "`<` $name `` llvm_params($types, $ints) `>`"
)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LlvmTarget {
    pub name: String,
    pub types: Vec<Ty>,
    pub ints: Vec<u32>,
}
