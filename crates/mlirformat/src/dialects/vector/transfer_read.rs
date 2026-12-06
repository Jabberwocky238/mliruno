use super::*;

/// `vector.transfer_read %base[%i, ..], %padding[, %mask] {attrs} : memref<..>, vector<..>`
///
/// 次恒等的 `permutation_map` 与全 `false` 的 `in_bounds` 不写；padding 的类型是源的元素类型，mask 的类型由映射推出。
#[mlir::op(
    "vector.transfer_read",
    results(vector),
    traits(AttrSizedOperandSegments, ConditionallySpeculatable)
)]
pub struct TransferReadOp {
    #[slot(base_ty)]
    pub base: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    #[slot(padding_ty)]
    pub padding: ValueId,
    #[slot(mask_ty)]
    pub mask: Vec<ValueId>,
    pub permutation_map: Attribute<'static>,
    pub in_bounds: Attribute<'static>,
    pub base_ty: Type<'static>,
    #[dtype(is = index)]
    pub indices_ty: Type<'static>,
    pub padding_ty: Type<'static>,
    pub mask_ty: Vec<Type<'static>>,
    pub vector: Type<'static>,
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
        op.base_ty = p.ty()?.into_static();
        p.expect(",")?;
        op.vector = p.ty()?.into_static();
        let mask_ty;
        (op.permutation_map, op.in_bounds, mask_ty) = super::transfer::props(p, &mut op.attrs, &op.base_ty, &op.vector)?;
        op.padding_ty = op.base_ty.element_type().clone();
        op.indices_ty = Type::Index;
        p.typed(ssa, op.base, op.base_ty.clone());
        for v in &op.indices {
            p.typed(ssa, *v, Type::Index);
        }
        p.typed(ssa, op.padding, op.padding_ty.clone());
        for v in &op.mask {
            p.typed(ssa, *v, mask_ty.clone());
            op.mask_ty.push(mask_ty.clone());
        }
        Ok(op)
    }
}

impl IRPrint for TransferReadOp {
    fn ir_print(&self, _: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let (base_ty, vector) = (ssa.value_type(self.base), &self.vector);
        let mut out = format!(" {}[{}], {}", p.value(self.base), p.values(&self.indices), p.value(self.padding));
        for v in &self.mask {
            out.push_str(&format!(", {}", p.value(*v)));
        }
        out.push_str(&p.attr_dict(&super::transfer::shown(&self.attrs, &self.permutation_map, &self.in_bounds, base_ty, vector), &["operandSegmentSizes"]));
        out.push_str(&format!(" : {base_ty}, {vector}"));
        out
    }
}
