//! `aarch64.ldp_d`：LDP（SIMD 与浮点，偏移，64 位），`ldp <Dt>, <Dt2>, ...`：
//! 连着取两个 d 寄存器（序言 / 尾声保存恢复 v8–v15 的低 64 位、相邻两条 `ldr d` 配对）。

use mlircontext::{StaticSingleAssignment, ValueId};

use super::reg::{FprD, GprXSp};
use crate::{mlir, PairOff};

/// LDP（d，偏移）：从 rn + offset 取 16 字节（同 LLVM 序言 / 尾声的 `ldp d8, d9`）
#[mlir::op(
    "aarch64.ldp_d",
    format = "$rn attr-dict `:` type($rn) `->` type($rt) `,` type($rt2)",
    asmfmt = "`ldp` $rt `,` $rt2 `,` `[` $rn `,` `#` $offset `]`",
    mcfmt = "01 101 1 010 1 offset:7 rt2:5 rn:5 rt:5",
    traits(CustomMemAccess)
)]
#[derive(PartialEq)]
pub struct LdpD {
    /// 基址 Rn（编号 31 为 SP）
    #[dtype(reg = GprXSp)]
    pub rn: ValueId,
    /// 字节偏移（8 的倍数，-512..=504）
    pub offset: PairOff<8>,
    /// 第一个取到的（低地址）
    #[dtype]
    pub rt: FprD,
    /// 第二个取到的（高地址）
    #[dtype]
    pub rt2: FprD,
}

/// 读 rn + offset 起的 16 字节
impl crate::MemAccess for LdpD {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &StaticSingleAssignment<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(alloc::vec![crate::Access { offset: self.offset.0, ..crate::Access::read(self.rn, crate::AccessSize::Fixed(Some(16))) }])
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::check_asm_mc;
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<LdpD>(&[("ldp d0, d1, [x2, #16]", 0x6D410440), ("ldp d0, d1, [x2, #-16]", 0x6D7F0440)]);
    }
}
