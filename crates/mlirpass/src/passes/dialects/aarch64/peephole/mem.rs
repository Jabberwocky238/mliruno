//! 访存：后变址、帧对象基址折叠、相邻读合成 `ldp`

use alloc::vec::Vec;

use mlirformat::dialects::aarch64::{AddImm, Gpr, Lo12};
use mlirformat::SsaCfg;
use mlircontext::{BlockId, IdMap, OpId, RegionId, ValueId};

use crate::BranchTable;

/// 分配前的后变址（同 LLVM 在寄存器分配之前合成）：`ldr* rt, [a]` / `str* v, [a]` 之后同一块里的 `a' = add a, #k`
/// （`sub` 取 `-k`，`-256 <= k <= 255`），`a` 只给这两条用：合成 `ldr* rt, [a], #k`，回写的 `a'` 由寄存器分配
/// 与 `a` 放同一个寄存器（`MachineOp::tied_def`）。只给这两条用，所以中间没有别的读 `a`
#[inline(never)]
pub(super) fn post_index(ssa: &mut SsaCfg<'_>, region: RegionId, dialects: &mlirformat::Dialects) {
    use mlirformat::dialects::aarch64 as a64;
    // 支配树整个函数只算一次（这里只增删块内的 op，不动块和跳转）：原来每次跨块的支配查询都重建支配树（块数平方），
    // rust-analyzer hir-ty 两千块的函数一个就 300 秒
    let dom = RegionDom::new(ssa, region);
    for b in ssa.region(region).blocks().to_vec() {
        let ops: Vec<OpId> = ssa.block(b).ops().collect();
        for (i, &o) in ops.iter().enumerate() {
            if !ssa.op(o).exists() {
                continue;
            }
            // （基址, 种类：0 ldr 1 ldrb 2 ldrh 3 str）
            let (base, kind) = if let Some(l) = ssa.op(o).get::<a64::Ldr>() {
                if l.unscaled || l.offset != Lo12::Imm(0) {
                    continue;
                }
                (l.rn, 0)
            } else if let Some(l) = ssa.op(o).get::<a64::Ldrb>() {
                if l.unscaled || l.offset != Lo12::Imm(0) {
                    continue;
                }
                (l.rn, 1)
            } else if let Some(l) = ssa.op(o).get::<a64::Ldrh>() {
                if l.unscaled || l.offset != Lo12::Imm(0) {
                    continue;
                }
                (l.rn, 2)
            } else if let Some(s) = ssa.op(o).get::<a64::Str>() {
                if s.unscaled || s.offset != Lo12::Imm(0) {
                    continue;
                }
                (s.rn, 3)
            } else {
                continue;
            };
            let uses: Vec<OpId> = ssa.value(base).uses().iter().map(|u| u.op).collect();
            if uses.iter().filter(|&&u| u == o).count() != 1 {
                continue;
            }
            // 加在读之后；没有的话，加在读之前也行（同一块，`p' = p + k` 在读之前算好、到读为止没人用——switch_dense 的
            // `add x0, x0, #1; ldrb w1, [x0]`，`p'` 只当回边实参）
            let after = ops[i + 1..].iter().find(|&&x| uses.contains(&x)).copied();
            // 按块当前的顺序看（前几轮删掉的 op 不在了，新插的后变址在里面）：加的结果在本块里只有读之后的 op 用
            let pre = || {
                let cur: Vec<OpId> = ssa.block(b).ops().collect();
                let at = cur.iter().position(|&x| x == o)?;
                let x = cur[..at].iter().rev().copied().find(|x| uses.contains(x) && (ssa.op(*x).is::<AddImm>() || ssa.op(*x).is::<a64::SubImm>()))?;
                let r = ssa.op(x).result(0);
                ssa.value(r).uses().iter().all(|u| cur.iter().position(|&y| y == u.op).is_none_or(|p| p > at)).then_some(x)
            };
            let a = match after {
                Some(a) => a,
                None => {
                    let Some(a) = pre() else { continue };
                    a
                }
            };
            // 除了读和加，基址的别的使用者都支配这次读（同块在前，或在支配它的块里，如循环头的 `cmp p, end`）：它们读的是
            // 旧值，读之后旧值只有加用（同 LLVM 的 `ldrb w, [x0], #1` 配 `cmp x0, x1`）。回写与基址 tied，万一旧值之后还活着
            // 寄存器分配会先拷贝，不会错，只是不划算
            let before = |u: &OpId| dom.op_properly_dominates(ssa, *u, o);
            let ok = uses.iter().all(|u| *u == o || *u == a || before(u));
            if !ok || uses.iter().filter(|&&u| u == a).count() != 1 {
                continue;
            }
            let k = if let Some(x) = ssa.op(a).get::<AddImm>() {
                match (x.rn == base, x.imm, x.lsl12, x.rd.num) {
                    (true, Lo12::Imm(k), false, None) => Some((k, x.rd)),
                    _ => None,
                }
            } else if let Some(x) = ssa.op(a).get::<a64::SubImm>() {
                (x.rn == base && !x.lsl12 && x.rd.num.is_none()).then(|| (-i64::from(x.imm12), x.rd))
            } else {
                None
            };
            let Some((k, wb)) = k else { continue };
            // 基址是虚拟的通用寄存器（不是 sp / 固定寄存器）
            if !(-256..=255).contains(&k) || Gpr::try_from(ssa.value(base).ty()).ok().is_none_or(|g| g.num.is_some() || !g.wide) {
                continue;
            }
            let upd = ssa.op(a).result(0);
            let p = match kind {
                0 => {
                    let l = ssa.op(o).get::<a64::Ldr>().unwrap_or_default();
                    dialects.create_op(ssa, &a64::LdrPost { rt: l.rt, rn: base, wb, offset: k, ..Default::default() }, mlirformat::At::Before(o))
                }
                1 => {
                    let l = ssa.op(o).get::<a64::Ldrb>().unwrap_or_default();
                    dialects.create_op(ssa, &a64::LdrbPost { rt: l.rt, rn: base, wb, offset: k, ..Default::default() }, mlirformat::At::Before(o))
                }
                2 => {
                    let l = ssa.op(o).get::<a64::Ldrh>().unwrap_or_default();
                    dialects.create_op(ssa, &a64::LdrhPost { rt: l.rt, rn: base, wb, offset: k, ..Default::default() }, mlirformat::At::Before(o))
                }
                _ => {
                    let s = ssa.op(o).get::<a64::Str>().unwrap_or_default();
                    dialects.create_op(ssa, &a64::StrPost { data: s.data, kind: s.kind, rn: base, wb, offset: k, ..Default::default() }, mlirformat::At::Before(o))
                }
            };
            // 取数：结果依次是读出的值、回写的基址；存数只有回写的基址
            let news: Vec<ValueId> = ssa.op(p).results().to_vec();
            let olds: Vec<ValueId> = ssa.op(o).results().iter().copied().chain(core::iter::once(upd)).collect();
            if news.len() != olds.len() {
                ssa.op_mut(p).erase();
                continue;
            }
            for (x, y) in olds.into_iter().zip(news) {
                ssa.value_mut(x).replace_all_uses(y);
            }
            ssa.op_mut(o).erase();
            ssa.op_mut(a).erase();
        }
    }
}

