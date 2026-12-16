//! `x86.idiv_evex_r8`：`idiv`（寄存器）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use super::super::reg::{Eflags, Gpr};
use super::super::sdm::{Args, Decoded, Opnd, SdmInsn, Track};
use super::super::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `idiv`
#[mlir::op(
    "x86.idiv_evex_r8",
    generic_only,
    mcfmt = "EVEX.128.MAP4.W0 F6 /7",
    asmfmt = "{evex} idiv r8",
    op_en = "M"
)]
#[derive(PartialEq)]
pub struct IdivEvexR8 {
    /// 第 1 个操作数（读）
    pub src1: ValueId,
    /// 隐式读的 `ax`
    pub ax: ValueId,
    /// 隐式写的 `ax`
    #[dtype]
    pub ax_out: Gpr,
    /// 条件标志结果
    #[dtype]
    pub eflags: Eflags,
}

const ROLES: &[Role] = &[Role::Use];

const FLAGS: Flags = Flags { read: false, write: true, uses: &[(Opnd::R(16), 0)], defs: &[(Opnd::R(16), 0)], kwb: false };

impl<'a> SdmInsn<'a> for IdivEvexR8 {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.ax_out.to_type(), self.eflags.to_type()], uses: vec![self.src1, self.ax], ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.idiv_evex_r8")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.idiv_evex_r8")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(Self { src1: u.next().unwrap_or_default(), ax: u.next().unwrap_or_default(), ax_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), eflags: Eflags, ..Self::default() })
    }
}
