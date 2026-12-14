//! x86-64 的 [`IselTarget`]：公共选指令规则（`isel/`，如 `i128` 拆分）要的基本指令。
//!
//! 标志不进寄存器分配：读标志的 `cmov` / `setcc` 与产生它的 `cmp` / `test` 之间只放 `mov`（不改标志）。

use mlircontext::{OpId, ValueId};
use mlirformat::At;
use mlirformat::dialects::x86::{self, Size};

use super::super::isel::{Dest, IselTarget, Test};
use super::emit::{CC_NE, Emit};
use crate::Rewriter;

/// x86-64
pub(super) struct X86;

impl IselTarget for X86 {
    const LOOSE: bool = false;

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

    /// 落空为 `fallthrough`，否则 `jmp`
    fn jump(rw: &mut Rewriter<'_, '_>, (dest, dest_args): Dest, fall: bool, at: At) {
        if fall {
            rw.create_at(&x86::Fallthrough { dest, dest_args, ..Default::default() }, at);
        } else {
            rw.create_at(&x86::JmpRel32 { dest, dest_args, ..Default::default() }, at);
        }
    }

    /// `jcc`（取反即条件码最低位取反）；寄存器非零先 `test`
    fn cond_jump(rw: &mut Rewriter<'_, '_>, test: Test, negate: bool, (dest, dest_args): Dest, (fall, fall_args): Dest, at: At) {
        let (flags, cond) = match test {
            Test::Flags(f, c) => (f, c),
            Test::Nonzero(v) => {
                let t = rw.create_at(&x86::TestRr { dst: v, src: v, size: Size::Q, ..Default::default() }, at);
                (rw.ssa().op(t).result(0), CC_NE)
            }
        };
        let cond = if negate { cond ^ 1 } else { cond };
        rw.create_at(&x86::JccRel32 { flags, cond, dest, dest_args, fall, fall_args, ..Default::default() }, at);
    }

    fn cmp_at(rw: &mut Rewriter<'_, '_>, v: ValueId, rhs: Result<ValueId, i64>, at: At) -> ValueId {
        let cmp = match rhs {
            Ok(k) => rw.create_at(&x86::CmpRr { dst: v, src: k, size: Size::Q, ..Default::default() }, at),
            Err(k) => rw.create_at(&x86::CmpRi { dst: v, imm: k, size: Size::Q, ..Default::default() }, at),
        };
        rw.ssa().op(cmp).result(0)
    }
}
