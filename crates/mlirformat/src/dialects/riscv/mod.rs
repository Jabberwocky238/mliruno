//! riscv 方言（RV64，SPEC 6.7 / 6.9）：一个 op 一个文件，一种语义一个 op。
//!
//! - 寄存器放在值的类型上（[`Gpr`]：`!riscv.x` / `!riscv.x<5>`）；读的位宽由 op 决定（`add` 满 XLEN，`addw` 低 32 位）。
//! - 汇编按 GNU / LLVM 写法与别名（`li`、`mv`、`neg`、`beqz`、`ret` …），寄存器打印 ABI 名；立即数不带 `#`。
//! - 只是参数不同的合成一个 op：条件跳转 `bcond`（属性 `cond`）。块跳转 `j` 与调用 `jal`、间接跳转 `jr` 与调用 `jalr`
//!   语义不同（终结 op 与否），分开。
//! - 立即数字段"数或符号"：`%lo(..)`（[`Lo12`]）、`%hi(..)` / `%pcrel_hi(..)`（[`Hi20`]）；`jal` / `call` 的目标是 [`PcRel`]。
//! - fixup 名字按 mlirtarget 预定（[`RiscvFixups`]）。
//! - 尚未做：F / D / A / C 扩展、`%pcrel_lo`（要指向配对的 `auipc`，等 fixup 目标支持"某条指令"）、`tail`、多条指令的 `li` / `la`。

mod add;
mod addi;
mod addiw;
mod addw;
mod and;
mod andi;
mod auipc;
mod bcond;
mod call;
mod common;
mod div;
mod divu;
mod divuw;
mod divw;
mod ebreak;
mod ecall;
mod fallthrough;
mod fence;
mod fence_i;
mod fixups;
mod itype;
mod j;
mod jal;
mod jalr;
mod jr;
mod jump;
mod lb;
mod lbu;
mod ld;
mod ldst;
mod lh;
mod lhu;
mod link;
mod lui;
mod lw;
mod lwu;
mod mul;
mod mulh;
mod mulhsu;
mod mulhu;
mod mulw;
mod or;
mod ori;
mod reg;
mod rem;
mod remu;
mod remuw;
mod remw;
mod rtype;
mod sb;
mod sd;
mod sh;
mod shift;
mod sll;
mod slli;
mod slliw;
mod sllw;
mod slt;
mod slti;
mod sltiu;
mod sltu;
mod sra;
mod srai;
mod sraiw;
mod sraw;
mod srl;
mod srli;
mod srliw;
mod srlw;
mod sub;
mod subw;
mod sw;
mod symbol;
mod system;
mod upper;
mod xor;
mod xori;

#[cfg(test)]
mod test_dialect;
#[cfg(test)]
mod test_util;

use crate::{Dialect, OpTable};

pub use add::Add;
pub use addi::Addi;
pub use addiw::Addiw;
pub use addw::Addw;
pub use and::And;
pub use andi::Andi;
pub use auipc::Auipc;
pub use bcond::Bcond;
pub use call::Call;
pub use div::Div;
pub use divu::Divu;
pub use divuw::Divuw;
pub use divw::Divw;
pub use ebreak::Ebreak;
pub use ecall::Ecall;
pub use fallthrough::Fallthrough;
pub use fence::Fence;
pub use fence_i::FenceI;
pub use fixups::RiscvFixups;
pub use j::J;
pub use jal::Jal;
pub use jalr::Jalr;
pub use jr::Jr;
pub use lb::Lb;
pub use lbu::Lbu;
pub use ld::Ld;
pub use lh::Lh;
pub use lhu::Lhu;
pub use lui::Lui;
pub use lw::Lw;
pub use lwu::Lwu;
pub use mul::Mul;
pub use mulh::Mulh;
pub use mulhsu::Mulhsu;
pub use mulhu::Mulhu;
pub use mulw::Mulw;
pub use or::Or;
pub use ori::Ori;
pub use reg::Gpr;
pub use rem::Rem;
pub use remu::Remu;
pub use remuw::Remuw;
pub use remw::Remw;
pub use sb::Sb;
pub use sd::Sd;
pub use sh::Sh;
pub use sll::Sll;
pub use slli::Slli;
pub use slliw::Slliw;
pub use sllw::Sllw;
pub use slt::Slt;
pub use slti::Slti;
pub use sltiu::Sltiu;
pub use sltu::Sltu;
pub use sra::Sra;
pub use srai::Srai;
pub use sraiw::Sraiw;
pub use sraw::Sraw;
pub use srl::Srl;
pub use srli::Srli;
pub use srliw::Srliw;
pub use srlw::Srlw;
pub use sub::Sub;
pub use subw::Subw;
pub use sw::Sw;
pub use symbol::{Hi20, Lo12, PcRel, Symbol};
pub use xor::Xor;
pub use xori::Xori;

