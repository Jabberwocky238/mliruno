use alloc::vec::Vec;

use mlircontext::Attr;

use crate::mlir;

/// 元数据结点：`#llvm.md_node<#llvm.md_const<0 : i32>, #llvm.md_string<"foo.buffer">>`，可以为空，可以嵌套
#[mlir::attr(
    "llvm.md_node",
    format = "`<` ($operands^)? `>`"
)]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MDNode {
    #[param(default)]
    pub operands: Vec<Attr>,
}
