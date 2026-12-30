//! 基本块内的 SLP 向量化（LLVM `SLPVectorizer` 的最小子集，mliruno 专有，`llvm-slp-vectorize`；SPEC 12.20）。
//!
//! 种子：同一块里写到同一基址、偏移连续（步长 = 元素字节）的 VF 个标量写（VF = 向量位宽 / 道宽）。从这 VF 个写入值往上
//! 自底向上建树，每个节点是 VF 道的一组标量：
//! - 各道是同名、可按道做的 op（[`crate::behaviors::Widen`]，目标有对应向量指令）：建向量版，操作数逐个往上建；
//! - 各道是读，同一基址、偏移按道连续：一次整向量读；
//! - 各道是同一个值：铺满（splat）；
//! - 其余：逐道 `insertelement` 拼（gather）。
//!
//! 代价：向量化后的指令数（每个向量节点 1、拼的每道 1、铺满 1、写 1、树里还有树外用处的标量照留）少于原来的标量指令数才做。
//! 访存：写合并到最后一个种子写的位置，读合并到最后一道读的位置；挪动的区间里不能有可能重叠的读写（不同的 `alloca`
//! 不重叠；同一基址看常量区间；别的一律当可能重叠）。matmul4（j、k 展开后）每个 i 一组 r[i][0..4]：
//! m[i][k] 铺满、a[k][0..4] 整向量读，fmul + fadd 按道（不收缩成 fma，同 rustc 不给 contract）。

use alloc::vec;
use alloc::vec::Vec;

use functable::Executor;
use mlircontext::{OpId, Traits, Ty, TypeData, ValueId, AttrData};
use mlirformat::AccessKind;
use mlirformat::dialects::llvm;
use mlircontext::{At, StaticSingleAssignment};

use crate::passes::conversions::Build;
use super::loop_vectorize::vector_ty;
use super::vec_build::{int_const, splat};
use crate::analysis::decompose;
use crate::behaviors::{ISelTarget, VecOp, WidenTable};
use crate::passes::manager::{isolated_children, run_each};
use crate::{Pass, PassCx, PassError};

/// 树的深度上限
const MAX_DEPTH: u32 = 12;

/// 基本块内 SLP 向量化；目标见 [`SlpVectorize::aarch64`] / [`SlpVectorize::x86`]
pub struct SlpVectorize {
    target: Target,
    widen: WidenTable,
}

#[derive(Clone, Copy)]
enum Target {
    #[cfg(feature = "dialect-aarch64")]
    Aarch64,
    #[cfg(feature = "dialect-x86")]
    X86,
}

impl SlpVectorize {
    /// AArch64（NEON，128 位）
    #[cfg(feature = "dialect-aarch64")]
    pub fn aarch64() -> Self {
        Self { target: Target::Aarch64, widen: WidenTable::upstream() }
    }

    /// x86-64（SSE2，128 位）
    #[cfg(feature = "dialect-x86")]
    pub fn x86() -> Self {
        Self { target: Target::X86, widen: WidenTable::upstream() }
    }

    /// 可按道做的 op 表：外部方言在这里登记自己的逐元素 op
    pub fn widen_mut(&mut self) -> &mut WidenTable {
        &mut self.widen
    }
}

impl<E: Executor + Sync> Pass<E> for SlpVectorize {
    fn name(&self) -> &str {
        "llvm-slp-vectorize"
    }

    fn per_function(&self) -> bool {
        true
    }

    fn run(&self, (exec, cx): (&E, PassCx<'_>), ssa: &mut StaticSingleAssignment<'_>, op: OpId) -> Result<(), PassError> {
        let ctx = cx.ctx();
        if !ctx.has_trait(ssa.op(op).data(), Traits::IS_ISOLATED_FROM_ABOVE) || ssa.op(op).is::<mlirformat::dialects::builtin::ModuleOp>() {
            let children = isolated_children(ctx, ssa, op);
            return run_each((exec, cx), self, ssa, children);
        }
        if !ssa.op(op).is::<llvm::LLVMFuncOp>() {
            return Ok(());
        }
        match self.target {
            #[cfg(feature = "dialect-aarch64")]
            Target::Aarch64 => vectorize_func::<crate::passes::conversions::Aarch64>(cx, ssa, op, &self.widen),
            #[cfg(feature = "dialect-x86")]
            Target::X86 => vectorize_func::<crate::passes::conversions::X86>(cx, ssa, op, &self.widen),
        }
        Ok(())
    }
}

/// 值 `v` 的道宽与是否浮点（整数 / f32 / f64）
fn lane_of(ssa: &StaticSingleAssignment<'_>, v: ValueId) -> Option<(u32, bool)> {
    let ctx = ssa.ctx();
    match ctx.ty_data(ssa.value(v).ty()) {
        TypeData::Integer { width, .. } => Some((*width, false)),
        TypeData::Float(mlircontext::FloatKind::F32) => Some((32, true)),
        TypeData::Float(mlircontext::FloatKind::F64) => Some((64, true)),
        _ => None,
    }
}

/// 地址 `p` 的（基址，常量字节偏移）与基址是不是栈上的（经 gep 追到 `llvm.alloca`）
fn place(ssa: &StaticSingleAssignment<'_>, p: ValueId) -> (ValueId, i64) {
    decompose(ssa, p)
}

fn on_stack(ssa: &StaticSingleAssignment<'_>, mut p: ValueId) -> Option<OpId> {
    for _ in 0..16 {
        let d = ssa.value(p).defining_op()?;
        if ssa.op(d).is::<llvm::AllocaOp>() {
            return Some(d);
        }
        p = ssa.op(d).get::<llvm::GEPOp>()?.base;
    }
    None
}

/// 区间 [a0, a0 + an) 与 [b0, b0 + bn)（各自基址）一定不重叠
fn disjoint(ssa: &StaticSingleAssignment<'_>, (ab, a0, an): (ValueId, i64, i64), (bb, b0, bn): (ValueId, i64, i64)) -> bool {
    if ab == bb {
        return a0 + an <= b0 || b0 + bn <= a0;
    }
    matches!((on_stack(ssa, ab), on_stack(ssa, bb)), (Some(x), Some(y)) if x != y)
}

/// op `o` 访问的内存（基址，偏移，字节数）；`llvm.load` / `llvm.store` 以外可能碰内存的为 `Err(())`，不碰的为 `Ok(None)`
fn access(cx: PassCx<'_>, ssa: &StaticSingleAssignment<'_>, o: OpId) -> Result<Option<(ValueId, i64, i64)>, ()> {
    let x = ssa.op(o);
    // 没声明访存的（调用、原子读改写、生命期标记等）、volatile / 原子的读写都不能越过
    let acc = cx.dialects().mem_access(cx.ctx(), ssa, o).filter(|acc| !acc.iter().any(|a| a.ordered)).ok_or(())?;
    if let Some(l) = x.get::<llvm::LoadOp>() {
        let n = lane_of(ssa, x.results()[0]).map_or(16, |(w, _)| i64::from(w / 8));
        let (b, off) = place(ssa, l.addr);
        return Ok(Some((b, off, n)));
    }
    if let Some(s) = x.get::<llvm::StoreOp>() {
        let n = lane_of(ssa, s.value).map_or(16, |(w, _)| i64::from(w / 8));
        let (b, off) = place(ssa, s.addr);
        return Ok(Some((b, off, n)));
    }
    // 栈上分配不碰已有的内存
    if acc.iter().all(|a| a.kind == AccessKind::Alloc) { Ok(None) } else { Err(()) }
}

/// 树节点
enum Node {
    /// 同名逐元素 op：各道的 op，操作数子节点
    Op { lanes: Vec<OpId>, kids: Vec<usize> },
    /// 整向量读：各道的读（偏移按道连续）
    Load { lanes: Vec<OpId> },
    /// 各道同一个值
    Splat(ValueId),
    /// 逐道拼
    Gather(Vec<ValueId>),
    /// 循环头的一组块参数（[`vectorize_phis`]：换成一个向量块参数，下标是组号）
    Phi(usize),
    /// 各道是同一种变宽转换（`zext` / `sext`）：操作数子节点（道宽窄的一边，道数相同）
    Cast { lanes: Vec<OpId>, kid: usize },
}

struct Tree<'w, T> {
    cx: PassCx<'w>,
    widen: &'w WidenTable,
    /// 道数（种子写的个数；树里各节点都一样）
    vf: u64,
    nodes: Vec<Node>,
    /// 树里的标量 op（Op / Load 节点的各道）
    members: Vec<OpId>,
    /// 可当叶子的循环头块参数组（[`Node::Phi`]；写种子为空）
    phis: Vec<Vec<ValueId>>,
    /// 各道相同的一组已建过时复用那个节点（几棵树共用：adler 的 b += a 里的 a 是另一组的根）
    dag: bool,
    _t: core::marker::PhantomData<fn() -> T>,
}

