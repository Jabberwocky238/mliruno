//! `tosa-to-arith` (upstream `TosaToArith.cpp`): `tosa.const` as `arith.constant`, and (option
//! `include-apply-rescale`) `tosa.apply_scale` as 64-bit or (`use-32-bit`) 32-bit arith
//!
//! Upstream's operator-overloaded expressions (`#[ops]` in the old code) are written out one
//! operation a line, in the order they evaluated.

use alloc::boxed::Box;
use alloc::format;
use alloc::vec::Vec;
use mlircontext::{ApInt, Attribute, Const, Contains, OpId, Scalar, Shaped, Str, Type, ValueId, SSA};
use mlirformat::{arith, tosa};
use moremath::Executor;

use crate::pass::{Options, Pass};
use crate::rewrite::{apply_partial_conversion, IsOp, Pattern, Rewriter, Selection};

const SGT: i64 = 4;
const SGE: i64 = 5;
const UGT: i64 = 8;
const HALF_ROUND: i64 = 0x4000_0000;
const MINUS_HALF_ROUND: i64 = -0x4000_0000;

/// The ops the patterns look at or make
pub(crate) trait TosaArithRegistry<'a>:
    mlirformat::Registry<'a> + Contains<tosa::ConstOp<'a>> + Contains<tosa::ApplyScaleOp<'a>> + Contains<arith::Constant<'a>> + Contains<arith::ExtUI<'a>> + Contains<arith::ExtSI<'a>> + Contains<arith::TruncI<'a>> + Contains<arith::CmpI<'a>> + Contains<arith::Select<'a>> + Contains<arith::AddI<'a>> + Contains<arith::SubI<'a>> + Contains<arith::MulI<'a>> + Contains<arith::ShLI<'a>> + Contains<arith::ShRSI<'a>> + Contains<arith::ShRUI<'a>> + Contains<arith::MulSIExtended<'a>>
{
}

impl<'a, O> TosaArithRegistry<'a> for O where
    O: mlirformat::Registry<'a> + Contains<tosa::ConstOp<'a>> + Contains<tosa::ApplyScaleOp<'a>> + Contains<arith::Constant<'a>> + Contains<arith::ExtUI<'a>> + Contains<arith::ExtSI<'a>> + Contains<arith::TruncI<'a>> + Contains<arith::CmpI<'a>> + Contains<arith::Select<'a>> + Contains<arith::AddI<'a>> + Contains<arith::SubI<'a>> + Contains<arith::MulI<'a>> + Contains<arith::ShLI<'a>> + Contains<arith::ShRSI<'a>> + Contains<arith::ShRUI<'a>> + Contains<arith::MulSIExtended<'a>>
{
}

/// `elem` in the container `like` is (a scalar where `like` is one)
fn container<'a>(elem: Type<'a>, like: &Type<'a>) -> Type<'a> {
    match like {
        Type::Shaped(s) => Type::Shaped(Box::new(Shaped { elem: elem.into(), ..*s.clone() })),
        _ => elem,
    }
}

/// What the lowerings build with
struct Sc<'w, 'r, 'a, O> {
    rw: &'w mut Rewriter<'r, 'a, O>,
}

