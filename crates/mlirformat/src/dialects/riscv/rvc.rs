//! 压缩指令（C 扩展）的选用 [`Rvc`]，与压缩跳转的位移位段。不是 op。
//!
//! 每种 16 位形式是一个单独的 op（`riscv.c_addi` 等，编码在各自的 `mcfmt` 里）；C 扩展启用与否就看这些 op 有没有注册
//! （[`Riscv::register_c`](super::Riscv::register_c)）。基础 op 编码时依次试它能压成的那几种（优先次序与 llvm-mc 相同，同 LLVM
//! 发射时的 `compressInst`），都不行就编 4 字节。
//! 压缩跳转 `c.j` / `c.beqz` / `c.bnez` 射程不同，见 `jump.rs`。

use mlircontext::{Context, Op, StaticSingleAssignment, ValueId};

use super::reg::{Gpr, Reg};
use crate::{McOut, MCPrint};

/// 基础 op 编码时选压缩形式
pub(super) struct Rvc<'s, 'c, 'd> {
    ctx: &'s Context,
    ssa: &'s StaticSingleAssignment<'c>,
    out: &'s mut McOut<'d>,
}

impl<'s, 'c, 'd> Rvc<'s, 'c, 'd> {
    pub(super) fn new(ctx: &'s Context, ssa: &'s StaticSingleAssignment<'c>, out: &'s mut McOut<'d>) -> Self {
        Self { ctx, ssa, out }
    }

    /// 压缩形式 `op` 已注册且编得出（寄存器、立即数都合）就写进输出
    pub(super) fn put<T: Op + MCPrint>(&mut self, op: T) -> bool {
        self.out.has::<T>() && op.mc_print(self.ctx, self.ssa, self.out).is_ok()
    }

    /// 值 `v` 就是寄存器 `r`
    pub(super) fn is(&self, v: ValueId, r: Gpr) -> bool {
        Gpr::from_ty(self.ssa.cfg().interners(), self.ssa.value(v).ty()) == Ok(r)
    }
}

/// 立即数的位段：（立即数高位，低位，在指令中的最低位）
type Layout = &'static [(u32, u32, u32)];

/// `c.j` 的位移
pub(super) const L_J: Layout = &[(11, 11, 12), (4, 4, 11), (9, 8, 9), (10, 10, 8), (6, 6, 7), (7, 7, 6), (3, 1, 3), (5, 5, 2)];
/// `c.beqz` / `c.bnez` 的位移
pub(super) const L_B: Layout = &[(8, 8, 12), (4, 3, 10), (7, 6, 5), (2, 1, 3), (5, 5, 2)];

/// 按位段把立即数散进指令
pub(super) const fn scatter(layout: Layout, imm: i64) -> u16 {
    let mut w = 0u32;
    let mut i = 0;
    while i < layout.len() {
        let (hi, lo, at) = layout[i];
        let width = hi - lo + 1;
        w |= ((imm as u32 >> lo) & ((1 << width) - 1)) << at;
        i += 1;
    }
    w as u16
}

/// 从指令里按位段收回立即数（`signed` 时最高位为符号位）
pub(super) const fn gather(layout: Layout, w: u16, signed: bool) -> i64 {
    let mut v = 0u32;
    let mut top = 0;
    let mut i = 0;
    while i < layout.len() {
        let (hi, lo, at) = layout[i];
        let width = hi - lo + 1;
        v |= ((w as u32 >> at) & ((1 << width) - 1)) << lo;
        if hi + 1 > top {
            top = hi + 1;
        }
        i += 1;
    }
    if signed {
        let s = 32 - top;
        ((v << s) as i32 >> s) as i64
    } else {
        v as i64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layouts() {
        // c.j / c.beqz 位移来回
        for off in [-2048i64, -2, 0, 2, 2046] {
            assert_eq!(gather(L_J, scatter(L_J, off), true), off);
        }
        for off in [-256i64, -2, 2, 254] {
            assert_eq!(gather(L_B, scatter(L_B, off), true), off);
        }
    }
}