impl<'w, T: ISelTarget> Tree<'w, T> {
    /// 为各道值 `vs` 建节点，给出下标
    fn build(&mut self, ssa: &StaticSingleAssignment<'_>, block: mlircontext::BlockId, vs: &[ValueId], depth: u32) -> usize {
        if self.dag {
            let lanes = |o: &[OpId]| o.iter().map(|&x| ssa.op(x).results()[0]).eq(vs.iter().copied());
            let hit = self.nodes.iter().position(|n| match n {
                Node::Op { lanes: l, .. } | Node::Load { lanes: l } | Node::Cast { lanes: l, .. } => lanes(l),
                _ => false,
            });
            if let Some(i) = hit {
                return i;
            }
        }
        let n = self.node(ssa, block, vs, depth);
        self.nodes.push(n);
        self.nodes.len() - 1
    }

    fn node(&mut self, ssa: &StaticSingleAssignment<'_>, block: mlircontext::BlockId, vs: &[ValueId], depth: u32) -> Node {
        let Some((w, float)) = lane_of(ssa, vs[0]) else { return Node::Gather(vs.to_vec()) };
        if vs.iter().all(|&v| v == vs[0]) {
            return Node::Splat(vs[0]);
        }
        if let Some(g) = self.phis.iter().position(|p| p.as_slice() == vs) {
            return Node::Phi(g);
        }
        let defs: Option<Vec<OpId>> = vs.iter().map(|&v| ssa.value(v).defining_op().filter(|&o| ssa.op(o).parent_block() == Some(block))).collect();
        let Some(defs) = defs else { return Node::Gather(vs.to_vec()) };
        let mut uniq = defs.clone();
        uniq.sort();
        uniq.dedup();
        if depth >= MAX_DEPTH || uniq.len() != defs.len() || defs.iter().any(|o| self.members.contains(o)) {
            return Node::Gather(vs.to_vec());
        }
        let name = ssa.op(defs[0]).name();
        if defs.iter().any(|&o| ssa.op(o).name() != name) {
            return Node::Gather(vs.to_vec());
        }
        // 读：同一基址、偏移按道连续
        if ssa.op(defs[0]).is::<llvm::LoadOp>() {
            let ls: Option<Vec<llvm::LoadOp>> = defs.iter().map(|&o| ssa.op(o).get::<llvm::LoadOp>()).collect();
            let Some(ls) = ls else { return Node::Gather(vs.to_vec()) };
            let size = i64::from(w / 8);
            let (b0, o0) = place(ssa, ls[0].addr);
            let contiguous = ls.iter().enumerate().all(|(j, l)| {
                let (b, o) = place(ssa, l.addr);
                b == b0 && o == o0 + j as i64 * size && !l.volatile_ && l.ordering.is_none_or(|x| x == llvm::AtomicOrdering::NotAtomic)
            });
            if contiguous && T::vector_op(VecOp::Load, w, float) && loads_movable(self.cx, ssa, block, &defs) {
                self.members.extend(defs.iter().copied());
                return Node::Load { lanes: defs };
            }
            return Node::Gather(vs.to_vec());
        }
        // 变宽转换：操作数道宽窄、道数相同（adler 的字节 zext 到 i32：<4 x i8> 读 + 扩展）
        let cast = |o: OpId| ssa.op(o).get::<llvm::ZExtOp>().map(|c| (c.arg, VecOp::ZExt)).or_else(|| ssa.op(o).get::<llvm::SExtOp>().map(|c| (c.arg, VecOp::SExt)));
        if let Some((a0, k)) = cast(defs[0]) {
            let Some((wn, false)) = lane_of(ssa, a0) else { return Node::Gather(vs.to_vec()) };
            let col: Option<Vec<ValueId>> = defs.iter().map(|&o| cast(o).filter(|&(a, k2)| k2 == k && lane_of(ssa, a) == Some((wn, false))).map(|(a, _)| a)).collect();
            let Some(col) = col else { return Node::Gather(vs.to_vec()) };
            if !self.dag || float || wn >= w || !T::vector_op(k, wn, false) {
                return Node::Gather(vs.to_vec());
            }
            self.members.extend(defs.iter().copied());
            let kid = self.build(ssa, block, &col, depth + 1);
            return Node::Cast { lanes: defs, kid };
        }
        let Some(q) = self.widen.lanes(ssa, defs[0]) else { return Node::Gather(vs.to_vec()) };
        if !T::vector_op(q.op, q.lane, q.float) || defs.iter().any(|&o| self.widen.lanes(ssa, o) != Some(q)) {
            return Node::Gather(vs.to_vec());
        }
        // 结果与操作数同宽、同类（变宽的、比较的不做）
        let arity = ssa.op(defs[0]).operands().len();
        if arity == 0 || defs.iter().any(|&o| ssa.op(o).operands().len() != arity || ssa.op(o).results().len() != 1) {
            return Node::Gather(vs.to_vec());
        }
        if ssa.op(defs[0]).operands().iter().any(|&x| lane_of(ssa, x) != Some((w, float))) {
            return Node::Gather(vs.to_vec());
        }
        self.members.extend(defs.iter().copied());
        let mut kids = Vec::with_capacity(arity);
        for k in 0..arity {
            let col: Vec<ValueId> = defs.iter().map(|&o| ssa.op(o).operands()[k]).collect();
            kids.push(self.build(ssa, block, &col, depth + 1));
        }
        Node::Op { lanes: defs, kids }
    }

