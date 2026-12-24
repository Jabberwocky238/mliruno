//! `Mem2Reg`：把可提升的内存槽换成 SSA 值（MLIR 的 `mem2reg`）。
//!
//! 对 op 内部每个分配 op（查 pass 保存的 [`PromoteTable`]）：
//! 1. 槽的每个使用者都是登记过的访存 op、用法可提升才提升。读写可以在子 region 里：所在 region 沿父链到分配所在的
//!    region，经过的都得由登记了“可提升区域”的 op 持有且可提升（如 `scf.forall` 里只能读）。只用到地址的可删用法、
//!    地址别名（别名的使用者也都得可删）在哪里都行，提升后删掉。不可达块里的读换成初值、写删掉。
//! 2. 写过槽的块（分配所在的块算一次写，写入初值）的迭代支配边界里、槽在入口处活着的块，各加一个块参数（剪枝的 SSA）。
//!    给这些块传参的前驱终结符都要在 [`BranchTable`] 里登记（能改传给后继的操作数），否则不提升。
//! 3. 沿支配树走：读换成当前值，写更新当前值，读写都删掉；进入加了参数的块时当前值换成块参数，前驱分支补上传出的当前值。
//! 4. 删掉可删的用法与别名、分配；初值（建在 region 入口块开头）没人用时也删掉。
//! 5. 提升了一个槽后再找一遍（槽里存的是另一个槽的地址时，前者提升后后者才可提升）。
//!
//! 每个涉及的 region 各自算合流点；子 region 里写了槽的区域 op 在外层算一次写。改写时遇到区域 op，先由它把当前值
//! 传进子 region（`scf.for` 加迭代参数等），处理完子 region 再由它把出口的值传出来（多一个结果）。

use alloc::collections::BTreeMap;
use alloc::vec;
use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{BlockId, IdMap, OpId, RegionId, Type, ValueId};
use mlirformat::{At, SsaCfg};

use moremath::DomTree;
use crate::behaviors::Access;
use crate::{BranchTable, Pass, PassCx, PassError, PromoteTable};

/// 内存槽提升为 SSA 值
pub struct Mem2Reg {
    promote: PromoteTable,
    branch: BranchTable,
}

impl Default for Mem2Reg {
    fn default() -> Self {
        Self { promote: PromoteTable::upstream(), branch: BranchTable::upstream() }
    }
}

impl Mem2Reg {
    /// 登记了上游方言实现的 mem2reg
    pub fn new() -> Self {
        Self::default()
    }

    /// 槽表：外部扩展在这里登记自己的分配 / 访存 op
    pub fn promote_mut(&mut self) -> &mut PromoteTable {
        &mut self.promote
    }

    /// 分支表：外部扩展在这里登记自己的分支 op
    pub fn branch_mut(&mut self) -> &mut BranchTable {
        &mut self.branch
    }
}

impl Pass for Mem2Reg {
    fn name(&self) -> &str {
        "mem2reg"
    }

    fn per_function(&self) -> bool {
        true
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, _exec: &MultiThreadExecutor) -> Result<(), PassError> {
        // 各 region 的控制流只算一次，各槽共用（提升只加块参数、改分支实参，不改块与后继）
        let mut cfgs = Cfgs::new();
        loop {
            let allocs: Vec<OpId> = ssa.op(op).preorder().skip(1).filter(|&o| self.promote.slot(ssa, o).is_some()).collect();
            let mut changed = false;
            for a in allocs {
                if ssa.op(a).exists() {
                    changed |= self.promote_one(ssa, a, &mut cfgs, cx.dialects());
                }
            }
            if !changed {
                return Ok(());
            }
        }
    }
}

/// 一个 region 的控制流：块、块的序号、后继、支配树的子节点、支配边界（同 LLVM PromoteMemToReg：每个 region 只算一次，
/// 一次运行里各槽共用；原来每提升一个槽都重算一遍、再扫一遍整个 region，代价是槽数 × 函数大小）
struct RegionCfg {
    blocks: Vec<BlockId>,
    /// 块 → 在 `blocks` 里的序号
    index: IdMap<BlockId, usize>,
    /// 各块的前驱（块序号）
    preds: Vec<Vec<usize>>,
    /// 各块的直接支配者（入口指向自己，不可达的为 `None`）
    idom: Vec<Option<usize>>,
    /// 支配树的子节点
    children: Vec<Vec<usize>>,
    /// 支配边界
    df: Vec<Vec<usize>>,
}

