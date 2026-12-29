//! `aarch64.ldp_q_post`：LDP（SIMD 与浮点，后变址，128 位），`ldp <Qt>, <Qt2>, [<Xn|SP>], #imm`：连着取两个 q 寄存器，
//! 再把基址加上偏移写回。

use mlircontext::{StaticSingleAssignment, ValueId};

use super::reg::{FprQ, GprXSp};
use crate::{mlir, PairOff};

/// LDP（q，后变址）：从 `rn` 起取 32 字节，回写 `rn + offset`（同 LLVM 展开的 `ldr q` 配对加后增量）
#[mlir::op(
    "aarch64.ldp_q_post",
    format = "$rn attr-dict `:` type($rn) `->` type($rt) `,` type($rt2) `,` type($wb)",
    asmfmt = "`ldp` $rt `,` $rt2 `,` `[` $rn `]` `,` `#` $offset",
    mcfmt = "10 101 1 001 1 offset:7 rt2:5 {wb,rn}:5 rt:5",
    traits(CustomMemAccess)
)]
#[derive(PartialEq)]
pub struct LdpQPost {
    /// 基址 Rn（编号 31 为 SP；与回写的 `wb` 同一个寄存器）
    #[dtype(reg = GprXSp)]
    pub rn: ValueId,
    /// 回写时加的字节数（16 的倍数，-1024..=1008）
    pub offset: PairOff<16>,
    /// 第一个取到的 Qt（低地址）
    #[dtype]
    pub rt: FprQ,
    /// 第二个取到的 Qt2（高地址）
    #[dtype]
    pub rt2: FprQ,
    /// 回写后的基址
    #[dtype]
    pub wb: GprXSp,
}

/// 读 `rn` 起的 32 字节（后变址：地址是加之前的基址）
impl crate::MemAccess for LdpQPost {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &StaticSingleAssignment<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(alloc::vec![crate::Access::read(self.rn, crate::AccessSize::Fixed(Some(32)))])
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::check_asm_mc;
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<LdpQPost>(&[("ldp q0, q1, [x2], #64", 0xACC2_0440)]);
    }
}
