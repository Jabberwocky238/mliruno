use alloc::vec;
use alloc::vec::Vec;
use core::cmp::Ordering;

use mlirformat::{arith, Attribute, FloatKind, Type};

use crate::{Body, Fold, Folded, OpId, Rewriter, ValueId};
use mlirformat::{ApFloat, ApInt, Const, Scalar};

const EQ: i64 = 0;
const NE: i64 = 1;
const SLT: i64 = 2;
const SLE: i64 = 3;
const SGT: i64 = 4;
const SGE: i64 = 5;
const ULT: i64 = 6;
const ULE: i64 = 7;
const UGT: i64 = 8;
const UGE: i64 = 9;

fn overflow(a: Option<&Attribute<'_>>) -> u8 {
    let Some(Attribute::Extended { ext, .. }) = a else { return 0 };
    let body = ext.body.as_deref().unwrap_or("");
    u8::from(body.contains("nsw")) | (u8::from(body.contains("nuw")) << 1)
}

fn overflow_attr<'a>(bits: u8) -> Attribute<'a> {
    let body = match bits {
        0 => "<none>",
        1 => "<nsw>",
        2 => "<nuw>",
        _ => "<nsw, nuw>",
    };
    Attribute::dialect("arith.overflow", body)
}

pub(crate) fn float_layout(kind: FloatKind) -> Option<(u32, u32)> {
    Some(match kind {
        FloatKind::F64 => (11, 52),
        FloatKind::F32 => (8, 23),
        FloatKind::TF32 => (8, 10),
        FloatKind::F16 => (5, 10),
        FloatKind::BF16 => (8, 7),
        FloatKind::F8E5M2 => (5, 2),
        FloatKind::F8E4M3 => (4, 3),
        FloatKind::F8E3M4 => (3, 4),
        _ => return None,
    })
}

fn nan_convert(f: ApFloat, to: FloatKind) -> Option<ApFloat> {
    let ((_, ms), (ed, md)) = (float_layout(f.kind)?, float_layout(to)?);
    let mant = f.bits & ((1 << ms) - 1);
    if (mant >> (ms - 1)) & 1 == 0 {
        return None;
    }
    let mant = if md < ms {
        let lost = ms - md;
        if mant & ((1 << lost) - 1) != 0 {
            return None;
        }
        mant >> lost
    } else {
        mant << (md - ms)
    };
    let sign = u64::from(f.is_negative()) << (ed + md);
    ApFloat::from_bits(to, sign | (((1 << ed) - 1) << md) | mant)
}

fn flush_denormal(f: ApFloat) -> Option<ApFloat> {
    let (e, m) = float_layout(f.kind)?;
    let exp = (f.bits >> m) & ((1 << e) - 1);
    let mant = f.bits & ((1 << m) - 1);
    if exp != 0 || mant == 0 {
        return Some(f);
    }
    ApFloat::from_bits(f.kind, u64::from(f.is_negative()) << (e + m))
}

fn fastmath_has(a: Option<&Attribute<'_>>, flags: &[&str]) -> bool {
    let Some(Attribute::Extended { ext, .. }) = a else { return false };
    let body = ext.body.as_deref().unwrap_or("");
    let inner = body.trim_start_matches('<').trim_end_matches('>');
    let set: Vec<&str> = inner.split(',').map(str::trim).collect();
    set.contains(&"fast") || flags.iter().all(|f| set.contains(f))
}

fn pred_of(a: Option<&Attribute<'_>>) -> Option<i64> {
    match a? {
        Attribute::Int { lit, .. } => lit.parse().ok(),
        _ => None,
    }
}

fn cmpi(pred: i64, l: ApInt, r: ApInt) -> bool {
    match pred {
        EQ => l == r,
        NE => l != r,
        SLT => l.scmp(r) == Ordering::Less,
        SLE => l.scmp(r) != Ordering::Greater,
        SGT => l.scmp(r) == Ordering::Greater,
        SGE => l.scmp(r) != Ordering::Less,
        ULT => l.ucmp(r) == Ordering::Less,
        ULE => l.ucmp(r) != Ordering::Greater,
        UGT => l.ucmp(r) == Ordering::Greater,
        _ => l.ucmp(r) != Ordering::Less,
    }
}

fn cmpf(pred: i64, l: ApFloat, r: ApFloat) -> bool {
    let c = l.compare(r);
    let (lt, eq, gt, un) = (c == Some(Ordering::Less), c == Some(Ordering::Equal), c == Some(Ordering::Greater), c.is_none());
    match pred {
        0 => false,
        1 => eq,
        2 => gt,
        3 => gt || eq,
        4 => lt,
        5 => lt || eq,
        6 => !un && !eq,
        7 => !un,
        8 => un || eq,
        9 => un || gt,
        10 => un || gt || eq,
        11 => un || lt,
        12 => un || lt || eq,
        13 => !eq,
        14 => un,
        _ => true,
    }
}

fn minmax(a: ApFloat, b: ApFloat, max: bool, nan_wins: bool) -> ApFloat {
    if a.is_nan() || b.is_nan() {
        if nan_wins {
            return if a.is_nan() { a.quieted() } else { b.quieted() };
        }
        let signaling = |f: ApFloat| f.is_nan() && f.quieted() != f;
        return match () {
            _ if signaling(a) => a.quieted(),
            _ if signaling(b) => b.quieted(),
            _ if a.is_nan() => b,
            _ => a,
        };
    }
    if a.is_zero() && b.is_zero() && a.is_negative() != b.is_negative() {
        return if a.is_negative() == max { b } else { a };
    }
    let less = a.compare(b) == Some(Ordering::Less);
    if max { if less { b } else { a } } else if b.compare(a) == Some(Ordering::Less) { b } else { a }
}