impl<'a, O: TosaArithRegistry<'a>> Sc<'_, '_, 'a, O> {
    fn ty(&self, v: ValueId) -> Type<'a> {
        self.rw.ssa().value_type(v).clone()
    }

    fn cst(&mut self, ty: &Type<'a>, v: i64) -> ValueId {
        let value: Attribute<'a> = match ty {
            Type::Shaped(s) => {
                let w = s.elem.int_width().map_or(64, |w| w.0);
                Const::splat(Scalar::Int(ApInt::new(w, i128::from(v))), ty.clone()).into()
            }
            _ => Attribute::Int { lit: Str::Owned(format!("{v}")), ty: Some(ty.clone()) },
        };
        self.rw.put(arith::Constant { value }, arith::Constant::state(arith::ConstantParts { result: ty.clone() }, Vec::new(), None))
    }

    fn extui(&mut self, v: ValueId, out: &Type<'a>) -> ValueId {
        let in_ty = self.ty(v);
        self.rw.put(arith::ExtUI::default(), arith::ExtUI::state(arith::ExtUIParts { input: v, in_ty, out: out.clone() }, Vec::new(), None))
    }

    fn extsi(&mut self, v: ValueId, out: &Type<'a>) -> ValueId {
        let in_ty = self.ty(v);
        self.rw.put(arith::ExtSI::default(), arith::ExtSI::state(arith::ExtSIParts { input: v, in_ty, out: out.clone() }, Vec::new(), None))
    }

    fn trunci(&mut self, v: ValueId, out: &Type<'a>) -> ValueId {
        let in_ty = self.ty(v);
        self.rw.put(arith::TruncI::default(), arith::TruncI::state(arith::TruncIParts { input: v, in_ty, out: out.clone() }, Vec::new(), None))
    }

    fn cmp(&mut self, pred: i64, a: ValueId, b: ValueId) -> ValueId {
        let ty = self.ty(a);
        let result = container(Type::int(1), &ty);
        let mut c = arith::CmpI::default();
        // the predicate's enum is not exported: set as the property it reads from
        let _ = mlirformat::Op::set_prop(&mut c, "predicate", Some(Attribute::i64(pred)));
        self.rw.put(c, arith::CmpI::state(arith::CmpIParts { lhs: a, rhs: b, ty, result }, Vec::new(), None))
    }

    fn select(&mut self, c: ValueId, a: ValueId, b: ValueId) -> ValueId {
        let (condition_ty, result) = (self.ty(c), self.ty(a));
        self.rw.put(arith::Select::default(), arith::Select::state(arith::SelectParts { condition: c, true_value: a, false_value: b, condition_ty, result }, Vec::new(), None))
    }

    fn add(&mut self, a: ValueId, b: ValueId) -> ValueId {
        let result = self.ty(a);
        self.rw.put(arith::AddI::default(), arith::AddI::state(arith::AddIParts { lhs: a, rhs: b, result }, Vec::new(), None))
    }

    fn sub(&mut self, a: ValueId, b: ValueId) -> ValueId {
        let result = self.ty(a);
        self.rw.put(arith::SubI::default(), arith::SubI::state(arith::SubIParts { lhs: a, rhs: b, result }, Vec::new(), None))
    }

    fn mul(&mut self, a: ValueId, b: ValueId) -> ValueId {
        let result = self.ty(a);
        self.rw.put(arith::MulI::default(), arith::MulI::state(arith::MulIParts { lhs: a, rhs: b, result }, Vec::new(), None))
    }

    fn shl(&mut self, a: ValueId, b: ValueId) -> ValueId {
        let result = self.ty(a);
        self.rw.put(arith::ShLI::default(), arith::ShLI::state(arith::ShLIParts { lhs: a, rhs: b, result }, Vec::new(), None))
    }

    fn shr(&mut self, a: ValueId, b: ValueId) -> ValueId {
        let result = self.ty(a);
        self.rw.put(arith::ShRSI::default(), arith::ShRSI::state(arith::ShRSIParts { lhs: a, rhs: b, result }, Vec::new(), None))
    }

    fn shrui(&mut self, a: ValueId, b: ValueId) -> ValueId {
        let result = self.ty(a);
        self.rw.put(arith::ShRUI::default(), arith::ShRUI::state(arith::ShRUIParts { lhs: a, rhs: b, result }, Vec::new(), None))
    }
}

/// `tosa.apply_scale`'s rounding: double (`Some(true)`), single, or one not handled
fn rounding<'a, O: TosaArithRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> Option<bool> {
    let a = ssa.get::<tosa::ApplyScaleOp<'a>>(op)?;
    let Attribute::Extended { ext, .. } = &a.rounding_mode else { return None };
    match ext.body.as_deref() {
        Some(b) if b.contains("DOUBLE_ROUND") => Some(true),
        Some(b) if b.contains("SINGLE_ROUND") => Some(false),
        _ => None,
    }
}

