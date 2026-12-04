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

fn representable_by(a: FloatKind, b: FloatKind) -> bool {
    use FloatKind::*;
    let rank = |k: FloatKind| match k {
        F16 => Some((5, 11)),
        BF16 => Some((8, 8)),
        TF32 => Some((8, 11)),
        F32 => Some((8, 24)),
        F64 => Some((11, 53)),
        F80 => Some((15, 64)),
        F128 => Some((15, 113)),
        _ => None,
    };
    match (rank(a), rank(b)) {
        (Some((ea, pa)), Some((eb, pb))) => ea <= eb && pa <= pb,
        _ => a == b,
    }
}

impl<'a> Rewriter<'_, 'a> {
    fn constant(&mut self, value: Attribute<'a>, ty: Type<'a>) -> ValueId {
        let c = self.emit(arith::Constant { value, result: ty, ..Default::default() });
        self.body[c].results[0]
    }

    fn replace_new(&mut self, op: OpId, with: Boxed<'a>) -> bool {
        self.replace_box(op, with);
        true
    }
}

impl<'a> Body<'a> {
    fn int_attr(&self, v: ValueId) -> Option<(ApInt, Type<'a>)> {
        let c = Const::try_from(&self.constant_of(v)?).ok()?;
        (!c.elements).then(|| Some((c.as_int()?, c.ty)))?
    }

    fn operands2(&self, op: OpId) -> (ValueId, ValueId) {
        (self[op].operands()[0], self[op].operands()[1])
    }

    fn elem_width(&self, v: ValueId) -> i64 {
        self[v].ty.bit_width().map_or(-1, i64::from)
    }
}

type Boxed<'a> = alloc::boxed::Box<dyn mlirformat::Op<'a> + 'a>;

/// The op defining a value, if it is of one kind (a [`Body::def_of`])
type Find = for<'b> fn(&Body<'b>, ValueId) -> Option<OpId>;

/// The integer binary ops the combining patterns make
#[derive(Clone, Copy)]
enum IntBin {
    AddI,
    SubI,
    MulI,
    XOrI,
    AndI,
    OrI,
}

impl IntBin {
    fn op<'a>(self, l: ValueId, r: ValueId, flags: Attribute<'a>, ty: Type<'a>) -> Boxed<'a> {
        match self {
            Self::AddI => alloc::boxed::Box::new(arith::AddI { lhs: l, rhs: r, overflow_flags: Some(flags), result: ty, ..Default::default() }),
            Self::SubI => alloc::boxed::Box::new(arith::SubI { lhs: l, rhs: r, overflow_flags: Some(flags), result: ty, ..Default::default() }),
            Self::MulI => alloc::boxed::Box::new(arith::MulI { lhs: l, rhs: r, overflow_flags: Some(flags), result: ty, ..Default::default() }),
            Self::XOrI => alloc::boxed::Box::new(arith::XOrI { lhs: l, rhs: r, result: ty, ..Default::default() }),
            Self::AndI => alloc::boxed::Box::new(arith::AndI { lhs: l, rhs: r, result: ty, ..Default::default() }),
            Self::OrI => alloc::boxed::Box::new(arith::OrI { lhs: l, rhs: r, result: ty, ..Default::default() }),
        }
    }
}

#[derive(Clone, Copy)]
enum ConstFold {
    Add,
    Sub01,
    Sub10,
    Mul,
    And,
    Or,
    Xor,
}

struct Combine {
    inner: Find,
    inner_const_first: bool,
    const_on_lhs: bool,
    fold: ConstFold,
    merge_flags: bool,
    new: IntBin,
    const_first: bool,
}

