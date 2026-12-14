use super::*;

#[mlir::op(
    "llvm.comdat_selector",
    format = "$sym_name $comdat attr-dict",
    traits(StrAttr(sym_name))
)]
pub struct ComdatSelectorOp {
    #[attr(symbol)]
    pub sym_name: Attribute<'static>,
    pub comdat: Comdat,
}

/// 符号：COMDAT 选择子：`public`、`external`
impl crate::Symbol for ComdatSelectorOp {
    #[inline]
    fn name(&self) -> &str {
        match &self.sym_name {
            mlircontext::Attribute::Str { lit, .. } => lit,
            _ => "",
        }
    }

    #[inline]
    fn visibility(&self) -> crate::SymbolVisibility {
        crate::SymbolVisibility::Public
    }

    #[inline]
    fn linkage(&self) -> crate::Linkage {
        crate::Linkage::External
    }
}
