use super::*;

use mlircontext::{Attr, Context};

use super::pack_form::PackForm;

#[mlir::op(
    "linalg.pack",
    traits(Reads(source), Writes(dest), DynamicMarkers(inner_tiles, static_inner_tiles))
)]
pub struct PackOp {
    pub source: ValueId,
    pub dest: ValueId,
    pub padding_value: Vec<ValueId>,
    #[dtype(is = index)]
    pub inner_tiles: Vec<ValueId>,
    #[attr(dense = "i64")]
    pub outer_dims_perm: Option<Attr>,
    #[attr(dense = "i64")]
    pub inner_dims_pos: Attr,
    #[attr(dense = "i64")]
    pub static_inner_tiles: Attr,
    pub result: Vec<Ty>,
}

impl<'a> IRParse<'a> for PackOp {
    fn ir_parse(_: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let (f, result) = PackForm::read(ssa, p)?;
        Ok(Self { source: f.source, dest: f.dest, padding_value: f.padding, inner_tiles: f.inner_tiles, outer_dims_perm: f.outer_dims_perm, inner_dims_pos: f.inner_dims_pos, static_inner_tiles: f.static_inner_tiles, result, attrs: f.attrs })
    }
}

impl IRPrint for PackOp {
    const RESULT_NAMES: Option<crate::ResultNamesFn<Self>> = Some(|_, _| alloc::vec![Some("pack".into())]);

    fn ir_print(&self, _: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let f = PackForm { source: self.source, dest: self.dest, padding: self.padding_value.clone(), inner_tiles: self.inner_tiles.clone(), outer_dims_perm: self.outer_dims_perm, inner_dims_pos: self.inner_dims_pos, static_inner_tiles: self.static_inner_tiles, attrs: self.attrs.clone() };
        f.show(ssa, p, &[])
    }
}