impl Combine {
    fn rewrite(&self, rw: &mut Rewriter<'_, '_>, op: OpId) -> bool {
        let b = &*rw.body;
        let (lhs, rhs) = b.operands2(op);
        let (inner_v, c1_v) = if self.const_on_lhs { (rhs, lhs) } else { (lhs, rhs) };
        let Some(inner) = (self.inner)(b, inner_v) else { return false };
        let (il, ir) = b.operands2(inner);
        let (x, c0_v) = if self.inner_const_first { (ir, il) } else { (il, ir) };
        let (Some((c0, t0)), Some((c1, t1))) = (b.int_attr(c0_v), b.int_attr(c1_v)) else { return false };
        let res_ty = b[b[op].results[0]].ty.clone();
        let bitwise = matches!(self.fold, ConstFold::And | ConstFold::Or | ConstFold::Xor);
        if (bitwise || matches!(self.fold, ConstFold::Mul)) && (t0 != res_ty || t1 != res_ty) {
            return false;
        }
        let value: ApInt = match self.fold {
            ConstFold::Add => c0.add(c1),
            ConstFold::Sub01 => c0.sub(c1),
            ConstFold::Sub10 => c1.sub(c0),
            ConstFold::Mul => c0.mul(c1),
            ConstFold::And => c0.and(c1),
            ConstFold::Or => c0.or(c1),
            ConstFold::Xor => c0.xor(c1),
        };
        let flags = if self.merge_flags { overflow_attr(overflow(b[inner].get("overflowFlags").as_ref()) & overflow(b[op].get("overflowFlags").as_ref())) } else { overflow_attr(0) };
        let first_const = if self.const_on_lhs { c1_v } else { c0_v };
        let mut locs = vec![op];
        locs.extend(rw.body.def_op(first_const));
        rw.fuse_locs(&locs);
        rw.set_before(op);
        let c = rw.constant(Const::int(value, res_ty.clone()).into(), res_ty);
        let operands = if self.const_first { [c, x] } else { [x, c] };
        let ty = rw.body.result_ty(op);
        let new = self.new.op(operands[0], operands[1], flags, ty);
        rw.replace_new(op, new)
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Nneg {
    Both,
    Either,
}

/// `root(ext(x), ext(y))` to `ext(root(x, y))`, the extension unsigned or not
fn hoist_ext(rw: &mut Rewriter<'_, '_>, op: OpId, root: IntBin, unsigned: bool, nneg: Nneg) -> bool {
    let b = &*rw.body;
    let (l, r) = b.operands2(op);
    let find = |v: ValueId| if unsigned { b.def_of::<arith::ExtUI>(v) } else { b.def_of::<arith::ExtSI>(v) };
    let (Some(el), Some(er)) = (find(l), find(r)) else { return false };
    let (x, y) = (b[el].operands()[0], b[er].operands()[0]);
    if b[x].ty != b[y].ty {
        return false;
    }
    let ty = b[x].ty.clone();
    let (nl, nr) = (b[el].get("nonNeg").is_some(), b[er].get("nonNeg").is_some());
    let keep = unsigned && if nneg == Nneg::Both { nl && nr } else { nl || nr };
    rw.fuse_locs(&[op, el, er]);
    rw.set_before(op);
    let inner = root.op(x, y, Attribute::Unit, ty.clone());
    let inner = rw.emit_box(inner);
    let inner = rw.body[inner].results[0];
    let rt = rw.body.result_ty(op);
    let ext: Boxed<'_> = if unsigned { alloc::boxed::Box::new(arith::ExtUI { input: inner, non_neg: keep, in_ty: ty, out: rt, ..Default::default() }) } else { alloc::boxed::Box::new(arith::ExtSI { input: inner, in_ty: ty, out: rt, ..Default::default() }) };
    rw.replace_new(op, ext)
}

/// The casts `collapse` makes of a cast of a cast
#[derive(Clone, Copy)]
enum Cast {
    SIToFP,
    UIToFP,
    IndexCast,
    IndexCastUI,
    Bitcast,
    ExtUI,
}

/// `op` (a cast of the cast `inner` finds) made the one cast `new` of `inner`'s source, or that
/// source itself without `new`
fn collapse(rw: &mut Rewriter<'_, '_>, op: OpId, inner: Find, new: Option<Cast>) -> bool {
    let b = &*rw.body;
    let Some(i) = inner(b, b[op].operands()[0]) else { return false };
    let x = b[i].operands()[0];
    let nneg = b[i].is::<arith::ExtUI>() && b[i].get("nonNeg").is_some();
    match new {
        Some(n) => {
            rw.fuse_locs(&[op, i]);
            let (xt, rt) = (rw.body[x].ty.clone(), rw.body.result_ty(op));
            let new: Boxed<'_> = match n {
                Cast::SIToFP => alloc::boxed::Box::new(arith::SIToFP { input: x, in_ty: xt, out: rt, ..Default::default() }),
                Cast::UIToFP => alloc::boxed::Box::new(arith::UIToFP { input: x, non_neg: nneg, in_ty: xt, out: rt, ..Default::default() }),
                Cast::IndexCast => alloc::boxed::Box::new(arith::IndexCast { input: x, in_ty: xt, out: rt, ..Default::default() }),
                Cast::IndexCastUI => alloc::boxed::Box::new(arith::IndexCastUI { input: x, non_neg: nneg, in_ty: xt, out: rt, ..Default::default() }),
                Cast::Bitcast => alloc::boxed::Box::new(arith::Bitcast { input: x, in_ty: xt, out: rt, ..Default::default() }),
                Cast::ExtUI => alloc::boxed::Box::new(arith::ExtUI { input: x, non_neg: nneg, in_ty: xt, out: rt, ..Default::default() }),
            };
            rw.replace_new(op, new)
        }
        None => {
            if rw.body[rw.body[op].results[0]].ty != rw.body[x].ty {
                return false;
            }
            rw.replace_op(op, &[x]);
            true
        }
    }
}

pub struct ArithCanon;

#[crate::patterns]
impl ArithCanon {
    #[rewrite(arith::AddI, benefit = 2)]
    fn add_i_add_constant<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::AddI<'a>) -> bool {
        Combine { inner: |b, v| b.def_of::<arith::AddI>(v), inner_const_first: false, const_on_lhs: false, fold: ConstFold::Add, merge_flags: true, new: IntBin::AddI, const_first: false }.rewrite(rw, op)
    }

