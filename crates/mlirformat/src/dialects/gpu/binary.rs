use super::*;

use mlircontext::Attr;

#[mlir::op(
    "gpu.binary",
    format = "$sym_name ` ` (`<` $offloadingHandler^ `>`)? attr-dict $objects",
    traits(ConfinedAttr<GPUObjectArrayAttr, ArrayMinCount<1>>(objects))
)]
pub struct BinaryOp {
    #[attr(symbol)]
    pub sym_name: Attr,
    #[name = "offloadingHandler"]
    #[attr(default = "#gpu.select_object")]
    pub offloading_handler: Option<Attr>,
    pub objects: Attr,
}

/// 符号：没有可见性与链接属性：`public`、`external`
impl crate::Symbol for BinaryOp {
    #[inline]
    fn name<'s>(&'s self, itn: &'s mlircontext::Interners) -> &'s str {
        Body::str(itn, self.sym_name).unwrap_or("")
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
