use super::*;

/// cooperative sparse matrix-multiply and accumulate with block scaling
///
/// 照 MLIR 手写的 `MmaSpBlockScaleOp::parse` / `print`：`A[..] B[..] C[..] sparseMetadata[%m] selector[%s] scaleA[%d, %b, %t] scaleB[..] {attrs}
/// : (tA, tB, tC) -> tRes`；能从 A、B 的类型推出的 `multiplicandAPtxType` / `multiplicandBPtxType` 不写，读时没写就按推出的补上。
#[mlir::op(
    "nvvm.mma.sp.block_scale",
    traits(LLVM_Type(operand_a, operand_b, operand_c), I32(sparse_metadata, sparsity_selector, scale_a_data), I16(byte_id_a, thread_id_a), I32(scale_b_data), I16(byte_id_b, thread_id_b), LLVM_AnyStruct(res), AttrSizedOperandSegments, MmaSpBlockScale(shape, multiplicand_a_ptx_type, multiplicand_b_ptx_type, scale_vec_size, block_scale_format, kind, ordered_metadata))
)]
pub struct MmaSpBlockScaleOp {
    #[attr(dialect = "nvvm.shape")]
    pub shape: Attribute<'static>,
    #[name = "multiplicandAPtxType"]
    #[attr(dialect = "nvvm.mma_type")]
    pub multiplicand_a_ptx_type: Option<Attribute<'static>>,
    #[name = "multiplicandBPtxType"]
    #[attr(dialect = "nvvm.mma_type")]
    pub multiplicand_b_ptx_type: Option<Attribute<'static>>,
    #[name = "scaleVecSize"]
    #[attr(dialect = "nvvm.scale_vec_size")]
    pub scale_vec_size: Attribute<'static>,
    #[name = "blockScaleFormat"]
    #[attr(dialect = "nvvm.block_scale_format")]
    pub block_scale_format: Attribute<'static>,
    #[attr(dialect = "nvvm.block_scale_kind")]
    pub kind: Attribute<'static>,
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
    fn ir_parse(_: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut op = MmaSpBlockScaleOp::default();
        let a = MmaOp::parse_frag(ssa, p, "A")?;
        let b = MmaOp::parse_frag(ssa, p, "B")?;
        let c = MmaOp::parse_frag(ssa, p, "C")?;
        let meta = MmaOp::parse_frag(ssa, p, "sparseMetadata")?;
        let sel = MmaOp::parse_frag(ssa, p, "selector")?;
        let scale_a = MmaOp::parse_frag(ssa, p, "scaleA")?;
        let scale_b = MmaOp::parse_frag(ssa, p, "scaleB")?;
        let mut attrs: Vec<NamedAttr<'static>> = p.opt_dict()?.into_iter().map(IntoStatic::into_static).collect();
        let types = MmaOp::parse_signature(p)?;
        p.expect("->")?;
        op.res = { let t = p.ty()?.into_static(); ssa.interners().legacy_ty(&t) };
        for (frag, t) in [&a, &b, &c].into_iter().zip(&types) {
            for v in frag {
                p.typed(ssa, *v, t.clone());
            }
        }
        let int = |w| Type::Integer { signedness: mlircontext::Signedness::Signless, width: w };
        let i32 = int(32);
        op.sparse_metadata = MmaOp::single(p, meta, "sparseMetadata")?;
        op.sparsity_selector = MmaOp::single(p, sel, "selector")?;
        p.typed(ssa, op.sparse_metadata, i32.clone());
        p.typed(ssa, op.sparsity_selector, i32.clone());
        let [sa, ba, ta] = scale_a.as_slice() else { return p.err("expected 3 operands in `scaleA`") };
        let [sb, bb, tb] = scale_b.as_slice() else { return p.err("expected 3 operands in `scaleB`") };
        (op.scale_a_data, op.byte_id_a, op.thread_id_a, op.scale_b_data, op.byte_id_b, op.thread_id_b) = (*sa, *ba, *ta, *sb, *bb, *tb);
        for (v, w) in [(*sa, 32), (*ba, 16), (*ta, 16), (*sb, 32), (*bb, 16), (*tb, 16)] {
            p.typed(ssa, v, int(w));
        }
        // 单元属性没有值，按名字看在不在
        op.ordered_metadata = attrs.iter().position(|a| &*a.name == "orderedMetadata").map(|i| attrs.remove(i)).is_some();
        let mut take = |name: &str| attrs.iter().position(|a| &*a.name == name).and_then(|i| attrs.remove(i).value);
        let (Some(shape), Some(vec_size), Some(format), Some(kind)) = (take("shape"), take("scaleVecSize"), take("blockScaleFormat"), take("kind")) else {
            return p.err("nvvm.mma.sp.block_scale needs `shape`, `scaleVecSize`, `blockScaleFormat` and `kind`");
        };
        (op.shape, op.scale_vec_size, op.block_scale_format, op.kind) = (shape, vec_size, format, kind);
        // 没写时按乘数推断（上游 `inferAndSetMultiplicandTypes`），推不出就不设
        op.multiplicand_a_ptx_type = take("multiplicandAPtxType").or_else(|| MmaOp::infer_mma_type(&format!("{}", types[0]), false).map(MmaOp::mma_type_attr));
        op.multiplicand_b_ptx_type = take("multiplicandBPtxType").or_else(|| MmaOp::infer_mma_type(&format!("{}", types[1]), false).map(MmaOp::mma_type_attr));
        attrs.retain(|a| &*a.name != "operandSegmentSizes");
        op.attrs = attrs;
        (op.operand_a, op.operand_b, op.operand_c) = (a, b, c);
        Ok(op)
    }
}