    /// 向量化后的指令数 与 原来的标量指令数（不含种子写 `seeds`）
    fn cost(&self, ssa: &StaticSingleAssignment<'_>, seeds: &[OpId]) -> (u64, u64) {
        let (mut vector, mut scalar) = (0u64, 0u64);
        let outside = |o: OpId| ssa.value(ssa.op(o).results()[0]).uses().iter().any(|u| !self.members.contains(&u.op) && !seeds.contains(&u.op));
        for n in &self.nodes {
            match n {
                Node::Op { lanes, .. } | Node::Load { lanes } | Node::Cast { lanes, .. } => {
                    vector += 1;
                    scalar += lanes.len() as u64;
                    // 还有树外用处的标量照留
                    vector += lanes.iter().filter(|&&o| outside(o)).count() as u64;
                }
                Node::Splat(_) => vector += 1,
                Node::Gather(vs) => vector += vs.len() as u64,
                Node::Phi(_) => {}
            }
        }
        (vector, scalar)
    }

    /// 节点 `i` 的向量值（建在 `at` 前；整向量读建在最后一道读处）
    fn emit(&self, b: &mut Build<'_, '_>, i: usize, at: At, done: &mut Vec<Option<ValueId>>) -> ValueId {
        let ctx = &b.ssa.ctx().clone();
        if let Some(v) = done[i] {
            return v;
        }
        let v = match &self.nodes[i] {
            Node::Splat(s) => {
                let ty = b.ssa.value(*s).ty();
                let vt = vector_ty(ctx, ty, self.vf);
                splat(b, *s, vt, at)
            }
            Node::Gather(vs) => {
                let ty = b.ssa.value(vs[0]).ty();
                let vt = vector_ty(ctx, ty, vs.len() as u64);
                let mut v = b.value(&llvm::PoisonOp { res: vt, ..Default::default() }, at);
                for (j, &x) in vs.iter().enumerate() {
                    let pos = int_const(b, Ty::I64, j as i64, at);
                    v = b.value(&llvm::InsertElementOp { vector: v, value: x, position: pos, res: vt, ..Default::default() }, at);
                }
                v
            }
            Node::Load { lanes } => {
                // 放在最后一道读的位置（挪动的区间已查过没有可能重叠的写）
                let last = *lanes.iter().max_by_key(|&&o| position(b.ssa, o)).expect("非空");
                let l0 = b.ssa.op(lanes[0]).get::<llvm::LoadOp>().expect("读");
                let ty = b.ssa.value(b.ssa.op(lanes[0]).results()[0]).ty();
                let vt = vector_ty(ctx, ty, lanes.len() as u64);
                let align = l0.alignment.or_else(|| lane_of(b.ssa, b.ssa.op(lanes[0]).results()[0]).map(|(w, _)| ctx.attr(AttrData::int((w / 8) as i128, Some(Ty::I64)))));
                b.value(&llvm::LoadOp { addr: l0.addr, res: vt, alignment: align, ..Default::default() }, At::Before(last))
            }
            Node::Phi(_) => unreachable!("块参数组的向量值建树前就填好"),
            Node::Cast { lanes, kid } => {
                let x = self.emit(b, *kid, at, done);
                let ty = b.ssa.value(b.ssa.op(lanes[0]).results()[0]).ty();
                let vt = vector_ty(ctx, ty, lanes.len() as u64);
                if b.ssa.op(lanes[0]).is::<llvm::ZExtOp>() {
                    b.value(&llvm::ZExtOp { arg: x, res: vt, ..Default::default() }, at)
                } else {
                    b.value(&llvm::SExtOp { arg: x, res: vt, ..Default::default() }, at)
                }
            }
            Node::Op { lanes, kids } => {
                let xs: Vec<ValueId> = kids.iter().map(|&k| self.emit(b, k, at, done)).collect();
                let ty = b.ssa.value(b.ssa.op(lanes[0]).results()[0]).ty();
                let vt = vector_ty(ctx, ty, lanes.len() as u64);
                self.widen.widen(b.ssa, lanes[0], &xs, vt, at).expect("建树时查过表")
            }
        };
        done[i] = Some(v);
        v
    }
}

/// op 在所在块里的序号
fn position(ssa: &StaticSingleAssignment<'_>, o: OpId) -> usize {
    let Some(b) = ssa.op(o).parent_block() else { return 0 };
    ssa.block(b).ops().position(|x| x == o).unwrap_or(0)
}

/// 各道的读合并到最后一道的位置：第一道到最后一道之间没有可能重叠的写 / 调用
fn loads_movable(cx: PassCx<'_>, ssa: &StaticSingleAssignment<'_>, block: mlircontext::BlockId, lanes: &[OpId]) -> bool {
    let ops: Vec<OpId> = ssa.block(block).ops().collect();
    let pos: Vec<usize> = lanes.iter().filter_map(|&o| ops.iter().position(|&x| x == o)).collect();
    let (Some(&lo), Some(&hi)) = (pos.iter().min(), pos.iter().max()) else { return false };
    let reads: Vec<(ValueId, i64, i64)> = lanes.iter().filter_map(|&o| access(cx, ssa, o).ok().flatten()).collect();
    for &o in &ops[lo..hi] {
        if !ssa.op(o).is::<llvm::StoreOp>() {
            if access(cx, ssa, o).is_err() {
                return false;
            }
            continue;
        }
        let Ok(Some(w)) = access(cx, ssa, o) else { return false };
        if reads.iter().any(|&r| !disjoint(ssa, r, w)) {
            return false;
        }
    }
    true
}

/// 种子写合并到最后一个的位置：第一个到最后一个之间没有别的可能与种子区间重叠的读写 / 调用
fn stores_movable(cx: PassCx<'_>, ssa: &StaticSingleAssignment<'_>, ops: &[OpId], seeds: &[OpId], range: (ValueId, i64, i64)) -> bool {
    let pos: Vec<usize> = seeds.iter().filter_map(|&o| ops.iter().position(|&x| x == o)).collect();
    let (Some(&lo), Some(&hi)) = (pos.iter().min(), pos.iter().max()) else { return false };
    for &o in &ops[lo..=hi] {
        if seeds.contains(&o) {
            continue;
        }
        match access(cx, ssa, o) {
            Err(()) => return false,
            Ok(Some(a)) if !disjoint(ssa, a, range) => return false,
            _ => {}
        }
    }
    true
}

