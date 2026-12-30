//! `ArithToApFloat` / `MathToApFloat`：浮点运算改成调软件浮点库 `_mlir_apfloat_*`（MLIR 的 `--convert-arith-to-apfloat`
//! / `--convert-math-to-apfloat`，`ArithAndMathToAPFloat/*.cpp`）。
//!
//! 每个浮点值按位 `arith.bitcast` 成同宽整数、`arith.extui` 到 `i64` 传进去，第一个参数是 LLVM `APFloat` 的语义编号
//! （`i32` 常量）；结果 `arith.trunci` 回同宽整数再 `arith.bitcast` 回浮点。向量先 `vector.to_elements` 逐元素调用，
//! 再 `vector.from_elements` 拼回。需要的函数没有时在模块开头补 `func.func private` 声明（后补的在前）。
//! 只处理整数 / 浮点（或其向量）且不超过 64 位的 op。同上游按先序走一遍，各 op 只改一次。
//!
//! - arith：`addf` / `subf` / `mulf` / `divf` / `remf` / `minnumf` / `maxnumf` / `minimumf` / `maximumf`（二元），
//!   `negf` / `flush_denormals`（一元），`extf` / `truncf`（`convert`），`fptosi` / `fptoui`（`convert_to_int`），
//!   `sitofp` / `uitofp`（`convert_from_int`），`cmpf`（`compare` 返回 `i8`，按谓词比对结果）；
//! - math：`absf`、`isfinite` / `isinf` / `isnan` / `isnormal`（返回 `i1`）、`fma`。

use crate::consts::Signature;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use functable::Executor;
use mlircontext::{AttrData, FloatKind, TypeData, OpId, Signedness, Ty, ValueId, Context};
use mlirformat::{ApInt, Const, Shaped, Printer};
use mlirformat::dialects::{arith, func, math, vector};
use mlircontext::{At, StaticSingleAssignment};

use crate::{Behaviors, Pass, PassCx, PassError, Rewriter};

/// arith → apfloat 调用
pub struct ArithToApFloat {
    behaviors: Behaviors,
}

impl ArithToApFloat {
    pub fn new() -> Self {
        Self { behaviors: Behaviors::upstream() }
    }
}

impl Default for ArithToApFloat {
    fn default() -> Self {
        Self::new()
    }
}

/// math → apfloat 调用
pub struct MathToApFloat {
    behaviors: Behaviors,
}

impl MathToApFloat {
    pub fn new() -> Self {
        Self { behaviors: Behaviors::upstream() }
    }
}

impl Default for MathToApFloat {
    fn default() -> Self {
        Self::new()
    }
}

impl<E: Executor + Sync> Pass<E> for ArithToApFloat {
    fn name(&self) -> &str {
        "convert-arith-to-apfloat"
    }

    fn run(&self, (_, cx): (&E, PassCx<'_>), ssa: &mut StaticSingleAssignment<'_>, op: OpId) -> Result<(), PassError> {
        run(&self.behaviors, cx, ssa, op, false, Pass::<E>::name(self))
    }
}

impl<E: Executor + Sync> Pass<E> for MathToApFloat {
    fn name(&self) -> &str {
        "convert-math-to-apfloat"
    }

