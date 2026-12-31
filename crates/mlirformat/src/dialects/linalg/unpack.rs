use super::*;

use mlircontext::{Attr, Context};

use super::pack_form::PackForm;

/// `linalg.unpack %src [outer_dims_perm = [..]] inner_dims_pos = [..] inner_tiles = [..] into %dest {attrs} : t -> u`
///
/// mlir-opt 23 给 unpack 带一个 4 组的可丢弃属性 `operandSegmentSizes = array<i32: 1, 1, 0, N>`（第 3 组是 pack 才有的 padding）：
/// 通用格式里总带着，custom 形式不打印；读入时补上。

#[mlir::op(
    "linalg.unpack",
    traits(Reads(source), Writes(dest), DenseI64ArrayAttr(outer_dims_perm, inner_dims_pos, static_inner_tiles), TensorOrMemRef<AnyType>(source, dest), Index(inner_tiles), AnyRankedTensor(result), UnPack(source, dest, inner_tiles, outer_dims_perm, inner_dims_pos, static_inner_tiles, result), DynamicMarkers(inner_tiles, static_inner_tiles))
)]
pub struct UnPackOp {
    pub source: ValueId,
    pub dest: ValueId,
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

impl<'a> IRParse<'a> for UnPackOp {
    fn ir_parse(_: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let (f, result) = PackForm::read(ssa, p)?;
        let mut op = Self { source: f.source, dest: f.dest, inner_tiles: f.inner_tiles, outer_dims_perm: f.outer_dims_perm, inner_dims_pos: f.inner_dims_pos, static_inner_tiles: f.static_inner_tiles, result, attrs: f.attrs };
        let ctx = p.ctx();
        let segments = ctx.sym("operandSegmentSizes");
        if !op.attrs.iter().any(|a| a.0 == segments) {
            op.attrs.push((segments, ctx.attr(AttrData::DenseArray { elem: Ty::I32, values: Box::from([1, 1, 0, op.inner_tiles.len() as i64]) })));
            op.attrs.sort_by_key(|a| ctx.sym_str(a.0));
        }
        Ok(op)
    }
}

impl IRPrint for UnPackOp {
    const RESULT_NAMES: Option<crate::ResultNamesFn<Self>> = Some(Self::result_names);

    fn ir_print(&self, _: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let f = PackForm { source: self.source, dest: self.dest, inner_tiles: self.inner_tiles.clone(), outer_dims_perm: self.outer_dims_perm, inner_dims_pos: self.inner_dims_pos, static_inner_tiles: self.static_inner_tiles, attrs: self.attrs.clone(), ..PackForm::default() };
        f.show(ssa, p, &["operandSegmentSizes"])
    }
}

impl UnPackOp {
    fn result_names(&self, _: &StaticSingleAssignment<'_>) -> Vec<Option<String>> {
        alloc::vec![Some("unpack".into())]
    }
}
