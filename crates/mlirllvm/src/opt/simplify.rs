//! What an instruction simplifies to without making a new one (LLVM's `InstructionSimplify`):
//! a constant, or one of the values there are.
//!
//! What it does of LLVM's: constant folding ([`super::fold`]); each instruction's identities
//! (`x + 0`, `x - x`, `x & x`, `x * undef`, `x udiv 1`, a shift by 0 or out of range, `i1`
//! compares, `select` of a constant or of equal arms, a cast of a cast back, `gep p, 0`,
//! `freeze` of what is never poison, `extractvalue` of an `insertvalue`); reassociation of an
//! associative operation (`(a + b) + c`); a binary operation on the arms of a `select`
//! (`threadBinOpOverSelect`) or the incoming values of a `phi` (`threadBinOpOverPHI`); a
//! `phi` of one value. Not (yet): known bits, ranges,
//! a dominating condition.

use alloc::vec::Vec;

use super::dom::DomTree;
use super::fold;
use super::poison::Facts;
use crate::ir::{
    BinOp, CastOp, ConstKind, Constant, Flags, Function, IPred, Inst, InstId, Op, Type, Value,
    truncate,
};

/// LLVM's `RecursionLimit`.
pub(super) const RECURSION: u32 = 3;

/// What simplification asks of: a function, its dominator tree, the instruction being
/// simplified.
pub struct Query<'q> {
    pub f: &'q Function,
    pub dt: &'q DomTree,
    pub at: InstId,
}

/// The value `i` is, if a simpler one (LLVM's `simplifyInstruction`).
pub fn simplify(q: &Query<'_>, i: InstId) -> Option<Value> {
    let inst = q.f.inst(i);
    if fold::wide_inst(q.f, inst) {
        return None;
    }
    let a = &inst.args;
    match &inst.op {
        Op::Bin(op, flags) => q.bin(*op, a[0].clone(), a[1].clone(), *flags, RECURSION),
        Op::FNeg(_) => a[0].as_const().and_then(fold::fneg).map(Value::Const),
        Op::ICmp(pred, _) => q.icmp(*pred, a[0].clone(), a[1].clone(), RECURSION),
        Op::FCmp(pred, _) => match (a[0].as_const(), a[1].as_const()) {
            (Some(x), Some(y)) => fold::fcmp(*pred, x, y).map(Value::Const),
            _ => None,
        },
        Op::Select(_) => q.select(&a[0], &a[1], &a[2]),
        Op::Cast(op, _) => q.cast(*op, &a[0], &inst.ty),
        Op::Gep { .. } => q.gep(inst),
        Op::Phi { .. } => q.phi(i),
        Op::Freeze => {
            let facts = Facts::new(q.f, q.dt);
            facts.not_undef_or_poison(&a[0], Some(i)).then(|| a[0].clone())
        }
        Op::ExtractValue(idx) => q.extract_value(&a[0], idx),
        Op::InsertValue(idx) => insert_value(q.f, &a[0], &a[1], idx),
        Op::ExtractElement => q.extract_element(&a[0], &a[1]),
        Op::InsertElement => q.insert_element(&a[0], &a[1], &a[2]),
        // constant folding of an intrinsic's call (ConstantFoldCall)
        Op::Call(c) if !c.attrs.func.iter().any(|w| w == "nobuiltin" || w == "strictfp") => {
            let Value::Const(Constant { kind: ConstKind::Global(name), .. }) = &a[0] else { return None };
            let args: Vec<Constant> = a[1..].iter().map(|v| v.as_const().cloned()).collect::<Option<_>>()?;
            if !name.starts_with("llvm.") {
                return fold::lib_call(name, &c.fty, &args).map(Value::Const);
            }
            fold::call(name, &args, &inst.ty).map(Value::Const)
        }
        _ => None,
    }
}

/// The elements of a constant aggregate of a literal type.
fn elements(c: &Constant) -> Option<Vec<Constant>> {
    let tys: Vec<Type> = match &c.ty {
        Type::Struct { fields, .. } => fields.clone(),
        Type::Array(n, e) => alloc::vec![(**e).clone(); usize::try_from(*n).ok()?],
        _ => return None,
    };
    match &c.kind {
        ConstKind::Aggregate(es) => Some(es.clone()),
        ConstKind::Zero => Some(tys.into_iter().map(|t| Constant { kind: zero_kind(&t), ty: t }).collect()),
        k @ (ConstKind::Undef | ConstKind::Poison) => Some(tys.into_iter().map(|t| Constant { kind: k.clone(), ty: t }).collect()),
        _ => None,
    }
}

/// `c` with `v` at `idx` (LLVM's `ConstantFoldInsertValueInstruction`).
pub(super) fn insert_const(c: &Constant, v: &Constant, idx: &[u32]) -> Option<Constant> {
    let Some((&k, rest)) = idx.split_first() else { return Some(v.clone()) };
    let mut es = elements(c)?;
    let e = es.get_mut(k as usize)?;
    *e = insert_const(e, v, rest)?;
    Some(Constant { ty: c.ty.clone(), kind: ConstKind::Aggregate(es) })
}

/// LLVM's `simplifyInsertValueInst`: of constants, or of `poison`; of what is extracted from
/// the same place of the same aggregate, or into `poison`.
fn insert_value(f: &Function, agg: &Value, v: &Value, idx: &[u32]) -> Option<Value> {
    if let (Some(a), Some(c)) = (konst(agg), konst(v)) {
        return insert_const(a, c, idx).map(Value::Const);
    }
    if is_poison(v) {
        return Some(agg.clone());
    }
    if let Value::Inst(e) = v
        && let Op::ExtractValue(at) = &f.inst(*e).op
        && at[..] == *idx
    {
        let from = &f.inst(*e).args[0];
        if f.value_type(from) == f.value_type(agg) && (is_poison(agg) || from == agg) {
            return Some(from.clone());
        }
    }
    None
}

fn zero(ty: &Type) -> Option<Value> {
    Some(Value::Const(match ty {
        Type::Int(w) => Constant::int(*w, 0),
        t => Constant::zero(t.clone()),
    }))
}

fn ones(ty: &Type) -> Option<Value> {
    let w = ty.int_bits()?;
    Some(Value::Const(Constant::int(w, u128::MAX)))
}

fn konst(v: &Value) -> Option<&Constant> {
    v.as_const()
}

fn is_poison(v: &Value) -> bool {
    konst(v).is_some_and(fold::is_poison)
}

