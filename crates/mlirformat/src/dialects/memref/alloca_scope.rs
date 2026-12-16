use super::*;

/// `memref.alloca_scope  [-> (t, ..)] { .. } {attrs}`
///
/// 照 MLIR 的 `AllocaScopeOp::print`：名字后两个空格；没有结果时省掉隐式的 `memref.alloca_scope.return`。
#[mlir::op(
    "memref.alloca_scope",
    traits(AutomaticAllocationScope, HasRecursiveMemoryEffects, NoRegionArguments, SingleBlock)
)]
pub struct AllocaScopeOp {
    #[name = "bodyRegion"]
    pub body_region: RegionId,
    pub results: Vec<Ty>,
}

impl<'a> IRParse<'a> for AllocaScopeOp {
    fn ir_parse(ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut op = AllocaScopeOp::default();
        if p.eat("->") {
            op.results = p.arrow_types()?.iter().map(|t| ssa.interners().legacy_ty(t)).collect();
        }
        op.body_region = p.region(ctx, ssa)?;
        p.close_region(ssa, op.body_region, "memref.alloca_scope.return");
        op.attrs = p.opt_dict()?.into_iter().map(IntoStatic::into_static).collect();
        Ok(op)
    }
}

impl IRPrint for AllocaScopeOp {
    fn ir_print(&self, ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let mut out = String::from(" ");
        let region = if self.results.is_empty() {
            p.region_eliding(ctx, ssa, self.body_region, false, "memref.alloca_scope.return")
        } else {
            out.push_str(&format!(" -> ({})", mlircontext::Type::join(&self.results.iter().map(|&t| ssa.interners().legacy_type(t).clone()).collect::<Vec<_>>())));
            p.region(ctx, ssa, self.body_region, false)
        };
        out.push(' ');
        out.push_str(&region);
        out.push_str(&p.attr_dict(&self.attrs, &[]));
        out
    }
}
