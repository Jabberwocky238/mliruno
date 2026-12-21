//! `x86.vfpclassss_rmi`：`vfpclassss`（寄存器、内存、立即数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::vreg::Kreg;
use crate::dialects::x86::mem::{Addr, Mem};
use crate::dialects::x86::sdm::{Args, Decoded, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `vfpclassss`
#[mlir::op(
    "x86.vfpclassss_rmi",
    generic_only,
    mcfmt = "EVEX.LIG.66.0F3A.W0 67 /r ib",
    asmfmt = "vfpclassss k1 {k1}, m32, imm8",
    op_en = "RMI",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VfpclassssRmi {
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
    /// 结果寄存器
    #[dtype]
    pub dst: Kreg,
}

const ROLES: &[Role] = &[Role::Def, Role::Mem, Role::Imm];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for VfpclassssRmi {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.dst.to_type()], mem: Mem::of(self.base, self.index, &self.addr), imm: self.imm, mask: self.mask, merge: self.merge, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.vfpclassss_rmi")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.vfpclassss_rmi")?;
        let mut t = v.defs.iter();
        Ok(Self { base: v.mem.base, index: v.mem.index, addr: v.mem.addr(), imm: v.imm, mask: v.mask, merge: v.merge, dst: t.next().and_then(|x| Kreg::from_type(x).ok()).unwrap_or_default(), ..Self::default() })
    }
}
