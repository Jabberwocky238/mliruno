//! `x86.vmovntdqa_rm`：`vmovntdqa`（寄存器、内存）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::vreg::Vreg;
use crate::dialects::x86::mem::{Addr, Mem};
use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `vmovntdqa`
#[mlir::op(
    "x86.vmovntdqa_rm",
    generic_only,
    mcfmt = "VEX.128.66.0F38.WIG 2A /r | VEX.256.66.0F38.WIG 2A /r | EVEX.128.66.0F38.W0 2A /r | EVEX.256.66.0F38.W0 2A /r | EVEX.512.66.0F38.W0 2A /r",
    asmfmt = "vmovntdqa xmm1, m128 | vmovntdqa ymm1, m256 | vmovntdqa xmm1, m128 | vmovntdqa ymm1, m256 | vmovntdqa zmm1, m512",
    op_en = "RM",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VmovntdqaRm {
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
    /// 结果寄存器
    #[dtype]
    pub dst: Vreg,
}

const ROLES: &[Role] = &[Role::Def, Role::Mem];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for VmovntdqaRm {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.dst.to_type()], mem: Mem::of(self.base, self.index, &self.addr), enc: self.enc, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.vmovntdqa_rm")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.vmovntdqa_rm")?;
        let mut t = v.defs.iter();
        Ok(Self { base: v.mem.base, index: v.mem.index, addr: v.mem.addr(), enc: v.enc, dst: t.next().and_then(|x| Vreg::from_type(x).ok()).unwrap_or_default(), ..Self::default() })
    }
}
