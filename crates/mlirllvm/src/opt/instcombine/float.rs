//! Floating point in `instcombine`, the part of it there is: a division by a power of two is a
//! multiplication by its inverse (`foldFDivConstantDivisor`); a multiplication that cannot make
//! a NaN gets `nnan` (`SimplifyDemandedInstructionFPClass`, its `fmul`); `sitofp` of what is not
//! negative is `uitofp nneg` (`visitSIToFP`); `-X * C` is `X * -C`; `X - C` is `X + -C`; an `fneg` of a
//! multiplication or division by a constant goes into the constant, one of another product or
//! quotient onto an operand (`visitFNeg`).
//!
//! Not (yet): the rest of `KnownFPClass` (phis, selects, intrinsics, `nofpclass`), `ninf`.

use alloc::boxed::Box;
use alloc::vec;

use super::super::known::known;
use super::{Act, Combiner};
use crate::ir::{
    BinOp, CastOp, ConstKind, Constant, FastMath, Flags, Inst, InstId, Op, Type, Value, classify,
    exact_inverse, max_exponent,
};

/// LLVM's `MaxAnalysisRecursionDepth`.
const MAX_DEPTH: u32 = 6;

/// What a float may be.
struct Class {
    nan: bool,
    inf: bool,
    zero: bool,
}

const ANY: Class = Class {
    nan: true,
    inf: true,
    zero: true,
};

