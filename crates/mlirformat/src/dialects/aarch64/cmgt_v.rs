//! `aarch64.cmgt_v`：CMGT（向量），`cmgt <Vd>.<T>, <Vn>.<T>, <Vm>.<T>`。

use mlircontext::ValueId;

use super::vreg::{VReg};
use crate::mlir;

/// CMGT（向量）：有符号大于比较
#[mlir::op(
    "aarch64.cmgt_v",
    format = "$rn `,` $rm attr-dict `:` type($rn) `,` type($rm) `->` type($rd)",
    asmfmt = "`cmgt` $rd `,` $rn `,` $rm",
    mcfmt = "0 {rd.q,rn.q,rm.q}:1 0 01110 {rd.size,rn.size,rm.size}:2 1 rm:5 00110 1 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct CmgtV {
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
        check_asm_mc::<CmgtV>(&[
            ("cmgt v0.16b, v1.16b, v2.16b", 0x4E22_3420),
            ("cmgt v1.8h, v2.8h, v3.8h", 0x4E63_3441),
            ("cmgt v2.4s, v3.4s, v4.4s", 0x4EA4_3462),
            ("cmgt v3.2d, v4.2d, v5.2d", 0x4EE5_3483),
        ]);
    }
}
