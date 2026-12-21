//! `x86.xsetbv`：`xsetbv`（无操作数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::sdm::{Args, Decoded, Opnd, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, SsaCfg, mlir};

/// `xsetbv`
#[mlir::op(
    "x86.xsetbv",
    generic_only,
    mcfmt = "0F 01 D1",
    asmfmt = "xsetbv ",
    op_en = "ZO"
)]
#[derive(PartialEq)]
pub struct Xsetbv {
    /// 隐式读的 `edx`
    pub edx: ValueId,
    /// 隐式读的 `eax`
    pub eax: ValueId,
    /// 隐式读的 `ecx`
    pub ecx: ValueId,
}

const ROLES: &[Role] = &[];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[(Opnd::R(32), 2), (Opnd::R(32), 0), (Opnd::R(32), 1)], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for Xsetbv {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { uses: vec![self.edx, self.eax, self.ecx], ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.xsetbv")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.xsetbv")?;
        let mut u = v.uses.iter().copied();
        Ok(Self { edx: u.next().unwrap_or_default(), eax: u.next().unwrap_or_default(), ecx: u.next().unwrap_or_default(), ..Self::default() })
    }
}
