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
