use super::*;

/// `vector.transfer_write %value, %base[%i, ..][, %mask] {attrs} : vector<..>, memref<..>`
///
/// 写到 tensor 时结果是写后的 tensor；其余同 `vector.transfer_read`。
#[mlir::op(
    "vector.transfer_write",
    results(result),
    traits(AttrSizedOperandSegments, ConditionallySpeculatable)
)]
pub struct TransferWriteOp {
    #[slot(value_to_store_ty, name = "valueToStore")]
    pub value_to_store: ValueId,
    #[slot(base_ty)]
    pub base: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    #[slot(mask_ty)]
    pub mask: Vec<ValueId>,
    pub permutation_map: Attribute<'static>,
    pub in_bounds: Attribute<'static>,
    pub value_to_store_ty: Type<'static>,
    pub base_ty: Type<'static>,
    #[dtype(is = index)]
    pub indices_ty: Type<'static>,
    pub mask_ty: Vec<Type<'static>>,
    pub result: Vec<Type<'static>>,
}

impl<'a> IRParse<'a> for TransferWriteOp {
    fn ir_parse(_: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut op = TransferWriteOp { value_to_store: p.value(ssa)?, ..Default::default() };
        p.expect(",")?;
        op.base = p.value(ssa)?;
        p.expect("[")?;
        op.indices = p.list("]", |p| p.value(ssa))?;
        if p.eat(",") {
            op.mask.push(p.value(ssa)?);
        }
        op.attrs = p.opt_dict()?.into_iter().map(IntoStatic::into_static).collect();
        p.expect(":")?;
        op.value_to_store_ty = p.ty()?.into_static();
        p.expect(",")?;
        op.base_ty = p.ty()?.into_static();
        let mask_ty;
        (op.permutation_map, op.in_bounds, mask_ty) = super::transfer::props(p, &mut op.attrs, &op.base_ty, &op.value_to_store_ty)?;
        op.indices_ty = Type::Index;
        if matches!(op.base_ty.shaped(), Some(s) if s.kind == mlircontext::ShapedKind::Tensor) {
            op.result.push(op.base_ty.clone());
        }
        p.typed(ssa, op.value_to_store, op.value_to_store_ty.clone());
        p.typed(ssa, op.base, op.base_ty.clone());
        for v in &op.indices {
            p.typed(ssa, *v, Type::Index);
        }
        for v in &op.mask {
            p.typed(ssa, *v, mask_ty.clone());
            op.mask_ty.push(mask_ty.clone());
        }
        Ok(op)
    }
}

impl IRPrint for TransferWriteOp {
    fn ir_print(&self, _: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let (vector, base_ty) = (ssa.value_type(self.value_to_store), ssa.value_type(self.base));
        let mut out = format!(" {}, {}[{}]", p.value(self.value_to_store), p.value(self.base), p.values(&self.indices));
        for v in &self.mask {
            out.push_str(&format!(", {}", p.value(*v)));
        }
        out.push_str(&p.attr_dict(&super::transfer::shown(&self.attrs, &self.permutation_map, &self.in_bounds, base_ty, vector), &["operandSegmentSizes"]));
        out.push_str(&format!(" : {vector}, {base_ty}"));
        out
    }
}
