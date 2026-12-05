//! `convert-math-to-funcs` (upstream `MathToFuncs.cpp`): `math.ipowi`, `math.fpowi` and (option
//! `convert-ctlz`) `math.ctlz` of integers calls of functions it puts in the module
//! (`__mlir_math_ipowi_i32` ..), vectors of them unrolled into scalars first
//!
//! Which ops go hangs on an option of the pass (`min-width-of-fpowi-exponent`), so the pass does
//! the conversion itself: it walks the ops it must convert, no pattern carrying the option.

use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{ApFloat, ApInt, Attribute, BlockId, Const, Contains, FunctionType, Mapping, NamedAttr, OpId, RegionId, Scalar, ShapedKind, Str, Type, ValueId, SSA};
use mlirformat::{arith, cf, func, math, scf, vector};
use moremath::Executor;

use crate::pass::{Options, Pass};
use crate::rewrite::Rewriter;

const EQ: i64 = 0;
const NE: i64 = 1;
const SLT: i64 = 2;
const SLE: i64 = 3;

/// The ops the pass looks at or makes
pub trait MathFuncsRegistry<'a>:
    mlirformat::Registry<'a>
    + Contains<math::IPowIOp<'a>> + Contains<math::FPowIOp<'a>> + Contains<math::CountLeadingZerosOp<'a>>
    + Contains<func::FuncOp<'a>> + Contains<func::Call<'a>> + Contains<func::Return<'a>>
    + Contains<cf::Br<'a>> + Contains<cf::CondBr<'a>>
    + Contains<scf::If<'a>> + Contains<scf::For<'a>> + Contains<scf::YieldOp<'a>>
    + Contains<arith::Constant<'a>> + Contains<arith::CmpI<'a>> + Contains<arith::AddI<'a>> + Contains<arith::SubI<'a>> + Contains<arith::MulI<'a>> + Contains<arith::DivSI<'a>> + Contains<arith::AndI<'a>> + Contains<arith::ShRUI<'a>> + Contains<arith::ShLI<'a>> + Contains<arith::SubF<'a>> + Contains<arith::MulF<'a>> + Contains<arith::DivF<'a>> + Contains<arith::Select<'a>>
    + Contains<vector::ExtractOp<'a>> + Contains<vector::InsertOp<'a>>
{
}

impl<'a, O> MathFuncsRegistry<'a> for O where
    O: mlirformat::Registry<'a>
        + Contains<math::IPowIOp<'a>> + Contains<math::FPowIOp<'a>> + Contains<math::CountLeadingZerosOp<'a>>
        + Contains<func::FuncOp<'a>> + Contains<func::Call<'a>> + Contains<func::Return<'a>>
        + Contains<cf::Br<'a>> + Contains<cf::CondBr<'a>>
        + Contains<scf::If<'a>> + Contains<scf::For<'a>> + Contains<scf::YieldOp<'a>>
        + Contains<arith::Constant<'a>> + Contains<arith::CmpI<'a>> + Contains<arith::AddI<'a>> + Contains<arith::SubI<'a>> + Contains<arith::MulI<'a>> + Contains<arith::DivSI<'a>> + Contains<arith::AndI<'a>> + Contains<arith::ShRUI<'a>> + Contains<arith::ShLI<'a>> + Contains<arith::SubF<'a>> + Contains<arith::MulF<'a>> + Contains<arith::DivF<'a>> + Contains<arith::Select<'a>>
        + Contains<vector::ExtractOp<'a>> + Contains<vector::InsertOp<'a>>
{
}

fn elem<'a>(t: &Type<'a>) -> Type<'a> {
    t.element_type().clone()
}

fn width(t: &Type<'_>) -> u32 {
    t.bit_width().unwrap_or(0)
}

/// Builds a function's body at the rewriter's insertion point
struct Fb<'w, 'r, 'a, O> {
    rw: &'w mut Rewriter<'r, 'a, O>,
    anchor: OpId,
}

