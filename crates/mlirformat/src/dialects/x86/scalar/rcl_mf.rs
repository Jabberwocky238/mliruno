//! `x86.rcl_mf`：`rcl`（内存、写死的操作数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::reg::{Eflags};
use crate::dialects::x86::mem::{Addr, Mem};
use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, Opnd, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `rcl`
#[mlir::op(
    "x86.rcl_mf",
    generic_only,
    mcfmt = "66 D3 /2 o16 | D3 /2 o32 | REX.W D3 /2 | D2 /2",
    asmfmt = "rcl m16, <cl> | rcl m32, <cl> | rcl m64, <cl> | rcl m8, <cl>",
    op_en = "MF",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct RclMf {
    /// 隐式读的 `cl`
    pub cl: ValueId,
    /// 读的条件标志
    pub flags: ValueId,
    /// 内存操作数的基址
    pub base: Option<ValueId>,
    /// 内存操作数的变址
    pub index: Option<ValueId>,
    /// 内存操作数的倍数、位移等
    #[attr]
    pub addr: Addr,
    /// 内存宽度（字节；0：由寄存器定）
    #[attr]
    pub msize: u16,
    /// 编码变体（0：最短）
    #[attr]
    pub enc: EncVariant,
    /// 条件标志结果
    #[dtype]
    pub eflags: Eflags,
}

const ROLES: &[Role] = &[Role::Mem, Role::Fixed];

const FLAGS: Flags = Flags { read: true, write: true, uses: &[(Opnd::R(8), 1)], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for RclMf {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.eflags.to_type()], uses: vec![self.cl, self.flags], mem: Mem::of(self.base, self.index, &self.addr), msize: self.msize, enc: self.enc, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.rcl_mf")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.rcl_mf")?;
        let mut u = v.uses.iter().copied();
        Ok(Self { cl: u.next().unwrap_or_default(), flags: u.next().unwrap_or_default(), base: v.mem.base, index: v.mem.index, addr: v.mem.addr(), msize: v.msize, enc: v.enc, eflags: Eflags, ..Self::default() })
    }
}
