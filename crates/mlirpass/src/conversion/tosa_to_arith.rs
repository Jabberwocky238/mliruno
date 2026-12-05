use alloc::format;
use alloc::vec::Vec;
use mlirformat::tosa;

use crate::{ops, patterns};
use mlirformat::arith::CmpIPredicate;
use mlirformat::{arith, Attribute, Shaped, Type};

use crate::FromOp;
use crate::{ConversionRewriter, OpId, ValueId};
use mlirformat::{ApInt, Const, Scalar};

type Cr<'r, 'a, 'p> = ConversionRewriter<'r, 'a, 'p>;

struct Sc<'c, 'r, 'a, 'p> {
    cr: &'c mut Cr<'r, 'a, 'p>,
    rt: Type<'a>,
}

impl<'a> Sc<'_, '_, 'a, '_> {
    fn container(elem: Type<'a>, like: &Type<'a>) -> Type<'a> {
        match like {
            Type::Shaped(s) => Type::Shaped(alloc::boxed::Box::new(Shaped { elem: elem.into(), ..*s.clone() })),
            _ => elem,
        }
    }

    fn cst(&mut self, ty: &Type<'a>, v: i64) -> ValueId {
        let attr: Attribute<'a> = match ty {
            Type::Shaped(s) => {
                let w = s.elem.int_width().map_or(64, |w| w.0);
                Const::splat(Scalar::Int(ApInt::new(w, i128::from(v))), ty.clone()).into()
            }
            _ => Attribute::Int { lit: mlirformat::Str::Owned(format!("{v}")), ty: Some(ty.clone()) },
        };
        self.cr.emit(arith::Constant { value: attr, result: ty.clone(), ..Default::default() })
    }

    fn extui(&mut self, v: ValueId, ty: &Type<'a>) -> ValueId {
        let vt = self.cr.ty(v);
        self.cr.emit(arith::ExtUI { input: v, in_ty: vt, out: ty.clone(), ..Default::default() })
    }

    fn extsi(&mut self, v: ValueId, ty: &Type<'a>) -> ValueId {
        let vt = self.cr.ty(v);
        self.cr.emit(arith::ExtSI { input: v, in_ty: vt, out: ty.clone(), ..Default::default() })
    }

    fn trunci(&mut self, v: ValueId, ty: &Type<'a>) -> ValueId {
        let vt = self.cr.ty(v);
        self.cr.emit(arith::TruncI { input: v, in_ty: vt, out: ty.clone(), ..Default::default() })
    }

    fn cmp(&mut self, pred: i64, a: ValueId, b: ValueId) -> ValueId {
        let ty = Self::container(Type::int(1), &self.cr.rw.body[a].ty.clone());
        self.cr.emit(arith::CmpI { predicate: arith::CmpIPredicate::try_from((pred) as i64).expect("case"), lhs: a, rhs: b, ty: self.cr.ty(a), result: ty, ..Default::default() })
    }

    fn select(&mut self, c: ValueId, a: ValueId, b: ValueId) -> ValueId {
        let ty = self.cr.rw.body[a].ty.clone();
        let ct = self.cr.ty(c);
        self.cr.emit(arith::Select { condition: c, true_value: a, false_value: b, condition_ty: ct, result: ty, ..Default::default() })
    }

    fn ty(&self, v: ValueId) -> Type<'a> {
        self.cr.rw.body[v].ty.clone()
    }

    fn add(&mut self, a: ValueId, b: ValueId) -> ValueId {
        self.cr.emit(arith::AddI { lhs: a, rhs: b, result: self.cr.ty(a), ..Default::default() })
    }

    fn sub(&mut self, a: ValueId, b: ValueId) -> ValueId {
        self.cr.emit(arith::SubI { lhs: a, rhs: b, result: self.cr.ty(a), ..Default::default() })
    }

    fn mul(&mut self, a: ValueId, b: ValueId) -> ValueId {
        self.cr.emit(arith::MulI { lhs: a, rhs: b, result: self.cr.ty(a), ..Default::default() })
    }

    fn shl(&mut self, a: ValueId, b: ValueId) -> ValueId {
        self.cr.emit(arith::ShLI { lhs: a, rhs: b, result: self.cr.ty(a), ..Default::default() })
    }

    fn shr(&mut self, a: ValueId, b: ValueId) -> ValueId {
        self.cr.emit(arith::ShRSI { lhs: a, rhs: b, result: self.cr.ty(a), ..Default::default() })
    }

    fn shrui(&mut self, a: ValueId, b: ValueId) -> ValueId {
        self.cr.emit(arith::ShRUI { lhs: a, rhs: b, result: self.cr.ty(a), ..Default::default() })
    }
}

struct Rounding(Option<bool>);

impl FromOp for Rounding {
    fn from_op(cr: &ConversionRewriter<'_, '_, '_>, op: OpId) -> Self {
        let Some(Attribute::Extended { ext, .. }) = cr.rw.body[op].get("rounding_mode") else { return Self(None) };
        Self(match ext.body.as_deref() {
            Some(b) if b.contains("DOUBLE_ROUND") => Some(true),
            Some(b) if b.contains("SINGLE_ROUND") => Some(false),
            _ => None,
        })
    }
}

const HALF_ROUND: i64 = 0x4000_0000;
const MINUS_HALF_ROUND: i64 = -0x4000_0000;

pub struct TosaToArith;

