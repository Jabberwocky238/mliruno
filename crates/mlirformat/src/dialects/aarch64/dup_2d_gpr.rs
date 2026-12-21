//! `aarch64.dup_2d_gpr`：DUP（general），`dup <Vd>.2d, <xn>`：通用寄存器的低位铺满各道。

use mlircontext::ValueId;

use super::reg::GprX;
use super::vreg::V2d;
use crate::mlir;

/// DUP（general）：通用寄存器（低 64 位）铺满 `2d`
#[mlir::op(
    "aarch64.dup_2d_gpr",
    format = "$rn attr-dict `:` type($rn) `->` type($rd)",
    asmfmt = "`dup` $rd `,` $rn",
    mcfmt = "0 1 0 01110000 01000 0 0001 1 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct DupGpr2d {
    /// 源 Rn
    #[dtype(reg = GprX)]
    pub rn: ValueId,
    /// 结果 Vd
    #[dtype]
    pub rd: V2d,
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::check_asm_mc;
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -mattr=+neon -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<DupGpr2d>(&[("dup v0.2d, x1", 0x4E08_0C20)]);
    }
}
