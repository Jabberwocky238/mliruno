//! `PreRegAlloc`（`pre-regalloc`）：寄存器分配之前的机器层优化，各目标共用，由分配器的配置构造：
//! `PreRegAlloc::from(Aarch64RegAlloc::new())`。
//!
//! 只为少拷贝、少溢出：合并 / 换基址归纳变量，块参数与实参错开活跃区间，常量与地址在用处重算，实参拷贝排次序。
//! 都是保持语义的 SSA 改写，不碰栈帧（帧对象仍以入口的 sp 为基址），所以不跑它、或它之后再跑别的 pass，分配器都照样正确。

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::rc::Rc;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{BlockId, IdMap, IdSet, OpId, RegionId, ValueId};
use mlirformat::{At, Exec, Mapping, SsaCfg};
use unoalloc::RegClass;

use super::machine::{LiveBlocks, live_blocks};
use super::regalloc::{Config, Cursor, Cx, Isa, bodies, natural_loops, ops, sp_class, split_edges};
use super::simplify_regions::erase_unreachable_blocks;
use super::target_pass::{Step, TargetPass};
use crate::{BranchTable, PassCx};

/// 寄存器分配之前的机器层优化
pub type PreRegAlloc = TargetPass<PreRegAllocStep>;

/// [`PreRegAlloc`] 做的
pub struct PreRegAllocStep;

impl Step for PreRegAllocStep {
    const NAME: &str = "pre-regalloc";

    fn run(cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, op: OpId, target: &impl Config, _exec: &dyn Exec) -> Result<(), String> {
        let (isa, branches) = (&target.isa(), &BranchTable::machine());
        bodies(ssa, op).into_iter().try_for_each(|region| Pre { cx: Cx::new(ssa, cx.dialects()), isa, branches, region }.run())
    }
}

/// 判“调用之后”用的整函数事实（见 [`Pre::call_facts`]）
struct CallFacts {
    /// 含调用的块
    with_call: IdSet<BlockId>,
    /// 所在块里自己或后面还有调用的 op
    then_call: BTreeSet<OpId>,
    /// 含调用的循环里的块（[`Pre::call_loops`]）
    hot: BTreeSet<BlockId>,
}

/// 一个定义的“调用之后”（[`Pre::after_call`] 逐块问）。两张集合只看定义所在的块：同一块里接连的定义（提到一处的几千个
/// 常量）共用，不各走一遍
#[derive(Default)]
struct AfterCall {
    home: Option<BlockId>,
    /// 出了 `home` 就已经过调用：定义之后本块还有调用，或 `home` 在含调用的循环里（绕一圈回来经过调用）
    always: bool,
    /// 往回走过、路上没有调用的块（答案为否）
    clean: IdSet<BlockId>,
    /// 往回走到了调用的路上的块（答案为是）
    crossed: IdSet<BlockId>,
}

impl CallFacts {
    /// `a` 换成定义 `d`（在块 `home` 里）的“调用之后”
    fn after(&self, a: &mut AfterCall, d: OpId, home: Option<BlockId>) {
        if a.home != home {
            *a = AfterCall { home, ..AfterCall::default() };
        }
        a.always = self.then_call.contains(&d) || home.is_some_and(|h| self.hot.contains(&h));
    }
}

/// 不含调用的循环：（块，唯一进入前驱）
type QuietLoop = (BTreeSet<BlockId>, Option<BlockId>);

struct Pre<'s, 'a, 'i, I: Isa> {
    cx: Cx<'s, 'a>,
    isa: &'i I,
    branches: &'i BranchTable,
    region: RegionId,
}

