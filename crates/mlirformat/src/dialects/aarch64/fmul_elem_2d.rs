//! `aarch64.fmul_elem_2d`：FMUL（by element），`fmul <Vd>.2d, <Vn>.2d, <Vm>.d[<i>]`：各道乘 Vm 的第 i 道。

use mlircontext::ValueId;

use super::vreg::{V2d, VLaneD};
use crate::{UImm, mlir};

/// FMUL（by element，双精度 `2d`）：各道乘 `rm` 的第 `index` 道
#[mlir::op(
    "aarch64.fmul_elem_2d",
    format = "$rn `,` $rm attr-dict `:` type($rn) `,` type($rm) `->` type($rd)",
    asmfmt = "`fmul` $rd `,` $rn `,` $rm `[` $index `]`",
    mcfmt = "0 1 0 01111 1 1 0 rm:5 1001 index:1 0 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct FmulElem2d {
    /// 源 Vn
    #[dtype(reg = V2d)]
    pub rn: ValueId,
    /// 源 Vm（取一道）
    #[dtype(reg = VLaneD)]
    pub rm: ValueId,
    /// 取的道
    pub index: UImm<1>,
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
        check_asm_mc::<FmulElem2d>(&[("fmul v0.2d, v1.2d, v2.d[1]", 0x4FC2_9820)]);
    }
}
