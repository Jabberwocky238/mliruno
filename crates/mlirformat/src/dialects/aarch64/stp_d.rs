//! `aarch64.stp_d`：STP（SIMD 与浮点，偏移，64 位），`stp <Dt>, <Dt2>, ...`：
//! 连着存两个 d 寄存器（序言 / 尾声保存恢复 v8–v15 的低 64 位、相邻两条 `str d` 配对）。

use mlircontext::{StaticSingleAssignment, ValueId};

use super::reg::{FprD, GprXSp};
use crate::{mlir, PairOff};

/// STP（d，偏移）：往 rn + offset 存 16 字节（同 LLVM 序言 / 尾声的 `stp d8, d9`）
#[mlir::op(
    "aarch64.stp_d",
    format = "$rt `,` $rt2 `,` $rn attr-dict `:` type($rt) `,` type($rt2) `,` type($rn)",
    asmfmt = "`stp` $rt `,` $rt2 `,` `[` $rn `,` `#` $offset `]`",
    mcfmt = "01 101 1 010 0 offset:7 rt2:5 rn:5 rt:5",
    traits(CustomMemAccess)
)]
#[derive(PartialEq)]
pub struct StpD {
    /// 第一个存的（低地址）
    #[dtype(reg = FprD)]
    pub rt: ValueId,
    /// 第二个存的（高地址）
    #[dtype(reg = FprD)]
    pub rt2: ValueId,
    /// 基址 Rn（编号 31 为 SP）
    #[dtype(reg = GprXSp)]
    pub rn: ValueId,
    /// 字节偏移（8 的倍数，-512..=504）
    pub offset: PairOff<8>,
}

/// 写 rn + offset 起的 16 字节
impl crate::MemAccess for StpD {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &StaticSingleAssignment<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(alloc::vec![crate::Access { offset: self.offset.0, ..crate::Access::write(self.rn, crate::AccessSize::Fixed(Some(16))) }])
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::check_asm_mc;
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<StpD>(&[("stp d0, d1, [x2, #16]", 0x6D010440), ("stp d8, d9, [sp, #-16]", 0x6D3F27E8)]);
    }
}
