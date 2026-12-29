use super::*;

use mlircontext::Attr;

/// `vector.transfer_write %value, %base[%i, ..][, %mask] {attrs} : vector<..>, memref<..>`
///
/// 写到 tensor 时结果是写后的 tensor；其余同 `vector.transfer_read`。
#[mlir::op(
    "vector.transfer_write",
    traits(Writes(base))
)]
pub struct TransferWriteOp {
    #[name = "valueToStore"]
    pub value_to_store: ValueId,
    pub base: ValueId,
    #[dtype(is = index)]
    pub indices: Vec<ValueId>,
    pub mask: Vec<ValueId>,
    pub permutation_map: Attr,
    pub in_bounds: Attr,
    pub result: Vec<Ty>,
}

impl<'a> IRParse<'a> for TransferWriteOp {
    fn ir_parse(_: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut op = TransferWriteOp { value_to_store: p.value(ssa)?, ..Default::default() };
        p.expect(",")?;
        op.base = p.value(ssa)?;
        p.expect("[")?;
        op.indices = p.list("]", |p| p.value(ssa))?;
        if p.eat(",") {
            op.mask.push(p.value(ssa)?);
        }
        op.attrs = p.opt_dict()?;
        p.expect(":")?;
        let value_to_store_ty = p.ty()?;
        p.expect(",")?;
        let base_ty = p.ty()?;
        let mask_ty;
        (op.permutation_map, op.in_bounds, mask_ty) = super::transfer::props(p, ssa.cfg().interners(), &mut op.attrs, base_ty, value_to_store_ty)?;
        if crate::Shaped::tensor(base_ty, ssa.cfg().interners()).is_some() {
            op.result.push(base_ty);
        }
        p.typed(ssa, op.value_to_store, value_to_store_ty);
        p.typed(ssa, op.base, base_ty);
        for v in &op.indices {
            p.typed(ssa, *v, Ty::INDEX);
        }
        for v in &op.mask {
            p.typed(ssa, *v, mask_ty);
        }
        Ok(op)
    }
}

impl IRPrint for TransferWriteOp {
    fn ir_print(&self, _: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let (vector, base_ty) = (ssa.value(self.value_to_store).ty(), ssa.value(self.base).ty());
        let mut out = format!(" {}, {}[{}]", p.value(self.value_to_store), p.value(self.base), p.values(&self.indices));
        for v in &self.mask {
            out.push_str(&format!(", {}", p.value(*v)));
        }
        out.push_str(&p.attr_dict(ssa.cfg().interners(), &super::transfer::shown(&self.attrs, self.permutation_map, self.in_bounds, ssa.cfg().interners(), base_ty, vector), &["operandSegmentSizes"]));
        out.push_str(&format!(" : {}", Printer::types_text(ssa.cfg().interners(), [vector, base_ty])));
        out
    }
}