/// 函数里各块找种子组试向量化
fn vectorize_func<T: ISelTarget>(cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, func: OpId, widen: &WidenTable) {
    if T::VECTOR_BITS == 0 {
        return;
    }
    let Some(&r) = ssa.op(func).regions().first() else { return };
    let blocks = ssa.region(r).blocks().to_vec();
    for blk in blocks {
        // 一块里可能有好几组，每组做完重新找
        for _ in 0..64 {
            if !vectorize_one::<T>(cx, ssa, blk, widen) {
                break;
            }
        }
    }
}

/// 块 `blk` 里找一组种子写并向量化；做了返回真
fn vectorize_one<T: ISelTarget>(cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, blk: mlircontext::BlockId, widen: &WidenTable) -> bool {
    let ctx = cx.ctx();
    let ops: Vec<OpId> = ssa.block(blk).ops().collect();
    // （基址，偏移，道宽，浮点，写）
    let mut stores: Vec<(ValueId, i64, u32, bool, OpId)> = Vec::new();
    for &o in &ops {
        let Some(s) = ssa.op(o).get::<llvm::StoreOp>() else { continue };
        if s.volatile_ || s.ordering.is_some_and(|x| x != llvm::AtomicOrdering::NotAtomic) {
            continue;
        }
        let Some((w, f)) = lane_of(ssa, s.value) else { continue };
        if w % 8 != 0 || w < 8 {
            continue;
        }
        let (b, off) = place(ssa, s.addr);
        stores.push((b, off, w, f, o));
    }
    for &(b, off, w, f, _) in &stores {
        let vf = u64::from(T::VECTOR_BITS / w);
        if vf < 2 || !T::vector_op(VecOp::Store, w, f) {
            continue;
        }
        let size = i64::from(w / 8);
        // 从 off 起连续 vf 个
        let mut seeds = Vec::with_capacity(vf as usize);
        for j in 0..vf as i64 {
            let Some(&(_, _, _, _, o)) = stores.iter().find(|&&(b2, o2, w2, f2, _)| b2 == b && o2 == off + j * size && w2 == w && f2 == f) else { break };
            seeds.push(o);
        }
        if seeds.len() != vf as usize {
            continue;
        }
        let range = (b, off, size * vf as i64);
        if !stores_movable(cx, ssa, &ops, &seeds, range) {
            continue;
        }
        let vals: Vec<ValueId> = seeds.iter().map(|&o| ssa.op(o).get::<llvm::StoreOp>().expect("写").value).collect();
        let mut tree = Tree::<T> { cx, widen, vf, nodes: Vec::new(), members: Vec::new(), phis: Vec::new(), dag: false, _t: core::marker::PhantomData };
        let root = tree.build(ssa, blk, &vals, 0);
        // 根就是逐道拼的不值得
        if matches!(tree.nodes[root], Node::Gather(_)) {
            continue;
        }
        let (vector, scalar) = tree.cost(ssa, &seeds);
        // 种子：vf 个标量写 → 1 个向量写
        if vector + 1 >= scalar + vf {
            continue;
        }
        let last = *seeds.iter().max_by_key(|&&o| ops.iter().position(|&x| x == o)).expect("非空");
        let first = seeds.iter().copied().find(|&o| place(ssa, ssa.op(o).get::<llvm::StoreOp>().expect("写").addr).1 == off).expect("偏移最小的");
        let s0 = ssa.op(first).get::<llvm::StoreOp>().expect("写");
        let at = At::Before(last);
        let mut b = Build::new(ssa, cx.dialects());
        let mut done = vec![None; tree.nodes.len()];
        let v = tree.emit(&mut b, root, at, &mut done);
        let align = s0.alignment.or_else(|| Some(ctx.attr(AttrData::int(size as i128, Some(Ty::I64)))));
        b.op(&llvm::StoreOp { value: v, addr: s0.addr, alignment: align, ..Default::default() }, at);
        for o in seeds {
            ssa.op_mut(o).erase();
        }
        // 没人用了的树里的标量删掉（读、逐元素运算都无副作用）
        let mut members = tree.members;
        loop {
            let dead: Vec<OpId> = members.iter().copied().filter(|&o| ssa.op(o).exists() && !ssa.value(ssa.op(o).results()[0]).has_uses()).collect();
            if dead.is_empty() {
                break;
            }
            for o in dead {
                ssa.op_mut(o).erase();
            }
            members.retain(|&o| ssa.op(o).exists());
        }
        return true;
    }
    vectorize_phis::<T>(cx, ssa, blk, widen) || vectorize_branch_args::<T>(cx, ssa, blk, widen)
}

