//! 指令调度的通用部分，不是 pass：寄存器分配之前，每个基本块里按延迟做表调度（list scheduling），同 LLVM 的
//! MachineScheduler（`GenericScheduler`，自顶向下）。各目标（`riscv_sched.rs`、`aarch64_sched.rs`）给调度表 [`Model`]：
//!
//! - 每个 op 登记一项 [`Sched`]：类别（[`Kind`]）与结果的延迟（拍）。延迟照 LLVM 里 rustc 缺省 CPU 的调度模型。
//!   延迟只看 op 名的直接登记（[`Model::pure`] 等）；要看字段的由 op 实现 [`SchedOp`]（[`Model::typed`]）。
//! - **没登记的 op 报错**（不当屏障悄悄放过）。
//!
//! 依赖（都在块内）：
//! - 数据：operand 由块内的 op 定义，边权是定义者的延迟；
//! - 内存：读在之前可能与它重叠的写之后，写在之前可能与它重叠的读写之后（访存事实 + 别名层 [`FuncAlias`]；
//!   访存事实不明的按什么都可能重叠）；
//! - 屏障（调用、跳转、原子、fence 等）：前面的都在它之前，后面的都在它之后；
//! - 唯一的资源：类型是物理寄存器（实参、返回值、`sp` 等）或不参与分配的寄存器（如 aarch64 的 `nzcv`）的值，
//!   同一个资源的定义在之前的定义与使用之后、使用在之前的定义之后——重排后这些值的活跃区间不交叠；
//! - 块的最后一条（终结符）留在最后。
//!
//! 调度：按拍模拟顺序多发射（每拍至多 [`Model::width`] 条），就绪的里先挑到块末最长路径（按延迟）最长的；
//! 某类活跃的虚拟寄存器到了 [`Model::pressure`] 时先挑不增加这类活跃数的（免得多出溢出）。

use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{BlockId, IdMap, IdSet, Op, OpId, RegionId, Type, ValueId};
use mlirformat::{Access, AccessKind, At, Def, Entry, OpRef, SsaCfg, Table, Typed};
use unoalloc::RegClass;

use crate::alias::{AliasExp, AliasResult, FuncAlias, MemEffects, MemLoc, P64};
use crate::PassCx;

/// op 的类别
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    /// 只读写寄存器
    Pure,
    /// 读内存
    Load,
    /// 写内存
    Store,
    /// 前后都不越过（调用、跳转、原子、fence、系统指令）
    Barrier,
}

/// 一个 op 的调度信息
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Sched {
    pub(super) kind: Kind,
    /// 结果可用前的拍数
    pub(super) latency: u32,
}

/// 延迟看字段的 op 实现：给出这条指令的调度信息
pub(super) trait SchedOp<'a>: Op<'a> {
    fn sched(&self) -> Sched;
}

/// [`Model`] 的表项
trait SchedEntry: Send + Sync {
    fn sched(&self, op: OpRef<&SsaCfg<'_>>) -> Option<Sched>;
}

/// 只看 op 名的一项
struct Fixed(Sched);

impl SchedEntry for Fixed {
    fn sched(&self, _op: OpRef<&SsaCfg<'_>>) -> Option<Sched> {
        Some(self.0)
    }
}

impl<T: for<'a> SchedOp<'a>> SchedEntry for Typed<T> {
    fn sched(&self, op: OpRef<&SsaCfg<'_>>) -> Option<Sched> {
        op.get::<T>().map(|t| t.sched())
    }
}

impl<T: for<'a> SchedOp<'a> + 'static> Entry<T> for dyn SchedEntry {
    fn entry() -> Box<Self> {
        Box::new(Typed::<T>::new())
    }
}

