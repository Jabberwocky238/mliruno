use super::*;

use mlircontext::Attr;

/// `affine.vector_load %m[%i + 1] {attrs} : memref<..>, vector<..>`
#[mlir::op(
    "affine.vector_load",
    traits(Reads(memref), AnyMemRef(memref), Index(indices), AnyVectorOfNonZeroRank(result))
)]
pub struct VectorLoadOp {
    pub memref: ValueId,
    #[dtype(is = index)]
    pub indices: Vec<ValueId>,
    pub map: Attr,
    pub result: Ty,
}

impl<'a> IRParse<'a> for VectorLoadOp {
    fn ir_parse(_: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let memref = p.value(ssa)?;
        let (map, indices) = read_access(p, ssa)?;
        let attrs = p.opt_dict()?;
        p.expect(":")?;
        let memref_ty = p.ty()?;
        p.expect(",")?;
        let result = p.ty()?;
        p.typed(ssa, memref, memref_ty);
        Ok(VectorLoadOp { memref, indices, map, result, attrs })
    }
}

impl IRPrint for VectorLoadOp {
    fn ir_print(&self, _: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let itn = ssa.cfg().interners();
        let access = show_access(p, itn, self.map, &self.indices);
        format!(" {}{access}{} : {}, {}", p.value(self.memref), p.attr_dict(itn, &self.attrs, &[]), Printer::type_text(itn, ssa.value(self.memref).ty()), Printer::type_text(itn, self.result))
    }
}