/// 第三种种子（同 LLVM SLP 从 phi 出发、连 phi 一起向量化）：块尾 `llvm.br` 回循环头 `h`，传给 `h` 的连续 VF 个参数
/// （`h` 的第 i..i+VF 个块参数，同类）各组一起建树，树叶可以是这些块参数组本身（[`Node::Phi`]）。做的话 `h` 每组添一个
/// 向量块参数：回边传树根的向量，别的前驱逐道拼好初值传进来；原来的标量块参数在树外的用处换成逐道取，之后没人用，
/// 由区域化简删掉。adler2 的 U32X4：a[i] += byte[i]、b[i] += a[i] 两组 4 路 → 每圈一次 <4 x i8> 读 + zext + 两个向量加
fn vectorize_phis<T: ISelTarget>(cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, blk: mlircontext::BlockId, widen: &WidenTable) -> bool {
    let ctx = cx.ctx();
    let Some(term) = ssa.block(blk).last_op() else { return false };
    let Some(br) = ssa.op(term).get::<llvm::BrOp>() else { return false };
    let h = br.dest;
    let args = br.dest_operands;
    let hargs: Vec<ValueId> = ssa.block(h).args().to_vec();
    if hargs.len() != args.len() {
        return false;
    }
    // 前驱都是 llvm.br / 只有一边到 h 的 llvm.cond_br（要给它们添实参）
    let preds: Vec<OpId> = ssa.block(h).preds().iter().map(|u| u.op).collect();
    let edge_ok = |p: OpId| {
        ssa.op(p).is::<llvm::BrOp>() || ssa.op(p).get::<llvm::CondBrOp>().is_some_and(|c| (c.true_dest == h) != (c.false_dest == h))
    };
    if preds.len() < 2 || !preds.iter().all(|&p| edge_ok(p)) || preds.iter().filter(|&&p| p == term).count() != 1 {
        return false;
    }
    // 各组：（起点，道数）
    let mut groups: Vec<usize> = Vec::new();
    let mut vf = 0usize;
    let mut i = 0;
    while i < args.len() {
        let Some((w, f)) = lane_of(ssa, args[i]) else {
            i += 1;
            continue;
        };
        let n = (T::VECTOR_BITS / w) as usize;
        let fits = n >= 2
            && (vf == 0 || n == vf)
            && i + n <= args.len()
            && T::vector_op(VecOp::Extract, w, f)
            && T::vector_op(VecOp::Insert, w, f)
            && (0..n).all(|j| lane_of(ssa, args[i + j]) == Some((w, f)) && lane_of(ssa, hargs[i + j]) == Some((w, f)))
            && (0..n).all(|j| ssa.value(args[i + j]).defining_op().is_some_and(|o| ssa.op(o).parent_block() == Some(blk)));
        let mut uniq = args.get(i..i + n).map(<[ValueId]>::to_vec).unwrap_or_default();
        uniq.sort();
        uniq.dedup();
        if !fits || uniq.len() != n {
            i += 1;
            continue;
        }
        vf = n;
        groups.push(i);
        i += n;
    }
    if groups.is_empty() {
        return false;
    }
    let mut tree = Tree::<T> {
        cx,
        widen,
        vf: vf as u64,
        nodes: Vec::new(),
        members: Vec::new(),
        phis: groups.iter().map(|&g| hargs[g..g + vf].to_vec()).collect(),
        dag: true,
        _t: core::marker::PhantomData,
    };
    let roots: Vec<usize> = groups.iter().map(|&g| tree.build(ssa, blk, &args[g..g + vf], 0)).collect();
    if roots.iter().any(|&r| !matches!(tree.nodes[r], Node::Op { .. })) {
        return false;
    }
    // 树里至少用到一组块参数（不然是普通的循环携带值，交给第二种种子）
    if !tree.nodes.iter().any(|n| matches!(n, Node::Phi(_))) {
        return false;
    }
    let (vector, scalar) = tree.cost(ssa, &[term]);
    // 原来的块参数在树外的每处用处多一次取道
    let members = tree.members.clone();
    let outside: Vec<(usize, usize, OpId)> = groups
        .iter()
        .enumerate()
        .flat_map(|(gi, &g)| (0..vf).map(move |j| (gi, j, g + j)))
        .flat_map(|(gi, j, k)| ssa.value(hargs[k]).uses().iter().filter(|u| !members.contains(&u.op)).map(move |u| (gi, j, u.op)).collect::<Vec<_>>())
        .collect();
    if vector + outside.len() as u64 >= scalar {
        return false;
    }
    let ety: Vec<Ty> = groups.iter().map(|&g| ssa.value(hargs[g]).ty()).collect();
    let vts: Vec<Ty> = ety.iter().map(|t| vector_ty(ctx, *t, vf as u64)).collect();
    // h 的向量块参数
    let vargs: Vec<ValueId> = vts.iter().map(|&vt| ssa.block_mut(h).add_arg(vt, None)).collect();
    let mut done = vec![None; tree.nodes.len()];
    for (k, n) in tree.nodes.iter().enumerate() {
        if let Node::Phi(g) = n {
            done[k] = Some(vargs[*g]);
        }
    }
    let at = At::Before(term);
    let mut b = Build::new(ssa, cx.dialects());
    let rootv: Vec<ValueId> = roots.iter().map(|&r| tree.emit(&mut b, r, at, &mut done)).collect();
    // 树外用处：逐道取（放在用处前）
    for (gi, j, user) in outside {
        let at = At::Before(user);
        let k = int_const(&mut b, Ty::I64, j as i64, at);
        let x = b.value(&llvm::ExtractElementOp { vector: vargs[gi], position: k, res: ety[gi], ..Default::default() }, at);
        let old = hargs[groups[gi] + j];
        let n = b.ssa.op(user).operands().len();
        for o in 0..n {
            if b.ssa.op(user).operands()[o] == old {
                b.ssa.op_mut(user).set_operand(o, x);
            }
        }
    }
    // 各前驱添实参：回边传树根，别的逐道拼初值
    for p in preds {
        let at = At::Before(p);
        let extra: Vec<ValueId> = if p == term {
            rootv.clone()
        } else {
            let ops = edge_values(b.ssa, p, h);
            groups
                .iter()
                .enumerate()
                .map(|(gi, &g)| {
                    let mut v = b.value(&llvm::PoisonOp { res: vts[gi], ..Default::default() }, at);
                    for j in 0..vf {
                        let k = int_const(&mut b, Ty::I64, j as i64, at);
                        v = b.value(&llvm::InsertElementOp { vector: v, value: ops[g + j], position: k, res: vts[gi], ..Default::default() }, at);
                    }
                    v
                })
                .collect()
        };
        if let Some(br) = b.ssa.op(p).get::<llvm::BrOp>() {
            let mut dest_operands = br.dest_operands.clone();
            // 回边上原来的标量位置传旧块参数自己：标量链没人用了，旧块参数由区域化简删掉
            if p == term {
                for &g in &groups {
                    dest_operands[g..g + vf].copy_from_slice(&hargs[g..g + vf]);
                }
            }
            dest_operands.extend(extra);
            b.op(&llvm::BrOp { dest_operands, ..br }, at);
        } else if let Some(cb) = b.ssa.op(p).get::<llvm::CondBrOp>() {
            let mut n = cb.clone();
            if cb.true_dest == h {
                n.true_dest_operands.extend(extra);
            } else {
                n.false_dest_operands.extend(extra);
            }
            b.op(&n, at);
        }
        b.ssa.op_mut(p).erase();
    }
    let mut members = tree.members;
    loop {
        let dead: Vec<OpId> = members.iter().copied().filter(|&o| ssa.op(o).exists() && !ssa.value(ssa.op(o).results()[0]).has_uses()).collect();
        if dead.is_empty() {
            break;
        }
        for o in dead {
            ssa.op_mut(o).erase();
        }
        members.retain(|&o| ssa.op(o).exists());
    }
    true
}

/// 终结符 `p` 传给后继 `h` 的实参
fn edge_values(ssa: &StaticSingleAssignment<'_>, p: OpId, h: mlircontext::BlockId) -> Vec<ValueId> {
    if let Some(br) = ssa.op(p).get::<llvm::BrOp>() {
        return br.dest_operands;
    }
    let cb = ssa.op(p).get::<llvm::CondBrOp>().expect("前面查过");
    if cb.true_dest == h { cb.true_dest_operands } else { cb.false_dest_operands }
}

