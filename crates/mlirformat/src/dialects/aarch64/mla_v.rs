//! `aarch64.mla_v`：MLA（向量），`mla <Vd>.<T>, <Vn>.<T>, <Vm>.<T>`：累加逐道乘积（acc + rn·rm）。

use mlircontext::ValueId;

use super::vreg::VReg;
use crate::mlir;

/// MLA（向量）：累加逐道乘积（acc + rn·rm）
#[mlir::op(
    "aarch64.mla_v",
    format = "$acc `,` $rn `,` $rm attr-dict `:` type($acc) `,` type($rn) `,` type($rm) `->` type($rd)",
    asmfmt = "`mla` $rd `,` $rn `,` $rm",
    mcfmt = "0 {rd.q,acc.q,rn.q,rm.q}:1 0 01110 {rd.size,acc.size,rn.size,rm.size}:2 1 rm:5 10010 1 rn:5 {rd,acc}:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct MlaV {
    /// 累加的旧值（寄存器与 `rd` 相同）
    #[dtype(reg = VReg)]
    pub acc: ValueId,
    /// 源 Vn
    #[dtype(reg = VReg)]
    pub rn: ValueId,
    /// 源 Vm
    #[dtype(reg = VReg)]
    pub rm: ValueId,
    /// 结果 Vd（排列在它的类型上，各源按同一排列读）
    #[dtype]
    pub rd: VReg,
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::check_asm_mc;
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -mattr=+neon -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<MlaV>(&[("mla v0.4s, v1.4s, v2.4s", 0x4EA2_9420), ("mla v0.8h, v1.8h, v2.8h", 0x4E62_9420), ("mla v3.2s, v4.2s, v5.2s", 0x0EA5_9483)]);
    }
}
