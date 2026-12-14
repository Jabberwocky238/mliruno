use super::*;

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

fn rank(t: &Type<'_>) -> usize {
    t.shape().map_or(0, <[mlircontext::Dim]>::len)
}

impl<'a> IRParse<'a> for DmaStartOp {
    fn ir_parse(_: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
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
        let attrs = p.opt_dict()?.into_iter().map(IntoStatic::into_static).collect();
        p.expect(":")?;
        let types = p.types()?;
        let [src_ty, dst_ty, tag_ty] = &types[..] else { return p.err("fewer/more types expected") };
        let mut op = DmaStartOp { attrs, ..Default::default() };
        let mut push = |p: &mut Cursor<'_, 'a>, ssa: &mut SsaCfg<'a>, v: ValueId, t: Type<'a>| {
            p.typed(ssa, v, t);
            op.operands.push(v);
        };
        push(p, ssa, src, src_ty.clone());
        for v in src_idx {
            push(p, ssa, v, Type::Index);
        }
        push(p, ssa, dst, dst_ty.clone());
        for v in dst_idx {
            push(p, ssa, v, Type::Index);
        }
        push(p, ssa, num, Type::Index);
        push(p, ssa, tag, tag_ty.clone());
        for v in tag_idx.into_iter().chain(stride) {
            push(p, ssa, v, Type::Index);
        }
        Ok(op)
    }
}

impl IRPrint for DmaStartOp {
    fn ir_print(&self, _: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let vs = &self.operands;
        let ty = |i: usize| vs.get(i).map(|v| ssa.value(*v).ty().clone()).unwrap_or_default();
        let src_rank = rank(&ty(0));
        let dst = 1 + src_rank;
        let dst_rank = rank(&ty(dst));
        let tag = dst + 1 + dst_rank + 1;
        let tag_rank = rank(&ty(tag));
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
        out.push_str(&p.attr_dict(&self.attrs, &[]));
        out.push_str(&format!(" : {}, {}, {}", ty(0), ty(dst), ty(tag)));
        out
    }
}
