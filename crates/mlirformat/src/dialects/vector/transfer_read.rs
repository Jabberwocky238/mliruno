use super::*;

/// `vector.transfer_read %base[%i, ..], %padding[, %mask] {attrs} : memref<..>, vector<..>`
///
/// 次恒等的 `permutation_map` 与全 `false` 的 `in_bounds` 不写；padding 的类型是源的元素类型，mask 的类型由映射推出。
#[mlir::op(
    "vector.transfer_read",
    traits(AttrSizedOperandSegments, ConditionallySpeculatable, Reads(base))
)]
pub struct TransferReadOp {
    pub base: ValueId,
    #[dtype(is = index)]
    pub indices: Vec<ValueId>,
    pub padding: ValueId,
    pub mask: Vec<ValueId>,
    pub permutation_map: Attribute<'static>,
    pub in_bounds: Attribute<'static>,
    pub vector: Ty,
}

impl<'a> IRParse<'a> for TransferReadOp {
    fn ir_parse(_: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut op = TransferReadOp { base: p.value(ssa)?, ..Default::default() };
        p.expect("[")?;
        op.indices = p.list("]", |p| p.value(ssa))?;
        p.expect(",")?;
        op.padding = p.value(ssa)?;
        if p.eat(",") {
            op.mask.push(p.value(ssa)?);
        }
        op.attrs = p.opt_dict()?.into_iter().map(IntoStatic::into_static).collect();
        p.expect(":")?;
        let base_ty = p.ty()?.into_static();
        p.expect(",")?;
        let vector = p.ty()?.into_static();
        op.vector = ssa.interners().legacy_ty(&vector);
        let mask_ty;
        (op.permutation_map, op.in_bounds, mask_ty) = super::transfer::props(p, &mut op.attrs, &base_ty, &vector)?;
        let padding_ty = base_ty.element_type().clone();
        p.typed(ssa, op.base, base_ty.clone());
        for v in &op.indices {
            p.typed(ssa, *v, Type::Index);
        }
        p.typed(ssa, op.padding, padding_ty.clone());
        for v in &op.mask {
            p.typed(ssa, *v, mask_ty.clone());
        }
        Ok(op)
    }
}

impl IRPrint for TransferReadOp {
    fn ir_print(&self, _: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let (base_ty, vector) = (ssa.value(self.base).ty(), ssa.interners().legacy_type(self.vector));
        let mut out = format!(" {}[{}], {}", p.value(self.base), p.values(&self.indices), p.value(self.padding));
        for v in &self.mask {
            out.push_str(&format!(", {}", p.value(*v)));
        }
        out.push_str(&p.attr_dict(&super::transfer::shown(&self.attrs, &self.permutation_map, &self.in_bounds, base_ty, vector), &["operandSegmentSizes"]));
        out.push_str(&format!(" : {base_ty}, {vector}"));
        out
    }
}
