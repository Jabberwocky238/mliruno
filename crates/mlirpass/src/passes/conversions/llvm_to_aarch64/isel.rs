//! AArch64 的 [`IselTarget`]：公共选指令规则（`isel/`，如 `i128` 拆分）要的基本指令。

use mlircontext::{OpId, ValueId};
use mlirformat::At;
use mlirformat::dialects::aarch64::{self, Cond, Gpr};

use super::super::isel::{Dest, IselTarget, Test};
use super::emit::{Emit, R31};
use crate::Rewriter;

/// AArch64
pub(super) struct Aarch64;

impl IselTarget for Aarch64 {
    const LOOSE: bool = true;

    type E<'r, 's, 'a>
        = Emit<'r, 's, 'a>
    where
        's: 'r,
        'a: 's;

    fn emit<'r, 's, 'a>(rw: &'r mut Rewriter<'s, 'a>, at: OpId) -> Emit<'r, 's, 'a>
    where
        's: 'r,
        'a: 's,
    {
        Emit::new(rw, at)
    }

    /// 落空为 `fallthrough`，否则 `b`
    fn jump(rw: &mut Rewriter<'_, '_>, (dest, dest_args): Dest, fall: bool, at: At) {
        if fall {
            rw.create_at(&aarch64::Fallthrough { dest, dest_args }, at);
        } else {
            rw.create_at(&aarch64::B { dest, dest_args, ..Default::default() }, at);
        }
    }

    /// `b.cond`（取反即条件码最低位取反）；寄存器非零为 `cbnz`，取反为 `cbz`
    fn cond_jump(rw: &mut Rewriter<'_, '_>, test: Test, negate: bool, (dest, dest_args): Dest, (fall, fall_args): Dest, at: At) {
        match test {
            Test::Flags(flags, cond) => {
                let cond = Cond(if negate { cond ^ 1 } else { cond });
                rw.create_at(&aarch64::BCond { flags, cond, dest, dest_args, fall, fall_args, ..Default::default() }, at);
            }
            Test::Nonzero(rt) if negate => {
                rw.create_at(&aarch64::Cbz { rt, wide: true, dest, dest_args, fall, fall_args, ..Default::default() }, at);
            }
            Test::Nonzero(rt) => {
                rw.create_at(&aarch64::Cbnz { rt, wide: true, dest, dest_args, fall, fall_args, ..Default::default() }, at);
            }
        }
    }

    /// `subs xzr, v, k` / `subs xzr, v, #k` / `adds xzr, v, #-k`
    fn cmp_at(rw: &mut Rewriter<'_, '_>, rn: ValueId, rhs: Result<ValueId, i64>, at: At) -> ValueId {
        let rd = Gpr::x(R31);
        let cmp = match rhs {
            Ok(k) => rw.create_at(&aarch64::SubsShift { rn, rm: k, rd, shift: 0, amount: 0 }, at),
            Err(k) if k >= 0 => rw.create_at(&aarch64::SubsImm { rn, rd, imm12: k as u16, lsl12: false }, at),
            Err(k) => rw.create_at(&aarch64::AddsImm { rn, rd, imm12: (-k) as u16, lsl12: false }, at),
        };
        rw.ssa().op(cmp).result(1)
    }
}