/// 一个目标的调度表与机器参数
pub(super) struct Model {
    table: Table<dyn SchedEntry>,
    /// 每拍至多发射几条
    width: u32,
    /// 每类寄存器（整数、浮点）活跃的虚拟寄存器到多少时先顾寄存器压力
    pressure: [usize; 2],
    /// 试验开关 MLIRUNO_EXP_LDCLUSTER（见 [`schedule`]）：建模型（即建 pass）时读一次
    cluster: bool,
    /// 别名层的试验开关（[`AliasExp`]），建模型时读一次
    alias: AliasExp,
}

impl Model {
    pub(super) fn new(width: u32, pressure: [usize; 2]) -> Self {
        Self { table: Table::new(), width, pressure, cluster: std::env::var_os("MLIRUNO_EXP_LDCLUSTER").is_some(), alias: AliasExp::read() }
    }

    /// 登记 `T`；登记过的换掉（一个 op 一项，后登记的算数：宿主可以改登记目标表里的 op）
    fn fixed<T: Op<'static>>(&mut self, kind: Kind, latency: u32) -> &mut Self {
        let list = self.table.list_mut(Typed::<T>::name());
        list.clear();
        list.push(Box::new(Fixed(Sched { kind, latency })));
        self
    }

    /// 只读写寄存器的 op，结果延迟 `latency`
    pub(super) fn pure<T: Op<'static>>(&mut self, latency: u32) -> &mut Self {
        self.fixed::<T>(Kind::Pure, latency)
    }

    /// 读内存的 op
    pub(super) fn load<T: Op<'static>>(&mut self, latency: u32) -> &mut Self {
        self.fixed::<T>(Kind::Load, latency)
    }

    /// 写内存的 op
    pub(super) fn store<T: Op<'static>>(&mut self) -> &mut Self {
        self.fixed::<T>(Kind::Store, 1)
    }

    /// 屏障（结果延迟 `latency`，如调用的返回值）
    pub(super) fn barrier<T: Op<'static>>(&mut self, latency: u32) -> &mut Self {
        self.fixed::<T>(Kind::Barrier, latency)
    }

    /// 延迟看字段的 op
    pub(super) fn typed<T: for<'a> SchedOp<'a> + 'static>(&mut self) -> &mut Self {
        self.table.add::<T>();
        self
    }

    fn sched(&self, ssa: &SsaCfg<'_>, op: OpId) -> Result<Sched, String> {
        let name = ssa.op(op).name();
        if let Some(s) = self.table.get(name).and_then(|h| h.sched(ssa.op(op))) {
            return Ok(s);
        }
        Err(format!("指令调度：调度表里没有登记 `{name}`"))
    }
}

