use super::*;

/// `affine.dma_start %src[..], %dst[..], %tag[..], %num[, %stride, %per_stride] : src, dst, tag`
///
/// 操作数平铺成一组：源及其下标、目标及其下标、标记及其下标、元素数、可选的两个步长参数；
/// 各段长度由三个映射的维度与符号数定出。MLIR 的打印不写属性字典。
#[mlir::op(
    "affine.dma_start",
    traits(CustomMemAccess, DmaStart(operands, src_map, dst_map, tag_map))
)]
pub struct DmaStartOp {
    pub operands: Vec<ValueId>,
    pub src_map: Attribute<'static>,
    pub dst_map: Attribute<'static>,
    pub tag_map: Attribute<'static>,
}

impl<'a> IRParse<'a> for DmaStartOp {
    fn ir_parse(_: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut op = DmaStartOp::default();
        let mut memrefs = Vec::new();
        let mut maps = Vec::new();
        for k in 0..3 {
            if k > 0 {
                p.expect(",")?;
            }
            let m = p.value(ssa)?;
            let (map, idx) = read_access(p, ssa)?;
            memrefs.push((m, idx));
            maps.push(map);
        }
        p.expect(",")?;
        let num = p.value(ssa)?;
        let mut stride = Vec::new();
        while p.eat(",") {
            stride.push(p.value(ssa)?);
        }
        if !stride.is_empty() && stride.len() != 2 {
            return p.err("expected two stride related operands");
        }
        p.expect(":")?;
        let types = p.types()?;
        let [src_ty, dst_ty, tag_ty] = &types[..] else { return p.err("fewer/more types expected") };
        for ((m, idx), t) in memrefs.into_iter().zip([src_ty, dst_ty, tag_ty]) {
            let t = t.clone().into_static();
            p.typed(ssa, m, t.clone());
            op.operands.push(m);
            op.operands.extend(idx);
        }
        for v in std::iter::once(num).chain(stride) {
            p.typed(ssa, v, Type::Index);
            op.operands.push(v);
        }
        let [src_map, dst_map, tag_map]: [Attribute<'static>; 3] = maps.try_into().unwrap_or_default();
        op.src_map = src_map;
        op.dst_map = dst_map;
        op.tag_map = tag_map;
        Ok(op)
    }
}

impl IRPrint for DmaStartOp {
    fn ir_print(&self, _: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let vs = &self.operands;
        let mut at = 0;
        let mut parts = Vec::new();
        let mut types = Vec::new();
        for map in [&self.src_map, &self.dst_map, &self.tag_map] {
            let n = inputs(map);
            let (Some(m), Some(idx)) = (vs.get(at), vs.get(at + 1..at + 1 + n)) else { return String::from(" <<invalid affine.dma_start>>") };
            parts.push(format!("{}{}", p.value(*m), show_access(p, map, idx)));
            types.push(ssa.value(*m).ty().to_string());
            at += 1 + n;
        }
        let rest = vs.get(at..).unwrap_or(&[]);
        format!(" {}, {} : {}", parts.join(", "), p.values(rest), types.join(", "))
    }
}

/// 读源、写目的、读标签（操作数：源、源下标、目的、目的下标、标签、标签下标、元素数……；下标个数按各 map 的输入数）
impl crate::MemAccess for DmaStartOp {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &SsaCfg<'_>, _: mlircontext::OpId) -> Option<Vec<crate::Access>> {
        let inputs = |m: &Attribute<'_>| mlircontext::AffineMap::try_from(m).map_or(0, |m| (m.dims + m.syms) as usize);
        let dst = 1 + inputs(&self.src_map);
        let tag = dst + 1 + inputs(&self.dst_map);
        let (Some(&s), Some(&d), Some(&t)) = (self.operands.first(), self.operands.get(dst), self.operands.get(tag)) else { return None };
        let whole = || crate::AccessSize::Whole;
        Some(alloc::vec![crate::Access::read(s, whole()), crate::Access::write(d, whole()), crate::Access::read(t, whole())])
    }
}
