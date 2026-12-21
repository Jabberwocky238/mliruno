//! `x86.add_mi`：`add`（内存、立即数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::reg::{Eflags};
use crate::dialects::x86::mem::{Addr, Mem};
use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `add`
#[mlir::op(
    "x86.add_mi",
    generic_only,
    mcfmt = "66 81 /0 iw o16 | F0 66 81 /0 iw o16 | 66 83 /0 ib o16 | F0 66 83 /0 ib o16 | 81 /0 id o32 | F0 81 /0 id o32 | 83 /0 ib o32 | F0 83 /0 ib o32 | REX.W 81 /0 id | F0 REX.W 81 /0 id | REX.W 83 /0 ib | F0 REX.W 83 /0 ib | 80 /0 ib | F0 80 /0 ib",
    asmfmt = "add m16, imm16 | lock add m16, imm16 | add m16, imm16 | lock add m16, imm16 | add m32, imm32 | lock add m32, imm32 | add m32, imm32 | lock add m32, imm32 | add m64, imm64 | lock add m64, imm64 | add m64, imm64 | lock add m64, imm64 | add m8, imm8 | lock add m8, imm8",
    op_en = "MI",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct AddMi {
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

impl<'a> SdmInsn<'a> for AddMi {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.eflags.to_type()], mem: Mem::of(self.base, self.index, &self.addr), msize: self.msize, imm: self.imm, enc: self.enc, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.add_mi")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.add_mi")?;
        Ok(Self { base: v.mem.base, index: v.mem.index, addr: v.mem.addr(), msize: v.msize, imm: v.imm, enc: v.enc, eflags: Eflags, ..Self::default() })
    }
}
