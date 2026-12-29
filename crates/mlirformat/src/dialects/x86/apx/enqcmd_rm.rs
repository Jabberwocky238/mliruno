use super::*;

/// `enqcmd`（寄存器、内存）
#[mlir::op(
    "x86.enqcmd_rm",
    asmfmt = "enqcmd $src1:r16, $addr:m512 \
        | enqcmd $src1:r32, $addr:m512 \
        | enqcmd $src1:r64, $addr:m512 \
        | enqcmd $src1:r32, $addr:m512 \
        | enqcmd $src1:r64, $addr:m512",
    mcfmt = "F2 0F 38 F8 /r(src1, addr) N.E. a16 disp8*1 \
        | 67 F2 0F 38 F8 /r(src1, addr) disp8*1 \
        | F2 0F 38 F8 /r(src1, addr) disp8*1 \
        | 67 EVEX.128.F2.MAP4.W0 F8 /r(src1, addr) disp8*1 \
        | EVEX.128.F2.MAP4.W0 F8 /r(src1, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct EnqcmdRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