impl<'a, O: MathFuncsRegistry<'a>> Fb<'_, '_, 'a, O> {
    fn ty(&self, v: ValueId) -> Type<'a> {
        self.rw.ssa().value_type(v).clone()
    }

    fn float(&self, a: ValueId) -> bool {
        matches!(self.ty(a), Type::Float(_))
    }

    fn sub(&mut self, a: ValueId, b: ValueId) -> ValueId {
        let result = self.ty(a);
        if self.float(a) {
            self.rw.put(arith::SubF::default(), arith::SubF::state(arith::SubFParts { lhs: a, rhs: b, result }, Vec::new(), None))
        } else {
            self.rw.put(arith::SubI::default(), arith::SubI::state(arith::SubIParts { lhs: a, rhs: b, result }, Vec::new(), None))
        }
    }

    fn mul(&mut self, a: ValueId, b: ValueId) -> ValueId {
        let result = self.ty(a);
        if self.float(a) {
            self.rw.put(arith::MulF::default(), arith::MulF::state(arith::MulFParts { lhs: a, rhs: b, result }, Vec::new(), None))
        } else {
            self.rw.put(arith::MulI::default(), arith::MulI::state(arith::MulIParts { lhs: a, rhs: b, result }, Vec::new(), None))
        }
    }

    fn div(&mut self, a: ValueId, b: ValueId) -> ValueId {
        let result = self.ty(a);
        if self.float(a) {
            self.rw.put(arith::DivF::default(), arith::DivF::state(arith::DivFParts { lhs: a, rhs: b, result }, Vec::new(), None))
        } else {
            self.rw.put(arith::DivSI::default(), arith::DivSI::state(arith::DivSIParts { lhs: a, rhs: b, result }, Vec::new(), None))
        }
    }

    fn and(&mut self, a: ValueId, b: ValueId) -> ValueId {
        let result = self.ty(a);
        self.rw.put(arith::AndI::default(), arith::AndI::state(arith::AndIParts { lhs: a, rhs: b, result }, Vec::new(), None))
    }

    fn shr(&mut self, a: ValueId, b: ValueId) -> ValueId {
        let result = self.ty(a);
        self.rw.put(arith::ShRUI::default(), arith::ShRUI::state(arith::ShRUIParts { lhs: a, rhs: b, result }, Vec::new(), None))
    }

    fn shl(&mut self, a: ValueId, b: ValueId) -> ValueId {
        let result = self.ty(a);
        self.rw.put(arith::ShLI::default(), arith::ShLI::state(arith::ShLIParts { lhs: a, rhs: b, result }, Vec::new(), None))
    }

    fn add(&mut self, a: ValueId, b: ValueId) -> ValueId {
        let result = self.ty(a);
        self.rw.put(arith::AddI::default(), arith::AddI::state(arith::AddIParts { lhs: a, rhs: b, result }, Vec::new(), None))
    }

    fn select(&mut self, c: ValueId, a: ValueId, b: ValueId) -> ValueId {
        let (condition_ty, result) = (self.ty(c), self.ty(a));
        self.rw.put(arith::Select::default(), arith::Select::state(arith::SelectParts { condition: c, true_value: a, false_value: b, condition_ty, result }, Vec::new(), None))
    }

    fn constant(&mut self, value: Attribute<'a>, ty: &Type<'a>) -> ValueId {
        self.rw.put(arith::Constant { value }, arith::Constant::state(arith::ConstantParts { result: ty.clone() }, Vec::new(), None))
    }

    fn int(&mut self, v: i128, ty: &Type<'a>) -> ValueId {
        self.constant(Attribute::integer(v, ty.clone()), ty)
    }

    fn cmpi(&mut self, pred: i64, a: ValueId, b: ValueId) -> ValueId {
        let mut c = arith::CmpI::default();
        // the predicate's enum is not exported: set as the property it reads from
        let _ = mlirformat::Op::set_prop(&mut c, "predicate", Some(Attribute::i64(pred)));
        let ty = self.ty(a);
        self.rw.put(c, arith::CmpI::state(arith::CmpIParts { lhs: a, rhs: b, ty, result: Type::int(1) }, Vec::new(), None))
    }

    fn region(&mut self) -> RegionId {
        self.rw.modify(self.anchor, |s| s.create_region())
    }

    fn block(&mut self, region: RegionId, types: &[Type<'a>]) -> BlockId {
        self.rw.create_block(region, types)
    }

    fn arg(&self, b: BlockId, i: usize) -> ValueId {
        self.rw.ssa().args(b)[i]
    }

    fn ret(&mut self, vals: &[ValueId]) {
        let types = vals.iter().map(|v| self.ty(*v)).collect();
        self.rw.create(func::Return::default(), func::Return::state(func::ReturnParts { operands: vals.to_vec(), types }, Vec::new(), None));
    }

    fn yields(&mut self, vals: &[ValueId]) {
        let results_ty = vals.iter().map(|v| self.ty(*v)).collect();
        self.rw.create(scf::YieldOp::default(), scf::YieldOp::state(scf::YieldOpParts { results: vals.to_vec(), results_ty }, Vec::new(), None));
    }

    fn br(&mut self, dest: BlockId, args: &[ValueId]) {
        let dest_types = args.iter().map(|v| self.ty(*v)).collect();
        self.rw.create(cf::Br::default(), cf::Br::state(cf::BrParts { dest, dest_operands: args.to_vec(), dest_types }, Vec::new(), None));
    }

    fn cond_br(&mut self, c: ValueId, t: BlockId, ta: &[ValueId], f: BlockId, fa: &[ValueId]) {
        let (condition_ty, true_types, false_types) = (self.ty(c), ta.iter().map(|v| self.ty(*v)).collect(), fa.iter().map(|v| self.ty(*v)).collect());
        let parts = cf::CondBrParts { condition: c, true_dest: t, true_dest_operands: ta.to_vec(), false_dest: f, false_dest_operands: fa.to_vec(), condition_ty, true_types, false_types };
        self.rw.create(cf::CondBr::default(), cf::CondBr::state(parts, Vec::new(), None));
    }

    fn at(&mut self, b: BlockId) {
        self.rw.set_end(b);
    }
}

