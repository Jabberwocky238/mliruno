//! `aarch64.sqdmulh_v`：SQDMULH（向量），`sqdmulh <Vd>.<T>, <Vn>.<T>, <Vm>.<T>`。

use mlircontext::ValueId;

use super::vreg::VReg;
use crate::mlir;

/// SQDMULH（向量）：有符号饱和加倍乘取高半（`h` / `s` 道）：各道 `sat((2 * a * b) >> 道宽)`
#[mlir::op(
    "aarch64.sqdmulh_v",
    format = "$rn `,` $rm attr-dict `:` type($rn) `,` type($rm) `->` type($rd)",
    asmfmt = "`sqdmulh` $rd `,` $rn `,` $rm",
    mcfmt = "0 {rd.q,rn.q,rm.q}:1 0 01110 {rd.size,rn.size,rm.size}:2 1 rm:5 10110 1 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct SqdmulhV {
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
        check_asm_mc::<SqdmulhV>(&[
            ("sqdmulh v0.8h, v1.8h, v2.8h", 0x4E62_B420),
            ("sqdmulh v1.4s, v2.4s, v3.4s", 0x4EA3_B441),
            ("sqdmulh v2.2s, v3.2s, v4.2s", 0x0EA4_B462),
            ("sqdmulh v3.4h, v4.4h, v5.4h", 0x0E65_B483),
        ]);
    }
}
