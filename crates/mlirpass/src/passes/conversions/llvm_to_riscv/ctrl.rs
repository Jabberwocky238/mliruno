//! 控制流的选指令规则：`br`、`cond_br`、`switch`、`return`、`call`、`unreachable`。不是 pass。
//!
//! - 跳到布局上的下一块用 `riscv.fallthrough`（不出指令），否则 `j`。
//! - `cond_br`：条件是同块里只给它用的 `icmp` 时合成一条比较跳转（`blt a, b` …），否则 `bnez c`。
//!   `bcond` 的落空目标必须是下一块：假目标不是下一块而真目标是时把条件取反、两个目标对调；都不是时从
//!   `cond_br` 处拆出一块，里面 `j` 到假目标。
//! - `switch`：逐个分支值 `beq` 比较，每次比较后拆出一块接着比，最后跳到缺省目标。
//! - 调用约定（RV64 LP64D / RV32 ilp32d）：整数 / 指针实参依次放 `a0`–`a7`，浮点放 `fa0`–`fa7`；
//!   返回值在 `a0` / `fa0`。放进物理寄存器的拷贝作调用 / 返回指令的隐式读，返回值寄存器作调用的隐式写
//!   （同 LLVM MIR 的 `implicit $x10` / `implicit-def $x10`）。栈上传参、变参、聚合不做（规则不匹配）。
//!   调用破坏的其余寄存器不在这里记：寄存器分配不在本转换的范围里。RV32 上浮点寄存器用完后的 `f64`
//!   （要拆进一对整数寄存器）不做。
//! - 与源方言无关的部分（[`cond_branch`]、[`switch`]、[`ret`]、[`call`] …）也给 `arith_to_riscv` 用。

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attribute, BlockId, OpId, ValueId};
use mlirformat::At;
use mlirformat::dialects::llvm::{self, ICmpPredicate};
use mlirformat::dialects::riscv::{self, AnyReg, Fpr, Gpr, Lo12, Symbol};

use super::super::Cast;
use super::emit::{Class, Emit, RV32, RV64};
use super::super::llvm_lower::{Ty, case_values, normalize, struct_fields};
use super::int::{branch_cond, fused_into_branch};
use crate::{Rewriter, Rule, RuleTable};

/// 参数 / 返回值寄存器的个数（`a0`–`a7`、`fa0`–`fa7`）
const ARG_REGS: u8 = 8;

/// 一个实参放在哪（LP64D）
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(in super::super) enum ArgLoc {
    /// 整数寄存器 `x<n>`
    X(u8),
    /// 浮点寄存器 `f<n>`
    F(u8),
    /// 浮点寄存器用完后，浮点数放进整数寄存器 `x<n>`（按位）
    FInX(u8),
    /// 栈上：调用时 `sp` 起的字节偏移（RV64 每个 8 字节；RV32 每个 4 字节，`f64` 8 字节对齐）
    Stack(i64),
}

/// 各实参的位置（寄存器宽 `xlen`）：整数依次 `a0`–`a7`，浮点依次 `fa0`–`fa7`，浮点寄存器用完后用剩下的整数
/// 寄存器，都用完的放栈上（按次序）。RV32 上要拆进一对整数寄存器的 `f64` 不做（`None`）
pub(in super::super) fn assign_args(cs: &[Class], xlen: u32) -> Option<Vec<ArgLoc>> {
    let slot = i64::from(xlen / 8);
    let (mut xi, mut fi, mut stack) = (0u8, 0u8, 0i64);
    let mut out = Vec::with_capacity(cs.len());
    for &c in cs {
        let l = match c {
            Class::X(_) if xi < ARG_REGS => {
                xi += 1;
                ArgLoc::X(9 + xi)
            }
            Class::F32 | Class::F64 if fi < ARG_REGS => {
                fi += 1;
                ArgLoc::F(9 + fi)
            }
            Class::F64 if xlen == RV32 => return None,
            Class::F32 | Class::F64 if xi < ARG_REGS => {
                xi += 1;
                ArgLoc::FInX(9 + xi)
            }
            _ => {
                let size = if c == Class::F64 { 8 } else { slot };
                stack = (stack + size - 1) / size * size;
                stack += size;
                ArgLoc::Stack(stack - size)
            }
        };
        out.push(l);
    }
    Some(out)
}

