use super::*;

/// `affine.dma_start %src[..], %dst[..], %tag[..], %num[, %stride, %per_stride] : src, dst, tag`
///
/// 操作数平铺成一组：源及其下标、目标及其下标、标记及其下标、元素数、可选的两个步长参数；
/// 各段长度由三个映射的维度与符号数定出。MLIR 的打印不写属性字典。
#[mlir::op("affine.dma_start")]
pub struct DmaStartOp {
    #[slot(operands_ty)]
    pub operands: Vec<ValueId>,
    pub src_map: Attribute<'static>,
    pub dst_map: Attribute<'static>,
    pub tag_map: Attribute<'static>,
    pub operands_ty: Vec<Type<'static>>,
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
            op.operands_ty.push(t);
            op.operands_ty.extend(idx.iter().map(|_| Type::Index));
            op.operands.extend(idx);
        }
        for v in std::iter::once(num).chain(stride) {
            p.typed(ssa, v, Type::Index);
            op.operands.push(v);
            op.operands_ty.push(Type::Index);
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
            types.push(ssa.value_type(*m).to_string());
            at += 1 + n;
        }
        let rest = vs.get(at..).unwrap_or(&[]);
        format!(" {}, {} : {}", parts.join(", "), p.values(rest), types.join(", "))
    }
}
