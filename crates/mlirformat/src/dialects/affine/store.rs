use super::*;

use mlircontext::Attr;

/// `affine.store %v, %m[%i + 1, symbol(%n)] {attrs} : memref<..>`：`%v` 为元素类型
#[mlir::op(
    "affine.store",
    traits(Writes(memref), AnyMemRef(memref), Index(indices))
)]
pub struct StoreOp {
    #[dtype(map(memref, crate::Shaped::elem_of))]
    pub value: ValueId,
    pub memref: ValueId,
    #[dtype(is = index)]
    pub indices: Vec<ValueId>,
    pub map: Attr,
}

impl<'a> IRParse<'a> for StoreOp {
    fn ir_parse(_: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let value = p.value(ssa)?;
        p.expect(",")?;
        let memref = p.value(ssa)?;
        let (map, indices) = read_access(p, ssa)?;
        let attrs = p.opt_dict()?;
        p.expect(":")?;
        let memref_ty = p.ty()?;
        let value_ty = Shaped::elem_of(memref_ty, ssa.ctx());
        p.typed(ssa, memref, memref_ty);
        p.typed(ssa, value, value_ty);
        Ok(StoreOp { value, memref, indices, map, attrs })
    }
}

impl IRPrint for StoreOp {
    fn ir_print(&self, _: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let ctx = ssa.ctx();
        let access = show_access(p, ctx, self.map, &self.indices);
        format!(" {}, {}{access}{} : {}", p.value(self.value), p.value(self.memref), p.attr_dict(ctx, &self.attrs, &[]), Printer::ty(ctx, ssa.value(self.memref).ty()))
    }
}
