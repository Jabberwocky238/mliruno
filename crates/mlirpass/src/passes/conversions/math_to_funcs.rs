//! `MathToFuncs`：`math.ipowi` / `math.fpowi` / `math.ctlz` 换成调用模块里新建的软件实现（MLIR 的 `-convert-math-to-funcs`，
//! `MathToFuncs.cpp`）。
//!
//! - 先按先序看一遍：要换的 op 按（op, 元素类型）各建一个私有函数（`llvm.linkage = linkonce_odr`），依次放在模块末尾：
//!   `@__mlir_math_ipowi_<t>`（整数快速幂，`cf` 分支写成循环）、`@__mlir_math_fpowi_<f>_<i>`（浮点底、整数指数，负指数取
//!   倒数，最小值特殊处理）、`@__mlir_math_ctlz_<t>`（`scf.if` + `scf.for` 逐位数）。
//! - 再把这些 op 换成 `func.call`；向量的先逐元素拆开（`vector.extract` → 标量调用 → `vector.insert`，初值全零常量）。
//! - 要换的：元素类型是整数的 `ipowi`、`ctlz`（选项 `convert-ctlz`，缺省开）；指数元素是整数、位宽不小于
//!   `min-width-of-fpowi-exponent`（缺省 1）的 `fpowi`。

use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{Attr, AttrData, BlockId, TypeData, Sym, OpId, Ty, ValueId};
use mlirformat::{ApInt, Const, Scalar};
use mlirformat::dialects::{arith, cf, func, math, scf, vector};
use mlircontext::{At, StaticSingleAssignment};

use crate::{Behaviors, Pass, PassCx, PassError, Rewriter};

/// math op 换成调用软件实现
pub struct MathToFuncs {
    behaviors: Behaviors,
    min_fpowi_width: u32,
    convert_ctlz: bool,
}

impl Default for MathToFuncs {
    fn default() -> Self {
        Self { behaviors: Behaviors::upstream(), min_fpowi_width: 1, convert_ctlz: true }
    }
}

impl MathToFuncs {
    pub fn new() -> Self {
        Self::default()
    }

    /// `min-width-of-fpowi-exponent`：指数位宽不小于它的 `fpowi` 才换
    pub fn min_width_of_fpowi_exponent(mut self, w: u32) -> Self {
        self.min_fpowi_width = w;
        self
    }

    /// `convert-ctlz`：换不换 `math.ctlz`
    pub fn convert_ctlz(mut self, on: bool) -> Self {
        self.convert_ctlz = on;
        self
    }
}

/// 要换的 op 的种类
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    IPowI,
    FPowI,
    Ctlz,
}

fn elem(t: Ty) -> Ty {
    IntoStatic::into_static(t.element_type().clone())
}

impl MathToFuncs {
    /// `o` 要换时：（种类, 软件实现的函数名, 函数类型）
    fn classify(&self, ssa: &StaticSingleAssignment<'_>, o: OpId) -> Option<(Kind, String, FunctionType<'static>)> {
        let ty = |v: ValueId| elem(ssa.value(v).ty());
        if let Some(x) = ssa.op(o).get::<math::IPowIOp>() {
            let t = ty(x.lhs);
            // 只换整数（index 不换，同上游）
            if !matches!(t, TypeData::Integer { .. }) {
                return None;
            }
            return Some((Kind::IPowI, format!("__mlir_math_ipowi_{t}"), FunctionType { inputs: vec![t.clone(), t.clone()], results: vec![t] }));
        }
        if let Some(x) = ssa.op(o).get::<math::FPowIOp>() {
            let (b, p) = (ty(x.lhs), ty(x.rhs));
            let TypeData::Integer { width, .. } = p else { return None };
            if width < self.min_fpowi_width {
                return None;
            }
            return Some((Kind::FPowI, format!("__mlir_math_fpowi_{b}_{p}"), FunctionType { inputs: vec![b.clone(), p], results: vec![b] }));
        }
        if self.convert_ctlz
            && let Some(x) = ssa.op(o).get::<math::CountLeadingZerosOp>()
        {
            let t = elem(ssa.cfg().interners().legacy_type(x.result));
            if !matches!(t, TypeData::Integer { .. }) {
                return None;
            }
            return Some((Kind::Ctlz, format!("__mlir_math_ctlz_{t}"), FunctionType { inputs: vec![t.clone()], results: vec![t] }));
        }
        None
    }
}

