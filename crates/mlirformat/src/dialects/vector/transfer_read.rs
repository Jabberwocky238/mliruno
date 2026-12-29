use super::*;

use mlircontext::Attr;

/// `vector.transfer_read %base[%i, ..], %padding[, %mask] {attrs} : memref<..>, vector<..>`
///
/// 次恒等的 `permutation_map` 与全 `false` 的 `in_bounds` 不写；padding 的类型是源的元素类型，mask 的类型由映射推出。
#[mlir::op(
    "vector.transfer_read",
    traits(Reads(base))
)]
pub struct TransferReadOp {
    pub base: ValueId,
    #[dtype(is = index)]
    pub indices: Vec<ValueId>,
    pub padding: ValueId,
    pub mask: Vec<ValueId>,
    pub permutation_map: Attr,
    pub in_bounds: Attr,
    pub vector: Ty,
}

impl<'a> IRParse<'a> for TransferReadOp {
    fn ir_parse(_: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut op = TransferReadOp { base: p.value(ssa)?, ..Default::default() };
        p.expect("[")?;
        op.indices = p.list("]", |p| p.value(ssa))?;
        p.expect(",")?;
        op.padding = p.value(ssa)?;
        if p.eat(",") {
            op.mask.push(p.value(ssa)?);
        }
        op.attrs = p.opt_dict()?;
        p.expect(":")?;
        let base_ty = p.ty()?;
        p.expect(",")?;
        let vector = p.ty()?;
        op.vector = vector;
        let mask_ty;
        (op.permutation_map, op.in_bounds, mask_ty) = super::transfer::props(p, ssa.cfg().interners(), &mut op.attrs, base_ty, vector)?;
        let padding_ty = crate::Shaped::elem_of(base_ty, ssa.cfg().interners());
        p.typed(ssa, op.base, base_ty);
        for v in &op.indices {
            p.typed(ssa, *v, Ty::INDEX);
        }
        p.typed(ssa, op.padding, padding_ty);
        for v in &op.mask {
            p.typed(ssa, *v, mask_ty);
        }
        Ok(op)
    }
}

impl IRPrint for TransferReadOp {
    fn ir_print(&self, _: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let (base_ty, vector) = (ssa.value(self.base).ty(), self.vector);
        let mut out = format!(" {}[{}], {}", p.value(self.base), p.values(&self.indices), p.value(self.padding));
        for v in &self.mask {
            out.push_str(&format!(", {}", p.value(*v)));
        }
        out.push_str(&p.attr_dict(ssa.cfg().interners(), &super::transfer::shown(&self.attrs, self.permutation_map, self.in_bounds, ssa.cfg().interners(), base_ty, vector), &["operandSegmentSizes"]));
        out.push_str(&format!(" : {}", Printer::types_text(ssa.cfg().interners(), [base_ty, vector])));
        out
    }
}
