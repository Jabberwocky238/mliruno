//! `x86.dec_m`：`dec`（内存）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::reg::{Eflags};
use crate::dialects::x86::mem::{Addr, Mem};
use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `dec`
#[mlir::op(
    "x86.dec_m",
    generic_only,
    mcfmt = "66 FF /1 o16 | F0 66 FF /1 o16 | FF /1 o32 | F0 FF /1 o32 | REX.W FF /1 | F0 REX.W FF /1 | FE /1 | F0 FE /1",
    asmfmt = "dec m16 | lock dec m16 | dec m32 | lock dec m32 | dec m64 | lock dec m64 | dec m8 | lock dec m8",
    op_en = "M",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct DecM {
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

const ROLES: &[Role] = &[Role::Mem];

const FLAGS: Flags = Flags { read: false, write: true, uses: &[], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for DecM {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.eflags.to_type()], mem: Mem::of(self.base, self.index, &self.addr), msize: self.msize, enc: self.enc, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.dec_m")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.dec_m")?;
        Ok(Self { base: v.mem.base, index: v.mem.index, addr: v.mem.addr(), msize: v.msize, enc: v.enc, eflags: Eflags, ..Self::default() })
    }
}