/// 块 `b` 在布局上的下一块
fn next_block(rw: &Rewriter<'_, '_>, b: BlockId) -> Option<BlockId> {
    let ssa = rw.ssa();
    let r = ssa.block(b).parent()?;
    let blocks = ssa.region(r).blocks();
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
        br(rw, op, RV64, r.dest, &r.dest_operands)
    }
}

/// 无条件跳转（见 [`jump`]）：转换并替换 `op`
pub(in super::super) fn br(rw: &mut Rewriter<'_, '_>, op: OpId, xlen: u32, dest: BlockId, operands: &[ValueId]) -> bool {
    let Some(from) = rw.ssa().op(op).parent_block() else { return false };
    let mut e = Emit::with_xlen(rw, op, xlen);
    let Some(args) = pass_args(&mut e, operands) else { return false };
    jump(e.rw, from, dest, args, At::Before(op));
    e.rw.erase(op);
    true
}

/// llvm.cond_br
struct CondBr;

impl<'a> Rule<'a> for CondBr {
    type Root = llvm::CondBrOp;

    fn rewrite(&self, r: &llvm::CondBrOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let fused = rw
            .ssa()
            .value(r.condition)
            .defining_op()
            .filter(|&d| fused_into_branch(rw, d) == Some(op))
            .and_then(|d| rw.ssa().op(d).get::<llvm::ICmpOp>().map(|c| Fused { cmp: d, predicate: c.predicate, lhs: c.lhs, rhs: c.rhs }));
        cond_branch(rw, op, RV64, r.condition, fused, (r.true_dest, &r.true_dest_operands), (r.false_dest, &r.false_dest_operands))
    }
}

/// 合进条件跳转的整数比较（见 [`fused_into_branch`]）
pub(in super::super) struct Fused {
    /// 比较 op（转换后删掉）
    pub(in super::super) cmp: OpId,
    pub(in super::super) predicate: ICmpPredicate,
    pub(in super::super) lhs: ValueId,
    pub(in super::super) rhs: ValueId,
}

/// 条件跳转：`fused` 有时合成一条比较跳转，否则 `bnez condition`；转换并替换 `op`
pub(in super::super) fn cond_branch(rw: &mut Rewriter<'_, '_>, op: OpId, xlen: u32, condition: ValueId, fused: Option<Fused>, t: (BlockId, &[ValueId]), f: (BlockId, &[ValueId])) -> bool {
    let Some(from) = rw.ssa().op(op).parent_block() else { return false };
    let mut e = Emit::with_xlen(rw, op, xlen);
    let (rs1, rs2, cond, dead) = match fused {
        Some(c) => {
            let Some(w) = e.class(e.rw.ssa().value(c.lhs).ty()).and_then(Class::width) else { return false };
            let (cond, swap) = branch_cond(c.predicate, w);
            let Some(a) = e.get(c.lhs) else { return false };
            let b = if e.const_int(c.rhs) == Some(0) {
                e.zero()
            } else {
                let Some(b) = e.get(c.rhs) else { return false };
                b
            };
            if swap { (b, a, cond, Some(c.cmp)) } else { (a, b, cond, Some(c.cmp)) }
        }
        None => {
            let Some(c) = e.get(condition) else { return false };
            let z = e.zero();
            (c, z, 1, None)
        }
    };
    let (Some(ta), Some(fa)) = (pass_args(&mut e, t.1), pass_args(&mut e, f.1)) else { return false };
    branch(e.rw, op, from, rs1, rs2, cond, (t.0, ta), (f.0, fa));
    if let Some(d) = dead {
        rw.erase(d);
    }
    true
}

/// llvm.switch：逐个比较
struct Switch;

impl<'a> Rule<'a> for Switch {
    type Root = llvm::SwitchOp;

    fn rewrite(&self, r: &llvm::SwitchOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(ks) = case_values(&r.case_values) else { return false };
        let sizes = r.case_operand_segments.dense_values().unwrap_or_default();
        let sizes: Vec<usize> = (0..ks.len()).map(|i| sizes.get(i).copied().unwrap_or(0) as usize).collect();
        switch(rw, op, RV64, r.value, &ks, &r.case_destinations, &sizes, &r.case_operands, (r.default_destination, &r.default_operands))
    }
}

