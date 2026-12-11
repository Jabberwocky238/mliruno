use super::*;

/// cooperative matrix-multiply and accumulate
///
/// 照 MLIR 手写的 `MmaOp::parse` / `print`：`A[%a, ..] B[..] C[..] {attrs} : (tA, tB, tC) -> tRes`，
/// 每段后面跟两个空格（MLIR 先写 `" A[..] "`，attr-dict 再带一个前导空格）。
/// 能从 operand 类型推出的 `multiplicandAPtxType` / `multiplicandBPtxType` 不写；读时没写就按推出的补上。
#[mlir::op(
    "nvvm.mma.sync",
    traits(AttrSizedOperandSegments)
)]
pub struct MmaOp {
    #[attr(dialect = "nvvm.shape")]
    pub shape: Attribute<'static>,
    #[name = "b1Op"]
    #[attr(dialect = "nvvm.mma_b1op")]
    pub b1_op: Option<Attribute<'static>>,
    #[name = "intOverflowBehavior"]
    #[attr(dialect = "nvvm.mma_int_overflow")]
    pub int_overflow_behavior: Option<Attribute<'static>>,
    #[name = "layoutA"]
    #[attr(dialect = "nvvm.mma_layout")]
    pub layout_a: Attribute<'static>,
    #[name = "layoutB"]
    #[attr(dialect = "nvvm.mma_layout")]
    pub layout_b: Attribute<'static>,
    #[name = "multiplicandAPtxType"]
    #[attr(dialect = "nvvm.mma_type")]
    pub multiplicand_a_ptx_type: Option<Attribute<'static>>,
    #[name = "multiplicandBPtxType"]
    #[attr(dialect = "nvvm.mma_type")]
    pub multiplicand_b_ptx_type: Option<Attribute<'static>>,
    #[name = "operandA"]
    pub operand_a: Vec<ValueId>,
    #[name = "operandB"]
    pub operand_b: Vec<ValueId>,
    #[name = "operandC"]
    pub operand_c: Vec<ValueId>,
    pub res: Type<'static>,
}

impl MmaOp {
    /// MLIR 的 `MmaOp::inferOperandMMAType`（按类型的文字形式判断）
    fn infer_mma_type(t: &str, accumulator: bool) -> Option<&'static str> {
        let t = t.trim();
        match t {
            "f64" => return Some("f64"),
            "f16" | "vector<2xf16>" => return Some("f16"),
            "f32" => return Some(if accumulator { "f32" } else { "tf32" }),
            _ => {}
        }
        if t.strip_prefix('i').is_some_and(|w| !w.is_empty() && w.bytes().all(|c| c.is_ascii_digit())) {
            return accumulator.then_some("s32");
        }
        // `!llvm.struct<(a, b, ..)>`：看第一个成员
        let body = t.strip_prefix("!llvm.struct<(")?.strip_suffix(")>")?;
        let mut depth = 0i32;
        let end = body
            .char_indices()
            .find(|&(_, c)| {
                match c {
                    '<' | '(' | '[' | '{' => depth += 1,
                    '>' | ')' | ']' | '}' => depth -= 1,
                    _ => {}
                }
                c == ',' && depth == 0
            })
            .map_or(body.len(), |(i, _)| i);
        let first = &body[..end];
        if first.trim().is_empty() {
            return None;
        }
        Self::infer_mma_type(first, accumulator)
    }

    fn mma_type_attr(word: &str) -> Attribute<'static> {
        Attribute::Extended { ext: Box::new(mlircontext::Extended { name: Str::from("nvvm.mma_type"), body: Some(Str::from(format!("<{word}>"))), params: Vec::new() }), ty: None }
    }
}

