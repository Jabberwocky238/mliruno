//! 一个函数在 unoalloc 眼里的样子（[`Prog`] 实现 [`Function`]）：按块的次序给 op 编号，再加两种伪指令——
//! 入口块最前面一条定义入口参数（固定在各自的寄存器上），带参数的块最前面一条"用"一下各参数（约束任意），
//! 从它分到的位置得知参数落在哪。
//!
//! 寄存器类型的值是 vreg（不可分配的寄存器的值除外）：物理寄存器的值在定义与每次使用处都固定在那个寄存器，
//! 虚拟的由分配器挑；读改写 op 的结果复用绑定的 operand；调用破坏可分配的调用者保存寄存器（它自己固定定义的除外）。
//! 跳转传给后继的实参（行为"分支"）不当 operand，走 unoalloc 的块参数。

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{BlockId, OpId, RegionId, ValueId};
use mlirformat::SsaCfg;
use unoalloc::{Block, Function, Inst, InstRange, Operand, OperandConstraint, OperandKind, OperandPos, PReg, PRegSet, RegClass, VReg};

use moremath::DomTree;

use super::block_freq::BlockFreq;
use super::machine::Roles;
use super::regalloc::{Isa, RegFile, TupleOp};
use crate::BranchTable;

/// 指令的一个 operand 对应 IR 里的什么
#[derive(Clone, Copy, Debug)]
pub(super) enum Slot {
    /// 入口伪指令定义的入口参数
    Arg(ValueId, VReg),
    /// 块头伪指令"用"的块参数
    Param(VReg),
    /// 真指令的第几个 operand
    Use(usize, VReg),
    /// 真指令的第几个结果
    Def(usize, VReg),
}

/// 一条指令
struct InstInfo {
    /// `None` 为伪指令
    op: Option<OpId>,
    operands: Vec<Operand>,
    slots: Vec<Slot>,
    /// 同一个值又作了第几个 operand：（operand 下标, 头一次出现的 operand 下标）。只交给 unoalloc 一次
    /// （同一 vreg 在一条指令里有两个固定约束时 unoalloc 会分配失败）
    dups: Vec<(usize, usize)>,
    ret: bool,
    branch: bool,
    clobbers: PRegSet,
}

/// 一个块
struct BlockInfo {
    id: BlockId,
    range: InstRange,
    succs: Vec<Block>,
    preds: Vec<Block>,
    params: Vec<VReg>,
    /// 传给各后继的实参
    args: Vec<Vec<VReg>>,
}

/// 块按逆后序编号（入口块第一个）：Fastalloc 按编号倒着处理块，在定义处才写溢出槽，要求用到值的块编号在定义它的块之后
/// （布局次序做不到：后端常把循环体放在条件块之前）。入口到不了的块放在最后（分配前已删掉）
fn rpo_order(ssa: &SsaCfg<'_>, blocks: &[BlockId]) -> Vec<BlockId> {
    let succs = |b: BlockId| -> Vec<BlockId> { ssa.block(b).ops().last().map(|t| ssa.op(t).successors().to_vec()).unwrap_or_default() };
    let Some(&entry) = blocks.first() else { return Vec::new() };
    let mut seen: BTreeSet<BlockId> = BTreeSet::new();
    let mut post = Vec::with_capacity(blocks.len());
    // （块，它的后继，下一个要看的后继）
    let mut stack = vec![(entry, succs(entry), 0usize)];
    seen.insert(entry);
    while let Some((b, ss, k)) = stack.last_mut() {
        if let Some(&s) = ss.get(*k) {
            *k += 1;
            if seen.insert(s) {
                let next = succs(s);
                stack.push((s, next, 0));
            }
        } else {
            post.push(*b);
            stack.pop();
        }
    }
    post.reverse();
    post.extend(blocks.iter().filter(|b| !seen.contains(b)));
    post
}


