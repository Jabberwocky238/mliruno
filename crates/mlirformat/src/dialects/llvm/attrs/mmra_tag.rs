use alloc::string::String;

use crate::mlir;

/// 放宽内存模型的标注：`#llvm.mmra_tag<"amdgpu-synchronize-as":"local">`
#[mlir::attr(
    "llvm.mmra_tag",
    format = "`<` $prefix `` `:` `` $suffix `>`"
)]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MMRATag {
    pub prefix: String,
    pub suffix: String,
}
