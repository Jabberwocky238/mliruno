//! `aarch64.stp_q`：STP（SIMD 与浮点，偏移，128 位），`stp <Qt>, <Qt2>, ...`：
//! 连着存两个 q 寄存器（序言 / 尾声保存恢复 v8–v15 的低 64 位、相邻两条 `str q` 配对）。

use mlircontext::{StaticSingleAssignment, ValueId};

use super::reg::{FprQ, GprXSp};
use crate::{mlir, PairOff};

/// STP（q，偏移）：往 rn + offset 存 32 字节（同 LLVM 序言 / 尾声的 `stp d8, d9`）
#[mlir::op(
    "aarch64.stp_q",
    format = "$rt `,` $rt2 `,` $rn attr-dict `:` type($rt) `,` type($rt2) `,` type($rn)",
    asmfmt = "`stp` $rt `,` $rt2 `,` `[` $rn `,` `#` $offset `]`",
    mcfmt = "10 101 1 010 0 offset:7 rt2:5 rn:5 rt:5",
    traits(CustomMemAccess)
)]
#[derive(PartialEq)]
pub struct StpQ {
    /// 第一个存的（低地址）
    #[dtype(reg = FprQ)]
    pub rt: ValueId,
    /// 第二个存的（高地址）
    #[dtype(reg = FprQ)]
    pub rt2: ValueId,
    /// 基址 Rn（编号 31 为 SP）
    #[dtype(reg = GprXSp)]
    pub rn: ValueId,
    /// 字节偏移（16 的倍数，-1024..=1008）
    pub offset: PairOff<16>,
}

/// 写 rn + offset 起的 32 字节
impl crate::MemAccess for StpQ {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &StaticSingleAssignment<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(alloc::vec![crate::Access { offset: self.offset.0, ..crate::Access::write(self.rn, crate::AccessSize::Fixed(Some(32))) }])
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::check_asm_mc;
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<StpQ>(&[("stp q0, q1, [x2, #32]", 0xAD010440), ("stp q0, q1, [x2, #-32]", 0xAD3F0440)]);
    }
}
