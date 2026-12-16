use super::*;

/// `affine.vector_load %m[%i + 1] {attrs} : memref<..>, vector<..>`
#[mlir::op(
    "affine.vector_load",
    traits(Reads(memref), AnyMemRef(memref), Index(indices), AnyVectorOfNonZeroRank(result))
)]
pub struct VectorLoadOp {
    pub memref: ValueId,
    #[dtype(is = index)]
    pub indices: Vec<ValueId>,
    pub map: Attribute<'static>,
    pub result: Ty,
}

impl<'a> IRParse<'a> for VectorLoadOp {
    fn ir_parse(_: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let memref = p.value(ssa)?;
        let (map, indices) = read_access(p, ssa)?;
        let attrs = p.opt_dict()?.into_iter().map(IntoStatic::into_static).collect();
        p.expect(":")?;
        let memref_ty = p.ty()?.into_static();
        p.expect(",")?;
        let result = ssa.interners().legacy_ty(&p.ty()?);
        p.typed(ssa, memref, memref_ty.clone());
        Ok(VectorLoadOp { memref, indices, map, result, attrs })
    }
}

impl IRPrint for VectorLoadOp {
    fn ir_print(&self, _: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let access = show_access(p, &self.map, &self.indices);
        format!(" {}{access}{} : {}, {}", p.value(self.memref), p.attr_dict(&self.attrs, &[]), ssa.value(self.memref).ty(), ssa.interners().legacy_type(self.result))
    }
}
