use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use alloc::boxed::Box;
use mlirformat::math;
use mlirformat::{cf, scf, scf_hand};

use mlirformat::{arith, Attribute, FunctionType, Type};
use crate::{blocks, patterns};

use crate::{BlockId, Body, ConversionRewriter, OpId, RegionId, ValueId};
use mlirformat::{ApFloat, Const, Scalar};
use mlirformat::{func, vector};

type Cr<'r, 'a, 'p> = ConversionRewriter<'r, 'a, 'p>;

const EQ: i64 = 0;
const NE: i64 = 1;
const SLE: i64 = 3;

struct Fb<'b, 'a> {
    b: &'b mut Body<'a>,
    region: RegionId,
    at: BlockId,
}

impl<'a> Fb<'_, 'a> {
    /// `op` put at the insertion point
    fn place(&mut self, op: impl mlirformat::Op<'a>) -> OpId {
        let o = self.b.emit(op);
        self.b.insert(o, self.at, None);
        o
    }

    /// `op` put at the insertion point; its result
    fn put(&mut self, op: impl mlirformat::Op<'a>) -> ValueId {
        let o = self.place(op);
        self.b[o].results[0]
    }

    fn float(&self, a: ValueId) -> bool {
        matches!(self.b[a].ty, Type::Float(_))
    }

    fn sub(&mut self, a: ValueId, b: ValueId) -> ValueId {
        let t = self.b[a].ty.clone();
        if self.float(a) { self.put(arith::SubF::new(a, b, None, None, t)) } else { self.put(arith::SubI::new(a, b, None, t)) }
    }

    fn mul(&mut self, a: ValueId, b: ValueId) -> ValueId {
        let t = self.b[a].ty.clone();
        if self.float(a) { self.put(arith::MulF::new(a, b, None, None, t)) } else { self.put(arith::MulI::new(a, b, None, t)) }
    }

    fn div(&mut self, a: ValueId, b: ValueId) -> ValueId {
        let t = self.b[a].ty.clone();
        if self.float(a) { self.put(arith::DivF::new(a, b, None, None, t)) } else { self.put(arith::DivSI::new(a, b, false, t)) }
    }

    fn and(&mut self, a: ValueId, b: ValueId) -> ValueId {
        let t = self.b[a].ty.clone();
        self.put(arith::AndI::new(a, b, t))
    }

    fn shr(&mut self, a: ValueId, b: ValueId) -> ValueId {
        let t = self.b[a].ty.clone();
        self.put(arith::ShRUI::new(a, b, false, t))
    }

    fn select(&mut self, c: ValueId, a: ValueId, b: ValueId) -> ValueId {
        let (ct, ty) = (self.b[c].ty.clone(), self.b[a].ty.clone());
        self.put(arith::Select::new(c, a, b, ct, ty))
    }

    fn constant(&mut self, value: Attribute<'a>, ty: &Type<'a>) -> ValueId {
        self.put(arith::Constant::new(value, ty.clone()))
    }

    fn int(&mut self, v: i128, ty: &Type<'a>) -> ValueId {
        self.put(arith::Constant::new(Attribute::integer(v, ty.clone()), ty.clone()))
    }

    fn cmpi(&mut self, pred: i64, a: ValueId, b: ValueId) -> ValueId {
        let t = self.b[a].ty.clone();
        self.put(arith::CmpI::new(arith::CmpIPredicate::try_from(pred).expect("a cmpi predicate"), a, b, t, Type::int(1)))
    }

    fn yields(&mut self, vals: &[ValueId]) {
        let t = self.b.types(vals);
        self.place(scf::YieldOp::new(vals.to_vec(), t));
    }

    fn block(&mut self, types: &[Type<'a>]) -> BlockId {
        let args: Vec<_> = types.iter().map(|t| (t.clone(), None)).collect();
        self.at = self.b.add_block(self.region, &args);
        self.at
    }

    fn arg(&self, b: BlockId, i: usize) -> ValueId {
        self.b[b].args[i]
    }

    fn ret(&mut self, vals: &[ValueId]) {
        let t = self.b.types(vals);
        self.place(func::Return::new(vals.to_vec(), t));
    }

    fn br(&mut self, dest: BlockId, args: &[ValueId]) {
        let t = self.b.types(args);
        self.place(cf::Br::new(dest, args.to_vec(), t));
    }

    fn cond_br(&mut self, c: ValueId, t: BlockId, ta: &[ValueId], f: BlockId, fa: &[ValueId]) {
        let (ct, tt, ft) = (self.b[c].ty.clone(), self.b.types(ta), self.b.types(fa));
        self.place(cf::CondBr::new(c, None, t, ta.to_vec(), f, fa.to_vec(), ct, tt, ft));
    }

    fn at_end(&mut self, block: BlockId, f: impl FnOnce(&mut Self)) {
        let saved = self.at;
        self.at = block;
        f(self);
        self.at = saved;
    }
}

