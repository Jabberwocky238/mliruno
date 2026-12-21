//! `x86.rorx_rmi`：`rorx`（寄存器、内存、立即数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::reg::{Gpr};
use crate::dialects::x86::mem::{Addr, Mem};
use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `rorx`
#[mlir::op(
    "x86.rorx_rmi",
    generic_only,
    mcfmt = "VEX.128.F2.0F3A.W0 F0 /r ib | VEX.128.F2.0F3A.W1 F0 /r ib | EVEX.128.F2.0F3A.W0 F0 /r ib | EVEX.128.F2.0F3A.W1 F0 /r ib",
    asmfmt = "rorx r32, m32, imm8 | rorx r64, m64, imm8 | rorx r32, m32, imm8 | rorx r64, m64, imm8",
    op_en = "RMI",
    disp8n = "1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct RorxRmi {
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
    /// 结果寄存器
    #[dtype]
    pub dst: Gpr,
}

const ROLES: &[Role] = &[Role::Def, Role::Mem, Role::Imm];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for RorxRmi {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.dst.to_type()], mem: Mem::of(self.base, self.index, &self.addr), imm: self.imm, enc: self.enc, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.rorx_rmi")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.rorx_rmi")?;
        let mut t = v.defs.iter();
        Ok(Self { base: v.mem.base, index: v.mem.index, addr: v.mem.addr(), imm: v.imm, enc: v.enc, dst: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), ..Self::default() })
    }
}