/// `ConstOpConverter`
pub struct ConstOpConverter;

impl<'a, O: TosaArithRegistry<'a>> Pattern<'a, O> for ConstOpConverter {
    const NAME: &'static str = "ConstOpConverter";

    fn matches(op: &O) -> bool {
        Contains::<tosa::ConstOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let Some(value) = rw.ssa().get::<tosa::ConstOp<'a>>(op).map(|c| c.values.clone()) else { return false };
        let result = rw.ssa().value_type(rw.ssa().result(op, 0)).clone();
        rw.replace_with(op, arith::Constant { value }, arith::Constant::state(arith::ConstantParts { result }, Vec::new(), None));
        true
    }
}

/// `ApplyScaleGenericOpConverter`: the scaling in 64-bit arithmetic
pub struct ApplyScaleGenericOpConverter;

impl<'a, O: TosaArithRegistry<'a>> Pattern<'a, O> for ApplyScaleGenericOpConverter {
    const NAME: &'static str = "ApplyScaleGenericOpConverter";
    const BENEFIT: u16 = 100;

    fn matches(op: &O) -> bool {
        Contains::<tosa::ApplyScaleOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let Some(double) = rounding(rw.ssa(), op) else { return false };
        let p = tosa::ApplyScaleOp::parts(rw.ssa(), op);
        let (value, mult, shift, rt) = (p.value, p.multiplier, p.shift, p.output);
        rw.set_before(op);
        let s = &mut Sc { rw };
        let vt = s.ty(value);
        let (i32t, i64t) = (container(Type::int(32), &rt), container(Type::int(64), &rt));
        let zero = s.cst(&vt, 0);
        let one64 = s.cst(&i64t, 1);
        let thirty_one = s.cst(&i32t, 31);
        let shift32 = s.extui(shift, &i32t);
        let value64 = if vt.element_type() != &Type::int(64) { s.extsi(value, &i64t) } else { value };
        let m64 = s.extsi(mult, &i64t);
        let mut mul = s.mul(value64, m64);
        let shift64 = s.extui(shift32, &i64t);
        // mul = mul + ((1 << shift64) >>u 1)
        let t = s.shl(one64, shift64);
        let t = s.shrui(t, one64);
        mul = s.add(mul, t);
        if double {
            let up = s.cst(&i64t, HALF_ROUND);
            let down = s.cst(&i64t, MINUS_HALF_ROUND);
            let pos = s.cmp(SGE, value, zero);
            let sel = s.select(pos, up, down);
            let val = s.add(sel, mul);
            let valid = s.cmp(SGT, shift32, thirty_one);
            mul = s.select(valid, val, mul);
        }
        let r = s.shr(mul, shift64);
        let r = s.trunci(r, &i32t);
        s.rw.replace_op(op, &[r]);
        true
    }
}

/// `ApplyScale32BitOpConverter`: the scaling in 32-bit arithmetic (`use-32-bit`)
pub struct ApplyScale32BitOpConverter;

