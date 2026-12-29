use super::*;

use mlircontext::Attr;

/// `affine.apply #map(%d, ..)[%s, ..] {attrs}`：结果为 index
#[mlir::op(
    "affine.apply",
    traits(Pure, Index(map_operands))
)]
pub struct ApplyOp {
    pub map: Attr,
    #[name = "mapOperands"]
    #[dtype(is = index)]
    pub map_operands: Vec<ValueId>,
    #[dtype(is = index)]
    pub result: Ty,
}

impl<'a> IRParse<'a> for ApplyOp {
    fn ir_parse(_: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let (map, map_operands) = read_mapped(p, ssa, true)?;
        let attrs = p.opt_dict()?;
        Ok(ApplyOp { map, map_operands, result: Ty::INDEX, attrs })
    }
}

impl IRPrint for ApplyOp {
    fn ir_print(&self, _: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let itn = ssa.cfg().interners();
        show_mapped(p, itn, self.map, &self.map_operands) + &p.attr_dict(itn, &self.attrs, &[])
    }
}
