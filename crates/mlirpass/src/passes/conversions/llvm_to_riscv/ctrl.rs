//! 控制流的选指令规则：`br`、`cond_br`、`switch`、`return`、`call`、`unreachable`。不是 pass。
//!
//! - 跳到布局上的下一块用 `riscv.fallthrough`（不出指令），否则 `j`。
//! - `cond_br`：条件是同块里只给它用的 `icmp` 时合成一条比较跳转（`blt a, b` …），否则 `bnez c`。
//!   `bcond` 的落空目标必须是下一块：假目标不是下一块而真目标是时把条件取反、两个目标对调；都不是时从
//!   `cond_br` 处拆出一块，里面 `j` 到假目标。
//! - `switch`：逐个分支值 `beq` 比较，每次比较后拆出一块接着比，最后跳到缺省目标。
//! - 调用约定（RV64 LP64D，只做寄存器里的部分）：整数 / 指针实参依次放 `a0`–`a7`，浮点放 `fa0`–`fa7`；
//!   返回值在 `a0` / `fa0`。放进物理寄存器的拷贝作调用 / 返回指令的隐式读，返回值寄存器作调用的隐式写
//!   （同 LLVM MIR 的 `implicit $x10` / `implicit-def $x10`）。栈上传参、变参、聚合不做（规则不匹配）。
//!   调用破坏的其余寄存器不在这里记：寄存器分配不在本转换的范围里。

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attribute, BlockId, OpId, ValueId};
use mlirformat::At;
use mlirformat::dialects::llvm;
use mlirformat::dialects::riscv::{self, AnyReg, Fpr, Gpr, Lo12, Symbol};

use super::super::Cast;
use super::emit::{Class, Emit};
use super::int::{branch_cond, fused_into_branch};
use crate::{Rewriter, Rule, RuleTable};

/// 参数 / 返回值寄存器的个数（`a0`–`a7`、`fa0`–`fa7`）
const ARG_REGS: u8 = 8;

/// 块 `b` 在布局上的下一块
fn next_block(rw: &Rewriter<'_, '_>, b: BlockId) -> Option<BlockId> {
    let ssa = rw.ssa();
    let r = ssa.block_parent(b)?;
    let blocks = ssa.blocks(r);
    let i = blocks.iter().position(|&x| x == b)?;
    blocks.get(i + 1).copied()
}

/// 传给后继块的值换成寄存器里的值
fn pass_args(e: &mut Emit<'_, '_, '_>, vs: &[ValueId]) -> Option<Vec<ValueId>> {
    vs.iter().map(|&v| e.get(v)).collect()
}

/// 在 `at` 处无条件跳到 `dest`：是 `from` 的下一块时落空，否则 `j`
fn jump(rw: &mut Rewriter<'_, '_>, from: BlockId, dest: BlockId, dest_args: Vec<ValueId>, at: At) {
    if next_block(rw, from) == Some(dest) {
        rw.create_at(&riscv::Fallthrough { dest, dest_args }, at);
    } else {
        rw.create_at(&riscv::J { dest, dest_args }, at);
    }
}

/// 条件跳转：在块 `from` 末尾按 `(rs1 cond rs2)` 跳到 `t`，否则到 `f`；`op` 是被替换的终结 op（之后删掉）
#[allow(clippy::too_many_arguments)]
fn branch(rw: &mut Rewriter<'_, '_>, op: OpId, from: BlockId, rs1: ValueId, rs2: ValueId, cond: u8, t: (BlockId, Vec<ValueId>), f: (BlockId, Vec<ValueId>)) {
    let next = next_block(rw, from);
    if next == Some(f.0) {
        rw.create(&riscv::Bcond { rs1, rs2, cond, dest: t.0, dest_args: t.1, fall: f.0, fall_args: f.1 }, op);
    } else if next == Some(t.0) {
        // 取反：eq↔ne、lt↔ge、ltu↔geu
        rw.create(&riscv::Bcond { rs1, rs2, cond: cond ^ 1, dest: f.0, dest_args: f.1, fall: t.0, fall_args: t.1 }, op);
    } else {
        let cont = rw.split_block(op);
        rw.create_at(&riscv::Bcond { rs1, rs2, cond, dest: t.0, dest_args: t.1, fall: cont, fall_args: Vec::new() }, At::End(from));
        rw.create(&riscv::J { dest: f.0, dest_args: f.1 }, op);
    }
    rw.erase(op);
}

/// llvm.br
struct Br;

impl<'a> Rule<'a> for Br {
    type Root = llvm::BrOp;

