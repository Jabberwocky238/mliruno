use super::*;

/// `vector.mask %mask[, %passthru] { 被遮罩的 op } {attrs} : vector<..xi1>[ -> t, ..]`
///
/// region 只写被遮罩的那个 op（就地写在一行里），隐式的 `vector.yield` 交出它的结果。
#[mlir::op(
    "vector.mask",
    traits(HasRecursiveMemoryEffects, NoRegionArguments, SingleBlock)
)]
pub struct MaskOp {
    pub mask: ValueId,
    pub passthru: Vec<ValueId>,
    #[name = "maskRegion"]
    pub mask_region: RegionId,
    pub results: Vec<Ty>,
}

impl<'a> IRParse<'a> for MaskOp {
    fn ir_parse(ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut op = MaskOp { mask: p.value(ssa)?, ..Default::default() };
        if p.eat(",") {
            op.passthru.push(p.value(ssa)?);
        }
        op.mask_region = p.region(ctx, ssa)?;
        // 隐式终结符（MLIR 的 `MaskOp::ensureTerminator`）：只有一个 op 时交出它的结果，否则不带 operand
        let block = match ssa.region(op.mask_region).blocks().first() {
            Some(&b) => b,
            None => ssa.region_mut(op.mask_region).add_block(),
        };
        let ops: Vec<_> = ssa.block(block).ops().collect();
        match ops[..] {
            [o] if !ssa.op(o).is::<crate::dialects::vector::YieldOp>() => {
                let results = ssa.op(o).results().to_vec();
                p.emit_by_name(ssa, block, "vector.yield", &results, &[], Vec::new());
            }
            _ => p.close_region(ssa, op.mask_region, "vector.yield"),
        }
        op.attrs = p.opt_dict()?.into_iter().map(IntoStatic::into_static).collect();
        p.expect(":")?;
        let mask_ty = p.ty()?.into_static();
        if p.eat("->") {
            op.results = p.arrow_types()?.iter().map(|t| ssa.interners().legacy_ty(t)).collect();
        }
        p.typed(ssa, op.mask, mask_ty.clone());
        if let Some(&v) = op.passthru.first() {
            let Some(t) = op.results.first().map(|&t| ssa.interners().legacy_type(t).clone()) else { return p.err("expects a result if passthru operand is provided") };
            p.typed(ssa, v, t.clone());
        }
        Ok(op)
    }
}

impl IRPrint for MaskOp {
    fn ir_print(&self, ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let mut out = format!(" {}", p.value(self.mask));
        for v in &self.passthru {
            out.push_str(&format!(", {}", p.value(*v)));
        }
        out.push_str(" { ");
        if let Some(o) = ssa.region(self.mask_region).blocks().first().and_then(|b| ssa.block(*b).ops().next()) {
            out.push_str(&p.op_inline(ctx, ssa, o));
        }
        out.push_str(" }");
        out.push_str(&p.attr_dict(&self.attrs, &[]));
        out.push_str(&format!(" : {}", ssa.value(self.mask).ty()));
        if !self.results.is_empty() {
            out.push_str(&format!(" -> {}", mlircontext::Type::join(&self.results.iter().map(|&t| ssa.interners().legacy_type(t).clone()).collect::<Vec<_>>())));
        }
        out
    }
}