impl Pass for MathToFuncs {
    fn name(&self) -> &str {
        "convert-math-to-funcs"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, root: OpId, _exec: &MultiThreadExecutor) -> Result<(), PassError> {
        let Some(&r) = ssa.op(root).regions().first() else { return Ok(()) };
        let Some(&body) = ssa.region(r).blocks().first() else { return Ok(()) };
        let ops: Vec<(OpId, Kind, String, FunctionType<'static>)> =
            ssa.op(root).preorder().skip(1).filter_map(|o| self.classify(ssa, o).map(|(k, n, t)| (o, k, n, t))).collect();
        let mut rw = Rewriter::new(ssa, cx.ctx(), cx.dialects(), &self.behaviors);
        let mut made: Vec<String> = Vec::new();
        for (_, kind, name, fty) in &ops {
            if !made.contains(name) {
                made.push(name.clone());
                build_func(&mut rw, body, *kind, name, fty.clone());
            }
        }
        for (o, _, name, fty) in ops {
            lower(&mut rw, o, &name, &fty);
        }
        Ok(())
    }
}

/// 构造函数体用的小工具：在 `at` 处接着建
struct B<'r, 's, 'a> {
    rw: &'r mut Rewriter<'s, 'a>,
    at: At,
}

impl<'a> B<'_, '_, 'a> {
    fn value<T: mlircontext::Op>(&mut self, t: &T) -> ValueId {
        let o = self.rw.create_at(t, self.at);
        self.rw.ssa().op(o).results()[0]
    }

    fn op<T: mlircontext::Op>(&mut self, t: &T) -> OpId {
        self.rw.create_at(t, self.at)
    }

    fn konst(&mut self, s: Scalar, ty: Ty) -> ValueId {
        let c = Const::scalar(s, ty.clone());
        self.value(&arith::Constant { value: Attribute::from(c), result: self.rw.ssa().cfg().interners().legacy_ty(&ty), ..Default::default() })
    }

    fn int(&mut self, v: i128, ty: Ty) -> ValueId {
        let w = ty.elem_int_width().unwrap_or(64);
        self.konst(Scalar::Int(ApInt::new(w, v)), ty)
    }

    fn cmp(&mut self, predicate: arith::CmpIPredicate, lhs: ValueId, rhs: ValueId) -> ValueId {
        self.value(&arith::CmpI { predicate, lhs, rhs, result: Ty::I1, ..Default::default() })
    }

    fn block(&mut self, r: mlircontext::RegionId, args: &[Ty]) -> (BlockId, Vec<ValueId>) {
        let b = self.rw.add_block(r);
        let vs = args.iter().map(|t| { let h_ty = self.rw.ssa().cfg().interners().legacy_ty(&t); self.rw.add_arg(b, h_ty) }).collect();
        (b, vs)
    }

    fn ret(&mut self, v: ValueId) {
        self.op(&func::Return { operands: vec![v], ..Default::default() });
    }

    fn br(&mut self, dest: BlockId, dest_operands: Vec<ValueId>) {
        self.op(&cf::Br { dest, dest_operands, ..Default::default() });
    }

    fn cond_br(&mut self, condition: ValueId, t: BlockId, to: Vec<ValueId>, f: BlockId, fo: Vec<ValueId>) {
        self.op(&cf::CondBr { condition, true_dest: t, true_dest_operands: to, false_dest: f, false_dest_operands: fo, ..Default::default() });
    }
}

