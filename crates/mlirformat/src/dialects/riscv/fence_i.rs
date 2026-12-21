//! `riscv.fence_i`：FENCE.I：指令流屏障（Zifencei），`fence.i`。

use crate::mlir;

/// FENCE.I：指令流屏障
#[mlir::op(
    "riscv.fence_i",
    format = "attr-dict",
    asmfmt = "`fence.i`",
    mcfmt = "00000000000000000001000000001111"
)]
#[derive(PartialEq)]
pub struct FenceI {}

#[cfg(test)]
mod tests {
    use crate::dialects::riscv::test_util::check_asm_mc;
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+m -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<FenceI>(&[
            ("fence.i", 0x0000_100F),
        ]);
    }
}
