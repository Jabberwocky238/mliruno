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