fn def_hints<I: Isa>(ssa: &SsaCfg<'_>, region: RegionId, isa: &I, regs: &RegFile, branches: &BranchTable) -> BTreeMap<ValueId, PReg> {
    let roles = isa.roles();
    let mut hints = BTreeMap::new();
    for &b in ssa.region(region).blocks() {
        let ops: Vec<OpId> = ssa.block(b).ops().collect();
        for (i, &c) in ops.iter().enumerate() {
            let Some(s) = roles.copy_src(ssa, c) else { continue };
            let [r] = ssa.op(c).results() else { continue };
            let (st, rt) = (ssa.value(s).ty(), ssa.value(*r).ty());
            let (Some((cs, None)), Some((cr, Some(n)))) = (isa.reg_of(st), isa.reg_of(rt)) else { continue };
            if cs != cr || !regs.allocatable(cr, n) || !super::machine::same_kind(st, rt) || ssa.value(s).uses().len() != 1 || hints.contains_key(&s) {
                continue;
            }
            let Some(d) = ssa.value(s).defining_op() else { continue };
            // 定义到拷贝之间的 op：同一块里
            let path: Vec<OpId> = if let Some(j) = ops[..i].iter().position(|&x| x == d) {
                ops[j + 1..i].to_vec()
            } else {
                continue;
            };
            if !roles.tied_defs(ssa, d).is_empty() || roles.is_call(ssa, d) {
                continue;
            }
            let touches = |x: OpId| {
                roles.is_call(ssa, x) || ssa.op(x).operands().iter().chain(ssa.op(x).results()).any(|&v| isa.reg_of(ssa.value(v).ty()) == Some((cr, Some(n))))
            };
            if path.iter().any(|&x| touches(x)) {
                continue;
            }
            hints.insert(s, PReg::new(usize::from(n), cr));
        }
    }
    // 只看回边（逆后序里往回跳的边）：循环里每圈都过的拷贝才值得把值固定在那个寄存器里
    let order = rpo_order(ssa, ssa.region(region).blocks());
    let pos: BTreeMap<BlockId, usize> = order.iter().enumerate().map(|(k, &x)| (x, k)).collect();
    for &b in ssa.region(region).blocks() {
        let ops: Vec<OpId> = ssa.block(b).ops().collect();
        let Some(&t) = ops.last() else { continue };
        for (k, &to) in ssa.op(t).successors().iter().enumerate() {
            let Some(args) = branches.operands(ssa, t, k) else { continue };
            if !pos.get(&to).zip(pos.get(&b)).is_some_and(|(a, c)| a <= c) {
                continue;
            }
            for (i, &v) in args.iter().enumerate() {
                let Some(&p) = ssa.block(to).args().get(i) else { continue };
                // 值只用作块实参（别处用到它，固定在那个寄存器会在别的路径上多出搬运）
                if !ssa.value(v).uses().iter().all(|w| !ssa.op(w.op).successors().is_empty()) {
                    continue;
                }
                // 块参数唯一的用处：拷进固定寄存器
                let [u] = ssa.value(p).uses()[..] else { continue };
                let [r] = ssa.op(u.op).results() else { continue };
                if roles.copy_src(ssa, u.op) != Some(p) || hints.contains_key(&v) {
                    continue;
                }
                let (vt, rt) = (ssa.value(v).ty(), ssa.value(*r).ty());
                let (Some((cv, None)), Some((cr, Some(n)))) = (isa.reg_of(vt), isa.reg_of(rt)) else { continue };
                if cv != cr || !regs.allocatable(cr, n) || !super::machine::same_kind(vt, rt) {
                    continue;
                }
                let touches = |x: OpId| {
                    roles.is_call(ssa, x) || ssa.op(x).operands().iter().chain(ssa.op(x).results()).any(|&w| isa.reg_of(ssa.value(w).ty()) == Some((cr, Some(n))))
                };
                // 拷贝在去向块里，它之前没人碰那个寄存器
                let to_ops: Vec<OpId> = ssa.block(to).ops().collect();
                let Some(at) = to_ops.iter().position(|&x| x == u.op) else { continue };
                if to_ops[..at].iter().any(|&x| touches(x)) {
                    continue;
                }
                // 传过去的值在本块定义（或本块是拆边放的、在唯一前驱里定义），定义到本块末尾之间没人碰那个寄存器
                let Some(d) = ssa.value(v).defining_op() else { continue };
                if !roles.tied_defs(ssa, d).is_empty() || roles.is_call(ssa, d) {
                    continue;
                }
                let path: Vec<OpId> = if let Some(j) = ops.iter().position(|&x| x == d) {
                    ops[j + 1..].to_vec()
                } else {
                    let [pu] = ssa.block(b).preds()[..] else { continue };
                    let Some(pb) = ssa.op(pu.op).parent_block() else { continue };
                    let pops: Vec<OpId> = ssa.block(pb).ops().collect();
                    let Some(j) = pops.iter().position(|&x| x == d) else { continue };
                    pops[j + 1..].iter().chain(&ops).copied().collect()
                };
                if path.iter().any(|&x| touches(x)) {
                    continue;
                }
                hints.insert(v, PReg::new(usize::from(n), cr));
            }
        }
    }
    hints
}

