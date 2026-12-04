//! `select` in `instcombine` (LLVM's `visitSelectInst`), the part of it there is: a `select` of
//! an integer compare's operands made a min / max intrinsic (`canonicalizeSPF` with
//! `matchSelectPattern`'s plain flavors).
//!
//! Not (yet): clamps, min / max of `not`s or of signed compares against constants, `abs`,
//! floating-point min / max, and the other `select` folds.

use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec;

use super::super::fold;
use super::{Act, Combiner};
use crate::ir::{Call, ConstKind, Constant, FunctionType, IPred, Inst, InstId, Op, Type, Value};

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