/// 目标：调度表与寄存器类型
pub(super) trait Target {
    fn model(&self) -> &Model;
    /// 值的寄存器：类与物理编号（`None` 为虚拟）；不是寄存器为 `None`
    fn reg_of(&self, t: &Type<'_>) -> Option<(RegClass, Option<u8>)>;
}

/// 唯一的资源：物理寄存器，或不参与分配的寄存器类型（按类型名）
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Res {
    Phys(u8, u8),
    Other(String),
}

/// 值占的唯一资源；虚拟寄存器为 `None`
fn resource(t: &dyn Target, ty: &Type<'_>) -> Option<Res> {
    match t.reg_of(ty) {
        Some((_, None)) => None,
        Some((c, Some(n))) => Some(Res::Phys(c.index() as u8, n)),
        None => Some(Res::Other(format!("{ty}"))),
    }
}

/// 虚拟寄存器的类（0 整数，1 浮点）；不是虚拟寄存器为 `None`
fn vclass(t: &dyn Target, ty: &Type<'_>) -> Option<usize> {
    match t.reg_of(ty)? {
        (RegClass::Int, None) => Some(0),
        (RegClass::Float, None) => Some(1),
        _ => None,
    }
}

/// 调度 `root` 里每个 `func.func` 的每个块
pub(super) fn run(cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, root: OpId, t: &dyn Target) -> Result<(), String> {
    let cluster = t.model().cluster;
    let funcs: Vec<OpId> = ssa.op(root).preorder().filter(|&o| ssa.op(o).is::<mlirformat::dialects::func::FuncOp>()).collect();
    for f in funcs {
        let Some(&region) = ssa.op(f).regions().first() else { continue };
        let through = live_through(ssa, t, region);
        let fa = FuncAlias::<P64>::new(ssa, f, region, t.model().alias);
        for b in ssa.region(region).blocks().to_vec() {
            let ops: Vec<OpId> = ssa.block(b).ops().collect();
            let mem: Vec<Option<Vec<Access>>> = ops.iter().map(|&o| cx.dialects().effects(cx.ctx(), ssa, o).filter(|a| !a.is_empty())).collect();
            let order = schedule(ssa, t, &ops, through.get(&b).copied().unwrap_or_default(), &fa, &mem, cluster)?;
            if order != ops {
                let term = *ops.last().expect("块非空");
                for &o in &order[..order.len() - 1] {
                    ssa.op_mut(o).move_to(At::Before(term));
                }
            }
        }
    }
    Ok(())
}

/// 依赖图的一条边：前驱、拍数
struct Edge {
    from: usize,
    lat: u32,
}

/// 一个块里 op 的新次序
/// 每个块里穿过而不用的虚拟寄存器各类的个数（块进口活跃、块内没有使用）：占着寄存器，算进压力的底数
fn live_through(ssa: &SsaCfg<'_>, t: &dyn Target, region: RegionId) -> IdMap<BlockId, [usize; 2]> {
    let mut count: IdMap<BlockId, [usize; 2]> = IdMap::default();
    let block_of = |o: OpId| ssa.op(o).parent_block();
    for &b in ssa.region(region).blocks() {
        let defs = ssa.block(b).args().iter().copied().chain(ssa.block(b).ops().flat_map(|o| ssa.op(o).results().iter().copied()));
        for v in defs.collect::<Vec<ValueId>>() {
            let Some(c) = vclass(t, ssa.value(v).ty()) else { continue };
            let used: IdSet<BlockId> = ssa.value(v).uses().iter().filter_map(|u| block_of(u.op)).collect();
            // 从使用的块往前驱回溯到定义块：途经的块进口都活跃
            let mut seen: IdSet<BlockId> = IdSet::default();
            let mut work: Vec<BlockId> = used.iter().copied().filter(|&u| u != b).collect();
            while let Some(x) = work.pop() {
                if x == b || !seen.insert(x) {
                    continue;
                }
                if !used.contains(&x) {
                    count.entry(x).or_default()[c] += 1;
                }
                work.extend(ssa.block(x).preds().iter().filter_map(|u| block_of(u.op)));
            }
        }
    }
    count
}

/// 一个块里 op 的新次序；`base`：穿过这个块的虚拟寄存器数
fn schedule(ssa: &SsaCfg<'_>, t: &dyn Target, ops: &[OpId], base: [usize; 2], fa: &FuncAlias<P64>, mem: &[Option<Vec<Access>>], cluster: bool) -> Result<Vec<OpId>, String> {
    let model = t.model();
    let n = ops.len();
    let info: Vec<Sched> = ops.iter().map(|&o| model.sched(ssa, o)).collect::<Result<_, _>>()?;
    if n < 3 {
        return Ok(ops.to_vec());
    }
    let index: IdMap<OpId, usize> = ops.iter().enumerate().map(|(i, &o)| (o, i)).collect();
    let mut preds: Vec<Vec<Edge>> = (0..n).map(|_| Vec::new()).collect();
    // 上一个屏障之后的读写；两条访存要排序：至少一边写，且可能重叠（访存事实不明的都算）
    let mut accesses: Vec<usize> = Vec::new();
    let overlap = |i: usize, j: usize| match (&mem[i], &mem[j]) {
        (Some(a), Some(b)) => a.iter().any(|x| b.iter().any(|y| (x.kind == AccessKind::Write || y.kind == AccessKind::Write) && fa.alias(ssa, x, y) != AliasResult::No)),
        _ => true,
    };
    let mut last_barrier: Option<usize> = None;
    let mut since_barrier: Vec<usize> = Vec::new();
    let mut res_def: BTreeMap<Res, usize> = BTreeMap::new();
    let mut res_uses: BTreeMap<Res, Vec<usize>> = BTreeMap::new();
    for (i, &o) in ops.iter().enumerate() {
        let p = &mut preds[i];
        for &v in ssa.op(o).operands() {
            if let Def::Result(d, _) = ssa.value(v).def() {
                if let Some(&j) = index.get(&d) {
                    p.push(Edge { from: j, lat: info[j].latency });
                }
            }
        }
        if let Some(b) = last_barrier {
            p.push(Edge { from: b, lat: 0 });
        }
        match info[i].kind {
            Kind::Pure => {}
            Kind::Load | Kind::Store => {
                let load = info[i].kind == Kind::Load;
                p.extend(accesses.iter().filter(|&&j| !(load && info[j].kind == Kind::Load) && overlap(i, j)).map(|&j| Edge { from: j, lat: 0 }));
                accesses.push(i);
            }
            Kind::Barrier => {
                p.extend(since_barrier.iter().map(|&j| Edge { from: j, lat: 0 }));
                last_barrier = Some(i);
                since_barrier.clear();
                accesses.clear();
            }
        }
        if info[i].kind != Kind::Barrier {
            since_barrier.push(i);
        }
        // 唯一的资源：先记使用，再记定义
        for &v in ssa.op(o).operands() {
            let Some(r) = resource(t, ssa.value(v).ty()) else { continue };
            if let Some(&d) = res_def.get(&r) {
                p.push(Edge { from: d, lat: 0 });
            }
            res_uses.entry(r).or_default().push(i);
        }
        for &v in ssa.op(o).results() {
            let Some(r) = resource(t, ssa.value(v).ty()) else { continue };
            if let Some(&d) = res_def.get(&r) {
                p.push(Edge { from: d, lat: 0 });
            }
            p.extend(res_uses.remove(&r).unwrap_or_default().into_iter().filter(|&j| j != i).map(|j| Edge { from: j, lat: 0 }));
            res_def.insert(r, i);
        }
    }
    // 终结符留在最后
    let last = n - 1;
    preds[last].extend((0..last).map(|j| Edge { from: j, lat: 0 }));

    // 到块末的最长路径
    let mut succs: Vec<Vec<(usize, u32)>> = (0..n).map(|_| Vec::new()).collect();
    for (i, p) in preds.iter().enumerate() {
        for e in p {
            if e.from != i {
                succs[e.from].push((i, e.lat));
            }
        }
    }
    let mut height = vec![0u32; n];
    for i in (0..n).rev() {
        height[i] = succs[i].iter().map(|&(s, l)| height[s] + l).max().unwrap_or(0).max(info[i].latency);
    }

    // 虚拟寄存器的活跃：块内还剩几次使用（块外有用的不会死）
    let mut remaining: IdMap<ValueId, usize> = IdMap::default();
    let mut class: IdMap<ValueId, usize> = IdMap::default();
    for &o in ops {
        for &v in ssa.op(o).results() {
            let Some(c) = vclass(t, ssa.value(v).ty()) else { continue };
            class.insert(v, c);
            let uses = ssa.value(v).uses();
            let outside = uses.iter().any(|u| !index.contains_key(&top_in(ssa, u.op, &index)));
            remaining.insert(v, if outside { usize::MAX } else { uses.len() });
        }
    }
    let mut live = base;
    // 块外定义、块内用的虚拟寄存器：一开始就活跃，最后一次使用后死
    for &o in ops {
        for &v in ssa.op(o).operands() {
            if class.contains_key(&v) || remaining.contains_key(&v) {
                continue;
            }
            let Some(c) = vclass(t, ssa.value(v).ty()) else { continue };
            class.insert(v, c);
            let live_out = ssa.value(v).uses().iter().any(|u| !index.contains_key(&top_in(ssa, u.op, &index)));
            let inside = ssa.value(v).uses().iter().filter(|u| index.contains_key(&top_in(ssa, u.op, &index))).count();
            remaining.insert(v, if live_out { usize::MAX } else { inside });
            live[c] += 1;
        }
    }

    // 试验开关（验证中，默认关，MLIRUNO_EXP_LDCLUSTER）：上一条发的是读时，就绪的读里有同基址、偏移紧挨着的先发
    // （同 LLVM MachineScheduler 的读聚拢，好让分配后配成 ldp）：sha1 的 16 个消息字原来被拆散到各自的用处前
    // 每条读的位置（别名层的基对象 + 偏移，看穿 `add x, y, #k` 拷贝），以及紧挨在它前、后的同宽位置
    let near: Vec<Option<(u64, [MemLoc; 3])>> = if cluster {
        (0..n)
            .map(|i| {
                let acc = mem.get(i)?.as_ref()?;
                let [a] = acc.as_slice() else { return None };
                let mlirformat::AccessSize::Fixed(Some(sz)) = &a.size else { return None };
                if a.kind != AccessKind::Read || a.ordered || a.addr.is_none() {
                    return None;
                }
                let at = |d: i64| {
                    let mut b = a.clone();
                    b.offset += d;
                    fa.loc(ssa, &b)
                };
                let k = i64::try_from(*sz).ok()?;
                Some((*sz, [at(0), at(-k), at(k)]))
            })
            .collect()
    } else {
        Vec::new()
    };
    let mut last_load: Option<usize> = None;
    let mut done = vec![false; n];
    let mut issued_at = vec![0u32; n];
    let mut order = Vec::with_capacity(n);
    let mut cycle = 0u32;
    let mut in_cycle = 0u32;
    while order.len() < n {
        let ready: Vec<usize> = (0..n).filter(|&i| !done[i] && preds[i].iter().all(|e| e.from == i || done[e.from])).collect();
        let at = |i: usize| preds[i].iter().filter(|e| e.from != i).map(|e| issued_at[e.from] + e.lat).max().unwrap_or(0);
        let now: Vec<usize> = ready.iter().copied().filter(|&i| at(i) <= cycle).collect();
        if now.is_empty() || in_cycle >= model.width {
            // 这一拍发不出了：到下一拍（没有就绪的就跳到最早就绪的那拍）
            let next = ready.iter().map(|&i| at(i)).min().unwrap_or(cycle + 1);
            cycle = if now.is_empty() { next.max(cycle + 1) } else { cycle + 1 };
            in_cycle = 0;
            continue;
        }
        let over = |c: usize| live[c] >= model.pressure[c];
        // 发出 `i` 后各类活跃数的变化：结果加一，在这里用完的 operand 减一
        let grows = |i: usize| -> [i64; 2] {
            let mut d = [0i64; 2];
            for &v in ssa.op(ops[i]).results() {
                if let Some(&c) = class.get(&v) {
                    d[c] += 1;
                }
            }
            let operands = ssa.op(ops[i]).operands();
            for (k, &v) in operands.iter().enumerate() {
                if operands[..k].contains(&v) {
                    continue;
                }
                if let (Some(&c), Some(&left)) = (class.get(&v), remaining.get(&v)) {
                    if left == operands.iter().filter(|&&u| u == v).count() {
                        d[c] -= 1;
                    }
                }
            }
            d
        };
        let bad = |i: usize| {
            let d = grows(i);
            (0..2).any(|c| over(c) && d[c] > 0)
        };
        let pick = if (0..2).any(over) && now.iter().all(|&i| bad(i)) {
            // 压力到了、这一拍能发的都加压：有不加压的在等延迟就空等一拍；都加压就按原次序发最早的
            if ready.iter().any(|&i| !bad(i)) {
                cycle += 1;
                in_cycle = 0;
                continue;
            }
            // 都加压：先发最快能让某个减压的 op 就绪的（同 LLVM GenericScheduler 超压时朝减压的候选走）——那个 op 的前驱里除
            // 它之外还没发的最少；同样近的先发加压少的，再按原次序。原来按原次序发最早的：向量化后原次序是扩展全在前、累加全在后，
            // 一路加压（kern::ops::sext_zext 16 个累加器 + 二十多个扩展中间值同时活着，溢出 6 个累加器，环里 12 条 ldr / str q）
            let total = |d: [i64; 2]| (0..2).filter(|&c| over(c)).map(|c| d[c]).sum::<i64>();
            // 往下看至多三层后继（扩展常是两级：uzp → sshll .8h → sshll .4s → saddw，减压的 saddw 不是直接后继），
            // 对每个减压的后继数它还没发的祖先（同样往上至多三层，不含 `i`）；取最少的
            let near = |i: usize| -> usize {
                let unsched_ancestors = |s: usize| -> usize {
                    let mut seen: Vec<usize> = Vec::new();
                    let mut frontier = vec![s];
                    for _ in 0..3 {
                        let mut next = Vec::new();
                        for x in frontier {
                            for e in &preds[x] {
                                let j = e.from;
                                if j != x && j != i && !done[j] && !seen.contains(&j) {
                                    seen.push(j);
                                    next.push(j);
                                }
                            }
                        }
                        frontier = next;
                    }
                    seen.len()
                };
                let mut best = usize::MAX;
                let mut frontier = vec![i];
                let mut visited: Vec<usize> = Vec::new();
                for _ in 0..3 {
                    let mut next = Vec::new();
                    for x in frontier {
                        for &(s, _) in &succs[x] {
                            if s == last || done[s] || visited.contains(&s) {
                                continue;
                            }
                            visited.push(s);
                            if total(grows(s)) < 0 {
                                best = best.min(unsched_ancestors(s));
                            }
                            next.push(s);
                        }
                    }
                    frontier = next;
                }
                best
            };
            *now.iter().min_by_key(|&&i| (near(i), total(grows(i)), i)).expect("非空")
        } else {
            let partner = if cluster {
                last_load.and_then(|l| near[l].as_ref()).and_then(|(sz, [_, before, after])| {
                    now.iter().copied().find(|&i| !bad(i) && near[i].as_ref().is_some_and(|(s2, [here, ..])| s2 == sz && (here.same(before) || here.same(after))))
                })
            } else {
                None
            };
            // 超压时不加压的里先挑减压最多的（同 LLVM GenericScheduler 超压时先比 RegExcess 的变化，再比关键路径）：原来只比高度，
            // 净 0 的扩展（用完源的那条）高度高、排在减压的 saddw / smlal 前面，压力一直顶在阈值上降不下来（sext_zext）
            let any_over = (0..2).any(over);
            let relief = |i: usize| -> i64 {
                if !any_over {
                    return 0;
                }
                let d = grows(i);
                -(0..2).filter(|&c| over(c)).map(|c| d[c]).sum::<i64>()
            };
            partner.unwrap_or_else(|| *now.iter().max_by_key(|&&i| (!bad(i), relief(i), height[i], core::cmp::Reverse(i))).expect("非空"))
        };
        // 中间插进来的不访存的 op（如读要用的 `add x, y, #0` 拷贝还没就绪时先发它）不打断，新的读换掉锚；别的访存清掉锚
        // ——kern::sha1 先存后读回同一缓冲：读 [8] 之后 [16] 要等存 [16]，锚留着就成了存一条读一条，stp / ldp 都配不上
        if cluster {
            if near[pick].is_some() {
                last_load = Some(pick);
            } else if mem.get(pick).is_none_or(|m| m.as_ref().is_none_or(|a| !a.is_empty())) {
                last_load = None;
            }
        }
        let d = grows(pick);
        for c in 0..2 {
            live[c] = (live[c] as i64 + d[c]).max(0) as usize;
        }
        for &v in ssa.op(ops[pick]).operands() {
            if let Some(k) = remaining.get_mut(&v) {
                if *k != usize::MAX {
                    *k = k.saturating_sub(1);
                }
            }
        }
        done[pick] = true;
        issued_at[pick] = cycle;
        order.push(ops[pick]);
        in_cycle += 1;
    }
    Ok(order)
}

/// `op` 所在的、属于 `index` 的块顶层 op（嵌套的取祖先）；都不是时返回 `op`
fn top_in(ssa: &SsaCfg<'_>, op: OpId, index: &IdMap<OpId, usize>) -> OpId {
    if index.contains_key(&op) {
        return op;
    }
    ssa.op(op).ancestors().find(|a| index.contains_key(a)).unwrap_or(op)
}

#[cfg(test)]
mod tests {
    use mlircontext::{Context, OpId};
    use mlirformat::{dialect, Dialects};

