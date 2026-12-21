//! `x86.pop_f`：`pop`（写死的操作数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, SsaCfg, mlir};

/// `pop`
#[mlir::op(
    "x86.pop_f",
    generic_only,
    mcfmt = "66 1F o16 N.E. | 1F o32 N.E. | 66 07 o16 N.E. | 07 o32 N.E. | 66 0F A1 o16 | 0F A1 o32 N.E. | 0F A1 o32 | 66 0F A9 o16 | 0F A9 o32 N.E. | 0F A9 o32 | 66 17 o16 N.E. | 17 o32 N.E.",
    asmfmt = "pop <ds> | {alt} pop <ds> | pop <es> | {alt} pop <es> | pop <fs> | {alt} pop <fs> | {alt} pop <fs> | pop <gs> | {alt} pop <gs> | {alt} pop <gs> | pop <ss> | {alt} pop <ss>",
    op_en = "F"
)]
#[derive(PartialEq)]
pub struct PopF {
    /// 编码变体（0：最短）
    #[attr]
    pub enc: EncVariant,
}

const ROLES: &[Role] = &[Role::Fixed];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for PopF {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { enc: self.enc, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.pop_f")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.pop_f")?;
        Ok(Self { enc: v.enc, ..Self::default() })
    }
}
