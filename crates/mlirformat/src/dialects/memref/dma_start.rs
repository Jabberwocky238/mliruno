use super::*;

use mlircontext::Interners;

/// `memref.dma_start %src[%i, ..], %dst[%j, ..], %num, %tag[%k, ..][, %stride, %per_stride] {attrs} : src, dst, tag`
///
/// 操作数平铺成一组；各段的长度由三个 memref 的秩定出。
#[mlir::op(
    "memref.dma_start",
    traits(DmaStartLayout(operands))
)]
pub struct DmaStartOp {
    pub operands: Vec<ValueId>,
}

fn rank(itn: &Interners, t: Ty) -> usize {
    crate::Shaped::of(t, itn).and_then(|s| s.rank()).unwrap_or(0)
}

impl<'a> IRParse<'a> for DmaStartOp {
    fn ir_parse(_: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let src = p.value(ssa)?;
        p.expect("[")?;
        let src_idx = p.list("]", |p| p.value(ssa))?;
        p.expect(",")?;
        let dst = p.value(ssa)?;
        p.expect("[")?;
        let dst_idx = p.list("]", |p| p.value(ssa))?;
        p.expect(",")?;
        let num = p.value(ssa)?;
        p.expect(",")?;
        let tag = p.value(ssa)?;
        p.expect("[")?;
        let tag_idx = p.list("]", |p| p.value(ssa))?;
        let mut stride = Vec::new();
        while p.eat(",") {
            stride.push(p.value(ssa)?);
        }
        if !stride.is_empty() && stride.len() != 2 {
            return p.err("expected two stride related operands");
        }
        let attrs = p.opt_dict()?;
        p.expect(":")?;
        let types = p.types()?;
        let [src_ty, dst_ty, tag_ty] = &types[..] else { return p.err("fewer/more types expected") };
        let mut op = DmaStartOp { attrs, ..Default::default() };
        let mut push = |p: &mut Cursor<'_, 'a>, ssa: &mut StaticSingleAssignment<'_>, v: ValueId, t: Ty| {
            p.typed(ssa, v, t);
            op.operands.push(v);
        };
        push(p, ssa, src, *src_ty);
        for v in src_idx {
            push(p, ssa, v, Ty::INDEX);
        }
        push(p, ssa, dst, *dst_ty);
        for v in dst_idx {
            push(p, ssa, v, Ty::INDEX);
        }
        push(p, ssa, num, Ty::INDEX);
        push(p, ssa, tag, *tag_ty);
        for v in tag_idx.into_iter().chain(stride) {
            push(p, ssa, v, Ty::INDEX);
        }
        Ok(op)
    }
}

impl IRPrint for DmaStartOp {
    fn ir_print(&self, _: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let vs = &self.operands;
        let itn = ssa.cfg().interners();
        let ty = |i: usize| vs.get(i).map(|v| ssa.value(*v).ty()).unwrap_or_default();
        let src_rank = rank(itn, ty(0));
        let dst = 1 + src_rank;
        let dst_rank = rank(itn, ty(dst));
        let tag = dst + 1 + dst_rank + 1;
        let tag_rank = rank(itn, ty(tag));
        let end = (tag + 1 + tag_rank).min(vs.len());
        let at = |a: usize, b: usize| p.values(vs.get(a..b).unwrap_or(&[]));
        // 操作数个数不对（未经校验的非法 op）时缺的位置留空，不越界
        let one = |i: usize| vs.get(i).map(|v| p.value(*v)).unwrap_or_default();
        let mut out = format!(
            " {}[{}], {}[{}], {}, {}[{}]",
            one(0),
            at(1, dst),
            one(dst),
            at(dst + 1, tag - 1),
            one(tag - 1),
            one(tag),
            at(tag + 1, end)
        );
        if vs.len() > end {
            out.push_str(&format!(", {}", at(end, vs.len())));
        }
        out.push_str(&p.attr_dict(itn, &self.attrs, &[]));
        out.push_str(&format!(" : {}", Printer::types_text(itn, [ty(0), ty(dst), ty(tag)])));
        out
    }
}
