use super::*;

/// `affine.apply #map(%d, ..)[%s, ..] {attrs}`：结果为 index
#[mlir::op("affine.apply", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect))]
pub struct ApplyOp {
    pub map: Attribute<'static>,
    #[slot(index_ty, name = "mapOperands")]
    pub map_operands: Vec<ValueId>,
    #[dtype(is = index)]
    pub index_ty: Type<'static>,
    #[dtype(is = index)]
    pub result: Type<'static>,
}

impl<'a> IRParse<'a> for ApplyOp {
    fn ir_parse(_: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let (map, map_operands) = read_mapped(p, ssa, true)?;
        let attrs = p.opt_dict()?.into_iter().map(IntoStatic::into_static).collect();
        Ok(ApplyOp { map, map_operands, index_ty: Type::Index, result: Type::Index, attrs })
    }
}

impl IRPrint for ApplyOp {
    fn ir_print(&self, _: &Context, _: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        show_mapped(p, &self.map, &self.map_operands) + &p.attr_dict(&self.attrs, &[])
    }
}