impl<'a> IRParse<'a> for MmaOp {
    fn ir_parse(_: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut op = MmaOp::default();
        let mut frags: [Vec<ValueId>; 3] = Default::default();
        for (name, frag) in ["A", "B", "C"].into_iter().zip(frags.iter_mut()) {
            p.expect_lit(name)?;
            if p.eat("[") {
                *frag = p.list("]", |p| p.value(ssa))?;
            }
        }
        let mut attrs: Vec<NamedAttr<'static>> = p.opt_dict()?.into_iter().map(IntoStatic::into_static).collect();
        p.expect(":")?;
        p.expect("(")?;
        let types = p.list(")", |p| p.ty().map(IntoStatic::into_static))?;
        if types.len() != 3 {
            return p.err(format!("expected one type for each operand segment but got {} types", types.len()));
        }
        for (frag, t) in frags.iter().zip(&types) {
            for v in frag {
                p.typed(ssa, *v, t.clone());
            }
        }
        p.expect("->")?;
        op.res = p.ty()?.into_static();
        let mut take = |name: &str| attrs.iter().position(|a| &*a.name == name).and_then(|i| attrs.remove(i).value);
        let shape = take("shape");
        let layout_a = take("layoutA");
        let layout_b = take("layoutB");
        let (Some(shape), Some(layout_a), Some(layout_b)) = (shape, layout_a, layout_b) else {
            return p.err("nvvm.mma.sync needs `shape`, `layoutA` and `layoutB`");
        };
        (op.shape, op.layout_a, op.layout_b) = (shape, layout_a, layout_b);
        op.b1_op = take("b1Op");
        op.int_overflow_behavior = take("intOverflowBehavior");
        // MLIR 读时 A、B 都按累加器推断（`iter.index() < 2`）
        for (i, name) in ["multiplicandAPtxType", "multiplicandBPtxType"].into_iter().enumerate() {
            let v = match take(name) {
                Some(v) => Some(v),
                None => match Self::infer_mma_type(&format!("{}", types[i]), true) {
                    Some(w) => Some(Self::mma_type_attr(w)),
                    None => return p.err(format!("attribute {name} is not provided explicitly and cannot be inferred")),
                },
            };
            if i == 0 {
                op.multiplicand_a_ptx_type = v;
            } else {
                op.multiplicand_b_ptx_type = v;
            }
        }
        attrs.retain(|a| &*a.name != "operandSegmentSizes");
        op.attrs = attrs;
        [op.operand_a, op.operand_b, op.operand_c] = frags;
        Ok(op)
    }
}

impl IRPrint for MmaOp {
    fn ir_print(&self, _: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let frags = [("A", &self.operand_a), ("B", &self.operand_b), ("C", &self.operand_c)];
        let first_ty = |vs: &Vec<ValueId>| vs.first().map(|v| ssa.value(*v).ty().clone());
        let mut out = String::new();
        for (name, vs) in frags {
            out.push_str(&format!(" {name}[{}] ", p.values(vs)));
        }
        let mut all = self.attrs.clone();
        let mut put = |name: &'static str, a: Option<&Attribute<'static>>| {
            if let Some(a) = a {
                all.push(NamedAttr::of(name, a.clone()));
            }
        };
        put("shape", Some(&self.shape));
        put("b1Op", self.b1_op.as_ref());
        put("intOverflowBehavior", self.int_overflow_behavior.as_ref());
        put("layoutA", Some(&self.layout_a));
        put("layoutB", Some(&self.layout_b));
        // 写时 A、B 按乘数推断（`fragIdx >= 2` 才是累加器）；推得出就省掉
        let inferable = |vs: &Vec<ValueId>| first_ty(vs).is_some_and(|t| Self::infer_mma_type(&format!("{t}"), false).is_some());
        if !inferable(&self.operand_a) {
            put("multiplicandAPtxType", self.multiplicand_a_ptx_type.as_ref());
        }
        if !inferable(&self.operand_b) {
            put("multiplicandBPtxType", self.multiplicand_b_ptx_type.as_ref());
        }
        all.sort_by(|a, b| a.name.cmp(&b.name));
        out.push_str(&p.attr_dict(&all, &["operandSegmentSizes"]));
        let tys: Vec<String> = frags.iter().map(|(_, vs)| first_ty(vs).map_or_else(String::new, |t| format!("{t}"))).collect();
        out.push_str(&format!(" : ({}) -> {}", tys.join(", "), self.res));
        out
    }
}