/// `undef` or `poison` (LLVM's `isUndefValue`).
fn is_undef(v: &Value) -> bool {
    konst(v).is_some_and(|c| fold::is_undef(c) || fold::is_poison(c))
}

fn int_is(v: &Value, f: impl Fn(u32, u128) -> bool) -> bool {
    konst(v).and_then(fold::int).is_some_and(|(w, x)| f(w, x))
}

fn is_zero(v: &Value) -> bool {
    int_is(v, |_, x| x == 0)
        || konst(v).is_some_and(|c| matches!(c.kind, ConstKind::Zero | ConstKind::Null))
}

fn is_one(v: &Value) -> bool {
    int_is(v, |_, x| x == 1)
}

fn is_ones(v: &Value) -> bool {
    int_is(v, |w, x| x == crate::ir::truncate(u128::MAX, w))
}

/// Whether two operands are the same value.
fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Const(x), Value::Const(y)) => fold::same(x, y),
        _ => a == b,
    }
}

impl Query<'_> {
    fn def(&self, v: &Value) -> Option<&Inst> {
        v.as_inst().map(|i| self.f.inst(i))
    }

    /// `v` as `x op y`.
    fn as_bin(&self, v: &Value, op: BinOp) -> Option<(&Value, &Value, Flags)> {
        let d = self.def(v)?;
        match d.op {
            Op::Bin(o, flags) if o == op => Some((&d.args[0], &d.args[1], flags)),
            _ => None,
        }
    }

    /// `v` as `xor x, -1`: `x`.
    fn as_not(&self, v: &Value) -> Option<&Value> {
        let (x, y, _) = self.as_bin(v, BinOp::Xor)?;
        if is_ones(y) { Some(x) } else { None }
    }

    /// LLVM's `isKnownNegation` (without `nsw` asked).
    fn negation(&self, x: &Value, y: &Value) -> bool {
        let neg = |a: &Value, b: &Value| {
            self.as_bin(a, BinOp::Sub)
                .is_some_and(|(z, s, _)| is_zero(z) && same(s, b))
        };
        if neg(x, y) || neg(y, x) {
            return true;
        }
        match (self.as_bin(x, BinOp::Sub), self.as_bin(y, BinOp::Sub)) {
            (Some((a, b, _)), Some((c, d, _))) => same(a, d) && same(b, c),
            _ => false,
        }
    }

    /// `a op b`, its operands those given (LLVM's `simplifyBinOp`).
    pub(super) fn bin(&self, op: BinOp, a: Value, b: Value, flags: Flags, depth: u32) -> Option<Value> {
        if fold::wide(&self.f.value_type(&a)) {
            return None;
        }
        if let Some(v) = self.bin_own(op, a.clone(), b.clone(), flags, depth) {
            return Some(v);
        }
        // the operation on either arm of a select operand (`threadBinOpOverSelect`), of those
        // LLVM does it for
        let threads = matches!(
            op,
            BinOp::Mul | BinOp::And | BinOp::Or | BinOp::UDiv | BinOp::SDiv | BinOp::URem | BinOp::SRem | BinOp::Shl | BinOp::LShr | BinOp::AShr
        );
        if threads && (self.is_select(&a) || self.is_select(&b))
            && let Some(v) = self.over_select(op, &a, &b, depth)
        {
            return Some(v);
        }
        if threads && (self.is_phi(&a) || self.is_phi(&b)) {
            return self.over_phi(op, &a, &b, depth);
        }
        None
    }

    fn is_phi(&self, v: &Value) -> bool {
        self.def(v).is_some_and(|d| matches!(d.op, Op::Phi { .. }))
    }

    /// The block of `i`, and where in it.
    fn place(&self, i: InstId) -> Option<(crate::ir::BlockId, usize)> {
        self.f.layout.iter().find_map(|&b| self.f.block(b).insts.iter().position(|&x| x == i).map(|k| (b, k)))
    }

    /// Whether `v` dominates phi `p` (LLVM's `valueDominatesPHI`).
    fn dominates_phi(&self, v: &Value, p: InstId) -> bool {
        let Some(i) = v.as_inst() else { return true };
        let (Some((vb, vk)), Some((pb, pk))) = (self.place(i), self.place(p)) else {
            return false;
        };
        if vb == pb { vk < pk } else { self.dt.dominates(vb, pb) }
    }

    /// LLVM's `threadBinOpOverPHI`: the operation on each incoming value, in the block it comes
    /// from, all one value.
    fn over_phi(&self, op: BinOp, l: &Value, r: &Value, depth: u32) -> Option<Value> {
        let d = depth.checked_sub(1)?;
        let on_left = self.is_phi(l);
        let (pv, other) = if on_left { (l, r) } else { (r, l) };
        let p = pv.as_inst()?;
        if !self.dominates_phi(other, p) {
            return None;
        }
        let phi = self.f.inst(p);
        let Op::Phi { blocks, .. } = &phi.op else { return None };
        let mut common: Option<Value> = None;
        for (v, &b) in phi.args.iter().zip(blocks) {
            if v == pv {
                continue;
            }
            let at = self.f.terminator(b)?;
            let q = Query { f: self.f, dt: self.dt, at };
            let (x, y) = if on_left { (v.clone(), other.clone()) } else { (other.clone(), v.clone()) };
            let s = q.bin(op, x, y, Flags::default(), d)?;
            if common.as_ref().is_some_and(|c| *c != s) {
                return None;
            }
            common = Some(s);
        }
        common
    }

    fn is_select(&self, v: &Value) -> bool {
        self.def(v).is_some_and(|d| matches!(d.op, Op::Select(_)))
    }

    /// LLVM's `threadBinOpOverSelect`.
    fn over_select(&self, op: BinOp, l: &Value, r: &Value, depth: u32) -> Option<Value> {
        let d = depth.checked_sub(1)?;
        let on_left = self.is_select(l);
        let sel = if on_left { l } else { r };
        let s = self.def(sel)?;
        let (t, e) = (s.args[1].clone(), s.args[2].clone());
        let none = Flags::default();
        let (tv, fv) = if on_left {
            (self.bin(op, t.clone(), r.clone(), none, d), self.bin(op, e.clone(), r.clone(), none, d))
        } else {
            (self.bin(op, l.clone(), t.clone(), none, d), self.bin(op, l.clone(), e.clone(), none, d))
        };
        if tv == fv {
            return tv;
        }
        if tv.as_ref().is_some_and(is_undef) {
            return fv;
        }
        if fv.as_ref().is_some_and(is_undef) {
            return tv;
        }
        if tv.as_ref() == Some(&t) && fv.as_ref() == Some(&e) {
            return Some(sel.clone());
        }
        // one arm simplified to the operation on the other: that
        let (simplified, other) = match (&tv, &fv) {
            (Some(v), None) => (v, &e),
            (None, Some(v)) => (v, &t),
            _ => return None,
        };
        let inst = self.def(simplified)?;
        let Op::Bin(sop, sf) = inst.op else { return None };
        if sop != op || sf.int != Default::default() {
            return None;
        }
        let (ul, ur) = if on_left { (other, r) } else { (l, other) };
        let (x, y) = (&inst.args[0], &inst.args[1]);
        if (x == ul && y == ur) || (op.is_commutative() && x == ur && y == ul) {
            return Some(simplified.clone());
        }
        None
    }

    fn bin_own(&self, op: BinOp, a: Value, b: Value, flags: Flags, depth: u32) -> Option<Value> {
        let (mut a, mut b) = (a, b);
        // foldOrCommuteConstant
        if let (Some(x), Some(y)) = (konst(&a), konst(&b)) {
            return fold::bin(op, x, y).map(Value::Const);
        }
        if konst(&a).is_some() && op.is_commutative() {
            core::mem::swap(&mut a, &mut b);
        }
        let ty = self.f.value_type(&a);
        let f = flags.int;
        match op {
            BinOp::Add => {
                if is_poison(&b) || is_undef(&b) {
                    return Some(b);
                }
                if is_zero(&b) {
                    return Some(a);
                }
                if self.negation(&a, &b) {
                    return zero(&ty);
                }
                if let Some((y, x, _)) = self.as_bin(&b, BinOp::Sub)
                    && same(x, &a)
                {
                    return Some(y.clone());
                }
                if let Some((y, x, _)) = self.as_bin(&a, BinOp::Sub)
                    && same(x, &b)
                {
                    return Some(y.clone());
                }
                if self.as_not(&a).is_some_and(|x| same(x, &b))
                    || self.as_not(&b).is_some_and(|x| same(x, &a))
                {
                    return ones(&ty);
                }
                if f.nuw && is_ones(&b) {
                    return Some(b);
                }
                if depth > 0
                    && ty == Type::I1
                    && let Some(v) = self.bin(
                        BinOp::Xor,
                        a.clone(),
                        b.clone(),
                        Flags::default(),
                        depth - 1,
                    )
                {
                    return Some(v);
                }
                self.associative(op, &a, &b, depth)
            }
            BinOp::Sub => {
                if is_poison(&a) || is_poison(&b) {
                    return Some(Value::Const(Constant::poison(ty)));
                }
                if is_undef(&a) || is_undef(&b) {
                    return Some(Value::Const(Constant::undef(ty)));
                }
                if is_zero(&b) {
                    return Some(a);
                }
                if same(&a, &b) {
                    return zero(&ty);
                }
                if is_zero(&a) && f.nuw {
                    return zero(&ty);
                }
                if depth > 0 {
                    let d = depth - 1;
                    let none = Flags::default();
                    // (x + y) - z
                    if let Some((x, y, _)) = self.as_bin(&a, BinOp::Add) {
                        let (x, y) = (x.clone(), y.clone());
                        if let Some(v) = self.bin(BinOp::Sub, y.clone(), b.clone(), none, d)
                            && let Some(w) = self.bin(BinOp::Add, x.clone(), v, none, d)
                        {
                            return Some(w);
                        }
                        if let Some(v) = self.bin(BinOp::Sub, x, b.clone(), none, d)
                            && let Some(w) = self.bin(BinOp::Add, y, v, none, d)
                        {
                            return Some(w);
                        }
                    }
                    // x - (y + z)
                    if let Some((y, z, _)) = self.as_bin(&b, BinOp::Add) {
                        let (y, z) = (y.clone(), z.clone());
                        if let Some(v) = self.bin(BinOp::Sub, a.clone(), y.clone(), none, d)
                            && let Some(w) = self.bin(BinOp::Sub, v, z.clone(), none, d)
                        {
                            return Some(w);
                        }
                        if let Some(v) = self.bin(BinOp::Sub, a.clone(), z, none, d)
                            && let Some(w) = self.bin(BinOp::Sub, v, y, none, d)
                        {
                            return Some(w);
                        }
                    }
                    // z - (x - y)
                    if let Some((x, y, _)) = self.as_bin(&b, BinOp::Sub) {
                        let (x, y) = (x.clone(), y.clone());
                        if let Some(v) = self.bin(BinOp::Sub, a.clone(), x, none, d)
                            && let Some(w) = self.bin(BinOp::Add, v, y, none, d)
                        {
                            return Some(w);
                        }
                    }
                    if ty == Type::I1
                        && let Some(v) = self.bin(BinOp::Xor, a.clone(), b.clone(), none, d)
                    {
                        return Some(v);
                    }
                }
                None
            }
            BinOp::Mul => {
                if is_poison(&b) {
                    return Some(b);
                }
                if is_undef(&b) || is_zero(&b) {
                    return zero(&ty);
                }
                if is_one(&b) {
                    return Some(a);
                }
                for (p, q) in [(&a, &b), (&b, &a)] {
                    if let Some(d) = self.def(p)
                        && let Op::Bin(BinOp::UDiv | BinOp::SDiv, df) = d.op
                        && df.int.exact
                        && same(&d.args[1], q)
                    {
                        return Some(d.args[0].clone());
                    }
                }
                if ty == Type::I1 {
                    if f.nsw {
                        return zero(&ty);
                    }
                    if depth > 0
                        && let Some(v) = self.bin(
                            BinOp::And,
                            a.clone(),
                            b.clone(),
                            Flags::default(),
                            depth - 1,
                        )
                    {
                        return Some(v);
                    }
                }
                self.associative(op, &a, &b, depth)
            }
            BinOp::UDiv | BinOp::SDiv | BinOp::URem | BinOp::SRem => {
                self.div_rem(op, a, b, &ty, f.exact)
            }
            BinOp::Shl | BinOp::LShr | BinOp::AShr => self.shift(op, a, b, &ty, f),
            BinOp::And => {
                if is_poison(&b) {
                    return Some(b);
                }
                if is_undef(&b) {
                    return zero(&ty);
                }
                if same(&a, &b) {
                    return Some(a);
                }
                if is_zero(&b) {
                    return zero(&ty);
                }
                if is_ones(&b) {
                    return Some(a);
                }
                // and (shl X, C), M -> shl X, C when M keeps all it may set; lshr the same
                if let (Some((w, m)), Some(x)) = (konst(&b).and_then(fold::int), self.def(&a))
                    && let Op::Bin(sh @ (BinOp::Shl | BinOp::LShr), _) = x.op
                    && let Some((_, c)) = konst(&x.args[1]).and_then(fold::int)
                    && c < u128::from(w)
                {
                    let lost = truncate(!m, w);
                    let lost = if sh == BinOp::Shl { lost >> c } else { truncate(lost << c, w) };
                    if lost == 0 {
                        return Some(a);
                    }
                }
                // x & ~x
                if self.as_not(&a).is_some_and(|x| same(x, &b))
                    || self.as_not(&b).is_some_and(|x| same(x, &a))
                {
                    return zero(&ty);
                }
                // (x | y) & x
                for (p, q) in [(&a, &b), (&b, &a)] {
                    if let Some((x, y, _)) = self.as_bin(p, BinOp::Or)
                        && (same(x, q) || same(y, q))
                    {
                        return Some(q.clone());
                    }
                }
                self.associative(op, &a, &b, depth)
            }
            BinOp::Or => {
                if is_poison(&b) {
                    return Some(b);
                }
                if is_undef(&b) || is_ones(&b) {
                    return ones(&ty);
                }
                if same(&a, &b) || is_zero(&b) {
                    return Some(a);
                }
                if self.as_not(&a).is_some_and(|x| same(x, &b))
                    || self.as_not(&b).is_some_and(|x| same(x, &a))
                {
                    return ones(&ty);
                }
                // (x & y) | x
                for (p, q) in [(&a, &b), (&b, &a)] {
                    if let Some((x, y, _)) = self.as_bin(p, BinOp::And)
                        && (same(x, q) || same(y, q))
                    {
                        return Some(q.clone());
                    }
                }
                self.associative(op, &a, &b, depth)
            }
            BinOp::Xor => {
                if is_poison(&b) || is_undef(&b) {
                    return Some(b);
                }
                if is_zero(&b) {
                    return Some(a);
                }
                if same(&a, &b) {
                    return zero(&ty);
                }
                if self.as_not(&a).is_some_and(|x| same(x, &b))
                    || self.as_not(&b).is_some_and(|x| same(x, &a))
                {
                    return ones(&ty);
                }
                self.associative(op, &a, &b, depth)
            }
            // simplifyFMulInst, simplifyFDivInst, simplifyFAddInst, simplifyFSubInst: the
            // identities (X * 1.0, X / 1.0, X + -0.0, X - 0.0; X + 0.0, X - -0.0 if `nsz`)
            BinOp::FMul | BinOp::FDiv | BinOp::FAdd | BinOp::FSub => {
                let c = konst(&b).and_then(fold::float)?;
                let identity = match op {
                    BinOp::FMul | BinOp::FDiv => c == 1.0,
                    BinOp::FAdd => c == 0.0 && (c.is_sign_negative() || flags.fmf.nsz),
                    _ => c == 0.0 && (c.is_sign_positive() || flags.fmf.nsz),
                };
                identity.then_some(a)
            }
            _ => None,
        }
    }

    /// LLVM's `simplifyAssociativeBinOp`.
    fn associative(&self, op: BinOp, l: &Value, r: &Value, depth: u32) -> Option<Value> {
        if depth == 0 {
            return None;
        }
        let d = depth - 1;
        let none = Flags::default();
        let lhs = self.as_bin(l, op).map(|(a, b, _)| (a.clone(), b.clone()));
        let rhs = self.as_bin(r, op).map(|(a, b, _)| (a.clone(), b.clone()));
        // (a op b) op c
        if let Some((a, b)) = &lhs
            && let Some(v) = self.bin(op, b.clone(), r.clone(), none, d)
        {
            if same(&v, b) {
                return Some(l.clone());
            }
            if let Some(w) = self.bin(op, a.clone(), v, none, d) {
                return Some(w);
            }
        }
        // a op (b op c)
        if let Some((b, c)) = &rhs
            && let Some(v) = self.bin(op, l.clone(), b.clone(), none, d)
        {
            if same(&v, b) {
                return Some(r.clone());
            }
            if let Some(w) = self.bin(op, v, c.clone(), none, d) {
                return Some(w);
            }
        }
        if !op.is_commutative() {
            return None;
        }
        // (a op b) op c: c op a
        if let Some((a, b)) = &lhs
            && let Some(v) = self.bin(op, r.clone(), a.clone(), none, d)
        {
            if same(&v, a) {
                return Some(l.clone());
            }
            if let Some(w) = self.bin(op, v, b.clone(), none, d) {
                return Some(w);
            }
        }
        // a op (b op c): c op a
        if let Some((b, c)) = &rhs
            && let Some(v) = self.bin(op, c.clone(), l.clone(), none, d)
        {
            if same(&v, c) {
                return Some(r.clone());
            }
            if let Some(w) = self.bin(op, b.clone(), v, none, d) {
                return Some(w);
            }
        }
        None
    }

    /// LLVM's `simplifyDiv` / `simplifyRem` and `simplifyDivRem`, without known bits.
    fn div_rem(&self, op: BinOp, a: Value, b: Value, ty: &Type, exact: bool) -> Option<Value> {
        let div = matches!(op, BinOp::UDiv | BinOp::SDiv);
        let signed = matches!(op, BinOp::SDiv | BinOp::SRem);
        if op == BinOp::SDiv && self.negation_nsw(&a, &b) {
            return ones(ty);
        }
        if op == BinOp::SRem {
            if let Some(d) = self.def(&b)
                && matches!(d.op, Op::Cast(CastOp::SExt, _))
                && self.f.value_type(&d.args[0]) == Type::I1
            {
                return zero(ty);
            }
            if self.negation(&a, &b) {
                return zero(ty);
            }
        }
        let poison = || Some(Value::Const(Constant::poison(ty.clone())));
        if is_undef(&b) || is_zero(&b) {
            return poison();
        }
        if is_poison(&a) {
            return Some(a);
        }
        if is_undef(&a) || is_zero(&a) {
            return zero(ty);
        }
        if same(&a, &b) {
            return if div {
                // 1, of each element of a vector
                let w = ty.scalar().int_bits()?;
                let one = Constant::int(w, 1);
                Some(Value::Const(match ty {
                    Type::Vector { .. } => Constant { ty: ty.clone(), kind: crate::ir::ConstKind::Splat(alloc::boxed::Box::new(one)) },
                    _ => one,
                }))
            } else {
                zero(ty)
            };
        }
        // a divisor of 1 (known bits: a constant)
        if is_one(&b) || ty == &Type::I1 {
            return if div { Some(a) } else { zero(ty) };
        }
        // (x * y) / y
        if let Some((x, y, mf)) = self.as_bin(&a, BinOp::Mul) {
            let x = if same(y, &b) {
                Some(x)
            } else if same(x, &b) {
                Some(y)
            } else {
                None
            };
            if let Some(x) = x {
                let inner = if signed { BinOp::SDiv } else { BinOp::UDiv };
                if (signed && mf.int.nsw)
                    || (!signed && mf.int.nuw)
                    || self.as_bin(x, inner).is_some_and(|(_, d, _)| same(d, &b))
                {
                    return if div { Some(x.clone()) } else { zero(ty) };
                }
            }
        }
        let _ = exact;
        // isDivZero: X / Y is 0, X % Y is X
        if self.div_zero(&a, &b, ty, signed) {
            return if div { zero(ty) } else { Some(a) };
        }
        // srem / urem of a shl of the divisor
        if !div
            && let Some(d) = self.def(&a)
            && let Op::Bin(BinOp::Shl, sf) = d.op
            && same(&d.args[0], &b)
            && (signed && sf.int.nsw || !signed && sf.int.nuw)
        {
            return zero(ty);
        }
        None
    }

    /// LLVM's `computeConstantRange` of `v`, of `w` bits, the part of `setLimitsForBinOp` there
    /// is: a binary operation on a constant (`and`, `or`, `lshr`, `ashr`, `udiv`, `sdiv`,
    /// `urem`, `srem`).
    fn op_range(&self, v: &Value, w: u32) -> Option<super::range::Range> {
        use super::range::Range;
        let d = self.def(v)?;
        let Op::Bin(op, _) = d.op else { return None };
        let (_, c) = konst(&d.args[1]).and_then(fold::int)?;
        let umax = truncate(u128::MAX, w);
        let smin = 1u128 << (w - 1);
        let smax = smin - 1;
        let sx = |x: u128| crate::ir::sign_extend(x, w);
        let t = |x: i128| truncate(x as u128, w);
        let r = match op {
            BinOp::And => Range::non_empty(w, 0, truncate(c + 1, w)),
            BinOp::Or => Range::non_empty(w, c, 0),
            BinOp::LShr if c < u128::from(w) => Range::non_empty(w, 0, truncate((umax >> c) + 1, w)),
            BinOp::AShr if c < u128::from(w) => Range::non_empty(w, t(sx(smin) >> c), t((sx(smax) >> c) + 1)),
            BinOp::UDiv if c != 0 => Range::non_empty(w, 0, truncate(umax / c + 1, w)),
            BinOp::SDiv if c == umax => Range::non_empty(w, smin + 1, truncate(smax + 1, w)),
            BinOp::SDiv if c != 0 && (c & smin != 0 || c > 1) => {
                let (lo, hi) = (sx(smin) / sx(c), sx(smax) / sx(c));
                let (lo, hi) = if lo > hi { (hi, lo) } else { (lo, hi) };
                Range::non_empty(w, t(lo), t(hi + 1))
            }
            BinOp::URem if c != 0 => Range::non_empty(w, 0, c),
            BinOp::SRem if c != 0 => {
                let a = sx(c).unsigned_abs();
                Range::non_empty(w, t(1 - a as i128), t(a as i128))
            }
            _ => return None,
        };
        (!r.is_full()).then_some(r)
    }

    /// LLVM's `isDivZero`: `x / y` is 0 (`(X srem Y) sdiv Y`; signed, `|x| < |y|` with one of
    /// them a constant; unsigned, `x <u y`), as the compares simplify.
    fn div_zero(&self, x: &Value, y: &Value, ty: &Type, signed: bool) -> bool {
        let Some(w) = ty.int_bits() else { return false };
        let holds = |p: IPred, a: &Value, b: &Value| matches!(self.icmp(p, a.clone(), b.clone(), RECURSION - 1), Some(Value::Const(c)) if fold::int(&c) == Some((1, 1)));
        let k = |v: u128| Value::Const(Constant::int(w, v));
        let min = 1u128 << (w - 1);
        if signed {
            if self.as_bin(x, BinOp::SRem).is_some_and(|(_, d, _)| same(d, y)) {
                return true;
            }
            let abs = |c: u128| if c & min != 0 { truncate(c.wrapping_neg(), w) } else { c };
            if let Some((_, c)) = konst(x).and_then(fold::int)
                && c != min
            {
                let (p, n) = (abs(c), truncate(abs(c).wrapping_neg(), w));
                if holds(IPred::Slt, y, &k(n)) || holds(IPred::Sgt, y, &k(p)) {
                    return true;
                }
            }
            if let Some((_, c)) = konst(y).and_then(fold::int) {
                if c == min {
                    return holds(IPred::Ne, x, y);
                }
                let (p, n) = (abs(c), truncate(abs(c).wrapping_neg(), w));
                if holds(IPred::Sgt, x, &k(n)) && holds(IPred::Slt, x, &k(p)) {
                    return true;
                }
            }
            return false;
        }
        if let Some((_, c)) = konst(y).and_then(fold::int)
            && super::known::known(self.f, x, 0).max() < c
        {
            return true;
        }
        holds(IPred::Ult, x, y)
    }

    fn negation_nsw(&self, x: &Value, y: &Value) -> bool {
        let neg = |a: &Value, b: &Value| {
            self.as_bin(a, BinOp::Sub)
                .is_some_and(|(z, s, f)| f.int.nsw && is_zero(z) && same(s, b))
        };
        if neg(x, y) || neg(y, x) {
            return true;
        }
        match (self.as_bin(x, BinOp::Sub), self.as_bin(y, BinOp::Sub)) {
            (Some((a, b, f)), Some((c, d, g))) => {
                f.int.nsw && g.int.nsw && same(a, d) && same(b, c)
            }
            _ => false,
        }
    }

    /// LLVM's `simplifyShift` and its `shl` / `lshr` / `ashr`, without known bits.
    fn shift(
        &self,
        op: BinOp,
        a: Value,
        b: Value,
        ty: &Type,
        f: crate::ir::IntFlags,
    ) -> Option<Value> {
        let w = ty.int_bits();
        if is_poison(&a) {
            return Some(a);
        }
        if is_zero(&a) {
            return zero(ty);
        }
        let sext_i1 = self.def(&b).is_some_and(|d| {
            matches!(d.op, Op::Cast(CastOp::SExt, _)) && self.f.value_type(&d.args[0]) == Type::I1
        });
        if is_zero(&b) || sext_i1 {
            return Some(a);
        }
        if is_undef(&b) || w.is_some_and(|w| int_is(&b, |_, x| x >= u128::from(w))) {
            return Some(Value::Const(Constant::poison(ty.clone())));
        }
        match op {
            BinOp::Shl => {
                if is_undef(&a) {
                    return if f.nsw || f.nuw { Some(a) } else { zero(ty) };
                }
                if let Some(d) = self.def(&a)
                    && let Op::Bin(BinOp::LShr | BinOp::AShr, df) = d.op
                    && df.int.exact
                    && same(&d.args[1], &b)
                {
                    return Some(d.args[0].clone());
                }
                if f.nuw && int_is(&a, |w, x| x >> (w - 1) & 1 == 1) {
                    return Some(a);
                }
                if f.nsw && f.nuw && w.is_some_and(|w| int_is(&b, |_, x| x == u128::from(w - 1))) {
                    return zero(ty);
                }
                None
            }
            _ => {
                if same(&a, &b) {
                    return zero(ty);
                }
                if is_undef(&a) {
                    return if f.exact { Some(a) } else { zero(ty) };
                }
                if f.exact && int_is(&a, |_, x| x & 1 == 1) {
                    return Some(a);
                }
                let back = if op == BinOp::LShr {
                    |g: Flags| g.int.nuw
                } else {
                    |g: Flags| g.int.nsw
                };
                if let Some((x, s, g)) = self.as_bin(&a, BinOp::Shl)
                    && back(g)
                    && same(s, &b)
                {
                    return Some(x.clone());
                }
                if op == BinOp::AShr
                    && (is_ones(&a)
                        || self
                            .as_bin(&a, BinOp::Shl)
                            .is_some_and(|(o, s, _)| is_ones(o) && same(s, &b)))
                {
                    return ones(ty);
                }
                None
            }
        }
    }

    /// LLVM's `simplifyICmpInst`, its first rules.
    fn icmp(&self, pred: IPred, l: Value, r: Value, depth: u32) -> Option<Value> {
        if fold::wide(&self.f.value_type(&l)) {
            return None;
        }
        let (mut l, mut r, mut pred) = (l, r, pred);
        if let Some(cl) = konst(&l) {
            if let Some(cr) = konst(&r) {
                return fold::icmp(pred, cl, cr).map(Value::Const);
            }
            core::mem::swap(&mut l, &mut r);
            pred = pred.swapped();
        }
        // the result: i1, or a vector of as many i1
        let rty = match self.f.value_type(&l) {
            Type::Vector { len, scalable, .. } => Type::Vector { len, scalable, elem: alloc::boxed::Box::new(Type::I1) },
            _ => Type::I1,
        };
        let boolean = |b: bool| match &rty {
            Type::Vector { .. } => Constant { ty: rty.clone(), kind: ConstKind::Splat(alloc::boxed::Box::new(Constant::bool(b))) }.canonical(),
            _ => Constant::bool(b),
        };
        if is_poison(&r) {
            return Some(Value::Const(Constant::poison(rty)));
        }
        if is_undef(&r) && matches!(pred, IPred::Eq | IPred::Ne) {
            return Some(Value::Const(Constant::undef(rty)));
        }
        if same(&l, &r) || is_undef(&r) {
            return Some(Value::Const(boolean(fold::true_when_equal(pred))));
        }
        let ty = self.f.value_type(&l);
        let truth = |b: bool| Some(Value::Const(boolean(b)));
        if ty == Type::I1 {
            let not_l = || self.as_not(&l).cloned();
            if is_zero(&r) {
                match pred {
                    IPred::Ne | IPred::Ugt | IPred::Slt => return Some(l),
                    IPred::Eq | IPred::Ule | IPred::Sge => {
                        if let Some(x) = not_l() {
                            return Some(x);
                        }
                    }
                    IPred::Ult | IPred::Sgt => return truth(false),
                    IPred::Uge | IPred::Sle => return truth(true),
                }
            } else if is_one(&r) {
                match pred {
                    IPred::Eq | IPred::Uge | IPred::Sle => return Some(l),
                    IPred::Ne | IPred::Ult | IPred::Sgt => {
                        if let Some(x) = not_l() {
                            return Some(x);
                        }
                    }
                    IPred::Ugt | IPred::Slt => return truth(false),
                    IPred::Ule | IPred::Sge => return truth(true),
                }
            }
        }
        // the whole range of the left against a constant
        if let (Some(w), Some((_, c))) = (ty.int_bits(), konst(&r).and_then(fold::int)) {
            let umax = crate::ir::truncate(u128::MAX, w);
            let smin = 1u128 << (w - 1);
            let smax = smin - 1;
            match pred {
                IPred::Ult if c == 0 => return truth(false),
                IPred::Uge if c == 0 => return truth(true),
                IPred::Ugt if c == umax => return truth(false),
                IPred::Ule if c == umax => return truth(true),
                IPred::Slt if c == smin => return truth(false),
                IPred::Sge if c == smin => return truth(true),
                IPred::Sgt if c == smax => return truth(false),
                IPred::Sle if c == smax => return truth(true),
                _ => {}
            }
            // the range of the left (computeConstantRange) in the compare's region or out of it
            if let Some(lr) = self.op_range(&l, w) {
                let region = super::range::Range::exact_icmp(pred, w, c);
                if region.contains(&lr) {
                    return truth(true);
                }
                if region.inverse().contains(&lr) {
                    return truth(false);
                }
            }
        }
        // zext x, zext y: compare x and y unsigned
        if depth > 0
            && let (Some(dl), Some(dr)) = (self.def(&l), self.def(&r))
            && matches!(dl.op, Op::Cast(CastOp::ZExt, _))
            && matches!(dr.op, Op::Cast(CastOp::ZExt, _))
            && self.f.value_type(&dl.args[0]) == self.f.value_type(&dr.args[0])
        {
            let unsigned = match pred {
                IPred::Sgt => IPred::Ugt,
                IPred::Sge => IPred::Uge,
                IPred::Slt => IPred::Ult,
                IPred::Sle => IPred::Ule,
                p => p,
            };
            if let Some(v) = self.icmp(unsigned, dl.args[0].clone(), dr.args[0].clone(), depth - 1)
            {
                return Some(v);
            }
        }
        // zext x, a constant: compare x and the constant truncated, if it is one of x's
        if let Some(dl) = self.def(&l)
            && matches!(dl.op, Op::Cast(CastOp::ZExt, _))
            && let Some((w, c)) = konst(&r).and_then(fold::int)
            && let Some(sw) = self.f.value_type(&dl.args[0]).int_bits()
        {
            let t = crate::ir::truncate(c, sw);
            if t == c {
                if depth > 0 {
                    let unsigned = match pred {
                        IPred::Sgt => IPred::Ugt,
                        IPred::Sge => IPred::Uge,
                        IPred::Slt => IPred::Ult,
                        IPred::Sle => IPred::Ule,
                        p => p,
                    };
                    let tc = Value::Const(Constant::int(sw, t));
                    if let Some(v) = self.icmp(unsigned, dl.args[0].clone(), tc, depth - 1) {
                        return Some(v);
                    }
                }
            } else {
                let negative = (c >> (w - 1)) & 1 == 1;
                return truth(match pred {
                    IPred::Eq | IPred::Ugt | IPred::Uge => false,
                    IPred::Ne | IPred::Ult | IPred::Ule => true,
                    IPred::Sgt | IPred::Sge => negative,
                    IPred::Slt | IPred::Sle => !negative,
                });
            }
        }
        None
    }

    /// LLVM's `simplifySelectInst`, its first rules.
    fn select(&self, c: &Value, t: &Value, f: &Value) -> Option<Value> {
        if let Some(cc) = konst(c) {
            if let (Some(tc), Some(fc)) = (konst(t), konst(f))
                && let Some(v) = fold::select(cc, tc, fc)
            {
                return Some(Value::Const(v));
            }
            if fold::is_poison(cc) {
                return Some(Value::Const(Constant::poison(self.f.value_type(t))));
            }
            if fold::is_undef(cc) {
                return Some(if konst(f).is_some() {
                    f.clone()
                } else {
                    t.clone()
                });
            }
            if is_one(c) {
                return Some(t.clone());
            }
            if is_zero(c) {
                return Some(f.clone());
            }
        }
        let ty = self.f.value_type(t);
        if ty == Type::I1 && is_one(t) && is_zero(f) {
            return Some(c.clone());
        }
        if same(t, f) {
            return Some(t.clone());
        }
        if is_poison(t) {
            return Some(f.clone());
        }
        if is_poison(f) {
            return Some(t.clone());
        }
        None
    }

    /// LLVM's `simplifyCastInst`, without the pairs of casts but those that give back their
    /// source as it was.
    fn cast(&self, op: CastOp, v: &Value, ty: &Type) -> Option<Value> {
        if let Some(c) = konst(v) {
            return fold::cast(op, c, ty).map(Value::Const);
        }
        if let Some(d) = self.def(v)
            && let Op::Cast(first, ff) = d.op
        {
            let src = &d.args[0];
            let st = self.f.value_type(src);
            if st == *ty {
                let back = match (first, op) {
                    (CastOp::BitCast, CastOp::BitCast) => true,
                    // zext / sext then trunc back
                    (CastOp::ZExt | CastOp::SExt, CastOp::Trunc) => true,
                    // fpext then fptrunc back
                    (CastOp::FPExt, CastOp::FPTrunc) => true,
                    (CastOp::IntToPtr, CastOp::PtrToInt) => false,
                    (CastOp::Trunc, CastOp::ZExt) => ff.int.nuw,
                    (CastOp::Trunc, CastOp::SExt) => ff.int.nsw,
                    _ => false,
                };
                if back {
                    return Some(src.clone());
                }
            }
        }
        if op == CastOp::BitCast && self.f.value_type(v) == *ty {
            return Some(v.clone());
        }
        None
    }

    /// LLVM's `simplifyGEPInst`, its first rules.
    fn gep(&self, inst: &Inst) -> Option<Value> {
        let (ptr, idx) = (&inst.args[0], &inst.args[1..]);
        if idx.is_empty() {
            return Some(ptr.clone());
        }
        let same_ty = self.f.value_type(ptr) == inst.ty;
        if same_ty && idx.iter().all(is_zero) {
            return Some(ptr.clone());
        }
        if is_poison(ptr) || idx.iter().any(is_poison) {
            return Some(Value::Const(Constant::poison(inst.ty.clone())));
        }
        if konst(ptr).is_some_and(fold::is_undef) {
            return Some(Value::Const(Constant::undef(inst.ty.clone())));
        }
        None
    }

    /// LLVM's `simplifyPHINode`.
    fn phi(&self, phi: InstId) -> Option<Value> {
        let inst = self.f.inst(phi);
        let (mut common, mut undef, mut poison): (Option<&Value>, bool, bool) =
            (None, false, false);
        for a in &inst.args {
            if *a == Value::Inst(phi) {
                continue;
            }
            if is_poison(a) {
                poison = true;
                continue;
            }
            if is_undef(a) {
                undef = true;
                continue;
            }
            if let Some(c) = common
                && !same(c, a)
            {
                return None;
            }
            common = Some(a);
        }
        let Some(c) = common else {
            return Some(Value::Const(if undef {
                Constant::undef(inst.ty.clone())
            } else {
                Constant::poison(inst.ty.clone())
            }));
        };
        if undef || poison {
            let facts = Facts::new(self.f, self.dt);
            if let Value::Inst(i) = c
                && !facts.inst_dominates(*i, phi)
            {
                return None;
            }
            if undef && !facts.not_poison(c, Some(self.at)) {
                return None;
            }
        }
        Some(c.clone())
    }

    /// LLVM's `simplifyExtractValueInst`: of a constant aggregate, or of an `insertvalue` at
    /// the same place.
    fn extract_value(&self, agg: &Value, idx: &[u32]) -> Option<Value> {
        if let Some(c) = konst(agg) {
            let mut c = c.clone();
            for &k in idx {
                c = match &c.kind {
                    ConstKind::Aggregate(es) => es.get(k as usize)?.clone(),
                    ConstKind::Poison | ConstKind::Undef | ConstKind::Zero => {
                        let ty = match &c.ty {
                            Type::Struct { fields, .. } => fields.get(k as usize)?.clone(),
                            Type::Array(_, e) => (**e).clone(),
                            _ => return None,
                        };
                        Constant {
                            ty: ty.clone(),
                            kind: if matches!(c.kind, ConstKind::Zero) {
                                zero_kind(&ty)
                            } else {
                                c.kind.clone()
                            },
                        }
                    }
                    _ => return None,
                };
            }
            return Some(Value::Const(c));
        }
        let mut v = agg;
        while let Some(d) = self.def(v)
            && let Op::InsertValue(at) = &d.op
        {
            if at.as_slice() == idx {
                return Some(d.args[1].clone());
            }
            // an insert somewhere else: look through it if the places differ (neither a prefix
            // of the other)
            let n = at.len().min(idx.len());
            if at[..n] == idx[..n] {
                return None;
            }
            v = &d.args[0];
        }
        None
    }
}