#[patterns(rescale: bool, use_32: bool, builder = Self::sc)]
impl TosaToArith {
    #[convert(tosa::ConstOp)]
    fn constant<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], _: tosa::ConstOp<'a>) -> bool {
        let Some(v) = cr.rw.body[op].get("values") else { return false };
        let ty = cr.rw.body[cr.rw.body[op].results[0]].ty.clone();
        cr.replace_by(op, arith::Constant { value: v, result: ty, ..Default::default() });
        true
    }

    fn sc<'c, 'r, 'a, 'p>(cr: &'c mut Cr<'r, 'a, 'p>, op: OpId) -> Sc<'c, 'r, 'a, 'p> {
        let rt = cr.rw.body[cr.rw.body[op].results[0]].ty.clone();
        Sc { cr, rt }
    }

    #[convert(tosa::ApplyScaleOp, benefit = 100, when = rescale)]
    #[ops(s)]
    fn generic(s: &mut Sc<'_, '_, '_, '_>, value: ValueId, mult: ValueId, shift: ValueId, round: Rounding) -> Option<ValueId> {
        let double = round.0?;
        let (vt, rt) = (s.ty(value), s.rt.clone());
        let (i32t, i64t) = (Sc::container(Type::int(32), &rt), Sc::container(Type::int(64), &rt));
        let zero = s.cst(&vt, 0);
        let one64 = s.cst(&i64t, 1);
        let thirty_one = s.cst(&i32t, 31);
        let shift32 = s.extui(shift, &i32t);
        let value64 = if vt.element_type() != &Type::int(64) { s.extsi(value, &i64t) } else { value };
        let m64 = s.extsi(mult, &i64t);
        let mut mul = value64 * m64;
        let shift64 = s.extui(shift32, &i64t);
        mul = mul + s.shrui(one64 << shift64, one64);
        if double {
            let up = s.cst(&i64t, HALF_ROUND);
            let down = s.cst(&i64t, MINUS_HALF_ROUND);
            let pos = s.cmp(CmpIPredicate::sge as i64, value, zero);
            let val = s.select(pos, up, down) + mul;
            let valid = s.cmp(CmpIPredicate::sgt as i64, shift32, thirty_one);
            mul = s.select(valid, val, mul);
        }
        Some(s.trunci(mul >> shift64, &i32t))
    }

    #[convert(tosa::ApplyScaleOp, benefit = 200, when = rescale && use_32)]
    #[ops(s)]
    fn bits32(s: &mut Sc<'_, '_, '_, '_>, value: ValueId, mult: ValueId, shift: ValueId, round: Rounding) -> Option<ValueId> {
        let double = round.0?;
        if s.ty(value).element_type().int_width().is_some_and(|w| w.0 > 32) {
            return None;
        }
        let rt = s.rt.clone();
        let i32t = Sc::container(Type::int(32), &rt);
        let shift32 = s.extui(shift, &i32t);
        let zero = s.cst(&i32t, 0);
        let one = s.cst(&i32t, 1);
        let two = s.cst(&i32t, 2);
        let thirty = s.cst(&i32t, 30);
        let thirty_two = s.cst(&i32t, 32);
        let vt = s.ty(value);
        let ext = s.cr.rw.emit(arith::MulSIExtended { lhs: value, rhs: mult, low: vt.clone(), high: vt, ..Default::default() });
        let (mut low, mut high) = (s.cr.rw.body[ext].results[0], s.cr.rw.body[ext].results[1]);
        let over = s.cmp(CmpIPredicate::sge as i64, shift32, thirty_two);
        let round_high = s.cmp(CmpIPredicate::sgt as i64, shift32, thirty_two);
        let shl = thirty_two - shift32;
        let shr = shift32 - thirty_two;
        let shl = s.select(over, zero, shl);
        let shr = s.select(over, shr, zero);
        if double {
            let neg_one = s.cst(&i32t, -1);
            let pos = s.cmp(CmpIPredicate::sge as i64, value, zero);
            let dir = s.select(pos, one, neg_one);
            let dir = s.select(over, dir, zero);
            let carry = (s.shrui(low, thirty) + dir) >> two;
            low = low + (dir << thirty);
            high = high + carry;
        }
        let bit = one << (shift32 - one);
        let bit = s.select(round_high, zero, bit);
        let new_low = low + bit;
        let wrapped = s.cmp(CmpIPredicate::ugt as i64, low, new_low);
        low = new_low;
        high = high + s.extui(wrapped, &i32t);
        let bit = one << (shr - one);
        let bit = s.select(round_high, bit, zero);
        high = (high + bit) << shl >> shr;
        low = s.shrui(low, shift32);
        low = s.select(over, zero, low);
        let result = low + high;
        Some(if rt.element_type() != &Type::int(32) { s.trunci(result, &rt) } else { result })
    }
}

// ---- moved here as it was from crates/mlirpass/src/legacy/passes/tosa/tosa_to_arith.rs, to port onto SSA<O> ----

use crate::{TosaToArith};
use mlirformat::Error;
use crate::pass;
use crate::{Body, ConversionConfig, ConversionPatterns, ConversionTarget, Converter, Mode, OpId, Run};

#[pass("tosa-to-arith")]
pub struct TosaToArithPass {
    #[opt("include-apply-rescale")]
    rescale: bool,
    #[opt("use-32-bit")]
    use_32: bool,
}

impl Run for TosaToArithPass {
    fn run<'a>(&self, body: &mut Body<'a>, op: OpId, _: &crate::Exec<'_>) -> Result<(), Error> {
        let mut patterns = ConversionPatterns::default();
        TosaToArith::populate(&mut patterns, self.rescale, self.use_32);
        let mut target = ConversionTarget::default();
        target.illegal_op(crate::op_key!(mlirformat::tosa::ConstOp)).legal_dialect("arith");
        if self.rescale {
            target.illegal_op(crate::op_key!(mlirformat::tosa::ApplyScaleOp));
        }
        Converter::new(&target, &patterns, ConversionConfig::default()).apply(body, &[op], Mode::Partial)
    }
}
