//! `x86.cmpxchg16b_m`：`cmpxchg16b`（内存）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::reg::{Eflags, Gpr};
use crate::dialects::x86::mem::{Addr, Mem};
use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, Opnd, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `cmpxchg16b`
#[mlir::op(
    "x86.cmpxchg16b_m",
    generic_only,
    mcfmt = "REX.W 0F C7 /1 | F0 REX.W 0F C7 /1",
    asmfmt = "cmpxchg16b m128 | lock cmpxchg16b m128",
    op_en = "M",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Cmpxchg16bM {
    /// 隐式读的 `rax`
    pub rax: ValueId,
    /// 隐式读的 `rbx`
    pub rbx: ValueId,
    /// 隐式读的 `rcx`
    pub rcx: ValueId,
    /// 隐式读的 `rdx`
    pub rdx: ValueId,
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
    /// 隐式写的 `rdx`
    #[dtype]
    pub rdx_out: Gpr,
    /// 条件标志结果
    #[dtype]
    pub eflags: Eflags,
}

const ROLES: &[Role] = &[Role::Mem];

const FLAGS: Flags = Flags { read: false, write: true, uses: &[(Opnd::R(64), 0), (Opnd::R(64), 3), (Opnd::R(64), 1), (Opnd::R(64), 2)], defs: &[(Opnd::R(64), 0), (Opnd::R(64), 2)], kwb: false };

impl<'a> SdmInsn<'a> for Cmpxchg16bM {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.rax_out.to_type(), self.rdx_out.to_type(), self.eflags.to_type()], uses: vec![self.rax, self.rbx, self.rcx, self.rdx], mem: Mem::of(self.base, self.index, &self.addr), enc: self.enc, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.cmpxchg16b_m")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.cmpxchg16b_m")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(Self { rax: u.next().unwrap_or_default(), rbx: u.next().unwrap_or_default(), rcx: u.next().unwrap_or_default(), rdx: u.next().unwrap_or_default(), base: v.mem.base, index: v.mem.index, addr: v.mem.addr(), enc: v.enc, rax_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), rdx_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), eflags: Eflags, ..Self::default() })
    }
}
