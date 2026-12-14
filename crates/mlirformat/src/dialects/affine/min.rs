use super::*;

/// `affine.min #map(%d, ..)[%s, ..] {attrs}`：映射各结果的最小值
#[mlir::op(
    "affine.min",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, Index(operands))
)]
pub struct MinOp {
    pub map: Attribute<'static>,
    #[dtype(is = index)]
    pub operands: Vec<ValueId>,
    #[dtype(is = index)]
    pub result: Type<'static>,
}

impl<'a> IRParse<'a> for MinOp {
    fn ir_parse(_: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let (map, operands) = read_mapped(p, ssa, false)?;
        let attrs = p.opt_dict()?.into_iter().map(IntoStatic::into_static).collect();
        Ok(MinOp { map, operands, result: Type::Index, attrs })
    }
}

impl IRPrint for MinOp {
    fn ir_print(&self, _: &Context, _: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        show_mapped(p, &self.map, &self.operands) + &p.attr_dict(&self.attrs, &[])
    }
}
