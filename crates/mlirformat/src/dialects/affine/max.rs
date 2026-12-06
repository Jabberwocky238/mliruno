use super::*;

/// `affine.max #map(%d, ..)[%s, ..] {attrs}`：映射各结果的最大值
#[mlir::op("affine.max", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect))]
pub struct MaxOp {
    pub map: Attribute<'static>,
    #[slot(index_ty)]
    pub operands: Vec<ValueId>,
    #[dtype(is = index)]
    pub index_ty: Type<'static>,
    #[dtype(is = index)]
    pub result: Type<'static>,
}

impl<'a> IRParse<'a> for MaxOp {
    fn ir_parse(_: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let (map, operands) = read_mapped(p, ssa, false)?;
        let attrs = p.opt_dict()?.into_iter().map(IntoStatic::into_static).collect();
        Ok(MaxOp { map, operands, index_ty: Type::Index, result: Type::Index, attrs })
    }
}

impl IRPrint for MaxOp {
    fn ir_print(&self, _: &Context, _: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        show_mapped(p, &self.map, &self.operands) + &p.attr_dict(&self.attrs, &[])
    }
}
