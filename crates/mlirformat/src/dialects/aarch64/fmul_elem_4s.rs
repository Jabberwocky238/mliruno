//! `aarch64.fmul_elem_4s`：FMUL（by element），`fmul <Vd>.4s, <Vn>.4s, <Vm>.s[<i>]`：各道乘 Vm 的第 i 道。

use mlircontext::ValueId;

use super::vreg::{V4s, VLaneS};
use crate::{UImm, mlir};

/// FMUL（by element，单精度 `4s`）：各道乘 `rm` 的第 `index` 道（同 LLVM 把 `fmul x, dup(v.s[k])` 选成它）
#[mlir::op(
    "aarch64.fmul_elem_4s",
    format = "$rn `,` $rm attr-dict `:` type($rn) `,` type($rm) `->` type($rd)",
    asmfmt = "`fmul` $rd `,` $rn `,` $rm `[` $index `]`",
    mcfmt = "0 1 0 01111 1 0 index[0:0] rm:5 1001 index[1:1] 0 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct FmulElem4s {
    /// 源 Vn
    #[dtype(reg = V4s)]
    pub rn: ValueId,
    /// 源 Vm（取一道）
    #[dtype(reg = VLaneS)]
    pub rm: ValueId,
    /// 取的道
    pub index: UImm<2>,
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
        check_asm_mc::<FmulElem4s>(&[
            ("fmul v0.4s, v1.4s, v2.s[0]", 0x4F82_9020),
            ("fmul v0.4s, v1.4s, v2.s[1]", 0x4FA2_9020),
            ("fmul v0.4s, v1.4s, v2.s[2]", 0x4F82_9820),
            ("fmul v0.4s, v1.4s, v31.s[3]", 0x4FBF_9820),
        ]);
    }
}
