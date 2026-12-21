//! `x86.vfpclassbf16_rmi`：`vfpclassbf16`（寄存器、内存、立即数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::vreg::Kreg;
use crate::dialects::x86::mem::{Addr, Mem};
use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `vfpclassbf16`
#[mlir::op(
    "x86.vfpclassbf16_rmi",
    generic_only,
    mcfmt = "EVEX.128.F2.0F3A.W0 66 /r ib | EVEX.256.F2.0F3A.W0 66 /r ib | EVEX.512.F2.0F3A.W0 66 /r ib",
    asmfmt = "vfpclassbf16 k1 {k1}, m128/m16bcst, imm8 | vfpclassbf16 k1 {k1}, m256/m16bcst, imm8 | vfpclassbf16 k1 {k1}, m512/m16bcst, imm8",
    op_en = "RMI",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vfpclassbf16Rmi {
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
    /// 内存操作数广播（`{1toN}`）
    #[attr]
    pub bcst: bool,
    /// 内存宽度（字节；0：由寄存器定）
    #[attr]
    pub msize: u16,
    /// 立即数
    #[attr]
    pub imm: i64,
    /// 编码变体（0：最短）
    #[attr]
    pub enc: EncVariant,
    /// 结果寄存器
    #[dtype]
    pub dst: Kreg,
}

const ROLES: &[Role] = &[Role::Def, Role::Mem, Role::Imm];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for Vfpclassbf16Rmi {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.dst.to_type()], mem: Mem::of(self.base, self.index, &self.addr), bcst: self.bcst, msize: self.msize, imm: self.imm, mask: self.mask, merge: self.merge, enc: self.enc, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.vfpclassbf16_rmi")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.vfpclassbf16_rmi")?;
        let mut t = v.defs.iter();
        Ok(Self { base: v.mem.base, index: v.mem.index, addr: v.mem.addr(), bcst: v.bcst, msize: v.msize, imm: v.imm, mask: v.mask, merge: v.merge, enc: v.enc, dst: t.next().and_then(|x| Kreg::from_type(x).ok()).unwrap_or_default(), ..Self::default() })
    }
}
