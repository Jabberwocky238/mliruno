//! `x86.imul_evex_r8`：`imul`（寄存器）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::reg::{Eflags, Gpr};
use crate::dialects::x86::sdm::{Args, Decoded, Opnd, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `imul`
#[mlir::op(
    "x86.imul_evex_r8",
    generic_only,
    mcfmt = "EVEX.128.MAP4.W0 F6 /5",
    asmfmt = "{evex} imul r8",
    op_en = "M"
)]
#[derive(PartialEq)]
pub struct ImulEvexR8 {
    /// 第 1 个操作数（读）
    pub src1: ValueId,
    /// 隐式读的 `al`
    pub al: ValueId,
    /// 隐式写的 `al`
    #[dtype]
    pub al_out: Gpr,
    /// 隐式写的 `ax`
    #[dtype]
    pub ax_out: Gpr,
    /// 条件标志结果
    #[dtype]
    pub eflags: Eflags,
}

const ROLES: &[Role] = &[Role::Use];

const FLAGS: Flags = Flags { read: false, write: true, uses: &[(Opnd::R(8), 0)], defs: &[(Opnd::R(8), 0), (Opnd::R(16), 0)], kwb: false };

impl<'a> SdmInsn<'a> for ImulEvexR8 {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.al_out.to_type(), self.ax_out.to_type(), self.eflags.to_type()], uses: vec![self.src1, self.al], ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.imul_evex_r8")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.imul_evex_r8")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(Self { src1: u.next().unwrap_or_default(), al: u.next().unwrap_or_default(), al_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), ax_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), eflags: Eflags, ..Self::default() })
    }
}
