use super::*;

use mlircontext::{Attr, Interners};

/// `linalg.unpack %src [outer_dims_perm = [..]] inner_dims_pos = [..] inner_tiles = [..] into %dest {attrs} : t -> u`
///
/// mlir-opt 23 给 unpack 带一个 4 组的可丢弃属性 `operandSegmentSizes = array<i32: 1, 1, 0, N>`（第 3 组是 pack 才有的 padding）：
/// 通用格式里总带着，custom 形式不打印；读入时补上。

#[mlir::op(
    "linalg.unpack",
    asm_name = "unpack",
    traits(Reads(source), Writes(dest), DenseI64ArrayAttr(outer_dims_perm, inner_dims_pos, static_inner_tiles), TensorOrMemRef<AnyType>(source, dest), Index(inner_tiles), AnyRankedTensor(result), UnPack(source, dest, inner_tiles, outer_dims_perm, inner_dims_pos, static_inner_tiles, result))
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
    #[dtype(tensor = dest)]
    pub result: Vec<Ty>,
}

/// `[1, 0]` 读成 `array<i64: 1, 0>`
fn dense(p: &mut Cursor<'_, '_>) -> Result<Attr, ParseError> {
    p.expect("[")?;
    let values = p.list("]", |p| {
        let neg = p.eat("-");
        let n: u64 = p.number()?;
        Ok(if neg { (n as i64).wrapping_neg() } else { n as i64 })
    })?;
    Ok(p.interners().attr(AttrData::DenseArray { elem: Ty::I64, values: values.into() }))
}

fn dense_text(itn: &Interners, a: Attr) -> String {
    match itn.attr_data(a) {
        AttrData::DenseArray { values, .. } => format!("[{}]", values.iter().map(|v| format!("{v}")).collect::<Vec<_>>().join(", ")),
        _ => Printer::attr_text(itn, a),
    }
}

impl<'a> IRParse<'a> for UnPackOp {
    fn ir_parse(_: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut op = UnPackOp::default();
        op.source = p.value(ssa)?;
        if p.eat_kw("outer_dims_perm") {
            p.expect("=")?;
            op.outer_dims_perm = Some(dense(p)?);
        }
        p.expect_lit("inner_dims_pos")?;
        p.expect("=")?;
        op.inner_dims_pos = dense(p)?;
        p.expect_lit("inner_tiles")?;
        p.expect("=")?;
        (op.inner_tiles, op.static_inner_tiles) = p.index_list(ssa, "[", "]")?;
        p.expect_lit("into")?;
        op.dest = p.value(ssa)?;
        op.attrs = p.opt_dict()?;
        p.expect(":")?;
        let source_ty = p.ty()?;
        p.expect("->")?;
        let dest_ty = p.ty()?;
        p.typed(ssa, op.source, source_ty);
        p.typed(ssa, op.dest, dest_ty);
        for v in &op.inner_tiles {
            p.typed(ssa, *v, Ty::INDEX);
        }
        op.result = Some(dest_ty).filter(|t| Shaped::tensor(*t, ssa.cfg().interners()).is_some()).into_iter().collect();
        let itn = p.interners();
        let segments = itn.sym("operandSegmentSizes");
        if !op.attrs.iter().any(|a| a.0 == segments) {
            op.attrs.push((segments, itn.attr(AttrData::DenseArray { elem: Ty::I32, values: Box::from([1, 1, 0, op.inner_tiles.len() as i64]) })));
            op.attrs.sort_by_key(|a| itn.sym_str(a.0));
        }
        Ok(op)
    }
}

impl IRPrint for UnPackOp {
    const RESULT_NAMES: Option<crate::ResultNamesFn<Self>> = Some(Self::result_names);

    fn ir_print(&self, _: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let itn = ssa.cfg().interners();
        let mut out = format!(" {}", p.value(self.source));
        if let Some(perm) = self.outer_dims_perm {
            out.push_str(&format!(" outer_dims_perm = {}", dense_text(itn, perm)));
        }
        out.push_str(&format!(" inner_dims_pos = {}", dense_text(itn, self.inner_dims_pos)));
        out.push_str(&format!(" inner_tiles = {}", p.index_list(itn, &self.inner_tiles, self.static_inner_tiles, "[", "]")));
        out.push_str(&format!(" into {}", p.value(self.dest)));
        out.push_str(&p.attr_dict(itn, &self.attrs, &["operandSegmentSizes"]));
        out.push_str(&format!(" : {} -> {}", Printer::type_text(itn, ssa.value(self.source).ty()), Printer::type_text(itn, ssa.value(self.dest).ty())));
        out
    }
}

impl UnPackOp {
    fn result_names(&self, ssa: &StaticSingleAssignment<'_>) -> Vec<Option<String>> {
        self.__result_names(ssa)
    }
}