impl IRPrint for MmaSpBlockScaleOp {
    fn ir_print(&self, _: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let first_ty = |vs: &Vec<ValueId>| vs.first().map(|v| ssa.value(*v).ty().clone());
        let mut out = String::new();
        for (name, vs) in [("A", &self.operand_a), ("B", &self.operand_b), ("C", &self.operand_c)] {
            out.push_str(&MmaOp::print_frag(p, name, vs));
        }
        out.push_str(&MmaOp::print_frag(p, "sparseMetadata", &[self.sparse_metadata]));
        out.push_str(&MmaOp::print_frag(p, "selector", &[self.sparsity_selector]));
        out.push_str(&MmaOp::print_frag(p, "scaleA", &[self.scale_a_data, self.byte_id_a, self.thread_id_a]));
        out.push_str(&MmaOp::print_frag(p, "scaleB", &[self.scale_b_data, self.byte_id_b, self.thread_id_b]));
        let mut all = self.attrs.clone();
        let mut put = |name: &'static str, a: Option<&Attribute<'static>>| {
            if let Some(a) = a {
                all.push(NamedAttr::of(name, a.clone()));
            }
        };
        put("shape", Some(&self.shape));
        put("scaleVecSize", Some(&self.scale_vec_size));
        put("blockScaleFormat", Some(&self.block_scale_format));
        put("kind", Some(&self.kind));
        put("orderedMetadata", self.ordered_metadata.then_some(&Attribute::Unit));
        let inferable = |vs: &Vec<ValueId>| first_ty(vs).is_some_and(|t| MmaOp::infer_mma_type(&format!("{t}"), false).is_some());
        if !inferable(&self.operand_a) {
            put("multiplicandAPtxType", self.multiplicand_a_ptx_type.as_ref());
        }
        if !inferable(&self.operand_b) {
            put("multiplicandBPtxType", self.multiplicand_b_ptx_type.as_ref());
        }
        all.sort_by(|a, b| a.name.cmp(&b.name));
        out.push_str(&p.attr_dict(&all, &["operandSegmentSizes"]));
        let tys: Vec<String> = [&self.operand_a, &self.operand_b, &self.operand_c].iter().map(|vs| first_ty(vs).map_or_else(String::new, |t| format!("{t}"))).collect();
        out.push_str(&format!(" : ({}) -> {}", tys.join(", "), ssa.interners().legacy_type(self.res)));
        out
    }
}