impl RegionCfg {
    fn new(ssa: &SsaCfg<'_>, region: RegionId) -> Self {
        let blocks = ssa.region(region).blocks().to_vec();
        let index: IdMap<BlockId, usize> = blocks.iter().enumerate().map(|(i, &b)| (b, i)).collect();
        let succs: Vec<Vec<usize>> = blocks
            .iter()
            .map(|&b| ssa.block(b).last_op().map_or_else(Vec::new, |t| ssa.op(t).successors().iter().filter_map(|s| index.get(s).copied()).collect()))
            .collect();
        let dom = DomTree::new(&succs[..], 0);
        // 直接支配者按原来的约定：入口指向自己，不可达的为 None
        let idom: Vec<Option<usize>> = (0..blocks.len()).map(|i| dom.reachable(i).then(|| dom.idom(i).unwrap_or(i))).collect();
        let children: Vec<Vec<usize>> = (0..blocks.len()).map(|i| dom.children(i).to_vec()).collect();
        let df = dom.frontiers(&succs[..]);
        let mut preds = vec![Vec::new(); blocks.len()];
        for (i, ss) in succs.iter().enumerate() {
            for &s in ss {
                preds[s].push(i);
            }
        }
        Self { blocks, index, preds, idom, children, df }
    }
}

/// 各 region 的控制流（第一次用到时算；块的个数或入口变了时重算），以及块里 op 的次序（[`in_block_order`]）
#[derive(Default)]
struct Cfgs(BTreeMap<RegionId, RegionCfg>, IdMap<OpId, u32>);

/// `ops`（都在块 `b` 里）按块里的次序排好、去重。次序一次运行里每块只编一次、各槽共用（op 的 id 不复用，提升只删 op、
/// 不挪 op，已编的次序一直对）；有缓存里没有的（新建的）op 时重编这一块。编译速度：原来每个槽都把它出现的块从头扫到尾，
/// 全展开的 sha256 / sha512_digest_block 一个块上万条 op、上百个槽，mem2reg 一个函数 0.1 s（dev 逐 pass 计时，统筹 12-16）
fn in_block_order(ssa: &SsaCfg<'_>, b: BlockId, order: &mut IdMap<OpId, u32>, ops: &mut Vec<OpId>) {
    if ops.iter().any(|o| !order.contains_key(o)) {
        for (k, o) in ssa.block(b).ops().enumerate() {
            order.insert(o, k as u32);
        }
    }
    ops.sort_by_key(|o| order[o]);
    ops.dedup();
}

impl Cfgs {
    fn new() -> Self {
        Self::default()
    }

    fn get(&mut self, ssa: &SsaCfg<'_>, region: RegionId) -> &RegionCfg {
        let blocks = ssa.region(region).blocks();
        let stale = self.0.get(&region).is_none_or(|c| c.blocks.len() != blocks.len() || c.blocks.first() != blocks.first());
        if stale {
            self.0.insert(region, RegionCfg::new(ssa, region));
        }
        &self.0[&region]
    }
}

/// 一个槽在一个 region 里的提升计划
struct RegionPlan {
    /// 要加块参数的块
    phi: Vec<bool>,
    /// 里面有槽的读写、分配或要处理的区域 op 的块（改写时只扫这些块的 op）
    busy: Vec<bool>,
    /// 各块里会起作用的 op（槽的使用者、分配、要处理的区域 op、冷逃逸），按块里的次序；不忙的块为空。别的 op 在两处
    /// 逐块扫描里都直接跳过，只扫这些结果相同
    ops: Vec<Vec<OpId>>,
}

/// 一个槽的提升计划：检查都通过后才动 IR
struct Plan {
    alloc: OpId,
    slot: ValueId,
    elem: Type<'static>,
    /// 分配所在的 region
    root: RegionId,
    /// 要处理的各 region（含 `root`）
    regions: BTreeMap<RegionId, RegionPlan>,
    /// 槽在里面被读写的子 region（分配所在 region 之外）→ 里面（含更深处）有没有写
    nested: BTreeMap<RegionId, bool>,
    /// 不可达块里的读写
    dead: Vec<(OpId, Access)>,
    /// 提升后要删的可删用法与地址别名
    discard: Vec<OpId>,
    /// 只在冷路径上的地址逃逸（见 [`cold_escape`]）：逃逸前补写当前值，分配保留
    escapes: Vec<OpId>,
}

/// 地址逃逸的用法 `o`（llvm.store 把槽的地址当值写走、或把它当调用的实参）只在冷路径上：
/// 从 `o` 所在的块起能走到的每个块都不离开函数（终结符没有后继的必须是 llvm.unreachable，没有 return / resume / invoke），
/// 这些块里（含 `o` 所在的块）也没有槽的别的读写——逃逸之后不会再回到读写这个槽的地方，提升之后在逃逸前补写一次当前值即可
/// （Rust 越界 / 断言失败时格式化报错信息，把局部变量的地址放进 fmt::Arguments；epsilon_closure 的状态号、sparse set 的 len）
fn cold_escape(ssa: &SsaCfg<'_>, o: OpId, slot: ValueId, root: RegionId) -> bool {
    use mlirformat::dialects::llvm;
    let op = ssa.op(o);
    let escapes = op.get::<llvm::StoreOp>().is_some_and(|st| st.value == slot && st.addr != slot) || op.get::<llvm::CallOp>().is_some_and(|c| c.callee_operands.contains(&slot));
    if !escapes {
        return false;
    }
    let Some(start) = op.parent_block() else { return false };
    if ssa.block(start).parent() != Some(root) {
        return false;
    }
    let mut seen: Vec<BlockId> = Vec::new();
    let mut work = vec![start];
    while let Some(b) = work.pop() {
        if seen.contains(&b) {
            continue;
        }
        if seen.len() > 64 {
            return false;
        }
        seen.push(b);
        for x in ssa.block(b).ops() {
            let xo = ssa.op(x);
            if !xo.regions().is_empty() || xo.is::<llvm::InvokeOp>() || xo.is::<llvm::ReturnOp>() || xo.is::<llvm::ResumeOp>() {
                return false;
            }
            // 槽的别的用法：只许同样的逃逸写 / 调用
            if xo.operands().contains(&slot) && x != o {
                let other = xo.get::<llvm::StoreOp>().is_some_and(|st| st.value == slot && st.addr != slot) || xo.get::<llvm::CallOp>().is_some_and(|c| c.callee_operands.contains(&slot));
                if !other {
                    return false;
                }
            }
        }
        let Some(t) = ssa.block(b).last_op() else { return false };
        let succs = ssa.op(t).successors().to_vec();
        if succs.is_empty() && !ssa.op(t).is::<llvm::UnreachableOp>() {
            return false;
        }
        work.extend(succs);
    }
    true
}

