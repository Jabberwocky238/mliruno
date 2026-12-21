//! `x86.inc_r`：`inc`（寄存器）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::reg::{Eflags, Gpr};
use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `inc`
#[mlir::op(
    "x86.inc_r",
    generic_only,
    mcfmt = "66 FF /0 o16 | F0 66 FF /0 o16 | 66 40+rd o16 N.E. (O) | FF /0 o32 | F0 FF /0 o32 | 40+rd o32 N.E. (O) | REX.W FF /0 | F0 REX.W FF /0 | FE /0 | F0 FE /0",
    asmfmt = "inc r16 | lock inc r16 | inc r16 | inc r32 | lock inc r32 | inc r32 | inc r64 | lock inc r64 | inc r8 | lock inc r8",
    op_en = "M"
)]
#[derive(PartialEq)]
pub struct IncR {
    /// 第 1 个操作数（读）
    pub src1: ValueId,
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

const ROLES: &[Role] = &[Role::Tied];

const FLAGS: Flags = Flags { read: false, write: true, uses: &[], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for IncR {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.dst.to_type(), self.eflags.to_type()], uses: vec![self.src1], enc: self.enc, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.inc_r")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.inc_r")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(Self { src1: u.next().unwrap_or_default(), enc: v.enc, dst: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), eflags: Eflags, ..Self::default() })
    }
}