    fn run(&self, (_, cx): (&E, PassCx<'_>), ssa: &mut StaticSingleAssignment<'_>, op: OpId) -> Result<(), PassError> {
        run(&self.behaviors, cx, ssa, op, true, Pass::<E>::name(self))
    }
}

/// 一个 op 怎么改
enum Kind {
    /// 结果与操作数同为浮点：`_mlir_apfloat_<名字>(sem, 各操作数…) -> i64`
    Float(&'static str),
    /// 浮点转浮点
    Convert,
    /// 浮点转整数（是否无符号）
    ToInt(bool),
    /// 整数转浮点（是否无符号）
    FromInt(bool),
    /// 浮点比较
    Compare(arith::CmpFPredicate),
    /// 浮点分类：`_mlir_apfloat_is<名字>(sem, x) -> i1`
    Is(&'static str),
}

fn arith_kind(ssa: &StaticSingleAssignment<'_>, o: OpId) -> Option<Kind> {
    let op = ssa.op(o);
    Some(if op.is::<arith::AddF>() {
        Kind::Float("add")
    } else if op.is::<arith::SubF>() {
        Kind::Float("subtract")
    } else if op.is::<arith::MulF>() {
        Kind::Float("multiply")
    } else if op.is::<arith::DivF>() {
        Kind::Float("divide")
    } else if op.is::<arith::RemF>() {
        Kind::Float("remainder")
    } else if op.is::<arith::MinNumF>() {
        Kind::Float("minnum")
    } else if op.is::<arith::MaxNumF>() {
        Kind::Float("maxnum")
    } else if op.is::<arith::MinimumF>() {
        Kind::Float("minimum")
    } else if op.is::<arith::MaximumF>() {
        Kind::Float("maximum")
    } else if op.is::<arith::NegF>() {
        Kind::Float("neg")
    } else if op.is::<arith::FlushDenormals>() {
        Kind::Float("flush_denormals")
    } else if op.is::<arith::ExtF>() || op.is::<arith::TruncF>() {
        Kind::Convert
    } else if op.is::<arith::FPToSI>() {
        Kind::ToInt(false)
    } else if op.is::<arith::FPToUI>() {
        Kind::ToInt(true)
    } else if op.is::<arith::SIToFP>() {
        Kind::FromInt(false)
    } else if op.is::<arith::UIToFP>() {
        Kind::FromInt(true)
    } else if let Some(c) = op.get::<arith::CmpF>() {
        Kind::Compare(c.predicate)
    } else {
        return None;
    })
}

fn math_kind(ssa: &StaticSingleAssignment<'_>, o: OpId) -> Option<Kind> {
    let op = ssa.op(o);
    Some(if op.is::<math::AbsF>() {
        Kind::Float("abs")
    } else if op.is::<math::IsFiniteOp>() {
        Kind::Is("finite")
    } else if op.is::<math::IsInfOp>() {
        Kind::Is("infinite")
    } else if op.is::<math::IsNaNOp>() {
        Kind::Is("nan")
    } else if op.is::<math::IsNormalOp>() {
        Kind::Is("normal")
    } else if op.is::<math::FmaOp>() {
        Kind::Float("fused_multiply_add")
    } else {
        return None;
    })
}

/// LLVM `APFloatBase::Semantics` 的编号
fn semantics(k: FloatKind) -> i64 {
    match k {
        FloatKind::F16 => 0,
        FloatKind::BF16 => 1,
        FloatKind::F32 => 2,
        FloatKind::F64 => 3,
        FloatKind::F128 => 4,
        FloatKind::F8E5M2 => 7,
        FloatKind::F8E5M2FNUZ => 8,
        FloatKind::F8E4M3 => 9,
        FloatKind::F8E4M3FN => 10,
        FloatKind::F8E4M3FNUZ => 11,
        FloatKind::F8E4M3B11FNUZ => 12,
        FloatKind::F8E3M4 => 13,
        FloatKind::TF32 => 14,
        FloatKind::F8E8M0FNU => 15,
        FloatKind::F6E3M2FN => 16,
        FloatKind::F6E2M3FN => 17,
        FloatKind::F4E2M1FN => 18,
        FloatKind::F80 => 19,
    }
}

fn int(ctx: &Context, w: u32) -> Ty {
    ctx.ty(TypeData::Integer { signedness: Signedness::Signless, width: w })
}

/// 整数 / 浮点（或其向量）且不超过 64 位（上游 `checkPreconditions`）
fn supported(ctx: &Context, t: Ty) -> bool {
    matches!(ctx.ty_data(ctx.elem(t)), TypeData::Integer { .. } | TypeData::Float(_)) && ctx.bit_width(ctx.elem(t)).is_some_and(|w| w <= 64)
}

struct Lower<'r, 's, 'a> {
    rw: &'r mut Rewriter<'s, 'a>,
    module: OpId,
    at: At,
}

impl Lower<'_, '_, '_> {
    fn v(&self, o: OpId) -> ValueId {
        self.rw.ssa().op(o).results()[0]
    }