impl Mem2Reg {
    /// 提升分配 op `alloc` 的槽；不可提升时什么都不改，返回 `false`
    fn promote_one(&self, ssa: &mut SsaCfg<'_>, alloc: OpId, cfgs: &mut Cfgs, dialects: &mlirformat::Dialects) -> bool {
        let Some(plan) = self.plan(ssa, alloc, cfgs) else { return false };
        let entry = cfgs.0[&plan.root].blocks[0];
        let Some(init) = self.promote.default_value(ssa, alloc, At::Start(entry), &plan.elem) else { return false };
        let mut at_end = BTreeMap::new();
        let mut args = Vec::new();
        self.promote_region(ssa, &plan, cfgs, plan.root, None, init, &mut at_end, &mut args, dialects);
        for (r, a) in &args {
            self.prune(ssa, &cfgs.0[r], a);
        }
        for &(o, acc) in &plan.dead {
            match acc {
                Access::Load(r) => {
                    let v = self.promote.loaded(ssa, o, init);
                    ssa.value_mut(r).replace_all_uses(v);
                }
                Access::Read => {
                    self.promote.loaded(ssa, o, init);
                }
                _ => {}
            }
            ssa.op_mut(o).erase();
        }
        // 可删的用法与别名：先删结果没人用的，直到删完
        let mut rest = plan.discard.clone();
        while !rest.is_empty() {
            let before = rest.len();
            rest.retain(|&o| {
                if ssa.op(o).results().iter().any(|&r| ssa.value(r).has_uses()) {
                    return true;
                }
                ssa.op_mut(o).erase();
                false
            });
            if rest.len() == before {
                break;
            }
        }
        // 有冷逃逸时分配保留（逃逸处还要用它的地址）
        if plan.escapes.is_empty() {
            ssa.op_mut(plan.alloc).erase();
        }
        if let Some(d) = ssa.value(init).defining_op()
            && !ssa.value(init).has_uses()
        {
            ssa.op_mut(d).erase();
        }
        true
    }

    /// 地址别名 `v` 的使用者都可删（别名的别名也算），收进 `out`（使用者在前）；有别的用法为 `None`
    fn forwards(&self, ssa: &SsaCfg<'_>, v: ValueId, out: &mut Vec<OpId>) -> Option<()> {
        // 别名可以一个接一个很长：先按定义在前收，末尾倒过来
        let from = out.len();
        let mut todo: Vec<(OpId, ValueId)> = ssa.value(v).uses().iter().map(|u| (u.op, v)).collect();
        while let Some((op, v)) = todo.pop() {
            match self.promote.access(ssa, op, v)? {
                Access::Discard => {}
                Access::Forward(r) => todo.extend(ssa.value(r).uses().iter().map(|u| (u.op, r))),
                Access::Load(_) | Access::Store(_) | Access::Read => return None,
            }
            out.push(op);
        }
        out[from..].reverse();
        Some(())
    }

    /// 槽在子 region 里被读写时：从各子 region 沿父链往上，经过的 region 都得由可提升区域的 op 持有、且可提升，
    /// 直到分配所在的 region（上游 `computeBlockingUses` 的区域部分）；有写的先传播，各 region 记下里面有没有写
    fn nested_regions(&self, ssa: &SsaCfg<'_>, root: RegionId, stores: &[RegionId], uses: &[RegionId]) -> Option<BTreeMap<RegionId, bool>> {
        let mut nested = BTreeMap::new();
        for (from, has_stores) in [(stores, true), (uses, false)] {
            let mut work: Vec<RegionId> = from.to_vec();
            while let Some(r) = work.pop() {
                if r == root || nested.contains_key(&r) {
                    continue;
                }
                nested.insert(r, has_stores);
                let owner = ssa.region(r).parent()?;
                if !self.promote.region_promotable(ssa, owner, r, has_stores) {
                    return None;
                }
                let up = ssa.block(ssa.op(owner).parent_block()?).parent()?;
                work.push(up);
            }
        }
        Some(nested)
    }