/// 一个平坦 region 的块支配关系，支配树只建一次（`BlockDominance` 每次查询都重建）
struct RegionDom {
    index: IdMap<BlockId, usize>,
    tree: moremath::DomTree,
}

impl RegionDom {
    fn new(ssa: &SsaCfg<'_>, region: RegionId) -> Self {
        let blocks = ssa.region(region).blocks().to_vec();
        let index: IdMap<BlockId, usize> = blocks.iter().enumerate().map(|(i, &b)| (b, i)).collect();
        let succs: Vec<Vec<usize>> = blocks
            .iter()
            .map(|&x| ssa.block(x).ops().last().map(|t| ssa.op(t).successors().iter().filter_map(|s| index.get(s).copied()).collect()).unwrap_or_default())
            .collect();
        let tree = moremath::DomTree::new(&succs[..], 0);
        Self { index, tree }
    }

    /// op `a` 严格支配 op `b`（`b` 在嵌套 region 里时先提到本 region 的祖先 op）
    fn op_properly_dominates(&self, ssa: &SsaCfg<'_>, a: OpId, b: OpId) -> bool {
        if a == b {
            return false;
        }
        let Some(ia) = ssa.op(a).parent_block().and_then(|x| self.index.get(&x).copied()) else { return false };
        let Some(b2) = core::iter::once(b).chain(ssa.op(b).ancestors()).find(|&o| ssa.op(o).parent_block().is_some_and(|x| self.index.contains_key(&x))) else {
            return false;
        };
        if b2 == a {
            return true;
        }
        let Some(x) = ssa.op(b2).parent_block().and_then(|x| self.index.get(&x).copied()) else { return false };
        if x == ia {
            return ssa.op(a).is_before(b2);
        }
        self.tree.strictly_dominates(ia, x)
    }
}