    fn constant(&mut self, k: i64, ty: Ty) -> ValueId {
        let ctx = self.rw.ctx();
        let w = ctx.bit_width(ty).unwrap_or(64);
        let value = Const::int(ApInt::new(w, i128::from(k)), ty.clone()).into_attr(ctx);
        let h_result = ty;
        let o = self.rw.create_at(&arith::Constant { value, result: h_result, ..Default::default() }, self.at);
        self.v(o)
    }

    /// 没有就在模块开头补声明（上游 `lookupOrCreateFnDecl`）；已有但类型不同时给出（那个函数，报错信息）
    fn declare(&mut self, name: &str, inputs: Vec<Ty>, result: Ty) -> Result<(), (OpId, String)> {
        let ctx = self.rw.ctx();
        let sig = ctx.ty(TypeData::Function { inputs: inputs.into(), results: vec![result].into() });
        let ssa = self.rw.ssa();
        let Some(top) = ssa.op(self.module).regions().first().and_then(|&r| ssa.region(r).blocks().first().copied()) else { return Ok(()) };
        if let Some(f) = ssa.block(top).ops().find(|&o| ssa.op(o).get::<func::FuncOp>().is_some_and(|f| f.sym_name == name)) {
            let found = ssa.op(f).get::<func::FuncOp>().map(|x| x.function_type).unwrap_or_default();
            if found == sig {
                return Ok(());
            }
            return Err((f, alloc::format!("matched function '{name}' but with different type: '{found}' (expected '{sig}')", sig = Printer::type_text(ctx, sig), found = Printer::type_text(ctx, found))));
        }
        let sig = match sig {
            _ if let Some(f) = Signature::of(ctx, sig) => f,
            _ => unreachable!(),
        };
        let f = func::FuncOp { sym_name: String::from(name), function_type: sig.ty(ctx), sym_visibility: Some(String::from("private")), ..Default::default() };
        self.rw.create_at(&f, At::Start(top));
        Ok(())
    }

    fn call(&mut self, name: &str, args: Vec<ValueId>, result: Ty) -> ValueId {
        let ctx = self.rw.ctx();
        let results = vec![result];
        let c = func::Call { callee: ctx.attr(AttrData::SymbolRef((vec![ctx.sym(&name)]).into())), operands: args, results, ..Default::default() };
        let o = self.rw.create_at(&c, self.at);
        self.v(o)
    }

    /// 浮点按位转成 `i64`
    fn bits(&mut self, x: ValueId) -> ValueId {
        let ctx = self.rw.ctx();
        let w = ctx.bit_width(self.rw.ssa().value(x).ty()).unwrap_or(64);
        let out_ty = int(ctx, w);
        let b = self.rw.create_at(&arith::Bitcast { input: x, out: out_ty, ..Default::default() }, self.at);
        let b = self.v(b);
        let out_ty = int(ctx, 64);
        let e = self.rw.create_at(&arith::ExtUI { input: b, out: out_ty, ..Default::default() }, self.at);
        self.v(e)
    }

    /// `i64` 按位转回浮点 `ty`
    fn from_bits(&mut self, x: ValueId, ty: Ty) -> ValueId {
        let ctx = self.rw.ctx();
        let w = ctx.bit_width(ty).unwrap_or(64);
        let out_ty = int(ctx, w);
        let t = self.rw.create_at(&arith::TruncI { input: x, out: out_ty, ..Default::default() }, self.at);
        let t = self.v(t);
        let out_ty = ty;
        let b = self.rw.create_at(&arith::Bitcast { input: t, out: out_ty, ..Default::default() }, self.at);
        self.v(b)
    }

    fn sem(&mut self, ty: Ty) -> ValueId {
        let ctx = self.rw.ctx();
        let k = match ctx.ty_data(ty) {
            TypeData::Float(k) => semantics(*k),
            _ => 0,
        };
        self.constant(k, int(ctx, 32))
    }