    fn plan(&self, ssa: &SsaCfg<'_>, alloc: OpId, cfgs: &mut Cfgs) -> Option<Plan> {
        let (slot, elem) = self.promote.slot(ssa, alloc)?;
        let home = ssa.op(alloc).parent_block()?;
        let root = ssa.block(home).parent()?;
        // 读写所在的 region；可删用法与别名在哪里都行
        let mut discard = Vec::new();
        let mut escapes = Vec::new();
        let coldesc = ssa.op(alloc).is::<mlirformat::dialects::llvm::AllocaOp>();
        let (mut store_regions, mut use_regions) = (Vec::new(), Vec::new());
        for u in ssa.value(slot).uses() {
            let Some(acc) = self.promote.access(ssa, u.op, slot) else {
                if coldesc && cold_escape(ssa, u.op, slot, root) {
                    if !escapes.contains(&u.op) {
                        escapes.push(u.op);
                    }
                    continue;
                }
                return None;
            };
            match acc {
                Access::Load(_) | Access::Store(_) | Access::Read => {
                    let r = ssa.block(ssa.op(u.op).parent_block()?).parent()?;
                    if matches!(acc, Access::Store(_)) {
                        store_regions.push(r);
                    } else {
                        use_regions.push(r);
                    }
                }
                Access::Discard => discard.push(u.op),
                Access::Forward(r) => {
                    self.forwards(ssa, r, &mut discard)?;
                    discard.push(u.op);
                }
            }
        }
        let nested = self.nested_regions(ssa, root, &store_regions, &use_regions)?;
        let mut dead = Vec::new();
        let mut regions = BTreeMap::new();
        for r in core::iter::once(root).chain(nested.keys().copied()) {
            cfgs.get(ssa, r);
            let (cfg, order) = (&cfgs.0[&r], &mut cfgs.1);
            regions.insert(r, self.plan_region(ssa, cfg, order, alloc, slot, &nested, &escapes, &mut dead)?);
        }
        Some(Plan { alloc, slot, elem, root, regions, nested, dead, discard, escapes })
    }

    /// `op` 的子 region 里有要处理的：给出里面有没有写
    fn region_op(&self, ssa: &SsaCfg<'_>, op: OpId, nested: &BTreeMap<RegionId, bool>) -> Option<bool> {
        let mut found = None;
        for r in ssa.op(op).regions() {
            if let Some(&s) = nested.get(r) {
                found = Some(found.unwrap_or(false) || s);
            }
        }
        found
    }

    /// 一个 region 的合流点（剪枝的 SSA）。只扫有槽的读写、分配或要处理的区域 op 的块（由槽的使用者等找出），其余块不看
    #[allow(clippy::too_many_arguments)]
    #[allow(clippy::too_many_arguments)]
    fn plan_region(&self, ssa: &SsaCfg<'_>, cfg: &RegionCfg, order: &mut IdMap<OpId, u32>, alloc: OpId, slot: ValueId, nested: &BTreeMap<RegionId, bool>, escapes: &[OpId], dead: &mut Vec<(OpId, Access)>) -> Option<RegionPlan> {
        let blocks = &cfg.blocks;
        let n = blocks.len();
        // 要扫的块：槽的使用者、分配、持有要处理的子 region 的 op 所在的（本 region 的）块；连同块里这些 op 本身
        let mut busy = vec![false; n];
        let mut rel: Vec<Vec<OpId>> = vec![Vec::new(); n];
        let mut mark = |o: OpId| {
            if let Some(&i) = ssa.op(o).parent_block().and_then(|b| cfg.index.get(&b)) {
                busy[i] = true;
                rel[i].push(o);
            }
        };
        mark(alloc);
        for u in ssa.value(slot).uses() {
            mark(u.op);
        }
        for &sub in nested.keys() {
            if let Some(owner) = ssa.region(sub).parent() {
                mark(owner);
            }
        }
        for &e in escapes {
            mark(e);
        }
        for (i, ops) in rel.iter_mut().enumerate().filter(|(_, ops)| !ops.is_empty()) {
            in_block_order(ssa, blocks[i], order, ops);
        }
        // 各块：有没有写（分配、子 region 里写了的区域 op 都算写）、入口处第一次访问是不是读（区域 op 算读）
        let mut stores = vec![false; n];
        let mut load_first = vec![false; n];
        for i in (0..n).filter(|&i| busy[i]) {
            let mut seen = false;
            for &o in &rel[i] {
                let (reads, writes) = if o == alloc {
                    (false, true)
                } else if let Some(has) = self.region_op(ssa, o, nested) {
                    if cfg.idom[i].is_none() {
                        return None;
                    }
                    (true, has)
                } else if escapes.contains(&o) {
                    // 冷逃逸：要用到逃逸前的当前值，算一次读（不可达块里的不会有：cold_escape 要求所在块在本 region）
                    if cfg.idom[i].is_none() {
                        return None;
                    }
                    (true, false)
                } else {
                    let acc = if ssa.op(o).operands().contains(&slot) { self.promote.access(ssa, o, slot) } else { None };
                    let Some(acc @ (Access::Load(_) | Access::Store(_) | Access::Read)) = acc else { continue };
                    if cfg.idom[i].is_none() {
                        dead.push((o, acc));
                        continue;
                    }
                    (!matches!(acc, Access::Store(_)), matches!(acc, Access::Store(_)))
                };
                if !seen {
                    load_first[i] = reads;
                    seen = true;
                }
                stores[i] |= writes;
            }
        }
        // 入口处活着：入口先读，或没写过且某个后继入口处活着（从入口先读的块沿前驱往回走，按边数计）
        let busy_blocks: Vec<usize> = (0..n).filter(|&i| busy[i]).collect();
        let mut live = load_first.clone();
        let mut work: Vec<usize> = busy_blocks.iter().copied().filter(|&i| live[i]).collect();
        while let Some(s) = work.pop() {
            for &p in &cfg.preds[s] {
                if !live[p] && !stores[p] {
                    live[p] = true;
                    work.push(p);
                }
            }
        }
        // 迭代支配边界（只留入口处活着的）
        let df = &cfg.df;
        let mut phi = vec![false; n];
        let mut work: Vec<usize> = busy_blocks.iter().copied().filter(|&i| stores[i]).collect();
        while let Some(d) = work.pop() {
            for &f in &df[d] {
                if !phi[f] && live[f] {
                    phi[f] = true;
                    work.push(f);
                }
            }
        }
        // 给加参数的块传参的前驱都得能改（只看加参数的块的前驱）
        for f in (0..n).filter(|&f| phi[f]) {
            for &i in &cfg.preds[f] {
                if cfg.idom[i].is_none() {
                    continue;
                }
                let t = ssa.block(blocks[i]).last_op()?;
                if !self.branch.is_branch(ssa, t) {
                    return None;
                }
            }
        }
        Some(RegionPlan { phi, busy, ops: rel })
    }

