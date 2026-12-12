use super::*;

/// `scf.forall.in_parallel { .. } {attrs}`：没有终结符
#[mlir::op(
    "scf.forall.in_parallel",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, HasOnlyGraphRegion, IsTerminator, NoMemoryEffect, NoTerminator, ReturnLike, SingleBlock, InParallelBody(region))
)]
pub struct InParallelOp {
    pub region: RegionId,
}

impl<'a> IRParse<'a> for InParallelOp {
    fn ir_parse(ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut op = InParallelOp { region: p.region(ctx, ssa)?, ..Default::default() };
        if ssa.region(op.region).blocks().is_empty() {
            ssa.region_mut(op.region).add_block();
        }
        op.attrs = p.opt_dict()?.into_iter().map(IntoStatic::into_static).collect();
        Ok(op)
    }
}

impl IRPrint for InParallelOp {
    fn ir_print(&self, ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        format!(" {}{}", p.region(ctx, ssa, self.region, false), p.attr_dict(&self.attrs, &[]))
    }
}