    #[rewrite(arith::AddI, benefit = 2, name = "AddISubConstantRHS")]
    fn add_i_sub_constant_rhs<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::AddI<'a>) -> bool {
        Combine { inner: |b, v| b.def_of::<arith::SubI>(v), inner_const_first: false, const_on_lhs: false, fold: ConstFold::Sub10, merge_flags: true, new: IntBin::AddI, const_first: false }.rewrite(rw, op)
    }

    #[rewrite(arith::AddI, benefit = 2, name = "AddISubConstantLHS")]
    fn add_i_sub_constant_lhs<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::AddI<'a>) -> bool {
        Combine { inner: |b, v| b.def_of::<arith::SubI>(v), inner_const_first: true, const_on_lhs: false, fold: ConstFold::Add, merge_flags: true, new: IntBin::SubI, const_first: true }.rewrite(rw, op)
    }

    #[rewrite(arith::MulI, benefit = 2)]
    fn mul_i_mul_i_constant<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::MulI<'a>) -> bool {
        Combine { inner: |b, v| b.def_of::<arith::MulI>(v), inner_const_first: false, const_on_lhs: false, fold: ConstFold::Mul, merge_flags: true, new: IntBin::MulI, const_first: false }.rewrite(rw, op)
    }

    #[rewrite(arith::SubI, benefit = 2, name = "SubIRHSAddConstant")]
    fn sub_irhs_add_constant<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::SubI<'a>) -> bool {
        Combine { inner: |b, v| b.def_of::<arith::AddI>(v), inner_const_first: false, const_on_lhs: false, fold: ConstFold::Sub01, merge_flags: false, new: IntBin::AddI, const_first: false }.rewrite(rw, op)
    }

    #[rewrite(arith::SubI, benefit = 2, name = "SubILHSAddConstant")]
    fn sub_ilhs_add_constant<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::SubI<'a>) -> bool {
        Combine { inner: |b, v| b.def_of::<arith::AddI>(v), inner_const_first: false, const_on_lhs: true, fold: ConstFold::Sub10, merge_flags: true, new: IntBin::SubI, const_first: true }.rewrite(rw, op)
    }

    #[rewrite(arith::SubI, benefit = 2, name = "SubIRHSSubConstantRHS")]
    fn sub_irhs_sub_constant_rhs<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::SubI<'a>) -> bool {
        Combine { inner: |b, v| b.def_of::<arith::SubI>(v), inner_const_first: false, const_on_lhs: false, fold: ConstFold::Add, merge_flags: true, new: IntBin::SubI, const_first: false }.rewrite(rw, op)
    }

    #[rewrite(arith::SubI, benefit = 2, name = "SubIRHSSubConstantLHS")]
    fn sub_irhs_sub_constant_lhs<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::SubI<'a>) -> bool {
        Combine { inner: |b, v| b.def_of::<arith::SubI>(v), inner_const_first: true, const_on_lhs: false, fold: ConstFold::Sub01, merge_flags: true, new: IntBin::SubI, const_first: true }.rewrite(rw, op)
    }

    #[rewrite(arith::SubI, benefit = 2, name = "SubILHSSubConstantRHS")]
    fn sub_ilhs_sub_constant_rhs<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::SubI<'a>) -> bool {
        Combine { inner: |b, v| b.def_of::<arith::SubI>(v), inner_const_first: false, const_on_lhs: true, fold: ConstFold::Add, merge_flags: true, new: IntBin::SubI, const_first: true }.rewrite(rw, op)
    }

    #[rewrite(arith::SubI, benefit = 2, name = "SubILHSSubConstantLHS")]
    fn sub_ilhs_sub_constant_lhs<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::SubI<'a>) -> bool {
        Combine { inner: |b, v| b.def_of::<arith::SubI>(v), inner_const_first: true, const_on_lhs: true, fold: ConstFold::Sub10, merge_flags: true, new: IntBin::AddI, const_first: false }.rewrite(rw, op)
    }

    #[rewrite(arith::XOrI, benefit = 2)]
    fn x_or_i_x_or_i_constant<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::XOrI<'a>) -> bool {
        Combine { inner: |b, v| b.def_of::<arith::XOrI>(v), inner_const_first: false, const_on_lhs: false, fold: ConstFold::Xor, merge_flags: false, new: IntBin::XOrI, const_first: false }.rewrite(rw, op)
    }

    #[rewrite(arith::AndI, benefit = 2)]
    fn and_i_and_i_constant<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::AndI<'a>) -> bool {
        Combine { inner: |b, v| b.def_of::<arith::AndI>(v), inner_const_first: false, const_on_lhs: false, fold: ConstFold::And, merge_flags: false, new: IntBin::AndI, const_first: false }.rewrite(rw, op)
    }

    #[rewrite(arith::OrI, benefit = 2)]
    fn or_i_or_i_constant<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::OrI<'a>) -> bool {
        Combine { inner: |b, v| b.def_of::<arith::OrI>(v), inner_const_first: false, const_on_lhs: false, fold: ConstFold::Or, merge_flags: false, new: IntBin::OrI, const_first: false }.rewrite(rw, op)
    }

    #[rewrite(arith::SubUIExtended, name = "SubUIExtendedToSubI")]
    fn sub_ui_extended_to_sub_i<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::SubUIExtended<'a>) -> bool {
        extended_to_plain(rw, op, IntBin::SubI)
    }

    #[rewrite(arith::SIToFP, benefit = 2, name = "SIToFPOfExtSI")]
    fn si_to_fp_of_ext_si<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::SIToFP<'a>) -> bool {
        collapse(rw, op, |b, v| b.def_of::<arith::ExtSI>(v), Some(Cast::SIToFP))
    }

    #[rewrite(arith::SIToFP, benefit = 2, name = "SIToFPOfExtUI")]
    fn si_to_fp_of_ext_ui<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::SIToFP<'a>) -> bool {
        collapse(rw, op, |b, v| b.def_of::<arith::ExtUI>(v), Some(Cast::UIToFP))
    }

    #[rewrite(arith::UIToFP, benefit = 2, name = "UIToFPOfExtUI")]
    fn ui_to_fp_of_ext_ui<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::UIToFP<'a>) -> bool {
        collapse(rw, op, |b, v| b.def_of::<arith::ExtUI>(v), Some(Cast::UIToFP))
    }

    #[rewrite(arith::SubF, name = "SubFOfNegZero")]
    fn sub_f_of_neg_zero<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::SubF<'a>) -> bool {
        let b = &*rw.body;
        let (c, x) = b.operands2(op);
        if b[op].get("roundingmode").is_some() {
            return false;
        }
        let neg_zero = b.constant_of(c).and_then(|a| Const::try_from(&a).ok()).and_then(|k| k.as_float()).is_some_and(|f| f.is_zero() && f.is_negative());
        if !neg_zero {
            return false;
        }
        let fmf = b[op].get("fastmath");
        let ty = rw.body.result_ty(op);
        rw.replace_by(op, arith::NegF { operand: x, fastmath: fmf, result: ty, ..Default::default() });
        true
    }

    #[rewrite(arith::XOrI, benefit = 3, name = "XOrIOfExtUI")]
    fn x_or_i_of_ext_ui<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::XOrI<'a>) -> bool {
        hoist_ext(rw, op, IntBin::XOrI, true, Nneg::Both)
    }

    #[rewrite(arith::XOrI, benefit = 3, name = "XOrIOfExtSI")]
    fn x_or_i_of_ext_si<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::XOrI<'a>) -> bool {
        hoist_ext(rw, op, IntBin::XOrI, false, Nneg::Both)
    }

    #[rewrite(arith::AndI, benefit = 3, name = "AndOfExtUI")]
    fn and_of_ext_ui<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::AndI<'a>) -> bool {
        hoist_ext(rw, op, IntBin::AndI, true, Nneg::Either)
    }

    #[rewrite(arith::AndI, benefit = 3, name = "AndOfExtSI")]
    fn and_of_ext_si<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::AndI<'a>) -> bool {
        hoist_ext(rw, op, IntBin::AndI, false, Nneg::Either)
    }

    #[rewrite(arith::OrI, benefit = 3, name = "OrOfExtUI")]
    fn or_of_ext_ui<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::OrI<'a>) -> bool {
        hoist_ext(rw, op, IntBin::OrI, true, Nneg::Both)
    }

    #[rewrite(arith::OrI, benefit = 3, name = "OrOfExtSI")]
    fn or_of_ext_si<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::OrI<'a>) -> bool {
        hoist_ext(rw, op, IntBin::OrI, false, Nneg::Both)
    }

    #[rewrite(arith::IndexCast, benefit = 2, name = "IndexCastOfExtSI")]
    fn index_cast_of_ext_si<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::IndexCast<'a>) -> bool {
        collapse(rw, op, |b, v| b.def_of::<arith::ExtSI>(v), Some(Cast::IndexCast))
    }

    #[rewrite(arith::IndexCastUI, benefit = 2, name = "IndexCastUIOfExtUI")]
    fn index_cast_ui_of_ext_ui<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::IndexCastUI<'a>) -> bool {
        collapse(rw, op, |b, v| b.def_of::<arith::ExtUI>(v), Some(Cast::IndexCastUI))
    }

    #[rewrite(arith::Bitcast, benefit = 2)]
    fn bitcast_of_bitcast<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::Bitcast<'a>) -> bool {
        collapse(rw, op, |b, v| b.def_of::<arith::Bitcast>(v), Some(Cast::Bitcast))
    }

    #[rewrite(arith::ExtSI, benefit = 2, name = "ExtSIOfExtUI")]
    fn ext_si_of_ext_ui<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::ExtSI<'a>) -> bool {
        collapse(rw, op, |b, v| b.def_of::<arith::ExtUI>(v), Some(Cast::ExtUI))
    }

    #[rewrite(arith::AddI, benefit = 2)]
    fn add_i_mul_negative_one_rhs<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::AddI<'a>) -> bool {
        let b = &*rw.body;
        let (x, m) = b.operands2(op);
        let Some(mul) = b.def_of::<arith::MulI>(m) else { return false };
        let (y, c) = b.operands2(mul);
        if !b.splat_int(c).is_some_and(ApInt::is_all_ones) {
            return false;
        }
        let mut locs = vec![op];
        locs.extend(rw.body.def_op(c));
        rw.fuse_locs(&locs);
        { rw.replace_by(op, arith::SubI { lhs: x, rhs: y, result: rw.body.result_ty(op), ..Default::default() }); true }
    }

    #[rewrite(arith::AddI, benefit = 2)]
    fn add_i_mul_negative_one_lhs<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::AddI<'a>) -> bool {
        let b = &*rw.body;
        let (m, y) = b.operands2(op);
        let Some(mul) = b.def_of::<arith::MulI>(m) else { return false };
        let (x, c) = b.operands2(mul);
        if !b.splat_int(c).is_some_and(ApInt::is_all_ones) {
            return false;
        }
        let mut locs = vec![op];
        locs.extend(rw.body.def_op(c));
        rw.fuse_locs(&locs);
        { rw.replace_by(op, arith::SubI { lhs: y, rhs: x, result: rw.body.result_ty(op), ..Default::default() }); true }
    }

    #[rewrite(arith::SubI, benefit = 2, name = "SubISubILHSRHSLHS")]
    fn sub_i_sub_ilhsrhslhs<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::SubI<'a>) -> bool {
        let b = &*rw.body;
        let (s, x2) = b.operands2(op);
        let Some(sub) = b.def_of::<arith::SubI>(s) else { return false };
        let (x, y) = b.operands2(sub);
        if x != x2 {
            return false;
        }
        let ty = b[y].ty.clone();
        let Some(zero) = Folder::zero_attr(&ty) else { return false };
        let flags = overflow_attr(overflow(b[sub].get("overflowFlags").as_ref()) & overflow(b[op].get("overflowFlags").as_ref()));
        rw.fuse_locs(&[op, sub]);
        rw.set_before(op);
        let c = rw.constant(zero, ty);
        {
            let t = rw.body.result_ty(op);
            rw.replace_by(op, arith::SubI { lhs: c, rhs: y, overflow_flags: Some(flags), result: t, ..Default::default() });
            true
        }
    }

    #[rewrite(arith::AddUIExtended, name = "AddUIExtendedToAddI")]
    fn add_ui_extended_to_add_i<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::AddUIExtended<'a>) -> bool {
        extended_to_plain(rw, op, IntBin::AddI)
    }

    #[rewrite(arith::MulSIExtended, name = "MulSIExtendedToMulI")]
    fn mul_si_extended_to_mul_i<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::MulSIExtended<'a>) -> bool {
        extended_to_plain(rw, op, IntBin::MulI)
    }

    #[rewrite(arith::MulUIExtended, name = "MulUIExtendedToMulI")]
    fn mul_ui_extended_to_mul_i<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::MulUIExtended<'a>) -> bool {
        extended_to_plain(rw, op, IntBin::MulI)
    }

    #[rewrite(arith::MulSIExtended, name = "MulSIExtendedRHSOne")]
    fn mul_si_extended_rhs_one<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::MulSIExtended<'a>) -> bool {
        let b = &*rw.body;
        let (x, c) = b.operands2(op);
        if !b.splat_int(c).is_some_and(|v| v.is_one() && !v.is_negative() && v.width > 1) {
            return false;
        }
        let ty = b[x].ty.clone();
        let Some(zero) = Folder::zero_attr(&ty) else { return false };
        let i1 = ty.with_element(Type::I1);
        rw.set_before(op);
        let z = rw.constant(zero, ty.clone());
        let cmp = rw.put(arith::CmpI { predicate: arith::CmpIPredicate::try_from(SLT).expect("case"), lhs: x, rhs: z, ty: ty.clone(), result: i1.clone(), ..Default::default() });
        let ext = rw.put(arith::ExtSI { input: cmp, in_ty: i1, out: ty, ..Default::default() });
        rw.replace_op(op, &[x, ext]);
        true
    }

    #[rewrite(arith::XOrI, benefit = 2)]
    fn x_or_i_not_cmp_i<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::XOrI<'a>) -> bool {
        let b = &*rw.body;
        let (l, r) = b.operands2(op);
        let Some(cmp) = b.def_of::<arith::CmpI>(l) else { return false };
        if !b.int_attr(r).is_some_and(|(v, t)| v.is_one() && matches!(t, Type::Integer { width: 1, .. })) {
            return false;
        }
        let Some(p) = pred_of(b[cmp].get("predicate").as_ref()) else { return false };
        let inverted = match p {
            EQ => NE,
            NE => EQ,
            SLT => SGE,
            SLE => SGT,
            SGT => SLE,
            SGE => SLT,
            ULT => UGE,
            ULE => UGT,
            UGT => ULE,
            _ => ULT,
        };
        let (a, c) = b.operands2(cmp);
        rw.fuse_locs(&[op, cmp]);
        {
            let (ty, rt) = (rw.body[a].ty.clone(), rw.body.result_ty(op));
            rw.replace_by(op, arith::CmpI { predicate: arith::CmpIPredicate::try_from(inverted).expect("case"), lhs: a, rhs: c, ty, result: rt, ..Default::default() });
            true
        }
    }

    #[rewrite(arith::CmpI, benefit = 3, name = "CmpIExtSI")]
    fn cmp_i_ext_si<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::CmpI<'a>) -> bool {
        cmpi_of_ext(rw, op, |b, v| b.def_of::<arith::ExtSI>(v))
    }

    #[rewrite(arith::CmpI, benefit = 3, name = "CmpIExtUI")]
    fn cmp_i_ext_ui<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::CmpI<'a>) -> bool {
        cmpi_of_ext(rw, op, |b, v| b.def_of::<arith::ExtUI>(v))
    }

    #[rewrite(arith::Select, benefit = 2)]
    fn select_not_cond<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::Select<'a>) -> bool {
        let b = &*rw.body;
        let (c, t, f) = (b[op].operands()[0], b[op].operands()[1], b[op].operands()[2]);
        let Some(xor) = b.def_of::<arith::XOrI>(c) else { return false };
        let (p, ones) = b.operands2(xor);
        if !b.int_attr(ones).is_some_and(|(v, _)| v.is_all_ones()) {
            return false;
        }
        let mut locs = vec![op];
        locs.extend(rw.body.def_op(ones));
        rw.fuse_locs(&locs);
        { rw.replace_by(op, arith::Select { condition: p, true_value: f, false_value: t, condition_ty: rw.body[p].ty.clone(), result: rw.body.result_ty(op), ..Default::default() }); true }
    }

    #[rewrite(arith::Select, benefit = 2)]
    fn redundant_select_false<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::Select<'a>) -> bool {
        let b = &*rw.body;
        let (p, a, s) = (b[op].operands()[0], b[op].operands()[1], b[op].operands()[2]);
        let Some(inner) = b.def_of::<arith::Select>(s) else { return false };
        if b[inner].operands()[0] != p {
            return false;
        }
        let c = b[inner].operands()[2];
        rw.fuse_locs(&[op, inner]);
        { rw.replace_by(op, arith::Select { condition: p, true_value: a, false_value: c, condition_ty: rw.body[p].ty.clone(), result: rw.body.result_ty(op), ..Default::default() }); true }
    }

    #[rewrite(arith::Select, benefit = 2)]
    fn redundant_select_true<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::Select<'a>) -> bool {
        let b = &*rw.body;
        let (p, s, c) = (b[op].operands()[0], b[op].operands()[1], b[op].operands()[2]);
        let Some(inner) = b.def_of::<arith::Select>(s) else { return false };
        if b[inner].operands()[0] != p {
            return false;
        }
        let a = b[inner].operands()[1];
        rw.fuse_locs(&[op, inner]);
        { rw.replace_by(op, arith::Select { condition: p, true_value: a, false_value: c, condition_ty: rw.body[p].ty.clone(), result: rw.body.result_ty(op), ..Default::default() }); true }
    }

    #[rewrite(arith::Select)]
    fn select_i1_to_not<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::Select<'a>) -> bool {
        let b = &*rw.body;
        let (p, t, f) = (b[op].operands()[0], b[op].operands()[1], b[op].operands()[2]);
        let i1 = |v: ValueId, want: bool| b.int_attr(v).is_some_and(|(x, ty)| matches!(ty, Type::Integer { width: 1, .. }) && x.is_one() == want);
        if !i1(t, false) || !i1(f, true) {
            return false;
        }
        rw.set_before(op);
        let one = rw.constant(Attribute::Bool(true), Type::I1);
        { rw.replace_by(op, arith::XOrI { lhs: p, rhs: one, result: rw.body.result_ty(op), ..Default::default() }); true }
    }

    #[rewrite(arith::Select, benefit = 2, name = "SelectCmpIToMinMax")]
    fn select_cmp_i_to_min_max<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::Select<'a>) -> bool {
        let b = &*rw.body;
        let (c, t, f) = (b[op].operands()[0], b[op].operands()[1], b[op].operands()[2]);
        let Some(cmp) = b.def_of::<arith::CmpI>(c) else { return false };
        let (x, y) = b.operands2(cmp);
        let Some(p) = pred_of(b[cmp].get("predicate").as_ref()) else { return false };
        // (min, signed) of the select as the compare reads
        let (min, signed) = match p {
            SLT | SLE => (true, true),
            SGT | SGE => (false, true),
            ULT | ULE => (true, false),
            UGT | UGE => (false, false),
            _ => return false,
        };
        let min = if (t, f) == (x, y) {
            min
        } else if (t, f) == (y, x) {
            !min
        } else {
            return false;
        };
        rw.fuse_locs(&[op, cmp]);
        let ty = rw.body.result_ty(op);
        let new: Boxed<'_> = match (min, signed) {
            (true, true) => alloc::boxed::Box::new(arith::MinSI { lhs: x, rhs: y, result: ty, ..Default::default() }),
            (false, true) => alloc::boxed::Box::new(arith::MaxSI { lhs: x, rhs: y, result: ty, ..Default::default() }),
            (true, false) => alloc::boxed::Box::new(arith::MinUI { lhs: x, rhs: y, result: ty, ..Default::default() }),
            (false, false) => alloc::boxed::Box::new(arith::MaxUI { lhs: x, rhs: y, result: ty, ..Default::default() }),
        };
        rw.replace_new(op, new)
    }

    #[rewrite(arith::Select, name = "SelectToExtUI")]
    fn select_to_ext_ui<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::Select<'a>) -> bool {
        let b = &*rw.body;
        let ty = b[b[op].results[0]].ty.clone();
        if !matches!(ty, Type::Integer { width, .. } if width != 1) {
            return false;
        }
        let (c, t, f) = (b[op].operands()[0], b[op].operands()[1], b[op].operands()[2]);
        let is = |v: ValueId, one: bool| b.splat_int(v).is_some_and(|x| if one { x.is_one() } else { x.is_zero() });
        if is(t, true) && is(f, false) {
            return { rw.replace_by(op, arith::ExtUI { input: c, in_ty: rw.body[c].ty.clone(), out: rw.body.result_ty(op), ..Default::default() }); true };
        }
        if is(t, false) && is(f, true) {
            let cty = b[c].ty.clone();
            rw.set_before(op);
            let one = rw.constant(Const::int(ApInt::new(1, 1), cty.clone()).into(), cty.clone());
            let x = { rw.set_before(op); rw.put(arith::XOrI { lhs: c, rhs: one, result: cty, ..Default::default() }) };
            return { rw.replace_by(op, arith::ExtUI { input: x, in_ty: rw.body[x].ty.clone(), out: rw.body.result_ty(op), ..Default::default() }); true };
        }
        false
    }

    #[rewrite(arith::TruncI, benefit = 2, name = "TruncIExtSIToExtSI")]
    fn trunc_i_ext_si_to_ext_si<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::TruncI<'a>) -> bool {
        trunc_of_ext(rw, op, false)
    }

    #[rewrite(arith::TruncI, benefit = 2, name = "TruncIExtUIToExtUI")]
    fn trunc_i_ext_ui_to_ext_ui<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::TruncI<'a>) -> bool {
        trunc_of_ext(rw, op, true)
    }

    #[rewrite(arith::TruncI, benefit = 2, name = "TruncIShrSIToTrunciShrUI")]
    fn trunc_i_shr_si_to_trunci_shr_ui<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::TruncI<'a>) -> bool {
        let b = &*rw.body;
        let Some(shr) = b.def_of::<arith::ShRSI>(b[op].operands()[0]) else { return false };
        let (x, c) = b.operands2(shr);
        let Some(attr) = b.constant_of(c) else { return false };
        let Some(amount) = b.splat_int(c) else { return false };
        if b.elem_width(x) - b.elem_width(b[op].results[0]) != amount.signed() as i64 {
            return false;
        }
        let exact = b[shr].get("isExact").is_some();
        let flags = b[op].get("overflowFlags");
        let (xty, cty) = (b[x].ty.clone(), b[c].ty.clone());
        let mut locs = vec![op];
        locs.extend(rw.body.def_op(c));
        rw.fuse_locs(&locs);
        rw.set_before(op);
        let c2 = rw.constant(attr, cty);
        let s = rw.put(arith::ShRUI { lhs: x, rhs: c2, is_exact: exact, result: xty.clone(), ..Default::default() });
        let rt = rw.body.result_ty(op);
        rw.replace_by(op, arith::TruncI { input: s, overflow_flags: flags, in_ty: xty, out: rt, ..Default::default() });
        true
    }

    #[rewrite(arith::TruncF, benefit = 2, name = "TruncFSIToFPToSIToFP")]
    fn trunc_fsi_to_fp_to_si_to_fp<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::TruncF<'a>) -> bool {
        truncf_of_itofp(rw, op, false)
    }

    #[rewrite(arith::TruncF, benefit = 2, name = "TruncFUIToFPToUIToFP")]
    fn trunc_fui_to_fp_to_ui_to_fp<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::TruncF<'a>) -> bool {
        truncf_of_itofp(rw, op, true)
    }

    #[rewrite(arith::MulF, benefit = 3)]
    fn mul_f_of_neg_f<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::MulF<'a>) -> bool {
        negf_pair(rw, op, true)
    }

    #[rewrite(arith::DivF, benefit = 3)]
    fn div_f_of_neg_f<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::DivF<'a>) -> bool {
        negf_pair(rw, op, false)
    }

    #[rewrite(arith::CmpF, name = "CmpFIntToFPConst")]
    fn cmp_f_int_to_fp_const<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, _: arith::CmpF<'a>) -> bool {
        cmpf_int_to_fp_const(rw, op)
    }
}

