use super::*;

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
    pub map: Attribute<'static>,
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
        Ok(StoreOp { value, memref, indices, map, attrs })
    }
}

impl IRPrint for StoreOp {
    fn ir_print(&self, _: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let access = show_access(p, &self.map, &self.indices);
        format!(" {}, {}{access}{} : {}", p.value(self.value), p.value(self.memref), p.attr_dict(&self.attrs, &[]), ssa.value(self.memref).ty())
    }
}
