//! `x86.vcvttbf162iubs_rm`：`vcvttbf162iubs`（寄存器、内存）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::vreg::Vreg;
use crate::dialects::x86::mem::{Addr, Mem};
use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `vcvttbf162iubs`
#[mlir::op(
    "x86.vcvttbf162iubs_rm",
    generic_only,
    mcfmt = "EVEX.128.F2.MAP5.W0 6A /r | EVEX.256.F2.MAP5.W0 6A /r | EVEX.512.F2.MAP5.W0 6A /r",
    asmfmt = "vcvttbf162iubs xmm1 {k1}{z}, m128/m16bcst | vcvttbf162iubs ymm1 {k1}{z}, m256/m16bcst | vcvttbf162iubs zmm1 {k1}{z}, m512/m16bcst",
    op_en = "RM",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvttbf162iubsRm {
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
    /// `{z}`：没选中的元素清零
    #[attr]
    pub zero: bool,
    /// 编码变体（0：最短）
    #[attr]
    pub enc: EncVariant,
    /// 结果寄存器
    #[dtype]
    pub dst: Vreg,
}

const ROLES: &[Role] = &[Role::Def, Role::Mem];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for Vcvttbf162iubsRm {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.dst.to_type()], mem: Mem::of(self.base, self.index, &self.addr), bcst: self.bcst, mask: self.mask, merge: self.merge, zero: self.zero, enc: self.enc, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.vcvttbf162iubs_rm")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.vcvttbf162iubs_rm")?;
        let mut t = v.defs.iter();
        Ok(Self { base: v.mem.base, index: v.mem.index, addr: v.mem.addr(), bcst: v.bcst, mask: v.mask, merge: v.merge, zero: v.zero, enc: v.enc, dst: t.next().and_then(|x| Vreg::from_type(x).ok()).unwrap_or_default(), ..Self::default() })
    }
}