fn extended_to_plain(rw: &mut Rewriter<'_, '_>, op: OpId, plain: IntBin) -> bool {
    let b = &*rw.body;
    if !b[b[op].results[1]].uses.is_empty() {
        return false;
    }
    let (x, y) = b.operands2(op);
    let ty = b[b[op].results[0]].ty.clone();
    rw.set_before(op);
    let n = rw.emit_box(plain.op(x, y, overflow_attr(0), ty));
    let n = rw.body[n].results[0];
    rw.replace_op(op, &[n, x]);
    true
}

fn cmpi_of_ext(rw: &mut Rewriter<'_, '_>, op: OpId, ext: Find) -> bool {
    let b = &*rw.body;
    let (l, r) = b.operands2(op);
    let (Some(el), Some(er)) = (ext(b, l), ext(b, r)) else { return false };
    let (a, c) = (b[el].operands()[0], b[er].operands()[0]);
    let pred = b[op].get("predicate");
    if b[a].ty != b[c].ty || !matches!(pred_of(pred.as_ref()), Some(EQ | NE)) {
        return false;
    }
    rw.fuse_locs(&[op, el, er]);
    {
        let (ty, rt) = (rw.body[a].ty.clone(), rw.body.result_ty(op));
        let p = pred_of(pred.as_ref()).and_then(|p| arith::CmpIPredicate::try_from(p).ok()).expect("predicate");
        rw.replace_by(op, arith::CmpI { predicate: p, lhs: a, rhs: c, ty, result: rt, ..Default::default() });
        true
    }
}

