//! `x86.not_r`：`not`（寄存器）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::reg::{Gpr};
use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `not`
#[mlir::op(
    "x86.not_r",
    generic_only,
    mcfmt = "66 F7 /2 o16 | F0 66 F7 /2 o16 | F7 /2 o32 | F0 F7 /2 o32 | REX.W F7 /2 | F0 REX.W F7 /2 | F6 /2 | F0 F6 /2",
    asmfmt = "not r16 | lock not r16 | not r32 | lock not r32 | not r64 | lock not r64 | not r8 | lock not r8",
    op_en = "M"
)]
#[derive(PartialEq)]
pub struct NotR {
    /// 第 1 个操作数（读）
    pub src1: ValueId,
    /// 编码变体（0：最短）
    #[attr]
    pub enc: EncVariant,
    /// 结果寄存器
    #[dtype]
    pub dst: Gpr,
}

const ROLES: &[Role] = &[Role::Tied];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for NotR {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.dst.to_type()], uses: vec![self.src1], enc: self.enc, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.not_r")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.not_r")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(Self { src1: u.next().unwrap_or_default(), enc: v.enc, dst: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), ..Self::default() })
    }
}