/// 与固定寄存器互相拷贝的值最好就放在那个寄存器里，拷贝两端相同就删了（同 LLVM 的 copy hint）：入口实参与调用结果的
/// 拷贝（`v ← x0`）、调用实参与返回值的拷贝（`x0 ← v`）。一个值与几个寄存器有拷贝时取次数最多的，一样多取先出现的。
/// 与 [`def_hints`] 不同，这只是提示：值跨调用活着、或那个寄存器占着时，分配器照常选别的
/// `weight(b)`：块 `b` 里一次拷贝的票数（缺省各 1；试验开关 `MLIRUNO_EXP_HINTFREQ` 时为块频率 × 4^循环层数，环里的拷贝说了算）
fn copy_hints<I: Isa>(ssa: &SsaCfg<'_>, region: RegionId, isa: &I, regs: &RegFile, weight: &dyn Fn(BlockId) -> f32) -> BTreeMap<ValueId, PReg> {
    let roles = isa.roles();
    let mut votes: BTreeMap<ValueId, Vec<(PReg, f32)>> = BTreeMap::new();
    for &b in ssa.region(region).blocks() {
        let w = weight(b);
        for c in ssa.block(b).ops() {
            let Some(s) = roles.copy_src(ssa, c) else { continue };
            let [r] = ssa.op(c).results() else { continue };
            let (st, rt) = (ssa.value(s).ty(), ssa.value(*r).ty());
            let (v, class, n) = match (isa.reg_of(st), isa.reg_of(rt)) {
                (Some((a, Some(n))), Some((b, None))) if a == b => (*r, a, n),
                (Some((a, None)), Some((b, Some(n)))) if a == b => (s, a, n),
                _ => continue,
            };
            if !regs.allocatable(class, n) || !super::machine::same_kind(st, rt) {
                continue;
            }
            let pr = PReg::new(usize::from(n), class);
            let list = votes.entry(v).or_default();
            match list.iter_mut().find(|x| x.0 == pr) {
                Some(x) => x.1 += w,
                None => list.push((pr, w)),
            }
        }
    }
    votes.into_iter().filter_map(|(v, l)| Some((v, l.into_iter().reduce(|a, b| if b.1 > a.1 { b } else { a })?.0))).collect()
}