/// 多路跳转：逐个分支值 `beq` 比较，每次比较后拆出一块接着比，最后跳到缺省目标。`sizes[i]` 是第 i 个分支在
/// `operands` 里的块参数个数；转换并替换 `op`
#[allow(clippy::too_many_arguments)]
pub(in super::super) fn switch(
    rw: &mut Rewriter<'_, '_>,
    op: OpId,
    xlen: u32,
    value: ValueId,
    ks: &[i64],
    dests: &[BlockId],
    sizes: &[usize],
    operands: &[ValueId],
    default: (BlockId, &[ValueId]),
) -> bool {
    let Some(w) = Class::of_xlen(rw.ssa().value(value).ty(), xlen).and_then(Class::width) else { return false };
    if ks.len() != dests.len() || ks.len() != sizes.len() {
        return false;
    }
    let Some(mut from) = rw.ssa().op(op).parent_block() else { return false };
    let mut e = Emit::with_xlen(rw, op, xlen);
    let Some(v) = e.get(value) else { return false };
    // 先在原块里备好各分支的比较值与块参数
    let mut cases = Vec::with_capacity(ks.len());
    let mut at = 0usize;
    for ((&k, &d), &n) in ks.iter().zip(dests).zip(sizes) {
        let Some(args) = operands.get(at..at + n).and_then(|vs| pass_args(&mut e, vs)) else { return false };
        at += n;
        let k = normalize(k, w);
        let rhs = if k == 0 { e.zero() } else { e.li(k) };
        cases.push((rhs, d, args));
    }
    let Some(default_args) = pass_args(&mut e, default.1) else { return false };
    for (rhs, d, args) in cases {
        let cont = e.rw.split_block(op);
        e.rw.create_at(&riscv::Bcond { rs1: v, rs2: rhs, cond: 0, dest: d, dest_args: args, fall: cont, fall_args: Vec::new() }, At::End(from));
        from = cont;
    }
    jump(e.rw, from, default.0, default_args, At::Before(op));
    e.rw.erase(op);
    true
}

/// 结构体类型的各字段放在哪类寄存器（只认字段都是标量的结构体）；不是结构体或放不下为 `None`
fn struct_classes(t: &mlircontext::Type<'_>) -> Option<Vec<Class>> {
    let Ty::Struct { fields, .. } = Ty::of(t)? else { return None };
    fields
        .iter()
        .map(|f| match f {
            Ty::Int(w) if *w <= 64 => Some(Class::X(*w)),
            Ty::Ptr => Some(Class::X(64)),
            Ty::F32 => Some(Class::F32),
            Ty::F64 => Some(Class::F64),
            _ => None,
        })
        .collect()
}

/// 返回值 / 结果寄存器：整数依次 `a0`、`a1`，浮点依次 `fa0`、`fa1`（LP64D 里两个标量的结构体按字段放寄存器）
fn ret_regs(cs: &[Class]) -> Option<Vec<AnyReg>> {
    let (mut xi, mut fi) = (0u8, 0u8);
    cs.iter()
        .map(|c| match c {
            Class::X(_) if xi < 2 => {
                xi += 1;
                Some(AnyReg::X(Gpr::x(9 + xi)))
            }
            Class::F32 | Class::F64 if fi < 2 => {
                fi += 1;
                Some(AnyReg::F(Fpr::f(9 + fi)))
            }
            _ => None,
        })
        .collect()
}

/// 把值 `x`（某类寄存器里）拷到物理寄存器 `r`
fn copy_to(e: &mut Emit<'_, '_, '_>, x: ValueId, c: Class, r: AnyReg) -> ValueId {
    match (c, r) {
        (Class::F32, AnyReg::F(f)) => e.fmv_to(x, f, false),
        (Class::F64, AnyReg::F(f)) => e.fmv_to(x, f, true),
        (_, AnyReg::X(g)) => e.mv_to(x, g),
        (_, AnyReg::F(f)) => e.fmv_to(x, f, true),
    }
}

/// llvm.return：返回值拷到 `a0` / `fa0`（两个标量的结构体按字段拷到 `a0`/`a1`、`fa0`/`fa1`），见 [`ret`]
struct Return;

