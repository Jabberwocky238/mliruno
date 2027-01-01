//! 区域拆分（照 LLVM `RegAllocGreedy::tryRegionSplit` + `SpillPlacement`，笔记见
//! `~/.cache/mliruno-share/llvm-study/backend-spillplacement.md`）：一个 bundle 所有寄存器都冲突、要拆时，
//! 对候选物理寄存器 P 按块决定"值在各块边界上放寄存器还是放栈"——热块留在 P 里，只在干涉（调用 clobber、
//! 别的区间占用）所在的块边界存取。
//!
//! 图：节点是边捆（一个块的出口与它各后继的入口并成一个；值在一个捆上只有一个位置），块是连接入口捆与出口捆的边，
//! 权为块频率。有使用的块按 P 的干涉给入口 / 出口加偏置；块内无使用、P 无干涉的块加链接（两端倾向同值）；
//! 迭代到不变（Hopfield 式），偏向寄存器的捆就是拆分区域。

use alloc::vec;
use alloc::vec::Vec;

use smallvec::SmallVec;

use super::{Env, LiveBundleIndex, LiveRangeKey, LiveRangeList, LiveRangeListEntry, PRegIndex, UseList};
use crate::ion::data_structures::CodeRange;
use crate::{Block, Function, Machine, PReg, ProgPoint, RegClass};

/// 边捆：块 `b` 的入口捆、出口捆（块出口与各后继入口并为一个）
pub(crate) struct EdgeBundles {
    ends: Vec<[u32; 2]>,
    count: u32,
    /// 边捆 → 当前 bundle 的局部编号（没碰到的为 `u32::MAX`）；只在 [`localize`](Self::localize) 里用，用完复原
    local: Vec<u32>,
}

impl EdgeBundles {
    pub(crate) fn new<F: Function>(f: &F) -> Self {
        let n = f.num_blocks();
        let mut parent: Vec<u32> = (0..2 * n as u32).collect();
        fn find(p: &mut [u32], mut x: u32) -> u32 {
            while p[x as usize] != x {
                p[x as usize] = p[p[x as usize] as usize];
                x = p[x as usize];
            }
            x
        }
        for b in 0..n {
            for &s in f.block_succs(Block::new(b)) {
                let (a, c) = (find(&mut parent, 2 * b as u32 + 1), find(&mut parent, 2 * s.index() as u32));
                if a != c {
                    parent[a as usize] = c;
                }
            }
        }
        let mut id = vec![u32::MAX; 2 * n];
        let (mut count, mut ends) = (0u32, Vec::with_capacity(n));
        for b in 0..n {
            let mut e = [0u32; 2];
            for (k, slot) in e.iter_mut().enumerate() {
                let r = find(&mut parent, (2 * b + k) as u32) as usize;
                if id[r] == u32::MAX {
                    id[r] = count;
                    count += 1;
                }
                *slot = id[r];
            }
            ends.push(e);
        }
        Self { ends, count, local: vec![u32::MAX; count as usize] }
    }

    /// `blocks` 各块的入口捆 / 出口捆，按碰到的次序重新编号；连同碰到几个捆。求解只看这些捆，工作量随 bundle 活跃的
    /// 块数走，不随全函数的捆数走
    fn localize(&mut self, blocks: &[LiveBlock]) -> (Vec<[usize; 2]>, usize) {
        let mut count = 0u32;
        let ends = blocks
            .iter()
            .map(|lb| {
                self.ends[lb.block].map(|g| {
                    let l = &mut self.local[g as usize];
                    if *l == u32::MAX {
                        *l = count;
                        count += 1;
                    }
                    *l as usize
                })
            })
            .collect();
        for lb in blocks {
            for g in self.ends[lb.block] {
                self.local[g as usize] = u32::MAX;
            }
        }
        (ends, count as usize)
    }
}

/// 块边界上对值位置的偏好（LLVM `SpillPlacement::BorderConstraint`）
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Border {
    DontCare,
    PrefReg,
    PrefSpill,
    MustSpill,
}

/// bundle 活跃的一个块
#[derive(Clone, Copy, Debug)]
struct LiveBlock {
    block: usize,
    live_in: bool,
    live_out: bool,
    /// 块里第一次 / 最后一次使用（没有使用：穿过的块）
    uses: Option<(ProgPoint, ProgPoint)>,
}

/// 求解图的一个节点（边捆）
#[derive(Clone, Default)]
struct Node {
    bias_p: f32,
    bias_n: f32,
    /// -1 栈、0 未定（按栈）、1 寄存器
    value: i8,
    links: SmallVec<[(f32, u32); 4]>,
    sum_links: f32,
    /// 已激活（放进了 active）
    active: bool,
}

impl Node {
    /// 换下一个候选：清空，留着 `links` 的空间
    fn reset(&mut self) {
        self.links.clear();
        *self = Node { links: core::mem::take(&mut self.links), ..Node::default() };
    }

    fn prefer_reg(&self) -> bool {
        self.value > 0
    }

    fn must_spill(&self) -> bool {
        self.bias_n >= self.bias_p + self.sum_links
    }

