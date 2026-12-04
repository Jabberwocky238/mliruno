use alloc::vec::Vec;
use mlirformat::complex;

use crate::patterns;
use mlirformat::Type;

use crate::{BoxedOp, ComplexBitOp, ComplexCx as Cx, ComplexFlavor, ComplexFloatOp, Fmf, ConversionRewriter, OpId, ValueId};
use alloc::boxed::Box;
use mlirformat::arith::CmpFPredicate;
use mlirformat::{llvm, Attribute};

/// complex-to-llvm builds llvm's arithmetic.
const LLVM: ComplexFlavor = ComplexFlavor { float: llvm_float, constant: llvm_constant, cmp: llvm_cmp, bit: llvm_bit, select: llvm_select };

fn llvm_float<'a>(k: ComplexFloatOp, a: &[ValueId], fmf: Fmf, ty: Type<'a>) -> BoxedOp<'a> {
    let f = Some(crate::llvm_fastmath(Some(&fmf.attr())));
    match k {
        ComplexFloatOp::Add => Box::new(llvm::FAddOp { lhs: a[0], rhs: a[1], fastmath_flags: f, res: ty, ..Default::default() }),
        ComplexFloatOp::Sub => Box::new(llvm::FSubOp { lhs: a[0], rhs: a[1], fastmath_flags: f, res: ty, ..Default::default() }),
        ComplexFloatOp::Mul => Box::new(llvm::FMulOp { lhs: a[0], rhs: a[1], fastmath_flags: f, res: ty, ..Default::default() }),
        ComplexFloatOp::Div => Box::new(llvm::FDivOp { lhs: a[0], rhs: a[1], fastmath_flags: f, res: ty, ..Default::default() }),
        ComplexFloatOp::Neg => Box::new(llvm::FNegOp { operand: a[0], fastmath_flags: f, res: ty, ..Default::default() }),
        ComplexFloatOp::Abs => Box::new(llvm::FAbsOp { in_: a[0], fastmath_flags: f, res: ty, ..Default::default() }),
        ComplexFloatOp::CopySign => Box::new(llvm::CopySignOp { a: a[0], b: a[1], fastmath_flags: f, res: ty, ..Default::default() }),
        ComplexFloatOp::Sqrt => Box::new(llvm::SqrtOp { in_: a[0], fastmath_flags: f, res: ty, ..Default::default() }),
        ComplexFloatOp::Fma => Box::new(llvm::FMAOp { a: a[0], b: a[1], c: a[2], fastmath_flags: f, res: ty, ..Default::default() }),
        _ => (ComplexFlavor::ARITH.float)(k, a, fmf, ty),
    }
}

fn llvm_constant<'a>(value: Attribute<'a>, ty: Type<'a>) -> BoxedOp<'a> {
    Box::new(llvm::ConstantOp { value, res: ty, ..Default::default() })
}

fn llvm_cmp<'a>(p: CmpFPredicate, a: ValueId, b: ValueId, fmf: Fmf, ty: Type<'a>) -> BoxedOp<'a> {
    let p = llvm::FCmpPredicate::try_from(p as i64).expect("the same cases");
    Box::new(llvm::FCmpOp { lhs: a, rhs: b, predicate: p, fastmath_flags: Some(crate::llvm_fastmath(Some(&fmf.attr()))), lhs_ty: ty, res: Type::I1, ..Default::default() })
}

fn llvm_bit<'a>(k: ComplexBitOp, a: ValueId, b: ValueId, ty: Type<'a>) -> BoxedOp<'a> {
    match k {
        ComplexBitOp::And => Box::new(llvm::AndOp { lhs: a, rhs: b, res: ty, ..Default::default() }),
        ComplexBitOp::Or => Box::new(llvm::OrOp { lhs: a, rhs: b, res: ty, ..Default::default() }),
        ComplexBitOp::Xor => Box::new(llvm::XOrOp { lhs: a, rhs: b, res: ty, ..Default::default() }),
    }
}

fn llvm_select<'a>(c: ValueId, a: ValueId, b: ValueId, ty: Type<'a>) -> BoxedOp<'a> {
    Box::new(llvm::SelectOp { condition: c, true_value: a, false_value: b, condition_ty: Type::I1, res: ty, ..Default::default() })
}

type Cr<'r, 'a, 'p> = ConversionRewriter<'r, 'a, 'p>;

/// The complex binary ops lowered component-wise
#[derive(Clone, Copy)]
enum Bin {
    Add,
    Sub,
    Mul,
}

pub struct ComplexToLlvm;

#[patterns(converter, improved: bool)]
impl ComplexToLlvm {
    fn begin<'c, 'r, 'a, 'p>(cr: &'c mut Cr<'r, 'a, 'p>, op: OpId) -> Option<(Cx<'c, 'r, 'a, 'p>, Type<'a>)> {
        let ct = cr.rw.body[cr.rw.body[op].results[0]].ty.clone();
        let st = cr.type_converter()?.convert(&ct)?;
        let mut b = Cx::new(cr, ct);
        b.flavor = LLVM;
        Some((b, st))
    }

    fn unpack(b: &mut Cx<'_, '_, '_, '_>, o: &[Vec<ValueId>]) -> (ValueId, ValueId, ValueId, ValueId) {
        let lr = b.field(o[0][0], 0);
        let li = b.field(o[0][0], 1);
        let rr = b.field(o[1][0], 0);
        let ri = b.field(o[1][0], 1);
        (lr, li, rr, ri)
    }

