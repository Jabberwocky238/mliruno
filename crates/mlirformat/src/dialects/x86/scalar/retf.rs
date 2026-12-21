//! `x86.retf`：`retf`（无操作数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, SsaCfg, mlir};

/// `retf`
#[mlir::op(
    "x86.retf",
    generic_only,
    mcfmt = "66 CB o16 | CB o32",
    asmfmt = "retf  | retf ",
    op_en = "ZO",
    traits(IsTerminator)
)]
#[derive(PartialEq)]
pub struct Retf {
    /// 编码变体（0：最短）
    #[attr]
    pub enc: EncVariant,
}

const ROLES: &[Role] = &[];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for Retf {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { enc: self.enc, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.retf")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.retf")?;
        Ok(Self { enc: v.enc, ..Self::default() })
    }
}
