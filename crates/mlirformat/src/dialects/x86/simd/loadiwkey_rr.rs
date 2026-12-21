//! `x86.loadiwkey_rr`：`loadiwkey`（寄存器、寄存器）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::reg::{Eflags};
use crate::dialects::x86::sdm::{Args, Decoded, Opnd, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `loadiwkey`
#[mlir::op(
    "x86.loadiwkey_rr",
    generic_only,
    mcfmt = "F3 0F 38 DC /r",
    asmfmt = "loadiwkey xmm1, xmm2",
    op_en = "RM"
)]
#[derive(PartialEq)]
pub struct LoadiwkeyRr {
    /// 第 1 个操作数（读）
    pub src1: ValueId,
    /// 第 2 个操作数（读）
    pub src2: ValueId,
    /// 隐式读的 `xmm0`
    pub xmm0: ValueId,
    /// 隐式读的 `eax`
    pub eax: ValueId,
    /// 条件标志结果
    #[dtype]
    pub eflags: Eflags,
}

const ROLES: &[Role] = &[Role::Use, Role::Use];

const FLAGS: Flags = Flags { read: false, write: true, uses: &[(Opnd::V(0), 0), (Opnd::R(32), 0)], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for LoadiwkeyRr {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.eflags.to_type()], uses: vec![self.src1, self.src2, self.xmm0, self.eax], ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.loadiwkey_rr")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.loadiwkey_rr")?;
        let mut u = v.uses.iter().copied();
        Ok(Self { src1: u.next().unwrap_or_default(), src2: u.next().unwrap_or_default(), xmm0: u.next().unwrap_or_default(), eax: u.next().unwrap_or_default(), eflags: Eflags, ..Self::default() })
    }
}