    fn rewrite(&self, r: &llvm::BrOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(from) = rw.ssa().parent_block(op) else { return false };
        let mut e = Emit::new(rw, op);
        let Some(args) = pass_args(&mut e, &r.dest_operands) else { return false };
        jump(e.rw, from, r.dest, args, At::Before(op));
        e.rw.erase(op);
        true
    }
}

/// llvm.cond_br
struct CondBr;

impl<'a> Rule<'a> for CondBr {
    type Root = llvm::CondBrOp;

    fn rewrite(&self, r: &llvm::CondBrOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(from) = rw.ssa().parent_block(op) else { return false };
        let icmp = rw.ssa().defining_op(r.condition).filter(|&d| fused_into_branch(rw, d) == Some(op));
        let fused = icmp.and_then(|d| rw.ssa().get::<llvm::ICmpOp>(d).map(|c| (d, c)));
        let mut e = Emit::new(rw, op);
        let (rs1, rs2, cond, dead) = match fused {
            Some((d, c)) => {
                let Some(w) = Class::of(e.rw.ssa().value_type(c.lhs)).and_then(Class::width) else { return false };
                let (cond, swap) = branch_cond(c.predicate, w);
                let Some(a) = e.get(c.lhs) else { return false };
                let b = if e.const_int(c.rhs) == Some(0) {
                    e.zero()
                } else {
                    let Some(b) = e.get(c.rhs) else { return false };
                    b
                };
                if swap { (b, a, cond, Some(d)) } else { (a, b, cond, Some(d)) }
            }
            None => {
                let Some(c) = e.get(r.condition) else { return false };
                let z = e.zero();
                (c, z, 1, None)
            }
        };
        let (Some(ta), Some(fa)) = (pass_args(&mut e, &r.true_dest_operands), pass_args(&mut e, &r.false_dest_operands)) else { return false };
        branch(e.rw, op, from, rs1, rs2, cond, (r.true_dest, ta), (r.false_dest, fa));
        if let Some(d) = dead {
            rw.erase(d);
        }
        true
    }
}

/// `case_values`（`dense<[1, 2]> : vector<2xi32>`）里的整数
fn case_values(a: &Option<Attribute<'_>>) -> Option<Vec<i64>> {
    let Some(a) = a else { return Some(Vec::new()) };
    let body = match a {
        Attribute::Builtin { body, .. } => &**body,
        Attribute::DenseArray { values, .. } => return values.iter().map(|v| super::emit::parse_int(v)).collect(),
        _ => return None,
    };
    body.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-'))
        .filter(|s| !s.is_empty() && *s != "dense")
        .map(super::emit::parse_int)
        .collect()
}

/// llvm.switch：逐个比较
struct Switch;

impl<'a> Rule<'a> for Switch {
    type Root = llvm::SwitchOp;

    fn rewrite(&self, r: &llvm::SwitchOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(w) = Class::of(rw.ssa().value_type(r.value)).and_then(Class::width) else { return false };
        let Some(ks) = case_values(&r.case_values) else { return false };
        let sizes = r.case_operand_segments.dense_values().unwrap_or_default();
        if ks.len() != r.case_destinations.len() {
            return false;
        }
        let Some(mut from) = rw.ssa().parent_block(op) else { return false };
        let mut e = Emit::new(rw, op);
        let Some(v) = e.get(r.value) else { return false };
        // 先在原块里备好各分支的比较值与块参数
        let mut cases = Vec::with_capacity(ks.len());
        let mut at = 0usize;
        for (i, (&k, &d)) in ks.iter().zip(&r.case_destinations).enumerate() {
            let n = sizes.get(i).copied().unwrap_or(0) as usize;
            let Some(args) = r.case_operands.get(at..at + n).and_then(|vs| pass_args(&mut e, vs)) else { return false };
            at += n;
            let k = super::emit::normalize(k, w);
            let rhs = if k == 0 { e.zero() } else { e.li(k) };
            cases.push((rhs, d, args));
        }
        let Some(default_args) = pass_args(&mut e, &r.default_operands) else { return false };
        for (rhs, d, args) in cases {
            let cont = e.rw.split_block(op);
            e.rw.create_at(&riscv::Bcond { rs1: v, rs2: rhs, cond: 0, dest: d, dest_args: args, fall: cont, fall_args: Vec::new() }, At::End(from));
            from = cont;
        }
        jump(e.rw, from, r.default_destination, default_args, At::Before(op));
        e.rw.erase(op);
        true
    }
}

/// llvm.return：返回值拷到 `a0` / `fa0`，`ret`（`jr ra`，隐式读返回值）
struct Return;