/// 交给 unoalloc 的函数
pub(super) struct Prog {
    insts: Vec<InstInfo>,
    blocks: Vec<BlockInfo>,
    /// vreg 编号 → 值
    values: Vec<ValueId>,
    vregs: BTreeMap<ValueId, VReg>,
    /// 各 vreg 最好放的寄存器（[`copy_hints`]）
    prefer: Vec<Option<PReg>>,
    /// 各 vreg 是不是可重算的值（试验开关 `MLIRUNO_EXP_REMAT`，见 [`super::regalloc::Func::remat_chain`]）
    cheap: Vec<bool>,
    /// 原来是虚拟寄存器的结果
    virtual_defs: Vec<ValueId>,
    /// 各块的相对频率（[`Prog::block_freqs`]），给活跃区间加权
    freq: Vec<f32>,
}

impl Prog {
    /// `cheap`：可重算的值（[`Function::remat_cheap`]）；`hint_freq`：拷贝提示按块频率加权（[`copy_hints`]）
    pub(super) fn new<I: Isa>(ssa: &SsaCfg<'_>, region: RegionId, isa: &I, regs: &RegFile, branches: &BranchTable, cheap: &BTreeSet<ValueId>, hint_freq: bool) -> Result<Self, String> {
        let roles = isa.roles();
        let ids = rpo_order(ssa, ssa.region(region).blocks());
        let index: BTreeMap<BlockId, usize> = ids.iter().enumerate().map(|(k, &b)| (b, k)).collect();
        let hints = def_hints(ssa, region, isa, regs, branches);
        let mut p = Prog { insts: Vec::new(), blocks: Vec::new(), values: Vec::new(), vregs: BTreeMap::new(), prefer: Vec::new(), cheap: Vec::new(), virtual_defs: Vec::new(), freq: Vec::new() };
        for (bi, &b) in ids.iter().enumerate() {
            let start = p.insts.len();
            let mut params = Vec::new();
            if bi == 0 {
                let mut ins = InstInfo { op: None, operands: Vec::new(), slots: Vec::new(), dups: Vec::new(), ret: false, branch: false, clobbers: PRegSet::empty() };
                for &a in ssa.block(b).args() {
                    match p.track(ssa, isa, regs, a) {
                        Some((vr, Some(pr))) => {
                            ins.operands.push(Operand::reg_fixed_def(vr, pr));
                            ins.slots.push(Slot::Arg(a, vr));
                        }
                        Some((_, None)) => return Err(String::from("入口块参数不在物理寄存器里")),
                        None => {}
                    }
                }
                p.insts.push(ins);
            } else if !ssa.block(b).args().is_empty() {
                let mut ins = InstInfo { op: None, operands: Vec::new(), slots: Vec::new(), dups: Vec::new(), ret: false, branch: false, clobbers: PRegSet::empty() };
                for &a in ssa.block(b).args() {
                    let Some((vr, None)) = p.track(ssa, isa, regs, a) else {
                        return Err(format!("块参数 {a:?} 不是虚拟寄存器值"));
                    };
                    params.push(vr);
                    ins.operands.push(Operand::any_use(vr));
                    ins.slots.push(Slot::Param(vr));
                }
                p.insts.push(ins);
            }
            let ops: Vec<OpId> = ssa.block(b).ops().collect();
            let Some(&last) = ops.last() else { return Err(format!("块 {bi} 是空的")) };
            let mut succs = Vec::new();
            let mut args = Vec::new();
            for o in ops {
                let r = ssa.op(o);
                // 传给后继的实参走块参数，不当 operand
                let mut passed: Vec<ValueId> = Vec::new();
                if o == last {
                    for (i, &s) in r.successors().iter().enumerate() {
                        succs.push(Block::new(index[&s]));
                        let a = match branches.operands(ssa, o, i) {
                            Some(a) => a,
                            None if ssa.block(s).args().is_empty() => Vec::new(),
                            None => return Err(format!("`{}` 给后继传参的方式不认识", r.name())),
                        };
                        let mut vs = Vec::with_capacity(a.len());
                        for &v in &a {
                            vs.push(p.track(ssa, isa, regs, v).ok_or_else(|| format!("传给后继的 {v:?} 不是可分配的寄存器值"))?.0);
                        }
                        passed.extend(a);
                        args.push(vs);
                    }
                }
                let mut ins = InstInfo { op: Some(o), operands: Vec::new(), slots: Vec::new(), dups: Vec::new(), ret: false, branch: false, clobbers: PRegSet::empty() };
                let mut at_operand: BTreeMap<usize, usize> = BTreeMap::new();
                let mut seen: Vec<(usize, ValueId)> = Vec::new();
                for (i, &v) in r.operands().iter().enumerate() {
                    if let Some(k) = passed.iter().position(|&x| x == v) {
                        passed.swap_remove(k);
                        continue;
                    }
                    if let Some(&(first, _)) = seen.iter().find(|x| x.1 == v) {
                        if let Some(&k) = at_operand.get(&first) {
                            at_operand.insert(i, k);
                            ins.dups.push((i, first));
                        }
                        continue;
                    }
                    seen.push((i, v));
                    let Some((vr, fixed)) = p.track(ssa, isa, regs, v) else { continue };
                    at_operand.insert(i, ins.operands.len());
                    ins.operands.push(match (fixed, isa.use_limit(ssa, o, i)) {
                        (Some(pr), _) => Operand::reg_fixed_use(vr, pr),
                        (None, Some(l)) => Operand::new(vr, OperandConstraint::Limit(l), OperandKind::Use, OperandPos::Early),
                        (None, None) => Operand::reg_use(vr),
                    });
                    ins.slots.push(Slot::Use(i, vr));
                }
                // 读改写：（第几个结果，交给 unoalloc 的第几个 operand）
                let tied: Vec<(usize, usize)> = roles.tied_defs(ssa, o).into_iter().filter_map(|(r, t)| at_operand.get(&t).map(|&k| (r, k))).collect();
                let mut fixed_defs = PRegSet::empty();
                for (i, &v) in r.results().iter().enumerate() {
                    let Some((vr, fixed)) = p.track(ssa, isa, regs, v) else { continue };
                    let reuse = tied.iter().find(|&&(r, _)| r == i).map(|&(_, k)| k);
                    ins.operands.push(match (fixed, reuse) {
                        (Some(pr), _) => {
                            fixed_defs.add(pr);
                            Operand::reg_fixed_def(vr, pr)
                        }
                        (None, Some(k)) => Operand::reg_reuse_def(vr, k),
                        // 组元组：结果早定义，分配后把输入拷进各单元时不会盖掉别的输入
                        (None, None) if isa.tuple_op(ssa, o) == Some(TupleOp::Make) => Operand::new(vr, OperandConstraint::Reg, OperandKind::Def, OperandPos::Early),
                        (None, None) if tied.is_empty() && let Some(&pr) = hints.get(&v) => Operand::reg_fixed_def(vr, pr),
                        (None, None) => Operand::reg_def(vr),
                    });
                    if fixed.is_none() {
                        p.virtual_defs.push(v);
                    }
                    ins.slots.push(Slot::Def(i, vr));
                }
                for n in isa.clobbers(ssa, o) {
                    ins.clobbers.add(PReg::new(usize::from(n), RegClass::Int));
                }
                if roles.is_call(ssa, o) {
                    let mut c = regs.clobbered_by_call();
                    for r in fixed_defs {
                        c.remove(r);
                    }
                    ins.clobbers = c;
                }
                if o == last {
                    ins.branch = !succs.is_empty();
                    ins.ret = succs.is_empty();
                }
                p.insts.push(ins);
            }
            let range = InstRange::new(Inst::new(start), Inst::new(p.insts.len()));
            p.blocks.push(BlockInfo { id: b, range, succs, preds: Vec::new(), params, args });
        }
        for bi in 0..p.blocks.len() {
            for (i, s) in p.blocks[bi].succs.clone().into_iter().enumerate() {
                let (given, want) = (p.blocks[bi].args[i].len(), p.blocks[s.index()].params.len());
                if given != want {
                    let last = ssa.block(ids[bi]).ops().last().map(|o| ssa.op(o).name()).unwrap_or("?");
                    return Err(format!("块 {bi} 末尾的 `{last}` 给第 {i} 个后继（块 {}）传了 {given} 个实参，它有 {want} 个块参数", s.index()));
                }
                p.blocks[s.index()].preds.push(Block::new(bi));
            }
        }
        p.freq = p.block_freqs(ssa, roles);
        let prefer = if hint_freq {
            // 块的循环层数：含它的自然循环（按头去重）个数
            let mut depth: BTreeMap<BlockId, u32> = BTreeMap::new();
            if let Some(cfg) = super::super::dialects::Cfg::new(ssa, region) {
                for l in super::super::dialects::loops(&cfg) {
                    let mut body: BTreeSet<usize> = BTreeSet::new();
                    for &t in &l.latches {
                        body.extend(l.latch_body(&cfg, t));
                    }
                    for k in body {
                        *depth.entry(cfg.blocks[k]).or_default() += 1;
                    }
                }
            }
            let freq = &p.freq;
            let weight = |b: BlockId| -> f32 {
                let f = index.get(&b).and_then(|&k| freq.get(k)).copied().unwrap_or(1.0);
                f * 4f32.powi(depth.get(&b).copied().unwrap_or(0).min(10) as i32)
            };
            copy_hints(ssa, region, isa, regs, &weight)
        } else {
            copy_hints(ssa, region, isa, regs, &|_| 1.0)
        };
        p.prefer = p.values.iter().map(|v| prefer.get(v).copied()).collect();
        p.cheap = p.values.iter().map(|v| cheap.contains(v)).collect();
        Ok(p)
    }