    /// 沿支配树改写 region `r`：读换成当前值，写更新当前值；遇到子 region 要处理的区域 op 先交给它把值传进去，
    /// 处理完子 region 再取出之后的值（上游 `promoteInRegion` / `promoteInBlock`）。`entry` 是进入 region 时
    /// 槽里的值（分配所在的 region 为 `None`），`init` 是槽的初值；`at_end` 记下各块出口处的值，`args` 记下各 region 加的块参数
    #[allow(clippy::too_many_arguments)]
    fn promote_region(&self, ssa: &mut SsaCfg<'_>, plan: &Plan, cfgs: &Cfgs, r: RegionId, entry: Option<ValueId>, init: ValueId, at_end: &mut BTreeMap<BlockId, ValueId>, args_out: &mut Vec<(RegionId, Vec<Option<ValueId>>)>, dialects: &mlirformat::Dialects) {
        let rp = &plan.regions[&r];
        let cfg = &cfgs.0[&r];
        let n = cfg.blocks.len();
        let args: Vec<Option<ValueId>> = (0..n).map(|i| rp.phi[i].then(|| { let h_ty = ssa.interners().legacy_ty(&plan.elem); ssa.block_mut(cfg.blocks[i]).add_arg(h_ty, None) })).collect();
        let children = &cfg.children;
        // 只走"有关"的块（编译速度：原来每个槽都沿整棵支配树走一遍、逐块看终结符，代价是槽数 × 块数——rust-analyzer 的
        // symbols::prefill 8 万 op 上 mem2reg 要 491 s）：槽的使用者 / 分配 / 区域 op 所在的块、加参数的块、给加参数的块传参的
        // 前驱，连同它们在支配树上的祖先。别的块不改 IR、也不改往下传的当前值，跳过整棵无关子树后，有关块的访问次序不变，
        // 产物逐字节相同。有子 region 时不剪（finalize_region 要用各块出口处的值 `at_end`）
        let keep: Option<Vec<bool>> = plan.nested.is_empty().then(|| {
            let mut keep = vec![false; n];
            let mark = |mut i: usize, keep: &mut Vec<bool>| {
                while !keep[i] {
                    keep[i] = true;
                    match cfg.idom[i] {
                        Some(p) if p != i => i = p,
                        _ => break,
                    }
                }
            };
            for i in 0..n {
                if rp.busy[i] || rp.phi[i] {
                    mark(i, &mut keep);
                }
                if rp.phi[i] {
                    for &p in &cfg.preds[i] {
                        mark(p, &mut keep);
                    }
                }
            }
            keep
        });
        // （块序号，进入时的当前值）；分配之前没有当前值
        let mut stack: Vec<(usize, Option<ValueId>)> = vec![(0, entry)];
        while let Some((i, mut cur)) = stack.pop() {
            let b = cfg.blocks[i];
            if let Some(a) = args[i] {
                cur = Some(a);
            }
            // 没有槽的读写、分配与区域 op 的块不用逐个看；忙的块只看会起作用的 op（plan_region 按块里的次序排好）
            let ops: Vec<OpId> = rp.ops[i].clone();
            for o in ops {
                if !ssa.op(o).exists() {
                    continue;
                }
                if o == plan.alloc {
                    cur = Some(init);
                    continue;
                }
                if let Some(has) = self.region_op(ssa, o, &plan.nested) {
                    let reaching = cur.unwrap_or(init);
                    let entries = self.promote.setup_region(ssa, o, &plan.elem, reaching, has);
                    for (sub, def) in entries {
                        if plan.nested.contains_key(&sub) {
                            self.promote_region(ssa, plan, cfgs, sub, Some(def), init, at_end, args_out, dialects);
                        }
                    }
                    cur = Some(self.promote.finalize_region(ssa, o, &plan.elem, reaching, has, at_end));
                    continue;
                }
                if !ssa.op(o).operands().contains(&plan.slot) {
                    continue;
                }
                if plan.escapes.contains(&o) {
                    // 冷逃逸之前把当前值写回槽（逃逸之后不再回到读写这个槽的地方，见 cold_escape）
                    let st = mlirformat::dialects::llvm::StoreOp { value: cur.unwrap_or(init), addr: plan.slot, ..Default::default() };
                    let mut bld = crate::passes::conversions::Build::new(ssa, dialects);
                    bld.op(&st, At::Before(o));
                    continue;
                }
                match self.promote.access(ssa, o, plan.slot) {
                    Some(Access::Load(res)) => {
                        let v = self.promote.loaded(ssa, o, cur.unwrap_or(init));
                        ssa.value_mut(res).replace_all_uses(v);
                        ssa.op_mut(o).erase();
                    }
                    Some(Access::Store(v)) => {
                        cur = Some(self.promote.stored(ssa, o, cur.unwrap_or(init)).unwrap_or(v));
                        ssa.op_mut(o).erase();
                    }
                    Some(Access::Read) => {
                        self.promote.loaded(ssa, o, cur.unwrap_or(init));
                        ssa.op_mut(o).erase();
                    }
                    Some(Access::Discard | Access::Forward(_)) | None => {}
                }
            }
            if let Some(c) = cur {
                at_end.insert(b, c);
            }
            // 后继里加了参数的：分支补上传出的当前值
            if let Some(t) = ssa.block(b).last_op() {
                let targets: Vec<BlockId> = ssa.op(t).successors().to_vec();
                for (k, s) in targets.iter().enumerate() {
                    let Some(&si) = cfg.index.get(s) else { continue };
                    if !rp.phi[si] {
                        continue;
                    }
                    let mut vs = self.branch.operands(ssa, t, k).unwrap_or_default();
                    vs.push(cur.unwrap_or(init));
                    let ok = self.branch.set_operands(ssa, t, k, vs);
                    debug_assert!(ok, "mem2reg：改不了 `{}` 传给后继的实参", ssa.op(t).name());
                }
            }
            for &c in &children[i] {
                if keep.as_ref().is_none_or(|k| k[c]) {
                    stack.push((c, cur));
                }
            }
        }
        args_out.push((r, args));
    }

