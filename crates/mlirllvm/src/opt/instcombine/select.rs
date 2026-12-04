//! `select` in `instcombine` (LLVM's `visitSelectInst`), the part of it there is: a `select` of
//! an integer compare's operands made a min / max intrinsic (`canonicalizeSPF` with
//! `matchSelectPattern`'s plain flavors). Also the `and` of a bool extended made a `select`
//! (`visitAnd`).
//!
//! Not (yet): clamps, min / max of `not`s or of signed compares against constants, `abs`,
//! floating-point min / max, and the other `select` folds.

use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec;

use super::super::fold;
use super::{Act, Combiner, int_of, ones};
use crate::ir::{
    BinOp, Call, CastOp, ConstKind, Constant, Flags, FunctionType, IPred, Inst, InstId, Op, Type,
    Value,
};

/// A min / max flavor (LLVM's `SelectPatternFlavor`), as its intrinsic's name.
fn flavor(pred: IPred) -> Option<&'static str> {
    Some(match pred {
        IPred::Sgt | IPred::Sge => "smax",
        IPred::Slt | IPred::Sle => "smin",
        IPred::Ugt | IPred::Uge => "umax",
        IPred::Ult | IPred::Ule => "umin",
        _ => return None,
    })
}

/// LLVM's intrinsic name suffix of a type (`i32`, `v4i32`).
fn suffix(t: &Type) -> Option<String> {
    Some(match t {
        Type::Int(w) => format!("i{w}"),
        Type::Vector {
            len,
            scalable: false,
            elem,
        } => format!("v{len}{}", suffix(elem)?),
        _ => return None,
    })
}