/// 在模块体 `body` 末尾建软件实现
fn build_func(rw: &mut Rewriter<'_, '_>, body: BlockId, kind: Kind, name: &str, fty: FunctionType<'static>) {
    let inputs = fty.inputs.clone();
    let linkage = AttrData::Extended { ext: Box::new(Extended { name: Str::from("llvm.linkage"), body: Some(Str::from("<linkonce_odr>")), params: Vec::new() }), ty: None };
    let f = rw.create_at(
        &func::FuncOp {
            sym_name: String::from(name),
            function_type: TypeData::Function(Box::new(fty)),
            sym_visibility: Some(String::from("private")),
            attrs: vec![NamedAttr { name: Str::from("llvm.linkage"), value: Some(linkage) }],
            ..Default::default()
        },
        At::End(body),
    );
    let r = rw.ssa().op(f).regions()[0];
    let mut b = B { rw, at: At::End(body) };
    let (entry, args) = b.block(r, &inputs);
    b.at = At::End(entry);
    match kind {
        Kind::IPowI => ipowi(&mut b, r, entry, &inputs[0], args[0], args[1]),
        Kind::FPowI => fpowi(&mut b, r, &inputs[0], &inputs[1], args[0], args[1]),
        Kind::Ctlz => ctlz(&mut b, &inputs[0], args[0]),
    }
}

/// 上游 `createElementIPowIFunc`（块的先后、分支同上游）
fn ipowi(b: &mut B<'_, '_, '_>, r: mlircontext::RegionId, entry: BlockId, t: Ty, base: ValueId, pow: ValueId) {
    use arith::CmpIPredicate::{eq, ne, sle};
    let zero = b.int(0, t);
    let one = b.int(1, t);
    let minus_one = b.int(-1, t);
    let p_is_zero = b.cmp(eq, pow, zero);
    let (then1, _) = b.block(r, &[]);
    b.at = At::End(then1);
    b.ret(one);
    let (fall1, _) = b.block(r, &[]);
    b.at = At::End(entry);
    b.cond_br(p_is_zero, then1, vec![], fall1, vec![]);
    b.at = At::End(fall1);
    let p_is_neg = b.cmp(sle, pow, zero);
    // 负指数：看底
    let (neg_b, _) = b.block(r, &[]);
    b.at = At::End(neg_b);
    let b_is_zero = b.cmp(eq, base, zero);
    let (then2, _) = b.block(r, &[]);
    b.at = At::End(then2);
    let result_ty = b.rw.ssa().cfg().interners().legacy_ty(&t);
    let div = b.value(&arith::DivSI { lhs: one, rhs: zero, result: result_ty, ..Default::default() });
    b.ret(div);
    let (fall2, _) = b.block(r, &[]);
    b.at = At::End(neg_b);
    b.cond_br(b_is_zero, then2, vec![], fall2, vec![]);
    b.at = At::End(fall2);
    let b_is_one = b.cmp(eq, base, one);
    let (then3, _) = b.block(r, &[]);
    b.at = At::End(then3);
    b.ret(one);
    let (fall3, _) = b.block(r, &[]);
    b.at = At::End(fall2);
    b.cond_br(b_is_one, then3, vec![], fall3, vec![]);
    b.at = At::End(fall3);
    let b_is_minus_one = b.cmp(eq, base, minus_one);
    let (odd_b, _) = b.block(r, &[]);
    b.at = At::End(odd_b);
    let result_ty = b.rw.ssa().cfg().interners().legacy_ty(&t);
    let and = b.value(&arith::AndI { lhs: pow, rhs: one, result: result_ty, ..Default::default() });
    let p_is_odd = b.cmp(ne, and, zero);
    let (then4, _) = b.block(r, &[]);
    b.at = At::End(then4);
    b.ret(minus_one);
    let (fall4, _) = b.block(r, &[]);
    b.at = At::End(odd_b);
    b.cond_br(p_is_odd, then4, vec![], fall4, vec![]);
    b.at = At::End(fall4);
    b.ret(one);
    let (fall5, _) = b.block(r, &[]);
    b.at = At::End(fall3);
    b.cond_br(b_is_minus_one, odd_b, vec![], fall5, vec![]);
    b.at = At::End(fall5);
    b.ret(zero);
    // 循环：（结果, 底, 指数）
    let tys = [t.clone(), t.clone(), t.clone()];
    let (header, hargs) = b.block(r, &tys);
    b.at = At::End(fall1);
    b.cond_br(p_is_neg, neg_b, vec![], header, vec![one, base, pow]);
    let (res, bs, pw) = (hargs[0], hargs[1], hargs[2]);
    b.at = At::End(header);
    let result_ty = b.rw.ssa().cfg().interners().legacy_ty(&t);
    let and = b.value(&arith::AndI { lhs: pw, rhs: one, result: result_ty, ..Default::default() });
    let odd = b.cmp(ne, and, zero);
    let (then6, _) = b.block(r, &[]);
    b.at = At::End(then6);
    let result_ty = b.rw.ssa().cfg().interners().legacy_ty(&t);
    let mul = b.value(&arith::MulI { lhs: res, rhs: bs, result: result_ty, ..Default::default() });
    let (fall6, fargs) = b.block(r, core::slice::from_ref(t));
    b.br(fall6, vec![mul]);
    b.at = At::End(header);
    b.cond_br(odd, then6, vec![], fall6, vec![res]);
    let new_res = fargs[0];
    b.at = At::End(fall6);
    let result_ty = b.rw.ssa().cfg().interners().legacy_ty(&t);
    let new_pow = b.value(&arith::ShRUI { lhs: pw, rhs: one, result: result_ty, ..Default::default() });
    let done = b.cmp(eq, new_pow, zero);
    let (then7, _) = b.block(r, &[]);
    b.at = At::End(then7);
    b.ret(new_res);
    let (fall7, _) = b.block(r, &[]);
    b.at = At::End(fall6);
    b.cond_br(done, then7, vec![], fall7, vec![]);
    b.at = At::End(fall7);
    let result_ty = b.rw.ssa().cfg().interners().legacy_ty(&t);
    let new_base = b.value(&arith::MulI { lhs: bs, rhs: bs, result: result_ty, ..Default::default() });
    b.br(header, vec![new_res, new_base, new_pow]);
}