/// 第二种种子：块尾 `llvm.br` 传给后继的连续 VF 个同类标量实参（循环携带的值，如 matmul4 展开后每圈的 m[i][0..4]——
/// 种子写没有，m 已在寄存器里；同 LLVM SLP 从 phi 出发）。树照常建，向量值建在跳转前，实参换成逐道 extractelement。
fn vectorize_branch_args<T: ISelTarget>(cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, blk: mlircontext::BlockId, widen: &WidenTable) -> bool {
    let Some(term) = ssa.block(blk).last_op() else { return false };
    let Some(br) = ssa.op(term).get::<llvm::BrOp>() else { return false };
    let args = br.dest_operands.clone();
    let mut i = 0;
    while i < args.len() {
        let Some((w, f)) = lane_of(ssa, args[i]) else {
            i += 1;
            continue;
        };
        let vf = (T::VECTOR_BITS / w) as usize;
        if vf < 2 || i + vf > args.len() || !T::vector_op(VecOp::Extract, w, f) {
            i += 1;
            continue;
        }
        let vals = &args[i..i + vf];
        let same = vals.iter().all(|&v| lane_of(ssa, v) == Some((w, f)));
        let local = vals.iter().all(|&v| ssa.value(v).defining_op().is_some_and(|o| ssa.op(o).parent_block() == Some(blk)));
        let mut uniq = vals.to_vec();
        uniq.sort();
        uniq.dedup();
        if !same || !local || uniq.len() != vf {
            i += 1;
            continue;
        }
        let mut tree = Tree::<T> { cx, widen, vf: vf as u64, nodes: Vec::new(), members: Vec::new(), phis: Vec::new(), dag: false, _t: core::marker::PhantomData };
        let root = tree.build(ssa, blk, vals, 0);
        if !matches!(tree.nodes[root], Node::Op { .. }) {
            i += 1;
            continue;
        }
        let (vector, scalar) = tree.cost(ssa, &[term]);
        // 实参：vf 个标量 → 1 个向量 + vf 次取道
        if vector + vf as u64 >= scalar {
            i += 1;
            continue;
        }
        let at = At::Before(term);
        let mut b = Build::new(ssa, cx.dialects());
        let mut done = vec![None; tree.nodes.len()];
        let v = tree.emit(&mut b, root, at, &mut done);
        // 后继的这 vf 个块参数换成一个向量块参数（同 LLVM SLP 把 phi 向量化）：循环携带的 m[i][0..4] 留在向量寄存器里，
        // 不在回边上逐道拆开（ext）、下一圈再逐个铺满（dup）；做不了（有前驱的跳转改不了实参）就在跳转前逐道取出
        if !vectorize_phi(cx, b.ssa, term, br.dest, i, vf, v) {
            let mut b = Build::new(ssa, cx.dialects());
            let ety = b.ty(vals[0]);
            for (j, _) in vals.iter().enumerate() {
                let k = int_const(&mut b, Ty::I64, j as i64, at);
                let x = b.value(&llvm::ExtractElementOp { vector: v, position: k, res: ety, ..Default::default() }, at);
                b.ssa.op_mut(term).set_operand(i + j, x);
            }
        }
        let mut members = tree.members;
        loop {
            let dead: Vec<OpId> = members.iter().copied().filter(|&o| ssa.op(o).exists() && !ssa.value(ssa.op(o).results()[0]).has_uses()).collect();
            if dead.is_empty() {
                break;
            }
            for o in dead {
                ssa.op_mut(o).erase();
            }
            members.retain(|&o| ssa.op(o).exists());
        }
        return true;
    }
    false
}

/// 块 `dest` 的第 `i`..`i + vf` 个块参数换成一个向量块参数：`latch` 这条边传 `v`，别的前驱在跳转前逐道拼；块里原来的用处改用
/// 块首的逐道 extractelement（随后 instcombine 把"取一道再铺满"合成按道铺满）。有前驱的跳转改不了实参返回假（IR 没动）
fn vectorize_phi(cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, latch: OpId, dest: mlircontext::BlockId, i: usize, vf: usize, v: ValueId) -> bool {
    let branches = crate::BranchTable::upstream();
    // 各前驱的（跳转, 第几个后继）
    let mut edges: Vec<(OpId, usize)> = Vec::new();
    for u in ssa.block(dest).preds().to_vec() {
        let p = u.op;
        let succs = ssa.op(p).successors().to_vec();
        for (si, s) in succs.into_iter().enumerate() {
            if s != dest || edges.contains(&(p, si)) {
                continue;
            }
            let Some(ops) = branches.operands(ssa, p, si) else { return false };
            if ops.len() < i + vf || !branches.can_pass(ssa, p, si, ops.len() - vf + 1) {
                return false;
            }
            edges.push((p, si));
        }
    }
    if !edges.iter().any(|&(p, _)| p == latch) {
        return false;
    }
    let mut b = Build::new(ssa, cx.dialects());
    let vt = b.ty(v);
    let args: Vec<ValueId> = b.ssa.block(dest).args()[i..i + vf].to_vec();
    let ety = b.ty(args[0]);
    let nv = b.ssa.block_mut(dest).add_arg(vt, None);
    // 每道的 extractelement 放在用到它的块里、第一个用处前（不放块首：matmul4 的 m 只在循环后的出口块里逐道用，放块首就每圈都取）
    for (j, &a) in args.iter().enumerate() {
        let users: Vec<OpId> = b.ssa.value(a).uses().iter().map(|u| u.op).collect();
        let mut blocks: Vec<mlircontext::BlockId> = users.iter().filter_map(|&o| b.ssa.op(o).parent_block()).collect();
        blocks.sort_unstable();
        blocks.dedup();
        for blk in blocks {
            let first = users.iter().copied().filter(|&o| b.ssa.op(o).parent_block() == Some(blk)).fold(None, |best: Option<OpId>, o| match best {
                Some(x) if b.ssa.op(x).is_before(o) => Some(x),
                _ => Some(o),
            });
            let Some(first) = first else { continue };
            let at = At::Before(first);
            let k = int_const(&mut b, Ty::I64, j as i64, at);
            let e = b.value(&llvm::ExtractElementOp { vector: nv, position: k, res: ety, ..Default::default() }, at);
            let here: Vec<(OpId, usize)> = b.ssa.value(a).uses().iter().filter(|u| b.ssa.op(u.op).parent_block() == Some(blk)).map(|u| (u.op, u.index as usize)).collect();
            for (o, idx) in here {
                b.ssa.op_mut(o).set_operand(idx, e);
            }
        }
    }
    for (p, si) in edges {
        let ops = branches.operands(b.ssa, p, si).expect("上面查过");
        let vec = if p == latch {
            v
        } else {
            let pat = At::Before(p);
            let mut acc = b.value(&llvm::PoisonOp { res: vt, ..Default::default() }, pat);
            for j in 0..vf {
                let k = int_const(&mut b, Ty::I64, j as i64, pat);
                acc = b.value(&llvm::InsertElementOp { vector: acc, value: ops[i + j], position: k, res: vt, ..Default::default() }, pat);
            }
            acc
        };
        let mut new_ops: Vec<ValueId> = ops[..i].iter().chain(ops[i + vf..].iter()).copied().collect();
        new_ops.push(vec);
        let ok = branches.set_operands(b.ssa, p, si, new_ops);
        debug_assert!(ok, "can_pass 查过");
    }
    for j in (i..i + vf).rev() {
        b.ssa.block_mut(dest).erase_arg(j);
    }
    true
}

#[cfg(all(test, feature = "dialect-aarch64"))]
mod tests {
    use mlircontext::Context;
    use mlirformat::{dialect, Dialects};

    use super::*;
    use crate::PassManager;

    fn run(src: &str) -> String {
        let mut ds = Dialects::new();
        ds.add(dialect!(Builtin));
        ds.add(dialect!(Llvm));
        let mut ctx = Context::new();
        ds.declare(&mut ctx);
        let mut cfg = ds.parse((&crate::test_exec(), &ctx), src).unwrap();
        let mut ssa = StaticSingleAssignment::new(&mut cfg);
        PassManager::new().add(SlpVectorize::aarch64()).run((&crate::test_exec(), PassCx::new(&ctx, &ds)), &mut ssa).unwrap();
        ds.print((&crate::test_exec(), &ctx), &ssa, false)
    }

