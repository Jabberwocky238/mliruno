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
    #[region]
    pub mask_region: RegionId,
    pub results: Vec<Type<'static>>,
}

impl<'a> IRParse<'a> for MaskOp {
    fn ir_parse(ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut op = MaskOp { mask: p.value(ssa)?, ..Default::default() };
        if p.eat(",") {
            op.passthru.push(p.value(ssa)?);
        }
        op.mask_region = p.region(ctx, ssa)?;
        // 隐式终结符（MLIR 的 `MaskOp::ensureTerminator`）：只有一个 op 时交出它的结果，否则不带 operand
        let block = match ssa.blocks(op.mask_region).first() {
            Some(&b) => b,
            None => ssa.add_block(op.mask_region),
        };
        let ops: Vec<_> = ssa.block_ops(block).collect();
        match ops[..] {
            [o] if ssa.name(o) != "vector.yield" => {
                let results = ssa.results(o).to_vec();
                p.emit_by_name(ssa, block, "vector.yield", &results, &[], Vec::new());
            }
            _ => p.close_region(ssa, op.mask_region, "vector.yield"),
        }
        op.attrs = p.opt_dict()?.into_iter().map(IntoStatic::into_static).collect();
        p.expect(":")?;
        let mask_ty = p.ty()?.into_static();
        if p.eat("->") {
            op.results = p.arrow_types()?.into_iter().map(IntoStatic::into_static).collect();
        }
        p.typed(ssa, op.mask, mask_ty.clone());
        if let Some(&v) = op.passthru.first() {
            let Some(t) = op.results.first().cloned() else { return p.err("expects a result if passthru operand is provided") };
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
        if let Some(o) = ssa.blocks(self.mask_region).first().and_then(|b| ssa.block_ops(*b).next()) {
            out.push_str(&p.op_inline(ctx, ssa, o));
        }
        out.push_str(" }");
        out.push_str(&p.attr_dict(&self.attrs, &[]));
        out.push_str(&format!(" : {}", ssa.value_type(self.mask)));
        if !self.results.is_empty() {
            out.push_str(&format!(" -> {}", mlircontext::Type::join(&self.results)));
        }
        out
    }
}
