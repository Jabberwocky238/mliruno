//! `x86.cmpxchg_mr64`：`cmpxchg`（内存、寄存器）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use super::super::reg::{Eflags, Gpr};
use super::super::mem::{Addr, Mem};
use super::super::sdm::{Args, Decoded, EncVariant, Opnd, SdmInsn, Track};
use super::super::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `cmpxchg`
#[mlir::op(
    "x86.cmpxchg_mr64",
    generic_only,
    mcfmt = "REX.W 0F B1 /r | F0 REX.W 0F B1 /r",
    asmfmt = "cmpxchg m64, r64 | lock cmpxchg m64, r64",
    op_en = "MR",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct CmpxchgMr64 {
    /// 第 2 个操作数（读）
    pub src1: ValueId,
    /// 隐式读的 `rax`
    pub rax: ValueId,
    /// 内存操作数的基址
    pub base: Option<ValueId>,
    /// 内存操作数的变址
    pub index: Option<ValueId>,
    /// 内存操作数的倍数、位移等
    #[attr]
    pub addr: Addr,
    /// 编码变体（0：最短）
    #[attr]
    pub enc: EncVariant,
    /// 隐式写的 `rax`
    #[dtype]
    pub rax_out: Gpr,
    /// 条件标志结果
    #[dtype]
    pub eflags: Eflags,
}

const ROLES: &[Role] = &[Role::Mem, Role::Use];

const FLAGS: Flags = Flags { read: false, write: true, uses: &[(Opnd::R(64), 0)], defs: &[(Opnd::R(64), 0)], kwb: false };

impl<'a> SdmInsn<'a> for CmpxchgMr64 {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.rax_out.to_type(), self.eflags.to_type()], uses: vec![self.src1, self.rax], mem: Mem::of(self.base, self.index, &self.addr), enc: self.enc, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.cmpxchg_mr64")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.cmpxchg_mr64")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(Self { src1: u.next().unwrap_or_default(), rax: u.next().unwrap_or_default(), base: v.mem.base, index: v.mem.index, addr: v.mem.addr(), enc: v.enc, rax_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), eflags: Eflags, ..Self::default() })
    }
}