impl Query<'_> {
    /// LLVM's `simplifyExtractElementInst`, the part of it there is.
    fn extract_element(&self, v: &Value, idx: &Value) -> Option<Value> {
        let Type::Vector { len, scalable: false, elem } = self.f.value_type(v) else { return None };
        if let (Some(c), Some(k)) = (konst(v), konst(idx).and_then(fold::int)) {
            return fold::extract_element(c, k.1).map(Value::Const);
        }
        if konst(idx).is_some_and(|c| matches!(c.kind, ConstKind::Undef | ConstKind::Poison)) {
            return Some(Value::Const(Constant::poison(*elem)));
        }
        let (_, k) = konst(idx).and_then(fold::int)?;
        if k >= u128::from(len) {
            return Some(Value::Const(Constant::poison(*elem)));
        }
        // findScalarElement: through inserts of other places
        let mut v = v;
        loop {
            if let Some(c) = konst(v) {
                return fold::extract_element(c, k).map(Value::Const);
            }
            let d = self.def(v)?;
            if !matches!(d.op, Op::InsertElement) {
                return None;
            }
            let (_, at) = konst(&d.args[2]).and_then(fold::int)?;
            if at == k {
                return Some(d.args[1].clone());
            }
            v = &d.args[0];
        }
    }

    /// LLVM's `simplifyInsertElementInst`, the part of it there is.
    fn insert_element(&self, v: &Value, x: &Value, idx: &Value) -> Option<Value> {
        if let (Some(c), Some(e), Some(k)) = (konst(v), konst(x), konst(idx).and_then(fold::int)) {
            return fold::insert_element(c, e, k.1).map(Value::Const);
        }
        let Type::Vector { len, scalable: false, .. } = self.f.value_type(v) else { return None };
        if let Some((_, k)) = konst(idx).and_then(fold::int)
            && k >= u128::from(len)
        {
            return Some(Value::Const(Constant::poison(self.f.value_type(v))));
        }
        if konst(x).is_some_and(fold::is_poison) {
            return Some(v.clone());
        }
        // insertelement V, (extractelement V, i), i
        if let Some(d) = self.def(x)
            && matches!(d.op, Op::ExtractElement)
            && d.args[0] == *v
            && d.args[1] == *idx
        {
            return Some(v.clone());
        }
        None
    }
}

