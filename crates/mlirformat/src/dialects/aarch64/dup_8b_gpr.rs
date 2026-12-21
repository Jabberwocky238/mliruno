//! `aarch64.dup_8b_gpr`：DUP（general），`dup <Vd>.8b, <wn>`：通用寄存器的低位铺满各道。

use mlircontext::ValueId;

use super::reg::GprW;
use super::vreg::V8b;
use crate::mlir;

/// DUP（general）：通用寄存器（低 8 位）铺满 `8b`
#[mlir::op(
    "aarch64.dup_8b_gpr",
    format = "$rn attr-dict `:` type($rn) `->` type($rd)",
    asmfmt = "`dup` $rd `,` $rn",
    mcfmt = "0 0 0 01110000 00001 0 0001 1 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct DupGpr8b {
    /// 源 Rn
    #[dtype(reg = GprW)]
    pub rn: ValueId,
    /// 结果 Vd
    #[dtype]
    pub rd: V8b,
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::check_asm_mc;
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -mattr=+neon -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<DupGpr8b>(&[("dup v0.8b, w1", 0x0E01_0C20)]);
    }
}