    fn add_bias(&mut self, freq: f32, b: Border) {
        match b {
            Border::PrefReg => self.bias_p += freq,
            Border::PrefSpill => self.bias_n += freq,
            Border::MustSpill => self.bias_n = f32::INFINITY,
            Border::DontCare => {}
        }
    }

    fn add_link(&mut self, to: u32, w: f32) {
        self.sum_links += w;
        match self.links.iter_mut().find(|l| l.1 == to) {
            Some(l) => l.0 += w,
            None => self.links.push((w, to)),
        }
    }
}

/// 一个 bundle 的求解输入：活跃的各块、它们两端的边捆（局部编号，与 `blocks` 一一对应）
struct Region {
    blocks: Vec<LiveBlock>,
    /// 其中有使用的（`blocks` 的下标）：各候选先只看这几块，多半就能断定不行
    used: Vec<usize>,
    ends: Vec<[usize; 2]>,
    /// 局部边捆数
    count: usize,
    /// 迭代次数上限（按全函数的边捆数）
    limit: usize,
}

/// 一个候选寄存器在各活跃块两端定下的约束、块里有没有干涉，与免不了的存取代价：求解的全部输入
#[derive(PartialEq)]
struct Constraints {
    blocks: Vec<(Border, Border, bool)>,
    cost: f32,
}

/// 区域拆分的结果：候选寄存器、代价（块频率加权的存取条数）、各边捆（局部编号）是否放寄存器
pub(crate) struct Plan {
    pub(crate) reg: PReg,
    pub(crate) cost: f32,
    pub(crate) in_reg: Vec<bool>,
}

impl<'a, F: Function, M: Machine> Env<'a, F, M> {
    /// 块 `b` 的全局频率：`block_freq` 只是相对最内层循环头的（0..=1），照溢出权重（`spill_weight_from_constraint`）的口径
    /// 每层循环再乘 4。不乘的话环里的块和环外的一样热，"进环复制一次"比不过"调用块前后存取"（epsilon_closure：capture
    /// 块每两圈走一次，值却没拿被调者保存的寄存器）
    fn global_freq(&self, b: usize) -> f32 {
        let cfg = &self.ctx.cfginfo;
        cfg.block_freq[b]
    }

    /// bundle 活跃的各块（按块序），带入口 / 出口活跃与块内首末使用
    fn live_blocks(&self, bundle: LiveBundleIndex) -> Vec<LiveBlock> {
        let cfg = &self.ctx.cfginfo;
        let mut out: Vec<LiveBlock> = Vec::new();
        for entry in &self.ctx.bundles[bundle].ranges {
            let r = entry.range;
            let first = cfg.insn_block[r.from.inst().index()].index();
            let last = cfg.insn_block[r.to.prev().inst().index()].index();
            // 区间有序、不重叠，块号随指令单调：同一块只可能是刚放进去的最后一个（原来倒着线性找，长区间是平方级）
            for b in first..=last {
                let live_in = r.from <= cfg.block_entry[b];
                let live_out = r.to > cfg.block_exit[b];
                match out.last_mut().filter(|x| x.block == b) {
                    Some(x) => {
                        x.live_in |= live_in;
                        x.live_out |= live_out;
                    }
                    None => out.push(LiveBlock { block: b, live_in, live_out, uses: None }),
                }
            }
            for u in &self.ctx.ranges[entry.index].uses {
                let b = cfg.insn_block[u.pos.inst().index()].index();
                if let Some(x) = out.binary_search_by_key(&b, |x| x.block).ok().and_then(|i| out.get_mut(i)) {
                    x.uses = Some(match x.uses {
                        None => (u.pos, u.pos),
                        Some((f, l)) => (f.min(u.pos), l.max(u.pos)),
                    });
                }
            }
        }
        out.sort_by_key(|x| x.block);
        out
    }

