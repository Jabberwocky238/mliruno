//! `x86.setnp_evex_m`：`setnp`（内存）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::mem::{Addr, Mem};
use crate::dialects::x86::sdm::{Args, Decoded, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, SsaCfg, mlir};

/// `setnp`
#[mlir::op(
    "x86.setnp_evex_m",
    generic_only,
    mcfmt = "EVEX.128.F2.MAP4.W0 4B /0",
    asmfmt = "{evex} setnp m8",
    op_en = "M",
    disp8n = "16",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SetnpEvexM {
    /// 读的条件标志
    pub flags: ValueId,
    /// 内存操作数的基址
    pub base: Option<ValueId>,
    /// 内存操作数的变址
    pub index: Option<ValueId>,
    /// 内存操作数的倍数、位移等
    #[attr]
    pub addr: Addr,
}

const ROLES: &[Role] = &[Role::Mem];

const FLAGS: Flags = Flags { read: true, write: false, uses: &[], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for SetnpEvexM {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { uses: vec![self.flags], mem: Mem::of(self.base, self.index, &self.addr), ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.setnp_evex_m")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.setnp_evex_m")?;
        let mut u = v.uses.iter().copied();
        Ok(Self { flags: u.next().unwrap_or_default(), base: v.mem.base, index: v.mem.index, addr: v.mem.addr(), ..Self::default() })
    }
}
