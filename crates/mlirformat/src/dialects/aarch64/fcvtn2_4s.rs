//! `aarch64.fcvtn2_4s`：FCVTN2：两个 f64 变成两个 f32，放进高半（低半保留原值）。

use mlircontext::ValueId;

use super::vreg::{V2d, V4s};
use crate::mlir;

/// 两个 f64 变窄成两个 f32，放进高半；低半是 `lo`（寄存器与 `rd` 相同；同 LLVM 把两半 `fcvtn` 拼成四道时的 `fcvtn2`）。
/// `lo`（64 位的值）与 `rd`（四道 f32）同一个寄存器、类型不同，两个都用不定排列的 [`VReg`]，`rd` 由调用方给成 `.4s`
#[mlir::op(
    "aarch64.fcvtn2_4s",
    format = "$lo `,` $rn attr-dict `:` type($lo) `,` type($rn) `->` type($rd)",
    asmfmt = "`fcvtn2` $rd `,` $rn",
    mcfmt = "0 1 0 01110 0 1 10000 10110 10 rn:5 {rd,lo}:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Fcvtn2V4s {
    /// 低半（寄存器与 `rd` 相同）
    #[dtype(reg = V4s)]
    pub lo: ValueId,
    /// 源 Vn
    #[dtype(reg = V2d)]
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
        check_asm_mc::<Fcvtn2V4s>(&[("fcvtn2 v0.4s, v1.2d", 0x4E61_6820)]);
    }
}