    /// 标量：各操作数、结果的标量类型 → 结果
    fn scalar(&mut self, kind: &Kind, xs: &[ValueId], res: Ty) -> ValueId {
        let ctx = self.rw.ctx();
        match kind {
            Kind::Float(name) => {
                let mut args: Vec<ValueId> = xs.iter().map(|&x| self.bits(x)).collect();
                let s = self.sem(res);
                args.insert(0, s);
                let r = self.call(&alloc::format!("_mlir_apfloat_{name}"), args, int(ctx, 64));
                self.from_bits(r, res)
            }
            Kind::Convert => {
                let in_ty = self.rw.ty_of(xs[0]);
                let b = self.bits(xs[0]);
                let si = self.sem(in_ty);
                let so = self.sem(res);
                let r = self.call("_mlir_apfloat_convert", vec![si, so, b], int(ctx, 64));
                self.from_bits(r, res)
            }
            Kind::ToInt(unsigned) => {
                let in_ty = self.rw.ty_of(xs[0]);
                let b = self.bits(xs[0]);
                let si = self.sem(in_ty);
                let w = self.constant(i64::from(ctx.bit_width(res).unwrap_or(64)), int(ctx, 32));
                let u = self.constant(i64::from(*unsigned), int(ctx, 1));
                let r = self.call("_mlir_apfloat_convert_to_int", vec![si, w, u, b], int(ctx, 64));
                let out_ty = res;
                let t = self.rw.create_at(&arith::TruncI { input: r, out: out_ty, ..Default::default() }, self.at);
                self.v(t)
            }
            Kind::FromInt(unsigned) => {
                let in_w = ctx.bit_width(self.rw.ssa().value(xs[0]).ty()).unwrap_or(64);
                let mut b = xs[0];
                if in_w < 64 {
                    let o = if *unsigned {
                        self.rw.create_at(&arith::ExtUI { input: b, out: int(ctx, 64), ..Default::default() }, self.at)
                    } else {
                        self.rw.create_at(&arith::ExtSI { input: b, out: int(ctx, 64), ..Default::default() }, self.at)
                    };
                    b = self.v(o);
                }
                let so = self.sem(res);
                let w = self.constant(i64::from(in_w), int(ctx, 32));
                let u = self.constant(i64::from(*unsigned), int(ctx, 1));
                let r = self.call("_mlir_apfloat_convert_from_int", vec![so, w, u, b], int(ctx, 64));
                self.from_bits(r, res)
            }
            Kind::Compare(pred) => {
                let ty = self.rw.ty_of(xs[0]);
                let l = self.bits(xs[0]);
                let r = self.bits(xs[1]);
                let s = self.sem(ty);
                let c = self.call("_mlir_apfloat_compare", vec![s, l, r], int(ctx, 8));
                self.compare(*pred, c)
            }
            Kind::Is(name) => {
                let ty = self.rw.ty_of(xs[0]);
                let b = self.bits(xs[0]);
                let s = self.sem(ty);
                self.call(&alloc::format!("_mlir_apfloat_is{name}"), vec![s, b], Ty::I1)
            }
        }
    }

    /// `compare` 的结果（0 小于、1 等于、2 大于、3 无序）按谓词比对
    fn compare(&mut self, pred: arith::CmpFPredicate, c: ValueId) -> ValueId {
        use arith::CmpFPredicate as P;
        const LT: i64 = 0;
        const EQ: i64 = 1;
        const GT: i64 = 2;
        const UN: i64 = 3;
        let vals: &[i64] = match pred {
            P::AlwaysFalse => return self.constant(0, Ty::I1),
            P::AlwaysTrue => return self.constant(1, Ty::I1),
            P::oeq => &[EQ],
            P::ogt => &[GT],
            P::oge => &[GT, EQ],
            P::olt => &[LT],
            P::ole => &[LT, EQ],
            P::one => &[LT, GT],
            P::ord => &[LT, GT, EQ],
            P::ueq => &[UN, EQ],
            P::ugt => &[UN, GT],
            P::uge => &[UN, GT, EQ],
            P::ult => &[UN, LT],
            P::ule => &[UN, LT, EQ],
            P::une => &[LT, GT, UN],
            P::uno => &[UN],
        };
        self.check(c, vals)
    }

