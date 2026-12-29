use super::*;

use mlircontext::{Attr, AttrTrait, FloatKind, TypeData, TypeTrait};

use crate::dialects::llvm::LlvmStruct;

/// cooperative matrix-multiply and accumulate
///
/// 照 MLIR 手写的 `MmaOp::parse` / `print`：`A[%a, ..] B[..] C[..] {attrs} : (tA, tB, tC) -> tRes`，
/// 每段后面跟两个空格（MLIR 先写 `" A[..] "`，attr-dict 再带一个前导空格）。
/// 能从 operand 类型推出的 `multiplicandAPtxType` / `multiplicandBPtxType` 不写；读时没写就按推出的补上。
#[mlir::op(
    "nvvm.mma.sync",
    traits(LLVM_Type(operand_a, operand_b, operand_c), LLVM_AnyStruct(res), NvvmMmaSync(shape, b1_op, int_overflow_behavior, layout_a, layout_b, multiplicand_a_ptx_type, multiplicand_b_ptx_type, operand_a, operand_b, operand_c, res))
)]
pub struct MmaOp {
    pub shape: MMAShape,
    #[name = "b1Op"]
    pub b1_op: Option<MMAB1Op>,
    #[name = "intOverflowBehavior"]
    pub int_overflow_behavior: Option<MMAIntOverflow>,
    #[name = "layoutA"]
    pub layout_a: MMALayout,
    #[name = "layoutB"]
    pub layout_b: MMALayout,
    #[name = "multiplicandAPtxType"]
    pub multiplicand_a_ptx_type: Option<MMATypes>,
    #[name = "multiplicandBPtxType"]
    pub multiplicand_b_ptx_type: Option<MMATypes>,
    #[name = "operandA"]
    pub operand_a: Vec<ValueId>,
    #[name = "operandB"]
    pub operand_b: Vec<ValueId>,
    #[name = "operandC"]
    pub operand_c: Vec<ValueId>,
    pub res: Ty,
}

impl MmaOp {
    /// 由操作数的类型推断 PTX 类型（上游 `MmaOp::inferOperandMMAType`）；结构体看第一个成员
    pub(crate) fn infer_mma_type(ctx: &Context, t: Ty, accumulator: bool) -> Option<MMATypes> {
        match ctx.ty_data(t) {
            TypeData::Float(FloatKind::F64) => Some(MMATypes::f64),
            TypeData::Float(FloatKind::F16) => Some(MMATypes::f16),
            TypeData::Float(FloatKind::F32) => Some(if accumulator { MMATypes::f32 } else { MMATypes::tf32 }),
            TypeData::Integer { .. } => accumulator.then_some(MMATypes::s32),
            TypeData::Shaped { .. } => (t == ctx.vector(&[2], Ty::F16)).then_some(MMATypes::f16),
            _ => Self::infer_mma_type(ctx, *LlvmStruct::of(t, ctx)?.fields?.first()?, accumulator),
        }
    }

    /// 从属性列表里取出名为 `name` 的一项；没有、或不是 `T` 为 `None`
    pub(super) fn take<T: AttrTrait>(ctx: &Context, attrs: &mut Vec<(Sym, Attr)>, name: &str) -> Option<T> {
        let i = attrs.iter().position(|&(n, _)| ctx.sym_str(n) == name)?;
        T::of(attrs.remove(i).1, ctx)
    }
}

impl MmaOp {
    /// 读一段 `name[%a, ..]`（方括号可省，同上游 `parseMmaOperand`）
    pub(super) fn parse_frag<'a>(ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>, name: &str) -> Result<Vec<ValueId>, ParseError> {
        p.expect_lit(name)?;
        if p.eat("[") {
            return p.list("]", |p| p.value(ssa));
        }
        Ok(Vec::new())
    }

    /// 写一段 ` name[%a, ..]`（上游 `printOperandList`）
    pub(super) fn print_frag(p: &Printer<'_>, name: &str, vs: &[ValueId]) -> String {
        format!(" {name}[{}]", p.values(vs))
    }

    /// 读到的 `(tA, tB, tC)`，恰好三个
    pub(super) fn parse_signature(p: &mut Cursor<'_, '_>) -> Result<Vec<Ty>, ParseError> {
        p.expect(":")?;
        p.expect("(")?;
        let types = p.list(")", |p| p.ty())?;
        if types.len() != 3 {
            return p.err(format!("expected one type for each operand segment but got {} types", types.len()));
        }
        Ok(types)
    }

    /// 只有一个值的段
    pub(super) fn single(p: &mut Cursor<'_, '_>, vs: Vec<ValueId>, name: &str) -> Result<ValueId, ParseError> {
        match vs.as_slice() {
            [v] => Ok(*v),
            _ => p.err(format!("expected exactly one operand in `{name}`")),
        }
    }
}

