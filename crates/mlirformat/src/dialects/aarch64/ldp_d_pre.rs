//! `aarch64.ldp_d_pre`：LDP（SIMD 与浮点，前变址，64 位），`ldp <Dt>, <Dt2>, ...`：
//! 连着取两个 d 寄存器（序言 / 尾声保存恢复 v8–v15 的低 64 位、相邻两条 `ldr d` 配对）。

use mlircontext::{StaticSingleAssignment, ValueId};

use super::reg::{FprD, GprXSp};
use crate::{mlir, PairOff};

/// LDP（d，前变址）：从 rn + offset（并回写） 取 16 字节（同 LLVM 序言 / 尾声的 `ldp d8, d9`）
#[mlir::op(
    "aarch64.ldp_d_pre",
    format = "$rn attr-dict `:` type($rn) `->` type($rt) `,` type($rt2) `,` type($wb)",
    asmfmt = "`ldp` $rt `,` $rt2 `,` `[` $rn `,` `#` $offset `]` `!`",
    mcfmt = "01 101 1 011 1 offset:7 rt2:5 {wb,rn}:5 rt:5",
    traits(CustomMemAccess)
)]
#[derive(PartialEq)]
pub struct LdpDPre {
    /// 基址 Rn（编号 31 为 SP；与回写的 `wb` 同一个寄存器）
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
    /// 回写后的基址
    #[dtype]
    pub wb: GprXSp,
}

/// 读 rn + offset（并回写） 起的 16 字节
impl crate::MemAccess for LdpDPre {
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
        check_asm_mc::<LdpDPre>(&[("ldp d8, d9, [sp, #-32]!", 0x6DFE27E8)]);
    }
}
