use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::Ty;

use crate::mlir;

/// `!llvm.struct<["name",] [packed] (T, ..)>`
#[mlir::ty(
    "llvm.struct",
    format = "`<` ($name^)? `` llvm_body($packed, $opaque, $fields, ref($name)) `>`"
)]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LlvmStruct {
    /// 具名结构体的名字；字面结构体为 `None`
    pub name: Option<String>,
    pub packed: bool,
    /// 具名结构体写的是 `opaque`（没有字段）
    pub opaque: bool,
    /// 字段类型；`opaque`、只写名字的引用（在自己的字段里）为 `None`
    pub fields: Option<Vec<Ty>>,
}
