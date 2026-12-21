//! `x86.ctestge_mr`：`ctestge`（内存、寄存器）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::reg::{Eflags};
use crate::dialects::x86::mem::{Addr, Mem};
use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `ctestge`
#[mlir::op(
    "x86.ctestge_mr",
    generic_only,
    mcfmt = "EVEX.128.66.MAP4.W0.SC13 85 /r | EVEX.128.MAP4.W0.SC13 85 /r | EVEX.128.MAP4.W1.SC13 85 /r | EVEX.128.MAP4.W0.SC13 84 /r",
    asmfmt = "ctestge {dfv} m16, r16 | ctestge {dfv} m32, r32 | ctestge {dfv} m64, r64 | ctestge {dfv} m8, r8",
    op_en = "MR",
    disp8n = "1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct CtestgeMr {
    /// 第 2 个操作数（读）
    pub src1: ValueId,
    /// 读的条件标志
    pub flags: ValueId,
    /// 内存操作数的基址
    pub base: Option<ValueId>,
    /// 内存操作数的变址
    pub index: Option<ValueId>,
    /// 内存操作数的倍数、位移等
    #[attr]
    pub addr: Addr,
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

const ROLES: &[Role] = &[Role::Mem, Role::Use];

const FLAGS: Flags = Flags { read: true, write: true, uses: &[], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for CtestgeMr {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.eflags.to_type()], uses: vec![self.src1, self.flags], mem: Mem::of(self.base, self.index, &self.addr), dfv: Some(self.dfv), enc: self.enc, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.ctestge_mr")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.ctestge_mr")?;
        let mut u = v.uses.iter().copied();
        Ok(Self { src1: u.next().unwrap_or_default(), flags: u.next().unwrap_or_default(), base: v.mem.base, index: v.mem.index, addr: v.mem.addr(), dfv: v.dfv.unwrap_or(0), enc: v.enc, eflags: Eflags, ..Self::default() })
    }
}
