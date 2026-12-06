use super::*;

/// `affine.vector_store %v, %m[%i + 1] {attrs} : memref<..>, vector<..>`
#[mlir::op("affine.vector_store")]
pub struct VectorStoreOp {
    #[slot(value_ty)]
    pub value: ValueId,
    #[slot(memref_ty)]
    pub memref: ValueId,
    #[slot(index_ty)]
    pub indices: Vec<ValueId>,
    pub map: Attribute<'static>,
    pub value_ty: Type<'static>,
    pub memref_ty: Type<'static>,
    #[dtype(is = index)]
    pub index_ty: Type<'static>,
}

impl<'a> IRParse<'a> for VectorStoreOp {
    fn ir_parse(_: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let value = p.value(ssa)?;
        p.expect(",")?;
        let memref = p.value(ssa)?;
        let (map, indices) = read_access(p, ssa)?;
        let attrs = p.opt_dict()?.into_iter().map(IntoStatic::into_static).collect();
        p.expect(":")?;
        let memref_ty = p.ty()?.into_static();
        p.expect(",")?;
        let value_ty = p.ty()?.into_static();
        p.typed(ssa, memref, memref_ty.clone());
        p.typed(ssa, value, value_ty.clone());
        Ok(VectorStoreOp { value, memref, indices, map, value_ty, memref_ty, index_ty: Type::Index, attrs })
    }
}

impl IRPrint for VectorStoreOp {
    fn ir_print(&self, _: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let access = show_access(p, &self.map, &self.indices);
        let (m, v) = (ssa.value_type(self.memref), ssa.value_type(self.value));
        format!(" {}, {}{access}{} : {m}, {v}", p.value(self.value), p.value(self.memref), p.attr_dict(&self.attrs, &[]))
    }
}
