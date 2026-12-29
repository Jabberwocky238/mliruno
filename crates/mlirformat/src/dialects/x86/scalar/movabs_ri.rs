use super::*;

/// `movabs`（寄存器、立即数）
#[mlir::op(
    "x86.movabs_ri",
    asmfmt = "movabs $dst:r64, $imm:imm64",
    mcfmt = "REX.W B8+rd(dst) io(imm)"
)]
#[derive(PartialEq)]
pub struct MovabsRi {
    pub imm: i64,
    #[dtype]
    pub dst: Gpr,
}
