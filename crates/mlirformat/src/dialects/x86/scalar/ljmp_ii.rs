//! `x86.ljmp_ii`：`ljmp`（立即数、立即数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, SsaCfg, mlir};

/// `ljmp`
#[mlir::op(
    "x86.ljmp_ii",
    generic_only,
    mcfmt = "66 EA iw iw o16 N.E. | EA id iw o32 N.E.",
    asmfmt = "ljmp imm16, imm16 | ljmp imm16, imm32",
    op_en = "JI",
    traits(IsTerminator)
)]
#[derive(PartialEq)]
pub struct LjmpIi {
    /// 立即数
    #[attr]
    pub imm: i64,
    /// 第二个立即数
    #[attr]
    pub imm2: i64,
    /// 编码变体（0：最短）
    #[attr]
    pub enc: EncVariant,
}

const ROLES: &[Role] = &[Role::Imm2, Role::Imm];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for LjmpIi {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { imm: self.imm, imm2: self.imm2, enc: self.enc, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.ljmp_ii")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.ljmp_ii")?;
        Ok(Self { imm: v.imm, imm2: v.imm2, enc: v.enc, ..Self::default() })
    }
}
