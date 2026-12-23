//! [`Symbol`]：带符号的 op（`func.func`、`llvm.func`、`memref.global` 等）各自实现，从自己的字段给出符号名、可见性与链接属性

use alloc::string::String;

use mlircontext::{Op, OpId};

use crate::ssacfg::SsaCfg;
use crate::mlir;

/// 符号 op：符号名、符号表里的可见性、链接属性。由 op 结构体从自己的字段返回，不按属性名在 `Operation` 上查
pub trait Symbol {
    /// 符号名（`sym_name`）；匿名的（如不带名字的 `builtin.module`）为空串
    fn name(&self) -> &str;

    /// 符号表里的可见性（`sym_visibility`）
    fn visibility(&self) -> SymbolVisibility;

    /// 链接属性：llvm 方言取自己的 `linkage`，其余按各自语义给缺省值
    fn linkage(&self) -> Linkage;

    /// 直接从 `op` 读符号名；不是这种 op 时为 `None`。属性多的 op 改写它，不必转出整个结构体
    fn name_at(ssa: &SsaCfg<'_>, op: OpId) -> Option<String>
    where
        Self: Sized + for<'a> Op<'a>,
    {
        ssa.op(op).get::<Self>().map(|t| String::from(t.name()))
    }

    /// 直接从 `op` 读链接属性，同 [`Self::name_at`]
    fn linkage_at(ssa: &SsaCfg<'_>, op: OpId) -> Option<Linkage>
    where
        Self: Sized + for<'a> Op<'a>,
    {
        ssa.op(op).get::<Self>().map(|t| t.linkage())
    }
}

// [`SymbolVisibility`]：符号在符号表里的可见性（MLIR 的 `sym_visibility`）

/// 符号可见性：`public`（缺省）、`private`（只在所在符号表里）、`nested`（外层符号表也能看见，但不出模块）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SymbolVisibility {
    #[default]
    Public,
    Private,
    Nested,
}

impl SymbolVisibility {
    /// `sym_visibility` 的取值；没有该属性或不认识时为 `Public`
    #[inline]
    pub fn from_word(w: Option<&str>) -> Self {
        match w {
            Some("private") => SymbolVisibility::Private,
            Some("nested") => SymbolVisibility::Nested,
            _ => SymbolVisibility::Public,
        }
    }
}

// [`Linkage`]：符号的链接属性，取值同 LLVM 的 `LinkageTypes`（关键字与整数同上游 `LLVMEnums.td` 的 `Linkage`）

/// 链接属性：决定目标文件里符号的绑定（局部 / 全局 / 弱）与是否进 COMDAT
#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[cases(int = "i64", dialect = "llvm.linkage")]
pub enum Linkage {
    /// 只在本模块可见，连符号表都不进
    #[case = "private"]
    Private,
    /// 只在本模块可见（局部符号）
    #[case = "internal"]
    Internal,
    /// 定义只供优化参考，实际由别的模块给出
    #[case = "available_externally"]
    AvailableExternally,
    /// 同名定义可合并，没人用可以丢
    #[case = "linkonce"]
    Linkonce,
    /// 同名定义可合并（弱符号）
    #[case = "weak"]
    Weak,
    /// 未初始化的公共块
    #[case = "common"]
    Common,
    /// 同名数组首尾相接
    #[case = "appending"]
    Appending,
    /// 外部弱引用：找不到时为空
    #[case = "extern_weak"]
    ExternWeak,
    /// 同 `linkonce`，且各定义保证等价
    #[case = "linkonce_odr"]
    LinkonceOdr,
    /// 同 `weak`，且各定义保证等价
    #[case = "weak_odr"]
    WeakOdr,
    /// 全局可见
    #[case = "external"]
    External,
}

impl Linkage {
    /// 目标文件里是局部符号
    #[inline]
    pub fn is_local(self) -> bool {
        matches!(self, Linkage::Private | Linkage::Internal)
    }

    /// 目标文件里是弱符号
    #[inline]
    pub fn is_weak(self) -> bool {
        matches!(self, Linkage::Linkonce | Linkage::LinkonceOdr | Linkage::Weak | Linkage::WeakOdr | Linkage::ExternWeak | Linkage::Common)
    }

    /// 同名定义要合并（放进 COMDAT）
    #[inline]
    pub fn is_mergeable(self) -> bool {
        matches!(self, Linkage::Linkonce | Linkage::LinkonceOdr | Linkage::Weak | Linkage::WeakOdr)
    }
}

#[cfg(test)]
mod tests {
    use super::Linkage;
    use crate::Cases;

    #[test]
    fn words_and_numbers_follow_llvm() {
        assert_eq!(Linkage::from_word("linkonce_odr"), Some(Linkage::LinkonceOdr));
        assert_eq!(Linkage::External.word(), "external");
        // 整数同 LLVMEnums.td：private 0 … external 10
        assert_eq!((Linkage::Private.index(), Linkage::External.index()), (0, 10));
        assert!(Linkage::Internal.is_local() && Linkage::WeakOdr.is_weak() && Linkage::WeakOdr.is_mergeable());
        assert!(!Linkage::External.is_local() && !Linkage::ExternWeak.is_mergeable());
    }
}
