//! `x86.vpextrq_mri`：`vpextrq`（内存、寄存器、立即数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::mem::{Addr, Mem};
use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, SsaCfg, mlir};

/// `vpextrq`
#[mlir::op(
    "x86.vpextrq_mri",
    generic_only,
    mcfmt = "VEX.128.66.0F3A.W1 16 /r ib | EVEX.128.66.0F3A.W1 16 /r ib",
    asmfmt = "vpextrq m64, xmm2, imm8 | vpextrq m64, xmm2, imm8",
    op_en = "MRI",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpextrqMri {
    /// 第 2 个操作数（读）
    pub src1: ValueId,
    /// 内存操作数的基址
    pub base: Option<ValueId>,
    /// 内存操作数的变址
    pub index: Option<ValueId>,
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

impl<'a> SdmInsn<'a> for VpextrqMri {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { uses: vec![self.src1], mem: Mem::of(self.base, self.index, &self.addr), imm: self.imm, enc: self.enc, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.vpextrq_mri")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.vpextrq_mri")?;
        let mut u = v.uses.iter().copied();
        Ok(Self { src1: u.next().unwrap_or_default(), base: v.mem.base, index: v.mem.index, addr: v.mem.addr(), imm: v.imm, enc: v.enc, ..Self::default() })
    }
}