/// The arith ops with a folder
#[derive(Clone, Copy, PartialEq, Eq)]
enum ArithFold {
    Constant,
    Addi,
    Subi,
    Muli,
    Divui,
    Divsi,
    Ceildivui,
    Ceildivsi,
    Floordivsi,
    Remui,
    Remsi,
    Andi,
    Ori,
    Xori,
    Negf,
    Addf,
    Subf,
    Maximumf,
    Minimumf,
    Maxnumf,
    Minnumf,
    Maxsi,
    Maxui,
    Minsi,
    Minui,
    Mulf,
    Divf,
    FlushDenormals,
    Convertf,
    Remf,
    Extui,
    Extsi,
    Trunci,
    Extf,
    Truncf,
    Uitofp,
    Sitofp,
    Fptoui,
    Fptosi,
    IndexCast,
    IndexCastui,
    Bitcast,
    Cmpi,
    Cmpf,
    Select,
    Shli,
    Shrui,
    Shrsi,
    AdduiExtended,
    SubuiExtended,
    MulsiExtended,
    MuluiExtended,
}

crate::patterns::canonicalize::op_folds!(implement_folds, Folder::fold_arith;
    arith::Constant => ArithFold::Constant,
    arith::AddI => ArithFold::Addi,
    arith::SubI => ArithFold::Subi,
    arith::MulI => ArithFold::Muli,
    arith::DivUI => ArithFold::Divui,
    arith::DivSI => ArithFold::Divsi,
    arith::CeilDivUI => ArithFold::Ceildivui,
    arith::CeilDivSI => ArithFold::Ceildivsi,
    arith::FloorDivSI => ArithFold::Floordivsi,
    arith::RemUI => ArithFold::Remui,
    arith::RemSI => ArithFold::Remsi,
    arith::AndI => ArithFold::Andi,
    arith::OrI => ArithFold::Ori,
    arith::XOrI => ArithFold::Xori,
    arith::NegF => ArithFold::Negf,
    arith::AddF => ArithFold::Addf,
    arith::SubF => ArithFold::Subf,
    arith::MaximumF => ArithFold::Maximumf,
    arith::MinimumF => ArithFold::Minimumf,
    arith::MaxNumF => ArithFold::Maxnumf,
    arith::MinNumF => ArithFold::Minnumf,
    arith::MaxSI => ArithFold::Maxsi,
    arith::MaxUI => ArithFold::Maxui,
    arith::MinSI => ArithFold::Minsi,
    arith::MinUI => ArithFold::Minui,
    arith::MulF => ArithFold::Mulf,
    arith::DivF => ArithFold::Divf,
    arith::FlushDenormals => ArithFold::FlushDenormals,
    arith::ConvertF => ArithFold::Convertf,
    arith::RemF => ArithFold::Remf,
    arith::ExtUI => ArithFold::Extui,
    arith::ExtSI => ArithFold::Extsi,
    arith::TruncI => ArithFold::Trunci,
    arith::ExtF => ArithFold::Extf,
    arith::TruncF => ArithFold::Truncf,
    arith::UIToFP => ArithFold::Uitofp,
    arith::SIToFP => ArithFold::Sitofp,
    arith::FPToUI => ArithFold::Fptoui,
    arith::FPToSI => ArithFold::Fptosi,
    arith::IndexCast => ArithFold::IndexCast,
    arith::IndexCastUI => ArithFold::IndexCastui,
    arith::Bitcast => ArithFold::Bitcast,
    arith::CmpI => ArithFold::Cmpi,
    arith::CmpF => ArithFold::Cmpf,
    arith::Select => ArithFold::Select,
    arith::ShLI => ArithFold::Shli,
    arith::ShRUI => ArithFold::Shrui,
    arith::ShRSI => ArithFold::Shrsi,
    arith::AddUIExtended => ArithFold::AdduiExtended,
    arith::SubUIExtended => ArithFold::SubuiExtended,
    arith::MulSIExtended => ArithFold::MulsiExtended,
    arith::MulUIExtended => ArithFold::MuluiExtended,
);

pub struct Folder<'x, 'a> {
    pub b: &'x mut Body<'a>,
    pub op: OpId,
    pub c: &'x [Option<Attribute<'a>>],
}

impl<'x, 'a> Folder<'x, 'a> {
    fn v(&self, i: usize) -> ValueId {
        self.b[self.op].operands()[i]
    }

    fn res(&self) -> ValueId {
        self.b[self.op].results[0]
    }