    /// 值 `v` 的 vreg 与固定的物理寄存器；不是寄存器、或在不可分配的寄存器里为 `None`
    fn track<I: Isa>(&mut self, ssa: &SsaCfg<'_>, isa: &I, regs: &RegFile, v: ValueId) -> Option<(VReg, Option<PReg>)> {
        let (class, num) = isa.reg_of(ssa.value(v).ty())?;
        if let Some(n) = num
            && !regs.allocatable(class, n)
        {
            return None;
        }
        let vr = *self.vregs.entry(v).or_insert_with(|| {
            self.values.push(v);
            VReg::new(self.values.len() - 1, class)
        });
        Some((vr, num.map(|n| PReg::new(usize::from(n), class))))
    }

    pub(super) fn num_blocks(&self) -> usize {
        self.blocks.len()
    }

    /// 各块的相对频率（[`BlockFreq`]）：分支权重取选指令挂在条件跳转上的 [`WEIGHTS`](crate::behaviors::WEIGHTS)
    fn block_freqs(&self, ssa: &SsaCfg<'_>, roles: &Roles) -> Vec<f32> {
        let ids: Vec<BlockId> = self.blocks.iter().map(|b| b.id).collect();
        let succs: Vec<Vec<usize>> = self.blocks.iter().map(|b| b.succs.iter().map(|s| s.index()).collect()).collect();
        if ids.is_empty() {
            return Vec::new();
        }
        let dom = DomTree::new(&succs[..], 0);
        let weights = |t: OpId, i: usize| -> Option<u64> {
            let w = ssa.op(t).attrs().iter().find(|a| &*a.name == crate::behaviors::WEIGHTS)?.value.as_ref()?.ints()?;
            w.get(i).map(|&x| x.max(0) as u64)
        };
        let bf = BlockFreq::new(ssa, roles, &ids, &succs, &dom, weights);
        (0..ids.len()).map(|k| bf.relative(k) as f32).collect()
    }