/// 上游 `createElementFPowIFunc`
fn fpowi(b: &mut B<'_, '_, '_>, r: mlircontext::RegionId, bt: Ty, pt: Ty, base: ValueId, pow: ValueId) {
    use arith::CmpIPredicate::{eq, ne, sle};
    let w = pt.elem_int_width().unwrap_or(64);
    let one_b = match Scalar::parse("1.0", bt) {
        Some(s) => b.konst(s, bt),
        None => return,
    };
    let entry = match b.at {
        At::End(e) => e,
        _ => return,
    };
    let zero = b.int(0, pt);
    let one = b.int(1, pt);
    let min = b.int(-(1i128 << (w - 1)), pt);
    let max = b.int((1i128 << (w - 1)) - 1, pt);
    let p_is_zero = b.cmp(eq, pow, zero);
    let (then1, _) = b.block(r, &[]);
    b.at = At::End(then1);
    b.ret(one_b);
    let (fall1, _) = b.block(r, &[]);
    b.at = At::End(entry);
    b.cond_br(p_is_zero, then1, vec![], fall1, vec![]);
    b.at = At::End(fall1);
    let p_is_neg = b.cmp(sle, pow, zero);
    let p_is_min = b.cmp(eq, pow, min);
    let result_ty = b.rw.ssa().cfg().interners().legacy_ty(&pt);
    let neg_p = b.value(&arith::SubI { lhs: zero, rhs: pow, result: result_ty, ..Default::default() });
    let result_ty = b.rw.ssa().cfg().interners().legacy_ty(&pt);
    let p_init = b.value(&arith::Select { condition: p_is_neg, true_value: neg_p, false_value: pow, result: result_ty, ..Default::default() });
    let result_ty = b.rw.ssa().cfg().interners().legacy_ty(&pt);
    let p_init = b.value(&arith::Select { condition: p_is_min, true_value: max, false_value: p_init, result: result_ty, ..Default::default() });
    let (header, hargs) = b.block(r, &[bt.clone(), bt.clone(), pt.clone()]);
    b.br(header, vec![one_b, base, p_init]);
    let (res, bs, pw) = (hargs[0], hargs[1], hargs[2]);
    b.at = At::End(header);
    let result_ty = b.rw.ssa().cfg().interners().legacy_ty(&pt);
    let and = b.value(&arith::AndI { lhs: pw, rhs: one, result: result_ty, ..Default::default() });
    let odd = b.cmp(ne, and, zero);
    let (then2, _) = b.block(r, &[]);
    b.at = At::End(then2);
    let result_ty = b.rw.ssa().cfg().interners().legacy_ty(&bt);
    let mul = b.value(&arith::MulF { lhs: res, rhs: bs, result: result_ty, ..Default::default() });
    let (fall2, fargs) = b.block(r, core::slice::from_ref(bt));
    b.br(fall2, vec![mul]);
    b.at = At::End(header);
    b.cond_br(odd, then2, vec![], fall2, vec![res]);
    let new_res = fargs[0];
    b.at = At::End(fall2);
    let result_ty = b.rw.ssa().cfg().interners().legacy_ty(&pt);
    let new_pow = b.value(&arith::ShRUI { lhs: pw, rhs: one, result: result_ty, ..Default::default() });
    let done = b.cmp(eq, new_pow, zero);
    let (fall3, _) = b.block(r, &[]);
    b.at = At::End(fall3);
    let result_ty = b.rw.ssa().cfg().interners().legacy_ty(&bt);
    let new_base = b.value(&arith::MulF { lhs: bs, rhs: bs, result: result_ty, ..Default::default() });
    b.br(header, vec![new_res, new_base, new_pow]);
    let (exit, eargs) = b.block(r, core::slice::from_ref(bt));
    b.at = At::End(fall2);
    b.cond_br(done, exit, vec![new_res], fall3, vec![]);
    let res2 = eargs[0];
    let (then4, _) = b.block(r, &[]);
    let (fall4, f4args) = b.block(r, core::slice::from_ref(bt));
    b.at = At::End(exit);
    b.cond_br(p_is_min, then4, vec![], fall4, vec![res2]);
    b.at = At::End(then4);
    let result_ty = b.rw.ssa().cfg().interners().legacy_ty(&bt);
    let m = b.value(&arith::MulF { lhs: res2, rhs: base, result: result_ty, ..Default::default() });
    b.br(fall4, vec![m]);
    let res3 = f4args[0];
    let (then5, _) = b.block(r, &[]);
    let (ret_b, rargs) = b.block(r, core::slice::from_ref(bt));
    b.at = At::End(fall4);
    b.cond_br(p_is_neg, then5, vec![], ret_b, vec![res3]);
    b.at = At::End(then5);
    let result_ty = b.rw.ssa().cfg().interners().legacy_ty(&bt);
    let d = b.value(&arith::DivF { lhs: one_b, rhs: res3, result: result_ty, ..Default::default() });
    b.br(ret_b, vec![d]);
    b.at = At::End(ret_b);
    b.ret(rargs[0]);
}

