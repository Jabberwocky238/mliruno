//! 漏斗移位（`llvm.intr.fshl` / `fshr`）的 x86 专门指令；规则在 `conversions/isel/rotate.rs`。
//!
//! 64 / 32 位、两个操作数相同：常量位移选 `rol` / `ror` 立即数，可变位移把位移量拷进 `rcx` 选 `rol` / `ror cl`
//! （硬件按位宽取模，正合漏斗移位的语义）。

use crate::behaviors::IntForm;
use mlircontext::ValueId;
use mlirformat::dialects::x86::{self, Gpr, Size};

use crate::behaviors::Funnel;
use super::emit::{Emit, phys};

impl<W: IntForm> Emit<'_, '_, '_, W> {
    /// 见 [`ISel::funnel`](crate::behaviors::ISel::funnel)
    pub(super) fn funnel_fast(&mut self, f: &Funnel) -> Option<ValueId> {
        let size = match f.w {
            64 => Size::Q,
            32 if f.loose => Size::D,
            _ => return None,
        };
        if !f.same {
            return None;
        }
        let (x, dst) = (f.x, Gpr { size, num: None });
        Some(match f.k {
            Some(k) => {
                let imm = i64::from(k);
                if f.left { self.v(&x86::RolRi { src1: x, imm, dst, ..Default::default() }) } else { self.v(&x86::RorRi { src1: x, imm, dst, ..Default::default() }) }
            }
            None => {
                let cl = self.mv_to(f.n, phys(1));
                if f.left { self.v(&x86::RolRf { src1: x, cl, dst, ..Default::default() }) } else { self.v(&x86::RorRf { src1: x, cl, dst, ..Default::default() }) }
            }
        })
    }
}