impl<'a> IRParse<'a> for MmaOp {
    fn ir_parse(_: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let mut op = MmaOp::default();
        let mut frags: [Vec<ValueId>; 3] = Default::default();
        for (name, frag) in ["A", "B", "C"].into_iter().zip(frags.iter_mut()) {
            p.expect_lit(name)?;
            if p.eat("[") {
                *frag = p.list("]", |p| p.value(ssa))?;
            }
        }
        let mut attrs = p.opt_dict()?;
        p.expect(":")?;
        p.expect("(")?;
        let types = p.list(")", |p| p.ty())?;
        if types.len() != 3 {
            return p.err(format!("expected one type for each operand segment but got {} types", types.len()));
        }
        for (frag, t) in frags.iter().zip(&types) {
            for v in frag {
                p.typed(ssa, *v, *t);
            }
        }
        p.expect("->")?;
        op.res = p.ty()?;
        let ctx = ssa.ctx();
        let shape = Self::take(ctx, &mut attrs, "shape");
        let layout_a = Self::take(ctx, &mut attrs, "layoutA");
        let layout_b = Self::take(ctx, &mut attrs, "layoutB");
        let (Some(shape), Some(layout_a), Some(layout_b)) = (shape, layout_a, layout_b) else {
            return p.err("nvvm.mma.sync needs `shape`, `layoutA` and `layoutB`");
        };
        (op.shape, op.layout_a, op.layout_b) = (shape, layout_a, layout_b);
        op.b1_op = Self::take(ctx, &mut attrs, "b1Op");
        op.int_overflow_behavior = Self::take(ctx, &mut attrs, "intOverflowBehavior");
        // MLIR 读时 A、B 都按累加器推断（`iter.index() < 2`）
        for (i, name) in ["multiplicandAPtxType", "multiplicandBPtxType"].into_iter().enumerate() {
            let v = Self::take(ctx, &mut attrs, name).or_else(|| Self::infer_mma_type(ctx, types[i], true));
            if v.is_none() {
                return p.err(format!("attribute {name} is not provided explicitly and cannot be inferred"));
            }
            if i == 0 {
                op.multiplicand_a_ptx_type = v;
            } else {
                op.multiplicand_b_ptx_type = v;
            }
        }
        attrs.retain(|&(n, _)| ctx.sym_str(n) != "operandSegmentSizes");
        op.attrs = attrs;
        [op.operand_a, op.operand_b, op.operand_c] = frags;
        Ok(op)
    }
}

impl IRPrint for MmaOp {
    fn ir_print(&self, _: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let frags = [("A", &self.operand_a), ("B", &self.operand_b), ("C", &self.operand_c)];
        let ctx = ssa.ctx();
        let first_ty = |vs: &Vec<ValueId>| vs.first().map(|v| ssa.value(*v).ty());
        let mut out = String::new();
        for (name, vs) in frags {
            out.push_str(&format!(" {name}[{}] ", p.values(vs)));
        }
        let mut all = self.attrs.clone();
        let mut put = |name: &str, a: Option<Attr>| all.extend(a.map(|a| (ctx.sym(name), a)));
        put("shape", Some(self.shape.attr(ctx)));
        put("b1Op", self.b1_op.map(|x| x.attr(ctx)));
        put("intOverflowBehavior", self.int_overflow_behavior.map(|x| x.attr(ctx)));
        put("layoutA", Some(self.layout_a.attr(ctx)));
        put("layoutB", Some(self.layout_b.attr(ctx)));
        // 写时 A、B 按乘数推断（`fragIdx >= 2` 才是累加器）；推得出就省掉
        let inferable = |vs: &Vec<ValueId>| first_ty(vs).is_some_and(|t| Self::infer_mma_type(ctx, t, false).is_some());
        if !inferable(&self.operand_a) {
            put("multiplicandAPtxType", self.multiplicand_a_ptx_type.map(|x| x.attr(ctx)));
        }
        if !inferable(&self.operand_b) {
            put("multiplicandBPtxType", self.multiplicand_b_ptx_type.map(|x| x.attr(ctx)));
        }
        all.sort_by(|a, b| ctx.sym_str(a.0).cmp(ctx.sym_str(b.0)));
        out.push_str(&p.attr_dict(ctx, &all, &["operandSegmentSizes"]));
        let tys: Vec<String> = frags.iter().map(|(_, vs)| first_ty(vs).map_or_else(String::new, |t| Printer::type_text(ctx, t))).collect();
        out.push_str(&format!(" : ({}) -> {}", tys.join(", "), Printer::type_text(ctx, self.res)));
        out
    }
}
