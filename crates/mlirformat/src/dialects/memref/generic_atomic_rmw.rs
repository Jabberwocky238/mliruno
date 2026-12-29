use super::*;

/// `memref.generic_atomic_rmw %m[%i, ..] : memref<..> { ^bb0(%old: t): .. memref.atomic_yield %new : t } {attrs}`
///
/// 结果类型是 memref 的元素类型。
#[mlir::op(
    "memref.generic_atomic_rmw",
    traits(SingleBlock, IndexedAccess(memref, indices), Reads(memref), Writes(memref)),
    verify(GenericAtomicBody(atomic_body, result))
)]
pub struct GenericAtomicRMWOp {
    pub memref: ValueId,
    #[dtype(is = index)]
    pub indices: Vec<ValueId>,
    pub atomic_body: RegionId,
    pub result: Ty,
}

impl<'a> IRParse<'a> for GenericAtomicRMWOp {
    fn ir_parse(ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut op = GenericAtomicRMWOp { memref: p.value(ssa)?, ..Default::default() };
        p.expect("[")?;
        op.indices = p.list("]", |p| p.value(ssa))?;
        p.expect(":")?;
        let memref_ty = p.ty()?;
        op.result = crate::Shaped::elem_of(memref_ty, ssa.cfg().interners());
        p.typed(ssa, op.memref, memref_ty);
        for v in &op.indices {
            p.typed(ssa, *v, Ty::INDEX);
        }
        op.atomic_body = p.region(ctx, ssa)?;
        op.attrs = p.opt_dict()?;
        Ok(op)
    }
}

impl IRPrint for GenericAtomicRMWOp {
    fn ir_print(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let mut out = format!(" {}[{}] : {} ", p.value(self.memref), p.values(&self.indices), Printer::type_text(ssa.cfg().interners(), ssa.value(self.memref).ty()));
        out.push_str(&p.region(ctx, ssa, self.atomic_body, true));
        out.push_str(&p.attr_dict(ssa.cfg().interners(), &self.attrs, &[]));
        out
    }
}