/// 每条入边都传同一个值、且那个值定义在入口块（支配全函数）的块参数：使用改读那个值（帧对象的地址经块参数传进循环时，
/// 循环里的读写才认得出基址是 `sub v, sp_in, #off`，见 [`frame_base_fold`]；kern::map 的 HashMap 槽）。参数本身留着、没人用
#[inline(never)]
pub(super) fn uniform_entry_args(ssa: &mut SsaCfg<'_>, region: RegionId, branches: &BranchTable) {
    let blocks = ssa.region(region).blocks().to_vec();
    let Some(&entry) = blocks.first() else { return };
    let mut in_entry: Vec<ValueId> = ssa.block(entry).args().to_vec();
    for o in ssa.block(entry).ops() {
        in_entry.extend(ssa.op(o).results().iter().copied());
    }
    for &b in &blocks[1..] {
        let args = ssa.block(b).args().to_vec();
        if args.is_empty() {
            continue;
        }
        // 各入边传给本块的实参
        let mut incoming: Vec<Vec<ValueId>> = Vec::new();
        let mut ok = true;
        let preds: Vec<OpId> = ssa.block(b).preds().iter().map(|u| u.op).collect();
        for t in preds {
            let succs = ssa.op(t).successors().to_vec();
            for (i, &s) in succs.iter().enumerate() {
                if s != b {
                    continue;
                }
                match branches.operands(ssa, t, i) {
                    Some(vs) if vs.len() == args.len() => incoming.push(vs),
                    _ => ok = false,
                }
            }
        }
        if !ok || incoming.is_empty() {
            continue;
        }
        for (k, &a) in args.iter().enumerate() {
            let mut vals = incoming.iter().map(|vs| vs[k]).filter(|&v| v != a);
            let Some(x) = vals.next() else { continue };
            if vals.all(|v| v == x) && in_entry.contains(&x) && ssa.value(a).ty_id() == ssa.value(x).ty_id() {
                ssa.value_mut(a).replace_all_uses(x);
            }
        }
    }
}