    /// 删掉没用的合流参数（MLIR `MemorySlotPromoter::removeUnusedItems`）：参数只被传给别的同样没用的合流参数
    /// （前驱分支的最后一个实参）、或根本没人用时，连同各前驱传来的实参一起删；"没用"沿分支传播，取最大不动点
    fn prune(&self, ssa: &mut SsaCfg<'_>, plan: &RegionCfg, args: &[Option<ValueId>]) {
        let n = plan.blocks.len();
        let mut dead: Vec<bool> = args.iter().map(Option::is_some).collect();
        // 块 `i` 的终结符传给各个加了参数的后继的最后一个实参：（后继序号，实参）
        let forwards = |ssa: &SsaCfg<'_>, i: usize| -> Vec<(usize, ValueId)> {
            let Some(t) = ssa.block(plan.blocks[i]).last_op() else { return Vec::new() };
            let targets: Vec<BlockId> = ssa.op(t).successors().to_vec();
            targets
                .iter()
                .enumerate()
                .filter_map(|(k, s)| {
                    let si = *plan.index.get(s)?;
                    args[si]?;
                    Some((si, *self.branch.operands(ssa, t, k)?.last()?))
                })
                .collect()
        };
        // 只有加了参数的块的前驱才可能给它们传实参：只看这些块（原来每个槽都扫全函数的块，大函数上槽数 × 块数）
        let mut srcs: Vec<usize> = (0..n).filter(|&i| args[i].is_some()).flat_map(|i| plan.preds[i].iter().copied()).collect();
        srcs.sort_unstable();
        srcs.dedup();
        let fw: Vec<Vec<(usize, ValueId)>> = srcs.iter().map(|&j| forwards(ssa, j)).collect();
        let mut changed = true;
        while changed {
            changed = false;
            // 每个值被转给没用的合流参数的次数
            let mut forwarded: IdMap<ValueId, usize> = IdMap::default();
            for &(s, v) in fw.iter().flatten() {
                if dead[s] {
                    *forwarded.entry(v).or_insert(0) += 1;
                }
            }
            for i in 0..n {
                let Some(a) = args[i].filter(|_| dead[i]) else { continue };
                if ssa.value(a).uses().len() != forwarded.get(&a).copied().unwrap_or(0) {
                    dead[i] = false;
                    changed = true;
                }
            }
        }
        // 先去掉前驱传来的实参，再删参数
        for &j in &srcs {
            let Some(t) = ssa.block(plan.blocks[j]).last_op() else { continue };
            let targets: Vec<BlockId> = ssa.op(t).successors().to_vec();
            for (k, s) in targets.iter().enumerate() {
                let Some(&si) = plan.index.get(s) else { continue };
                if args[si].is_none() || !dead[si] {
                    continue;
                }
                let mut vs = self.branch.operands(ssa, t, k).unwrap_or_default();
                vs.pop();
                let ok = self.branch.set_operands(ssa, t, k, vs);
                debug_assert!(ok, "mem2reg：改不了 `{}` 传给后继的实参", ssa.op(t).name());
            }
        }
        for i in 0..n {
            if args[i].is_some() && dead[i] {
                let b = plan.blocks[i];
                let last = ssa.block(b).args().len() - 1;
                ssa.block_mut(b).erase_arg(last);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use mlircontext::Context;
    use mlirformat::dialects::{arith, cf, func, memref, ub};
    use mlirformat::Dialects;

    use super::*;
    use crate::PassManager;

    fn run(src: &str) -> String {
        let mut ds = Dialects::new();
        ds.add(func::FuncDialect::all());
        ds.add(arith::ArithDialect::all());
        ds.add(cf::CfDialect::all());
        ds.add(memref::MemrefDialect::all());
        ds.add(ub::UbDialect::all());
        let mut ctx = Context::new();
        ds.declare_traits(&mut ctx);
        let mut ssa = ds.parse(&ctx, src, &crate::test_exec()).unwrap();
        PassManager::on("func.func").add(Mem2Reg::new()).run(PassCx::new(&ctx, &ds), &mut ssa, &crate::test_exec()).unwrap();
        ds.print(&ctx, &ssa, false, &crate::test_exec())
    }

    /// 一个块里先写后读：读换成写入的值，槽和初值都删掉
    #[test]
    fn straight_line() {
        let src = "func.func @f(%arg0: i32) -> i32 {
  %alloca = memref.alloca() : memref<i32>
  memref.store %arg0, %alloca[] : memref<i32>
  %0 = memref.load %alloca[] : memref<i32>
  return %0 : i32
}
";
        let want = "func.func @f(%arg0: i32) -> i32 {
  return %arg0 : i32
}
";
        assert_eq!(run(src), want);
    }