impl<'a, O: TosaArithRegistry<'a>> Pattern<'a, O> for ApplyScale32BitOpConverter {
    const NAME: &'static str = "ApplyScale32BitOpConverter";
    const BENEFIT: u16 = 200;

    fn matches(op: &O) -> bool {
        Contains::<tosa::ApplyScaleOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let Some(double) = rounding(rw.ssa(), op) else { return false };
        let p = tosa::ApplyScaleOp::parts(rw.ssa(), op);
        let (value, mult, shift, rt) = (p.value, p.multiplier, p.shift, p.output);
        if p.value_ty.element_type().int_width().is_some_and(|w| w.0 > 32) {
            return false;
        }
        rw.set_before(op);
        let s = &mut Sc { rw };
        let i32t = container(Type::int(32), &rt);
        let shift32 = s.extui(shift, &i32t);
        let zero = s.cst(&i32t, 0);
        let one = s.cst(&i32t, 1);
        let two = s.cst(&i32t, 2);
        let thirty = s.cst(&i32t, 30);
        let thirty_two = s.cst(&i32t, 32);
        let vt = s.ty(value);
        let ext = s.rw.create(arith::MulSIExtended::default(), arith::MulSIExtended::state(arith::MulSIExtendedParts { lhs: value, rhs: mult, low: vt.clone(), high: vt }, Vec::new(), None));
        let (mut low, mut high) = (s.rw.ssa().result(ext, 0), s.rw.ssa().result(ext, 1));
        let over = s.cmp(SGE, shift32, thirty_two);
        let round_high = s.cmp(SGT, shift32, thirty_two);
        let shl_by = s.sub(thirty_two, shift32);
        let shr_by = s.sub(shift32, thirty_two);
        let shl_by = s.select(over, zero, shl_by);
        let shr_by = s.select(over, shr_by, zero);
        if double {
            let neg_one = s.cst(&i32t, -1);
            let pos = s.cmp(SGE, value, zero);
            let dir = s.select(pos, one, neg_one);
            let dir = s.select(over, dir, zero);
            // carry = ((low >>u 30) + dir) >> 2
            let t = s.shrui(low, thirty);
            let t = s.add(t, dir);
            let carry = s.shr(t, two);
            // low = low + (dir << 30); high = high + carry
            let t = s.shl(dir, thirty);
            low = s.add(low, t);
            high = s.add(high, carry);
        }
        // bit = 1 << (shift32 - 1), none where it rounds the high word
        let t = s.sub(shift32, one);
        let bit = s.shl(one, t);
        let bit = s.select(round_high, zero, bit);
        let new_low = s.add(low, bit);
        let wrapped = s.cmp(UGT, low, new_low);
        low = new_low;
        let w = s.extui(wrapped, &i32t);
        high = s.add(high, w);
        // bit = 1 << (shr - 1), only where it rounds the high word
        let t = s.sub(shr_by, one);
        let bit = s.shl(one, t);
        let bit = s.select(round_high, bit, zero);
        // high = ((high + bit) << shl) >> shr
        let t = s.add(high, bit);
        let t = s.shl(t, shl_by);
        high = s.shr(t, shr_by);
        low = s.shrui(low, shift32);
        low = s.select(over, zero, low);
        let result = s.add(low, high);
        let r = if rt.element_type() != &Type::int(32) { s.trunci(result, &rt) } else { result };
        s.rw.replace_op(op, &[r]);
        true
    }
}

type Patterns = (ConstOpConverter, (ApplyScaleGenericOpConverter, (ApplyScale32BitOpConverter, ())));

/// `tosa-to-arith`: options `include-apply-rescale`, `use-32-bit`
pub struct TosaToArith;

impl<'a, O: TosaArithRegistry<'a>, X: Executor + Sync> Pass<'a, O, X> for TosaToArith {
    const NAME: &'static str = "tosa-to-arith";
    const OPTIONS: &'static [&'static str] = &["include-apply-rescale", "use-32-bit"];

    fn run(ssa: &mut SSA<'a, O>, op: OpId, options: &Options<'_>, _: &X) -> Result<(), mlircontext::Error> {
        let flag = |k: &str| matches!(options.get(k), Some("" | "true" | "1"));
        let (rescale, use_32) = (flag("include-apply-rescale"), flag("use-32-bit"));
        let keep = |n: &str| match n {
            "ApplyScaleGenericOpConverter" => rescale,
            "ApplyScale32BitOpConverter" => rescale && use_32,
            _ => true,
        };
        let patterns: Selection<'a, O, Patterns> = Selection::filtered(keep);
        if rescale {
            apply_partial_conversion::<O, _, (), (IsOp<tosa::ConstOp<'a>>, (IsOp<tosa::ApplyScaleOp<'a>>, ()))>(ssa, op, &patterns)
        } else {
            apply_partial_conversion::<O, _, (), (IsOp<tosa::ConstOp<'a>>, ())>(ssa, op, &patterns)
        }
    }
}
