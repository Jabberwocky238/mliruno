//! `x86.rcr_evex_rf`：`rcr`（寄存器、写死的操作数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::reg::{Eflags, Gpr};
use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, Opnd, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `rcr`
#[mlir::op(
    "x86.rcr_evex_rf",
    generic_only,
    mcfmt = "EVEX.128.66.MAP4.W0 D3 /3 | EVEX.128.MAP4.W0 D3 /3 | EVEX.128.MAP4.W1 D3 /3 | EVEX.128.MAP4.W0 D2 /3",
    asmfmt = "{evex} rcr r16, <cl> | {evex} rcr r32, <cl> | {evex} rcr r64, <cl> | {evex} rcr r8, <cl>",
    op_en = "MF"
)]
#[derive(PartialEq)]
pub struct RcrEvexRf {
    /// 第 1 个操作数（读）
    pub src1: ValueId,
    /// 隐式读的 `cl`
    pub cl: ValueId,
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

const ROLES: &[Role] = &[Role::Tied, Role::Fixed];

const FLAGS: Flags = Flags { read: true, write: true, uses: &[(Opnd::R(8), 1)], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for RcrEvexRf {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.dst.to_type(), self.eflags.to_type()], uses: vec![self.src1, self.cl, self.flags], enc: self.enc, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.rcr_evex_rf")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.rcr_evex_rf")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(Self { src1: u.next().unwrap_or_default(), cl: u.next().unwrap_or_default(), flags: u.next().unwrap_or_default(), enc: v.enc, dst: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), eflags: Eflags, ..Self::default() })
    }
}
