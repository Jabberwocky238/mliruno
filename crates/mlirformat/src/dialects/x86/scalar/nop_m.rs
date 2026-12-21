//! `x86.nop_m`：`nop`（内存）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use mlircontext::ValueId;

use crate::dialects::x86::mem::{Addr, Mem};
use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, SsaCfg, mlir};

/// `nop`
#[mlir::op(
    "x86.nop_m",
    generic_only,
    mcfmt = "0F 1F /0 o32 | REX.W 0F 1F /0 | 66 0F 1F /0 o16",
    asmfmt = "nop m32 | nop m64 | nop m16",
    op_en = "M",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct NopM {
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
}

const ROLES: &[Role] = &[Role::Mem];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for NopM {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { mem: Mem::of(self.base, self.index, &self.addr), msize: self.msize, enc: self.enc, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.nop_m")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.nop_m")?;
        Ok(Self { base: v.mem.base, index: v.mem.index, addr: v.mem.addr(), msize: v.msize, enc: v.enc, ..Self::default() })
    }
}