    /// 按块序依次问各块：物理寄存器 `preg` 在块里的干涉范围（第一个、最后一个被占的点），没有为 `None`。占用表跟着往前走，
    /// 隔得远才重新查找（每块查一次时，大函数里这是分配最大的一项）
    fn interference(&self, preg: PRegIndex) -> impl FnMut(usize) -> Option<(ProgPoint, ProgPoint)> + '_ {
        /// 往前走这么多段还没到就重新查找
        const STEPS: usize = 8;
        let cfg = &self.ctx.cfginfo;
        let held = &self.ctx.pregs[preg.index()].allocations.btree;
        let from = move |p: ProgPoint| held.range(LiveRangeKey { from: p.to_index(), to: p.to_index() + 1 }..).map(|(k, _)| *k).peekable();
        let mut next = None;
        move |b| {
            let (entry, exit) = (cfg.block_entry[b], cfg.block_exit[b]);
            let next = next.get_or_insert_with(|| from(entry));
            let before = |k: &LiveRangeKey| k.to <= entry.to_index();
            if (0..STEPS).all(|_| next.next_if(before).is_some()) && next.peek().is_some_and(before) {
                *next = from(entry);
            }
            let first = next.peek().filter(|k| k.from <= exit.to_index())?.to_range();
            let mut last = first;
            // 伸到后面块里的那一段留着
            while let Some(k) = next.next_if(|k| k.from <= exit.to_index() && k.to <= exit.to_index() + 1) {
                last = k.to_range();
            }
            if let Some(k) = next.peek().filter(|k| k.from <= exit.to_index()) {
                last = k.to_range();
            }
            Some((first.from.max(entry), last.to.prev().min(exit)))
        }
    }

    /// 对候选寄存器 `preg` 求区域拆分（SpillPlacement）：返回各边捆是否放寄存器与代价；没有一处放寄存器、
    /// 代价不会低于 `best`、或与前面的候选（`seen`）约束全同（结果也就一样）时为 `None`。`nodes` 是各候选共用的工作区
    fn region_split_plan(&self, region: &Region, preg: PReg, best: f32, seen: &mut Vec<Constraints>, nodes: &mut Vec<Node>) -> Option<Plan> {
        let cfg = &self.ctx.cfginfo;
        let pi = PRegIndex::new(preg.index());
        let freq = |b: usize| self.global_freq(b);
        let threshold = (freq(self.func.entry_block().index()) / 8192.0).max(f32::MIN_POSITIVE);
        // 有使用的块按干涉定入口 / 出口的约束，累计其中免不了的存取
        let mut static_cost = 0.0f32;
        let mut cons = vec![(Border::DontCare, Border::DontCare, false); region.blocks.len()];
        let mut wanted = false;
        let mut interference = self.interference(pi);
        for &i in &region.used {
            let lb = &region.blocks[i];
            let b = lb.block;
            let Some((first, last)) = lb.uses else { continue };
            let (entry, exit) = (cfg.block_entry[b], cfg.block_exit[b]);
            let mut e = if lb.live_in { Border::PrefReg } else { Border::DontCare };
            let mut x = if lb.live_out { Border::PrefReg } else { Border::DontCare };
            let intf = interference(b);
            if let Some((fi, li)) = intf {
                let mut ins = 0u32;
                if lb.live_in {
                    if fi <= entry {
                        e = Border::MustSpill;
                        ins += 1;
                    } else if fi < first {
                        e = Border::PrefSpill;
                        ins += 1;
                    } else if fi < last {
                        ins += 1;
                    }
                }
                if lb.live_out {
                    if li >= exit {
                        x = Border::MustSpill;
                        ins += 1;
                    } else if li > last {
                        x = Border::PrefSpill;
                        ins += 1;
                    } else if li > first {
                        ins += 1;
                    }
                }
                static_cost += ins as f32 * freq(b);
                // 总代价只会在它上面加非负项，不会再低于 `best`
                if static_cost >= best {
                    return None;
                }
            }
            wanted |= e == Border::PrefReg || x == Border::PrefReg;
            cons[i] = (e, x, intf.is_some());
        }
        // 没有一处倾向寄存器，求解的结果就是处处放栈
        if !wanted {
            return None;
        }
        // 穿过的块有干涉偏向栈
        let mut interference = self.interference(pi);
        for (lb, con) in region.blocks.iter().zip(&mut cons).filter(|(lb, _)| lb.uses.is_none()) {
            let b = lb.block;
            if let Some((fi, li)) = interference(b) {
                let e = if fi <= cfg.block_entry[b] { Border::MustSpill } else { Border::PrefSpill };
                let x = if li >= cfg.block_exit[b] { Border::MustSpill } else { Border::PrefSpill };
                *con = (e, x, true);
            }
        }
        // 大函数里八成多的候选与前面某个一样（都空着，或都被同样的调用占着）
        let input = Constraints { blocks: cons, cost: static_cost };
        if seen.contains(&input) {
            return None;
        }
        seen.push(input);
        let cons = &seen[seen.len() - 1].blocks;
        nodes.truncate(region.count);
        nodes.iter_mut().for_each(Node::reset);
        nodes.resize(region.count, Node::default());
        let mut active: Vec<u32> = Vec::new();
        // 激活与否记在节点上（原来 `active.contains` 是平方级），active 里的次序不变
        let activate = |n: u32, active: &mut Vec<u32>, nodes: &mut Vec<Node>| {
            if !nodes[n as usize].active {
                nodes[n as usize].active = true;
                active.push(n);
                nodes[n as usize].sum_links = threshold;
            }
        };
        // 穿过的块无干涉加链接
        for ((lb, &[ib, ob]), con) in region.blocks.iter().zip(&region.ends).zip(cons) {
            if lb.uses.is_none() && !con.2 && ib != ob {
                let w = freq(lb.block);
                activate(ib as u32, &mut active, nodes);
                activate(ob as u32, &mut active, nodes);
                nodes[ib].add_link(ob as u32, w);
                nodes[ob].add_link(ib as u32, w);
            }
        }
        for ((lb, &[ib, ob]), &(e, x, _)) in region.blocks.iter().zip(&region.ends).zip(cons) {
            let b = lb.block;
            if e != Border::DontCare {
                activate(ib as u32, &mut active, nodes);
                nodes[ib].add_bias(freq(b), e);
            }
            if x != Border::DontCare {
                activate(ob as u32, &mut active, nodes);
                nodes[ob].add_bias(freq(b), x);
            }
        }
        // 迭代：节点按偏置与邻居的加权和取值，变了就把意见不同的邻居放进待办
        let update = |n: usize, nodes: &mut Vec<Node>| -> bool {
            let (mut sn, mut sp) = (nodes[n].bias_n, nodes[n].bias_p);
            for &(w, m) in &nodes[n].links {
                match nodes[m as usize].value {
                    -1 => sn += w,
                    1 => sp += w,
                    _ => {}
                }
            }
            let before = nodes[n].prefer_reg();
            nodes[n].value = if sn >= sp + threshold {
                -1
            } else if sp >= sn + threshold {
                1
            } else {
                0
            };
            before != nodes[n].prefer_reg()
        };
        let mut todo: Vec<u32> = Vec::new();
        for &n in &active {
            if update(n as usize, nodes) {
                todo.extend(nodes[n as usize].links.iter().map(|l| l.1));
            }
        }
        let mut limit = region.limit;
        while let Some(n) = todo.pop() {
            if limit == 0 {
                break;
            }
            limit -= 1;
            if update(n as usize, nodes) {
                let v = nodes[n as usize].value;
                todo.extend(nodes[n as usize].links.iter().filter(|l| nodes[l.1 as usize].value != v).map(|l| l.1));
            }
        }
        let in_reg: Vec<bool> = nodes.iter().map(|n| n.prefer_reg() && !n.must_spill()).collect();
        if !in_reg.iter().any(|&r| r) {
            return None;
        }
        // 代价（LLVM calcGlobalSplitCost）：有使用的块边界与约束不符的地方各一次存取；穿过的块两端位置不同一次、
        // 两端都在寄存器但块内有干涉两次
        let mut cost = static_cost;
        for ((lb, &[ib, ob]), &(e, x, intf)) in region.blocks.iter().zip(&region.ends).zip(cons) {
            let b = lb.block;
            let (ri, ro) = (in_reg[ib], in_reg[ob]);
            if lb.uses.is_some() {
                let mut ins = 0u32;
                if lb.live_in {
                    ins += u32::from(ri != (e == Border::PrefReg));
                }
                if lb.live_out {
                    ins += u32::from(ro != (x == Border::PrefReg));
                }
                cost += ins as f32 * freq(b);
            } else if ri || ro {
                if ri && ro {
                    if intf {
                        cost += 2.0 * freq(b);
                    }
                } else {
                    cost += freq(b);
                }
            }
        }
        Some(Plan { reg: preg, cost, in_reg })
    }

    /// 整段溢出的代价：每次使用一次存取，按所在块频率计
    fn bundle_use_cost(&self, bundle: LiveBundleIndex) -> f32 {
        let cfg = &self.ctx.cfginfo;
        let mut c = 0.0f32;
        for entry in &self.ctx.bundles[bundle].ranges {
            for u in &self.ctx.ranges[entry.index].uses {
                c += self.global_freq(cfg.insn_block[u.pos.inst().index()].index());
            }
        }
        c
    }

    /// 非最小 bundle 第一次要拆时试区域拆分（LLVM `tryRegionSplit`）：对 `class` 的各候选寄存器（`limit` 以下）求解，
    /// 取代价最小、且低于整段溢出代价的切法并执行；切了返回真
    pub(crate) fn try_region_split(&mut self, bundle: LiveBundleIndex, class: RegClass, limit: Option<usize>) -> bool {
        if self.ctx.spillsets[self.ctx.bundles[bundle].spillset].splits > 0 {
            return false;
        }
        let mut eb = match self.ctx.edge_bundles.take() {
            Some(eb) => eb,
            None => EdgeBundles::new(self.func),
        };
        let blocks = self.live_blocks(bundle);
        let (ends, count) = eb.localize(&blocks);
        let used = (0..blocks.len()).filter(|&i| blocks[i].uses.is_some()).collect();
        let region = Region { blocks, used, ends, count, limit: eb.count as usize * 10 };
        self.ctx.edge_bundles = Some(eb);
        let (mut seen, mut nodes) = (Vec::new(), Vec::new());
        let mut best_cost = self.bundle_use_cost(bundle);
        let mut best: Option<Plan> = None;
        let cands: Vec<PReg> = self.env.preferred(class).into_iter().chain(self.env.non_preferred(class)).collect();
        for preg in cands {
            if limit.is_some_and(|l| preg.hw_enc() >= l) {
                continue;
            }
            if let Some(p) = self.region_split_plan(&region, preg, best_cost, &mut seen, &mut nodes) {
                if p.cost < best_cost {
                    best_cost = p.cost;
                    best = Some(p);
                }
            }
        }
        best.is_some_and(|plan| self.apply_region_split(bundle, &plan, &region))
    }

    /// 按求解结果切 bundle（LLVM `splitAroundRegion`）：两侧边界都在寄存器、候选寄存器块内无干涉的块进寄存器段
    /// （原 bundle，提示该寄存器），其余进新 bundle 照常重排；段间的存取由连接搬运生成
    fn apply_region_split(&mut self, bundle: LiveBundleIndex, plan: &Plan, region: &Region) -> bool {
        let mut interference = self.interference(PRegIndex::new(plan.reg.index()));
        let dest: Vec<(usize, bool)> = region
            .blocks
            .iter()
            .zip(&region.ends)
            .map(|(lb, &[ib, ob])| {
                let b = lb.block;
                let (ib, ob) = (plan.in_reg[ib], plan.in_reg[ob]);
                let sides = (!lb.live_in || ib) && (!lb.live_out || ob);
                let touches = (lb.live_in && ib) || (lb.live_out && ob) || (!lb.live_in && !lb.live_out);
                (b, sides && touches && interference(b).is_none())
            })
            .collect();
        drop(interference);
        if !dest.iter().any(|d| d.1) || dest.iter().all(|d| d.1) {
            return false;
        }
        let in_reg = |b: usize| dest.binary_search_by_key(&b, |d| d.0).map_or(false, |i| dest[i].1);
        let spillset = self.ctx.bundles[bundle].spillset;
        let empty = LiveRangeList::new_in(self.ctx.bump());
        let old = core::mem::replace(&mut self.ctx.bundles[bundle].ranges, empty);
        let mut reg_list = LiveRangeList::new_in(self.ctx.bump());
        let mut rest_list = LiveRangeList::new_in(self.ctx.bump());
        for entry in old.iter() {
            let (lr, r) = (entry.index, entry.range);
            let cfg = &self.ctx.cfginfo;
            let (fb, lb) = (cfg.insn_block[r.from.inst().index()].index(), cfg.insn_block[r.to.prev().inst().index()].index());
            // 在去处改变的块入口处切开
            let mut pieces: SmallVec<[(CodeRange, bool); 4]> = SmallVec::new();
            let (mut start, mut cur) = (r.from, in_reg(fb));
            for b in fb + 1..=lb {
                let d = in_reg(b);
                if d != cur {
                    let cut = cfg.block_entry[b];
                    pieces.push((CodeRange { from: start, to: cut }, cur));
                    start = cut;
                    cur = d;
                }
            }
            pieces.push((CodeRange { from: start, to: r.to }, cur));
            if pieces.len() == 1 {
                if cur { reg_list.push(*entry) } else { rest_list.push(*entry) }
                continue;
            }
            let uses: Vec<crate::ion::data_structures::Use> = self.ctx.ranges[lr].uses.iter().cloned().collect();
            let vreg = self.ctx.ranges[lr].vreg;
            for (i, &(cr, d)) in pieces.iter().enumerate() {
                let idx = if i == 0 {
                    lr
                } else {
                    let n = self.ctx.ranges.add(cr, self.ctx.scratch_bump.clone());
                    self.ctx.ranges[n].vreg = vreg;
                    self.ctx.vregs[vreg].ranges.push(LiveRangeListEntry { range: cr, index: n });
                    n
                };
                let mut ul = UseList::new_in(self.ctx.bump());
                ul.extend(uses.iter().filter(|u| u.pos >= cr.from && u.pos < cr.to).cloned());
                self.ctx.ranges[idx].uses = ul;
                self.ctx.ranges[idx].range = cr;
                self.recompute_range_properties(idx);
                let e = LiveRangeListEntry { range: cr, index: idx };
                if d { reg_list.push(e) } else { rest_list.push(e) }
            }
        }
        self.ctx.spillsets[spillset].splits += 1;
        for e in reg_list.iter() {
            self.ctx.ranges[e.index].bundle = bundle;
        }
        self.ctx.bundles[bundle].ranges = reg_list;
        let rest = self.ctx.bundles.add(self.ctx.scratch_bump.clone());
        self.ctx.bundles[rest].spillset = spillset;
        for e in rest_list.iter() {
            self.ctx.ranges[e.index].bundle = rest;
        }
        self.ctx.bundles[rest].ranges = rest_list;
        // 其余段的提示：段里有固定寄存器的使用（入口形参、调用实参）就取那个寄存器（同 LLVM 拆出的各段按段内拷贝取提示：
        // epsilon_closure 入口形参每次调用先倒到别的实参寄存器再存栈，约 26M 条搬运）；没有就提示同一个候选寄存器，能用它的
        // 地方段间不必复制（regex search：基址 %8 环内段 x20、其余段无提示分到 x24，热环进出各倒一次，约 13M 条）
        let rest_hint = self.ctx.bundles[rest]
            .ranges
            .iter()
            .flat_map(|e| self.ctx.ranges[e.index].uses.iter())
            .find_map(|u| match u.operand.constraint() {
                crate::OperandConstraint::FixedReg(p) => Some(p),
                _ => None,
            })
            .unwrap_or(plan.reg);
        for (b, hint) in [(bundle, plan.reg), (rest, rest_hint)] {
            if !self.ctx.bundles[b].ranges.is_empty() {
                self.recompute_bundle_properties(b);
                let prio = self.ctx.bundles[b].prio;
                self.ctx.allocation_queue.insert(b, prio as usize, hint);
            }
        }
        true
    }

    /// 同一个值拆出、各自分到寄存器的几段，分配完后能整组改到其中一段已用的寄存器就改（LLVM 对已分配值的重新着色）：
    /// 拆分时那个寄存器被别的值占着，之后别的值被驱逐 / 拆开就空了，段间的寄存器复制随之消失。只整组改，改不全就原样
    /// 退回，复制只减不增；目标寄存器已有一段在用，不多出要保存的被调用者保存寄存器。regex epsilon_closure：环不变量
    /// 拆分时被调用者保存寄存器都占着，环内段拿了 x18、跨调用段后来拿 x27，每走一次调用路径 x18 → x27、回环 x27 → x18
    pub(crate) fn rejoin_split_siblings(&mut self) {
        let mut groups: Vec<(u32, LiveBundleIndex)> = (0..self.ctx.bundles.len())
            .map(LiveBundleIndex::new)
            .filter(|&b| !self.ctx.bundles[b].ranges.is_empty() && self.ctx.bundles[b].allocation.as_reg().is_some())
            .map(|b| (self.ctx.bundles[b].spillset.index() as u32, b))
            .collect();
        groups.sort_unstable();
        let mut scratch = core::mem::take(&mut self.ctx.scratch_bundle);
        let mut i = 0;
        while i < groups.len() {
            let j = i + groups[i..].iter().take_while(|g| g.0 == groups[i].0).count();
            let members: SmallVec<[LiveBundleIndex; 8]> = groups[i..j].iter().map(|g| g.1).collect();
            i = j;
            let reg_of = |env: &Self, b: LiveBundleIndex| env.ctx.bundles[b].allocation.as_reg().unwrap();
            let mut regs: SmallVec<[PReg; 8]> = members.iter().map(|&b| reg_of(self, b)).collect();
            regs.sort_unstable_by_key(|r| r.index());
            regs.dedup();
            if regs.len() < 2 {
                continue;
            }
            // 先试已占范围最长的寄存器：要挪的段最少
            let len = |env: &Self, r: PReg| -> u32 {
                members.iter().filter(|&&b| reg_of(env, b) == r).flat_map(|&b| env.ctx.bundles[b].ranges.iter()).map(|e| e.range.len() as u32).sum()
            };
            regs.sort_by_key(|&r| core::cmp::Reverse(len(self, r)));
            for &target in &regs {
                let movers: SmallVec<[(LiveBundleIndex, PReg); 8]> =
                    members.iter().map(|&b| (b, reg_of(self, b))).filter(|&(_, r)| r != target).collect();
                let fits = |env: &Self, b: LiveBundleIndex| match env.compute_requirement(b) {
                    Ok(crate::ion::requirement::Requirement::Any | crate::ion::requirement::Requirement::Register) => true,
                    Ok(crate::ion::requirement::Requirement::Limit(l)) => target.hw_enc() < l,
                    Ok(crate::ion::requirement::Requirement::FixedReg(p)) => p == target,
                    _ => false,
                };
                if !movers.iter().all(|&(b, _)| fits(self, b)) {
                    continue;
                }
                let mut moved = 0;
                // 为腾出目标寄存器换到被挪段原寄存器上的别的段（重新着色时让干涉方换位）
                let mut swapped: SmallVec<[LiveBundleIndex; 8]> = SmallVec::new();
                for &(b, orig) in &movers {
                    self.unassign_bundle(b);
                    let conflicts: SmallVec<[LiveBundleIndex; 4]> =
                        match self.try_to_allocate_bundle_to_reg(b, PRegIndex::new(target.index()), None, &mut scratch) {
                            super::process::AllocRegResult::Allocated(_) => {
                                moved += 1;
                                continue;
                            }
                            super::process::AllocRegResult::Conflict(c, _) => {
                                let mut c: SmallVec<[LiveBundleIndex; 4]> = c.iter().copied().collect();
                                c.sort_unstable();
                                c.dedup();
                                c
                            }
                            _ => break,
                        };
                    if self.swap_into(b, target, orig, &conflicts, &members, &groups, &mut scratch) {
                        swapped.extend(conflicts.iter().copied());
                        moved += 1;
                    } else {
                        break;
                    }
                }
                if moved == movers.len() {
                    trace!("rejoin: spillset {} -> {:?} (swapped {:?})", groups[i - 1].0, target, swapped);
                    break;
                }
                // 改不全：已改的从目标拆下、换过来的段拆下放回目标，再全部回原寄存器（原位置都空着，必成）
                for &(b, _) in &movers[..moved] {
                    self.unassign_bundle(b);
                }
                swapped.sort_unstable();
                swapped.dedup();
                for &b in &swapped {
                    self.unassign_bundle(b);
                }
                for &b in &swapped {
                    let r = self.try_to_allocate_bundle_to_reg(b, PRegIndex::new(target.index()), None, &mut scratch);
                    debug_assert!(matches!(r, super::process::AllocRegResult::Allocated(_)));
                }
                // 拆下过的只有前 moved 段与失败的那一段；之后的段还在原寄存器上
                for &(b, orig) in &movers[..(moved + 1).min(movers.len())] {
                    let r = self.try_to_allocate_bundle_to_reg(b, PRegIndex::new(orig.index()), None, &mut scratch);
                    debug_assert!(matches!(r, super::process::AllocRegResult::Allocated(_)));
                }
            }
        }
        self.ctx.scratch_bundle = scratch;
    }

    /// 腾空被调用者保存寄存器（LLVM 的 CSRCost：首次用被调用者保存寄存器要在序言 / 尾声存取）：分配某段时调用者保存寄存器
    /// 恰好都占着，它就落进被调用者保存寄存器；之后别的段被驱逐 / 拆开，调用者保存寄存器空了也不会回头。对每个用到的被调用者
    /// 保存寄存器 P（段少的先试），把 P 上的段按 spillset 分组，每组整体改名到一个在组内各段整个范围里都空着、满足 Limit 的
    /// 寄存器：调用者保存的，或别的已经在用（本来就要保存）的被调用者保存的；组内整体改名，拷贝关系不变。所有组都挪走 P 才
    /// 腾空，否则全部退回。调用破坏已记在冲突表里，跨调用的段挪不到调用者保存寄存器。P 上有固定保留或别的寄存器的单元就不动。
    /// sext_zext：环里没有调用、向量值最多同时活 27 个，却存取 7 个 d8–d15（至多需要 3 个）；整个 P 一起改名（613c07a50）时
    /// P 上总有一段跨过压力峰值，一次都挪不动
    pub(crate) fn vacate_callee_saved(&mut self) {
        let mut on: Vec<Vec<LiveBundleIndex>> = vec![Vec::new(); self.ctx.pregs.len()];
        for b in (0..self.ctx.bundles.len()).map(LiveBundleIndex::new) {
            if let Some(r) = self.ctx.bundles[b].allocation.as_reg() {
                if !self.ctx.bundles[b].ranges.is_empty() {
                    on[r.index()].push(b);
                }
            }
        }
        let mut scratch = core::mem::take(&mut self.ctx.scratch_bundle);
        for class in [RegClass::Int, RegClass::Float, RegClass::Vector] {
            let mut callee: SmallVec<[PReg; 32]> = self.env.non_preferred(class).into_iter().collect();
            let caller: SmallVec<[PReg; 32]> = self.env.preferred(class).into_iter().collect();
            callee.sort_by_key(|p| on[p.index()].iter().map(|&b| self.ctx.bundles[b].ranges.len()).sum::<usize>());
            for &p in &callee {
                let bs = core::mem::take(&mut on[p.index()]);
                if bs.is_empty() {
                    continue;
                }
                // P 上只有这些段（没有固定保留，没有别的寄存器的单元）
                let held = self.ctx.pregs[p.index()].allocations.btree.values().filter(|lr| lr.is_valid()).count();
                let total: usize = bs.iter().map(|&b| self.ctx.bundles[b].ranges.len()).sum();
                if held != total || self.ctx.pregs[p.index()].allocations.btree.values().any(|lr| !lr.is_valid()) {
                    on[p.index()] = bs;
                    continue;
                }
                // 按 spillset 分组，各组的 Limit
                let mut groups: SmallVec<[(u32, SmallVec<[LiveBundleIndex; 4]>, usize); 8]> = SmallVec::new();
                let mut bad = false;
                for &b in &bs {
                    let lim = match self.compute_requirement(b) {
                        Ok(crate::ion::requirement::Requirement::Any | crate::ion::requirement::Requirement::Register) => usize::MAX,
                        Ok(crate::ion::requirement::Requirement::Limit(l)) => l,
                        _ => {
                            bad = true;
                            break;
                        }
                    };
                    let ss = self.ctx.bundles[b].spillset.index() as u32;
                    match groups.iter_mut().find(|g| g.0 == ss) {
                        Some(g) => {
                            g.1.push(b);
                            g.2 = g.2.min(lim);
                        }
                        None => groups.push((ss, smallvec::smallvec![b], lim)),
                    }
                }
                if bad {
                    on[p.index()] = bs;
                    continue;
                }
                // 候选：调用者保存的，再是别的已在用的被调用者保存的
                let cands: SmallVec<[PReg; 64]> = caller
                    .iter()
                    .copied()
                    .chain(callee.iter().copied().filter(|&q| q != p && !on[q.index()].is_empty()))
                    .collect();
                for &b in &bs {
                    self.unassign_bundle(b);
                }
                let mut placed: SmallVec<[(usize, PReg); 8]> = SmallVec::new();
                for (gi, g) in groups.iter().enumerate() {
                    let mut got = None;
                    for &t in cands.iter().filter(|t| t.hw_enc() < g.2) {
                        let mut k = 0;
                        for &b in &g.1 {
                            if matches!(self.try_to_allocate_bundle_to_reg(b, PRegIndex::new(t.index()), None, &mut scratch), super::process::AllocRegResult::Allocated(_)) {
                                k += 1;
                            } else {
                                break;
                            }
                        }
                        if k == g.1.len() {
                            got = Some(t);
                            break;
                        }
                        for &b in &g.1[..k] {
                            self.unassign_bundle(b);
                        }
                    }
                    match got {
                        Some(t) => placed.push((gi, t)),
                        None => break,
                    }
                }
                if placed.len() == groups.len() {
                    trace!("vacate callee-saved {:?}: {:?}", p, placed);
                    for &(gi, t) in &placed {
                        on[t.index()].extend(groups[gi].1.iter().copied());
                    }
                } else {
                    for &(gi, _) in &placed {
                        for &b in &groups[gi].1 {
                            self.unassign_bundle(b);
                        }
                    }
                    for &b in &bs {
                        let r = self.try_to_allocate_bundle_to_reg(b, PRegIndex::new(p.index()), None, &mut scratch);
                        debug_assert!(matches!(r, super::process::AllocRegResult::Allocated(_)));
                    }
                    on[p.index()] = bs;
                }
            }
        }
        self.ctx.scratch_bundle = scratch;
    }

    /// 重新着色时让干涉方换位（同 LLVM tryHintRecoloring）：已拆下的 `b` 要去 `target`，那里被 `conflicts` 占着；它们都不是
    /// 固定的、不是本组的段、自己组里没有别的段也在 `target`、放得进 `b` 让出的 `orig` 时，把它们换到 `orig`、`b` 放进 `target`，
    /// 返回 true。否则恢复原样（`conflicts` 留在 `target`，`b` 仍拆着）返回 false。regex search：%10 穿过内环，内环里的段
    /// 先分到 x20，x26 后来给了一次读回的临时段，入环 / 出环各倒一次（约 4.2M 条）；临时段换到 x20 就一条都不用
    fn swap_into(
        &mut self,
        b: LiveBundleIndex,
        target: PReg,
        orig: PReg,
        conflicts: &[LiveBundleIndex],
        members: &[LiveBundleIndex],
        groups: &[(u32, LiveBundleIndex)],
        scratch: &mut super::LiveBundleVec,
    ) -> bool {
        // 干涉方同组（同 spillset）的别的段也在 target 里时不换：换走会把那组拆开、段间又要拷贝。不看 spillset 的提示——
        // 分配成功时提示被改写成刚分到的寄存器，对占着 target 的段几乎总是 target，用它判断换位就从不发生
        let grouped_in_target = |env: &Self, c: LiveBundleIndex| {
            let ss = env.ctx.bundles[c].spillset.index() as u32;
            let lo = groups.partition_point(|g| g.0 < ss);
            groups[lo..].iter().take_while(|g| g.0 == ss).any(|&(_, o)| o != c && env.ctx.bundles[o].allocation.as_reg() == Some(target))
        };
        let ok = conflicts.iter().all(|&c| {
            let d = &self.ctx.bundles[c];
            !d.cached_fixed()
                && !members.contains(&c)
                && !grouped_in_target(self, c)
                && match self.compute_requirement(c) {
                    Ok(crate::ion::requirement::Requirement::Any | crate::ion::requirement::Requirement::Register) => true,
                    Ok(crate::ion::requirement::Requirement::Limit(l)) => orig.hw_enc() < l,
                    _ => false,
                }
        });
        if !ok {
            return false;
        }
        for &c in conflicts {
            self.unassign_bundle(c);
        }
        let mut placed = 0;
        if matches!(self.try_to_allocate_bundle_to_reg(b, PRegIndex::new(target.index()), None, scratch), super::process::AllocRegResult::Allocated(_)) {
            for &c in conflicts {
                if matches!(self.try_to_allocate_bundle_to_reg(c, PRegIndex::new(orig.index()), None, scratch), super::process::AllocRegResult::Allocated(_)) {
                    placed += 1;
                } else {
                    break;
                }
            }
            if placed == conflicts.len() {
                return true;
            }
            for &c in &conflicts[..placed] {
                self.unassign_bundle(c);
            }
            self.unassign_bundle(b);
        }
        for &c in conflicts {
            let r = self.try_to_allocate_bundle_to_reg(c, PRegIndex::new(target.index()), None, scratch);
            debug_assert!(matches!(r, super::process::AllocRegResult::Allocated(_)));
        }
        false
    }

    /// 把 `bundle` 从它的寄存器上拆下（不进队列）
    pub(super) fn unassign_bundle(&mut self, bundle: LiveBundleIndex) {
        let Some(preg) = self.ctx.bundles[bundle].allocation.as_reg() else { return };
        self.ctx.bundles[bundle].allocation = crate::Allocation::none();
        for unit in self.env.units(preg) {
            for entry in &self.ctx.bundles[bundle].ranges {
                self.ctx.pregs[unit.index()].allocations.btree.remove(&LiveRangeKey::from_range(&entry.range));
            }
        }
    }
}
