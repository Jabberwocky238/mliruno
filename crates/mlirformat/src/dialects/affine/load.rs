use super::*;

/// `affine.load %m[%i + 1, symbol(%n)] {attrs} : memref<..>`：结果为元素类型
#[mlir::op("affine.load", results(result))]
pub struct LoadOp {
    #[slot(memref_ty)]
    pub memref: ValueId,
    #[slot(index_ty)]
    pub indices: Vec<ValueId>,
    pub map: Attribute<'static>,
    pub memref_ty: Type<'static>,
    #[dtype(is = index)]
    pub index_ty: Type<'static>,
    #[dtype(el = memref_ty)]
    pub result: Type<'static>,
}

impl<'a> IRParse<'a> for LoadOp {
    fn ir_parse(_: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let memref = p.value(ssa)?;
        let (map, indices) = read_access(p, ssa)?;
        let attrs = p.opt_dict()?.into_iter().map(IntoStatic::into_static).collect();
        p.expect(":")?;
        let memref_ty = p.ty()?.into_static();
        p.typed(ssa, memref, memref_ty.clone());
        let result = mlircontext::IntoStatic::into_static(memref_ty.element_type().clone());
        Ok(LoadOp { memref, indices, map, memref_ty, index_ty: Type::Index, result, attrs })
    }
}

impl IRPrint for LoadOp {
    fn ir_print(&self, _: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        format!(" {}{}{} : {}", p.value(self.memref), show_access(p, &self.map, &self.indices), p.attr_dict(&self.attrs, &[]), ssa.value_type(self.memref))
    }
}
