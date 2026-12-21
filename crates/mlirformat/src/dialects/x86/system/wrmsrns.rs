//! `x86.wrmsrns`：`wrmsrns`（无操作数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::sdm::{Args, Decoded, Opnd, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, SsaCfg, mlir};

/// `wrmsrns`
#[mlir::op(
    "x86.wrmsrns",
    generic_only,
    mcfmt = "0F 01 C6",
    asmfmt = "wrmsrns ",
    op_en = "ZO"
)]
#[derive(PartialEq)]
pub struct Wrmsrns {
    /// 隐式读的 `eax`
    pub eax: ValueId,
    /// 隐式读的 `ecx`
    pub ecx: ValueId,
    /// 隐式读的 `edx`
    pub edx: ValueId,
}

const ROLES: &[Role] = &[];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[(Opnd::R(32), 0), (Opnd::R(32), 1), (Opnd::R(32), 2)], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for Wrmsrns {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { uses: vec![self.eax, self.ecx, self.edx], ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.wrmsrns")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.wrmsrns")?;
        let mut u = v.uses.iter().copied();
        Ok(Self { eax: u.next().unwrap_or_default(), ecx: u.next().unwrap_or_default(), edx: u.next().unwrap_or_default(), ..Self::default() })
    }
}
