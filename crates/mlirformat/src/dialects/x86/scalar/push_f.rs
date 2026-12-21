//! `x86.push_f`：`push`（写死的操作数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, SsaCfg, mlir};

/// `push`
#[mlir::op(
    "x86.push_f",
    generic_only,
    mcfmt = "66 0E o16 N.E. | 0E o32 N.E. | 66 1E o16 N.E. | 1E o32 N.E. | 66 06 o16 N.E. | 06 o32 N.E. | 66 0F A0 o16 | 0F A0 o32 N.E. | 0F A0 o32 | 66 0F A8 o16 | 0F A8 o32 N.E. | 0F A8 o32 | 66 16 o16 N.E. | 16 o32 N.E.",
    asmfmt = "push <cs> | {alt} push <cs> | push <ds> | {alt} push <ds> | push <es> | {alt} push <es> | push <fs> | {alt} push <fs> | {alt} push <fs> | push <gs> | {alt} push <gs> | {alt} push <gs> | push <ss> | {alt} push <ss>",
    op_en = "F"
)]
#[derive(PartialEq)]
pub struct PushF {
    /// 编码变体（0：最短）
    #[attr]
    pub enc: EncVariant,
}

const ROLES: &[Role] = &[Role::Fixed];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for PushF {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { enc: self.enc, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.push_f")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.push_f")?;
        Ok(Self { enc: v.enc, ..Self::default() })
    }
}
