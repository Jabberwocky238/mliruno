//! `x86.lcall_ii`：`lcall`（立即数、立即数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, Opnd, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, SsaCfg, mlir};

/// `lcall`
#[mlir::op(
    "x86.lcall_ii",
    generic_only,
    mcfmt = "66 9A iw iw o16 N.E. | 9A id iw o32 N.E.",
    asmfmt = "lcall imm16, imm16 | lcall imm16, imm32",
    op_en = "JI"
)]
#[derive(PartialEq)]
pub struct LcallIi {
    /// 隐式读的 `esp`
    pub esp: ValueId,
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

const FLAGS: Flags = Flags { read: false, write: false, uses: &[(Opnd::R(32), 4)], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for LcallIi {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { uses: vec![self.esp], imm: self.imm, imm2: self.imm2, enc: self.enc, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.lcall_ii")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.lcall_ii")?;
        let mut u = v.uses.iter().copied();
        Ok(Self { esp: u.next().unwrap_or_default(), imm: v.imm, imm2: v.imm2, enc: v.enc, ..Self::default() })
    }
}
