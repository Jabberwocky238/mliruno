//! `x86.ccmpge_ri`：`ccmpge`（寄存器、立即数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::reg::{Eflags};
use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `ccmpge`
#[mlir::op(
    "x86.ccmpge_ri",
    generic_only,
    mcfmt = "EVEX.128.66.MAP4.W0.SC13 81 /7 iw | EVEX.128.66.MAP4.W0.SC13 83 /7 ib | EVEX.128.MAP4.W0.SC13 81 /7 id | EVEX.128.MAP4.W0.SC13 83 /7 ib | EVEX.128.MAP4.W1.SC13 81 /7 id | EVEX.128.MAP4.W1.SC13 83 /7 ib | EVEX.128.MAP4.W0.SC13 80 /7 ib",
    asmfmt = "ccmpge {dfv} r16, imm16 | ccmpge {dfv} r16, imm16 | ccmpge {dfv} r32, imm32 | ccmpge {dfv} r32, imm32 | ccmpge {dfv} r64, imm64 | ccmpge {dfv} r64, imm64 | ccmpge {dfv} r8, imm8",
    op_en = "MI"
)]
#[derive(PartialEq)]
pub struct CcmpgeRi {
    /// 第 1 个操作数（读）
    pub src1: ValueId,
    /// 读的条件标志
    pub flags: ValueId,
    /// 立即数
    #[attr]
    pub imm: i64,
    /// 条件不成立时写的标志 `{dfv=..}`：OF SF ZF CF 依次第 3..0 位
    #[attr]
    pub dfv: u8,
    /// 编码变体（0：最短）
    #[attr]
    pub enc: EncVariant,
    /// 条件标志结果
    #[dtype]
    pub eflags: Eflags,
}

const ROLES: &[Role] = &[Role::Use, Role::Imm];

const FLAGS: Flags = Flags { read: true, write: true, uses: &[], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for CcmpgeRi {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.eflags.to_type()], uses: vec![self.src1, self.flags], imm: self.imm, dfv: Some(self.dfv), enc: self.enc, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.ccmpge_ri")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.ccmpge_ri")?;
        let mut u = v.uses.iter().copied();
        Ok(Self { src1: u.next().unwrap_or_default(), flags: u.next().unwrap_or_default(), imm: v.imm, dfv: v.dfv.unwrap_or(0), enc: v.enc, eflags: Eflags, ..Self::default() })
    }
}