/// `trunci(ext(x))` to `ext(x)` of the narrower type, the extension unsigned or not
fn trunc_of_ext(rw: &mut Rewriter<'_, '_>, op: OpId, unsigned: bool) -> bool {
    let b = &*rw.body;
    let x0 = b[op].operands()[0];
    let Some(e) = (if unsigned { b.def_of::<arith::ExtUI>(x0) } else { b.def_of::<arith::ExtSI>(x0) }) else { return false };
    let x = b[e].operands()[0];
    let (we, wt, wx) = (b.elem_width(b[e].results[0]), b.elem_width(b[op].results[0]), b.elem_width(x));
    if !(we > wt && wt > 0 && wt > wx && wx > 0) {
        return false;
    }
    let nneg = b[e].get("nonNeg").is_some();
    rw.fuse_locs(&[op, e]);
    let (xt, rt) = (rw.body[x].ty.clone(), rw.body.result_ty(op));
    let new: Boxed<'_> = if unsigned { alloc::boxed::Box::new(arith::ExtUI { input: x, non_neg: nneg, in_ty: xt, out: rt, ..Default::default() }) } else { alloc::boxed::Box::new(arith::ExtSI { input: x, in_ty: xt, out: rt, ..Default::default() }) };
    rw.replace_new(op, new)
}

