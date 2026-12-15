//! 一个函数在 regalloc2 眼里的样子（[`Prog`] 实现 [`Function`]）：按块的次序给 op 编号，再加两种伪指令——
//! 入口块最前面一条定义入口参数（固定在各自的寄存器上），带参数的块最前面一条"用"一下各参数（约束任意），
//! 从它分到的位置得知参数落在哪。
//!
//! 寄存器类型的值是 vreg（不可分配的寄存器的值除外）：物理寄存器的值在定义与每次使用处都固定在那个寄存器，
//! 虚拟的由分配器挑；读改写 op 的结果复用绑定的 operand；调用破坏可分配的调用者保存寄存器（它自己固定定义的除外）。
//! 跳转传给后继的实参（行为"分支"）不当 operand，走 regalloc2 的块参数。

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{BlockId, OpId, RegionId, ValueId};
use mlirformat::SsaCfg;
use regalloc2::{Block, Function, Inst, InstRange, Operand, OperandConstraint, OperandKind, OperandPos, PReg, PRegSet, RegClass, VReg};

use super::regalloc::{Isa, RegFile};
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
    /// 同一个值又作了第几个 operand：（operand 下标, 头一次出现的 operand 下标）。只交给 regalloc2 一次
    /// （同一 vreg 在一条指令里有两个固定约束时 regalloc2 会分配失败）
    dups: Vec<(usize, usize)>,
    ret: bool,
    branch: bool,
    clobbers: PRegSet,
}

/// 各寄存器类（按 `RegClass as usize` 排）
const CLASSES: [RegClass; 3] = [RegClass::Int, RegClass::Float, RegClass::Vector];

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

/// 直接定义进约定寄存器的值（同 LLVM 寄存器合并对调用实参 / 返回值拷贝的效果）：`r = copy s`，`r` 在可分配的
/// 物理寄存器 `R`、`s` 是虚拟寄存器、同类同种，`s` 在本块定义且只被这次拷贝用，定义与拷贝之间没有调用、没有 op 读写 `R`：
/// `s` 的定义固定写 `R`，拷贝就成了 `R ← R`（分配后删掉）。否则 regalloc2 不知道拷贝的去向，实参常常分得交错成环
/// （`x0 ← x2, x2 ← x1, x1 ← x3`）。定义读改写（tied）的不动
/// 沿边传给块参数的值，块参数唯一的用处是拷进固定寄存器（如循环里累加值传给调用的参数寄存器）时，传过去的值也提示定义在那个寄存器
/// （[`def_hints`]）；验证完再打开
const EDGE_ARG_HINT: bool = true;
/// 入口块把参数（定死寄存器）拷进虚拟寄存器时，参数的其余用处改用拷贝（`Func::unify_entry_args`），拷贝提示定义在参数的寄存器，
/// 分配后成了同寄存器拷贝被删；验证完再打开
pub(super) const ENTRY_ARG_UNIFY: bool = false;
/// 拷进固定寄存器的值在唯一前驱链上的块里定义时也提示（[`def_hints`]，链上没人碰那个寄存器）；验证完再打开
const CHAIN_HINT: bool = false;

fn def_hints<I: Isa>(ssa: &SsaCfg<'_>, region: RegionId, isa: &I, regs: &RegFile, branches: &BranchTable, entry_hints: &BTreeSet<ValueId>) -> BTreeMap<ValueId, PReg> {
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
            // 定义到拷贝之间的 op：同一块里，或（[`CHAIN_HINT`]）沿唯一前驱链往上找到定义所在的块
            let path: Vec<OpId> = if let Some(j) = ops[..i].iter().position(|&x| x == d) {
                ops[j + 1..i].to_vec()
            } else if CHAIN_HINT {
                let mut path: Vec<OpId> = ops[..i].to_vec();
                let mut cur = b;
                let mut found = false;
                for _ in 0..4 {
                    let [u] = ssa.block(cur).preds()[..] else { break };
                    let Some(pb) = ssa.op(u.op).parent_block() else { break };
                    if pb == b {
                        break;
                    }
                    let pops: Vec<OpId> = ssa.block(pb).ops().collect();
                    if let Some(j) = pops.iter().position(|&x| x == d) {
                        path.extend(pops[j + 1..].iter().copied());
                        found = true;
                        break;
                    }
                    path.extend(pops);
                    cur = pb;
                }
                if !found {
                    continue;
                }
                path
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
    if ENTRY_ARG_UNIFY {
        for &b in ssa.region(region).blocks().first() {
            for c in ssa.block(b).ops() {
                let Some(s) = roles.copy_src(ssa, c) else { continue };
                let [r] = ssa.op(c).results() else { continue };
                let (st, rt) = (ssa.value(s).ty(), ssa.value(*r).ty());
                let (Some((cs, Some(n))), Some((cr, None))) = (isa.reg_of(st), isa.reg_of(rt)) else { continue };
                if cs != cr || !regs.allocatable(cs, n) || !super::machine::same_kind(st, rt) || hints.contains_key(r) || ssa.value(s).uses().len() != 1 || !entry_hints.contains(r) {
                    continue;
                }
                hints.insert(*r, PReg::new(usize::from(n), cs));
            }
        }
    }
    if EDGE_ARG_HINT {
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
    }
    hints
}

/// 交给 regalloc2 的函数
pub(super) struct Prog {
    insts: Vec<InstInfo>,
    blocks: Vec<BlockInfo>,
    /// vreg 编号 → 值
    values: Vec<ValueId>,
    vregs: BTreeMap<ValueId, VReg>,
    /// 原来是虚拟寄存器的结果
    virtual_defs: Vec<ValueId>,
    /// 各寄存器类的溢出槽单元数（见 [`Isa::slot_units`]）
    units: [usize; 3],
}

impl Prog {
    pub(super) fn new<I: Isa>(ssa: &SsaCfg<'_>, region: RegionId, isa: &I, regs: &RegFile, branches: &BranchTable, entry_hints: &BTreeSet<ValueId>) -> Result<Self, String> {
        let roles = isa.roles();
        let ids = rpo_order(ssa, ssa.region(region).blocks());
        let index: BTreeMap<BlockId, usize> = ids.iter().enumerate().map(|(k, &b)| (b, k)).collect();
        let units = CLASSES.map(|c| isa.slot_units(c));
        let hints = def_hints(ssa, region, isa, regs, branches, entry_hints);
        let mut p = Prog { insts: Vec::new(), blocks: Vec::new(), values: Vec::new(), vregs: BTreeMap::new(), virtual_defs: Vec::new(), units };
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
                // 读改写：（第几个结果，交给 regalloc2 的第几个 operand）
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

    fn spillslot_size(&self, regclass: RegClass) -> usize {
        self.units[regclass as usize]
    }
}
