//! `x86.sub_mi`：`sub`（内存、立即数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::reg::{Eflags};
use crate::dialects::x86::mem::{Addr, Mem};
use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `sub`
#[mlir::op(
    "x86.sub_mi",
    generic_only,
    mcfmt = "66 81 /5 iw o16 | F0 66 81 /5 iw o16 | 66 83 /5 ib o16 | F0 66 83 /5 ib o16 | 81 /5 id o32 | F0 81 /5 id o32 | 83 /5 ib o32 | F0 83 /5 ib o32 | REX.W 81 /5 id | F0 REX.W 81 /5 id | REX.W 83 /5 ib | F0 REX.W 83 /5 ib | 80 /5 ib | F0 80 /5 ib",
    asmfmt = "sub m16, imm16 | lock sub m16, imm16 | sub m16, imm16 | lock sub m16, imm16 | sub m32, imm32 | lock sub m32, imm32 | sub m32, imm32 | lock sub m32, imm32 | sub m64, imm64 | lock sub m64, imm64 | sub m64, imm64 | lock sub m64, imm64 | sub m8, imm8 | lock sub m8, imm8",
    op_en = "MI",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SubMi {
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
    /// 立即数
    #[attr]
    pub imm: i64,
    /// 编码变体（0：最短）
    #[attr]
    pub enc: EncVariant,
    /// 条件标志结果
    #[dtype]
    pub eflags: Eflags,
}

const ROLES: &[Role] = &[Role::Mem, Role::Imm];

const FLAGS: Flags = Flags { read: false, write: true, uses: &[], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for SubMi {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.eflags.to_type()], mem: Mem::of(self.base, self.index, &self.addr), msize: self.msize, imm: self.imm, enc: self.enc, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.sub_mi")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.sub_mi")?;
        Ok(Self { base: v.mem.base, index: v.mem.index, addr: v.mem.addr(), msize: v.msize, imm: v.imm, enc: v.enc, eflags: Eflags, ..Self::default() })
    }
}
