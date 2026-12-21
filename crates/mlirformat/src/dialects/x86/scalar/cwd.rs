//! `x86.cwd`：`cwd`（无操作数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::reg::{Gpr};
use crate::dialects::x86::sdm::{Args, Decoded, Opnd, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `cwd`
#[mlir::op(
    "x86.cwd",
    generic_only,
    mcfmt = "66 99 o16",
    asmfmt = "cwd ",
    op_en = "ZO"
)]
#[derive(PartialEq)]
pub struct Cwd {
    /// 隐式读的 `ax`
    pub ax: ValueId,
    /// 隐式写的 `ax`
    #[dtype]
    pub ax_out: Gpr,
    /// 隐式写的 `dx`
    #[dtype]
    pub dx_out: Gpr,
}

const ROLES: &[Role] = &[];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[(Opnd::R(16), 0)], defs: &[(Opnd::R(16), 0), (Opnd::R(16), 2)], kwb: false };

impl<'a> SdmInsn<'a> for Cwd {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.ax_out.to_type(), self.dx_out.to_type()], uses: vec![self.ax], ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.cwd")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.cwd")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(Self { ax: u.next().unwrap_or_default(), ax_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), dx_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), ..Self::default() })
    }
}