    /// 第 `bi` 块
    pub(super) fn block(&self, bi: usize) -> BlockId {
        self.blocks[bi].id
    }

    pub(super) fn preds(&self, bi: usize) -> &[Block] {
        &self.blocks[bi].preds
    }

    /// 块的逆后序（从入口块走得到的）
    pub(super) fn rpo(&self) -> Vec<usize> {
        let mut seen = vec![false; self.blocks.len()];
        let mut post = Vec::with_capacity(self.blocks.len());
        // （块，下一个要看的后继）
        let mut stack = vec![(0usize, 0usize)];
        seen[0] = true;
        while let Some(&mut (b, ref mut k)) = stack.last_mut() {
            if let Some(&s) = self.blocks[b].succs.get(*k) {
                *k += 1;
                if !seen[s.index()] {
                    seen[s.index()] = true;
                    stack.push((s.index(), 0));
                }
            } else {
                post.push(b);
                stack.pop();
            }
        }
        post.reverse();
        post
    }

    /// 指令对应的 op（伪指令为 `None`）
    pub(super) fn op_of(&self, i: Inst) -> Option<OpId> {
        self.insts[i.index()].op
    }

    pub(super) fn slots(&self, i: Inst) -> &[Slot] {
        &self.insts[i.index()].slots
    }

