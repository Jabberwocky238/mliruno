//! 控制流的选指令规则：`br`、`cond_br`、`switch`、`return`、`call`、`unreachable`。不是 pass。
//!
//! - 跳到布局上的下一块用 `riscv.fallthrough`（不出指令），否则 `j`。
//! - `cond_br`：条件是同块里只给它用的 `icmp` 时合成一条比较跳转（`blt a, b` …），否则 `bnez c`。
//!   `bcond` 的落空目标必须是下一块：假目标不是下一块而真目标是时把条件取反、两个目标对调；都不是时从
//!   `cond_br` 处拆出一块，里面 `j` 到假目标。
//! - `switch`：逐个分支值 `beq` 比较，每次比较后拆出一块接着比，最后跳到缺省目标。
//! - 调用约定（RV64 LP64D / RV32 ilp32d）：整数 / 指针实参依次放 `a0`–`a7`，浮点放 `fa0`–`fa7`；
//!   返回值在 `a0` / `fa0`。放进物理寄存器的拷贝作调用 / 返回指令的隐式读，返回值寄存器作调用的隐式写
//!   （同 LLVM MIR 的 `implicit $x10` / `implicit-def $x10`）。参数放不下时上栈，变参见 `abi.rs`；放不进返回寄存器
//!   的聚合结果降级成隐藏的第一个参数（结果的地址），调用方在帧里给结果槽。
//!   调用破坏的其余寄存器不在这里记：寄存器分配不在本转换的范围里。RV32 上浮点寄存器用完后的 `f64`
//!   （要拆进一对整数寄存器）不做。
//! - 与源方言无关的部分（[`cond_branch`]、[`switch`]、[`ret`]、[`call`] …）也给 `arith_to_riscv` 用。

use crate::passes::RvXlen;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attribute, BlockId, IntoStatic, OpId, ValueId};
use mlirformat::At;
use mlirformat::dialects::llvm::{self, ICmpPredicate};
use mlirformat::dialects::riscv::{self, AnyReg, Fpr, Gpr, Lo12, Symbol};

use super::super::{Cast, Split};
use super::abi::{self, ARG_REGS, ArgLoc, Conv, RET_REGS, assign, f64_to_pair, pair_to_f64};
use super::emit::{Class, Emit, fits12, symbol_name, wide};
use super::super::llvm_lower::{Ty, leaf_value, normalize, var_fixed};
use super::agg;
use super::is_aggregate;
use super::mem::{frame_object, load_scalar, store_scalar};
use super::int::branch_cond;
use crate::{Rewriter, Rule, RuleTable};

/// 块 `b` 在布局上的下一块
fn next_block(rw: &Rewriter<'_, '_>, b: BlockId) -> Option<BlockId> {
    let ssa = rw.ssa();
    let r = ssa.block(b).parent()?;
    let blocks = ssa.region(r).blocks();
    let i = blocks.iter().position(|&x| x == b)?;
    blocks.get(i + 1).copied()
}