/// A private `linkonce_odr` function `name` of type `ty` first in `module`, its region and entry
/// block made; what builds its body
fn function<'w, 'r, 'a, O: MathFuncsRegistry<'a>>(rw: &'w mut Rewriter<'r, 'a, O>, module: OpId, name: &str, ty: FunctionType<'a>) -> Option<(Fb<'w, 'r, 'a, O>, RegionId, BlockId)> {
    let top = *rw.ssa().regions(module).first().and_then(|r| rw.ssa().blocks(*r).first())?;
    let inputs = ty.inputs.clone();
    let body = rw.modify(module, |s| s.create_region());
    let decl = func::FuncOp { sym_name: String::from(name), function_type: Type::Function(Box::new(ty)), sym_visibility: Some(String::from("private")), ..Default::default() };
    let attrs = vec![NamedAttr { name: Str::Borrowed("llvm.linkage"), value: Some(Attribute::dialect("llvm.linkage", "<linkonce_odr>")) }];
    rw.set_start(top);
    let f = rw.create(decl, func::FuncOp::state(func::FuncOpParts { body, __lifetime: core::marker::PhantomData }, attrs, None));
    let region = *rw.ssa().regions(f).first()?;
    let entry = rw.create_block(region, &inputs);
    rw.set_end(entry);
    Some((Fb { rw, anchor: module }, region, entry))
}