/// `truncf(itofp(x))` to `itofp(x)` of the narrower type, the conversion unsigned or not
fn truncf_of_itofp(rw: &mut Rewriter<'_, '_>, op: OpId, unsigned: bool) -> bool {
    let b = &*rw.body;
    let x0 = b[op].operands()[0];
    let Some(fp) = (if unsigned { b.def_of::<arith::UIToFP>(x0) } else { b.def_of::<arith::SIToFP>(x0) }) else { return false };
    if b[op].get("roundingmode").is_some() {
        return false;
    }
    let x = b[fp].operands()[0];
    let nneg = b[fp].get("nonNeg").is_some();
    rw.fuse_locs(&[op, fp]);
    let (xt, rt) = (rw.body[x].ty.clone(), rw.body.result_ty(op));
    let new: Boxed<'_> = if unsigned { alloc::boxed::Box::new(arith::UIToFP { input: x, non_neg: nneg, in_ty: xt, out: rt, ..Default::default() }) } else { alloc::boxed::Box::new(arith::SIToFP { input: x, in_ty: xt, out: rt, ..Default::default() }) };
    rw.replace_new(op, new)
}

/// `op(negf(x), negf(y))` to `op(x, y)`, `op` a mulf (`mul`) or a divf
fn negf_pair(rw: &mut Rewriter<'_, '_>, op: OpId, mul: bool) -> bool {
    let b = &*rw.body;
    let (l, r) = b.operands2(op);
    let (Some(nl), Some(nr)) = (b.def_of::<arith::NegF>(l), b.def_of::<arith::NegF>(r)) else { return false };
    let (x, y) = (b[nl].operands()[0], b[nr].operands()[0]);
    if b[x].ty != b[y].ty || b[op].get("roundingmode").is_some() {
        return false;
    }
    let fmf = b[op].get("fastmath");
    rw.fuse_locs(&[op, nl, nr]);
    let ty = rw.body.result_ty(op);
    let new: Boxed<'_> = if mul { alloc::boxed::Box::new(arith::MulF { lhs: x, rhs: y, fastmath: fmf, result: ty, ..Default::default() }) } else { alloc::boxed::Box::new(arith::DivF { lhs: x, rhs: y, fastmath: fmf, result: ty, ..Default::default() }) };
    rw.replace_new(op, new)
}

