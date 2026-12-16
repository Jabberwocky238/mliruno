use super::*;

/// cooperative sparse matrix-multiply and accumulate
///
/// 照 MLIR 手写的 `MmaSpOp::parse` / `print`：`A[..] B[..] C[..] sparseMetadata[%m] selector[%s] {attrs} : (tA, tB, tC) -> tRes`；
/// 能从 A、B 的类型推出的 `multiplicandAPtxType` / `multiplicandBPtxType` 不写，读时没写就按推出的补上。
#[mlir::op(
    "nvvm.mma.sp.sync",
    traits(LLVM_Type(operand_a, operand_b, operand_c), I32(sparse_metadata, sparsity_selector), LLVM_AnyStruct(res), AttrSizedOperandSegments, MmaSpSync(shape, int_overflow_behavior, multiplicand_a_ptx_type, operand_a, operand_b, operand_c, sparse_metadata, sparsity_selector, res))
)]
pub struct MmaSpOp {
    #[attr(dialect = "nvvm.shape")]
    pub shape: Attribute<'static>,
    #[name = "intOverflowBehavior"]
    #[attr(dialect = "nvvm.mma_int_overflow")]
    pub int_overflow_behavior: Option<Attribute<'static>>,
    #[name = "multiplicandAPtxType"]
    #[attr(dialect = "nvvm.mma_type")]
    pub multiplicand_a_ptx_type: Option<Attribute<'static>>,
    #[name = "multiplicandBPtxType"]
    #[attr(dialect = "nvvm.mma_type")]
    pub multiplicand_b_ptx_type: Option<Attribute<'static>>,
    #[name = "orderedMetadata"]
    pub ordered_metadata: bool,
    #[attr(dialect = "nvvm.mma_kind")]
    pub kind: Option<Attribute<'static>>,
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
    pub res: Ty,
}

impl<'a> IRParse<'a> for MmaSpOp {
    fn ir_parse(_: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut op = MmaSpOp::default();
        let a = MmaOp::parse_frag(ssa, p, "A")?;
        let b = MmaOp::parse_frag(ssa, p, "B")?;
        let c = MmaOp::parse_frag(ssa, p, "C")?;
        let meta = MmaOp::parse_frag(ssa, p, "sparseMetadata")?;
        let sel = MmaOp::parse_frag(ssa, p, "selector")?;
        let mut attrs: Vec<NamedAttr<'static>> = p.opt_dict()?.into_iter().map(IntoStatic::into_static).collect();
        let types = MmaOp::parse_signature(p)?;
        for (frag, t) in [&a, &b, &c].into_iter().zip(&types) {
            for v in frag {
                p.typed(ssa, *v, t.clone());
            }
        }
        p.expect("->")?;
        op.res = { let t = p.ty()?.into_static(); ssa.interners().legacy_ty(&t) };
        op.sparse_metadata = MmaOp::single(p, meta, "sparseMetadata")?;
        op.sparsity_selector = MmaOp::single(p, sel, "selector")?;
        p.typed(ssa, op.sparse_metadata, Type::Integer { signedness: mlircontext::Signedness::Signless, width: 32 });
        p.typed(ssa, op.sparsity_selector, Type::Integer { signedness: mlircontext::Signedness::Signless, width: 32 });
        // 单元属性没有值，按名字看在不在
        op.ordered_metadata = attrs.iter().position(|a| &*a.name == "orderedMetadata").map(|i| attrs.remove(i)).is_some();
        let mut take = |name: &str| attrs.iter().position(|a| &*a.name == name).and_then(|i| attrs.remove(i).value);
        let Some(shape) = take("shape") else { return p.err("nvvm.mma.sp.sync needs `shape`") };
        op.shape = shape;
        op.int_overflow_behavior = take("intOverflowBehavior");
        op.kind = take("kind");
        // 读时 A、B 按乘数推断（同上游 `isAccumulator = index >= 2`）
        for (i, name) in ["multiplicandAPtxType", "multiplicandBPtxType"].into_iter().enumerate() {
            let v = match take(name) {
                Some(v) => v,
                None => match MmaOp::infer_mma_type(&format!("{}", types[i]), false) {
                    Some(w) => MmaOp::mma_type_attr(w),
                    None => return p.err(format!("attribute {name} is not provided explicitly and cannot be inferred")),
                },
            };
            if i == 0 {
                op.multiplicand_a_ptx_type = Some(v);
            } else {
                op.multiplicand_b_ptx_type = Some(v);
            }
        }
        attrs.retain(|a| &*a.name != "operandSegmentSizes");
        op.attrs = attrs;
        (op.operand_a, op.operand_b, op.operand_c) = (a, b, c);
        Ok(op)
    }
}

impl IRPrint for MmaSpOp {
    fn ir_print(&self, _: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let first_ty = |vs: &Vec<ValueId>| vs.first().map(|v| ssa.value(*v).ty().clone());
        let mut out = String::new();
        for (name, vs) in [("A", &self.operand_a), ("B", &self.operand_b), ("C", &self.operand_c)] {
            out.push_str(&MmaOp::print_frag(p, name, vs));
        }
        out.push_str(&MmaOp::print_frag(p, "sparseMetadata", &[self.sparse_metadata]));
        out.push_str(&MmaOp::print_frag(p, "selector", &[self.sparsity_selector]));
        let mut all = self.attrs.clone();
        let mut put = |name: &'static str, a: Option<&Attribute<'static>>| {
            if let Some(a) = a {
                all.push(NamedAttr::of(name, a.clone()));
            }
        };
        put("shape", Some(&self.shape));
        put("intOverflowBehavior", self.int_overflow_behavior.as_ref());
        put("kind", self.kind.as_ref());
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
