use super::*;

use mlircontext::Attr;

/// `affine.vector_store %v, %m[%i + 1] {attrs} : memref<..>, vector<..>`
#[mlir::op(
    "affine.vector_store",
    traits(Writes(memref), AnyVectorOfNonZeroRank(value), AnyMemRef(memref), Index(indices))
)]
pub struct VectorStoreOp {
    pub value: ValueId,
    pub memref: ValueId,
    #[dtype(is = index)]
    pub indices: Vec<ValueId>,
    pub map: Attr,
}

impl<'a> IRParse<'a> for VectorStoreOp {
    fn ir_parse(_: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let value = p.value(ssa)?;
        p.expect(",")?;
        let memref = p.value(ssa)?;
        let (map, indices) = read_access(p, ssa)?;
        let attrs = p.opt_dict()?;
        p.expect(":")?;
        let memref_ty = p.ty()?;
        p.expect(",")?;
        let value_ty = p.ty()?;
        p.typed(ssa, memref, memref_ty);
        p.typed(ssa, value, value_ty);
        Ok(VectorStoreOp { value, memref, indices, map, attrs })
    }
}

impl IRPrint for VectorStoreOp {
    fn ir_print(&self, _: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let itn = ssa.cfg().interners();
        let access = show_access(p, itn, self.map, &self.indices);
        let (m, v) = (Printer::type_text(itn, ssa.value(self.memref).ty()), Printer::type_text(itn, ssa.value(self.value).ty()));
        format!(" {}, {}{access}{} : {m}, {v}", p.value(self.value), p.value(self.memref), p.attr_dict(itn, &self.attrs, &[]))
    }
}