fn cmpf_int_to_fp_const(rw: &mut Rewriter<'_, '_>, op: OpId) -> bool {
    let b = &*rw.body;
    let (l, r) = b.operands2(op);
    let Some(rc) = b.constant_of(r).and_then(|a| Const::try_from(&a).ok()).filter(|c| !c.elements) else { return false };
    let Some(rhs) = rc.as_float() else { return false };
    if rhs.is_nan() {
        return false;
    }
    let Type::Float(fk) = b[r].ty else { return false };
    let mantissa: i32 = match fk {
        FloatKind::F16 => 11,
        FloatKind::BF16 => 8,
        FloatKind::TF32 => 11,
        FloatKind::F32 => 24,
        FloatKind::F64 => 53,
        _ => return false,
    };
    let (unsigned, x) = if let Some(si) = b.def_of::<arith::SIToFP>(l) {
        (false, b[si].operands()[0])
    } else if let Some(ui) = b.def_of::<arith::UIToFP>(l) {
        (true, b[ui].operands()[0])
    } else {
        return false;
    };
    let Type::Integer { width, .. } = b[x].ty else { return false };
    if width > 64 {
        return false;
    }
    let value_bits = if unsigned { width } else { width - 1 } as i32;
    if width as i32 > mantissa {
        let v = rhs.to_f64();
        if v.is_infinite() {
            let max_exp = match fk {
                FloatKind::F16 => 15,
                FloatKind::BF16 | FloatKind::TF32 | FloatKind::F32 => 127,
                _ => 1023,
            };
            if max_exp < value_bits {
                return false;
            }
        } else if v != 0.0 {
            let bits = v.abs().to_bits();
            let exp = match (bits >> 52) as i32 {
                0 => 63 - bits.leading_zeros() as i32 - 1074,
                e => e - 1023,
            };
            if mantissa <= exp && exp <= value_bits {
                return false;
            }
        }
    }
    let Some(fpred) = pred_of(b[op].get("predicate").as_ref()) else { return false };
    let constant = |rw: &mut Rewriter<'_, '_>, v: bool| {
        let t = rw.replace_by(op, arith::Constant { value: Attribute::Bool(v), result: Type::I1, ..Default::default() });
        let _ = t;
        true
    };
    let mut pred = match fpred {
        7 => return constant(rw, true),
        14 => return constant(rw, false),
        1 | 8 => EQ,
        2 | 9 => if unsigned { UGT } else { SGT },
        3 | 10 => if unsigned { UGE } else { SGE },
        4 | 11 => if unsigned { ULT } else { SLT },
        5 | 12 => if unsigned { ULE } else { SLE },
        6 | 13 => NE,
        _ => return false,
    };
    let to_f = |i: ApInt, signed: bool| -> f64 {
        let x = if signed { i.signed() as f64 } else { i.unsigned() as f64 };
        ApFloat::from_f64(fk, x).map_or(x, ApFloat::to_f64)
    };
    let rv = rhs.to_f64();
    let w = width;
    if !unsigned {
        if to_f(ApInt::signed_max(w), true) < rv {
            return constant(rw, matches!(pred, NE | SLT | SLE));
        }
        if to_f(ApInt::signed_min(w), true) > rv {
            return constant(rw, matches!(pred, NE | SGT | SGE));
        }
    } else {
        if to_f(ApInt::all_ones(w), false) < rv {
            return constant(rw, matches!(pred, NE | ULT | ULE));
        }
        if 0.0 > rv {
            return constant(rw, matches!(pred, NE | UGT | UGE));
        }
    }
    let t = libm::trunc(rv);
    let fits = if unsigned { t >= 0.0 && t < libm::ldexp(1.0, w as i32) } else { t >= -libm::ldexp(1.0, w as i32 - 1) && t < libm::ldexp(1.0, w as i32 - 1) };
    if !fits {
        return false;
    }
    let rhs_int = ApInt::new(w, t as i128);
    if rv != 0.0 && to_f(rhs_int, !unsigned) != rv {
        let neg = rhs.is_negative();
        match pred {
            NE => return constant(rw, true),
            EQ => return constant(rw, false),
            ULE if neg => return constant(rw, false),
            SLE if neg => pred = SLT,
            ULT if neg => return constant(rw, false),
            ULT => pred = ULE,
            SLT if !neg => pred = SLE,
            UGT if neg => return constant(rw, true),
            SGT if neg => pred = SGE,
            UGE if neg => return constant(rw, true),
            UGE => pred = UGT,
            SGE if !neg => pred = SGT,
            _ => {}
        }
    }
    let ity = b[x].ty.clone();
    rw.set_before(op);
    let c = rw.constant(Const::int(rhs_int, ity.clone()).into(), ity);
    {
        let (ty, rt) = (rw.body[x].ty.clone(), rw.body.result_ty(op));
        rw.replace_by(op, arith::CmpI { predicate: arith::CmpIPredicate::try_from(pred).expect("case"), lhs: x, rhs: c, ty, result: rt, ..Default::default() });
        true
    }
}