/// `ldr` / `str` 的基址是帧对象 `sub v, sp_in, #off`（或 `add v, sp_in, #k`）、合起来的偏移放得进时直接以 `sp_in` 为基址
/// （同 LLVM 的 frame index + 常量偏移）。选指令的 FRAMEOFF 只管经 `address` 的读写；成块存储（HashMap 初始化的 4 条 `str`）、
/// 16 字节的读等直接以帧对象为基址，留下 `sub xN, x29, #0x48; ldr / ldp [xN]`（kern::map）。分配后的配对再把相邻的配成
/// `ldp` / `stp [x29, …]`；这里不出 `sp` 基址的 `ldp`（分配器只认 `ldr` / `str` 那样用 `sp`）
#[inline(never)]
pub(super) fn frame_base_fold(ssa: &mut SsaCfg<'_>, region: RegionId, dialects: &mlirformat::Dialects) {
    use mlirformat::dialects::aarch64::{DataKind, DataReg, FpSize, Ldr, Str, SubImm};
    let bytes = |k: DataKind| -> i64 {
        match k {
            DataKind::W => 4,
            DataKind::X => 8,
            DataKind::Fp(FpSize::B) => 1,
            DataKind::Fp(FpSize::H) => 2,
            DataKind::Fp(FpSize::S) => 4,
            DataKind::Fp(FpSize::D) => 8,
            DataKind::Fp(FpSize::Q) => 16,
        }
    };
    let kind_of = |r: DataReg| match r {
        DataReg::Gpr(g) => if g.wide { DataKind::X } else { DataKind::W },
        DataReg::Fpr(f) => DataKind::Fp(f.size),
    };
    let fits = |t: i64, sz: i64| (t >= 0 && t % sz == 0 && t / sz < 4096) || (-256..256).contains(&t);
    // 帧对象：（sp_in，相对它的偏移）
    let frame = |ssa: &SsaCfg<'_>, v: ValueId| -> Option<(ValueId, i64)> {
        let is_sp = |x: ValueId| Gpr::try_from(ssa.value(x).ty()).is_ok_and(|g| g.num == Some(31));
        if let Some(s) = ssa.value(v).defining::<SubImm>()
            && !s.lsl12 && s.rd.num.is_none() && is_sp(s.rn)
        {
            return Some((s.rn, -i64::from(s.imm12)));
        }
        let a = ssa.value(v).defining::<AddImm>()?;
        let Lo12::Imm(k) = a.imm else { return None };
        (!a.lsl12 && a.rd.num.is_none() && is_sp(a.rn)).then_some((a.rn, k))
    };
    for b in ssa.region(region).blocks().to_vec() {
        for o in ssa.block(b).ops().collect::<Vec<_>>() {
            if let Some(l) = ssa.op(o).get::<Ldr>()
                && let Lo12::Imm(k) = l.offset
                && let Some((sp, d)) = frame(ssa, l.rn)
                && fits(d + k, bytes(kind_of(l.rt)))
            {
                let n = dialects.create_op(ssa, &Ldr { rn: sp, offset: Lo12::Imm(d + k), ..l }, mlirformat::At::Before(o));
                let (old, new) = (ssa.op(o).result(0), ssa.op(n).result(0));
                ssa.value_mut(old).replace_all_uses(new);
                ssa.op_mut(o).erase();
            } else if let Some(s) = ssa.op(o).get::<Str>()
                && let Lo12::Imm(k) = s.offset
                && let Some((sp, d)) = frame(ssa, s.rn)
                && fits(d + k, bytes(s.kind))
            {
                dialects.create_op(ssa, &Str { rn: sp, offset: Lo12::Imm(d + k), ..s }, mlirformat::At::Before(o));
                ssa.op_mut(o).erase();
            }
        }
    }
}

