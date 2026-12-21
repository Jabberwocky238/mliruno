//! `x86.vcvtps2ph_mri`：`vcvtps2ph`（内存、寄存器、立即数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::mem::{Addr, Mem};
use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, SsaCfg, mlir};

/// `vcvtps2ph`
#[mlir::op(
    "x86.vcvtps2ph_mri",
    generic_only,
    mcfmt = "VEX.128.66.0F3A.W0 1D /r ib | VEX.256.66.0F3A.W0 1D /r ib | EVEX.128.66.0F3A.W0 1D /r ib | EVEX.256.66.0F3A.W0 1D /r ib | EVEX.512.66.0F3A.W0 1D /r ib",
    asmfmt = "vcvtps2ph m64, xmm2, imm8 | vcvtps2ph m128, ymm2, imm8 | vcvtps2ph m64 {k1}, xmm2, imm8 | vcvtps2ph m128 {k1}, ymm2, imm8 | vcvtps2ph m256 {k1}, zmm2, imm8",
    op_en = "MRI",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvtps2phMri {
    /// 第 2 个操作数（读）
    pub src1: ValueId,
    /// 内存操作数的基址
    pub base: Option<ValueId>,
    /// 内存操作数的变址
    pub index: Option<ValueId>,
    /// 写掩码（`!x86.k`）
    pub mask: Option<ValueId>,
    /// 合并掩码时目的寄存器的旧值
    pub merge: Option<ValueId>,
    /// 内存操作数的倍数、位移等
    #[attr]
    pub addr: Addr,
    /// 立即数
    #[attr]
    pub imm: i64,
    /// 编码变体（0：最短）
    #[attr]
    pub enc: EncVariant,
}

const ROLES: &[Role] = &[Role::Mem, Role::Use, Role::Imm];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for Vcvtps2phMri {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { uses: vec![self.src1], mem: Mem::of(self.base, self.index, &self.addr), imm: self.imm, mask: self.mask, merge: self.merge, enc: self.enc, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.vcvtps2ph_mri")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.vcvtps2ph_mri")?;
        let mut u = v.uses.iter().copied();
        Ok(Self { src1: u.next().unwrap_or_default(), base: v.mem.base, index: v.mem.index, addr: v.mem.addr(), imm: v.imm, mask: v.mask, merge: v.merge, enc: v.enc, ..Self::default() })
    }
}
