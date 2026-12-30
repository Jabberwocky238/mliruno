use super::*;

use crate::SymbolName;

#[mlir::op(
    "llvm.comdat_selector",
    format = "$sym_name $comdat attr-dict",
    traits(StrAttr(sym_name))
)]
pub struct ComdatSelectorOp {
    pub sym_name: SymbolName,
    pub comdat: Comdat,
}

/// 符号：COMDAT 选择子：`public`、`external`
impl crate::Symbol for ComdatSelectorOp {
    #[inline]
    fn name<'s>(&'s self, ctx: &'s mlircontext::Context) -> &'s str {
        crate::Const::str_of(ctx, self.sym_name.0).unwrap_or("")
    }

    #[inline]
    fn visibility(&self, _: &mlircontext::Context) -> crate::SymbolVisibility {
        crate::SymbolVisibility::Public
    }

    #[inline]
    fn linkage(&self, _: &mlircontext::Context) -> crate::Linkage {
        crate::Linkage::External
    }
}
