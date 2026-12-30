//! riscv 机器 op 的角色与登记

use mlircontext::{StaticSingleAssignment, ValueId};
use mlirformat::Reg;
use mlirformat::dialects::riscv::{self, Gpr, Hi20, Lo12};

use super::MachineOp;
use crate::behaviors::Behaviors;

pub(super) fn register(b: &mut Behaviors) {
    b.op::<riscv::Addi>().role(); b.op::<riscv::FsgnjD>().role(); b.op::<riscv::FsgnjS>().role(); b.op::<riscv::Add>().role();
    b.op::<riscv::Call>().role(); b.op::<riscv::Jalr>().role(); b.op::<riscv::Jr>().role(); b.op::<riscv::Bcond>().role(); b.op::<riscv::Fallthrough>().role(); b.op::<riscv::Invoke>().role();
    b.op::<riscv::Lb>().role(); b.op::<riscv::Lbu>().role(); b.op::<riscv::Lh>().role(); b.op::<riscv::Lhu>().role(); b.op::<riscv::Lw>().role(); b.op::<riscv::Lwu>().role(); b.op::<riscv::Ld>().role(); b.op::<riscv::Flw>().role(); b.op::<riscv::Fld>().role(); b.op::<riscv::Sb>().role(); b.op::<riscv::Sh>().role(); b.op::<riscv::Sw>().role(); b.op::<riscv::Sd>().role(); b.op::<riscv::Fsw>().role(); b.op::<riscv::Fsd>().role();
}

/// 立即数 / 偏移（`%lo` 等符号的为 `None`）
fn imm(l: &Lo12) -> Option<i64> {
    match l {
        Lo12::Imm(v) => Some(*v),
        _ => None,
    }
}

/// `addi rd, rs, 0` 是拷贝；`addi` 的立即数是相对 sp 的偏移
impl<'a> MachineOp<'a> for riscv::Addi {
    const COPY_SRC: Option<fn(&Self) -> Option<ValueId>> = Some(|op| matches!(op.imm, Lo12::Imm(0)).then_some(op.rs1));

    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, _: ValueId) -> Option<i64> {
        imm(&self.imm)
    }
}

/// `fsgnj.d rd, rs, rs` 是拷贝
impl<'a> MachineOp<'a> for riscv::FsgnjD {
    const COPY_SRC: Option<fn(&Self) -> Option<ValueId>> = Some(|op| (op.rs1 == op.rs2).then_some(op.rs1));
}

/// `add sp, k`（`k` 是常量）
impl<'a> MachineOp<'a> for riscv::Add {
    fn sp_offset(&self, ssa: &StaticSingleAssignment<'_>, sp: ValueId) -> Option<i64> {
        const_of(ssa, if self.rs1 == sp { self.rs2 } else { self.rs1 })
    }
}

/// 调用并终结本块：正常返回落空到第 0 个后继
impl<'a> MachineOp<'a> for riscv::Invoke {
    fn is_call() -> bool {
        true
    }

    fn fall() -> Option<usize> {
        Some(0)
    }
}

impl<'a> MachineOp<'a> for riscv::Call {
    fn is_call() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for riscv::Jalr {
    fn is_call() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for riscv::Jr {
    fn is_ret() -> bool {
        true
    }
}

impl<'a> MachineOp<'a> for riscv::Bcond {
    fn fall() -> Option<usize> {
        Some(1)
    }

    /// eq↔ne、lt↔ge、ltu↔geu：funct3 最低位取反
    fn inverted(&self) -> Option<Self> {
        let mut b = self.clone();
        b.cond ^= 1;
        core::mem::swap(&mut b.dest, &mut b.fall);
        core::mem::swap(&mut b.dest_args, &mut b.fall_args);
        Some(b)
    }
}

impl<'a> MachineOp<'a> for riscv::Fallthrough {
    fn fall() -> Option<usize> {
        Some(0)
    }
}

impl<'a> MachineOp<'a> for riscv::Lb {
    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, _: ValueId) -> Option<i64> {
        imm(&self.offset)
    }
}

impl<'a> MachineOp<'a> for riscv::Lbu {
    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, _: ValueId) -> Option<i64> {
        imm(&self.offset)
    }
}