    /// matmul4 一行（j、k 展开后）：r[0..4] = m0·a[0][0..4] + m1·a[1][0..4]（m 各道相同铺满，a 的行整向量读），
    /// 合成一次 vector<4xf32> 写；读写在不同的 alloca 上
    #[test]
    fn matmul_row() {
        let mut src = alloc::string::String::from(
            r#"llvm.func @f(%m0: f32, %m1: f32) {
  %n = llvm.mlir.constant(64 : i64) : i64
  %a = llvm.alloca %n x i8 : (i64) -> !llvm.ptr
  %r = llvm.alloca %n x i8 : (i64) -> !llvm.ptr
"#,
        );
        for j in 0..4 {
            let (o0, o1, or) = (4 * j, 16 + 4 * j, 4 * j);
            src += &alloc::format!(
                "  %pa{j} = llvm.getelementptr %a[{o0}] : (!llvm.ptr) -> !llvm.ptr, i8\n  %a0{j} = llvm.load %pa{j} : !llvm.ptr -> f32\n  %pb{j} = llvm.getelementptr %a[{o1}] : (!llvm.ptr) -> !llvm.ptr, i8\n  %a1{j} = llvm.load %pb{j} : !llvm.ptr -> f32\n  %x{j} = llvm.fmul %m0, %a0{j} : f32\n  %y{j} = llvm.fmul %m1, %a1{j} : f32\n  %s{j} = llvm.fadd %x{j}, %y{j} : f32\n  %pr{j} = llvm.getelementptr %r[{or}] : (!llvm.ptr) -> !llvm.ptr, i8\n  llvm.store %s{j}, %pr{j} : f32, !llvm.ptr\n"
            );
        }
        src += "  llvm.return\n}\n";
        let got = run(&src);
        assert_eq!(got.matches("llvm.store").count(), 1, "{got}");
        assert!(got.contains("-> vector<4xf32>") && got.matches("llvm.fmul").count() == 2 && !got.contains("-> f32\n"), "{got}");
    }

    /// 四道写同一个值（vdupq_n_f32(0.5) 的样子）：根是铺满，要写整个 vector<4xf32>（以前铺满按"树里别的节点"的道数，
    /// 只有根时退成 1 道，只写了一个 f32，另外三道丢了）
    #[test]
    fn splat_root_writes_all_lanes() {
        let src = r#"llvm.func @f(%x: f32) -> !llvm.ptr {
  %n = llvm.mlir.constant(16 : i64) : i64
  %p = llvm.alloca %n x i8 : (i64) -> !llvm.ptr
  %p4 = llvm.getelementptr %p[4] : (!llvm.ptr) -> !llvm.ptr, i8
  %p8 = llvm.getelementptr %p[8] : (!llvm.ptr) -> !llvm.ptr, i8
  %p12 = llvm.getelementptr %p[12] : (!llvm.ptr) -> !llvm.ptr, i8
  llvm.store %x, %p : f32, !llvm.ptr
  llvm.store %x, %p4 : f32, !llvm.ptr
  llvm.store %x, %p8 : f32, !llvm.ptr
  llvm.store %x, %p12 : f32, !llvm.ptr
  llvm.return %p : !llvm.ptr
}
"#;
        let got = run(src);
        assert_eq!(got.matches("llvm.store").count(), 1, "{got}");
        assert!(got.contains(": vector<4xf32>, !llvm.ptr"), "写的是整个向量：{got}");
    }

    /// 四道写之间夹着别的 op：访存查公共接口。无关的普通读不挡；有序的（原子读改写）挡住，写不许越过它
    #[test]
    fn ordered_access_between_stores() {
        let with = |mid: &str| {
            run(&alloc::format!(
                r#"llvm.func @f(%x: f32, %one: i32) -> !llvm.ptr {{
  %n = llvm.mlir.constant(16 : i64) : i64
  %q = llvm.alloca %n x i8 : (i64) -> !llvm.ptr
  %p = llvm.alloca %n x i8 : (i64) -> !llvm.ptr
  %p4 = llvm.getelementptr %p[4] : (!llvm.ptr) -> !llvm.ptr, i8
  %p8 = llvm.getelementptr %p[8] : (!llvm.ptr) -> !llvm.ptr, i8
  %p12 = llvm.getelementptr %p[12] : (!llvm.ptr) -> !llvm.ptr, i8
  llvm.store %x, %p : f32, !llvm.ptr
  llvm.store %x, %p4 : f32, !llvm.ptr
  {mid}
  llvm.store %x, %p8 : f32, !llvm.ptr
  llvm.store %x, %p12 : f32, !llvm.ptr
  llvm.return %p : !llvm.ptr
}}
"#
            ))
        };
        let got = with("%v = llvm.load %q : !llvm.ptr -> i32");
        assert_eq!(got.matches("llvm.store").count(), 1, "{got}");
        let got = with("%v = llvm.atomicrmw add %q, %one seq_cst : !llvm.ptr, i32");
        assert_eq!(got.matches("llvm.store").count(), 4, "{got}");
    }

    /// 读与种子写的区间重叠（同一基址）时不做
    /// adler2 的 U32X4 循环（[`phi_groups_adler`] 与 [`dead_scalar_args_cleaned_by_instcombine`] 共用）
    const ADLER: &str = r#"llvm.func @f(%p: !llvm.ptr, %n: i64) -> i32 {
  %z = llvm.mlir.constant(0 : i32) : i32
  %c0 = llvm.mlir.constant(0 : i64) : i64
  llvm.br ^bb1(%p, %c0, %z, %z, %z, %z, %z, %z, %z, %z : !llvm.ptr, i64, i32, i32, i32, i32, i32, i32, i32, i32)
^bb1(%q: !llvm.ptr, %i: i64, %a0: i32, %a1: i32, %a2: i32, %a3: i32, %b0: i32, %b1: i32, %b2: i32, %b3: i32):
  %done = llvm.icmp "eq" %i, %n : i64
  llvm.cond_br %done, ^bb3, ^bb2
