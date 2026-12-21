//! `x86.mwaitx`：`mwaitx`（无操作数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::sdm::{Args, Decoded, Opnd, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, SsaCfg, mlir};

/// `mwaitx`
#[mlir::op(
    "x86.mwaitx",
    generic_only,
    mcfmt = "0F 01 FB",
    asmfmt = "mwaitx ",
    op_en = "ZO"
)]
#[derive(PartialEq)]
pub struct Mwaitx {
    /// 隐式读的 `ecx`
    pub ecx: ValueId,
    /// 隐式读的 `eax`
    pub eax: ValueId,
    /// 隐式读的 `ebx`
    pub ebx: ValueId,
}

const ROLES: &[Role] = &[];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[(Opnd::R(32), 1), (Opnd::R(32), 0), (Opnd::R(32), 3)], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for Mwaitx {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { uses: vec![self.ecx, self.eax, self.ebx], ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.mwaitx")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.mwaitx")?;
        let mut u = v.uses.iter().copied();
        Ok(Self { ecx: u.next().unwrap_or_default(), eax: u.next().unwrap_or_default(), ebx: u.next().unwrap_or_default(), ..Self::default() })
    }
}
