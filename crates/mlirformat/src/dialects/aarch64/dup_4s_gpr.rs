//! `aarch64.dup_4s_gpr`：DUP（general），`dup <Vd>.4s, <wn>`：通用寄存器的低位铺满各道。

use mlircontext::ValueId;

use super::reg::GprW;
use super::vreg::V4s;
use crate::mlir;

/// DUP（general）：通用寄存器（低 32 位）铺满 `4s`
#[mlir::op(
    "aarch64.dup_4s_gpr",
    format = "$rn attr-dict `:` type($rn) `->` type($rd)",
    asmfmt = "`dup` $rd `,` $rn",
    mcfmt = "0 1 0 01110000 00100 0 0001 1 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct DupGpr4s {
    /// 源 Rn
    #[dtype(reg = GprW)]
    pub rn: ValueId,
    /// 结果 Vd
    #[dtype]
    pub rd: V4s,
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::check_asm_mc;
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -mattr=+neon -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<DupGpr4s>(&[("dup v0.4s, w1", 0x4E04_0C20)]);
    }
}