impl Combiner<'_> {
    pub(super) fn float_binary(&mut self, i: InstId, op: BinOp, flags: Flags) -> Act {
        match op {
            BinOp::FDiv => self.fdiv_constant(i, flags),
            // (-A) + B -> B - A; A + (-B) -> A - B
            BinOp::FAdd => {
                let negated = |s: &Self, v: &Value| match v {
                    Value::Inst(d) if matches!(s.f.inst(*d).op, Op::FNeg(_)) => Some(s.arg(*d, 0)),
                    _ => None,
                };
                let (l, r) = (self.arg(i, 0), self.arg(i, 1));
                let (a, b) = match (negated(self, &l), negated(self, &r)) {
                    (Some(a), _) => (r, a),
                    (None, Some(b)) => (l, b),
                    _ => return Act::Nothing,
                };
                Act::New(Box::new(Inst {
                    op: Op::Bin(BinOp::FSub, flags),
                    ty: self.f.inst(i).ty.clone(),
                    args: vec![a, b],
                    name: None,
                }))
            }
            // visitFSub: X - C -> X + (-C)
            BinOp::FSub
                if let (Type::Float(k), Value::Const(Constant { kind: kind @ (ConstKind::Float(_) | ConstKind::Zero), .. })) =
                    (&self.f.inst(i).ty, self.arg(i, 1)) =>
            {
                let bits = match kind {
                    ConstKind::Float(b) => b,
                    _ => 0,
                };
                let neg = bits ^ (1u128 << (k.bits() - 1));
                Act::New(Box::new(Inst {
                    op: Op::Bin(BinOp::FAdd, flags),
                    ty: Type::Float(*k),
                    args: vec![self.arg(i, 0), Value::Const(Constant::float(*k, neg))],
                    name: None,
                }))
            }
            // -X * C -> X * -C
            BinOp::FMul
                if let Value::Inst(d) = self.arg(i, 0)
                    && let Op::FNeg(_) = self.f.inst(d).op
                    && let (
                        Type::Float(k),
                        Value::Const(Constant {
                            kind: ConstKind::Float(bits),
                            ..
                        }),
                    ) = (&self.f.inst(i).ty, self.arg(i, 1)) =>
            {
                let neg = bits ^ (1u128 << (k.bits() - 1));
                let x = self.arg(d, 0);
                Act::New(Box::new(Inst {
                    op: Op::Bin(BinOp::FMul, flags),
                    ty: Type::Float(*k),
                    args: vec![x, Value::Const(Constant::float(*k, neg))],
                    name: None,
                }))
            }
            BinOp::FMul if !flags.fmf.nnan => {
                let (l, r) = (
                    self.class(&self.arg(i, 0), 0),
                    self.class(&self.arg(i, 1), 0),
                );
                if l.nan || r.nan || (l.inf && r.zero) || (r.inf && l.zero) {
                    return Act::Nothing;
                }
                let mut nf = flags;
                nf.fmf.nnan = true;
                self.set_flags(i, nf);
                Act::Same
            }
            _ => Act::Nothing,
        }
    }

    /// `X / C` as `X * (1 / C)` when `1 / C` is exact.
    fn fdiv_constant(&mut self, i: InstId, flags: Flags) -> Act {
        let ty = self.f.inst(i).ty.clone();
        let (
            Type::Float(k),
            Value::Const(Constant {
                kind: ConstKind::Float(bits),
                ..
            }),
        ) = (&ty, self.arg(i, 1))
        else {
            return Act::Nothing;
        };
        let Some(inv) = exact_inverse(*k, bits) else {
            return Act::Nothing;
        };
        let x = self.arg(i, 0);
        Act::New(Box::new(Inst {
            op: Op::Bin(BinOp::FMul, flags),
            ty: ty.clone(),
            args: vec![x, Value::Const(Constant::float(*k, inv))],
            name: None,
        }))
    }

    /// LLVM's `computeKnownFPClass`, the part of it there is.
    fn class(&self, v: &Value, depth: u32) -> Class {
        match v {
            Value::Const(Constant {
                ty: Type::Float(k),
                kind: ConstKind::Float(bits),
            }) => {
                let (nan, inf, zero) = classify(*k, *bits);
                Class { nan, inf, zero }
            }
            Value::Inst(d) => {
                let inst = self.f.inst(*d);
                let mut c = match (&inst.op, &inst.ty) {
                    (Op::Cast(op @ (CastOp::SIToFP | CastOp::UIToFP), _), Type::Float(k)) => {
                        let Type::Int(w) = self.f.value_type(&inst.args[0]) else {
                            return ANY;
                        };
                        let magnitude = i64::from(w) - i64::from(*op == CastOp::SIToFP);
                        Class {
                            nan: false,
                            inf: max_exponent(*k) < magnitude,
                            zero: true,
                        }
                    }
                    (Op::FNeg(_), _) if depth < MAX_DEPTH => self.class(&inst.args[0], depth + 1),
                    _ => ANY,
                };
                let fmf = match &inst.op {
                    Op::Bin(_, f) | Op::Cast(_, f) => f.fmf,
                    Op::FNeg(f) => *f,
                    _ => Default::default(),
                };
                c.nan &= !fmf.nnan;
                c.inf &= !fmf.ninf;
                c
            }
            _ => ANY,
        }
    }

    /// LLVM's `visitFNeg` after `simplifyFNegInst`: `foldFNegIntoConstant`, `-(X - Y)` with
    /// `nsz`, `hoistFNegAboveFMulFDiv`.
    pub(super) fn fneg(&mut self, i: InstId, fmf: FastMath) -> Act {
        let Value::Inst(d) = self.arg(i, 0) else {
            return Act::Nothing;
        };
        if self.users[d.0 as usize].len() != 1 {
            return Act::Nothing;
        }
        let ty = self.f.inst(i).ty.clone();
        let Op::Bin(op, flags) = self.f.inst(d).op else {
            return Act::Nothing;
        };
        let (x, y) = (self.arg(d, 0), self.arg(d, 1));
        let neg = |c: &Value| c.as_const().and_then(super::super::fold::fneg);
        let of = |m: FastMath| Flags {
            fmf: m,
            ..Flags::default()
        };
        let new = |op: BinOp, m: FastMath, a: Value, b: Value| {
            Act::New(Box::new(Inst {
                op: Op::Bin(op, of(m)),
                ty: ty.clone(),
                args: vec![a, b],
                name: None,
            }))
        };
        let o = flags.fmf;
        match op {
            // -(X * C) -> X * -C
            BinOp::FMul if let Some(c) = neg(&y) => {
                let m = FastMath {
                    reassoc: fmf.reassoc && o.reassoc,
                    arcp: fmf.arcp && o.arcp,
                    contract: fmf.contract && o.contract,
                    afn: fmf.afn && o.afn,
                    nnan: fmf.nnan || o.nnan,
                    nsz: fmf.nsz || o.nsz,
                    ninf: fmf.ninf && o.ninf,
                };
                return new(BinOp::FMul, m, x, Value::Const(c));
            }
            // -(X / C) -> X / -C; -(C / X) -> -C / X
            BinOp::FDiv if neg(&y).is_some() || neg(&x).is_some() => {
                let m = FastMath {
                    nsz: fmf.nsz && o.nsz,
                    ninf: fmf.ninf && o.ninf,
                    ..fmf
                };
                return match neg(&y) {
                    Some(c) => new(BinOp::FDiv, m, x, Value::Const(c)),
                    None => new(
                        BinOp::FDiv,
                        m,
                        Value::Const(neg(&x).expect("a constant")),
                        y,
                    ),
                };
            }
            // -(X + C) -> -C - X, with nsz
            BinOp::FAdd
                if fmf.nsz
                    && let Some(c) = neg(&y) =>
            {
                return new(BinOp::FSub, fmf, Value::Const(c), x);
            }
            // -(X - Y) -> Y - X, with nsz
            BinOp::FSub if fmf.nsz => return new(BinOp::FSub, fmf, y, x),
            _ => {}
        }
        // hoistFNegAboveFMulFDiv: into the right of a product, the left of a quotient
        match op {
            BinOp::FMul => {
                let n = self.build(Op::FNeg(fmf), ty.clone(), vec![y], "");
                new(BinOp::FMul, fmf, x, n)
            }
            BinOp::FDiv => {
                let n = self.build(Op::FNeg(fmf), ty.clone(), vec![x], "");
                new(BinOp::FDiv, fmf, n, y)
            }
            _ => Act::Nothing,
        }
    }

    /// `sitofp` of what is not negative: `uitofp nneg`.
    pub(super) fn sitofp(&mut self, i: InstId) -> Act {
        let x = self.arg(i, 0);
        if !known(self.f, &x, 0).sign_bit_zero() {
            return Act::Nothing;
        }
        let flags = Flags {
            nneg: true,
            ..Default::default()
        };
        Act::New(Box::new(Inst {
            op: Op::Cast(CastOp::UIToFP, flags),
            ty: self.f.inst(i).ty.clone(),
            args: vec![x],
            name: None,
        }))
    }
}
