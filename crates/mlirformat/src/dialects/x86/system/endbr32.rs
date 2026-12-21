//! `x86.endbr32`：`endbr32`（无操作数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use crate::dialects::x86::sdm::{Args, Decoded, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, SsaCfg, mlir};

/// `endbr32`
#[mlir::op(
    "x86.endbr32",
    generic_only,
    mcfmt = "F3 0F 1E FB",
    asmfmt = "endbr32 ",
    op_en = "ZO"
)]
#[derive(PartialEq)]
pub struct Endbr32 {
}

const ROLES: &[Role] = &[];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for Endbr32 {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals::default();
        args(ROLES, FLAGS, &v, ssa, "x86.endbr32")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.endbr32")?;
        Ok(Self::default())
    }
}