pub struct MathToFuncs;

impl MathToFuncs {
    pub(crate) fn elem<'a>(t: &Type<'a>) -> Type<'a> {
        t.element_type().clone()
    }

    pub(crate) fn width(t: &Type<'_>) -> u32 {
        t.bit_width().unwrap_or(0)
    }

    fn function<'b, 'a>(b: &'b mut Body<'a>, module: OpId, name: &str, ty: FunctionType<'a>) -> Fb<'b, 'a> {
        let inputs = ty.inputs.clone();
        let body = b.new_region();
        let f = b.emit(func::FuncOp::new(String::from(name), Type::Function(alloc::boxed::Box::new(ty)), Some(String::from("private")), None, None, false, body));
        b[f].set("llvm.linkage", Attribute::dialect("llvm.linkage", "<linkonce_odr>"));
        let top = b[b[module].regions()[0]].blocks[0];
        b.insert(f, top, None);
        let region = b.add_region(f);
        let args: Vec<_> = inputs.into_iter().map(|t| (t, None)).collect();
        let at = b.add_block(region, &args);
        Fb { b, region, at }
    }

    pub(crate) fn ipowi<'a>(b: &mut Body<'a>, module: OpId, t: Type<'a>) {
        let mut f = Self::function(b, module, &format!("__mlir_math_ipowi_{t}"), FunctionType { inputs: vec![t.clone(), t.clone()], results: vec![t.clone()] });
        blocks!(f;
            entry(base: t.clone(), power: t.clone()) {
                let zero = f.int(0, &t);
                let one = f.int(1, &t);
                let minus_one = f.int(-1, &t);
                let p_is_zero = f.cmpi(EQ, power, zero);
                f.cond_br(p_is_zero, ret_one, &[], p_non_zero, &[]);
            }
            ret_one {
                f.ret(&[one]);
            }
            p_non_zero {
                let p_is_neg = f.cmpi(SLE, power, zero);
                f.cond_br(p_is_neg, negative, &[], header, &[one, base, power]);
            }
            negative {
                let b_is_zero = f.cmpi(EQ, base, zero);
                f.cond_br(b_is_zero, div_by_zero, &[], b_non_zero, &[]);
            }
            div_by_zero {
                f.ret(&[one / zero]);
            }
            b_non_zero {
                let b_is_one = f.cmpi(EQ, base, one);
                f.cond_br(b_is_one, ret_one2, &[], b_not_one, &[]);
            }
            ret_one2 {
                f.ret(&[one]);
            }
            b_not_one {
                let b_is_minus_one = f.cmpi(EQ, base, minus_one);
                f.cond_br(b_is_minus_one, minus_one_base, &[], ret_zero, &[]);
            }
            minus_one_base {
                let p_is_odd = f.cmpi(NE, power & one, zero);
                f.cond_br(p_is_odd, ret_minus_one, &[], ret_one3, &[]);
            }
            ret_minus_one {
                f.ret(&[minus_one]);
            }
            ret_one3 {
                f.ret(&[one]);
            }
            ret_zero {
                f.ret(&[zero]);
            }
            header(result: t.clone(), base_tmp: t.clone(), power_tmp: t.clone()) {
                let odd = f.cmpi(NE, power_tmp & one, zero);
                f.cond_br(odd, times_base, &[], next, &[result]);
            }
            times_base {
                f.br(next, &[result * base_tmp]);
            }
            next(new_result: t.clone()) {
                let new_power = power_tmp >> one;
                let done = f.cmpi(EQ, new_power, zero);
                f.cond_br(done, ret_result, &[], latch, &[]);
            }
            ret_result {
                f.ret(&[new_result]);
            }
            latch {
                f.br(header, &[new_result, base_tmp * base_tmp, new_power]);
            }
        );
    }

    pub(crate) fn fpowi<'a>(b: &mut Body<'a>, module: OpId, ft: FunctionType<'a>) {
        let (bt, pt) = (ft.inputs[0].clone(), ft.inputs[1].clone());
        let Type::Float(k) = bt else { return };
        let w = Self::width(&pt);
        let (min, max) = (-(1i128 << (w - 1)), (1i128 << (w - 1)) - 1);
        let one: Attribute = Const::scalar(Scalar::Float(ApFloat::from_f64(k, 1.0).expect("a float")), bt.clone()).into();
        let mut f = Self::function(b, module, &format!("__mlir_math_fpowi_{bt}_{pt}"), ft);
        blocks!(f;
            entry(base: bt.clone(), power: pt.clone()) {
                let one_b = f.constant(one, &bt);
                let zero_p = f.int(0, &pt);
                let one_p = f.int(1, &pt);
                let min_p = f.int(min, &pt);
                let max_p = f.int(max, &pt);
                let p_is_zero = f.cmpi(EQ, power, zero_p);
                f.cond_br(p_is_zero, ret_one, &[], p_non_zero, &[]);
            }
            ret_one {
                f.ret(&[one_b]);
            }
            p_non_zero {
                let p_is_neg = f.cmpi(SLE, power, zero_p);
                let p_is_min = f.cmpi(EQ, power, min_p);
                let neg_p = zero_p - power;
                let p_init = f.select(p_is_neg, neg_p, power);
                let p_init = f.select(p_is_min, max_p, p_init);
                f.br(header, &[one_b, base, p_init]);
            }
            header(result: bt.clone(), base_tmp: bt.clone(), power_tmp: pt.clone()) {
                let odd = f.cmpi(NE, power_tmp & one_p, zero_p);
                f.cond_br(odd, times_base, &[], next, &[result]);
            }
            times_base {
                f.br(next, &[result * base_tmp]);
            }
            next(new_result: bt.clone()) {
                let new_power = power_tmp >> one_p;
                let done = f.cmpi(EQ, new_power, zero_p);
                f.cond_br(done, exit, &[new_result], latch, &[]);
            }
            latch {
                f.br(header, &[new_result, base_tmp * base_tmp, new_power]);
            }
            exit(r: bt.clone()) {
                f.cond_br(p_is_min, times_once_more, &[], adjusted, &[r]);
            }
            times_once_more {
                f.br(adjusted, &[r * base]);
            }
            adjusted(r2: bt.clone()) {
                f.cond_br(p_is_neg, reciprocal, &[], ret, &[r2]);
            }
            reciprocal {
                f.br(ret, &[one_b / r2]);
            }
            ret(rv: bt.clone()) {
                f.ret(&[rv]);
            }
        );
    }

    pub(crate) fn ctlz<'a>(b: &mut Body<'a>, module: OpId, t: Type<'a>) {
        let w = Self::width(&t);
        let mut f = Self::function(b, module, &format!("__mlir_math_ctlz_{t}"), FunctionType { inputs: vec![t.clone()], results: vec![t.clone()] });
        let entry = f.at;
        let arg = f.arg(entry, 0);
        let bw = f.int(i128::from(w), &t);
        let zero = f.int(0, &t);
        let eq = f.cmpi(0, arg, zero);
        let [tr, er] = [0, 1].map(|_| f.b.new_region());
        let i = f.place(scf_hand::If::new(eq, tr, er, Type::int(1), vec![t.clone()]));
        let [tr, er] = [0, 1].map(|_| f.b.add_region(i));
        let tb = f.b.add_block(tr, &[]);
        let eb = f.b.add_block(er, &[]);
        f.at_end(tb, |f| f.yields(&[bw]));
        f.at = eb;
        let one_i = f.int(1, &Type::Index);
        let one = f.int(1, &t);
        let bw_i = f.int(i128::from(w), &Type::Index);
        let n = f.int(0, &t);
        let lr = f.b.new_region();
        let lp = f.place(scf_hand::For::new(one_i, bw_i, one_i, vec![arg, n], false, lr, Type::Index, vec![t.clone(), t.clone()]));
        let lr = f.b.add_region(lp);
        let lb = f.b.add_block(lr, &[(Type::Index, None), (t.clone(), None), (t.clone(), None)]);
        f.at_end(lb, |f| {
            let (ai, ni) = (f.arg(lb, 1), f.arg(lb, 2));
            let neg = f.cmpi(2, ai, zero);
            let [tr, er] = [0, 1].map(|_| f.b.new_region());
            let inner = f.place(scf_hand::If::new(neg, tr, er, Type::int(1), vec![t.clone(), t.clone()]));
            let [tr, er] = [0, 1].map(|_| f.b.add_region(inner));
            let tb = f.b.add_block(tr, &[]);
            let eb = f.b.add_block(er, &[]);
            f.at_end(tb, |f| f.yields(&[ai, ni]));
            f.at_end(eb, |f| {
                let nn = f.put(arith::AddI::new(ni, one, None, t.clone()));
                let an = f.put(arith::ShLI::new(ai, one, None, t.clone()));
                f.yields(&[an, nn]);
            });
            let rs = f.b[inner].results.clone();
            f.yields(&rs);
        });
        let r1 = f.b[lp].results[1];
        f.yields(&[r1]);
        f.at = entry;
        let r = f.b[i].results[0];
        f.ret(&[r]);
    }

    fn callee<'a>(cr: &Cr<'_, 'a, '_>, op: OpId, name: &str) -> Option<(OpId, Vec<Type<'a>>)> {
        let b = &*cr.rw.body;
        let mut t = b.parent_op(op);
        while let Some(o) = t {
            if b.is_symbol_table(o) {
                let f = b.lookup(o, name)?;
                let Some(Attribute::Type(Type::Function(ft))) = b[f].get("function_type") else { return None };
                return Some((f, ft.results.clone()));
            }
            t = b.parent_op(o);
        }
        None
    }

    fn call(cr: &mut Cr<'_, '_, '_>, op: OpId, name: &str) -> bool {
        let Some((_, results)) = Self::callee(cr, op, name) else { return false };
        let ops = cr.rw.body[op].operands();
        { let o_: &[ValueId] = &ops; cr.replace_by(op, func::Call::new(Attribute::SymbolRef(vec![String::from(name).into()]), o_[0..].to_vec(), None, None, false, cr.rw.body.types(&o_[0..]), (results).to_vec())) };
        true
    }

    fn is_vector(cr: &Cr<'_, '_, '_>, op: OpId) -> bool {
        let r = cr.rw.body[op].results[0];
        matches!(&cr.rw.body[r].ty, Type::Shaped(s) if s.kind == mlirformat::ShapedKind::Vector)
    }
}

