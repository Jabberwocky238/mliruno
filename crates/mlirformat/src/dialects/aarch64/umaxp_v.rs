//! `aarch64.umaxp_v`：UMAXP（向量），`umaxp <Vd>.<T>, <Vn>.<T>, <Vm>.<T>`。

use mlircontext::ValueId;

use super::vreg::VReg;
use crate::mlir;

/// UMAXP（向量）：无符号成对取大：`rn`、`rm` 拼起来相邻两道取大（结果低半来自 `rn`，高半来自 `rm`；无 `d`）
#[mlir::op(
    "aarch64.umaxp_v",
    format = "$rn `,` $rm attr-dict `:` type($rn) `,` type($rm) `->` type($rd)",
    asmfmt = "`umaxp` $rd `,` $rn `,` $rm",
    mcfmt = "0 {rd.q,rn.q,rm.q}:1 1 01110 {rd.size,rn.size,rm.size}:2 1 rm:5 10100 1 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct UmaxpV {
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
        check_asm_mc::<UmaxpV>(&[
            ("umaxp v0.16b, v1.16b, v2.16b", 0x6E22_A420),
            ("umaxp v1.8b, v2.8b, v3.8b", 0x2E23_A441),
            ("umaxp v2.8h, v3.8h, v4.8h", 0x6E64_A462),
            ("umaxp v3.4s, v4.4s, v5.4s", 0x6EA5_A483),
        ]);
    }
}
