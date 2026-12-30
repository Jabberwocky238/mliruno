use super::*;

use mlircontext::Attr;

use crate::{Const, SymbolName};

#[mlir::op(
    "gpu.module",
    format = "$sym_name (`<` $offloadingHandler^ `>`)? ($targets^)? attr-dict-with-keyword $bodyRegion",
    traits(HasOnlyGraphRegion, IsIsolatedFromAbove, NoRegionArguments, NoTerminator, SingleBlock, SymbolTable)
)]
pub struct GPUModuleOp {
    pub sym_name: SymbolName,
    pub targets: Option<Attr>,
    #[name = "offloadingHandler"]
    pub offloading_handler: Option<Attr>,
    #[name = "bodyRegion"]
    pub body_region: RegionId,
}

/// 符号：没有可见性与链接属性：`public`、`external`
impl crate::Symbol for GPUModuleOp {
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
