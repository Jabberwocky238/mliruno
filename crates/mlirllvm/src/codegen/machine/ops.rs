//! The legalized instructions' operands as the backends read them.

use alloc::format;
use alloc::vec::Vec;

use crate::codegen::lir::{BlockId, Function, InstId, Op, Val};
use crate::ir::{Error, Type};

use super::{Constant, Func, MachineCode, Mvt};

/// The legalized instructions as the backends read them.
pub struct Ops;

/// A branch's target and the values it passes the target's parameters.
pub type Edge = (BlockId, Vec<Val>);

impl Ops {
    pub fn operand(f: &Func<'_>, i: InstId, k: usize) -> Result<Val, Error> {
        f.args(i).get(k).copied().ok_or_else(|| Error(format!("{:?} needs operand {k}", f.op(i))))
    }

    pub fn result(f: &Func<'_>, i: InstId) -> Result<Val, Error> {
        f.result(i).ok_or_else(|| Error(format!("{:?} has no result", f.op(i))))
    }

    /// The constant `v` is, sign-extended, if an integer constant defines it.
    pub fn constant(f: &Func<'_>, v: Val) -> Option<i64> {
        let def = f.def_of(v)?;
        let Type::Int(width) = *f.ty(v) else { return None };
        if !matches!(f.op(def), Op::Int(_)) {
            return None;
        }
        let bits = Constant::bits(f, def, Mvt::I64)?.cast_signed();
        Some(if width >= 64 { bits } else { bits << (64 - width) >> (64 - width) })
    }

    /// A conditional branch's condition and its two successors with their arguments.
    pub fn cond_br(f: &Func<'_>, i: InstId) -> Result<(Val, [Edge; 2]), Error> {
        let Op::CondBr { then, else_, .. } = *f.op(i) else { return Err(Error("not a conditional branch".into())) };
        let c = Self::operand(f, i, 0)?;
        Ok((c, [(then, f.branch_args(i, 0).to_vec()), (else_, f.branch_args(i, 1).to_vec())]))
    }

    /// The machine code of every function of `fs` by `code`, on `x`: in the order they come.
    pub fn codes<X: moremath::Executor + Sync>(fs: &[Function], x: &X, code: &(dyn Fn(&Function) -> Result<MachineCode, Error> + Sync)) -> Result<Vec<MachineCode>, Error> {
        let tasks: Vec<_> = fs.iter().map(|f| move || code(f)).collect();
        moremath::Executor::execute(x, tasks).into_iter().collect()
    }
}