/// riscv 方言：注册了本方言全部 op 的注册表。
#[derive(Debug)]
pub struct Riscv {
    ops: OpTable,
}

impl Dialect for Riscv {
    const NAMESPACE: &str = "riscv";

    fn ops(&self) -> &OpTable {
        &self.ops
    }

    fn ops_mut(&mut self) -> &mut OpTable {
        &mut self.ops
    }

    fn fixups(&self) -> Option<alloc::boxed::Box<dyn crate::Fixups>> {
        Some(alloc::boxed::Box::new(RiscvFixups))
    }
}

impl Default for Riscv {
    fn default() -> Self {
        let mut d = Self { ops: OpTable::new() };
        d.register_op::<Add>();
        d.register_asm::<Add>();
        d.register_mc::<Add>();
        d.register_op::<Sub>();
        d.register_asm::<Sub>();
        d.register_mc::<Sub>();
        d.register_op::<Sll>();
        d.register_asm::<Sll>();
        d.register_mc::<Sll>();
        d.register_op::<Slt>();
        d.register_asm::<Slt>();
        d.register_mc::<Slt>();
        d.register_op::<Sltu>();
        d.register_asm::<Sltu>();
        d.register_mc::<Sltu>();
        d.register_op::<Xor>();
        d.register_asm::<Xor>();
        d.register_mc::<Xor>();
        d.register_op::<Srl>();
        d.register_asm::<Srl>();
        d.register_mc::<Srl>();
        d.register_op::<Sra>();
        d.register_asm::<Sra>();
        d.register_mc::<Sra>();
        d.register_op::<Or>();
        d.register_asm::<Or>();
        d.register_mc::<Or>();
        d.register_op::<And>();
        d.register_asm::<And>();
        d.register_mc::<And>();
        d.register_op::<Addw>();
        d.register_asm::<Addw>();
        d.register_mc::<Addw>();
        d.register_op::<Subw>();
        d.register_asm::<Subw>();
        d.register_mc::<Subw>();
        d.register_op::<Sllw>();
        d.register_asm::<Sllw>();
        d.register_mc::<Sllw>();
        d.register_op::<Srlw>();
        d.register_asm::<Srlw>();
        d.register_mc::<Srlw>();
        d.register_op::<Sraw>();
        d.register_asm::<Sraw>();
        d.register_mc::<Sraw>();
        d.register_op::<Mul>();
        d.register_asm::<Mul>();
        d.register_mc::<Mul>();
        d.register_op::<Mulh>();
        d.register_asm::<Mulh>();
        d.register_mc::<Mulh>();
        d.register_op::<Mulhsu>();
        d.register_asm::<Mulhsu>();
        d.register_mc::<Mulhsu>();
        d.register_op::<Mulhu>();
        d.register_asm::<Mulhu>();
        d.register_mc::<Mulhu>();
        d.register_op::<Div>();
        d.register_asm::<Div>();
        d.register_mc::<Div>();
        d.register_op::<Divu>();
        d.register_asm::<Divu>();
        d.register_mc::<Divu>();
        d.register_op::<Rem>();
        d.register_asm::<Rem>();
        d.register_mc::<Rem>();
        d.register_op::<Remu>();
        d.register_asm::<Remu>();
        d.register_mc::<Remu>();
        d.register_op::<Mulw>();
        d.register_asm::<Mulw>();
        d.register_mc::<Mulw>();
        d.register_op::<Divw>();
        d.register_asm::<Divw>();
        d.register_mc::<Divw>();
        d.register_op::<Divuw>();
        d.register_asm::<Divuw>();
        d.register_mc::<Divuw>();
        d.register_op::<Remw>();
        d.register_asm::<Remw>();
        d.register_mc::<Remw>();
        d.register_op::<Remuw>();
        d.register_asm::<Remuw>();
        d.register_mc::<Remuw>();
        d.register_op::<Addi>();
        d.register_asm::<Addi>();
        d.register_mc::<Addi>();
        d.register_op::<Slti>();
        d.register_asm::<Slti>();
        d.register_mc::<Slti>();
        d.register_op::<Sltiu>();
        d.register_asm::<Sltiu>();
        d.register_mc::<Sltiu>();
        d.register_op::<Xori>();
        d.register_asm::<Xori>();
        d.register_mc::<Xori>();
        d.register_op::<Ori>();
        d.register_asm::<Ori>();
        d.register_mc::<Ori>();
        d.register_op::<Andi>();
        d.register_asm::<Andi>();
        d.register_mc::<Andi>();
        d.register_op::<Addiw>();
        d.register_asm::<Addiw>();
        d.register_mc::<Addiw>();
        d.register_op::<Slli>();
        d.register_asm::<Slli>();
        d.register_mc::<Slli>();
        d.register_op::<Srli>();
        d.register_asm::<Srli>();
        d.register_mc::<Srli>();
        d.register_op::<Srai>();
        d.register_asm::<Srai>();
        d.register_mc::<Srai>();
        d.register_op::<Slliw>();
        d.register_asm::<Slliw>();
        d.register_mc::<Slliw>();
        d.register_op::<Srliw>();
        d.register_asm::<Srliw>();
        d.register_mc::<Srliw>();
        d.register_op::<Sraiw>();
        d.register_asm::<Sraiw>();
        d.register_mc::<Sraiw>();
        d.register_op::<Lb>();
        d.register_asm::<Lb>();
        d.register_mc::<Lb>();
        d.register_op::<Lh>();
        d.register_asm::<Lh>();
        d.register_mc::<Lh>();
        d.register_op::<Lw>();
        d.register_asm::<Lw>();
        d.register_mc::<Lw>();
        d.register_op::<Ld>();
        d.register_asm::<Ld>();
        d.register_mc::<Ld>();
        d.register_op::<Lbu>();
        d.register_asm::<Lbu>();
        d.register_mc::<Lbu>();
        d.register_op::<Lhu>();
        d.register_asm::<Lhu>();
        d.register_mc::<Lhu>();
        d.register_op::<Lwu>();
        d.register_asm::<Lwu>();
        d.register_mc::<Lwu>();
        d.register_op::<Sb>();
        d.register_asm::<Sb>();
        d.register_mc::<Sb>();
        d.register_op::<Sh>();
        d.register_asm::<Sh>();
        d.register_mc::<Sh>();
        d.register_op::<Sw>();
        d.register_asm::<Sw>();
        d.register_mc::<Sw>();
        d.register_op::<Sd>();
        d.register_asm::<Sd>();
        d.register_mc::<Sd>();
        d.register_op::<Lui>();
        d.register_asm::<Lui>();
        d.register_mc::<Lui>();
        d.register_op::<Auipc>();
        d.register_asm::<Auipc>();
        d.register_mc::<Auipc>();
        d.register_op::<Fallthrough>();
        d.register_asm::<Fallthrough>();
        d.register_mc::<Fallthrough>();
        d.register_op::<J>();
        d.register_asm::<J>();
        d.register_mc::<J>();
        d.register_op::<Bcond>();
        d.register_asm::<Bcond>();
        d.register_mc::<Bcond>();
        d.register_op::<Jal>();
        d.register_asm::<Jal>();
        d.register_mc::<Jal>();
        d.register_op::<Jalr>();
        d.register_asm::<Jalr>();
        d.register_mc::<Jalr>();
        d.register_op::<Jr>();
        d.register_asm::<Jr>();
        d.register_mc::<Jr>();
        d.register_op::<Call>();
        d.register_asm::<Call>();
        d.register_mc::<Call>();
        d.register_op::<Ecall>();
        d.register_asm::<Ecall>();
        d.register_mc::<Ecall>();
        d.register_op::<Ebreak>();
        d.register_asm::<Ebreak>();
        d.register_mc::<Ebreak>();
        d.register_op::<Fence>();
        d.register_asm::<Fence>();
        d.register_mc::<Fence>();
        d.register_op::<FenceI>();
        d.register_asm::<FenceI>();
        d.register_mc::<FenceI>();
        d
    }
}
