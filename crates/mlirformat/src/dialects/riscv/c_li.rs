//! `riscv.c_li`：C.LI（C 扩展），`c.li a0, -3`。注册了它，C 扩展里这种形式就算启用。

use super::cimm::CImm;
use super::regin::GprNz;
use crate::mlir;

/// C.LI：装入 6 位立即数，`addi rd, x0, imm`
#[mlir::op(
    "riscv.c_li",
    format = "` ` `[` `imm` `=` $imm `]` attr-dict `:` `->` type($rd)",
    asmfmt = "`c.li` $rd `,` $imm",
    mcfmt = "010 imm[5] rd:5 imm[4:0] 01",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct CLi {
    /// 结果 rd 的寄存器
    #[dtype]
    pub rd: GprNz,
    /// 立即数
    pub imm: CImm<-32, 31>,
}

#[cfg(test)]
mod tests {
    use crate::dialects::riscv::test_util::check_c;
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+c,+d -show-encoding
    #[test]
    fn encodings() {
        check_c::<CLi>(&[("c.li a0, -3", &[0x75, 0x55])]);
    }
}
