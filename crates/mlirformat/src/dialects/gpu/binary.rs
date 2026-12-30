use super::*;

use mlircontext::Attr;

use crate::{Const, SymbolName};

#[mlir::op(
    "gpu.binary",
    format = "$sym_name ` ` (`<` $offloadingHandler^ `>`)? attr-dict $objects",
    traits(ConfinedAttr<GPUObjectArrayAttr, ArrayMinCount<1>>(objects))
)]
pub struct BinaryOp {
    pub sym_name: SymbolName,
    #[name = "offloadingHandler"]
    #[attr(default = "#gpu.select_object")]
    pub offloading_handler: Option<Attr>,
    pub objects: Attr,
}

/// 符号：没有可见性与链接属性：`public`、`external`
impl crate::Symbol for BinaryOp {
    #[inline]
    fn name<'s>(&'s self, ctx: &'s mlircontext::Context) -> &'s str {
        Const::str_of(ctx, self.sym_name.0).unwrap_or("")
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