    #[convert(complex::AbsOp)]
    fn abs<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, o: &[Vec<ValueId>], abs: complex::AbsOp<'a>) -> bool {
        let fmf = Fmf::from(abs.fastmath.as_ref());
        let ct = cr.rw.body[cr.rw.body[op].operands()[0]].ty.clone();
        let mut b = Cx::new(cr, ct);
        b.flavor = LLVM;
        let re = b.field(o[0][0], 0);
        let im = b.field(o[0][0], 1);
        let rr = b.mul(re, re, fmf);
        let ii = b.mul(im, im, fmf);
        let n = b.add(rr, ii, fmf);
        let ty = b.et.clone();
        cr.replace_by(op, llvm::SqrtOp { in_: n, res: ty, ..Default::default() });
        true
    }

    #[convert(complex::ConstantOp)]
    fn constant<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], c: complex::ConstantOp<'a>) -> bool {
        let Some(st) = cr.type_converter().and_then(|tc| tc.convert(&c.complex)) else { return false };
        cr.replace_by(op, llvm::ConstantOp { value: c.value, res: st, ..Default::default() });
        true
    }

    #[convert(complex::CreateOp)]
    fn create<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, o: &[Vec<ValueId>], _: complex::CreateOp<'a>) -> bool {
        let Some((mut b, st)) = Self::begin(cr, op) else { return false };
        let v = b.pack(st, o[0][0], o[1][0]);
        cr.replace_values(op, &[v]);
        true
    }

    #[convert(complex::ReOp)]
    fn re<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, o: &[Vec<ValueId>], _: complex::ReOp<'a>) -> bool {
        Self::part(cr, op, o, 0)
    }

    #[convert(complex::ImOp)]
    fn im<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, o: &[Vec<ValueId>], _: complex::ImOp<'a>) -> bool {
        Self::part(cr, op, o, 1)
    }

    fn part(cr: &mut Cr<'_, '_, '_>, op: OpId, o: &[Vec<ValueId>], i: i64) -> bool {
        let ct = cr.rw.body[cr.rw.body[op].operands()[0]].ty.clone();
        let mut b = Cx::new(cr, ct);
        let v = b.field(o[0][0], i);
        cr.replace_values(op, &[v]);
        true
    }

    #[convert(complex::AddOp)]
    fn add<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, o: &[Vec<ValueId>], add: complex::AddOp<'a>) -> bool {
        Self::arith(cr, op, o, Bin::Add, Fmf::from(add.fastmath.as_ref()))
    }

    #[convert(complex::SubOp)]
    fn sub<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, o: &[Vec<ValueId>], sub: complex::SubOp<'a>) -> bool {
        Self::arith(cr, op, o, Bin::Sub, Fmf::from(sub.fastmath.as_ref()))
    }

    #[convert(complex::MulOp)]
    fn mul<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, o: &[Vec<ValueId>], mul: complex::MulOp<'a>) -> bool {
        Self::arith(cr, op, o, Bin::Mul, Fmf::from(mul.fastmath.as_ref()))
    }

    fn arith(cr: &mut Cr<'_, '_, '_>, op: OpId, o: &[Vec<ValueId>], bin: Bin, fmf: Fmf) -> bool {
        let Some((mut b, st)) = Self::begin(cr, op) else { return false };
        let (lr, li, rr, ri) = Self::unpack(&mut b, o);
        let poison = b.put(Box::new(llvm::PoisonOp { res: st.clone(), ..Default::default() }));
        let (re, im) = match bin {
            Bin::Add => (b.add(lr, rr, fmf), b.add(li, ri, fmf)),
            Bin::Sub => (b.sub(lr, rr, fmf), b.sub(li, ri, fmf)),
            Bin::Mul if fmf.contract() => {
                let ii = b.mul(li, ri, fmf);
                let neg = b.neg(ii, fmf);
                let re = b.fma(lr, rr, neg, fmf);
                let ir = b.mul(li, rr, fmf);
                (re, b.fma(lr, ri, ir, fmf))
            }
            Bin::Mul => {
                let rr_lr = b.mul(rr, lr, fmf);
                let ri_li = b.mul(ri, li, fmf);
                let li_rr = b.mul(li, rr, fmf);
                let lr_ri = b.mul(lr, ri, fmf);
                (b.sub(rr_lr, ri_li, fmf), b.add(li_rr, lr_ri, fmf))
            }
        };
        let v = b.insert(poison, re, im);
        cr.replace_values(op, &[v]);
        true
    }

    fn div(cr: &mut Cr<'_, '_, '_>, op: OpId, o: &[Vec<ValueId>], improved: bool, fmf: Fmf) -> bool {
        let Some((mut b, st)) = Self::begin(cr, op) else { return false };
        let (lr, li, rr, ri) = Self::unpack(&mut b, o);
        let poison = b.put(Box::new(llvm::PoisonOp { res: st.clone(), ..Default::default() }));
        let (re, im) = if improved { b.div_range_reduction(lr, li, rr, ri, fmf) } else { b.div_algebraic(lr, li, rr, ri, fmf) };
        let v = b.insert(poison, re, im);
        cr.replace_values(op, &[v]);
        true
    }

    #[convert(complex::DivOp, when = improved)]
    fn div_improved<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, o: &[Vec<ValueId>], div: complex::DivOp<'a>) -> bool {
        Self::div(cr, op, o, true, Fmf::from(div.fastmath.as_ref()))
    }

    #[convert(complex::DivOp, when = !improved)]
    fn div_basic<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, o: &[Vec<ValueId>], div: complex::DivOp<'a>) -> bool {
        Self::div(cr, op, o, false, Fmf::from(div.fastmath.as_ref()))
    }
}
