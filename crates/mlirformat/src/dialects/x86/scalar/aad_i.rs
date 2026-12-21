//! `x86.aad_i`：`aad`（立即数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::reg::{Eflags, Gpr};
use crate::dialects::x86::sdm::{Args, Decoded, Opnd, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `aad`
#[mlir::op(
    "x86.aad_i",
    generic_only,
    mcfmt = "D5 ib N.E.",
    asmfmt = "aad imm8",
    op_en = "I"
)]
#[derive(PartialEq)]
pub struct AadI {
    /// 隐式读的 `ax`
    pub ax: ValueId,
    /// 立即数
    #[attr]
    pub imm: i64,
    /// 隐式写的 `ax`
    #[dtype]
    pub ax_out: Gpr,
    /// 条件标志结果
    #[dtype]
    pub eflags: Eflags,
}

const ROLES: &[Role] = &[Role::Imm];

const FLAGS: Flags = Flags { read: false, write: true, uses: &[(Opnd::R(16), 0)], defs: &[(Opnd::R(16), 0)], kwb: false };

impl<'a> SdmInsn<'a> for AadI {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.ax_out.to_type(), self.eflags.to_type()], uses: vec![self.ax], imm: self.imm, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.aad_i")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.aad_i")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(Self { ax: u.next().unwrap_or_default(), imm: v.imm, ax_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), eflags: Eflags, ..Self::default() })
    }
}