/// `__mlir_math_ipowi_<t>`: integer power by squaring (upstream `createElementIPowIFunc`)
fn ipowi<'a, O: MathFuncsRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, module: OpId, t: Type<'a>) {
    let ft = FunctionType { inputs: vec![t.clone(), t.clone()], results: vec![t.clone()] };
    let Some((mut f, r, entry)) = function(rw, module, &format!("__mlir_math_ipowi_{t}"), ft) else { return };
    let [ret_one, p_non_zero, negative, div_by_zero, b_non_zero, ret_one2, b_not_one, minus_one_base, ret_minus_one, ret_one3, ret_zero] = [(); 11].map(|_| f.block(r, &[]));
    let header = f.block(r, &[t.clone(), t.clone(), t.clone()]);
    let times_base = f.block(r, &[]);
    let next = f.block(r, &[t.clone()]);
    let [ret_result, latch] = [(); 2].map(|_| f.block(r, &[]));
    let (base, power) = (f.arg(entry, 0), f.arg(entry, 1));
    f.at(entry);
    let zero = f.int(0, &t);
    let one = f.int(1, &t);
    let minus_one = f.int(-1, &t);
    let p_is_zero = f.cmpi(EQ, power, zero);
    f.cond_br(p_is_zero, ret_one, &[], p_non_zero, &[]);
    f.at(ret_one);
    f.ret(&[one]);
    f.at(p_non_zero);
    let p_is_neg = f.cmpi(SLE, power, zero);
    f.cond_br(p_is_neg, negative, &[], header, &[one, base, power]);
    f.at(negative);
    let b_is_zero = f.cmpi(EQ, base, zero);
    f.cond_br(b_is_zero, div_by_zero, &[], b_non_zero, &[]);
    f.at(div_by_zero);
    let d = f.div(one, zero);
    f.ret(&[d]);
    f.at(b_non_zero);
    let b_is_one = f.cmpi(EQ, base, one);
    f.cond_br(b_is_one, ret_one2, &[], b_not_one, &[]);
    f.at(ret_one2);
    f.ret(&[one]);
    f.at(b_not_one);
    let b_is_minus_one = f.cmpi(EQ, base, minus_one);
    f.cond_br(b_is_minus_one, minus_one_base, &[], ret_zero, &[]);
    f.at(minus_one_base);
    let a = f.and(power, one);
    let p_is_odd = f.cmpi(NE, a, zero);
    f.cond_br(p_is_odd, ret_minus_one, &[], ret_one3, &[]);
    f.at(ret_minus_one);
    f.ret(&[minus_one]);
    f.at(ret_one3);
    f.ret(&[one]);
    f.at(ret_zero);
    f.ret(&[zero]);
    let (result, base_tmp, power_tmp) = (f.arg(header, 0), f.arg(header, 1), f.arg(header, 2));
    f.at(header);
    let a = f.and(power_tmp, one);
    let odd = f.cmpi(NE, a, zero);
    f.cond_br(odd, times_base, &[], next, &[result]);
    f.at(times_base);
    let m = f.mul(result, base_tmp);
    f.br(next, &[m]);
    let new_result = f.arg(next, 0);
    f.at(next);
    let new_power = f.shr(power_tmp, one);
    let done = f.cmpi(EQ, new_power, zero);
    f.cond_br(done, ret_result, &[], latch, &[]);
    f.at(ret_result);
    f.ret(&[new_result]);
    f.at(latch);
    let sq = f.mul(base_tmp, base_tmp);
    f.br(header, &[new_result, sq, new_power]);
}

/// `__mlir_math_fpowi_<f>_<i>`: float to an integer power by squaring (upstream
/// `createElementFPowIFunc`)
fn fpowi<'a, O: MathFuncsRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, module: OpId, ft: FunctionType<'a>) {
    let (bt, pt) = (ft.inputs[0].clone(), ft.inputs[1].clone());
    let Type::Float(k) = bt else { return };
    let w = width(&pt);
    if w == 0 {
        return;
    }
    let (min, max) = (-(1i128 << (w - 1)), (1i128 << (w - 1)) - 1);
    let Some(one) = ApFloat::from_f64(k, 1.0) else { return };
    let one: Attribute<'a> = Const::scalar(Scalar::Float(one), bt.clone()).into();
    let Some((mut f, r, entry)) = function(rw, module, &format!("__mlir_math_fpowi_{bt}_{pt}"), ft) else { return };
    let [ret_one, p_non_zero] = [(); 2].map(|_| f.block(r, &[]));
    let header = f.block(r, &[bt.clone(), bt.clone(), pt.clone()]);
    let times_base = f.block(r, &[]);
    let next = f.block(r, &[bt.clone()]);
    let latch = f.block(r, &[]);
    let exit = f.block(r, &[bt.clone()]);
    let times_once_more = f.block(r, &[]);
    let adjusted = f.block(r, &[bt.clone()]);
    let reciprocal = f.block(r, &[]);
    let ret = f.block(r, &[bt.clone()]);
    let (base, power) = (f.arg(entry, 0), f.arg(entry, 1));
    f.at(entry);
    let one_b = f.constant(one, &bt);
    let zero_p = f.int(0, &pt);
    let one_p = f.int(1, &pt);
    let min_p = f.int(min, &pt);
    let max_p = f.int(max, &pt);
    let p_is_zero = f.cmpi(EQ, power, zero_p);
    f.cond_br(p_is_zero, ret_one, &[], p_non_zero, &[]);
    f.at(ret_one);
    f.ret(&[one_b]);
    f.at(p_non_zero);
    let p_is_neg = f.cmpi(SLE, power, zero_p);
    let p_is_min = f.cmpi(EQ, power, min_p);
    let neg_p = f.sub(zero_p, power);
    let p_init = f.select(p_is_neg, neg_p, power);
    let p_init = f.select(p_is_min, max_p, p_init);
    f.br(header, &[one_b, base, p_init]);
    let (result, base_tmp, power_tmp) = (f.arg(header, 0), f.arg(header, 1), f.arg(header, 2));
    f.at(header);
    let a = f.and(power_tmp, one_p);
    let odd = f.cmpi(NE, a, zero_p);
    f.cond_br(odd, times_base, &[], next, &[result]);
    f.at(times_base);
    let m = f.mul(result, base_tmp);
    f.br(next, &[m]);
    let new_result = f.arg(next, 0);
    f.at(next);
    let new_power = f.shr(power_tmp, one_p);
    let done = f.cmpi(EQ, new_power, zero_p);
    f.cond_br(done, exit, &[new_result], latch, &[]);
    f.at(latch);
    let sq = f.mul(base_tmp, base_tmp);
    f.br(header, &[new_result, sq, new_power]);
    let rv = f.arg(exit, 0);
    f.at(exit);
    f.cond_br(p_is_min, times_once_more, &[], adjusted, &[rv]);
    f.at(times_once_more);
    let m = f.mul(rv, base);
    f.br(adjusted, &[m]);
    let r2 = f.arg(adjusted, 0);
    f.at(adjusted);
    f.cond_br(p_is_neg, reciprocal, &[], ret, &[r2]);
    f.at(reciprocal);
    let d = f.div(one_b, r2);
    f.br(ret, &[d]);
    let out = f.arg(ret, 0);
    f.at(ret);
    f.ret(&[out]);
}

