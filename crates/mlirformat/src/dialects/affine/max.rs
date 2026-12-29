use super::*;

use mlircontext::Attr;

/// `affine.max #map(%d, ..)[%s, ..] {attrs}`：映射各结果的最大值
#[mlir::op(
    "affine.max",
    traits(Pure, Index(operands))
)]
pub struct MaxOp {
    pub map: Attr,
    #[dtype(is = index)]
    pub operands: Vec<ValueId>,
    #[dtype(is = index)]
    pub result: Ty,
}

impl<'a> IRParse<'a> for MaxOp {
    fn ir_parse(_: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let (map, operands) = read_mapped(p, ssa, false)?;
        let attrs = p.opt_dict()?;
        Ok(MaxOp { map, operands, result: Ty::INDEX, attrs })
    }
}

impl IRPrint for MaxOp {
    fn ir_print(&self, _: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let itn = ssa.cfg().interners();
        show_mapped(p, itn, self.map, &self.operands) + &p.attr_dict(itn, &self.attrs, &[])
    }
}