    use super::*;
    use super::super::Aarch64Sched;
    use crate::{PassCx, PassManager};

    /// 汇编 `asm` 建成函数 `@f` 的体（先用后定义的寄存器成为入口块参数），跑 aarch64 的调度（Aarch64Sched，经 sched::run），再打印回汇编
    fn run(asm: &str) -> String {
        let mut ds = Dialects::new();
        ds.add(dialect!(Builtin));
        ds.add(dialect!(Func));
        ds.add(mlirformat::dialects::aarch64::Aarch64::default());
        let mut ctx = Context::new();
        ds.declare_traits(&mut ctx);
        let mut ssa = ds.parse(&ctx, "module {\n  func.func private @f()\n}\n", &crate::test_exec()).unwrap();
        let tops: alloc::vec::Vec<OpId> = ssa.block(ssa.top()).ops().collect();
        let f = tops.iter().flat_map(|&t| ssa.op(t).preorder().collect::<alloc::vec::Vec<_>>()).find(|&o| ssa.op(o).is::<mlirformat::dialects::func::FuncOp>()).unwrap();
        let region = ssa.op(f).region(0);
        ds.parse_asm("aarch64", &ctx, &mut ssa, region, asm).unwrap();
        PassManager::new().add(Aarch64Sched::new()).run(PassCx::new(&ctx, &ds), &mut ssa, &crate::test_exec()).unwrap();
        ds.print_asm(&ctx, &ssa, region).unwrap()
    }

    /// 取数有延迟：后面与它无关的取数提到用它结果的 add 之前（自顶向下按延迟排）
    #[test]
    fn hoists_independent_load_over_dependent_use() {
        let out = run("ldr x0, [x1]\nadd x2, x0, #1\nldr x3, [x4]\nret\n");
        let at = |s: &str| out.find(s).unwrap_or_else(|| panic!("{s} 不在\n{out}"));
        assert!(at("ldr x3") < at("add x2"), "{out}");
        assert!(at("ldr x0") < at("add x2"), "{out}");
    }

    /// 数据依赖不被打乱：用结果的在定义之后，跳转（屏障）留在最后
    #[test]
    fn keeps_dependences_and_terminator() {
        let out = run("ldr x0, [x1]\nadd x2, x0, #1\nadd x3, x2, #2\nret\n");
        let at = |s: &str| out.find(s).unwrap_or_else(|| panic!("{s} 不在\n{out}"));
        assert!(at("ldr x0") < at("add x2") && at("add x2") < at("add x3") && at("add x3") < at("ret"), "{out}");
    }
}
