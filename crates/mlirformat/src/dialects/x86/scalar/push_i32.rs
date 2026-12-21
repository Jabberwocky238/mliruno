//! `x86.push_i32`：`push`（立即数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::reg::{Gpr};
use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, Opnd, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `push`
#[mlir::op(
    "x86.push_i32",
    generic_only,
    mcfmt = "66 68 iw o16 | 66 6A ib o16 | 68 id o32 N.E. | 6A ib o32 N.E.",
    asmfmt = "{alt} push imm16 | {alt} push imm16 | push imm32 | push imm32",
    op_en = "I"
)]
#[derive(PartialEq)]
pub struct PushI32 {
    /// 隐式读的 `esp`
    pub esp: ValueId,
    /// 立即数
    #[attr]
    pub imm: i64,
    /// 编码变体（0：最短）
    #[attr]
    pub enc: EncVariant,
    /// 隐式写的 `esp`
    #[dtype]
    pub esp_out: Gpr,
}

const ROLES: &[Role] = &[Role::Imm];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[(Opnd::R(32), 4)], defs: &[(Opnd::R(32), 4)], kwb: false };

impl<'a> SdmInsn<'a> for PushI32 {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.esp_out.to_type()], uses: vec![self.esp], imm: self.imm, enc: self.enc, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.push_i32")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.push_i32")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(Self { esp: u.next().unwrap_or_default(), imm: v.imm, enc: v.enc, esp_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), ..Self::default() })
    }
}