/// 传给后继块的值换成寄存器里的值：各值（两倍 XLEN 宽的取低半）依次，之后是两倍 XLEN 宽的值的高半（同块参数的
/// 排法，见 `block_args`）
fn pass_args<X: RvXlen>(e: &mut Emit<'_, '_, '_, X>, vs: &[ValueId]) -> Option<Vec<ValueId>> {
    let mut out = Vec::with_capacity(vs.len());
    let mut his = Vec::new();
    for &v in vs {
        let mut p = e.parts(v)?;
        // 物理寄存器里的（`x0` 当 0 用）先拷进虚拟寄存器：块参数只收可分配的值
        for x in &mut p {
            if Gpr::try_from(e.rw.ssa().value(*x).ty()).is_ok_and(|g| g.num.is_some()) {
                *x = e.mv_to(*x, Gpr::default());
            }
        }
        out.push(p[0]);
        his.extend_from_slice(&p[1..]);
    }
    out.extend(his);
    Some(out)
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

/// 无条件跳转（见 [`jump`]）：转换并替换 `op`
pub(in super::super) fn br<X: RvXlen>(rw: &mut Rewriter<'_, '_>, op: OpId, dest: BlockId, operands: &[ValueId]) -> bool {
    let Some(from) = rw.ssa().op(op).parent_block() else { return false };
    let mut e = Emit::<X>::new(rw, op);
    let Some(args) = pass_args(&mut e, operands) else { return false };
    jump(e.rw, from, dest, args, At::Before(op));
    e.rw.erase(op);
    true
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
pub(in super::super) fn cond_branch<X: RvXlen>(rw: &mut Rewriter<'_, '_>, op: OpId, condition: ValueId, fused: Option<Fused>, t: (BlockId, &[ValueId]), f: (BlockId, &[ValueId])) -> bool {
    let Some(from) = rw.ssa().op(op).parent_block() else { return false };
    let mut e = Emit::<X>::new(rw, op);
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

/// 多路跳转：逐个分支值 `beq` 比较，每次比较后拆出一块接着比，最后跳到缺省目标。`sizes[i]` 是第 i 个分支在
/// `operands` 里的块参数个数；转换并替换 `op`
#[allow(clippy::too_many_arguments)]
pub(in super::super) fn switch<X: RvXlen>(
    rw: &mut Rewriter<'_, '_>,
    op: OpId,
    value: ValueId,
    ks: &[i64],
    dests: &[BlockId],
    sizes: &[usize],
    operands: &[ValueId],
    default: (BlockId, &[ValueId])) -> bool {
    let xlen = X::BITS;
    let Some(w) = Class::of_xlen(rw.ssa().value(value).ty(), xlen).and_then(Class::width) else { return false };
    if ks.len() != dests.len() || ks.len() != sizes.len() {
        return false;
    }
    let Some(mut from) = rw.ssa().op(op).parent_block() else { return false };
    let mut e = Emit::<X>::new(rw, op);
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

/// 半精度的位样式 NaN-boxing 成单精度的（高 16 位置 1），放进浮点寄存器前用
fn box_half<X: RvXlen>(e: &mut Emit<'_, '_, '_, X>, x: ValueId) -> ValueId {
    let ones = e.li(-0x1_0000);
    e.or(x, ones)
}

/// 把值 `x`（`c` 类）放到 `l`：寄存器里的拷过去（返回拷贝，作调用 / 返回的隐式读）；栈上的存到 `sp` 起的偏移处
/// （`sp` 为"调用时的 sp"，第一次用时建）
fn place<X: RvXlen>(e: &mut Emit<'_, '_, '_, X>, x: ValueId, c: Class, l: ArgLoc, sp: &mut Option<ValueId>) -> Option<ValueId> {
    let double = c == Class::F64;
    match l {
        ArgLoc::X(n) => Some(e.mv_to(x, Gpr::x(n))),
        ArgLoc::F(n) if c == Class::H => {
            let boxed = box_half(e, x);
            Some(e.v(&riscv::FmvWX { rs1: boxed, rd: Fpr::f(n), ..Default::default() }))
        }
        ArgLoc::F(n) => Some(e.fmv_to(x, Fpr::f(n), double)),
        ArgLoc::FInX(n) if double => Some(e.v(&riscv::FmvXD { rs1: x, rd: Gpr::x(n), ..Default::default() })),
        ArgLoc::FInX(n) => Some(e.v(&riscv::FmvXW { rs1: x, rd: Gpr::x(n), ..Default::default() })),
        ArgLoc::Stack(off) => {
            // `addi sp, sp, 0` 标出"调用时的 sp"，寄存器分配时换成序言之后的 sp
            let s = *sp.get_or_insert_with(|| {
                let sp_in = e.live_in(Gpr::x(2));
                e.v(&riscv::Addi { rs1: sp_in, rd: Gpr::x(2), imm: Lo12::Imm(0) })
            });
            let offset = Lo12::Imm(off);
            match c {
                Class::X(_) | Class::H => e.op(&X::store_word(x, s, offset)),
                Class::F32 => e.op(&riscv::Fsw { data: x, rs1: s, offset }),
                Class::F64 => e.op(&riscv::Fsd { data: x, rs1: s, offset }),
            };
            None
        }
    }
}

/// 各值的寄存器里的部分，按调用约定的位置 `locs` 摊开成（值，类，位置）：RV32 按整数传的 `f64` 先拆成一对
fn spread<X: RvXlen>(e: &mut Emit<'_, '_, '_, X>, vals: &[ValueId], classes: &[Vec<Class>], locs: &[Vec<ArgLoc>]) -> Option<Vec<(ValueId, Class, ArgLoc)>> {
    let mut out = Vec::new();
    for ((&v, cs), ls) in vals.iter().zip(classes).zip(locs) {
        let xs = e.parts(v)?;
        if cs.len() == 1 && ls.len() == 2 {
            let (lo, hi) = f64_to_pair(e, xs[0]);
            out.push((lo, Class::X(32), ls[0]));
            out.push((hi, Class::X(32), ls[1]));
        } else {
            for ((&x, &c), &l) in xs.iter().zip(cs).zip(ls) {
                out.push((x, c, l));
            }
        }
    }
    Some(out)
}

/// llvm.return：返回值拷到 `a0` / `fa0`（聚合按叶子拷到 `a0`/`a1`、`fa0`/`fa1`），见 [`ret`]
struct Return<X> {
    cc: Conv<X>,
}

impl<'a, X: RvXlen> Rule<'a> for Return<X> {
    type Root = llvm::ReturnOp;

    fn rewrite(&self, r: &llvm::ReturnOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        match r.arg[..] {
            [v] if let Some(leaves) = agg::leaves_of(rw.ssa().value(v).ty(), X::BITS) => {
                let Some(xs) = agg::split_all(rw.ssa(), v, &leaves) else { return false };
                ret(rw, op, self.cc, &xs)
            }
            _ => ret(rw, op, self.cc, &r.arg),
        }
    }
}

/// 返回：各返回值（标量；两倍 XLEN 宽的整数占两个）按调用约定（[`assign`]）拷到 `a0`/`a1`、`fa0`/`fa1`，
/// `ret`（`jr ra`，隐式读返回值）；转换并替换 `op`
pub(in super::super) fn ret<X: RvXlen>(rw: &mut Rewriter<'_, '_>, op: OpId, cc: Conv<X>, vals: &[ValueId]) -> bool {
    let mut classes = Vec::with_capacity(vals.len());
    for &v in vals {
        let Some(c) = Class::parts(rw.ssa().value(v).ty(), X::BITS) else { return false };
        classes.push(c);
    }
    let Some(locs) = assign(cc, &classes, RET_REGS, usize::MAX, false) else { return false };
    let mut e = Emit::<X>::new(rw, op);
    let Some(parts) = spread(&mut e, vals, &classes, &locs) else { return false };
    let mut sp = None;
    let mut implicit_uses = Vec::with_capacity(parts.len());
    for (x, c, l) in parts {
        let Some(copy) = place(&mut e, x, c, l, &mut sp) else { return false };
        implicit_uses.push(copy);
    }
    let ra = e.live_in(Gpr::RA);
    e.op(&riscv::Jr { rs1: ra, offset: Lo12::Imm(0), implicit_uses, ..Default::default() });
    e.rw.erase(op);
    true
}

/// llvm.call：见 [`call`]。聚合的实参按叶子逐个传（见 `agg.rs`）；聚合的结果按叶子从返回值寄存器取（放不下的
/// 降级，见 [`demoted_call`]），拼回聚合值
struct Call<X> {
    cc: Conv<X>,
}

impl<'a, X: RvXlen> Rule<'a> for Call<X> {
    type Root = llvm::CallOp;

    fn rewrite(&self, r: &llvm::CallOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if !r.op_bundle_operands.is_empty() || r.result.len() > 1 {
            return false;
        }
        let xlen = X::BITS;
        let res_leaves = r.result.first().and_then(|t| agg::leaves_of(t, xlen));
        let demoted = r.result.first().and_then(|t| Ty::of_xlen(t, xlen)).filter(|t| is_aggregate(t) && !abi::ret_fits(self.cc, t));
        // 结果：一个标量（两倍 XLEN 宽的整数两部分），或聚合的各叶子
        let rets: Vec<Vec<Class>> = match (r.result.first(), &res_leaves) {
            (None, _) => Vec::new(),
            (Some(_), _) if demoted.is_some() => Vec::new(),
            (Some(_), Some(leaves)) => match leaves.iter().map(|(_, t, _)| abi::ty_parts(t, xlen)).collect() {
                Some(cs) => cs,
                None => return false,
            },
            (Some(t), None) => match Class::parts(t, xlen) {
                Some(cs) => alloc::vec![cs],
                None => return false,
            },
        };
        let is_wide = r.result.first().is_some_and(|t| wide(t, xlen).is_some());
        let (target, args): (Result<String, ValueId>, &[ValueId]) = match &r.callee {
            Some(Attribute::SymbolRef(path)) => match path.last() {
                Some(name) => (Ok(symbol_name(name)), &r.callee_operands),
                None => return false,
            },
            Some(_) => return false,
            None => match r.callee_operands.split_first() {
                Some((&f, rest)) => (Err(f), rest),
                None => return false,
            },
        };
        // 变参调用：固定参数的个数取自 `var_callee_type`
        let mut fixed = match &r.var_callee_type {
            None => usize::MAX,
            Some(Attribute::Type(mlircontext::Type::Extended(t))) => match var_fixed(t.body.as_deref().unwrap_or("")) {
                Some(n) => n,
                None => return false,
            },
            Some(_) => return false,
        };
        // 聚合的实参摊成各叶子（固定参数里的摊开后多出的也算固定参数）
        let mut flat = Vec::with_capacity(args.len());
        for (i, &v) in args.iter().enumerate() {
            match agg::leaves_of(rw.ssa().value(v).ty(), xlen) {
                Some(leaves) => {
                    let Some(xs) = agg::split_all(rw.ssa(), v, &leaves) else { return false };
                    if i < fixed {
                        fixed = fixed.saturating_add(xs.len()).saturating_sub(1);
                    }
                    flat.extend(xs);
                }
                None => flat.push(v),
            }
        }
        if let Some(ty) = demoted {
            return demoted_call(rw, op, self.cc, &ty, target, &flat, fixed);
        }
        let Some(vals) = call(rw, op, self.cc, target, &flat, fixed, &rets) else { return false };
        if rets.is_empty() {
            rw.erase(op);
        } else if let Some(leaves) = res_leaves {
            // 按各叶子的部分数分组，拼回聚合值
            let mut parts = Vec::with_capacity(rets.len());
            let mut at = 0;
            for cs in &rets {
                parts.push(vals[at..at + cs.len()].to_vec());
                at += cs.len();
            }
            let ty = rw.ssa().value(rw.ssa().op(op).result(0)).ty().clone().into_static();
            let Some(v) = agg::assemble(rw, op, &ty, &leaves, &parts) else { return false };
            rw.replace(op, &[v]);
        } else if is_wide {
            Cast::replace_many(rw, op, &vals);
        } else {
            Cast::replace(rw, op, &[vals[0]]);
        }
        true
    }
}

/// 结果降级成隐藏指针的调用：帧里放一个结果槽，地址作第一个实参；调用后从槽里取各叶子拼回聚合值
fn demoted_call<X: RvXlen>(rw: &mut Rewriter<'_, '_>, op: OpId, cc: Conv<X>, ty: &Ty, target: Result<String, ValueId>, args: &[ValueId], fixed: usize) -> bool {
    let slot = {
        let mut e = Emit::<X>::new(rw, op);
        let mut off = 0;
        frame_object(&mut e, &mut off, ty.size(), ty.align())
    };
    let mut all = Vec::with_capacity(args.len() + 1);
    all.push(slot);
    all.extend_from_slice(args);
    if call(rw, op, cc, target, &all, fixed.saturating_add(1), &[]).is_none() {
        return false;
    }
    let leaves = abi::leaves(ty);
    let mut parts = Vec::with_capacity(leaves.len());
    {
        let mut e = Emit::<X>::new(rw, op);
        for (_, lt, off) in &leaves {
            let Some(xs) = load_scalar(&mut e, lt, slot, *off) else { return false };
            parts.push(xs);
        }
    }
    let res_ty = rw.ssa().value(rw.ssa().op(op).result(0)).ty().clone().into_static();
    let Some(v) = agg::assemble(rw, op, &res_ty, &leaves, &parts) else { return false };
    rw.replace(op, &[v]);
    true
}

/// 结果降级成隐藏指针（`hidden`，见 `abi.rs`）的函数 `f` 里的各 `llvm.return`：返回的聚合的各叶子存到 `hidden`，
/// 不带值返回。聚合不是 `insertvalue` 拼出来的为 `false`
pub(super) fn demoted_returns<X: RvXlen>(rw: &mut Rewriter<'_, '_>, f: OpId, hidden: ValueId) -> bool {
    let xlen = X::BITS;
    let rets: Vec<OpId> = Split::ops_within(rw.ssa(), f, &[]).into_iter().filter(|&o| rw.ssa().op(o).is::<llvm::ReturnOp>()).collect();
    for op in rets {
        let Some(r) = rw.ssa().op(op).get::<llvm::ReturnOp>() else { continue };
        let [v] = r.arg[..] else { return false };
        let Some(ty) = Ty::of_xlen(rw.ssa().value(v).ty(), xlen) else { return false };
        let mut stores = Vec::new();
        for (path, lt, off) in abi::leaves(&ty) {
            match leaf_value(rw.ssa(), v, &path) {
                Some(Some(x)) => stores.push((x, lt, off)),
                // 没填过的叶子不存
                Some(None) => {}
                None => return false,
            }
        }
        let mut e = Emit::<X>::new(rw, op);
        for (x, lt, off) in stores {
            let Some(xs) = e.parts(x) else { return false };
            if store_scalar(&mut e, &lt, &xs, hidden, off).is_none() {
                return false;
            }
        }
        let ra = e.live_in(Gpr::RA);
        e.op(&riscv::Jr { rs1: ra, offset: Lo12::Imm(0), ..Default::default() });
        e.rw.erase(op);
    }
    true
}

/// 变参函数 `f`（各固定参数的部分 `fixed`，含隐藏的结果指针）里的各 `llvm.intr.vastart`：`va_list` 是指针，
/// 指向第一个变参（寄存器里来的已存到帧顶，紧挨着栈上来的，见 `entry_args`）
pub(super) fn va_starts<X: RvXlen>(rw: &mut Rewriter<'_, '_>, f: OpId, cc: Conv<X>, fixed: &[Vec<Class>]) {
    let Some(off) = abi::va_start_offset(cc, fixed) else { return };
    let ops: Vec<OpId> = Split::ops_within(rw.ssa(), f, &[]).into_iter().filter(|&o| rw.ssa().op(o).is::<llvm::VaStartOp>()).collect();
    for op in ops {
        let Some(r) = rw.ssa().op(op).get::<llvm::VaStartOp>() else { continue };
        let mut e = Emit::<X>::new(rw, op);
        let sp = e.live_in(Gpr::x(2));
        let data = if fits12(off) {
            e.addi(sp, off)
        } else {
            let k = e.li(off);
            e.add(sp, k)
        };
        let Some(rs1) = e.get(r.arg_list) else { continue };
        store_ptr(&mut e, data, rs1);
        e.rw.erase(op);
    }
}

/// 把指针 `data` 存到 `0(rs1)`
fn store_ptr<X: RvXlen>(e: &mut Emit<'_, '_, '_, X>, data: ValueId, rs1: ValueId) {
    e.op(&X::store_word(data, rs1, Lo12::Imm(0)));
}

/// llvm.intr.vaend：什么也不做
struct VaEnd;

impl<'a> Rule<'a> for VaEnd {
    type Root = llvm::VaEndOp;

    fn rewrite(&self, _: &llvm::VaEndOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        rw.erase(op);
        true
    }
}

/// llvm.intr.vacopy：`va_list` 是指针，取出来存过去
struct VaCopy<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for VaCopy<X> {
    type Root = llvm::VaCopyOp;

    fn rewrite(&self, r: &llvm::VaCopyOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let mut e = Emit::<X>::new(rw, op);
        let (Some(src), Some(dst)) = (e.get(r.src_list), e.get(r.dest_list)) else { return false };
        let offset = Lo12::Imm(0);
        let rd = Gpr::default();
        let p = e.v(&X::load_word(src, rd, offset));
        store_ptr(&mut e, p, dst);
        e.rw.erase(op);
        true
    }
}

/// llvm.va_arg（标量）：`va_list` 指向下一个变参的槽；每个变参占 XLEN 的整数倍，两倍 XLEN 的按两倍 XLEN 对齐。
/// 取出槽里的值，指针移到下一个槽
struct VaArg<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

impl<'a, X: RvXlen> Rule<'a> for VaArg<X> {
    type Root = llvm::VaArgOp;

    fn rewrite(&self, r: &llvm::VaArgOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(ty) = Ty::of_xlen(&r.res, X::BITS) else { return false };
        if is_aggregate(&ty) {
            return false;
        }
        let step = i64::from(X::BITS / 8);
        let size = (ty.size() as i64).max(step);
        if size > 2 * step {
            return false;
        }
        let mut e = Emit::<X>::new(rw, op);
        let Some(ap) = e.get(r.arg) else { return false };
        let offset = Lo12::Imm(0);
        let rd = Gpr::default();
        let mut p = e.v(&X::load_word(ap, rd, offset));
        if size == 2 * step {
            let t = e.addi(p, size - 1);
            p = e.andi(t, -size);
        }
        let Some(xs) = load_scalar(&mut e, &ty, p, 0) else { return false };
        let next = e.addi(p, size);
        store_ptr(&mut e, next, ap);
        if xs.len() == 2 {
            Cast::replace_many(e.rw, op, &xs);
        } else {
            Cast::replace(e.rw, op, &xs);
        }
        true
    }
}

/// 调用（插在 `op` 前，`op` 不动）：实参按调用约定（[`assign`]；下标 ≥ `fixed` 的是变参）拷到参数寄存器、存到
/// 栈上，`call sym`（`target` 为 `Ok`）/ `jalr ra, 0(rs)`（`Err`：被调地址），返回值（各值的部分 `rets`）从返回值
/// 寄存器拷到虚拟寄存器；返回这些拷贝（按 `rets` 摊平）。实参或结果放不下时为 `None`（还没改动）
#[allow(clippy::too_many_arguments)]
pub(in super::super) fn call<X: RvXlen>(rw: &mut Rewriter<'_, '_>, op: OpId, cc: Conv<X>, target: Result<String, ValueId>, args: &[ValueId], fixed: usize, rets: &[Vec<Class>]) -> Option<Vec<ValueId>> {
    call_op(rw, op, cc, target, args, fixed, rets, None).map(|(vals, _)| vals)
}

/// invoke 的两个去向：正常返回（块与实参）、落地块（块与实参）
type Edges = ((BlockId, Vec<ValueId>), (BlockId, Vec<ValueId>));

/// 同 [`call`]；`invoke` 为 `Some` 时调用是终结 op `riscv.invoke`（正常返回落到 `invoke.0`，展开到 `invoke.1`；隐式写总含
/// a0 / a1，结果在正常去向的开头拷回）。另返回调用 op
#[allow(clippy::too_many_arguments)]
fn call_op<X: RvXlen>(rw: &mut Rewriter<'_, '_>, op: OpId, cc: Conv<X>, target: Result<String, ValueId>, args: &[ValueId], fixed: usize, rets: &[Vec<Class>], invoke: Option<Edges>) -> Option<(Vec<ValueId>, OpId)> {
    let xlen = X::BITS;
    let ret_locs = assign(cc, rets, RET_REGS, usize::MAX, false)?;
    // 正常去向的第一个 op（结果拷回的位置）
    let normal_first = match &invoke {
        Some(((d, _), _)) => Some(rw.ssa().block(*d).first_op()?),
        None => None,
    };
    let mut classes = Vec::with_capacity(args.len());
    for &v in args {
        classes.push(Class::parts(rw.ssa().value(v).ty(), xlen)?);
    }
    let locs = assign(cc, &classes, ARG_REGS, fixed, true)?;
    let mut e = Emit::<X>::new(rw, op);
    let parts = spread(&mut e, args, &classes, &locs)?;
    // 栈上的实参先存，再拷进参数寄存器（拷贝紧挨着调用）
    let mut sp = None;
    for &(x, c, l) in &parts {
        if matches!(l, ArgLoc::Stack(_)) {
            place(&mut e, x, c, l, &mut sp);
        }
    }
    let mut implicit_uses = Vec::with_capacity(parts.len());
    for &(x, c, l) in &parts {
        if !matches!(l, ArgLoc::Stack(_)) {
            implicit_uses.push(place(&mut e, x, c, l, &mut sp)?);
        }
    }
    let mut implicit_defs: Vec<AnyReg> = ret_locs
        .iter()
        .flatten()
        .map(|l| match *l {
            ArgLoc::F(n) => AnyReg::F(Fpr::f(n)),
            ArgLoc::X(n) | ArgLoc::FInX(n) => AnyReg::X(Gpr::x(n)),
            ArgLoc::Stack(_) => unreachable!("返回值不上栈"),
        })
        .collect();
    let call = match (target, invoke) {
        (target, Some(((dest, dest_args), (unwind, unwind_args)))) => {
            // a0 / a1 不是返回值时也作隐式写（排在返回值之后）：展开到落地块时那里是异常指针 / 选择子
            for n in [10, 11] {
                if !implicit_defs.contains(&AnyReg::X(Gpr::x(n))) {
                    implicit_defs.push(AnyReg::X(Gpr::x(n)));
                }
            }
            let (callee, rn) = match target {
                Ok(name) => (Symbol { name: name.into(), addend: 0 }, None),
                Err(f) => (Symbol::default(), Some(e.get(f)?)),
            };
            e.op(&riscv::Invoke { callee, rn, implicit_uses, implicit_defs, dest, dest_args, unwind, unwind_args })
        }
        (Ok(name), None) => e.op(&riscv::Call { target: Symbol { name: name.into(), addend: 0 }, implicit_uses, implicit_defs }),
        (Err(f), None) => {
            let rs1 = e.get(f)?;
            e.op(&riscv::Jalr { rs1, rd: Gpr::RA, offset: Lo12::Imm(0), implicit_uses, implicit_defs, ..Default::default() })
        }
    };
    let mut e = match normal_first {
        Some(first) => Emit::<X>::new(e.rw, first),
        None => e,
    };
    // 结果：`ra`，然后依次是隐式写的返回值寄存器；拷回虚拟寄存器
    let mut vals = Vec::new();
    let mut i = 0;
    for (cs, ls) in rets.iter().zip(&ret_locs) {
        let mut phys = Vec::with_capacity(ls.len());
        for _ in ls {
            phys.push(e.rw.ssa().op(call).result(1 + i));
            i += 1;
        }
        if cs.len() == 1 && ls.len() == 2 {
            let lo = e.mv_to(phys[0], Gpr::default());
            let hi = e.mv_to(phys[1], Gpr::default());
            vals.push(pair_to_f64(&mut e, lo, hi));
            continue;
        }
        for ((&p, &c), &l) in phys.iter().zip(cs).zip(ls) {
            vals.push(match (c, l) {
                (Class::H, ArgLoc::F(_)) => {
                    let x = e.v(&riscv::FmvXW { rs1: p, ..Default::default() });
                    e.sext(x, 16)
                }
                (Class::X(_) | Class::H, _) => e.mv_to(p, Gpr::default()),
                (Class::F32, ArgLoc::FInX(_)) => e.v(&riscv::FmvWX { rs1: p, ..Default::default() }),
                (Class::F64, ArgLoc::FInX(_)) => e.v(&riscv::FmvDX { rs1: p, ..Default::default() }),
                (Class::F32, _) => e.fmv_to(p, Fpr::default(), false),
                (Class::F64, _) => e.fmv_to(p, Fpr::default(), true),
            });
        }
    }
    Some((vals, call))
}

/// llvm.invoke：`riscv.invoke`（同 [`Call`] 的标量 / 两倍宽 / 寄存器里放得下的聚合结果；结果降级的不认）。落地块里的
/// `llvm.landingpad` 一并转换：异常指针 / 选择子是 invoke 的隐式写 a0 / a1
struct Invoke<X> {
    cc: Conv<X>,
}

impl<'a, X: RvXlen> Rule<'a> for Invoke<X> {
    type Root = llvm::InvokeOp;

    fn rewrite(&self, r: &llvm::InvokeOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if !r.op_bundle_operands.is_empty() || r.result.len() > 1 {
            return false;
        }
        let xlen = X::BITS;
        let res_leaves = r.result.first().and_then(|t| agg::leaves_of(t, xlen));
        if r.result.first().and_then(|t| Ty::of_xlen(t, xlen)).is_some_and(|t| is_aggregate(&t) && !abi::ret_fits(self.cc, &t)) {
            return false;
        }
        // 结果：一个标量（两倍 XLEN 宽的整数两部分），或聚合的各叶子
        let rets: Vec<Vec<Class>> = match (r.result.first(), &res_leaves) {
            (None, _) => Vec::new(),
            (Some(_), Some(leaves)) => match leaves.iter().map(|(_, t, _)| abi::ty_parts(t, xlen)).collect() {
                Some(cs) => cs,
                None => return false,
            },
            (Some(t), None) => match Class::parts(t, xlen) {
                Some(cs) => alloc::vec![cs],
                None => return false,
            },
        };
        let is_wide = r.result.first().is_some_and(|t| wide(t, xlen).is_some());
        let (target, args): (Result<String, ValueId>, &[ValueId]) = match &r.callee {
            Some(Attribute::SymbolRef(path)) => match path.last() {
                Some(name) => (Ok(symbol_name(name)), &r.callee_operands),
                None => return false,
            },
            Some(_) => return false,
            None => match r.callee_operands.split_first() {
                Some((&f, rest)) => (Err(f), rest),
                None => return false,
            },
        };
        let fixed = match &r.var_callee_type {
            None => usize::MAX,
            Some(Attribute::Type(mlircontext::Type::Extended(t))) => match var_fixed(t.body.as_deref().unwrap_or("")) {
                Some(n) => n,
                None => return false,
            },
            Some(_) => return false,
        };
        // 聚合实参不认（invoke 里少见）
        if args.iter().any(|&v| agg::leaves_of(rw.ssa().value(v).ty(), xlen).is_some()) {
            return false;
        }
        // 落地块里的 `llvm.landingpad`（前面可能有重算的常量）；标记要的信息先取好，之后就改 IR 了
        let Some(lp) = rw.ssa().block(r.unwind_dest).ops().find(|&o| rw.ssa().op(o).is::<llvm::LandingpadOp>()) else { return false };
        let Some(pad) = pad_marker(rw, lp) else { return false };
        let get = |rw: &mut Rewriter<'_, '_>, vs: &[ValueId]| -> Option<Vec<ValueId>> {
            let mut e = Emit::<X>::new(rw, op);
            vs.iter().map(|&v| e.get(v)).collect()
        };
        let (Some(dest_args), Some(unwind_args)) = (get(rw, &r.normal_dest_operands), get(rw, &r.unwind_dest_operands)) else { return false };
        let Some(normal_first) = rw.ssa().block(r.normal_dest).first_op() else { return false };
        let edges = ((r.normal_dest, dest_args), (r.unwind_dest, unwind_args));
        let Some((vals, inv)) = call_op(rw, op, self.cc, target, args, fixed, &rets, Some(edges)) else { return false };
        let res = |rw: &Rewriter<'_, '_>, n: u8| {
            let ssa = rw.ssa();
            ssa.op(inv).results().iter().copied().find(|&v| Gpr::try_from(ssa.value(v).ty()).is_ok_and(|g| g.num == Some(n))).expect("隐式写含 a0 / a1")
        };
        let (ptr, sel) = (res(rw, 10), res(rw, 11));
        if rets.is_empty() {
            rw.erase(op);
        } else if let Some(leaves) = res_leaves {
            // 按各叶子的部分数分组，在正常去向的开头（结果拷回之后）拼回聚合值
            let mut parts = Vec::with_capacity(rets.len());
            let mut at = 0;
            for cs in &rets {
                parts.push(vals[at..at + cs.len()].to_vec());
                at += cs.len();
            }
            let ty = rw.ssa().value(rw.ssa().op(op).result(0)).ty().clone().into_static();
            let Some(v) = agg::assemble(rw, normal_first, &ty, &leaves, &parts) else { return false };
            rw.replace(op, &[v]);
        } else if is_wide {
            Cast::replace_many(rw, op, &vals);
        } else {
            Cast::replace(rw, op, &[vals[0]]);
        }
        landing_pad::<X>(rw, lp, &pad, ptr, sel);
        true
    }
}

/// llvm.landingpad（`lp`）：`riscv.landing_pad` 标记落地点；异常指针 / 选择子（`ptr` / `sel`，invoke 的隐式写 a0 / a1）
/// 拷回虚拟寄存器。结果的 `extractvalue` 换成对应字段，其余使用者（`resume` 等）经转换取回两个字段
fn landing_pad<X: RvXlen>(rw: &mut Rewriter<'_, '_>, lp: OpId, pad: &riscv::LandingPad, ptr: ValueId, sel: ValueId) {
    let mut e = Emit::<X>::new(rw, lp);
    e.op(pad);
    let parts = [e.mv_to(ptr, Gpr::default()), e.mv_to(sel, Gpr::default())];
    let res = e.rw.ssa().op(lp).result(0);
    let users: Vec<OpId> = e.rw.ssa().value(res).uses().iter().map(|u| u.op).collect();
    for u in users {
        let Some(x) = e.rw.ssa().op(u).get::<llvm::ExtractValueOp>() else { continue };
        let Some(i) = x.position.dense_values().and_then(|p| p.first().copied()) else { continue };
        let Some(&p) = parts.get(i as usize) else { continue };
        Cast::replace(e.rw, u, &[p]);
    }
    Cast::replace_many(e.rw, lp, &parts);
}

/// 落地块 `lp` 的标记：所在 `llvm.func` 的 personality、是否捕获一切；没有 personality 时为 `None`
fn pad_marker(rw: &Rewriter<'_, '_>, lp: OpId) -> Option<riscv::LandingPad> {
    let ssa = rw.ssa();
    let r = ssa.op(lp).get::<llvm::LandingpadOp>()?;
    let f = ssa.op(lp).ancestors().find_map(|o| ssa.op(o).get::<llvm::LLVMFuncOp>())?;
    let Some(Attribute::SymbolRef(path)) = &f.personality else { return None };
    Some(riscv::LandingPad { personality: String::from(&**path.last()?), catch_all: !r.operand.is_empty() })
}

/// llvm.resume：`call _Unwind_Resume(异常指针)`，不返回（`ebreak` 结束本块）。异常指针是落地块的第 0 个字段
struct Resume<X> {
    _x: core::marker::PhantomData<fn() -> X>,
}

/// 结构体 `v` 的第 0 个字段（转换后的值）
fn field0<X: RvXlen>(rw: &mut Rewriter<'_, '_>, op: OpId, mut v: ValueId) -> Option<ValueId> {
    for _ in 0..8 {
        if let Some(c) = rw.ssa().value(v).defining::<mlirformat::dialects::builtin::UnrealizedConversionCast>()
            && let [p, _] = c.inputs[..]
        {
            return Some(p);
        }
        let iv = rw.ssa().value(v).defining::<llvm::InsertValueOp>()?;
        if iv.position.dense_values().and_then(|p| p.first().copied()) == Some(0) {
            return Emit::<X>::new(rw, op).get(iv.value);
        }
        v = iv.container;
    }
    None
}

impl<'a, X: RvXlen> Rule<'a> for Resume<X> {
    type Root = llvm::ResumeOp;

    fn rewrite(&self, r: &llvm::ResumeOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(ptr) = field0::<X>(rw, op, r.value) else { return false };
        // 异常指针已在虚拟寄存器里：拷到 a0 作唯一的实参
        let mut e = Emit::<X>::new(rw, op);
        let a0 = e.mv_to(ptr, Gpr::x(10));
        e.op(&riscv::Call { target: Symbol { name: "_Unwind_Resume".into(), addend: 0 }, implicit_uses: alloc::vec![a0], implicit_defs: Vec::new() });
        e.rw.create(&riscv::Ebreak::default(), op);
        e.rw.erase(op);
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

/// 登记本文件的规则（调用约定 `cc`）
pub(super) fn register<X: RvXlen>(t: &mut RuleTable, cc: Conv<X>) {
    // llvm.br / cond_br / switch：公共的 Select（`isel.rs`）
    crate::behaviors::register_ctrl(t, super::isel::RiscvTarget::<X>::new(cc.float));
    t.add(Return { cc }).add(Call { cc }).add(Invoke { cc }).add(Resume::<X> { _x: core::marker::PhantomData }).add(Unreachable).add(Trap).add(VaEnd).add(VaCopy::<X> { _x: core::marker::PhantomData }).add(VaArg::<X> { _x: core::marker::PhantomData });
}
