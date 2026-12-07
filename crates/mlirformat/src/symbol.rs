//! [`Symbol`]：带符号的 op（`func.func`、`llvm.func`、`memref.global` 等）各自实现，从自己的字段给出符号名、可见性与链接属性

use crate::{Linkage, SymbolVisibility};

/// 符号 op：符号名、符号表里的可见性、链接属性。由 op 结构体从自己的字段返回，不按属性名在 `Operation` 上查
pub trait Symbol {
    /// 符号名（`sym_name`）；匿名的（如不带名字的 `builtin.module`）为空串
    fn name(&self) -> &str;

    /// 符号表里的可见性（`sym_visibility`）
    fn visibility(&self) -> SymbolVisibility;

    /// 链接属性：llvm 方言取自己的 `linkage`，其余按各自语义给缺省值
    fn linkage(&self) -> Linkage;
}
