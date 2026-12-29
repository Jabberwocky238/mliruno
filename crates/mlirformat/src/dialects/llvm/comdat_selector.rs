use super::*;

use mlircontext::Attr;

#[mlir::op(
    "llvm.comdat_selector",
    format = "$sym_name $comdat attr-dict",
    traits(StrAttr(sym_name))
)]
pub struct ComdatSelectorOp {
    #[attr(symbol)]
    pub sym_name: Attr,
    pub comdat: Comdat,
}

/// 符号：COMDAT 选择子：`public`、`external`
impl crate::Symbol for ComdatSelectorOp {
    #[inline]
    fn name<'s>(&'s self, itn: &'s mlircontext::Interners) -> &'s str {
        crate::Body::str(itn, self.sym_name).unwrap_or("")
    }

    #[inline]
    fn visibility(&self, _: &mlircontext::Interners) -> crate::SymbolVisibility {
        crate::SymbolVisibility::Public
    }

    #[inline]
    fn linkage(&self, _: &mlircontext::Interners) -> crate::Linkage {
        crate::Linkage::External
    }
}
