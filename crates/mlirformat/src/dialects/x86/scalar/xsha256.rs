//! `x86.xsha256`：`xsha256`（无操作数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::reg::{Gpr};
use crate::dialects::x86::sdm::{Args, Decoded, Opnd, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `xsha256`
#[mlir::op(
    "x86.xsha256",
    generic_only,
    mcfmt = "F3 0F A6 D0",
    asmfmt = "xsha256 ",
    op_en = "ZO"
)]
#[derive(PartialEq)]
pub struct Xsha256 {
    /// 隐式读的 `rax`
    pub rax: ValueId,
    /// 隐式读的 `rsi`
    pub rsi: ValueId,
    /// 隐式读的 `rdi`
    pub rdi: ValueId,
    /// 隐式写的 `rax`
    #[dtype]
    pub rax_out: Gpr,
    /// 隐式写的 `rsi`
    #[dtype]
    pub rsi_out: Gpr,
    /// 隐式写的 `rdi`
    #[dtype]
    pub rdi_out: Gpr,
}

const ROLES: &[Role] = &[];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[(Opnd::R(64), 0), (Opnd::R(64), 6), (Opnd::R(64), 7)], defs: &[(Opnd::R(64), 0), (Opnd::R(64), 6), (Opnd::R(64), 7)], kwb: false };

impl<'a> SdmInsn<'a> for Xsha256 {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.rax_out.to_type(), self.rsi_out.to_type(), self.rdi_out.to_type()], uses: vec![self.rax, self.rsi, self.rdi], ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.xsha256")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.xsha256")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(Self { rax: u.next().unwrap_or_default(), rsi: u.next().unwrap_or_default(), rdi: u.next().unwrap_or_default(), rax_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), rsi_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), rdi_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), ..Self::default() })
    }
}