    /// 槽的地址经两万个下标为 0 的 `getelementptr` 一个接一个地传：都没有别的用处，在小栈的线程上也全删掉，槽照样提升
    #[test]
    #[cfg_attr(miri, ignore = "两万个 op，Miri 太慢")]
    fn long_alias_chain_on_a_small_stack() {
        let body: alloc::string::String = (1..=20_000).map(|i| alloc::format!("  %p{i} = llvm.getelementptr %p{}[0] : (!llvm.ptr) -> !llvm.ptr, i8\n", i - 1)).collect();
        let src = alloc::format!("llvm.func @f(%x: i64, %n: i64) -> i64 {{\n  %p0 = llvm.alloca %n x i64 : (i64) -> !llvm.ptr\n  llvm.store %x, %p0 : i64, !llvm.ptr\n{body}  %y = llvm.load %p0 : !llvm.ptr -> i64\n  llvm.return %y : i64\n}}\n").replace("%n x", "%c1 x").replace("-> i64 {\n", "-> i64 {\n  %c1 = llvm.mlir.constant(1 : i64) : i64\n");
        let mut ds = Dialects::new();
        ds.add(mlirformat::dialects::llvm::LlvmDialect::all());
        let mut ctx = Context::new();
        ds.declare_traits(&mut ctx);
        let mut ssa = ds.parse(&ctx, &src, &crate::test_exec()).unwrap();
        let go = || PassManager::on("llvm.func").add(Mem2Reg::new()).run(PassCx::new(&ctx, &ds), &mut ssa, &crate::one_thread()).unwrap();
        std::thread::scope(|s| std::thread::Builder::new().stack_size(256 << 10).spawn_scoped(s, go).unwrap().join().unwrap());
        let out = ds.print(&ctx, &ssa, false, &crate::test_exec());
        assert!(!out.contains("getelementptr") && !out.contains("alloca") && out.contains("llvm.return %arg0"), "{}", &out[..out.len().min(400)]);
    }