    /// 重复的 operand：（operand 下标, 头一次出现的 operand 下标），见 `InstInfo::dups`
    pub(super) fn dups(&self, i: Inst) -> &[(usize, usize)] {
        &self.insts[i.index()].dups
    }

    pub(super) fn clobbers(&self, i: Inst) -> PRegSet {
        self.insts[i.index()].clobbers
    }

    /// vreg 对应的值
    pub(super) fn value(&self, v: VReg) -> ValueId {
        self.values[v.vreg()]
    }

    /// 值对应的 vreg
    pub(super) fn vreg(&self, v: ValueId) -> Option<VReg> {
        self.vregs.get(&v).copied()
    }

    pub(super) fn virtual_defs(&self) -> &[ValueId] {
        &self.virtual_defs
    }
}

impl Function for Prog {
    fn num_insts(&self) -> usize {
        self.insts.len()
    }

    fn num_blocks(&self) -> usize {
        self.blocks.len()
    }

    fn entry_block(&self) -> Block {
        Block::new(0)
    }

    fn block_insns(&self, block: Block) -> InstRange {
        self.blocks[block.index()].range
    }

    fn block_succs(&self, block: Block) -> &[Block] {
        &self.blocks[block.index()].succs
    }

    fn block_preds(&self, block: Block) -> &[Block] {
        &self.blocks[block.index()].preds
    }

    fn block_params(&self, block: Block) -> &[VReg] {
        &self.blocks[block.index()].params
    }

    fn is_ret(&self, insn: Inst) -> bool {
        self.insts[insn.index()].ret
    }

    fn is_branch(&self, insn: Inst) -> bool {
        self.insts[insn.index()].branch
    }

    fn branch_blockparams(&self, block: Block, _insn: Inst, succ_idx: usize) -> &[VReg] {
        &self.blocks[block.index()].args[succ_idx]
    }

    fn inst_operands(&self, insn: Inst) -> &[Operand] {
        &self.insts[insn.index()].operands
    }

    fn inst_clobbers(&self, insn: Inst) -> PRegSet {
        self.insts[insn.index()].clobbers
    }

    fn num_vregs(&self) -> usize {
        self.values.len()
    }

    fn reg_hint(&self, vreg: VReg) -> Option<PReg> {
        self.prefer.get(vreg.vreg()).copied().flatten()
    }

    fn remat_cheap(&self, vreg: VReg) -> bool {
        self.cheap.get(vreg.vreg()).copied().unwrap_or(false)
    }

    fn block_freq(&self, block: Block) -> f32 {
        self.freq.get(block.index()).copied().unwrap_or(1.0)
    }
}