/// `__mlir_math_ctlz_<t>`: leading zeros counted by a loop of shifts (upstream
/// `createCtlzFunc`)
fn ctlz<'a, O: MathFuncsRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, module: OpId, t: Type<'a>) {
    let w = width(&t);
    let ft = FunctionType { inputs: vec![t.clone()], results: vec![t.clone()] };
    let Some((mut f, _, entry)) = function(rw, module, &format!("__mlir_math_ctlz_{t}"), ft) else { return };
    let arg = f.arg(entry, 0);
    let bw = f.int(i128::from(w), &t);
    let zero = f.int(0, &t);
    let eq = f.cmpi(EQ, arg, zero);
    let (tr, er) = (f.region(), f.region());
    let outer = f.rw.create(scf::If::default(), scf::If::state(scf::IfParts { condition: eq, then_region: tr, else_region: er, condition_ty: Type::int(1), results: vec![t.clone()] }, Vec::new(), None));
    let [tr, er]: [RegionId; 2] = f.rw.ssa().regions(outer).try_into().unwrap_or([tr, er]);
    let tb = f.block(tr, &[]);
    let eb = f.block(er, &[]);
    f.at(tb);
    f.yields(&[bw]);
    f.at(eb);
    let one_i = f.int(1, &Type::Index);
    let one = f.int(1, &t);
    let bw_i = f.int(i128::from(w), &Type::Index);
    let n = f.int(0, &t);
    let lr = f.region();
    let parts = scf::ForParts { lower_bound: one_i, upper_bound: bw_i, step: one_i, init_args: vec![arg, n], region: lr, lower_bound_ty: Type::Index, results: vec![t.clone(), t.clone()] };
    let lp = f.rw.create(scf::For::default(), scf::For::state(parts, Vec::new(), None));
    let lr = f.rw.ssa().regions(lp).first().copied().unwrap_or(lr);
    let lb = f.block(lr, &[Type::Index, t.clone(), t.clone()]);
    f.at(lb);
    let (ai, ni) = (f.arg(lb, 1), f.arg(lb, 2));
    let neg = f.cmpi(SLT, ai, zero);
    let (itr, ier) = (f.region(), f.region());
    let inner = f.rw.create(scf::If::default(), scf::If::state(scf::IfParts { condition: neg, then_region: itr, else_region: ier, condition_ty: Type::int(1), results: vec![t.clone(), t.clone()] }, Vec::new(), None));
    let [itr, ier]: [RegionId; 2] = f.rw.ssa().regions(inner).try_into().unwrap_or([itr, ier]);
    let itb = f.block(itr, &[]);
    let ieb = f.block(ier, &[]);
    f.at(itb);
    f.yields(&[ai, ni]);
    f.at(ieb);
    let nn = f.add(ni, one);
    let an = f.shl(ai, one);
    f.yields(&[an, nn]);
    f.at(lb);
    let rs: Vec<ValueId> = f.rw.ssa().results(inner).to_vec();
    f.yields(&rs);
    f.at(eb);
    let r1 = f.rw.ssa().result(lp, 1);
    f.yields(&[r1]);
    f.at(entry);
    let r = f.rw.ssa().result(outer, 0);
    f.ret(&[r]);
}

