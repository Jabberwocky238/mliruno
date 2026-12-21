//! `x86.adc_evex_rr`：`adc`（寄存器、寄存器）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::reg::{Eflags, Gpr};
use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `adc`
#[mlir::op(
    "x86.adc_evex_rr",
    generic_only,
    mcfmt = "EVEX.128.66.MAP4.W0 11 /r | EVEX.128.MAP4.W0 11 /r | EVEX.128.MAP4.W1 11 /r | EVEX.128.MAP4.W0 10 /r | EVEX.128.66.MAP4.W0 13 /r (RM) | EVEX.128.MAP4.W0 13 /r (RM) | EVEX.128.MAP4.W1 13 /r (RM) | EVEX.128.MAP4.W0 12 /r (RM)",
    asmfmt = "{evex} adc r16, r16 | {evex} adc r32, r32 | {evex} adc r64, r64 | {evex} adc r8, r8 | {evex} adc r16, r16 | {evex} adc r32, r32 | {evex} adc r64, r64 | {evex} adc r8, r8",
    op_en = "MR"
)]
#[derive(PartialEq)]
pub struct AdcEvexRr {
    /// 第 1 个操作数（读）
    pub src1: ValueId,
    /// 第 2 个操作数（读）
    pub src2: ValueId,
    /// 读的条件标志
    pub flags: ValueId,
    /// 编码变体（0：最短）
    #[attr]
    pub enc: EncVariant,
    /// 结果寄存器
    #[dtype]
    pub dst: Gpr,
    /// 条件标志结果
    #[dtype]
    pub eflags: Eflags,
}

const ROLES: &[Role] = &[Role::Tied, Role::Use];

const FLAGS: Flags = Flags { read: true, write: true, uses: &[], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for AdcEvexRr {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.dst.to_type(), self.eflags.to_type()], uses: vec![self.src1, self.src2, self.flags], enc: self.enc, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.adc_evex_rr")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.adc_evex_rr")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(Self { src1: u.next().unwrap_or_default(), src2: u.next().unwrap_or_default(), flags: u.next().unwrap_or_default(), enc: v.enc, dst: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), eflags: Eflags, ..Self::default() })
    }
}