/// 分配前把同一块里两条相邻偏移的读（同宽的 `ldr w` / `ldr x`，同一基址，或基址是它经 `add x, y, #0` 的拷贝）合成一条
/// `ldp`，放在前一条的位置：两条之间不能有写内存、有序或访存不明的 op。分配后的 `pair_ldst` 只配紧挨着的两条，调度把
/// 读拉开、中间的寄存器又被占用后就配不上了（sha1 process 读消息块 16 条 `ldr w`，LLVM 是 8 条 `ldp w`，它分配前就让
/// 相邻的读成簇）
#[inline(never)]
pub(super) fn pair_loads(ssa: &mut SsaCfg<'_>, region: RegionId, dialects: &mlirformat::Dialects, ctx: &mlircontext::Context) {
    use mlirformat::dialects::aarch64 as a64;
    use mlirformat::AccessKind;
    // 往后最多看这么多条找另一半
    const WINDOW: usize = 64;
    let root = |ssa: &SsaCfg<'_>, mut v: ValueId| {
        while let Some(a) = ssa.value(v).defining::<AddImm>().filter(|a| a.imm == Lo12::Imm(0) && !a.lsl12) {
            v = a.rn;
        }
        v
    };
    // 能配的读：（基址的根，偏移，宽，虚拟寄存器的读）
    let cand = |ssa: &SsaCfg<'_>, o: OpId| -> Option<(ValueId, i64, bool)> {
        let l = ssa.op(o).get::<a64::Ldr>()?;
        let (a64::DataReg::Gpr(g), Lo12::Imm(k)) = (l.rt, l.offset) else { return None };
        // 基址是 `sp`（帧槽的读，自身或经拷贝）的不配：分配器只认 `ldr` 那样用 `sp`。入参（物理的 x0..x7 经拷贝）照配
        let base = root(ssa, l.rn);
        let is_sp = |v: ValueId| Gpr::try_from(ssa.value(v).ty()).is_ok_and(|b| b.num == Some(31));
        (!l.unscaled && g.num.is_none() && !is_sp(base) && !is_sp(l.rn)).then_some((base, k, g.wide))
    };
    let barrier = |ssa: &SsaCfg<'_>, o: OpId| match dialects.mem_access(ctx, ssa, o) {
        Some(acc) => acc.iter().any(|a| a.ordered || a.kind != AccessKind::Read),
        None => true,
    };
    for b in ssa.region(region).blocks().to_vec() {
        let ops: Vec<OpId> = ssa.block(b).ops().collect();
        let mut used = alloc::vec![false; ops.len()];
        for i in 0..ops.len() {
            if used[i] {
                continue;
            }
            let Some((base, k1, wide)) = cand(ssa, ops[i]) else { continue };
            let sz: i64 = if wide { 8 } else { 4 };
            let mut found = None;
            for j in i + 1..ops.len().min(i + 1 + WINDOW) {
                // 已配过的（删掉了）都是读，不挡
                if used[j] {
                    continue;
                }
                if let Some((b2, k2, w2)) = cand(ssa, ops[j])
                    && b2 == base && w2 == wide && (k2 == k1 + sz || k1 == k2 + sz)
                {
                    found = Some((j, k2));
                    break;
                }
                if barrier(ssa, ops[j]) {
                    break;
                }
            }
            let Some((j, k2)) = found else { continue };
            let k = k1.min(k2);
            if k % sz != 0 || !(-64 * sz..=63 * sz).contains(&k) {
                continue;
            }
            let (o1, o2) = (ops[i], ops[j]);
            let rn = ssa.op(o1).get::<a64::Ldr>().map(|l| l.rn).unwrap_or_default();
            let g = Gpr { wide, num: None };
            let p = dialects.create_op(ssa, &a64::Ldp { rn, rt: g, rt2: g, offset: k, ..Default::default() }, mlirformat::At::Before(o1));
            let (lo, hi) = if k1 < k2 { (o1, o2) } else { (o2, o1) };
            let (r0, r1) = (ssa.op(p).result(0), ssa.op(p).result(1));
            let (a, c) = (ssa.op(lo).result(0), ssa.op(hi).result(0));
            ssa.value_mut(a).replace_all_uses(r0);
            ssa.value_mut(c).replace_all_uses(r1);
            ssa.op_mut(o1).erase();
            ssa.op_mut(o2).erase();
            used[i] = true;
            used[j] = true;
        }
    }
}
