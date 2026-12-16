//! 漏斗移位（`llvm.intr.fshl` / `fshr`）的 x86 专门指令；规则在 `conversions/isel/rotate.rs`。
//!
//! 64 位、两个操作数相同：常量位移选 `rol` / `ror` 立即数，可变位移把位移量拷进 `rcx` 选 `rol` / `ror cl`
//! （硬件按 64 取模，正合漏斗移位的语义）。

use crate::behaviors::IntForm;
use mlircontext::ValueId;
use mlirformat::dialects::x86;

use crate::behaviors::Funnel;
use super::emit::{Emit, XV, phys};

impl<W: IntForm> Emit<'_, '_, '_, W> {
    /// 见 [`Isel::funnel`](crate::behaviors::Isel::funnel)
    pub(super) fn funnel_fast(&mut self, f: &Funnel) -> Option<ValueId> {
        if !(f.same && f.w == 64) {
            return None;
        }
        let x = f.x;
        Some(match f.k {
            Some(k) => {
                let imm = i64::from(k);
                if f.left { self.v(&x86::RolRi { src1: x, imm, dst: XV, ..Default::default() }) } else { self.v(&x86::RorRi { src1: x, imm, dst: XV, ..Default::default() }) }
            }
            None => {
                let cl = self.mv_to(f.n, phys(1));
                if f.left { self.v(&x86::RolRf { src1: x, cl, dst: XV, ..Default::default() }) } else { self.v(&x86::RorRf { src1: x, cl, dst: XV, ..Default::default() }) }
            }
        })
    }
}