#[patterns(convert_ctlz: bool)]
impl MathToFuncs {
    #[convert(math::IPowIOp)]
    fn scalarize_ipowi<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], _: math::IPowIOp<'a>) -> bool {
        Self::scalarize(cr, op, &|_, o, et| Box::new(math::IPowIOp::new(o[0], o[1], et)))
    }

    #[convert(math::FPowIOp)]
    fn scalarize_fpowi<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], p: math::FPowIOp<'a>) -> bool {
        Self::scalarize(cr, op, &|b, o, et| Box::new(math::FPowIOp::new(o[0], o[1], p.fastmath.clone(), et, b[o[1]].ty.clone())))
    }

    #[convert(math::CountLeadingZerosOp)]
    fn scalarize_ctlz<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], _: math::CountLeadingZerosOp<'a>) -> bool {
        Self::scalarize(cr, op, &|_, o, et| Box::new(math::CountLeadingZerosOp::new(o[0], et)))
    }

    /// The vector op `op` made one element at a time by the scalar op `make` gives
    #[allow(clippy::type_complexity, reason = "a builder of the scalar op")]
    fn scalarize<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, make: &dyn Fn(&Body<'a>, &[ValueId], Type<'a>) -> Box<dyn mlirformat::Op<'a> + 'a>) -> bool {
        if !Self::is_vector(cr, op) {
            return false;
        }
        let vt = cr.rw.body[cr.rw.body[op].results[0]].ty.clone();
        let et = Self::elem(&vt);
        let shape = vt.dims().unwrap_or_default();
        let zero: Attribute = match &et {
            Type::Float(k) => Const::splat(Scalar::Float(ApFloat::from_f64(*k, 0.0).expect("a float")), vt.clone()).into(),
            _ => Const::splat(Scalar::Int(mlirformat::ApInt::new(Self::width(&et), 0)), vt.clone()).into(),
        };
        let mut result = cr.emit(arith::Constant::new(zero, vt.clone()));
        let n: i64 = shape.iter().product();
        let inputs = cr.rw.body[op].operands();
        for lin in 0..n {
            let mut pos = vec![0i64; shape.len()];
            let mut rest = lin;
            for d in (0..shape.len()).rev() {
                pos[d] = rest % shape[d];
                rest /= shape[d];
            }
            let ops: Vec<ValueId> = inputs
                .iter()
                .map(|v| {
                    let ty = Self::elem(&cr.rw.body[*v].ty);
                    cr.emit(vector::ExtractOp::new(*v, alloc::vec![], Attribute::dense_i64(&pos), cr.ty(*v), Type::Index, ty))
                })
                .collect();
            let scalar = make(cr.rw.body, &ops, et.clone());
            let s = cr.rw.emit_box(scalar);
            let s = cr.rw.body[s].results[0];
            result = cr.emit(vector::InsertOp::new(s, result, alloc::vec![], Attribute::dense_i64(&pos), cr.ty(s), Type::Index, vt.clone()));
        }
        cr.replace_values(op, &[result]);
        true
    }

    #[convert(math::IPowIOp)]
    fn ipowi_call<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], _: math::IPowIOp<'a>) -> bool {
        let t = cr.rw.body[cr.rw.body[op].operands()[0]].ty.clone();
        if !matches!(t, Type::Integer { .. }) {
            return false;
        }
        Self::call(cr, op, &format!("__mlir_math_ipowi_{t}"))
    }

    #[convert(math::FPowIOp)]
    fn fpowi_call<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], _: math::FPowIOp<'a>) -> bool {
        if Self::is_vector(cr, op) {
            return false;
        }
        let b = &*cr.rw.body;
        let (bt, pt) = (b[b[op].operands()[0]].ty.clone(), b[b[op].operands()[1]].ty.clone());
        Self::call(cr, op, &format!("__mlir_math_fpowi_{bt}_{pt}"))
    }

    #[convert(math::CountLeadingZerosOp, when = convert_ctlz)]
    fn ctlz_call<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], _: math::CountLeadingZerosOp<'a>) -> bool {
        if Self::is_vector(cr, op) {
            return false;
        }
        let t = Self::elem(&cr.rw.body[cr.rw.body[op].results[0]].ty);
        Self::call(cr, op, &format!("__mlir_math_ctlz_{t}"))
    }
}
