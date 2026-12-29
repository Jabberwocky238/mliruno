use super::*;

use mlircontext::Attr;

/// cooperative sparse matrix-multiply and accumulate with block scaling
///
/// 照 MLIR 手写的 `MmaSpBlockScaleOp::parse` / `print`：`A[..] B[..] C[..] sparseMetadata[%m] selector[%s] scaleA[%d, %b, %t] scaleB[..] {attrs}
/// : (tA, tB, tC) -> tRes`；能从 A、B 的类型推出的 `multiplicandAPtxType` / `multiplicandBPtxType` 不写，读时没写就按推出的补上。
#[mlir::op(
    "nvvm.mma.sp.block_scale",
    traits(LLVM_Type(operand_a, operand_b, operand_c), I32(sparse_metadata, sparsity_selector, scale_a_data), I16(byte_id_a, thread_id_a), I32(scale_b_data), I16(byte_id_b, thread_id_b), LLVM_AnyStruct(res), MmaSpBlockScale(shape, multiplicand_a_ptx_type, multiplicand_b_ptx_type, scale_vec_size, block_scale_format, kind, ordered_metadata))
)]
pub struct MmaSpBlockScaleOp {
    #[attr(dialect = "nvvm.shape")]
    pub shape: Attr,
    #[name = "multiplicandAPtxType"]
    #[attr(dialect = "nvvm.mma_type")]
    pub multiplicand_a_ptx_type: Option<Attr>,
    #[name = "multiplicandBPtxType"]
    #[attr(dialect = "nvvm.mma_type")]
    pub multiplicand_b_ptx_type: Option<Attr>,
    #[name = "scaleVecSize"]
    #[attr(dialect = "nvvm.scale_vec_size")]
    pub scale_vec_size: Attr,
    #[name = "blockScaleFormat"]
    #[attr(dialect = "nvvm.block_scale_format")]
    pub block_scale_format: Attr,
    #[attr(dialect = "nvvm.block_scale_kind")]
    pub kind: Attr,
    #[name = "orderedMetadata"]
    pub ordered_metadata: bool,
    #[name = "operandA"]
    pub operand_a: Vec<ValueId>,
    #[name = "operandB"]
    pub operand_b: Vec<ValueId>,
    #[name = "operandC"]
    pub operand_c: Vec<ValueId>,
    #[name = "sparseMetadata"]
    #[dtype(is = i32)]
    pub sparse_metadata: ValueId,
    #[name = "sparsitySelector"]
    #[dtype(is = i32)]
    pub sparsity_selector: ValueId,
    #[name = "scaleAData"]
    #[dtype(is = i32)]
    pub scale_a_data: ValueId,
    #[name = "byteIdA"]
    #[dtype(is = i16)]
    pub byte_id_a: ValueId,
    #[name = "threadIdA"]
    #[dtype(is = i16)]
    pub thread_id_a: ValueId,
    #[name = "scaleBData"]
    #[dtype(is = i32)]
    pub scale_b_data: ValueId,
    #[name = "byteIdB"]
    #[dtype(is = i16)]
    pub byte_id_b: ValueId,
    #[name = "threadIdB"]
    #[dtype(is = i16)]
    pub thread_id_b: ValueId,
    pub res: Ty,
}