impl ArithCanon {
    pub fn materialize<'a>(value: &Attribute<'a>, ty: &Type<'a>) -> Option<alloc::boxed::Box<dyn mlirformat::Op<'a> + 'a>> {
        if value.is_poison() {
            return Some(alloc::boxed::Box::new(mlirformat::ub::PoisonOp { value: Some(value.clone()), result: ty.clone(), ..Default::default() }));
        }
        let typed = match value {
            Attribute::Bool(_) => Some(Type::I1),
            Attribute::Int { ty, .. } | Attribute::Float { ty, .. } => ty.clone(),
            Attribute::Builtin { name, ty, .. } if matches!(&**name, "dense" | "dense_resource" | "sparse") => ty.clone(),
            _ => None,
        }?;
        if typed != *ty || matches!(ty.element_type(), Type::Integer { signedness, .. } if *signedness != mlirformat::Signedness::Signless) {
            return None;
        }
        Some(alloc::boxed::Box::new(arith::Constant { value: value.clone(), result: ty.clone(), ..Default::default() }))
    }

    pub fn canonicalization(set: &mut crate::PatternSet) {
        set.add(AddIAddConstant).add(AddISubConstantRHS).add(AddISubConstantLHS).add(AddIMulNegativeOneRhs).add(AddIMulNegativeOneLhs);
        set.add(AddUIExtendedToAddI);
        set.add(SubUIExtendedToSubI);
        set.add(SubIRHSAddConstant).add(SubILHSAddConstant).add(SubIRHSSubConstantRHS).add(SubIRHSSubConstantLHS).add(SubILHSSubConstantRHS).add(SubILHSSubConstantLHS).add(SubISubILHSRHSLHS);
        set.add(MulIMulIConstant);
        set.add(MulSIExtendedToMulI).add(MulSIExtendedRHSOne);
        set.add(MulUIExtendedToMulI);
        set.add(XOrIXOrIConstant).add(XOrINotCmpI).add(XOrIOfExtUI).add(XOrIOfExtSI);
        set.add(SubFOfNegZero);
        set.add(MulFOfNegF);
        set.add(DivFOfNegF);
        set.add(ExtSIOfExtUI);
        set.add(TruncIExtSIToExtSI).add(TruncIExtUIToExtUI).add(TruncIShrSIToTrunciShrUI);
        set.add(TruncFSIToFPToSIToFP).add(TruncFUIToFPToUIToFP);
        set.add(AndIAndIConstant).add(AndOfExtUI).add(AndOfExtSI);
        set.add(OrIOrIConstant).add(OrOfExtUI).add(OrOfExtSI);
        set.add(UIToFPOfExtUI);
        set.add(SIToFPOfExtSI).add(SIToFPOfExtUI);
        set.add(IndexCastOfExtSI);
        set.add(IndexCastUIOfExtUI);
        set.add(BitcastOfBitcast);
        set.add(CmpIExtSI).add(CmpIExtUI);
        set.add(CmpFIntToFPConst);
        set.add(RedundantSelectFalse).add(RedundantSelectTrue).add(SelectNotCond).add(SelectI1ToNot).add(SelectCmpIToMinMax).add(SelectToExtUI);
    }
}
