use super::*;

/// `adox`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.adox_rrm",
    asmfmt = "adox $dst:r32, $src1:r32, $addr:m32 \
        | adox $dst:r64, $src1:r64, $addr:m64",
    mcfmt = "EVEX.128.F3.MAP4.W0.ND(dst) 66 /r(src1, addr) disp8*1 \
        | EVEX.128.F3.MAP4.W1.ND(dst) 66 /r(src1, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct AdoxRrm {
    pub src1: ValueId,
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
