//! `riscv.c_mv`：C.MV（C 扩展），`c.mv a0, a1`。注册了它，C 扩展里这种形式就算启用。

use mlircontext::ValueId;

use super::regin::GprNz;
use crate::mlir;

/// C.MV：寄存器拷贝，`add rd, x0, rs2`
#[mlir::op(
    "riscv.c_mv",
    format = "$rs2 attr-dict `:` type($rs2) `->` type($rd)",
    asmfmt = "`c.mv` $rd `,` $rs2",
    mcfmt = "100 0 rd:5 rs2:5 10",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct CMv {
    /// 源寄存器 rs2
    #[dtype(reg = GprNz)]
    pub rs2: ValueId,
    /// 结果 rd 的寄存器
    #[dtype]
    pub rd: GprNz,
}

#[cfg(test)]
mod tests {
    use crate::dialects::riscv::test_util::check_c;
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+c,+d -show-encoding
    #[test]
    fn encodings() {
        check_c::<CMv>(&[("c.mv a0, a1", &[0x2E, 0x85])]);
    }
}
