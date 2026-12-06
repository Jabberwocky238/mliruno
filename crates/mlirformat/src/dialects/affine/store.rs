use super::*;

/// `affine.store %v, %m[%i + 1, symbol(%n)] {attrs} : memref<..>`：`%v` 为元素类型
#[mlir::op("affine.store")]
pub struct StoreOp {
    #[slot(value_ty)]
    pub value: ValueId,
    #[slot(memref_ty)]
    pub memref: ValueId,
    #[slot(index_ty)]
    pub indices: Vec<ValueId>,
    pub map: Attribute<'static>,
    #[dtype(el = memref_ty)]
    pub value_ty: Type<'static>,
    pub memref_ty: Type<'static>,
    #[dtype(is = index)]
    pub index_ty: Type<'static>,
}

impl<'a> IRParse<'a> for StoreOp {
    fn ir_parse(_: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let value = p.value(ssa)?;
        p.expect(",")?;
        let memref = p.value(ssa)?;
        let (map, indices) = read_access(p, ssa)?;
        let attrs = p.opt_dict()?.into_iter().map(IntoStatic::into_static).collect();
        p.expect(":")?;
        let memref_ty = p.ty()?.into_static();
        let value_ty = mlircontext::IntoStatic::into_static(memref_ty.element_type().clone());
        p.typed(ssa, memref, memref_ty.clone());
        p.typed(ssa, value, value_ty.clone());
        Ok(StoreOp { value, memref, indices, map, value_ty, memref_ty, index_ty: Type::Index, attrs })
    }
}

impl IRPrint for StoreOp {
    fn ir_print(&self, _: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let access = show_access(p, &self.map, &self.indices);
        format!(" {}, {}{access}{} : {}", p.value(self.value), p.value(self.memref), p.attr_dict(&self.attrs, &[]), ssa.value_type(self.memref))
    }
}