/// What the pass converts of `op`, by the key of the function it calls; `None`: not one of them
fn key<'a, O: MathFuncsRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId, min_width: u32, convert_ctlz: bool) -> Option<String> {
    let int_result = || matches!(ssa.value_type(ssa.result(op, 0)).element_type(), Type::Integer { .. });
    if ssa.is::<math::CountLeadingZerosOp<'a>>(op) && convert_ctlz && int_result() {
        return Some(format!("__mlir_math_ctlz_{}", elem(ssa.value_type(ssa.result(op, 0)))));
    }
    if ssa.is::<math::IPowIOp<'a>>(op) && int_result() {
        return Some(format!("__mlir_math_ipowi_{}", elem(ssa.value_type(ssa.result(op, 0)))));
    }
    if ssa.is::<math::FPowIOp<'a>>(op) {
        let e = elem(ssa.value_type(ssa.operand(op, 1)));
        if matches!(e, Type::Integer { .. }) && width(&e) >= min_width {
            return Some(format!("__mlir_math_fpowi_{}_{e}", elem(ssa.value_type(ssa.operand(op, 0)))));
        }
    }
    None
}

/// The function the call of `name` from `op` calls, if its symbol table has it: its result types
fn callee<'a, O: MathFuncsRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId, name: &str) -> Option<Vec<Type<'a>>> {
    let mut t = ssa.parent_op(op);
    while let Some(o) = t {
        if ssa.spec(o).traits.set.symbol_table {
            let r = *ssa.regions(o).first()?;
            let b = *ssa.blocks(r).first()?;
            let f = ssa.block_ops(b).find(|x| ssa.get::<func::FuncOp<'a>>(*x).is_some_and(|f| f.sym_name == name))?;
            let Type::Function(ft) = &ssa.get::<func::FuncOp<'a>>(f)?.function_type else { return None };
            return Some(ft.results.clone());
        }
        t = ssa.parent_op(o);
    }
    None
}

/// A copy of `op` before it of the operands `operands` and the result type `ty`
fn remake<'a, O: MathFuncsRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId, operands: &[ValueId], ty: &Type<'a>) -> ValueId {
    let mut map = Mapping::default();
    let old: Vec<ValueId> = rw.ssa().operands(op).to_vec();
    for (o, n) in old.iter().zip(operands) {
        map.map_value(*o, *n);
    }
    let made = rw.clone_op(op, &mut map);
    let v = rw.ssa().result(made, 0);
    let ty = ty.clone();
    rw.modify(made, |s| s.set_value_type(v, ty));
    v
}

/// The vector op `op` one scalar op per element, put back together
fn scalarize<'a, O: MathFuncsRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId) {
    let vt = rw.ssa().value_type(rw.ssa().result(op, 0)).clone();
    let et = elem(&vt);
    let shape = vt.dims().unwrap_or_default();
    let zero = match &et {
        Type::Float(k) => ApFloat::from_f64(*k, 0.0).map(Scalar::Float),
        _ => Some(Scalar::Int(ApInt::new(width(&et), 0))),
    };
    let Some(zero) = zero else { return };
    rw.set_before(op);
    let mut result = rw.put(arith::Constant { value: Const::splat(zero, vt.clone()).into() }, arith::Constant::state(arith::ConstantParts { result: vt.clone() }, Vec::new(), None));
    let n: i64 = shape.iter().product();
    let inputs: Vec<ValueId> = rw.ssa().operands(op).to_vec();
    for lin in 0..n {
        let mut pos = vec![0i64; shape.len()];
        let mut rest = lin;
        for d in (0..shape.len()).rev() {
            pos[d] = rest % shape[d];
            rest /= shape[d];
        }
        let scalars: Vec<ValueId> = inputs
            .iter()
            .map(|v| {
                let source_ty = rw.ssa().value_type(*v).clone();
                let parts = vector::ExtractOpParts { source: *v, dynamic_position: Vec::new(), result: elem(&source_ty), source_ty, dynamic_position_ty: Type::Index };
                rw.put(vector::ExtractOp { static_position: Attribute::dense_i64(&pos) }, vector::ExtractOp::state(parts, Vec::new(), None))
            })
            .collect();
        let s = remake(rw, op, &scalars, &et);
        let parts = vector::InsertOpParts { value_to_store: s, dest: result, dynamic_position: Vec::new(), value_to_store_ty: et.clone(), dynamic_position_ty: Type::Index, result: vt.clone() };
        result = rw.put(vector::InsertOp { static_position: Attribute::dense_i64(&pos) }, vector::InsertOp::state(parts, Vec::new(), None));
    }
    rw.replace_op(op, &[result]);
}