/// The kind of the zero of `ty`: an integer's 0, else `zeroinitializer` / `null`.
pub(super) fn zero_kind(ty: &Type) -> ConstKind {
    match ty {
        Type::Int(_) => ConstKind::Int(0),
        Type::Ptr(_) => ConstKind::Null,
        _ => ConstKind::Zero,
    }
}

/// The intrinsics with neither memory effects nor a way not to return (`memory(none)`,
/// `nounwind`, `willreturn`): a call of one is dead when unused.
const PURE_INTRINSICS: &[&str] = &[
    "sin", "cos", "tan", "sinh", "cosh", "tanh", "asin", "acos", "atan", "atan2", "exp", "exp2",
    "exp10", "log", "log2", "log10", "sqrt", "pow", "fabs", "floor", "ceil", "trunc", "rint",
    "nearbyint", "round", "roundeven", "copysign", "minnum", "maxnum", "minimum", "maximum", "fma",
    "fmuladd", "ctpop", "ctlz", "cttz", "bswap", "abs", "smin", "smax", "umin", "umax", "fshl",
    "fshr", "sadd.with.overflow", "uadd.with.overflow", "ssub.with.overflow",
    "usub.with.overflow", "smul.with.overflow", "umul.with.overflow", "sadd.sat", "uadd.sat",
    "ssub.sat", "usub.sat", "threadlocal.address", "scmp", "ucmp", "bitreverse", "maximumnum",
    "minimumnum", "ldexp", "frexp", "is.fpclass", "powi", "sshl.sat", "ushl.sat",
];

