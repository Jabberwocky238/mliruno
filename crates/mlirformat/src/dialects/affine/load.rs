use super::*;

use mlircontext::Attr;

/// `affine.load %m[%i + 1, symbol(%n)] {attrs} : memref<..>`：结果为元素类型
#[mlir::op(
    "affine.load",
    traits(Reads(memref), AnyMemRef(memref), Index(indices))
)]
pub struct LoadOp {
    pub memref: ValueId,
    #[dtype(is = index)]
    pub indices: Vec<ValueId>,
    pub map: Attr,
    #[dtype(el = memref)]
    pub result: Ty,
}

impl<'a> IRParse<'a> for LoadOp {
    fn ir_parse(_: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let memref = p.value(ssa)?;
        let (map, indices) = read_access(p, ssa)?;
        let attrs = p.opt_dict()?;
        p.expect(":")?;
        let memref_ty = p.ty()?;
        p.typed(ssa, memref, memref_ty);
        let result = Shaped::elem_of(memref_ty, ssa.cfg().interners());
        Ok(LoadOp { memref, indices, map, result, attrs })
    }
}

impl IRPrint for LoadOp {
    fn ir_print(&self, _: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let itn = ssa.cfg().interners();
        format!(" {}{}{} : {}", p.value(self.memref), show_access(p, itn, self.map, &self.indices), p.attr_dict(itn, &self.attrs, &[]), Printer::type_text(itn, ssa.value(self.memref).ty()))
    }
}
