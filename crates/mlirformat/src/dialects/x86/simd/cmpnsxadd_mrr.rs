//! `x86.cmpnsxadd_mrr`：`cmpnsxadd`（内存、寄存器、寄存器）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::reg::{Eflags, Gpr};
use crate::dialects::x86::mem::{Addr, Mem};
use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `cmpnsxadd`
#[mlir::op(
    "x86.cmpnsxadd_mrr",
    generic_only,
    mcfmt = "VEX.128.66.0F38.W0 E9 /r | VEX.128.66.0F38.W1 E9 /r | EVEX.128.66.0F38.W0 E9 /r | EVEX.128.66.0F38.W1 E9 /r",
    asmfmt = "cmpnsxadd m32, r32, r32 | cmpnsxadd m64, r64, r64 | cmpnsxadd m32, r32, r32 | cmpnsxadd m64, r64, r64",
    op_en = "MRV",
    disp8n = "1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct CmpnsxaddMrr {
    /// 第 2 个操作数（读）
    pub src1: ValueId,
    /// 第 3 个操作数（读）
    pub src2: ValueId,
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
    pub dst: Gpr,
    /// 条件标志结果
    #[dtype]
    pub eflags: Eflags,
}

const ROLES: &[Role] = &[Role::Mem, Role::Tied, Role::Use];

const FLAGS: Flags = Flags { read: false, write: true, uses: &[], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for CmpnsxaddMrr {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.dst.to_type(), self.eflags.to_type()], uses: vec![self.src1, self.src2], mem: Mem::of(self.base, self.index, &self.addr), enc: self.enc, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.cmpnsxadd_mrr")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.cmpnsxadd_mrr")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(Self { src1: u.next().unwrap_or_default(), src2: u.next().unwrap_or_default(), base: v.mem.base, index: v.mem.index, addr: v.mem.addr(), enc: v.enc, dst: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), eflags: Eflags, ..Self::default() })
    }
}
