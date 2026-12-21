//! `x86.or_rr`：`or`（寄存器、寄存器）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::reg::{Eflags, Gpr};
use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `or`
#[mlir::op(
    "x86.or_rr",
    generic_only,
    mcfmt = "66 09 /r o16 | F0 66 09 /r o16 | 09 /r o32 | F0 09 /r o32 | REX.W 09 /r | F0 REX.W 09 /r | 08 /r | F0 08 /r | 66 0B /r o16 (RM) | 0B /r o32 (RM) | REX.W 0B /r (RM) | 0A /r (RM)",
    asmfmt = "or r16, r16 | lock or r16, r16 | or r32, r32 | lock or r32, r32 | or r64, r64 | lock or r64, r64 | or r8, r8 | lock or r8, r8 | or r16, r16 | or r32, r32 | or r64, r64 | or r8, r8",
    op_en = "MR"
)]
#[derive(PartialEq)]
pub struct OrRr {
    /// 第 1 个操作数（读）
    pub src1: ValueId,
    /// 第 2 个操作数（读）
    pub src2: ValueId,
    /// 编码变体（0：最短）
    #[attr]
    pub enc: EncVariant,
    /// 结果寄存器
    #[dtype]
    pub dst: Gpr,
    /// 条件标志结果
    #[dtype]
    pub eflags: Eflags,
}

const ROLES: &[Role] = &[Role::Tied, Role::Use];

const FLAGS: Flags = Flags { read: false, write: true, uses: &[], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for OrRr {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.dst.to_type(), self.eflags.to_type()], uses: vec![self.src1, self.src2], enc: self.enc, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.or_rr")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.or_rr")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(Self { src1: u.next().unwrap_or_default(), src2: u.next().unwrap_or_default(), enc: v.enc, dst: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), eflags: Eflags, ..Self::default() })
    }
}