impl<'a> Rule<'a> for Return {
    type Root = llvm::ReturnOp;

    fn rewrite(&self, r: &llvm::ReturnOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let mut e = Emit::new(rw, op);
        let mut implicit_uses = Vec::new();
        match r.arg[..] {
            [] => {}
            [v] => {
                let Some(c) = Class::of(e.rw.ssa().value_type(v)) else { return false };
                let Some(x) = e.get(v) else { return false };
                implicit_uses.push(match c {
                    Class::X(_) => e.mv_to(x, Gpr::x(10)),
                    Class::F32 => e.fmv_to(x, Fpr::f(10), false),
                    Class::F64 => e.fmv_to(x, Fpr::f(10), true),
                });
            }
            _ => return false,
        }
        let ra = e.live_in(Gpr::RA);
        e.op(&riscv::Jr { rs1: ra, offset: Lo12::Imm(0), implicit_uses, ..Default::default() });
        e.rw.erase(op);
        true
    }
}

/// llvm.call：实参拷到参数寄存器，`call sym` / `jalr ra, 0(rs)`，返回值从 `a0` / `fa0` 拷出
struct Call;

impl<'a> Rule<'a> for Call {
    type Root = llvm::CallOp;

    fn rewrite(&self, r: &llvm::CallOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if r.var_callee_type.is_some() || !r.op_bundle_operands.is_empty() || r.result.len() > 1 {
            return false;
        }
        let ret = match r.result.first() {
            None => None,
            Some(t) => match Class::of(t) {
                Some(c) => Some(c),
                None => return false,
            },
        };
        let (target, args): (Result<String, ValueId>, &[ValueId]) = match &r.callee {
            Some(Attribute::SymbolRef(path)) => match path.last() {
                Some(name) => (Ok(String::from(&**name)), &r.callee_operands),
                None => return false,
            },
            Some(_) => return false,
            None => match r.callee_operands.split_first() {
                Some((&f, rest)) => (Err(f), rest),
                None => return false,
            },
        };
        let mut e = Emit::new(rw, op);
        let (mut xi, mut fi) = (0u8, 0u8);
        let mut implicit_uses = Vec::with_capacity(args.len());
        for &v in args {
            let Some(c) = Class::of(e.rw.ssa().value_type(v)) else { return false };
            let Some(x) = e.get(v) else { return false };
            let copy = match c {
                Class::X(_) if xi < ARG_REGS => {
                    xi += 1;
                    e.mv_to(x, Gpr::x(9 + xi))
                }
                Class::F32 | Class::F64 if fi < ARG_REGS => {
                    fi += 1;
                    e.fmv_to(x, Fpr::f(9 + fi), c == Class::F64)
                }
                _ => return false,
            };
            implicit_uses.push(copy);
        }
        let implicit_defs: Vec<AnyReg> = match ret {
            None => Vec::new(),
            Some(Class::X(_)) => alloc::vec![AnyReg::X(Gpr::x(10))],
            Some(_) => alloc::vec![AnyReg::F(Fpr::f(10))],
        };
        let call = match target {
            Ok(name) => e.op(&riscv::Call { target: Symbol { name: name.into(), addend: 0 }, implicit_uses, implicit_defs }),
            Err(f) => {
                let Some(rs1) = e.get(f) else { return false };
                e.op(&riscv::Jalr { rs1, rd: Gpr::RA, offset: Lo12::Imm(0), implicit_uses, implicit_defs, ..Default::default() })
            }
        };
        match ret {
            None => e.rw.erase(op),
            Some(c) => {
                // 结果：`ra`，然后是隐式写的返回值寄存器
                let phys = e.rw.ssa().result(call, 1);
                let v = match c {
                    Class::X(_) => e.mv_to(phys, Gpr::default()),
                    Class::F32 => e.fmv_to(phys, Fpr::default(), false),
                    Class::F64 => e.fmv_to(phys, Fpr::default(), true),
                };
                Cast::replace(e.rw, op, &[v]);
            }
        }
        true
    }
}

/// llvm.unreachable：`ebreak`（同 LLVM 开 `TrapUnreachable` 时的陷入），块到此结束
struct Unreachable;

impl<'a> Rule<'a> for Unreachable {
    type Root = llvm::UnreachableOp;

    fn rewrite(&self, _: &llvm::UnreachableOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        rw.create(&riscv::Ebreak::default(), op);
        rw.erase(op);
        true
    }
}

/// 登记本文件的规则
pub(super) fn register(t: &mut RuleTable) {
    t.add(Br).add(CondBr).add(Switch).add(Return).add(Call).add(Unreachable);
}
