//! `aarch64.ldp_q`：LDP（SIMD 与浮点，偏移，128 位），`ldp <Qt>, <Qt2>, [<Xn|SP>, #imm]`：连着取两个 q 寄存器。

use mlircontext::{StaticSingleAssignment, ValueId};

use super::reg::{FprQ, GprXSp};
use crate::{mlir, PairOff};

/// LDP（q）：从 `rn + offset` 起取 32 字节到两个 q 寄存器（同 LLVM 把相邻的两条 `ldr q` 配成一条）
#[mlir::op(
    "aarch64.ldp_q",
    format = "$rn attr-dict `:` type($rn) `->` type($rt) `,` type($rt2)",
    asmfmt = "`ldp` $rt `,` $rt2 `,` `[` $rn `,` `#` $offset `]`",
    mcfmt = "10 101 1 010 1 offset:7 rt2:5 rn:5 rt:5",
    traits(CustomMemAccess)
)]
#[derive(PartialEq)]
pub struct LdpQ {
    /// 基址 Rn（编号 31 为 SP）
    #[dtype(reg = GprXSp)]
    pub rn: ValueId,
    /// 字节偏移（16 的倍数，-1024..=1008）
    pub offset: PairOff<16>,
    /// 第一个取到的 Qt（低地址）
    #[dtype]
    pub rt: FprQ,
    /// 第二个取到的 Qt2（高地址）
    #[dtype]
    pub rt2: FprQ,
}

/// 读 `rn + offset` 起的 32 字节
impl crate::MemAccess for LdpQ {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &StaticSingleAssignment<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(alloc::vec![crate::Access { offset: self.offset.0, ..crate::Access::read(self.rn, crate::AccessSize::Fixed(Some(32))) }])
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::check_asm_mc;
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<LdpQ>(&[("ldp q0, q1, [x2, #32]", 0xAD41_0440), ("ldp q0, q1, [x2, #-32]", 0xAD7F_0440)]);
    }
}
