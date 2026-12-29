use super::*;

use mlircontext::Attr;

/// `affine.store %v, %m[%i + 1, symbol(%n)] {attrs} : memref<..>`：`%v` 为元素类型
#[mlir::op(
    "affine.store",
    traits(Writes(memref), AnyMemRef(memref), Index(indices))
)]
pub struct StoreOp {
    #[dtype(el = memref)]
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
        let value_ty = Shaped::elem_of(memref_ty, ssa.cfg().interners());
        p.typed(ssa, memref, memref_ty);
        p.typed(ssa, value, value_ty);
        Ok(StoreOp { value, memref, indices, map, attrs })
    }
}

impl IRPrint for StoreOp {
    fn ir_print(&self, _: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let itn = ssa.cfg().interners();
        let access = show_access(p, itn, self.map, &self.indices);
        format!(" {}, {}{access}{} : {}", p.value(self.value), p.value(self.memref), p.attr_dict(itn, &self.attrs, &[]), Printer::type_text(itn, ssa.value(self.memref).ty()))
    }
}
