use super::*;

#[mlir::op(
    "gpu.binary",
    format = "$sym_name ` ` (`<` $offloadingHandler^ `>`)? attr-dict $objects",
    traits(ConfinedAttr<GPUObjectArrayAttr, ArrayMinCount<1>>(objects))
)]
pub struct BinaryOp {
    #[attr(symbol)]
    pub sym_name: Attribute<'static>,
    #[name = "offloadingHandler"]
    #[attr(default = "#gpu.select_object")]
    pub offloading_handler: Option<Attribute<'static>>,
    pub objects: Attribute<'static>,
}

/// 符号：没有可见性与链接属性：`public`、`external`
impl crate::Symbol for BinaryOp {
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
