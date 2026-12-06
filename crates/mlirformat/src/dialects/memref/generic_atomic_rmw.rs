use super::*;

/// `memref.generic_atomic_rmw %m[%i, ..] : memref<..> { ^bb0(%old: t): .. memref.atomic_yield %new : t } {attrs}`
///
/// 结果类型是 memref 的元素类型。
#[mlir::op(
    "memref.generic_atomic_rmw",
    results(result),
    traits(SingleBlock)
)]
pub struct GenericAtomicRMWOp {
    #[slot(memref_ty)]
    pub memref: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    pub atomic_body: RegionId,
    pub memref_ty: Type<'static>,
    #[dtype(is = index)]
    pub indices_ty: Type<'static>,
    pub result: Type<'static>,
}

impl<'a> IRParse<'a> for GenericAtomicRMWOp {
    fn ir_parse(ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut op = GenericAtomicRMWOp { memref: p.value(ssa)?, ..Default::default() };
        p.expect("[")?;
        op.indices = p.list("]", |p| p.value(ssa))?;
        p.expect(":")?;
        op.memref_ty = p.ty()?.into_static();
        op.indices_ty = Type::Index;
        op.result = op.memref_ty.element_type().clone();
        p.typed(ssa, op.memref, op.memref_ty.clone());
        for v in &op.indices {
            p.typed(ssa, *v, Type::Index);
        }
        op.atomic_body = p.region(ctx, ssa)?;
        op.attrs = p.opt_dict()?.into_iter().map(IntoStatic::into_static).collect();
        Ok(op)
    }
}

impl IRPrint for GenericAtomicRMWOp {
    fn ir_print(&self, ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let mut out = format!(" {}[{}] : {} ", p.value(self.memref), p.values(&self.indices), ssa.value_type(self.memref));
        out.push_str(&p.region(ctx, ssa, self.atomic_body, true));
        out.push_str(&p.attr_dict(&self.attrs, &[]));
        out
    }
}