    pub(crate) fn ty(&self) -> Type<'a> {
        self.b[self.res()].ty.clone()
    }

    pub(crate) fn cst(&self, i: usize) -> Option<Const<'a>> {
        self.c.get(i)?.as_ref().and_then(|a| Const::try_from(a).ok())
    }

    fn int(&self, i: usize) -> Option<ApInt> {
        self.cst(i)?.as_int()
    }

    fn zero(&self, i: usize) -> bool {
        self.int(i).is_some_and(ApInt::is_zero)
    }

    fn one(&self, i: usize) -> bool {
        self.int(i).is_some_and(ApInt::is_one)
    }

    fn float(&self, i: usize) -> Option<ApFloat> {
        self.cst(i)?.as_float()
    }

    fn poison(&self, i: usize) -> bool {
        self.c.get(i).and_then(Option::as_ref).is_some_and(Attribute::is_poison)
    }

    fn prop(&self, name: &str) -> Option<Attribute<'a>> {
        self.b[self.op].get(name)
    }

    /// The `arith.extsi` (`signed`) or `arith.extui` defining operand `i`
    fn ext(&self, i: usize, signed: bool) -> Option<OpId> {
        if signed { self.b.def_of::<arith::ExtSI>(self.v(i)) } else { self.b.def_of::<arith::ExtUI>(self.v(i)) }
    }

    pub(crate) fn binary(&self, ty: Option<Type<'a>>, f: impl Fn(Scalar, Scalar) -> Option<Scalar>) -> Option<Attribute<'a>> {
        for i in 0..2 {
            if self.poison(i) {
                return self.c[i].clone();
            }
        }
        let (l, r) = (self.cst(0)?, self.cst(1)?);
        if l.ty != r.ty || l.elements != r.elements {
            return None;
        }
        let ty = ty.unwrap_or_else(|| l.ty.clone());
        let n = if l.is_splat() && r.is_splat() { 1 } else { l.values.len().max(r.values.len()) };
        let values = (0..n).map(|i| f(l.at(i), r.at(i))).collect::<Option<Vec<_>>>()?;
        Some(Const { ty, values, elements: l.elements }.into())
    }

    fn int_binary(&self, f: impl Fn(ApInt, ApInt) -> Option<ApInt>) -> Fold<'a> {
        self.binary(None, |a, b| Some(Scalar::Int(f(a.int()?, b.int()?)?))).map(Folded::Attr).into()
    }

    fn float_binary(&self, f: impl Fn(ApFloat, ApFloat) -> ApFloat) -> Fold<'a> {
        self.binary(None, |a, b| Some(Scalar::Float(f(a.float()?, b.float()?)))).map(Folded::Attr).into()
    }

    pub(crate) fn unary(&self, ty: Type<'a>, f: impl Fn(Scalar) -> Option<Scalar>) -> Fold<'a> {
        if self.poison(0) {
            return self.c[0].clone().map(Folded::Attr).into();
        }
        let Some(c) = self.cst(0) else { return Fold::Failed };
        let elem = ty.element_type().clone();
        let ty = if c.elements { ty } else { elem };
        c.map(ty, f).map(|c| Folded::Attr(c.into())).into()
    }

    fn value(v: ValueId) -> Fold<'a> {
        Folded::Value(v).into()
    }

    fn attr(a: Option<Attribute<'a>>) -> Fold<'a> {
        a.map(Folded::Attr).into()
    }

    fn zero_attr(ty: &Type<'a>) -> Option<Attribute<'a>> {
        let elem = ty.element_type();
        let z = match elem {
            Type::Float(k) => Scalar::Float(ApFloat::from_f64(*k, 0.0)?),
            t => Scalar::Int(ApInt::zero(t.int_width()?.0)),
        };
        Some(match ty {
            Type::Shaped(s) if s.kind != mlirformat::ShapedKind::MemRef => Const::splat(z, ty.clone()).into(),
            Type::Shaped(_) => return None,
            t => Const::scalar(z, t.clone()).into(),
        })
    }

    fn bool_attr(ty: &Type<'a>, v: bool) -> Option<Attribute<'a>> {
        match ty {
            Type::Shaped(s) if s.shape.as_ref().is_none_or(|d| d.contains(&mlirformat::Dim::Dynamic)) => None,
            Type::Shaped(_) => Some(Const::splat(Scalar::Int(ApInt::new(1, i128::from(v))), ty.clone()).into()),
            _ => Some(Attribute::Bool(v)),
        }
    }

    fn width_of(&self, v: ValueId) -> Option<u32> {
        self.b[v].ty.element_type().int_width().map(|w| w.0)
    }

    fn fold_arith(b: &mut Body<'a>, op: OpId, c: &[Option<Attribute<'a>>], kind: ArithFold) -> Fold<'a> {
        Folder { b, op, c }.fold(kind)
    }

    fn fold(&mut self, kind: ArithFold) -> Fold<'a> {
        match kind {
            ArithFold::Constant => Self::attr(self.prop("value")),
            ArithFold::Addi => self.addi(),
            ArithFold::Subi => self.subi(),
            ArithFold::Muli => {
                if self.zero(1) {
                    return Self::value(self.v(1));
                }
                if self.one(1) {
                    return Self::value(self.v(0));
                }
                self.int_binary(|a, b| Some(a.mul(b)))
            }
            ArithFold::Divui | ArithFold::Divsi => self.div(kind == ArithFold::Divsi),
            ArithFold::Ceildivui => {
                if self.one(1) {
                    return Self::value(self.v(0));
                }
                self.int_binary(|a, b| {
                    let q = a.udiv(b)?;
                    if a.urem(b)?.is_zero() {
                        return Some(q);
                    }
                    let (r, ov) = q.uadd_ov(ApInt::new(a.width, 1));
                    (!ov).then_some(r)
                })
            }
            ArithFold::Ceildivsi => {
                if self.one(1) {
                    return Self::value(self.v(0));
                }
                self.int_binary(Self::ceildivsi)
            }
            ArithFold::Floordivsi => {
                if self.one(1) {
                    return Self::value(self.v(0));
                }
                self.int_binary(|a, b| {
                    let (q, ov) = a.sdiv_ov(b)?;
                    if ov {
                        return None;
                    }
                    let r = a.srem(b)?;
                    Some(if !r.is_zero() && (r.is_negative() != b.is_negative()) { q.sub(ApInt::new(a.width, 1)) } else { q })
                })
            }
            ArithFold::Remui | ArithFold::Remsi => {
                if self.one(1) {
                    return Self::attr(Self::zero_attr(&self.ty()));
                }
                let signed = kind == ArithFold::Remsi;
                self.int_binary(|a, b| if signed { a.srem(b) } else { a.urem(b) })
            }
            ArithFold::Andi => self.andi(),
            ArithFold::Ori => self.ori(),
            ArithFold::Xori => self.xori(),
            ArithFold::Negf => {
                if let Some(inner) = self.b.def_of::<arith::NegF>(self.v(0)) {
                    return Self::value(self.b[inner].operands()[0]);
                }
                let ty = self.ty();
                self.unary(ty, |a| Some(Scalar::Float(a.float()?.neg())))
            }
            ArithFold::Addf => {
                if self.float(1).is_some_and(|f| f.is_zero() && f.is_negative()) {
                    return Self::value(self.v(0));
                }
                self.rounded_binary(Rounded::Add)
            }
            ArithFold::Subf => {
                if self.float(1).is_some_and(|f| f.is_zero() && !f.is_negative()) {
                    return Self::value(self.v(0));
                }
                self.rounded_binary(Rounded::Sub)
            }
            ArithFold::Maximumf | ArithFold::Minimumf | ArithFold::Maxnumf | ArithFold::Minnumf => {
                if self.v(0) == self.v(1) {
                    return Self::value(self.v(1));
                }
                let max = matches!(kind, ArithFold::Maximumf | ArithFold::Maxnumf);
                let nan_wins = matches!(kind, ArithFold::Maximumf | ArithFold::Minimumf);
                let skip = self.float(1).is_some_and(|f| if nan_wins { f.is_inf() && f.is_negative() == max } else { f.is_nan() });
                if skip {
                    return Self::value(self.v(0));
                }
                self.float_binary(move |a, b| minmax(a, b, max, nan_wins))
            }
            ArithFold::Maxsi | ArithFold::Maxui | ArithFold::Minsi | ArithFold::Minui => self.int_minmax(kind),
            ArithFold::Mulf => {
                if self.float(1).is_some_and(|f| f.to_f64() == 1.0) {
                    return Self::value(self.v(0));
                }
                if fastmath_has(self.prop("fastmath").as_ref(), &["nnan", "nsz"]) && self.float(1).is_some_and(ApFloat::is_zero) {
                    return Self::value(self.v(1));
                }
                self.rounded_binary(Rounded::Mul)
            }
            ArithFold::Divf => {
                if self.float(1).is_some_and(|f| f.to_f64() == 1.0) {
                    return Self::value(self.v(0));
                }
                self.rounded_binary(Rounded::Div)
            }
            ArithFold::FlushDenormals => {
                if let Some(inner) = self.b.def_of::<arith::FlushDenormals>(self.v(0)) {
                    return Self::value(self.b[inner].results[0]);
                }
                let ty = self.ty();
                self.unary(ty, |a| {
                    let f = a.float()?;
                    Some(Scalar::Float(flush_denormal(f)?))
                })
            }
            ArithFold::Convertf => self.float_convert(),
            ArithFold::Remf => self.float_binary(|a, b| a.binary(b, |x, y| x % y, |x, y| x % y)),
            ArithFold::Extui | ArithFold::Extsi => {
                let same = if kind == ArithFold::Extsi { self.b.def_of::<arith::ExtSI>(self.v(0)) } else { self.b.def_of::<arith::ExtUI>(self.v(0)) };
                if let Some(inner) = same {
                    let src = self.b[inner].operands()[0];
                    self.b.set_operand(self.op, 0, src);
                    return Self::value(self.res());
                }
                let ty = self.ty();
                let Some(w) = ty.element_type().int_width().map(|w| w.0) else { return Fold::Failed };
                let signed = kind == ArithFold::Extsi;
                self.unary(ty, move |a| Some(Scalar::Int(if signed { a.int()?.sext(w) } else { a.int()?.zext(w) })))
            }
            ArithFold::Trunci => self.trunci(),
            ArithFold::Extf => self.extf(),
            ArithFold::Truncf => self.truncf(),
            ArithFold::Uitofp | ArithFold::Sitofp => {
                let ty = self.ty();
                let Type::Float(k) = *ty.element_type() else { return Fold::Failed };
                let signed = kind == ArithFold::Sitofp;
                self.unary(ty, move |a| {
                    let i = a.int()?;
                    let x = if signed { i.signed() as f64 } else { i.unsigned() as f64 };
                    let f = if k == FloatKind::F32 {
                        let y = if signed { i.signed() as f32 } else { i.unsigned() as f32 };
                        ApFloat::from_bits(k, y.to_bits() as u64)?
                    } else {
                        ApFloat::from_f64(k, x)?
                    };
                    Some(Scalar::Float(f))
                })
            }
            ArithFold::Fptoui | ArithFold::Fptosi => {
                let ty = self.ty();
                let Some(w) = ty.element_type().int_width().map(|w| w.0) else { return Fold::Failed };
                let signed = kind == ArithFold::Fptosi;
                self.unary(ty, move |a| {
                    let x = a.float()?.to_f64();
                    if !x.is_finite() {
                        return None;
                    }
                    let t = libm::trunc(x);
                    let (lo, hi) = if signed { (-libm::ldexp(1.0, w as i32 - 1), libm::ldexp(1.0, w as i32 - 1)) } else { (0.0, libm::ldexp(1.0, w as i32)) };
                    if t < lo || t >= hi {
                        return None;
                    }
                    Some(Scalar::Int(ApInt::new(w, t as i128)))
                })
            }
            ArithFold::IndexCast | ArithFold::IndexCastui => {
                let ty = self.ty();
                let w = ty.element_type().int_width().map_or(64, |w| w.0);
                let signed = kind == ArithFold::IndexCast;
                if let Some(c) = self.cst(0) {
                    let _ = c;
                    return self.unary(ty, move |a| {
                        let i = a.int()?;
                        Some(Scalar::Int(if signed { i.sext(w.max(i.width)).trunc(w) } else { i.zext(w.max(i.width)).trunc(w) }))
                    });
                }
                let same = if signed { self.b.def_of::<arith::IndexCast>(self.v(0)) } else { self.b.def_of::<arith::IndexCastUI>(self.v(0)) };
                if let Some(inner) = same {
                    let x = self.b[inner].operands()[0];
                    let width = |t: &Type<'_>| t.element_type().int_width().map_or(64, |w| w.0);
                    if self.b[x].ty == ty && width(&self.b[self.b[inner].results[0]].ty) >= width(&self.b[x].ty) {
                        return Self::value(x);
                    }
                }
                Fold::Failed
            }
            ArithFold::Bitcast => self.bitcast(),
            ArithFold::Cmpi => self.cmpi(),
            ArithFold::Cmpf => {
                let (mut l, mut r) = (self.c[0].as_ref().and_then(|a| Const::try_from(a).ok()).filter(|c| !c.elements).and_then(|c| c.as_float()), self.c[1].as_ref().and_then(|a| Const::try_from(a).ok()).filter(|c| !c.elements).and_then(|c| c.as_float()));
                if l.is_some_and(ApFloat::is_nan) {
                    r = l;
                }
                if r.is_some_and(ApFloat::is_nan) {
                    l = r;
                }
                let (Some(l), Some(r), Some(p)) = (l, r, pred_of(self.prop("predicate").as_ref())) else { return Fold::Failed };
                Self::attr(Some(Attribute::Bool(cmpf(p, l, r))))
            }
            ArithFold::Select => self.select(),
            ArithFold::Shli | ArithFold::Shrui | ArithFold::Shrsi => {
                if self.zero(1) {
                    return Self::value(self.v(0));
                }
                self.int_binary(move |a, b| {
                    if b.ucmp(ApInt::new(b.width, b.width as i128)) != Ordering::Less {
                        return None;
                    }
                    let by = b.unsigned() as u32;
                    Some(match kind {
                        ArithFold::Shli => a.shl(by),
                        ArithFold::Shrui => a.lshr(by),
                        _ => a.ashr(by),
                    })
                })
            }
            ArithFold::AdduiExtended => self.addui_extended(),
            ArithFold::SubuiExtended => self.subui_extended(),
            ArithFold::MulsiExtended | ArithFold::MuluiExtended => self.mul_extended(kind == ArithFold::MulsiExtended),
        }
    }

    fn addi(&mut self) -> Fold<'a> {
        if self.zero(1) {
            return Self::value(self.v(0));
        }
        if let Some(sub) = self.b.def_of::<arith::SubI>(self.v(0))
            && self.v(1) == self.b[sub].operands()[1]
        {
            return Self::value(self.b[sub].operands()[0]);
        }
        if let Some(sub) = self.b.def_of::<arith::SubI>(self.v(1))
            && self.v(0) == self.b[sub].operands()[1]
        {
            return Self::value(self.b[sub].operands()[0]);
        }
        self.int_binary(|a, b| Some(a.add(b)))
    }

    fn subi(&mut self) -> Fold<'a> {
        if self.v(0) == self.v(1) {
            let ty = self.ty();
            let dynamic = matches!(&ty, Type::Shaped(_)) && ty.element_count().is_none();
            if !dynamic {
                return Self::attr(Self::zero_attr(&ty));
            }
        }
        if self.zero(1) {
            return Self::value(self.v(0));
        }
        if let Some(sub) = self.b.def_of::<arith::SubI>(self.v(1))
            && self.b[sub].operands()[0] == self.v(0)
        {
            return Self::value(self.b[sub].operands()[1]);
        }
        if let Some(add) = self.b.def_of::<arith::AddI>(self.v(0)) {
            let (x, y) = (self.b[add].operands()[0], self.b[add].operands()[1]);
            if self.v(1) == y {
                return Self::value(x);
            }
            if self.v(1) == x {
                return Self::value(y);
            }
        }
        self.int_binary(|a, b| Some(a.sub(b)))
    }

    fn div(&mut self, signed: bool) -> Fold<'a> {
        if self.one(1) {
            return Self::value(self.v(0));
        }
        if let Some(mul) = self.b.def_of::<arith::MulI>(self.v(0)) {
            let need = if signed { 1 } else { 2 };
            if overflow(self.b[mul].get("overflowFlags").as_ref()) & need == need {
                let (x, y) = (self.b[mul].operands()[0], self.b[mul].operands()[1]);
                if x == self.v(1) {
                    return Self::value(y);
                }
                if y == self.v(1) {
                    return Self::value(x);
                }
            }
        }
        self.int_binary(|a, b| if signed { a.sdiv_ov(b).filter(|(_, ov)| !ov).map(|(q, _)| q) } else { a.udiv(b) })
    }

    fn ceildivsi(a: ApInt, b: ApInt) -> Option<ApInt> {
        if b.is_zero() {
            return None;
        }
        if a.is_zero() {
            return Some(a);
        }
        let w = a.width;
        let (zero, one) = (ApInt::zero(w), ApInt::new(w, 1));
        let pos = |x: ApInt| x.scmp(zero) == Ordering::Greater;
        let ceil = |a: ApInt, b: ApInt| -> (ApInt, bool) {
            let (s, o1) = a.ssub_ov(one);
            let (q, o2) = s.sdiv_ov(b).unwrap_or((s, true));
            let (r, o3) = q.sadd_ov(one);
            (r, o1 || o2 || o3)
        };
        let (res, ov) = match (pos(a), pos(b)) {
            (true, true) => ceil(a, b),
            (false, false) => {
                let (pa, o1) = zero.ssub_ov(a);
                let (pb, o2) = zero.ssub_ov(b);
                let (r, o3) = ceil(pa, pb);
                (r, o1 || o2 || o3)
            }
            (false, true) => {
                let (pa, o1) = zero.ssub_ov(a);
                let (d, o2) = pa.sdiv_ov(b)?;
                let (r, o3) = zero.ssub_ov(d);
                (r, o1 || o2 || o3)
            }
            (true, false) => {
                let (pb, o1) = zero.ssub_ov(b);
                let (d, o2) = a.sdiv_ov(pb)?;
                let (r, o3) = zero.ssub_ov(d);
                (r, o1 || o2 || o3)
            }
        };
        (!ov).then_some(res)
    }

    fn andi(&mut self) -> Fold<'a> {
        if self.zero(1) {
            return Self::value(self.v(1));
        }
        if self.int(1).is_some_and(ApInt::is_all_ones) {
            return Self::value(self.v(0));
        }
        for (x, other) in [(0, 1), (1, 0)] {
            if let Some(xor) = self.b.def_of::<arith::XOrI>(self.v(other))
                && self.b[xor].operands()[0] == self.v(x)
                && self.b.constant_of(self.b[xor].operands()[1]).and_then(|a| Const::try_from(&a).ok()).and_then(|c| c.as_int()).is_some_and(ApInt::is_all_ones)
            {
                return Self::attr(Self::zero_attr(&self.ty()));
            }
        }
        for (prev, other) in [(0, 1), (1, 0)] {
            if let Some(p) = self.b.def_of::<arith::AndI>(self.v(prev))
                && self.b[p].operands().contains(&self.v(other))
            {
                return Self::value(self.b[p].results[0]);
            }
        }
        self.int_binary(|a, b| Some(a.and(b)))
    }

    fn ori(&mut self) -> Fold<'a> {
        if let Some(r) = self.int(1) {
            if r.is_zero() {
                return Self::value(self.v(0));
            }
            if r.is_all_ones() {
                return Self::attr(self.c[1].clone());
            }
        }
        for (x, other) in [(0, 1), (1, 0)] {
            if let Some(xor) = self.b.def_of::<arith::XOrI>(self.v(other))
                && self.b[xor].operands()[0] == self.v(x)
                && self.b.constant_of(self.b[xor].operands()[1]).and_then(|a| Const::try_from(&a).ok()).and_then(|c| c.as_int()).is_some_and(ApInt::is_all_ones)
            {
                return Self::value(self.b[xor].operands()[1]);
            }
        }
        self.int_binary(|a, b| Some(a.or(b)))
    }

    fn xori(&mut self) -> Fold<'a> {
        if self.zero(1) {
            return Self::value(self.v(0));
        }
        if self.v(0) == self.v(1) {
            return Self::attr(Self::zero_attr(&self.ty()));
        }
        for (prev, other) in [(0, 1), (1, 0)] {
            if let Some(p) = self.b.def_of::<arith::XOrI>(self.v(prev)) {
                let (pl, pr) = (self.b[p].operands()[0], self.b[p].operands()[1]);
                if pr == self.v(other) {
                    return Self::value(pl);
                }
                if pl == self.v(other) {
                    return Self::value(pr);
                }
            }
        }
        self.int_binary(|a, b| Some(a.xor(b)))
    }

    fn int_minmax(&mut self, kind: ArithFold) -> Fold<'a> {
        if self.v(0) == self.v(1) {
            return Self::value(self.v(1));
        }
        let signed = matches!(kind, ArithFold::Maxsi | ArithFold::Minsi);
        let max = matches!(kind, ArithFold::Maxsi | ArithFold::Maxui);
        if let Some(r) = self.int(1) {
            let w = r.width;
            let (lo, hi) = if signed { (ApInt::signed_min(w), ApInt::signed_max(w)) } else { (ApInt::zero(w), ApInt::all_ones(w)) };
            if r == (if max { hi } else { lo }) {
                return Self::value(self.v(1));
            }
            if r == (if max { lo } else { hi }) {
                return Self::value(self.v(0));
            }
        }
        self.int_binary(move |a, b| {
            let o = if signed { a.scmp(b) } else { a.ucmp(b) };
            Some(if o == (if max { Ordering::Greater } else { Ordering::Less }) { a } else { b })
        })
    }

    fn trunci(&mut self) -> Fold<'a> {
        let res_w = self.width_of(self.res());
        for signed in [false, true] {
            if let Some(e) = self.ext(0, signed) {
                let src = self.b[e].operands()[0];
                let src_w = self.width_of(src);
                if src_w > res_w {
                    self.b.set_operand(self.op, 0, src);
                    return Self::value(self.res());
                }
                if self.b[src].ty.element_type() == self.ty().element_type() {
                    return Self::value(src);
                }
            }
        }
        if let Some(t) = self.b.def_of::<arith::TruncI>(self.v(0)) {
            let src = self.b[t].operands()[0];
            self.b.set_operand(self.op, 0, src);
            return Self::value(self.res());
        }
        let ty = self.ty();
        let Some(w) = res_w else { return Fold::Failed };
        self.unary(ty, move |a| Some(Scalar::Int(a.int()?.trunc(w))))
    }

    fn float_kind(&self, v: ValueId) -> Option<FloatKind> {
        match self.b[v].ty.element_type() {
            Type::Float(k) => Some(*k),
            _ => None,
        }
    }

    fn extf(&mut self) -> Fold<'a> {
        if let Some(t) = self.b.def_of::<arith::TruncF>(self.v(0)) {
            let src = self.b[t].operands()[0];
            if self.b[src].ty == self.ty() && fastmath_has(self.b[t].get("fastmath").as_ref(), &["contract"]) && fastmath_has(self.prop("fastmath").as_ref(), &["contract"]) {
                return Self::value(src);
            }
        }
        self.float_convert()
    }

    fn float_convert(&self) -> Fold<'a> {
        let ty = self.ty();
        let Some(k) = self.float_kind(self.res()) else { return Fold::Failed };
        self.unary(ty, move |a| {
            if matches!(a, Scalar::Wide(_)) || mlirformat::WideFloat::wide(k) {
                return a.convert_float(k);
            }
            let f = a.float()?;
            if f.is_nan() {
                return nan_convert(f, k).map(Scalar::Float);
            }
            let to = f.convert(k)?;
            let back = to.convert(f.kind)?;
            (back.bits == f.bits && to.is_inf() == f.is_inf()).then_some(Scalar::Float(to))
        })
    }

    fn truncf(&mut self) -> Fold<'a> {
        if let Some(e) = self.b.def_of::<arith::ExtF>(self.v(0)) {
            let src = self.b[e].operands()[0];
            let (s, mid, res) = (self.float_kind(src), self.float_kind(self.b[e].results[0]), self.float_kind(self.res()));
            if let (Some(s), Some(mid), Some(res)) = (s, mid, res)
                && representable_by(s, mid)
            {
                let (sw, rw) = (Type::Float(s).bit_width(), Type::Float(res).bit_width());
                if sw > rw {
                    self.b.set_operand(self.op, 0, src);
                    return Self::value(self.res());
                }
                if s == res {
                    return Self::value(src);
                }
            }
        }
        self.float_convert()
    }

    fn bitcast(&self) -> Fold<'a> {
        let ty = self.ty();
        let Some(a) = self.c[0].as_ref() else { return Fold::Failed };
        if a.is_poison() && !matches!(ty, Type::Shaped(_)) {
            return Self::attr(Some(a.clone()));
        }
        let Ok(c) = Const::try_from(a) else { return Fold::Failed };
        if !c.elements && matches!(ty, Type::Shaped(_)) {
            return Fold::Failed;
        }
        let elem = ty.element_type().clone();
        let target = if c.elements { ty.clone() } else { elem.clone() };
        c.map(target, |s| {
            let bits = match s {
                Scalar::Int(i) => i.bits(),
                Scalar::Float(f) => f.bits as u128,
                Scalar::Complex(..) | Scalar::ComplexFloat(..) | Scalar::Wide(_) => return None,
            };
            Some(match &elem {
                Type::Float(k) => Scalar::Float(ApFloat::from_bits(*k, bits as u64)?),
                t => Scalar::Int(ApInt::from_bits(t.int_width()?.0, bits)),
            })
        })
        .map(|c| Folded::Attr(c.into()))
        .into()
    }

    fn cmpi(&mut self) -> Fold<'a> {
        let Some(pred) = pred_of(self.prop("predicate").as_ref()) else { return Fold::Failed };
        let ty = self.ty();
        if self.v(0) == self.v(1) {
            return Self::attr(Self::bool_attr(&ty, matches!(pred, EQ | SLE | SGE | ULE | UGE)));
        }
        if self.zero(1) {
            for signed in [true, false] {
                let src = self.ext(0, signed).map(|e| self.b[e].operands()[0]);
                let width1 = src.is_some_and(|v| match &self.b[v].ty {
                    Type::Integer { width: 1, .. } => true,
                    Type::Shaped(s) if s.kind == mlirformat::ShapedKind::Vector => matches!(*s.elem, Type::Integer { width: 1, .. }),
                    _ => false,
                });
                if let Some(e) = self.ext(0, signed)
                    && width1
                    && pred == NE
                {
                    return Self::value(self.b[e].operands()[0]);
                }
            }
            if self.width_of(self.v(0)) == Some(1) && matches!(self.b[self.v(0)].ty.element_type(), Type::Integer { .. }) && pred == NE {
                return Self::value(self.v(0));
            }
        }
        if self.one(1) && self.width_of(self.v(0)) == Some(1) && matches!(self.b[self.v(0)].ty.element_type(), Type::Integer { .. }) && pred == EQ {
            return Self::value(self.v(0));
        }
        if self.c[0].is_some() && self.c[1].is_none() {
            let swapped = match pred {
                SLT => SGT,
                SGT => SLT,
                SLE => SGE,
                SGE => SLE,
                ULT => UGT,
                UGT => ULT,
                ULE => UGE,
                UGE => ULE,
                p => p,
            };
            let (l, r) = (self.v(0), self.v(1));
            self.b[self.op].set("predicate", Attribute::i64(swapped));
            self.b.set_operands(self.op, vec![r, l]);
            return Self::value(self.res());
        }
        let Some(lhs) = self.cst(0) else { return Fold::Failed };
        let i1 = lhs.ty.with_element(Type::I1);
        self.binary(Some(i1), |a, b| Some(Scalar::Int(ApInt::new(1, i128::from(cmpi(pred, a.int()?, b.int()?)))))).map(Folded::Attr).into()
    }

    fn select(&mut self) -> Fold<'a> {
        let (cond, t, f) = (self.v(0), self.v(1), self.v(2));
        if t == f {
            return Self::value(t);
        }
        if self.one(0) {
            return Self::value(t);
        }
        if self.zero(0) {
            return Self::value(f);
        }
        if self.poison(1) {
            return Self::value(f);
        }
        if self.poison(2) {
            return Self::value(t);
        }
        if matches!(self.ty(), Type::Integer { width: 1, signedness: mlirformat::Signedness::Signless }) && self.one(1) && self.zero(2) {
            return Self::value(cond);
        }
        if let Some(cmp) = self.b.def_of::<arith::CmpI>(cond)
            && let Some(p @ (EQ | NE)) = pred_of(self.b[cmp].get("predicate").as_ref())
        {
            let (cl, cr) = (self.b[cmp].operands()[0], self.b[cmp].operands()[1]);
            if (cl == t && cr == f) || (cr == t && cl == f) {
                return Self::value(if p == NE { t } else { f });
            }
        }
        let (Some(c), Some(l), Some(r)) = (self.cst(0), self.cst(1), self.cst(2)) else { return Fold::Failed };
        if !(c.elements && l.elements && r.elements) {
            return Fold::Failed;
        }
        let n = l.ty.element_count().unwrap_or(1);
        let values = (0..n).map(|i| if c.at(i).int().is_some_and(|b| !b.is_zero()) { l.at(i) } else { r.at(i) }).collect();
        Self::attr(Some(Const { ty: l.ty.clone(), values, elements: true }.into()))
    }

    fn addui_extended(&mut self) -> Fold<'a> {
        let overflow_ty = self.b[self.b[self.op].results[1]].ty.clone();
        if self.zero(1) {
            let Some(z) = Self::zero_attr(&overflow_ty) else { return Fold::Failed };
            return Fold::Results(vec![Folded::Value(self.v(0)), Folded::Attr(z)]);
        }
        let Some(sum) = self.binary(None, |a, b| Some(Scalar::Int(a.int()?.add(b.int()?)))) else { return Fold::Failed };
        if sum.is_poison() {
            return Fold::Results(vec![Folded::Attr(sum.clone()), Folded::Attr(sum)]);
        }
        let (Ok(s), Some(l)) = (Const::try_from(&sum), self.cst(0)) else { return Fold::Failed };
        let i1 = s.ty.with_element(Type::I1);
        let n = s.values.len().max(l.values.len());
        let values = (0..n).map(|i| Scalar::Int(ApInt::new(1, i128::from(s.at(i).int().zip(l.at(i).int()).is_some_and(|(x, y)| x.ucmp(y) == Ordering::Less))))).collect();
        Fold::Results(vec![Folded::Attr(sum), Folded::Attr(Const { ty: i1, values, elements: s.elements }.into())])
    }

    fn subui_extended(&mut self) -> Fold<'a> {
        let borrow_ty = self.b[self.b[self.op].results[1]].ty.clone();
        if self.zero(1) {
            let Some(z) = Self::zero_attr(&borrow_ty) else { return Fold::Failed };
            return Fold::Results(vec![Folded::Value(self.v(0)), Folded::Attr(z)]);
        }
        if self.v(0) == self.v(1) {
            let diff_ty = self.b[self.b[self.op].results[0]].ty.clone();
            let (Some(d), Some(z)) = (Self::zero_attr(&diff_ty), Self::zero_attr(&borrow_ty)) else { return Fold::Failed };
            return Fold::Results(vec![Folded::Attr(d), Folded::Attr(z)]);
        }
        let Some(diff) = self.binary(None, |a, b| Some(Scalar::Int(a.int()?.sub(b.int()?)))) else { return Fold::Failed };
        if diff.is_poison() {
            return Fold::Results(vec![Folded::Attr(diff.clone()), Folded::Attr(diff)]);
        }
        let Ok(d) = Const::try_from(&diff) else { return Fold::Failed };
        let i1 = d.ty.with_element(Type::I1);
        let Some(borrow) = self.binary(Some(i1), |a, b| Some(Scalar::Int(ApInt::new(1, i128::from(a.int()?.ucmp(b.int()?) == Ordering::Less))))) else { return Fold::Failed };
        Fold::Results(vec![Folded::Attr(diff), Folded::Attr(borrow)])
    }

    fn rounded_binary(&self, kind: Rounded) -> Fold<'a> {
        let mode = match self.prop("roundingmode").as_ref() {
            None => RoundingMode::NearestEven,
            Some(Attribute::Int { lit, .. }) => match lit.parse::<i64>().ok().and_then(|m| RoundingMode::try_from(m).ok()) {
                Some(m) => m,
                None => return Fold::Failed,
            },
            Some(_) => return Fold::Failed,
        };
        self.binary(None, |a, b| Some(Scalar::Float(kind.apply(a.float()?, b.float()?, mode)?))).map(Folded::Attr).into()
    }

    fn mul_extended(&mut self, signed: bool) -> Fold<'a> {
        if self.zero(1) {
            let z = self.c[1].clone().expect("constant");
            return Fold::Results(vec![Folded::Attr(z.clone()), Folded::Attr(z)]);
        }
        if !signed && self.one(1) {
            let Some(z) = Self::zero_attr(&self.b[self.v(0)].ty.clone()) else { return Fold::Failed };
            return Fold::Results(vec![Folded::Value(self.v(0)), Folded::Attr(z)]);
        }
        let Some(low) = self.binary(None, |a, b| Some(Scalar::Int(a.int()?.mul(b.int()?)))) else { return Fold::Failed };
        let high = self.binary(None, |a, b| {
            let (a, b) = (a.int()?, b.int()?);
            let w = a.width;
            if w > 64 {
                return None;
            }
            let full = if signed { (a.signed() * b.signed()) >> w } else { ((a.unsigned() * b.unsigned()) >> w) as i128 };
            Some(Scalar::Int(ApInt::new(w, full)))
        });
        let Some(high) = high else { return Fold::Failed };
        Fold::Results(vec![Folded::Attr(low), Folded::Attr(high)])
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum RoundingMode {
    NearestEven,
    Downward,
    Upward,
    TowardZero,
    NearestAway,
}