impl<'a> MachineOp<'a> for riscv::Lh {
    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, _: ValueId) -> Option<i64> {
        imm(&self.offset)
    }
}

impl<'a> MachineOp<'a> for riscv::Lhu {
    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, _: ValueId) -> Option<i64> {
        imm(&self.offset)
    }
}

impl<'a> MachineOp<'a> for riscv::Lw {
    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, _: ValueId) -> Option<i64> {
        imm(&self.offset)
    }
}

impl<'a> MachineOp<'a> for riscv::Lwu {
    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, _: ValueId) -> Option<i64> {
        imm(&self.offset)
    }
}

impl<'a> MachineOp<'a> for riscv::Ld {
    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, _: ValueId) -> Option<i64> {
        imm(&self.offset)
    }
}

impl<'a> MachineOp<'a> for riscv::Flw {
    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, _: ValueId) -> Option<i64> {
        imm(&self.offset)
    }
}

impl<'a> MachineOp<'a> for riscv::Fld {
    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, _: ValueId) -> Option<i64> {
        imm(&self.offset)
    }
}

impl<'a> MachineOp<'a> for riscv::Sb {
    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, _: ValueId) -> Option<i64> {
        imm(&self.offset)
    }
}

impl<'a> MachineOp<'a> for riscv::Sh {
    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, _: ValueId) -> Option<i64> {
        imm(&self.offset)
    }
}

impl<'a> MachineOp<'a> for riscv::Sw {
    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, _: ValueId) -> Option<i64> {
        imm(&self.offset)
    }
}

impl<'a> MachineOp<'a> for riscv::Sd {
    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, _: ValueId) -> Option<i64> {
        imm(&self.offset)
    }
}

impl<'a> MachineOp<'a> for riscv::Fsw {
    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, _: ValueId) -> Option<i64> {
        imm(&self.offset)
    }
}

/// `fsgnj.s rd, rs, rs` 是拷贝
impl<'a> MachineOp<'a> for riscv::FsgnjS {
    const COPY_SRC: Option<fn(&Self) -> Option<ValueId>> = Some(|op| (op.rs1 == op.rs2).then_some(op.rs1));
}

impl<'a> MachineOp<'a> for riscv::Fsd {
    fn sp_offset(&self, _: &StaticSingleAssignment<'_>, _: ValueId) -> Option<i64> {
        imm(&self.offset)
    }
}

/// `v` 若是由 `x0` 起算的常量（`addi` / `addiw` / `lui` / `slli` 链），它的值
pub(crate) fn const_of(ssa: &StaticSingleAssignment<'_>, v: ValueId) -> Option<i64> {
    let ctx = ssa.ctx();
    let Some(o) = ssa.value(v).defining_op() else {
        return Gpr::from_type(ctx, ssa.value(v).ty()).is_ok_and(|g| g.num == Some(0)).then_some(0);
    };
    if let Some(a) = ssa.op(o).get::<riscv::Addi>() {
        return Some(const_of(ssa, a.rs1)? + imm(&a.imm)?);
    }
    if let Some(a) = ssa.op(o).get::<riscv::Addiw>() {
        return Some(i64::from((const_of(ssa, a.rs1)? + imm(&a.imm)?) as i32));
    }
    if let Some(a) = ssa.op(o).get::<riscv::Lui>() {
        let Hi20::Imm(h) = a.imm else { return None };
        return Some(i64::from((h << 12) as i32));
    }
    if let Some(a) = ssa.op(o).get::<riscv::Slli>() {
        return Some(const_of(ssa, a.rs1)? << a.shamt.0);
    }
    if let Some(a) = ssa.op(o).get::<riscv::SlliRv32>() {
        return Some(i64::from((const_of(ssa, a.rs1)? << a.shamt.0) as i32));
    }
    None
}