/// `convert-math-to-funcs`, on a `builtin.module`: options `min-width-of-fpowi-exponent` (1)
/// and `convert-ctlz`
pub struct ConvertMathToFuncs;

impl<'a, O: MathFuncsRegistry<'a>, X: Executor + Sync> Pass<'a, O, X> for ConvertMathToFuncs {
    const NAME: &'static str = "convert-math-to-funcs";
    const ANCHOR: Option<&'static str> = Some("builtin.module");
    const OPTIONS: &'static [&'static str] = &["min-width-of-fpowi-exponent", "convert-ctlz"];

    fn run(ssa: &mut SSA<'a, O>, module: OpId, options: &Options<'_>, _: &X) -> Result<(), mlircontext::Error> {
        let min_width: u32 = match options.get("min-width-of-fpowi-exponent") {
            None => 1,
            Some(s) => s.parse().map_err(|_| mlircontext::Error(format!("invalid min-width-of-fpowi-exponent: {s}")))?,
        };
        let convert_ctlz = matches!(options.get("convert-ctlz"), Some("" | "true" | "1"));
        // the functions, one per element type, first in the module
        let mut made: Vec<String> = Vec::new();
        let ops = ssa.postorder(module);
        let mut rw = Rewriter::new(ssa);
        for o in ops {
            let Some(k) = key(rw.ssa(), o, min_width, convert_ctlz) else { continue };
            if made.contains(&k) {
                continue;
            }
            made.push(k);
            let b = rw.ssa();
            if b.is::<math::CountLeadingZerosOp<'a>>(o) {
                let t = elem(b.value_type(b.result(o, 0)));
                ctlz(&mut rw, module, t);
            } else if b.is::<math::IPowIOp<'a>>(o) {
                let t = elem(b.value_type(b.result(o, 0)));
                ipowi(&mut rw, module, t);
            } else {
                let ft = FunctionType { inputs: b.operands(o).iter().map(|v| elem(b.value_type(*v))).collect(), results: vec![elem(b.value_type(b.result(o, 0)))] };
                fpowi(&mut rw, module, ft);
            }
        }
        // the ops: vectors unrolled, scalars calls, until none is left that can go
        loop {
            let todo: Vec<(OpId, String)> = rw.ssa().postorder(module).into_iter().filter_map(|o| key(rw.ssa(), o, min_width, convert_ctlz).map(|k| (o, k))).collect();
            let mut changed = false;
            for (op, name) in todo {
                if !rw.ssa().contains(op) {
                    continue;
                }
                let vector = matches!(rw.ssa().value_type(rw.ssa().result(op, 0)), Type::Shaped(s) if s.kind == ShapedKind::Vector);
                if vector {
                    scalarize(&mut rw, op);
                    changed = true;
                    continue;
                }
                let Some(results) = callee(rw.ssa(), op, &name) else { continue };
                let operands: Vec<ValueId> = rw.ssa().operands(op).to_vec();
                let arg_types = operands.iter().map(|v| rw.ssa().value_type(*v).clone()).collect();
                let callee = Attribute::SymbolRef(vec![name.into()]);
                rw.replace_with(op, func::Call { callee, ..Default::default() }, func::Call::state(func::CallParts { operands, arg_types, results }, Vec::new(), None));
                changed = true;
            }
            if !changed {
                break;
            }
        }
        match rw.ssa().postorder(module).into_iter().find(|o| key(rw.ssa(), *o, min_width, convert_ctlz).is_some()) {
            Some(op) => Err(mlircontext::Error(format!("failed to legalize operation '{}'", rw.ssa().name(op)))),
            None => Ok(()),
        }
    }
}