impl<I: Isa> Pre<'_, '_, '_, I> {
    fn run(mut self) -> Result<(), String> {
        erase_unreachable_blocks(self.cx.ssa, &[self.region], &IdSet::default());
        self.uniform_args();
        for o in ops(self.ssa(), self.region) {
            if self.ssa().op(o).exists() {
                self.isa.narrow_ext_cmp(&mut self.cx, o);
            }
        }
        self.iv_merge();
        self.iv_rebase();
        self.sink_edge_args();
        self.unify_entry_args();
        self.isa.commute(&mut self.cx, self.region);
        // riscv 的 auipc 重算要在下沉、重算之前；分配器还会再做一次（不跑本 pass 时也要有），做过的再做不变
        self.isa.prepare(&mut self.cx, self.region);
        let entry = self.ssa().region(self.region).blocks()[0];
        let sp = self.ssa().block(entry).args().iter().copied().find(|&v| self.isa.reg_of(self.ssa().value(v).ty()) == sp_class(self.isa));
        // 重算不改控制流，环的划分两步共用
        let quiet = self.quiet_loops();
        if let Some(sp) = sp {
            self.remat_frame_addrs(sp, &quiet);
        }
        self.remat_offsets(sp, &quiet);
        self.remat();
        // 下面几步看边块，先拆边
        split_edges(&mut self.cx, self.isa, self.branches, self.region)?;
        self.sink_into_edges();
        self.remat_edge_consts();
        self.remat_fixed_copies();
        self.sink_call_arg_copies();
        Ok(())
    }

    fn ssa(&self) -> &SsaCfg<'_> {
        self.cx.ssa
    }

    /// 各块的进边：（前驱的终结符，后继下标），按前驱在函数里的次序
    fn in_edges(&self) -> BTreeMap<BlockId, Vec<(OpId, usize)>> {
        let mut edges: BTreeMap<BlockId, Vec<(OpId, usize)>> = BTreeMap::new();
        for t in self.ssa().region(self.region).blocks().iter().filter_map(|&b| self.ssa().block(b).last_op()) {
            for (k, &s) in self.ssa().op(t).successors().iter().enumerate() {
                edges.entry(s).or_default().push((t, k));
            }
        }
        edges
    }

    fn uniform_args(&mut self) {
        loop {
            let blocks = self.ssa().region(self.region).blocks().to_vec();
            let edges = self.in_edges();
            let mut changed = false;
            for &b in &blocks[1..] {
                let Some(ins) = edges.get(&b) else { continue };
                for i in (0..self.ssa().block(b).args().len()).rev() {
                    let a = self.ssa().block(b).args()[i];
                    let mut only = None;
                    let mut ok = true;
                    for &(t, k) in ins {
                        match self.branches.operands(self.ssa(), t, k).and_then(|xs| xs.get(i).copied()) {
                            Some(v) if v == a => {}
                            Some(v) if only.is_none_or(|o| o == v) => only = Some(v),
                            _ => {
                                ok = false;
                                break;
                            }
                        }
                    }
                    let Some(v) = only.filter(|_| ok) else { continue };
                    let ty = self.ssa().value(v).ty();
                    if ty != self.ssa().value(a).ty() || !self.isa.reg_of(ty).is_some_and(|(_, n)| n.is_none()) {
                        continue;
                    }
                    self.cx.ssa.value_mut(a).replace_all_uses(v);
                    self.drop_param(b, i, ins);
                    changed = true;
                }
            }
            if !changed {
                return;
            }
        }
    }

    /// 值 `v` 写成（根，常量）：沿"某值 + 立即数"（[`Isa::imm_offset`]）与后变址写回的基址（[`Isa::post_inc`]）往上找，
    /// 至多 4 层
    fn iv_root(&self, mut v: ValueId) -> (ValueId, i64) {
        let roles = self.isa.roles();
        let mut acc = 0i64;
        for _ in 0..4 {
            let Some(d) = self.ssa().value(v).defining_op() else { break };
            if let Some((base, k)) = self.isa.imm_offset(self.ssa(), d) {
                v = base;
                acc += k;
                continue;
            }
            let Some(inc) = self.isa.post_inc(self.ssa(), d) else { break };
            let Some(&(_, k)) = roles.tied_def(self.ssa(), d).iter().find(|&&(ri, _)| self.ssa().op(d).results().get(ri) == Some(&v)) else { break };
            let Some(&base) = self.ssa().op(d).operands().get(k) else { break };
            v = base;
            acc += inc;
        }
        (v, acc)
    }

    /// 同一归纳变量的两个块参数合成一个（同 LLVM IndVarSimplify / LSR 把同步长的归纳变量收成一个：kern quicksort 插入排序内环回边上 hole / cur 两个块参数
    /// 每圈 `add x9, x7, #0; add x7, x16, #0`，cg-r19 约 4.7M 条搬运，LLVM 是一个指针 + `stur [x, #8]`）：块参数 `a` 在每条进来的边上
    /// 都等于块参数 `b` 加同一个常量 `d`（两边的实参按 [`Self::iv_root`] 同根），`a` 的用处全能改以 `b` 为基址、偏移加 `d`
    /// （[`Isa::rebase`]）时就改，删掉 `a` 与各边上它的实参；实参没别人用、是"某值 + 立即数"的一并删。
    /// kern quicksort 的分区环：空位指针一直是读指针 - 8（每圈 `add x2, x1, #8`、回边 `mov x5, x2`，回边还因此拆出一个块），
    /// LLVM 是 `stur x16, [x12, #-8]`
    fn iv_merge(&mut self) {
        let blocks = self.ssa().region(self.region).blocks().to_vec();
        let edges = self.in_edges();
        for &h in &blocks[1..] {
            let Some(ins) = edges.get(&h) else { continue };
            let mut i = self.ssa().block(h).args().len();
            while i > 0 {
                i -= 1;
                let a = self.ssa().block(h).args()[i];
                if !self.isa.reg_of(self.ssa().value(a).ty()).is_some_and(|(_, n)| n.is_none()) {
                    continue;
                }
                let n = self.ssa().block(h).args().len();
                let found = (0..n).filter(|&j| j != i).find_map(|j| {
                    let b = self.ssa().block(h).args()[j];
                    if self.ssa().value(b).ty_id() != self.ssa().value(a).ty_id() {
                        return None;
                    }
                    let mut delta = None;
                    for &(t, k) in ins {
                        let xs = self.branches.operands(self.ssa(), t, k)?;
                        let (ra, ka) = self.iv_root(*xs.get(i)?);
                        let (rb, kb) = self.iv_root(*xs.get(j)?);
                        if ra != rb || delta.is_some_and(|d| d != ka - kb) {
                            return None;
                        }
                        delta = Some(ka - kb);
                    }
                    let d = delta?;
                    let uses: Vec<OpId> = self.ssa().value(a).uses().iter().map(|u| u.op).collect();
                    uses.iter().all(|&u| self.isa.rebase(&mut self.cx, u, a, b, d, false)).then_some((b, d, uses))
                });
                let Some((b, d, mut uses)) = found else { continue };
                uses.dedup();
                for u in uses {
                    let done = self.isa.rebase(&mut self.cx, u, a, b, d, true);
                    debug_assert!(done, "检查过能改");
                }
                for v in self.drop_param(h, i, ins) {
                    if let Some(o) = self.ssa().value(v).defining_op()
                        && !self.ssa().value(v).has_uses()
                        && self.ssa().op(o).results().len() == 1
                        && self.isa.imm_offset(self.ssa(), o).is_some()
                    {
                        self.cx.ssa.op_mut(o).erase();
                    }
                }
            }
        }
    }

    /// 每条进来的边都传同一个值（自己传给自己的不算）的块参数换成那个值，各边上的实参删掉（同 LLVM 的平凡 phi 化简）：
    /// 否则每条边上都要一次搬运。只换虚拟寄存器里、类型相同的值（物理寄存器的值不延长它的活跃范围）。SSA 里每条边都传的
    /// 值支配所有前驱，也就支配这个块
    /// 块参数 `p` 沿一条边换成 `v = p + off`（如循环里指针 `p - 4` 传回循环头）时，`p` 在 `v` 定义之后的用处若是（`p` + 立即数），
    /// 改成从 `v` 算（`p - 2` → `v + 2`），`p` 就死在 `v` 的定义处、能和 `v` 分到同一寄存器，回边上不用再拷贝（同 LLVM LSR 把同一归纳变量的
    /// 多个偏移收成一个）。`p` 在 `v` 定义之前的用处不动；之后的（同块里定义之后的，以及 `v` 的定义块严格支配、从环头出发不经定义块
    /// 走不到的块里的——那里 `p` 一定还是本圈的值）都能改才改：
    /// cg-r21 kern quicksort 插入排序环出口块 `str x3, [x7]` 用旧指针，回边每圈 `add x7, x9, #0`，2.34M 条搬运
    fn iv_rebase(&mut self) {
        let blocks = self.ssa().region(self.region).blocks().to_vec();
        let edges = self.in_edges();
        // 块下标、后继、支配树（改 v 定义块之外的用处要用）
        let index: BTreeMap<BlockId, usize> = blocks.iter().enumerate().map(|(k, &b)| (b, k)).collect();
        let sv: Vec<Vec<usize>> = blocks
            .iter()
            .map(|&b| self.ssa().block(b).ops().last().map(|t| self.ssa().op(t).successors().iter().filter_map(|s| index.get(s).copied()).collect()).unwrap_or_default())
            .collect();
        let dom = moremath::DomTree::new(&sv[..], 0);
        let sdom = |a: usize, b: usize| dom.strictly_dominates(a, b);
        for &h in &blocks[1..] {
            let Some(ins) = edges.get(&h) else { continue };
            for i in 0..self.ssa().block(h).args().len() {
                let p = self.ssa().block(h).args()[i];
                for &(t, k) in ins {
                    let Some(v) = self.branches.operands(self.ssa(), t, k).and_then(|xs| xs.get(i).copied()) else { continue };
                    let Some(d) = self.ssa().value(v).defining_op() else { continue };
                    let Some((base, off)) = self.isa.imm_offset(self.ssa(), d) else { continue };
                    let Some(b) = self.ssa().op(d).parent_block() else { continue };
                    if base != p || self.ssa().value(v).ty_id() != self.ssa().value(p).ty_id() {
                        continue;
                    }
                    let ops: Vec<OpId> = self.ssa().block(b).ops().collect();
                    let Some(at) = ops.iter().position(|&o| o == d) else { continue };
                    // 从 h 出发、不经 b 能走到的块：这些块里 p 可能已是新一圈的值、v 还是上一圈的
                    let outside = |ub: BlockId| -> bool {
                        let (Some(&bi), Some(&hi), Some(&ui)) = (index.get(&b), index.get(&h), index.get(&ub)) else { return false };
                        if !sdom(bi, ui) {
                            return false;
                        }
                        let mut seen = vec![false; sv.len()];
                        let mut work = vec![hi];
                        while let Some(x) = work.pop() {
                            if x == bi || seen[x] {
                                continue;
                            }
                            seen[x] = true;
                            if x == ui {
                                return false;
                            }
                            work.extend(sv[x].iter().copied());
                        }
                        true
                    };
                    let mut later = Vec::new();
                    let mut ok = true;
                    for u in self.ssa().value(p).uses() {
                        if u.op == d {
                            continue;
                        }
                        let same_ty = self.ssa().op(u.op).results().iter().all(|&r| self.ssa().value(r).ty_id() == self.ssa().value(p).ty_id());
                        match ops.iter().position(|&o| o == u.op) {
                            Some(j) if j < at => {}
                            Some(_) if same_ty => later.push(u.op),
                            None if same_ty && self.ssa().op(u.op).parent_block().is_some_and(outside) =>
                            {
                                later.push(u.op)
                            }
                            _ => {
                                ok = false;
                                break;
                            }
                        }
                    }
                    later.dedup();
                    if !ok || later.is_empty() || !later.iter().all(|&u| self.isa.rebase(&mut self.cx, u, p, v, -off, false)) {
                        continue;
                    }
                    for u in later {
                        let done = self.isa.rebase(&mut self.cx, u, p, v, -off, true);
                        debug_assert!(done, "检查过能改");
                    }
                    break;
                }
            }
        }
    }

    /// 分配前把只作跳转实参的简单定义（加减立即数、拷贝、常量）挪到终结符之前（同 LLVM MachineScheduler 的 CopyConstrain
    /// "local src" 情形：复制源的定义排到复制目的其余用处之后）。调度常把它放在对应块参数最后一次使用之前
    /// （如循环里 `p' = p + 8` 先算、`str [p]` 后用），两者活跃区间重叠，unoalloc 合并不了块参数与实参，回边上多一块拷贝。
    /// 挪到块参数最后一次使用之后，两者就能分到同一个寄存器（SSA 里挪后不改语义）
    fn sink_edge_args(&mut self) {
        let roles = self.isa.roles();
        for b in self.ssa().region(self.region).blocks().to_vec() {
            let ops: Vec<OpId> = self.ssa().block(b).ops().collect();
            let Some(&t) = ops.last() else { continue };
            let succs = self.ssa().op(t).successors().to_vec();
            for (k, &to) in succs.iter().enumerate() {
                let Some(args) = self.branches.operands(self.ssa(), t, k) else { continue };
                for (i, &v) in args.iter().enumerate() {
                    let Some(&p) = self.ssa().block(to).args().get(i) else { continue };
                    let Some(d) = self.ssa().value(v).defining_op() else { continue };
                    let Some(at) = ops.iter().position(|&o| o == d) else { continue };
                    // 简单定义、只给终结符用
                    let simple = roles.adds_const(self.ssa(), d) || roles.copy_src(self.ssa(), d).is_some() || roles.remat(self.ssa(), d);
                    if !simple || self.ssa().op(d).results().len() != 1 || !self.ssa().value(v).uses().iter().all(|u| u.op == t) {
                        continue;
                    }
                    // 块参数在本块里、定义之后还用到（去向是本块自己时才看得到；别的块的块参数在本块里没有用处）
                    let later = ops[at + 1..ops.len() - 1].iter().any(|&o| self.ssa().op(o).operands().contains(&p));
                    if !later {
                        continue;
                    }
                    // 挪过的区间里有读改写同一个操作数的 op（如后变址存回基址）时不挪：定义的操作数活过它，分配器只好先拷一份
                    let ins = self.ssa().op(d).operands().to_vec();
                    let blockers: Vec<OpId> = ops[at + 1..ops.len() - 1].iter().copied().filter(|&o| roles.tied_def(self.ssa(), o).iter().any(|&(_, k)| self.ssa().op(o).operands().get(k).is_some_and(|x| ins.contains(x)))).collect();
                    if !blockers.is_empty() {
                        // 恰一条后变址改写了 d 的基址：d 挪到终结符前、改以写回后的基址为基址（常量减去增量）
                        let [o] = blockers[..] else { continue };
                        let Some(inc) = self.isa.post_inc(self.ssa(), o) else { continue };
                        let Some((base, _)) = self.isa.imm_offset(self.ssa(), d) else { continue };
                        let Some(&(ri, _)) = roles.tied_def(self.ssa(), o).iter().find(|&&(_, k)| self.ssa().op(o).operands().get(k) == Some(&base)) else { continue };
                        let nb = self.ssa().op(o).result(ri);
                        let mut c = Cursor { at: At::Before(t) };
                        let Some(nv) = self.isa.readd(&mut self.cx, &mut c, d, nb, -inc) else { continue };
                        self.cx.ssa.value_mut(v).replace_all_uses(nv);
                        self.cx.ssa.op_mut(d).erase();
                        continue;
                    }
                    self.cx.ssa.op_mut(d).move_to(At::Before(t));
                }
            }
        }
    }

    /// 入口块把参数（定死寄存器的入口块参数）拷进虚拟寄存器、两者跨调用活着时，参数在别处的用处（operand 寄存器可任意换的 op）
    /// 改用拷贝：否则同一个值占两个寄存器跨环，参数那份在调用处溢出
    fn unify_entry_args(&mut self) {
        let roles = self.isa.roles();
        let Some(&entry) = self.ssa().region(self.region).blocks().first() else { return };
        for c in self.ssa().block(entry).ops().collect::<Vec<_>>() {
            let Some(s) = roles.copy_src(self.ssa(), c) else { continue };
            let [r] = self.ssa().op(c).results() else { continue };
            let r = *r;
            if !matches!(self.ssa().value(s).def(), mlirformat::Def::Arg(b, _) if b == entry) {
                continue;
            }
            let (Some((_, Some(_))), Some((_, None))) = (self.isa.reg_of(self.ssa().value(s).ty()), self.isa.reg_of(self.ssa().value(r).ty())) else { continue };
            if !super::machine::same_kind(self.ssa().value(s).ty(), self.ssa().value(r).ty()) {
                continue;
            }
            // 拷贝跨调用活着时不提示：提示定义在参数的寄存器（调用者保存）会让它在调用处被拆开、溢出，不如原样拷进别的寄存器；
            // 但参数别处的用处仍改用拷贝（`arg_redirect`），不然参数与拷贝是同一个值、各占一个寄存器跨环，参数那份在调用处溢出
            if !(self.crosses_call(r) || self.crosses_call(s)) {
                continue;
            }
            // 入口块里拷贝之前的用处不动（拷贝还没定义）
            let before: BTreeSet<OpId> = self.ssa().block(entry).ops().take_while(|&o| o != c).collect();
            let users: Vec<(OpId, usize)> = self.ssa().value(s).uses().iter().map(|u| (u.op, u.index as usize)).collect();
            for (o, i) in users {
                if o != c && !before.contains(&o) && roles.plain_operands(self.ssa(), o) {
                    self.cx.ssa.op_mut(o).set_operand(i, r);
                }
            }
        }
    }

    /// 值 `v` 跨某个调用活着：调用之后在同一块里还用到，或调用所在块里它活出块（且调用在定义之后）
    fn crosses_call(&self, v: ValueId) -> bool {
        let roles = self.isa.roles();
        let live = live_blocks(self.ssa(), v);
        let def = self.ssa().value(v).defining_op();
        let uses: BTreeSet<OpId> = self.ssa().value(v).uses().iter().map(|u| u.op).collect();
        for b in self.ssa().region(self.region).blocks().to_vec() {
            let ops: Vec<OpId> = self.ssa().block(b).ops().collect();
            // 块里 `v` 活着的起点：定义之后（定义在本块）或块头（活进本块）
            let start = def.and_then(|d| ops.iter().position(|&o| o == d)).map_or(0, |k| k + 1);
            for (i, &o) in ops.iter().enumerate().skip(start) {
                if !roles.is_call(self.ssa(), o) {
                    continue;
                }
                // 活进本块或在本块定义才算（不活的块里调用无关）
                if (start > 0 || live.into.contains(&b)) && (live.out.contains(&b) || ops[i + 1..].iter().any(|x| uses.contains(x))) {
                    return true;
                }
            }
        }
        false
    }

    /// 栈上地址重做：`sp + 常量`（[`MachineOp::adds_const`]）在每个用到它的块里、第一个用处前面重算一次，
    /// 不从入口一直活到各处（否则占寄存器、压力大时进溢出槽，每次调用都要先存后取）。入口的 sp 在函数里不变（建帧时换成帧指针）；
    /// 拷到 sp 的是选指令标出的"调用时的 sp"，不算
    fn remat_frame_addrs(&mut self, sp: ValueId, quiet: &[QuietLoop]) {
        let roles = self.isa.roles();
        let sp_reg = self.isa.reg_of(self.ssa().value(sp).ty());
        let index: BTreeMap<BlockId, usize> = self.ssa().region(self.region).blocks().iter().enumerate().map(|(i, &b)| (b, i)).collect();
        let defs: Vec<OpId> = self
            .ssa()
            .value(sp)
            .uses()
            .iter()
            .map(|u| u.op)
            .filter(|&o| roles.adds_const(self.ssa(), o) && self.ssa().op(o).results().len() == 1 && self.ssa().op(o).operands() == [sp] && self.isa.reg_of(self.ssa().value(self.ssa().op(o).result(0)).ty()) != sp_reg)
            .collect();
        for d in defs {
            let v = self.ssa().op(d).result(0);
            let users: BTreeSet<OpId> = self.ssa().value(v).uses().iter().map(|u| u.op).collect();
            if users.len() <= 1 && users.iter().all(|&u| self.ssa().op(u).parent_block() == self.ssa().op(d).parent_block()) {
                continue;
            }
            // 没有唯一进入前驱的循环照样逐块重算
            let skip = self.hoist(d, &users, quiet, false, |_, _| true);
            for b in self.user_blocks(&users, &index) {
                if skip.contains(&b) {
                    continue;
                }
                let Some(first) = self.ssa().block(b).ops().find(|o| users.contains(o)) else { continue };
                let nv = self.copy_before(d, first);
                for o in self.ssa().block(b).ops().filter(|o| users.contains(o)).collect::<Vec<_>>() {
                    self.cx.ssa.op_mut(o).replace_operand(v, nv);
                }
            }
            if !self.ssa().value(v).has_uses() {
                self.cx.ssa.op_mut(d).erase();
            }
        }
    }

    /// 跨调用的 `base + 常量`（[`MachineOp::adds_const`]，栈上地址见 [`Self::remat_frame_addrs`]）在用处重做（同 LLVM 寄存器
    /// 分配的重算：操作数在那里本来就活着才做）：只在调用之后（从调用走得到的块，或块里经过了调用）、`base` 在那一点
    /// 还活着时，在块里第一个用处前算一份。这样它不必占着被调用者保存寄存器（或进溢出槽）跨过调用，`base` 也不多活
    fn remat_offsets(&mut self, sp: Option<ValueId>, quiet: &[QuietLoop]) {
        let roles = self.isa.roles();
        let blocks = self.ssa().region(self.region).blocks().to_vec();
        let calls = self.call_facts(&blocks);
        if calls.with_call.is_empty() {
            return;
        }
        let defs: Vec<OpId> = blocks
            .iter()
            .flat_map(|&b| self.ssa().block(b).ops().collect::<Vec<_>>())
            .filter(|&o| {
                let op = self.ssa().op(o);
                roles.adds_const(self.ssa(), o) && op.results().len() == 1 && op.operands().len() == 1 && Some(op.operands()[0]) != sp
            })
            .collect();
        let mut after = AfterCall::default();
        let index: BTreeMap<BlockId, usize> = blocks.iter().enumerate().map(|(i, &b)| (b, i)).collect();
        // 基址活出哪些块，按基址记住。重算只插在基址本来就活着的地方，不改变它；某个值少了用处（它的使用者改用副本、
        // 或以它为基址的定义删了）时作废它那一项
        let mut lives: BTreeMap<ValueId, Rc<LiveBlocks>> = BTreeMap::new();
        for d in defs {
            let v = self.ssa().op(d).result(0);
            let base = self.ssa().op(d).operands()[0];
            let home = self.ssa().op(d).parent_block();
            let users: BTreeSet<OpId> = self.ssa().value(v).uses().iter().map(|u| u.op).collect();
            if users.iter().all(|&u| self.ssa().op(u).parent_block() == home) {
                continue;
            }
            // 这个定义的"调用之后"，同常量重做口径
            calls.after(&mut after, d, home);
            let live = lives.entry(base).or_insert_with(|| Rc::new(live_blocks(self.cx.ssa, base))).clone();
            lives.remove(&v);
            // 环里的用处不逐块重算：提不出去的循环保留原值
            let skip = self.hoist(d, &users, quiet, true, |f, p| {
                live.out.contains(&p) && (f.after_call(&calls, &mut after, p) || f.ssa().block(p).ops().any(|o| roles.is_call(f.ssa(), o)))
            });
            for b in self.user_blocks(&users, &index) {
                if Some(b) == home || skip.contains(&b) {
                    continue;
                }
                let ops: Vec<OpId> = self.ssa().block(b).ops().collect();
                // 块入口是否已过调用；当前可用的副本
                let mut crossed = self.after_call(&calls, &mut after, b);
                let mut cur: Option<ValueId> = None;
                for (i, &o) in ops.iter().enumerate() {
                    if users.contains(&o) && crossed {
                        let now = match cur {
                            Some(x) => x,
                            None => {
                                // `base` 在这一点活着：块里之后还用到，或活出本块
                                let used_later = ops[i..].iter().any(|&p| self.ssa().op(p).operands().contains(&base));
                                if !used_later && !live.out.contains(&b) {
                                    continue;
                                }
                                *cur.insert(self.copy_before(d, o))
                            }
                        };
                        self.cx.ssa.op_mut(o).replace_operand(v, now);
                    }
                    if roles.is_call(self.ssa(), o) {
                        crossed = true;
                        cur = None;
                    }
                }
            }
            if !self.ssa().value(v).has_uses() {
                self.cx.ssa.op_mut(d).erase();
                lives.remove(&base);
            }
        }
    }

    /// 常量重做：只装常量的值（[`MachineOp::remat`]）在调用之后的用处重新装一次，不跨调用活着（否则要占被调用者
    /// 保存的寄存器，序言 / 尾声里存取）。调用之后：块里调用后面，或块的入口能从某个调用走到。
    /// 要两条以上才装得出的常量（`mov` + `movk` 链，如除以常数的魔数）有用处在含调用的循环里时不重做：每圈重做的代价
    /// 比序言 / 尾声里存取一个被调用者保存寄存器大（同 LLVM 按重算代价取舍，留在 x19–x28）
    fn remat(&mut self) {
        let roles = self.isa.roles();
        let blocks = self.ssa().region(self.region).blocks().to_vec();
        let calls = self.call_facts(&blocks);
        let mut after = AfterCall::default();
        // 只装常量、被别的 op 用到的值（链上中间那些只给下一个用，跟着链头走）
        let roots: Vec<OpId> = blocks
            .iter()
            .flat_map(|&b| self.ssa().block(b).ops().collect::<Vec<_>>())
            .filter(|&o| {
                self.is_const(o) && self.ssa().op(o).results().len() == 1 && {
                    let v = self.ssa().op(o).result(0);
                    !self.ssa().value(v).uses().iter().any(|u| self.is_const(u.op))
                }
            })
            .collect();
        let index: BTreeMap<BlockId, usize> = blocks.iter().enumerate().map(|(i, &b)| (b, i)).collect();
        for d in roots {
            let v = self.ssa().op(d).result(0);
            // 函数里没有调用：都不用重做，只删没人用的
            if calls.with_call.is_empty() {
                if !self.ssa().value(v).has_uses() {
                    self.erase_chain(d);
                }
                continue;
            }
            let home = self.ssa().op(d).parent_block();
            // 链（至少两条）且有用处在含调用的循环里：不重做
            if self.ssa().op(d).operands().iter().any(|&x| self.ssa().value(x).defining_op().is_some_and(|p| self.is_const(p)))
                && self.ssa().value(v).uses().iter().any(|u| self.ssa().op(u.op).parent_block().is_some_and(|b| calls.hot.contains(&b)))
            {
                continue;
            }
            // 各块块尾装着这个常量的值（`remat_pred`）：后继只有这一个前驱时直接接着用，不再重做
            // （deflate compress_inner 的越界检查 i - 1 < 0x8102、i < 0x8102 在相邻两块，各装一次 0x8102）
            // 这个常量的"调用之后"（[`Self::after_call`]）：调用在定义之前、定义到用处之间没有调用时不重做（原来按"能从函数里
            // 任何调用走到"判，环外提出去的常量——bench::main 的 % 44 魔数、表地址——被放回环里每圈重装）
            calls.after(&mut after, d, home);
            let mut ends: BTreeMap<BlockId, ValueId> = BTreeMap::new();
            // 改到哪块只动哪块里的用处，所以使用者取一次就够
            let users: BTreeSet<OpId> = self.ssa().value(v).uses().iter().map(|u| u.op).collect();
            for b in self.user_blocks(&users, &index) {
                // 块入口时 `v` 能不能直接用：本块（`d` 之后才有）或从不经过调用
                let mut cur = if Some(b) == home || self.after_call(&calls, &mut after, b) { None } else { Some(v) };
                if cur.is_none()
                    && Some(b) != home
                    && let [p] = self.ssa().block(b).preds()[..]
                    && let Some(&x) = self.ssa().op(p.op).parent_block().and_then(|p| ends.get(&p))
                {
                    cur = Some(x);
                }
                for o in self.ssa().block(b).ops().collect::<Vec<_>>() {
                    if o == d {
                        cur = Some(v);
                        continue;
                    }
                    if users.contains(&o) {
                        let now = match cur {
                            Some(x) => x,
                            None => *cur.insert(self.remat_before(d, o)),
                        };
                        self.cx.ssa.op_mut(o).replace_operand(v, now);
                    }
                    if roles.is_call(self.ssa(), o) {
                        cur = None;
                    }
                }
                ends.extend(cur.map(|x| (b, x)));
            }
            if !self.ssa().value(v).has_uses() {
                self.erase_chain(d);
            }
        }
    }

    /// 判“调用之后”用的整函数事实。重做（[`Self::remat`]、[`Self::remat_offsets`]）只插、只删不是调用也不是块尾的 op，
    /// 这几样在它们的循环里不变
    fn call_facts(&self, blocks: &[BlockId]) -> CallFacts {
        let roles = self.isa.roles();
        let ssa = self.ssa();
        let mut r = CallFacts { with_call: IdSet::default(), then_call: BTreeSet::new(), hot: BTreeSet::new() };
        for &b in blocks {
            let ops: Vec<OpId> = ssa.block(b).ops().collect();
            let Some(last) = ops.iter().rposition(|&o| roles.is_call(ssa, o)) else { continue };
            r.with_call.insert(b);
            r.then_call.extend(ops[..=last].iter().copied());
        }
        if !r.with_call.is_empty() {
            r.hot = self.call_loops(blocks);
        }
        r
    }

    /// 块 `b` 的入口是不是在定义的"调用之后"：从定义往后、先经过一个调用（它所在块里它之后的调用，或从那里能走到的含调用的块）
    /// 再走到 `b`。调用在定义之前、定义到用处之间没有调用时，用处不算调用之后（1a1a634a0 起常量重做按这个判；remat_offsets 同口径）。
    ///
    /// `b` 要由定义所在的块支配（用处所在的块、用处所在循环的唯一进入前驱都是）：这时从 `b` 往回、不越过定义所在的块能走到的块，
    /// 都从定义走得到，所以其中有调用就是；再往前绕的情形只剩回到定义所在的块，即 [`AfterCall::always`]。
    /// 走过的块两种答案都记下，同一个定义的下一个用处走到它们就停：很多用处共用一段长路、调用在路的开头时，只记“否”
    /// 会让每个用处都重走一遍。
    /// 只走定义到用处这一段、遇到调用就停：原来为每个定义（后来为每个有定义的块）求出整张集合，块多时是平方级的
    fn after_call(&self, calls: &CallFacts, a: &mut AfterCall, b: BlockId) -> bool {
        if a.always || Some(b) == a.home {
            return a.always && (Some(b) != a.home || calls.hot.contains(&b));
        }
        let ssa = self.ssa();
        let preds = |b: BlockId| ssa.block(b).preds().iter().filter_map(|p| ssa.op(p.op).parent_block()).collect::<Vec<_>>();
        if a.crossed.contains(&b) {
            return true;
        }
        // 走过的块 → 从它往 `b` 去的下一块
        let mut next: IdMap<BlockId, BlockId> = IdMap::default();
        let mut work: Vec<(BlockId, BlockId)> = preds(b).into_iter().map(|p| (p, b)).collect();
        while let Some((p, to)) = work.pop() {
            if Some(p) == a.home || a.clean.contains(&p) || next.contains_key(&p) {
                continue;
            }
            if calls.with_call.contains(&p) || a.crossed.contains(&p) {
                let mut q = to;
                while a.crossed.insert(q) && q != b {
                    q = next[&q];
                }
                return true;
            }
            next.insert(p, to);
            work.extend(preds(p).into_iter().map(|q| (q, p)));
        }
        a.clean.extend(next.into_keys());
        false
    }

    /// 含调用的循环里的块：与某个调用块互相可达，即含调用、有环的强连通分量（Tarjan，一遍走完；
    /// 原来从每个调用块各走两遍全图，调用多又不在环里的大函数是平方级的）
    fn call_loops(&self, blocks: &[BlockId]) -> BTreeSet<BlockId> {
        let roles = self.isa.roles();
        let ssa = self.ssa();
        let index: BTreeMap<BlockId, usize> = blocks.iter().enumerate().map(|(i, &b)| (b, i)).collect();
        let succs: Vec<Vec<usize>> = blocks
            .iter()
            .map(|&b| ssa.block(b).ops().last().map(|t| ssa.op(t).successors().iter().filter_map(|s| index.get(s).copied()).collect()).unwrap_or_default())
            .collect();
        const NEW: usize = usize::MAX;
        let n = blocks.len();
        let (mut order, mut low, mut open) = (vec![NEW; n], vec![NEW; n], vec![false; n]);
        let (mut stack, mut next, mut hot) = (Vec::new(), 0, BTreeSet::new());
        for root in 0..n {
            if order[root] != NEW {
                continue;
            }
            // （块，下一个要看的后继）；不递归，块多时不占调用栈
            let mut walk = vec![(root, 0)];
            while let Some(&mut (b, ref mut k)) = walk.last_mut() {
                if *k == 0 {
                    (order[b], low[b], open[b]) = (next, next, true);
                    next += 1;
                    stack.push(b);
                }
                if let Some(&t) = succs[b].get(*k) {
                    *k += 1;
                    if order[t] == NEW {
                        walk.push((t, 0));
                    } else if open[t] {
                        low[b] = low[b].min(order[t]);
                    }
                    continue;
                }
                walk.pop();
                if let Some(&(p, _)) = walk.last() {
                    low[p] = low[p].min(low[b]);
                }
                if low[b] == order[b] {
                    let at = stack.iter().rposition(|&x| x == b).unwrap_or(0);
                    let group = stack.split_off(at);
                    for &x in &group {
                        open[x] = false;
                    }
                    let cyclic = group.len() > 1 || succs[b].contains(&b);
                    if cyclic && group.iter().any(|&x| ssa.block(blocks[x]).ops().any(|o| roles.is_call(ssa, o))) {
                        hot.extend(group.iter().map(|&x| blocks[x]));
                    }
                }
            }
        }
        hot
    }

    /// 不含调用的循环（同一个头的回边合并）：（块，唯一进入前驱——它只跳循环头时才有）；外层在前（一个块取包含它的最大的那个）
    fn quiet_loops(&self) -> Vec<QuietLoop> {
        let roles = self.isa.roles();
        let mut by_head: BTreeMap<BlockId, BTreeSet<BlockId>> = BTreeMap::new();
        for (h, l) in natural_loops(self.ssa(), self.region) {
            by_head.entry(h).or_default().extend(l);
        }
        let mut quiet = Vec::new();
        for (h, l) in by_head {
            if l.iter().any(|&b| self.ssa().block(b).ops().any(|o| roles.is_call(self.ssa(), o))) {
                continue;
            }
            let outside: Vec<BlockId> = self.ssa().block(h).preds().iter().filter_map(|u| self.ssa().op(u.op).parent_block()).filter(|p| !l.contains(p)).collect();
            let pre = match outside[..] {
                [p] if self.ssa().block(p).ops().last().is_some_and(|t| self.ssa().op(t).successors() == [h]) => Some(p),
                _ => None,
            };
            quiet.push((l, pre));
        }
        quiet.sort_by_key(|(l, _)| core::cmp::Reverse(l.len()));
        quiet
    }

    /// `users` 所在的块，按 `index`（块在函数里的次序）排：各重做只看这些块，不为每个定义扫一遍全函数
    fn user_blocks(&self, users: &BTreeSet<OpId>, index: &BTreeMap<BlockId, usize>) -> Vec<BlockId> {
        let at: BTreeMap<usize, BlockId> = users.iter().filter_map(|&u| self.ssa().op(u).parent_block()).filter_map(|b| Some((*index.get(&b)?, b))).collect();
        at.into_values().collect()
    }

    /// 删掉块 `b` 的第 `i` 个参数和各进边（`ins`）上给它的实参；返回那些实参
    fn drop_param(&mut self, b: BlockId, i: usize, ins: &[(OpId, usize)]) -> Vec<ValueId> {
        let mut given = Vec::new();
        for &(t, k) in ins {
            let Some(mut xs) = self.branches.operands(self.ssa(), t, k) else { continue };
            given.push(xs.remove(i));
            self.branches.set_operands(self.cx.ssa, t, k, xs);
        }
        self.cx.ssa.block_mut(b).erase_arg(i);
        given
    }

    /// 只装常量的 op：通用的（mov / movk 一类）与目标认的（[`Isa::remat_op`]：符号地址 adrp / add、浮点立即数、浮点常量池读等）
    fn is_const(&self, o: OpId) -> bool {
        self.isa.roles().remat(self.ssa(), o) || self.isa.remat_op(self.ssa(), o)
    }

    /// 一条就装得出的常量（同 LLVM 只在重算"和搬运一样便宜"时做）：`movz`+`fmov` 这类链重装要两条以上，比一条搬运还多。
    /// operand 只读零寄存器——入口块参数——的也算一条，如 `fmov s, wzr`
    fn one_op_const(&self, d: OpId) -> bool {
        self.is_const(d) && self.ssa().op(d).operands().iter().all(|&x| self.ssa().value(x).defining_op().is_none())
    }

    /// 删掉没人用的常量（链从尾往头删）
    fn sweep_consts(&mut self) {
        for o in ops(self.ssa(), self.region).into_iter().rev() {
            if self.is_const(o) && self.ssa().op(o).results().iter().all(|&r| !self.ssa().value(r).has_uses()) {
                self.cx.ssa.op_mut(o).erase();
            }
        }
    }

    /// 在 `at` 前复制一份 `d`（操作数不变），返回它的结果
    fn copy_before(&mut self, d: OpId, at: OpId) -> ValueId {
        let c = self.cx.ssa.op_mut(d).clone_op(&mut Mapping::new());
        self.cx.ssa.op_mut(c).insert(At::Before(at));
        self.ssa().op(c).result(0)
    }

    /// `d` 在不含 `d`、不含调用的循环（`quiet`）里的用处：在循环的唯一进入前驱末尾算一份，环里都读它，不每圈重算（同 LLVM
    /// MachineLICM 把栈地址提到环外。kern::ops::bsearch 外层环每圈的 `sub x9, x29, #0x1000`，LLVM 环外一次 `mov x13, sp`）。
    /// `fits`：能不能放在那个前驱；返回不用再管的块：提出去了的循环，`keep` 时连同提不出去、保留原值的
    fn hoist(&mut self, d: OpId, users: &BTreeSet<OpId>, quiet: &[QuietLoop], keep: bool, mut fits: impl FnMut(&Self, BlockId) -> bool) -> BTreeSet<BlockId> {
        let home = self.ssa().op(d).parent_block();
        let mut done: BTreeSet<BlockId> = BTreeSet::new();
        for (l, pre) in quiet {
            if home.is_some_and(|h| l.contains(&h)) || l.iter().all(|b| done.contains(b)) {
                continue;
            }
            let inside: Vec<OpId> = users.iter().copied().filter(|&u| self.ssa().op(u).parent_block().is_some_and(|b| l.contains(&b))).collect();
            if inside.is_empty() {
                continue;
            }
            let at = pre.filter(|&p| fits(self, p)).and_then(|p| self.ssa().block(p).last_op());
            if keep || at.is_some() {
                done.extend(l.iter().copied());
            }
            let Some(at) = at else { continue };
            let (v, x) = (self.ssa().op(d).result(0), self.copy_before(d, at));
            for u in inside {
                self.cx.ssa.op_mut(u).replace_operand(v, x);
            }
        }
        done
    }

    /// 在 `at` 前重做 `d` 那条常量链，返回新值
    fn remat_before(&mut self, d: OpId, at: OpId) -> ValueId {
        let mut map = Mapping::new();
        for x in self.ssa().op(d).operands().to_vec() {
            // 入口块参数（零寄存器）原样用，不重装
            let Some(def) = self.ssa().value(x).defining_op() else { continue };
            let y = self.remat_before(def, at);
            map.map_value(x, y);
        }
        let c = self.cx.ssa.op_mut(d).clone_op(&mut map);
        self.cx.ssa.op_mut(c).insert(At::Before(at));
        self.ssa().op(c).result(0)
    }

    /// 删掉没人用的常量链 `d`
    fn erase_chain(&mut self, d: OpId) {
        let inputs = self.ssa().op(d).operands().to_vec();
        self.cx.ssa.op_mut(d).erase();
        for x in inputs {
            if !self.ssa().value(x).has_uses()
                && let Some(def) = self.ssa().value(x).defining_op()
            {
                self.erase_chain(def);
            }
        }
    }

    /// 拆边之后，只给一条边当实参的简单定义（加减立即数、拷贝、常量）挪进那条边的边块（只有一个前驱、只有一条跳转）
    /// （同 LLVM MachineSink 把只在一个后继里用的定义沉下去）：否则定义的操作数（如循环头的块参数 `p`）沿别的出边还活着，
    /// 与结果 `p - 8` 重叠，回边上多一次拷贝。kern quicksort 插入排序环：`sub x9, x7, #8` 在比较前算好，出口块
    /// `str x3, [x7]` 还用旧指针，回边每圈 `add x7, x9, #0`（cg-r22 2.34M 条）；沉到回边块里，那里 `x7` 到此为止，
    /// 直接 `sub x7, x7, #8`。[`Self::sink_edge_args`] 只能在本块里挪，管不到另一条出边上的活跃
    fn sink_into_edges(&mut self) {
        let roles = self.isa.roles();
        for e in self.ssa().region(self.region).blocks().to_vec() {
            let ops: Vec<OpId> = self.ssa().block(e).ops().collect();
            let [j] = ops[..] else { continue };
            let [pu] = self.ssa().block(e).preds()[..] else { continue };
            let Some(d_block) = self.ssa().op(pu.op).parent_block() else { continue };
            if d_block == e || self.ssa().op(j).successors().len() != 1 {
                continue;
            }
            let Some(args) = self.branches.operands(self.ssa(), j, 0) else { continue };
            let block_ops: Vec<OpId> = self.ssa().block(d_block).ops().collect();
            for v in args {
                let Some(d) = self.ssa().value(v).defining_op() else { continue };
                let Some(at) = block_ops.iter().position(|&o| o == d) else { continue };
                let simple = roles.adds_const(self.ssa(), d) || roles.copy_src(self.ssa(), d).is_some() || roles.remat(self.ssa(), d);
                // 不简单的纯运算（不访存、不是调用、结果是虚拟寄存器）：同 LLVM MachineSink / CodeGenPrepare 把 select 的操作数沉进
                // 分支。riscv 的 select 展开成菱形，两边的值都在比较前算好、都活到跳转处，彼此冲突，汇合值的寄存器只能给一个，
                // 另一个算到别处再拷（kern::ops::branchy `mul x10, x10, x6` 后落空块 `mv x15, x10`）；沉进落空块后那条路上
                // 另一个已死，直接写汇合值的寄存器
                let pure = !simple
                    && !roles.is_call(self.ssa(), d)
                    && self.ssa().op(d).regions().is_empty()
                    && self.cx.dialects.entry(self.ssa().op(d).data()).is_some_and(|r| r.traits.contains(&mlircontext::Traits::NO_MEMORY_EFFECT))
                    && self.ssa().op(d).results().iter().all(|&r| matches!(self.isa.reg_of(self.ssa().value(r).ty()), Some((_, None))));
                if !(simple || pure) || self.ssa().op(d).results().len() != 1 || !self.ssa().value(v).uses().iter().all(|u| u.op == j) {
                    continue;
                }
                // 操作数须是虚拟寄存器的值（物理寄存器可能在之后被改写），且之后没有读改写它的 op（后变址写回基址）
                let ins = self.ssa().op(d).operands().to_vec();
                if ins.iter().any(|&x| !matches!(self.isa.reg_of(self.ssa().value(x).ty()), Some((_, None)))) {
                    continue;
                }
                let tied = block_ops[at + 1..].iter().any(|&o| roles.tied_def(self.ssa(), o).iter().any(|&(_, k)| self.ssa().op(o).operands().get(k).is_some_and(|x| ins.contains(x))));
                // 只在下沉真能消掉重叠时沉：某个操作数沿前驱的另一条出边还活着（quicksort 出口块还读旧指针）。否则沉下去只是
                // 让本来能删掉的空边块留下来，回边多一条 `b`（cg-r23 regstat：kern::ops 的计数环各多 8 条 `b`）
                let succs: Vec<BlockId> = block_ops.last().map(|&t| self.ssa().op(t).successors().to_vec()).unwrap_or_default();
                let live_elsewhere = || ins.iter().any(|&x| { let live = live_blocks(self.ssa(), x); succs.iter().any(|&s| s != e && live.into.contains(&s)) });
                // 常量（没有操作数）照旧沉：只给这条边用，留在前驱里每次都要装（BTreeMap insert 查找环里每圈 `mov x1, #1`，
                // 只给出口边当实参，80f524389 之后沉不下去，cg-r24 多 2.4M 条）
                // 回边（目标排在前驱之前或就是它）上的常量不沉：边块会留下来，回边每圈多一条 `b`
                let order = self.ssa().region(self.region).blocks();
                let pos = |x: BlockId| order.iter().position(|&y| y == x);
                let back = self.ssa().op(j).successors().first().is_some_and(|&t| pos(t) <= pos(d_block));
                // 不简单的纯运算只沉进按布局落空进目标的边块（不添跳转；边块本来就在，如 select 的落空块）
                let falls = self.ssa().op(j).successors().first().is_some_and(|&t| pos(t).zip(pos(e)).is_some_and(|(a, b)| a == b + 1));
                if tied || !(if simple { (ins.is_empty() && !back) || live_elsewhere() } else { falls }) {
                    continue;
                }
                self.cx.ssa.op_mut(d).move_to(At::Before(j));
            }
        }
    }

    /// 照 LLVM RegisterCoalescer 的 `reMaterializeDef`（笔记 ~/.cache/mliruno-share/llvm-study/backend-coalescer.md）：跳转实参
    /// 是只装常量的值（[`MachineOp::remat`]）、而这个值另有别的用处时，在这条边的跳转前单独重装一份给它。共用的常量和
    /// 各个块参数都重叠，分配器合并不了，只能在边上从常量寄存器逐个拷（kern::ops::bounds 16 个向量累加器的初值
    /// `fmov dN, d0`、matmul4 展开的初始化各出口 136 条 `fmov sN, s16`，LLVM 是每处 `movi`）；独用的那份定义紧挨跳转，
    /// 和块参数不重叠，合进同一个寄存器，重装就是装进块参数的寄存器。在拆关键边之后做：带实参的边都已只有一个去向
    fn remat_edge_consts(&mut self) {
        for b in self.ssa().region(self.region).blocks().to_vec() {
            let Some(t) = self.ssa().block(b).ops().last() else { continue };
            let n = self.ssa().op(t).successors().len();
            for k in 0..n {
                let Some(args) = self.branches.operands(self.ssa(), t, k) else { continue };
                let mut new = args.clone();
                let mut changed = false;
                for (i, &v) in args.iter().enumerate() {
                    let Some(d) = self.ssa().value(v).defining_op() else { continue };
                    if !self.one_op_const(d) || self.ssa().value(v).uses().len() < 2 {
                        continue;
                    }
                    new[i] = self.remat_before(d, t);
                    changed = true;
                }
                if changed {
                    self.branches.set_operands(&mut self.cx.ssa, t, k, new);
                }
            }
        }
        self.sweep_consts();
    }

    /// 拷进固定寄存器（调用实参、返回值）的值是一条装得出、另有别的用处的常量时，在这条拷贝前单独重装一份给它（同
    /// [`Self::remat_edge_consts`]，照 LLVM reMaterializeDef）：重装的那份只给这条拷贝用，拷贝提示（`copy_hints`）让它直接
    /// 分到那个固定寄存器、拷贝两端相同被删掉。serde_json Value::serialize 调 reserve 前 `mov x30, #1; add x2, x30, #0;
    /// add x3, x30, #0; add x4, x30, #0`，LLVM 是三条 `mov #1` 直接装进实参寄存器
    fn remat_fixed_copies(&mut self) {
        let roles = self.isa.roles();
        for b in self.ssa().region(self.region).blocks().to_vec() {
            for c in self.ssa().block(b).ops().collect::<Vec<_>>() {
                let Some(s) = roles.copy_src(self.ssa(), c) else { continue };
                let [r] = self.ssa().op(c).results() else { continue };
                let (st, rt) = (self.ssa().value(s).ty(), self.ssa().value(*r).ty());
                // 虚拟寄存器拷进同类的固定寄存器
                if !matches!((self.isa.reg_of(st), self.isa.reg_of(rt)), (Some((a, None)), Some((b2, Some(_)))) if a == b2) {
                    continue;
                }
                let Some(d) = self.ssa().value(s).defining_op() else { continue };
                if !self.one_op_const(d) || self.ssa().value(s).uses().len() < 2 {
                    continue;
                }
                let Some(i) = self.ssa().op(c).operands().iter().position(|&x| x == s) else { continue };
                let x = self.remat_before(d, c);
                self.cx.ssa.op_mut(c).set_operand(i, x);
            }
        }
        // 两地址 op（结果与某个 operand 绑定，如 aarch64 `ins v.s[0], w`）绑定的 operand 是装得出、另有别的用处的常量时，同样就地
        // 重装一份给它（同 LLVM TwoAddressInstruction 对可重装定义的处理）：否则绑定要求先拷一份，kern::ops::mul32 四个累加器
        // `movi v4.4s, #1` 后各 `mov v21.16b, v4.16b; mov v21.s[0], w8`，LLVM 是各自 `movi v21.4s, #1` 再 ins
        for b in self.ssa().region(self.region).blocks().to_vec() {
            let ops: Vec<OpId> = self.ssa().block(b).ops().collect();
            for (at, &o) in ops.iter().enumerate() {
                if let Some((_, k)) = roles.tied_def(self.ssa(), o) {
                    let Some(&s) = self.ssa().op(o).operands().get(k) else { continue };
                    if !matches!(self.isa.reg_of(self.ssa().value(s).ty()), Some((_, None))) {
                        continue;
                    }
                    let Some(d) = self.ssa().value(s).defining_op() else { continue };
                    // 这里之后还要用（别的块里、或本块里在它之后）才需要拷贝；是最后一次用就不必重装
                    let later = self.ssa().value(s).uses().iter().any(|u| u.op != o && ops.iter().position(|&x| x == u.op).is_none_or(|j| j > at));
                    if !self.one_op_const(d) || !later {
                        continue;
                    }
                    let x = self.remat_before(d, o);
                    self.cx.ssa.op_mut(o).set_operand(k, x);
                }
            }
        }
        self.sweep_consts();
    }

    /// 调用的实参拷贝（虚拟寄存器拷进固定寄存器、只给这次调用用）挪到紧挨调用之前（同 LLVM：实参的 CopyToReg 粘在调用上）。
    /// 原来调度会把它放在源值别的用处之前：`sub x3, x29, #0x308; add x1, x3, #0; str x2, [x3]; …; bl`——拷贝之后源值还活着，
    /// 和那个固定寄存器重叠，分配器只好另给一个寄存器再拷；挪到调用前，拷贝就是源值最后一次用，源值能直接分到实参寄存器
    /// （拷贝提示），拷贝两端相同被删掉（serde_json Value::deserialize 调用前的拷贝 139 条里约三成是这种）。
    /// 拷贝和调用之间有读写同一个物理寄存器的 op 时不挪
    fn sink_call_arg_copies(&mut self) {
        let roles = self.isa.roles();
        for b in self.ssa().region(self.region).blocks().to_vec() {
            let ops: Vec<OpId> = self.ssa().block(b).ops().collect();
            for (ci, &call) in ops.iter().enumerate() {
                if !roles.is_call(self.ssa(), call) {
                    continue;
                }
                for x in self.ssa().op(call).operands().to_vec() {
                    let Some(c) = self.ssa().value(x).defining_op() else { continue };
                    // 源是虚拟寄存器（物理寄存器的源可能在中间被改写）
                    let Some(src) = roles.copy_src(self.ssa(), c) else { continue };
                    if self.ssa().value(x).uses().len() != 1 || !matches!(self.isa.reg_of(self.ssa().value(src).ty()), Some((_, None))) {
                        continue;
                    }
                    let Some(ki) = ops[..ci].iter().position(|&o| o == c) else { continue };
                    let Some((_, Some(n))) = self.isa.reg_of(self.ssa().value(x).ty()) else { continue };
                    let class = self.isa.reg_of(self.ssa().value(x).ty()).map(|r| r.0);
                    // 之间的 op 读写同一个物理寄存器（别的实参拷贝写别的寄存器，不算）
                    let same = |v: ValueId| self.isa.reg_of(self.ssa().value(v).ty()).is_some_and(|(k, m)| Some(k) == class && m == Some(n));
                    let clash = ops[ki + 1..ci].iter().any(|&o| self.ssa().op(o).operands().iter().chain(self.ssa().op(o).results()).any(|&v| same(v)));
                    if clash {
                        continue;
                    }
                    self.cx.ssa.op_mut(c).move_to(At::Before(call));
                }
                self.order_call_arg_copies(call);
            }
        }
    }

    /// 紧挨调用之前的那串实参拷贝（`x_i ← v_i`）按并行搬运的次序排：`v_j` 是从固定寄存器 `x_i` 拷来的（上一个调用的返回值、
    /// 入口形参）时，写 `x_i` 的拷贝排在读 `v_j` 的拷贝之后，`v_j` 就能留在 `x_i` 里、拷贝两端相同被删。原来按实参次序先写
    /// x0：serde_json parse_unicode_escape 的出错路径（约 10 处）`bl; add x14, x0; add x2, x1; add x0, x10; add x1, x14`，
    /// 返回值先倒去 x14，按次序是 `add x2, x1; add x1, x0; add x0, x10`。有环时剩下的照原次序
    fn order_call_arg_copies(&mut self, call: OpId) {
        let roles = self.isa.roles();
        let args = self.ssa().op(call).operands().to_vec();
        // 从调用往前、连续的实参拷贝：（拷贝，写的寄存器，源从哪个固定寄存器拷来）
        let mut run: Vec<(OpId, (RegClass, u8), Option<(RegClass, u8)>)> = Vec::new();
        let mut at = self.ssa().op(call).prev();
        while let Some(c) = at {
            let Some(src) = roles.copy_src(self.ssa(), c) else { break };
            let [r] = self.ssa().op(c).results() else { break };
            let r = *r;
            // 源须是虚拟寄存器：读物理寄存器的拷贝换次序可能读到别的拷贝刚写的值
            if !args.contains(&r) || !matches!(self.isa.reg_of(self.ssa().value(src).ty()), Some((_, None))) {
                break;
            }
            let Some((k, Some(n))) = self.isa.reg_of(self.ssa().value(r).ty()) else { break };
            let home = self.ssa().value(src).defining_op().and_then(|d| roles.copy_src(self.ssa(), d)).and_then(|h| match self.isa.reg_of(self.ssa().value(h).ty()) {
                Some((hk, Some(hn))) => Some((hk, hn)),
                _ => None,
            });
            run.push((c, (k, n), home));
            at = self.ssa().op(c).prev();
        }
        if run.len() < 2 {
            return;
        }
        run.reverse();
        let mut order = Vec::with_capacity(run.len());
        let mut left = run;
        while !left.is_empty() {
            let pick = (0..left.len()).find(|&i| !left.iter().enumerate().any(|(j, x)| j != i && x.2 == Some(left[i].1))).unwrap_or(0);
            order.push(left.remove(pick).0);
        }
        for c in order {
            self.cx.ssa.op_mut(c).move_to(At::Before(call));
        }
    }
}