impl Combiner<'_> {
    /// `visitAnd`'s `(-(X & 1)) & Y` as `(-(X & 1)) == 0 ? 0 : Y` (the negation of one use).
    pub(super) fn and_neg_bit(&mut self, i: InstId) -> Option<Act> {
        let ty = self.f.inst(i).ty.clone();
        let Type::Int(w) = ty else {
            return None;
        };
        let (x, y) = (self.arg(i, 0), self.arg(i, 1));
        for (neg, other) in [(&x, &y), (&y, &x)] {
            let Some(n) = neg.as_inst() else { continue };
            if self.users[n.0 as usize].len() != 1
                || !matches!(self.f.inst(n).op, Op::Bin(BinOp::Sub, _))
                || int_of(&self.arg(n, 0)).is_none_or(|(_, c)| c != 0)
            {
                continue;
            }
            let Some(a) = self.arg(n, 1).as_inst() else { continue };
            if !matches!(self.f.inst(a).op, Op::Bin(BinOp::And, _))
                || int_of(&self.arg(a, 1)).is_none_or(|(_, c)| c != 1)
            {
                continue;
            }
            let zero = Value::Const(Constant::int(w, 0));
            let cmp = self.build(Op::ICmp(IPred::Eq, false), Type::I1, vec![neg.clone(), zero.clone()], "");
            return Some(Act::New(Box::new(Inst {
                op: Op::Select(Default::default()),
                ty,
                args: vec![cmp, zero, other.clone()],
                name: None,
            })));
        }
        None
    }

    /// `visitAnd`'s `and` of a bool extended, either way round: `sext(A) & B` is
    /// `A ? B : 0`, `~sext(A) & B` is `A ? 0 : B`, `zext(A) & B` (the `zext` of one use)
    /// `A ? (B & 1) : 0`.
    pub(super) fn and_bool(&mut self, i: InstId) -> Option<Act> {
        let ty = self.f.inst(i).ty.clone();
        let Type::Int(w) = ty else {
            return None;
        };
        let zero = Value::Const(Constant::int(w, 0));
        let ext = |s: &Self, v: &Value, op: CastOp| {
            let d = v.as_inst()?;
            match s.f.inst(d).op {
                Op::Cast(o, _) if o == op && s.f.value_type(&s.arg(d, 0)) == Type::I1 => {
                    Some((d, s.arg(d, 0)))
                }
                _ => None,
            }
        };
        let select = |a: Value, t: Value, e: Value| {
            Act::New(Box::new(Inst {
                op: Op::Select(Default::default()),
                ty: ty.clone(),
                args: vec![a, t, e],
                name: None,
            }))
        };
        let (x, y) = (self.arg(i, 0), self.arg(i, 1));
        for (v, b) in [(&x, &y), (&y, &x)] {
            if let Some((_, a)) = ext(self, v, CastOp::SExt) {
                return Some(select(a, b.clone(), zero));
            }
        }
        for (v, b) in [(&x, &y), (&y, &x)] {
            if let Some(n) = v.as_inst()
                && let Op::Bin(BinOp::Xor, _) = self.f.inst(n).op
                && int_of(&self.arg(n, 1)).is_some_and(|(nw, c)| c == ones(nw))
                && let Some((_, a)) = ext(self, &self.arg(n, 0), CastOp::SExt)
            {
                return Some(select(a, zero, b.clone()));
            }
        }
        for (v, b) in [(&x, &y), (&y, &x)] {
            if let Some((d, a)) = ext(self, v, CastOp::ZExt)
                && self.users[d.0 as usize].len() == 1
            {
                let masked = self.build(
                    Op::Bin(BinOp::And, Flags::default()),
                    Type::Int(w),
                    vec![b.clone(), Value::Const(Constant::int(w, 1))],
                    "",
                );
                return Some(select(a, masked, zero));
            }
        }
        None
    }

    /// LLVM's `visitSelectInst`.
    pub(super) fn select(&mut self, i: InstId) -> Act {
        if let Some(v) = super::simplify(&self.query(i), i) {
            return self.replace(i, v);
        }
        let (c, t, e) = (self.arg(i, 0), self.arg(i, 1), self.arg(i, 2));
        let ty = self.f.inst(i).ty.clone();
        let Value::Inst(ci) = c else {
            return Act::Nothing;
        };
        let Op::ICmp(pred, _) = self.f.inst(ci).op else {
            return Act::Nothing;
        };
        // canonicalizeSPF: TrueVal of an integer type
        let elem_int = match &ty {
            Type::Int(_) => true,
            Type::Vector { elem, .. } => matches!(**elem, Type::Int(_)),
            _ => false,
        };
        if !elem_int {
            return Act::Nothing;
        }
        // matchSelectPattern: LHS and RHS the compare's operands as they were
        let (l, r) = (self.arg(ci, 0), self.arg(ci, 1));
        let p = if t == r && e == l {
            pred.swapped()
        } else if t == l && e == r {
            pred
        } else {
            return Act::Nothing;
        };
        let Some(kind) = flavor(p) else {
            return Act::Nothing;
        };
        let Some(sfx) = suffix(&ty) else {
            return Act::Nothing;
        };
        // CreateBinaryIntrinsic through the InstSimplifyFolder: of one value twice, that
        if l == r {
            return self.replace(i, l);
        }
        if let (Some(x), Some(y)) = (
            l.as_const().and_then(fold::int),
            r.as_const().and_then(fold::int),
        ) {
            let (w, a, b) = (x.0, x.1, y.1);
            let (sa, sb) = (crate::ir::sign_extend(a, w), crate::ir::sign_extend(b, w));
            let pick_a = match kind {
                "smax" => sa >= sb,
                "smin" => sa <= sb,
                "umax" => a >= b,
                _ => a <= b,
            };
            return self.replace(
                i,
                Value::Const(Constant::int(w, if pick_a { a } else { b })),
            );
        }
        let name = format!("llvm.{kind}.{sfx}");
        let fty = Type::Function(Box::new(FunctionType {
            ret: ty.clone(),
            params: vec![ty.clone(), ty.clone()],
            vararg: false,
        }));
        self.declare(&name, &fty);
        let callee = Value::Const(Constant {
            ty: Type::Ptr(0),
            kind: ConstKind::Global(name),
        });
        self.at = i;
        let call = Inst {
            op: Op::Call(Call {
                fty,
                ..Call::default()
            }),
            ty,
            args: vec![callee, l, r],
            name: None,
        };
        let n = self.insert(call, i);
        self.add(n);
        self.replace(i, Value::Inst(n))
    }
}
