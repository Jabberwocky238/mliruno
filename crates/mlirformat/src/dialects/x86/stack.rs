//! 栈操作一族的共用实现：`push`、`pop`（64 位寄存器）。不是 op。
//!
//! ```text
//! push  50+rd（REX.B 选 r8..r15）     pop  58+rd
//! ```
//!
//! - 编码写在各 op 的 `mcfmt`（Intel SDM 写法，见 `sdm.rs`）；字段 ↔ 操作数的转换在各 op 上，这里只有共用片段。
//! - rsp 显式进出：`push` 读源寄存器与 rsp，结果是新的 rsp；`pop` 读 rsp，结果是目的寄存器与新的 rsp。
//! - IR 只有通用格式（寄存器在值的类型上）。

use alloc::format;
use alloc::vec;

use mlircontext::{StaticSingleAssignment, ValueId};

use super::common::{asm_gpr, gpr_of, phys};
use super::reg::{Gpr, RSP, Size};
use super::sdm::{Arg, Args, Decoded};
use crate::{AsmCursor, McCursor, ParseError, PrintError};

/// 新的 rsp 的类型
pub(super) const SP: Gpr = Gpr::q(RSP);

/// 汇编里 `push` / `pop`（助记符 `mn`）的那个 64 位寄存器；`pop rsp` 不支持
pub(super) fn asm_reg(p: &mut AsmCursor<'_>, mn: &str, pop: bool) -> Result<Gpr, ParseError> {
    if p.word()? != mn {
        return p.err(format!("不是 {mn}"));
    }
    let r = asm_gpr(p)?;
    if r.size != Size::Q {
        return p.err("只做 64 位寄存器");
    }
    if pop && r.num == Some(RSP) {
        return p.err("pop rsp 暂不支持");
    }
    p.end_line()?;
    Ok(r)
}

/// 解码结果里的那个 64 位寄存器；`pop rsp` 不支持
pub(super) fn decoded_reg(d: &Decoded, p: &McCursor<'_>, op: &str, pop: bool) -> Result<Gpr, ParseError> {
    let [Arg::Reg(n)] = d.ops.as_slice() else { return p.err(format!("不是 {op} 的编码")) };
    let r = Gpr::q(*n);
    if pop && r.num == Some(RSP) {
        return p.err("pop rsp 暂不支持");
    }
    Ok(r)
}

/// 进来的 rsp 须是 rsp
pub(super) fn check_rsp(ssa: &StaticSingleAssignment<'_>, rsp: ValueId, op: &str) -> Result<(), PrintError> {
    if gpr_of(ssa, rsp, op)?.num != Some(RSP) {
        return Err(PrintError::new(format!("{op}: 第二个 operand 须是 rsp")));
    }
    Ok(())
}

/// 那个寄存器作 Op/En `O` 的操作数
pub(super) fn args(r: Gpr, op: &str) -> Result<Args, PrintError> {
    Ok(Args { size: 64, ops: vec![Arg::Reg(phys(r, op)?)], ..Args::default() })
}
