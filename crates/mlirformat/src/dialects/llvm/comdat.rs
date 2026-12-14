use super::*;

#[mlir::op(
    "llvm.comdat",
    format = "$sym_name $body attr-dict",
    traits(NoRegionArguments, NoTerminator, SymbolTable, StrAttr(sym_name))
)]
pub struct ComdatOp {
    #[attr(symbol)]
    pub sym_name: Attribute<'static>,
    pub body: RegionId,
}

/// 符号：COMDAT 表本身：`public`、`external`
impl crate::Symbol for ComdatOp {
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