    /// 没写过就读：读到初值 `ub.poison`（建在入口块开头）
    #[test]
    fn load_default() {
        let src = "func.func @f() -> f32 {
  %alloca = memref.alloca() : memref<1xf32>
  %c0 = arith.constant 0 : index
  %0 = memref.load %alloca[%c0] : memref<1xf32>
  return %0 : f32
}
";
        let want = "func.func @f() -> f32 {
  %0 = ub.poison : f32
  %c0 = arith.constant 0 : index
  return %0 : f32
}
";
        assert_eq!(run(src), want);
    }

    /// 两路各写一次，汇合处读：汇合块加一个参数，两边分支各传自己写的值
    #[test]
    fn diamond() {
        let src = "func.func @f(%arg0: i1, %arg1: i32, %arg2: i32) -> i32 {
  %alloca = memref.alloca() : memref<i32>
  cf.cond_br %arg0, ^bb1, ^bb2
^bb1:  // pred: ^bb0
  memref.store %arg1, %alloca[] : memref<i32>
  cf.br ^bb3
^bb2:  // pred: ^bb0
  memref.store %arg2, %alloca[] : memref<i32>
  cf.br ^bb3
^bb3:  // 2 preds: ^bb1, ^bb2
  %0 = memref.load %alloca[] : memref<i32>
  return %0 : i32
}
";
        let want = "func.func @f(%arg0: i1, %arg1: i32, %arg2: i32) -> i32 {
  cf.cond_br %arg0, ^bb1, ^bb2
^bb1:  // pred: ^bb0
  cf.br ^bb3(%arg1 : i32)
^bb2:  // pred: ^bb0
  cf.br ^bb3(%arg2 : i32)
^bb3(%0: i32):  // 2 preds: ^bb1, ^bb2
  return %0 : i32
}
";
        assert_eq!(run(src), want);
    }

    /// 循环：循环头加参数，入口传初值 poison，回边传新值；出口的读用循环头的参数
    #[test]
    fn loop_header() {
        let src = "func.func @f(%arg0: i32) -> i32 {
  %c1_i32 = arith.constant 1 : i32
  %alloca = memref.alloca() : memref<i32>
  cf.br ^bb1
^bb1:  // 2 preds: ^bb0, ^bb1
  %0 = memref.load %alloca[] : memref<i32>
  %1 = arith.addi %0, %c1_i32 : i32
  memref.store %1, %alloca[] : memref<i32>
  %2 = arith.cmpi slt, %1, %arg0 : i32
  cf.cond_br %2, ^bb1, ^bb2
^bb2:  // pred: ^bb1
  %3 = memref.load %alloca[] : memref<i32>
  return %3 : i32
}
";
        let want = "func.func @f(%arg0: i32) -> i32 {
  %0 = ub.poison : i32
  %c1_i32 = arith.constant 1 : i32
  cf.br ^bb1(%0 : i32)
^bb1(%1: i32):  // 2 preds: ^bb0, ^bb1
  %2 = arith.addi %1, %c1_i32 : i32
  %3 = arith.cmpi slt, %2, %arg0 : i32
  cf.cond_br %3, ^bb1(%2 : i32), ^bb2
^bb2:  // pred: ^bb1
  return %2 : i32
}
";
        assert_eq!(run(src), want);
    }

    /// 不能提升的不动：多个元素的槽；槽被当作值传出去
    #[test]
    fn not_promotable() {
        let src = "func.func @f(%arg0: i32) -> memref<i32> {
  %c0 = arith.constant 0 : index
  %alloca = memref.alloca() : memref<2xi32>
  memref.store %arg0, %alloca[%c0] : memref<2xi32>
  %0 = memref.load %alloca[%c0] : memref<2xi32>
  %alloca_0 = memref.alloca() : memref<i32>
  memref.store %0, %alloca_0[] : memref<i32>
  return %alloca_0 : memref<i32>
}
";
        assert_eq!(run(src), src);
    }

    /// 通用格式读入的 `cf.switch`（分组须经结构体整理，否则改不了它传给后继的实参）：各分支给合流块补上实参
    #[test]
    fn generic_switch() {
        let src = r#"func.func @f(%arg0: i32, %arg1: i32) -> i32 {
  %c7 = arith.constant 7 : i32
  %alloca = memref.alloca() : memref<i32>
  memref.store %arg1, %alloca[] : memref<i32>
  "cf.switch"(%arg0)[^bb2, ^bb1, ^bb2] <{case_operand_segments = array<i32: 0, 0>, case_values = dense<[0, 1]> : vector<2xi32>, operandSegmentSizes = array<i32: 1, 0, 0>}> : (i32) -> ()
^bb1:
  memref.store %c7, %alloca[] : memref<i32>
  cf.br ^bb2
^bb2:
  %0 = memref.load %alloca[] : memref<i32>
  return %0 : i32
}
"#;
        let want = "func.func @f(%arg0: i32, %arg1: i32) -> i32 {
  %c7_i32 = arith.constant 7 : i32
  cf.switch %arg0 : i32, [
    default: ^bb2(%arg1 : i32),
    0: ^bb1,
    1: ^bb2(%arg1 : i32)
  ]
^bb1:  // pred: ^bb0
  cf.br ^bb2(%c7_i32 : i32)
^bb2(%0: i32):  // 3 preds: ^bb0, ^bb0, ^bb1
  return %0 : i32
}
";
        assert_eq!(run(src), want);
    }
}