impl TryFrom<i64> for RoundingMode {
    type Error = ();

    fn try_from(v: i64) -> Result<Self, ()> {
        Ok(match v {
            0 => Self::NearestEven,
            1 => Self::Downward,
            2 => Self::Upward,
            3 => Self::TowardZero,
            4 => Self::NearestAway,
            _ => return Err(()),
        })
    }
}

#[derive(Clone, Copy)]
enum Rounded {
    Add,
    Sub,
    Mul,
    Div,
}

impl Rounded {
    fn apply(self, a: ApFloat, b: ApFloat, mode: RoundingMode) -> Option<ApFloat> {
        let nearest = match self {
            Rounded::Add => a.add(b),
            Rounded::Sub => a.sub(b),
            Rounded::Mul => a.mul(b),
            Rounded::Div => a.div(b),
        };
        if mode == RoundingMode::NearestEven || nearest.is_nan() {
            return Some(nearest);
        }
        let (x, y) = (a.to_f64(), b.to_f64());
        let err = match a.kind {
            FloatKind::F64 => {
                let r = nearest.to_f64();
                if r.is_infinite() && x.is_finite() && y.is_finite() {
                    -r
                } else {
                    match self {
                        Rounded::Add | Rounded::Sub => {
                            let y = if matches!(self, Rounded::Sub) { -y } else { y };
                            let bb = r - x;
                            (x - (r - bb)) + (y - bb)
                        }
                        Rounded::Mul => libm::fma(x, y, -r),
                        Rounded::Div => libm::fma(-r, y, x) * y.signum(),
                    }
                }
            }
            FloatKind::F32 => {
                let (x, y, r) = (x as f32, y as f32, nearest.to_f64() as f32);
                let e = if r.is_infinite() && x.is_finite() && y.is_finite() {
                    -r
                } else {
                    match self {
                        Rounded::Add | Rounded::Sub => {
                            let y = if matches!(self, Rounded::Sub) { -y } else { y };
                            let bb = r - x;
                            (x - (r - bb)) + (y - bb)
                        }
                        Rounded::Mul => libm::fmaf(x, y, -r),
                        Rounded::Div => libm::fmaf(-r, y, x) * y.signum(),
                    }
                };
                f64::from(e)
            }
            _ => return (mode == RoundingMode::NearestEven).then_some(nearest),
        };
        if err == 0.0 {
            return Some(nearest);
        }
        let r = nearest.to_f64();
        let step = |up: bool| -> Option<ApFloat> {
            match a.kind {
                FloatKind::F64 => ApFloat::from_f64(a.kind, if up { r.next_up() } else { r.next_down() }),
                _ => {
                    let f = r as f32;
                    ApFloat::from_bits(a.kind, u64::from(if up { f.next_up() } else { f.next_down() }.to_bits()))
                }
            }
        };
        let r_inf = r.is_infinite();
        match mode {
            RoundingMode::Downward if err < 0.0 => step(false),
            RoundingMode::Upward if err > 0.0 => step(true),
            RoundingMode::TowardZero if (r > 0.0 && err < 0.0) || (r < 0.0 && err > 0.0) => step(r < 0.0),
            RoundingMode::NearestAway => None,
            _ if r_inf => Some(nearest),
            _ => Some(nearest),
        }
    }
}