/// Whether a call is of one of [`PURE_INTRINSICS`].
pub(super) fn pure_call(inst: &Inst) -> bool {
    match (&inst.op, inst.args.first()) {
        (Op::Call(_), Some(Value::Const(Constant { kind: ConstKind::Global(n), .. }))) => {
            let base = crate::ir::intrinsic_base(n);
            base.len() < n.len() && base.strip_prefix("llvm.").is_some_and(|b| PURE_INTRINSICS.contains(&b))
        }
        _ => false,
    }
}

/// Whether an instruction could go were it unused (LLVM's `wouldInstructionBeTriviallyDead`):
/// no side effect (a call is taken to have one unless of a pure intrinsic or
/// `llvm.stacksave`), not a terminator.
pub fn removable(inst: &Inst) -> bool {
    if pure_call(inst) {
        return true;
    }
    // `llvm.stacksave`: a side effect only to keep it in place
    if let (Op::Call(_), Some(Value::Const(Constant { kind: ConstKind::Global(n), .. }))) = (&inst.op, inst.args.first())
        && n.starts_with("llvm.stacksave.")
    {
        return true;
    }
    match &inst.op {
        Op::Load {
            volatile, atomic, ..
        } => !volatile && atomic.is_none(),
        Op::Store { .. }
        | Op::Call(_)
        | Op::Invoke { .. }
        | Op::AtomicRmw { .. }
        | Op::CmpXchg { .. }
        | Op::Fence(_)
        | Op::VaArg => false,
        op => !op.is_terminator() && !op.is_eh_pad(),
    }
}
