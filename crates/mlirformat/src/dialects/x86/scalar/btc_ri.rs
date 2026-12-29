use super::*;

/// `btc`（寄存器、立即数）
#[mlir::op(
    "x86.btc_ri",
    asmfmt = "btc $dst:r16, $imm:imm8 \
        | lock btc $dst:r16, $imm:imm8 \
        | btc $dst:r32, $imm:imm8 \
        | lock btc $dst:r32, $imm:imm8 \
        | btc $dst:r64, $imm:imm8 \
        | lock btc $dst:r64, $imm:imm8",
    mcfmt = "66 0F BA /7({dst, src1}) ib(imm) o16 \
        | F0 66 0F BA /7({dst, src1}) ib(imm) o16 \
        | 0F BA /7({dst, src1}) ib(imm) o32 \
        | F0 0F BA /7({dst, src1}) ib(imm) o32 \
        | REX.W 0F BA /7({dst, src1}) ib(imm) \
        | F0 REX.W 0F BA /7({dst, src1}) ib(imm)"
)]
#[derive(PartialEq)]
pub struct BtcRi {
    pub src1: ValueId,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