impl<'a> IRParse<'a> for MmaSpBlockScaleOp {
    fn ir_parse(_: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut op = MmaSpBlockScaleOp::default();
        let a = MmaOp::parse_frag(ssa, p, "A")?;
        let b = MmaOp::parse_frag(ssa, p, "B")?;
        let c = MmaOp::parse_frag(ssa, p, "C")?;
        let meta = MmaOp::parse_frag(ssa, p, "sparseMetadata")?;
        let sel = MmaOp::parse_frag(ssa, p, "selector")?;
        let scale_a = MmaOp::parse_frag(ssa, p, "scaleA")?;
        let scale_b = MmaOp::parse_frag(ssa, p, "scaleB")?;
        let mut attrs = p.opt_dict()?;
        let types = MmaOp::parse_signature(p)?;
        p.expect("->")?;
        op.res = p.ty()?;
        for (frag, t) in [&a, &b, &c].into_iter().zip(&types) {
            for v in frag {
                p.typed(ssa, *v, *t);
            }
        }
        op.sparse_metadata = MmaOp::single(p, meta, "sparseMetadata")?;
        op.sparsity_selector = MmaOp::single(p, sel, "selector")?;
        p.typed(ssa, op.sparse_metadata, Ty::I32);
        p.typed(ssa, op.sparsity_selector, Ty::I32);
        let [sa, ba, ta] = scale_a.as_slice() else { return p.err("expected 3 operands in `scaleA`") };
        let [sb, bb, tb] = scale_b.as_slice() else { return p.err("expected 3 operands in `scaleB`") };
        (op.scale_a_data, op.byte_id_a, op.thread_id_a, op.scale_b_data, op.byte_id_b, op.thread_id_b) = (*sa, *ba, *ta, *sb, *bb, *tb);
        for (v, t) in [(*sa, Ty::I32), (*ba, Ty::I16), (*ta, Ty::I16), (*sb, Ty::I32), (*bb, Ty::I16), (*tb, Ty::I16)] {
            p.typed(ssa, v, t);
        }
        // 单元属性没有值，按名字看在不在
        op.ordered_metadata = attrs.iter().position(|&(n, _)| ssa.cfg().interners().sym_str(n) == "orderedMetadata").map(|i| attrs.remove(i)).is_some();
        let itn = ssa.cfg().interners();
        let mut take = |name: &str| MmaOp::take(itn, &mut attrs, name);
        let (Some(shape), Some(vec_size), Some(format), Some(kind)) = (take("shape"), take("scaleVecSize"), take("blockScaleFormat"), take("kind")) else {
            return p.err("nvvm.mma.sp.block_scale needs `shape`, `scaleVecSize`, `blockScaleFormat` and `kind`");
        };
        (op.shape, op.scale_vec_size, op.block_scale_format, op.kind) = (shape, vec_size, format, kind);
        // 没写时按乘数推断（上游 `inferAndSetMultiplicandTypes`），推不出就不设
        op.multiplicand_a_ptx_type = take("multiplicandAPtxType").or_else(|| MmaOp::infer_mma_type(&Printer::type_text(itn, types[0]), false).map(|w| MmaOp::mma_type_attr(itn, w)));
        op.multiplicand_b_ptx_type = take("multiplicandBPtxType").or_else(|| MmaOp::infer_mma_type(&Printer::type_text(itn, types[1]), false).map(|w| MmaOp::mma_type_attr(itn, w)));
        attrs.retain(|&(n, _)| itn.sym_str(n) != "operandSegmentSizes");
        op.attrs = attrs;
        (op.operand_a, op.operand_b, op.operand_c) = (a, b, c);
        Ok(op)
    }
}

impl IRPrint for MmaSpBlockScaleOp {
    fn ir_print(&self, _: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let itn = ssa.cfg().interners();
        let first_ty = |vs: &Vec<ValueId>| vs.first().map(|v| Printer::type_text(itn, ssa.value(*v).ty()));
        let mut out = String::new();
        for (name, vs) in [("A", &self.operand_a), ("B", &self.operand_b), ("C", &self.operand_c)] {
            out.push_str(&MmaOp::print_frag(p, name, vs));
        }
        out.push_str(&MmaOp::print_frag(p, "sparseMetadata", &[self.sparse_metadata]));
        out.push_str(&MmaOp::print_frag(p, "selector", &[self.sparsity_selector]));
        out.push_str(&MmaOp::print_frag(p, "scaleA", &[self.scale_a_data, self.byte_id_a, self.thread_id_a]));
        out.push_str(&MmaOp::print_frag(p, "scaleB", &[self.scale_b_data, self.byte_id_b, self.thread_id_b]));
        let mut all = self.attrs.clone();
        let mut put = |name: &str, a: Option<Attr>| all.extend(a.map(|a| (itn.sym(name), a)));
        put("shape", Some(self.shape));
        put("scaleVecSize", Some(self.scale_vec_size));
        put("blockScaleFormat", Some(self.block_scale_format));
        put("kind", Some(self.kind));
        put("orderedMetadata", self.ordered_metadata.then_some(Attr::UNIT));
        let inferable = |vs: &Vec<ValueId>| first_ty(vs).is_some_and(|t| MmaOp::infer_mma_type(&t, false).is_some());
        if !inferable(&self.operand_a) {
            put("multiplicandAPtxType", self.multiplicand_a_ptx_type);
        }
        if !inferable(&self.operand_b) {
            put("multiplicandBPtxType", self.multiplicand_b_ptx_type);
        }
        all.sort_by(|a, b| itn.sym_str(a.0).cmp(itn.sym_str(b.0)));
        out.push_str(&p.attr_dict(itn, &all, &["operandSegmentSizes"]));
        let tys: Vec<String> = [&self.operand_a, &self.operand_b, &self.operand_c].iter().map(|vs| first_ty(vs).unwrap_or_default()).collect();
        out.push_str(&format!(" : ({}) -> {}", tys.join(", "), Printer::type_text(itn, self.res)));
        out
    }
}