/// 上游 `createCtlzFunc`
fn ctlz(b: &mut B<'_, '_, '_>, t: Ty, arg: ValueId) {
    use arith::CmpIPredicate::{eq, slt};
    let w = t.elem_int_width().unwrap_or(64);
    let width = b.int(i128::from(w), t);
    let zero = b.int(0, t);
    let is_zero = b.cmp(eq, arg, zero);
    let results_ty: Vec<Ty> = vec![b.rw.ssa().cfg().interners().legacy_ty(&t)];
    let if_op = b.op(&scf::If { condition: is_zero, results: results_ty, ..Default::default() });
    let outer_at = b.at;
    let regions = b.rw.ssa().op(if_op).regions().to_vec();
    let (then_b, _) = b.block(regions[0], &[]);
    b.at = At::End(then_b);
    b.op(&scf::YieldOp { results: vec![width], ..Default::default() });
    let (else_b, _) = b.block(regions[1], &[]);
    b.at = At::End(else_b);
    let one_idx = b.int(1, Ty::INDEX);
    let one = b.int(1, t);
    let width_idx = b.int(i128::from(w), Ty::INDEX);
    let n = b.int(0, t);
    let results_ty: Vec<Ty> = vec![b.rw.ssa().cfg().interners().legacy_ty(&t); 2];
    let lp = b.op(&scf::For { lower_bound: one_idx, upper_bound: width_idx, step: one_idx, init_args: vec![arg, n], results: results_ty, ..Default::default() });
    let lr = b.rw.ssa().op(lp).regions()[0];
    let (body, bargs) = b.block(lr, &[Ty::INDEX, t.clone(), t.clone()]);
    let (a, cnt) = (bargs[1], bargs[2]);
    b.at = At::End(body);
    let neg = b.cmp(slt, a, zero);
    let results_ty: Vec<Ty> = vec![b.rw.ssa().cfg().interners().legacy_ty(&t); 2];
    let inner = b.op(&scf::If { condition: neg, results: results_ty, ..Default::default() });
    let ir = b.rw.ssa().op(inner).regions().to_vec();
    let (tb, _) = b.block(ir[0], &[]);
    b.at = At::End(tb);
    b.op(&scf::YieldOp { results: vec![a, cnt], ..Default::default() });
    let (eb, _) = b.block(ir[1], &[]);
    b.at = At::End(eb);
    let result_ty = b.rw.ssa().cfg().interners().legacy_ty(&t);
    let n_next = b.value(&arith::AddI { lhs: cnt, rhs: one, result: result_ty, ..Default::default() });
    let result_ty = b.rw.ssa().cfg().interners().legacy_ty(&t);
    let a_next = b.value(&arith::ShLI { lhs: a, rhs: one, result: result_ty, ..Default::default() });
    b.op(&scf::YieldOp { results: vec![a_next, n_next], ..Default::default() });
    b.at = At::End(body);
    let ir_res = b.rw.ssa().op(inner).results().to_vec();
    b.op(&scf::YieldOp { results: ir_res, ..Default::default() });
    b.at = At::End(else_b);
    let lres = b.rw.ssa().op(lp).results()[1];
    b.op(&scf::YieldOp { results: vec![lres], ..Default::default() });
    b.at = outer_at;
    let v = b.rw.ssa().op(if_op).results()[0];
    b.ret(v);
}

