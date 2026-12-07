use super::*;

#[mlir::op(
    "gpu.module",
    format = "$sym_name (`<` $offloadingHandler^ `>`)? ($targets^)? attr-dict-with-keyword $bodyRegion",
    traits(HasDefaultDLTIDataLayout, HasOnlyGraphRegion, IsIsolatedFromAbove, NoRegionArguments, NoTerminator, SingleBlock, SymbolTable)
)]
pub struct GPUModuleOp {
    #[attr(symbol)]
    pub sym_name: Attribute<'static>,
    pub targets: Option<Attribute<'static>>,
    #[name = "offloadingHandler"]
    pub offloading_handler: Option<Attribute<'static>>,
    #[name = "bodyRegion"]
    pub body_region: RegionId,
}

/// 符号：没有可见性与链接属性：`public`、`external`
impl crate::Symbol for GPUModuleOp {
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