impl<'a> Rule<'a> for Return {
    type Root = llvm::ReturnOp;

    fn rewrite(&self, r: &llvm::ReturnOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        match r.arg[..] {
            [v] if Class::of(rw.ssa().value(v).ty()).is_none() => {
                let ty = rw.ssa().value(v).ty().clone();
                let Some(cs) = struct_classes(&ty) else { return false };
                let Some(fields) = struct_fields(rw, v, cs.len()) else { return false };
                ret(rw, op, RV64, &fields)
            }
            _ => ret(rw, op, RV64, &r.arg),
        }
    }
}

/// 返回：各返回值（标量）依次拷到 `a0`/`a1`、`fa0`/`fa1`，`ret`（`jr ra`，隐式读返回值）；转换并替换 `op`
pub(in super::super) fn ret(rw: &mut Rewriter<'_, '_>, op: OpId, xlen: u32, vals: &[ValueId]) -> bool {
    let mut cs = Vec::with_capacity(vals.len());
    for &v in vals {
        let Some(c) = Class::of_xlen(rw.ssa().value(v).ty(), xlen) else { return false };
        cs.push(c);
    }
    let Some(regs) = ret_regs(&cs) else { return false };
    let mut e = Emit::with_xlen(rw, op, xlen);
    let mut implicit_uses = Vec::with_capacity(vals.len());
    for ((&v, &c), r) in vals.iter().zip(&cs).zip(regs) {
        let Some(x) = e.get(v) else { return false };
        implicit_uses.push(copy_to(&mut e, x, c, r));
    }
    let ra = e.live_in(Gpr::RA);
    e.op(&riscv::Jr { rs1: ra, offset: Lo12::Imm(0), implicit_uses, ..Default::default() });
    e.rw.erase(op);
    true
}

/// llvm.call：见 [`call`]；结果是两个标量的结构体时只被 `extractvalue` 用，各 `extractvalue` 换成对应字段
struct Call;

impl<'a> Rule<'a> for Call {
    type Root = llvm::CallOp;

    fn rewrite(&self, r: &llvm::CallOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if r.var_callee_type.is_some() || !r.op_bundle_operands.is_empty() || r.result.len() > 1 {
            return false;
        }
        // 结果：一个标量，或两个标量的结构体（只被 `extractvalue` 用）
        let rets: Vec<Class> = match r.result.first() {
            None => Vec::new(),
            Some(t) => match Class::of(t) {
                Some(c) => alloc::vec![c],
                None => match struct_classes(t) {
                    Some(cs) => cs,
                    None => return false,
                },
            },
        };
        let is_struct = r.result.first().is_some_and(|t| Class::of(t).is_none());
        if is_struct {
            let res = rw.ssa().op(op).result(0);
            if !rw.ssa().value(res).uses().iter().all(|u| rw.ssa().op(u.op).is::<llvm::ExtractValueOp>()) {
                return false;
            }
        }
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
        let Some(vals) = call(rw, op, RV64, target, args, &rets) else { return false };
        if rets.is_empty() {
            rw.erase(op);
        } else if !is_struct {
            Cast::replace(rw, op, &[vals[0]]);
        } else {
            // 每个 `extractvalue [i]` 换成第 i 个字段
            let res = rw.ssa().op(op).result(0);
            let users: Vec<OpId> = rw.ssa().value(res).uses().iter().map(|u| u.op).collect();
            for u in users {
                let Some(x) = rw.ssa().op(u).get::<llvm::ExtractValueOp>() else { continue };
                let Some(i) = x.position.dense_values().and_then(|p| p.first().copied()) else { continue };
                let Some(&v) = vals.get(i as usize) else { continue };
                Cast::replace(rw, u, &[v]);
            }
            rw.erase(op);
        }
        true
    }
}