/// 把 `o` 换成调用 `@name`；向量先逐元素拆开
fn lower(rw: &mut Rewriter<'_, '_>, o: OpId, name: &str, fty: &FunctionType<'static>) {
    let operands = rw.ssa().op(o).operands().to_vec();
    let rty_id = rw.ssa().value(rw.ssa().op(o).results()[0]).ty();
    let rty = IntoStatic::into_static(rw.ssa().value(rw.ssa().op(o).results()[0]).ty().clone());
    let callee = AttrData::SymbolRef(vec![Str::from(String::from(name))]);
    let Some(shape) = rty.shaped().and_then(|s| s.shape.clone()) else {
        let results_ty: Vec<Ty> = (&fty.results).iter().map(|t| rw.ssa().cfg().interners().legacy_ty(t)).collect();
        let c = rw.create(&func::Call { callee, operands, results: results_ty, ..Default::default() }, o);
        let r = rw.ssa().op(c).results().to_vec();
        rw.replace(o, &r);
        return;
    };
    // 可伸缩的维拆不开，留着不换
    let Some(dims) = shape.iter().map(|d| if let mlircontext::Dim::Static(n) = d { Some(*n) } else { None }).collect::<Option<Vec<i64>>>() else { return };
    let et = elem(&rty);
    let Some(z) = Scalar::zero(&et) else { return };
    let init = Const { ty: rty.clone(), values: vec![z], elements: true };
    let mut acc = rw.create_value(&arith::Constant { value: Attribute::from(init), result: rty_id, ..Default::default() }, o);
    let n: i64 = dims.iter().product();
    for lin in 0..n {
        let mut pos = vec![0i64; dims.len()];
        let mut rem = lin;
        for k in (0..dims.len()).rev() {
            pos[k] = rem % dims[k];
            rem /= dims[k];
        }
        let (_, static_position) = crate::passes::affine_apply::Ofr::split(&pos.iter().map(|&p| crate::passes::affine_apply::Ofr::C(p)).collect::<Vec<_>>());
        let scalars: Vec<ValueId> = operands
            .iter()
            .zip(&fty.inputs)
            .map(|(&v, t)| rw.create_value(&vector::ExtractOp { source: v, static_position: static_position.clone(), result: rw.ssa().cfg().interners().legacy_ty(&t), ..Default::default() }, o))
            .collect();
        let results_ty: Vec<Ty> = (&fty.results).iter().map(|t| rw.ssa().cfg().interners().legacy_ty(t)).collect();
        let c = rw.create(&func::Call { callee: callee.clone(), operands: scalars, results: results_ty, ..Default::default() }, o);
        let s = rw.ssa().op(c).results()[0];
        acc = rw.create_value(&vector::InsertOp { value_to_store: s, dest: acc, static_position, result: rty_id, ..Default::default() }, o);
    }
    rw.replace(o, &[acc]);
}
