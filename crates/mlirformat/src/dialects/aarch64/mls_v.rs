//! `aarch64.mls_v`：MLS（向量），`mls <Vd>.<T>, <Vn>.<T>, <Vm>.<T>`：减去逐道乘积（acc − rn·rm）。

use mlircontext::ValueId;

use super::vreg::VReg;
use crate::mlir;

/// MLS（向量）：减去逐道乘积（acc − rn·rm）
#[mlir::op(
    "aarch64.mls_v",
    format = "$acc `,` $rn `,` $rm attr-dict `:` type($acc) `,` type($rn) `,` type($rm) `->` type($rd)",
    asmfmt = "`mls` $rd `,` $rn `,` $rm",
    mcfmt = "0 {rd.q,acc.q,rn.q,rm.q}:1 1 01110 {rd.size,acc.size,rn.size,rm.size}:2 1 rm:5 10010 1 rn:5 {rd,acc}:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct MlsV {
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
        check_asm_mc::<MlsV>(&[("mls v0.4s, v1.4s, v2.4s", 0x6EA2_9420), ("mls v3.16b, v4.16b, v5.16b", 0x6E25_9483)]);
    }
}