/// 调用（插在 `op` 前，`op` 不动）：实参拷到参数寄存器（放不下的存到栈上），`call sym`（`target` 为 `Ok`）/
/// `jalr ra, 0(rs)`（`Err`：被调地址），返回值（各类 `rets`）从 `a0`/`a1`、`fa0`/`fa1` 拷到虚拟寄存器；
/// 返回这些拷贝。实参或结果放不下时为 `None`（还没改动）
pub(in super::super) fn call(rw: &mut Rewriter<'_, '_>, op: OpId, xlen: u32, target: Result<String, ValueId>, args: &[ValueId], rets: &[Class]) -> Option<Vec<ValueId>> {
    let ret_regs = ret_regs(rets)?;
    let mut classes = Vec::with_capacity(args.len());
    for &v in args {
        classes.push(Class::of_xlen(rw.ssa().value(v).ty(), xlen)?);
    }
    let locs = assign_args(&classes, xlen)?;
    let mut e = Emit::with_xlen(rw, op, xlen);
    // 栈上的实参先存（`addi sp, sp, 0` 标出"调用时的 sp"，寄存器分配时换成序言之后的 sp），
    // 再拷进参数寄存器（拷贝紧挨着调用）
    let mut regs = Vec::with_capacity(args.len());
    let mut cur_sp = None;
    for ((&v, &c), &l) in args.iter().zip(&classes).zip(&locs) {
        let x = e.get(v)?;
        match l {
            ArgLoc::Stack(off) => {
                let sp = match cur_sp {
                    Some(sp) => sp,
                    None => {
                        let sp_in = e.live_in(Gpr::x(2));
                        let sp = e.v(&riscv::Addi { rs1: sp_in, rd: Gpr::x(2), imm: Lo12::Imm(0) });
                        cur_sp = Some(sp);
                        sp
                    }
                };
                let offset = Lo12::Imm(off);
                match c {
                    Class::X(_) if xlen == RV32 => e.op(&riscv::Sw { data: x, rs1: sp, offset }),
                    Class::X(_) => e.op(&riscv::Sd { data: x, rs1: sp, offset }),
                    Class::F32 => e.op(&riscv::Fsw { data: x, rs1: sp, offset }),
                    Class::F64 => e.op(&riscv::Fsd { data: x, rs1: sp, offset }),
                };
            }
            l => regs.push((x, c, l)),
        }
    }
    let mut implicit_uses = Vec::with_capacity(regs.len());
    for (x, c, l) in regs {
        let copy = match l {
            ArgLoc::X(n) => e.mv_to(x, Gpr::x(n)),
            ArgLoc::F(n) => e.fmv_to(x, Fpr::f(n), c == Class::F64),
            ArgLoc::FInX(n) if c == Class::F64 => e.v(&riscv::FmvXD { rs1: x, rd: Gpr::x(n), ..Default::default() }),
            ArgLoc::FInX(n) => e.v(&riscv::FmvXW { rs1: x, rd: Gpr::x(n), ..Default::default() }),
            ArgLoc::Stack(_) => unreachable!("栈上的实参已存"),
        };
        implicit_uses.push(copy);
    }
    let implicit_defs: Vec<AnyReg> = ret_regs;
    let call = match target {
        Ok(name) => e.op(&riscv::Call { target: Symbol { name: name.into(), addend: 0 }, implicit_uses, implicit_defs }),
        Err(f) => {
            let rs1 = e.get(f)?;
            e.op(&riscv::Jalr { rs1, rd: Gpr::RA, offset: Lo12::Imm(0), implicit_uses, implicit_defs, ..Default::default() })
        }
    };
    // 结果：`ra`，然后依次是隐式写的返回值寄存器；拷回虚拟寄存器
    let mut vals = Vec::with_capacity(rets.len());
    for (i, &c) in rets.iter().enumerate() {
        let phys = e.rw.ssa().op(call).result(1 + i);
        vals.push(match c {
            Class::X(_) => e.mv_to(phys, Gpr::default()),
            Class::F32 => e.fmv_to(phys, Fpr::default(), false),
            Class::F64 => e.fmv_to(phys, Fpr::default(), true),
        });
    }
    Some(vals)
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

/// llvm.intr.trap：`ebreak`（同 `unreachable`）；后面的指令照常转换
struct Trap;

impl<'a> Rule<'a> for Trap {
    type Root = llvm::Trap;

    fn rewrite(&self, _: &llvm::Trap, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        rw.create(&riscv::Ebreak::default(), op);
        rw.erase(op);
        true
    }
}

/// 登记本文件的规则
pub(super) fn register(t: &mut RuleTable) {
    t.add(Br).add(CondBr).add(Switch).add(Return).add(Call).add(Unreachable).add(Trap);
}