    /// 上游的 `checkResults`：第一个比对，再与其余的（递归）相或
    fn check(&mut self, c: ValueId, vals: &[i64]) -> ValueId {
        let ctx = self.rw.ctx();
        let k = self.constant(vals[0], int(ctx, 8));
        let first = self.rw.create_at(&arith::CmpI { predicate: arith::CmpIPredicate::eq, lhs: c, rhs: k, result: Ty::I1, ..Default::default() }, self.at);
        let first = self.v(first);
        if vals.len() == 1 {
            return first;
        }
        let rest = self.check(c, &vals[1..]);
        let o = self.rw.create_at(&arith::OrI { lhs: first, rhs: rest, result: Ty::I1, ..Default::default() }, self.at);
        self.v(o)
    }
}

/// 函数名与参数类型（声明用）
fn signature(ctx: &Context, kind: &Kind, n: usize) -> (String, Vec<Ty>, Ty) {
    let (i1, i32_, i64_) = (Ty::I1, int(ctx, 32), int(ctx, 64));
    match kind {
        Kind::Float(name) => (alloc::format!("_mlir_apfloat_{name}"), core::iter::once(i32_).chain(core::iter::repeat_n(i64_.clone(), n)).collect(), i64_),
        Kind::Convert => (String::from("_mlir_apfloat_convert"), vec![i32_.clone(), i32_, i64_.clone()], i64_),
        Kind::ToInt(_) => (String::from("_mlir_apfloat_convert_to_int"), vec![i32_.clone(), i32_, i1, i64_.clone()], i64_),
        Kind::FromInt(_) => (String::from("_mlir_apfloat_convert_from_int"), vec![i32_.clone(), i32_, i1, i64_.clone()], i64_),
        Kind::Compare(_) => (String::from("_mlir_apfloat_compare"), vec![i32_, i64_.clone(), i64_], int(ctx, 8)),
        Kind::Is(name) => (alloc::format!("_mlir_apfloat_is{name}"), vec![i32_, i64_], i1),
    }
}

/// `math`：改 math 方言的 op，否则改 arith 的
fn run(b: &Behaviors, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, root: OpId, math: bool, pass: &str) -> Result<(), PassError> {
    let ctx = cx.ctx();
    let ops: Vec<OpId> = ssa.op(root).preorder().collect();
    let mut rw = Rewriter::new(ssa, cx.ctx(), cx.dialects(), b);
    for o in ops {
        let ssa = rw.ssa();
        if !ssa.op(o).exists() {
            continue;
        }
        let kind = if math { math_kind(ssa, o) } else { arith_kind(ssa, o) };
        let Some(kind) = kind else { continue };
        let operands = ssa.op(o).operands().to_vec();
        let Some(&r) = ssa.op(o).results().first() else { continue };
        let res = ssa.value(r).ty();
        if !operands.iter().all(|&v| supported(ctx, ssa.value(v).ty())) || !supported(ctx, res) {
            continue;
        }
        let mut l = Lower { rw: &mut rw, module: root, at: At::Before(o) };
        let (name, inputs, ret) = signature(ctx, &kind, operands.len());
        if let Err((f, m)) = l.declare(&name, inputs, ret) {
            return Err(PassError::new(pass, m).at(f));
        }
        // 向量逐元素（上游 `forEachScalarValue`）
        let vshape = Shaped::dims_of(l.rw.ssa().value(operands[0]).ty(), ctx).filter(|_| Shaped::vector(l.rw.ssa().value(operands[0]).ty(), ctx).is_some());
        let repl = match vshape {
            Some(shape) => {
                let n: usize = shape.iter().map(|&d| d as usize).product();
                let mut columns: Vec<Vec<ValueId>> = Vec::new();
                for &v in &operands {
                    let et = ctx.elem(l.rw.ssa().value(v).ty());
                    let t = l.rw.create_at(&vector::ToElementsOp { source: v, elements: vec![et; n], ..Default::default() }, l.at);
                    columns.push(l.rw.ssa().op(t).results().to_vec());
                }
                let elem_res = ctx.elem(res);
                let mut outs = Vec::with_capacity(n);
                for i in 0..n {
                    let xs: Vec<ValueId> = columns.iter().map(|c| c[i]).collect();
                    outs.push(l.scalar(&kind, &xs, elem_res));
                }
                let dest = Shaped::with_elem(l.rw.ssa().value(operands[0]).ty(), elem_res, ctx);
                let f = l.rw.create_at(&vector::FromElementsOp { elements: outs, dest: dest, ..Default::default() }, l.at);
                l.v(f)
            }
            None => l.scalar(&kind, &operands, res),
        };
        rw.replace(o, &[repl]);
    }
    Ok(())
}