^bb2:
  %one = llvm.mlir.constant(1 : i64) : i64
  %i1 = llvm.add %i, %one : i64
  %q1 = llvm.getelementptr %q[1] : (!llvm.ptr) -> !llvm.ptr, i8
  %q2 = llvm.getelementptr %q[2] : (!llvm.ptr) -> !llvm.ptr, i8
  %q3 = llvm.getelementptr %q[3] : (!llvm.ptr) -> !llvm.ptr, i8
  %q4 = llvm.getelementptr %q[4] : (!llvm.ptr) -> !llvm.ptr, i8
  %x0 = llvm.load %q : !llvm.ptr -> i8
  %y0 = llvm.zext %x0 : i8 to i32
  %x1 = llvm.load %q1 : !llvm.ptr -> i8
  %y1 = llvm.zext %x1 : i8 to i32
  %x2 = llvm.load %q2 : !llvm.ptr -> i8
  %y2 = llvm.zext %x2 : i8 to i32
  %x3 = llvm.load %q3 : !llvm.ptr -> i8
  %y3 = llvm.zext %x3 : i8 to i32
  %na0 = llvm.add %a0, %y0 : i32
  %na1 = llvm.add %a1, %y1 : i32
  %na2 = llvm.add %a2, %y2 : i32
  %na3 = llvm.add %a3, %y3 : i32
  %nb0 = llvm.add %b0, %na0 : i32
  %nb1 = llvm.add %b1, %na1 : i32
  %nb2 = llvm.add %b2, %na2 : i32
  %nb3 = llvm.add %b3, %na3 : i32
  llvm.br ^bb1(%q4, %i1, %na0, %na1, %na2, %na3, %nb0, %nb1, %nb2, %nb3 : !llvm.ptr, i64, i32, i32, i32, i32, i32, i32, i32, i32)
^bb3:
  %s0 = llvm.add %a0, %b3 : i32
  llvm.return %s0 : i32
}
"#;

    /// SLP 把两组 4 路 i32 块参数换成向量块参数后，旧的标量块参数只是原样传回自己（死的环）；后端管线里 SLP 之后的
    /// instcombine 由规范化驱动做区域 DCE（同 MLIR runRegionDCE，按活性反推，环上只供自己的算死），连同跳转实参一起删掉
    #[test]
    fn dead_scalar_args_cleaned_by_instcombine() {
        let mut ds = Dialects::new();
        ds.add(dialect!(Builtin));
        ds.add(dialect!(Llvm));
        let mut ctx = Context::new();
        ds.declare(&mut ctx);
        let mut cfg = ds.parse((&crate::test_exec(), &ctx), ADLER).unwrap();
        let mut ssa = StaticSingleAssignment::new(&mut cfg);
        PassManager::new().add(SlpVectorize::aarch64()).add(crate::InstCombine::new()).run((&crate::test_exec(), PassCx::new(&ctx, &ds)), &mut ssa).unwrap();
        let got = ds.print((&crate::test_exec(), &ctx), &ssa, false);
        let header = got.lines().find(|l| l.starts_with("^bb1(")).expect("循环头");
        assert!(header.contains("vector<4xi32>") && !header.contains(": i32"), "标量 i32 块参数删光：{got}");
    }

    /// adler2 的 U32X4：a[j] += byte[j]、b[j] += a[j] 两组 4 路循环携带的 i32（循环头的块参数）→ 两个 vector<4xi32> 块参数，
    /// 每圈一次 <4 x i8> 读 + zext + 两个向量加；循环外的用处逐道取
    #[test]
    fn phi_groups_adler() {
        let src = ADLER;
        let got = run(src);
        // 按块标签行切（"^bb2" 也出现在循环头的前驱注释 `// 2 preds: ^bb0, ^bb2` 与 cond_br 里）
        let body = &got[got.find("\n^bb2:").expect("循环体")..got.find("\n^bb3:").expect("出口")];
        assert!(body.contains("vector<4xi8>") && body.contains("llvm.zext") && body.matches("llvm.add").count() == 3, "每圈一次读 + zext + 两个向量加（另一个是 i + 1）：{got}");
        assert!(!body.contains(": i8\n") && !body.contains("-> i8"), "标量字节读删掉：{got}");
        assert_eq!(got.matches("llvm.extractelement").count(), 2, "出口的 a0、b3 逐道取：{got}");
    }

    /// 循环携带的 4 个 f32（m[i][0..4]，没有种子写）：m·a 的一行按道做，4 个块参数换成一个向量块参数
    #[test]
    fn branch_args_row() {
        let src = r#"llvm.func @f(%a: !llvm.ptr, %s: f32) {
  %z = llvm.mlir.constant(0.0 : f32) : f32
  llvm.br ^bb1(%z, %z, %z, %z : f32, f32, f32, f32)
^bb1(%m0: f32, %m1: f32, %m2: f32, %m3: f32):
  %a1 = llvm.getelementptr %a[4] : (!llvm.ptr) -> !llvm.ptr, i8
  %a2 = llvm.getelementptr %a[8] : (!llvm.ptr) -> !llvm.ptr, i8
  %a3 = llvm.getelementptr %a[12] : (!llvm.ptr) -> !llvm.ptr, i8
  %x0 = llvm.load %a : !llvm.ptr -> f32
  %x1 = llvm.load %a1 : !llvm.ptr -> f32
  %x2 = llvm.load %a2 : !llvm.ptr -> f32
  %x3 = llvm.load %a3 : !llvm.ptr -> f32
  %p0 = llvm.fmul %s, %x0 : f32
  %p1 = llvm.fmul %s, %x1 : f32
  %p2 = llvm.fmul %s, %x2 : f32
  %p3 = llvm.fmul %s, %x3 : f32
  %n0 = llvm.fadd %m0, %p0 : f32
  %n1 = llvm.fadd %m1, %p1 : f32
  %n2 = llvm.fadd %m2, %p2 : f32
  %n3 = llvm.fadd %m3, %p3 : f32
  llvm.br ^bb1(%n0, %n1, %n2, %n3 : f32, f32, f32, f32)
}
"#;
        let got = run(src);
        // 9a66a871d 起后继的 4 个块参数换成一个 vector<4xf32> 块参数（同 LLVM 向量化 phi）；这个循环没有出口、循环外没有
        // 用处，不用逐道取（没有 extractelement）。标量的 fadd 都没了
        assert!(got.contains(": vector<4xf32>)") && !got.lines().any(|l| l.contains("llvm.fadd") && l.trim_end().ends_with(": f32")), "{got}");
        assert!(got.lines().any(|l| l.contains("llvm.fadd") && l.contains("vector<4xf32>")), "{got}");
        assert_eq!(got.matches("llvm.fmul").count(), 1, "{got}");
    }

    #[test]
    fn overlapping_not_moved() {
        let src = r#"llvm.func @f(%p: !llvm.ptr, %x: i32) {
  %p1 = llvm.getelementptr %p[4] : (!llvm.ptr) -> !llvm.ptr, i8
  %p2 = llvm.getelementptr %p[8] : (!llvm.ptr) -> !llvm.ptr, i8
  %p3 = llvm.getelementptr %p[12] : (!llvm.ptr) -> !llvm.ptr, i8
  %a = llvm.add %x, %x : i32
  llvm.store %a, %p : i32, !llvm.ptr
  %v = llvm.load %p : !llvm.ptr -> i32
  %b = llvm.add %v, %x : i32
  llvm.store %b, %p1 : i32, !llvm.ptr
  %c = llvm.add %v, %v : i32
  llvm.store %c, %p2 : i32, !llvm.ptr
  %d = llvm.add %x, %v : i32
  llvm.store %d, %p3 : i32, !llvm.ptr
  llvm.return
}
"#;
        let got = run(src);
        assert!(!got.contains("vector"), "{got}");
    }
}
