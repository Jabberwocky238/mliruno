//! 行为"分区"：op 按操作数 / 结果的分片改写成单设备上的 SPMD 形式（上游 `ShardingInterface` 的分区部分，SPEC 12.21）。
//!
//! - [`Sharding`]：一个张量怎么切到网格上（由 `shard.sharding` 读出），[`Sharding::shard_type`] 算出切后每个设备上的类型；
//! - [`Partition`]：按具体 op 实现；改写只经 [`Partitioner`]（建 op、按映射克隆、查网格、重分片）；
//! - 一类 op 共用的做法 [`Shared`]（上游的通用 ExternalModel：克隆后结果换成切后的类型 [`trivially_shardable`]；或全复制），按 op 名登记；
//! - 没登记的 op 由 pass 全复制（上游 `partitionFullyReplicatedOperation`），不是本 trait 的缺省。

mod arith;
mod linalg;
mod reshard;
mod tensor;
mod tosa;

use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use super::{CombineTable, Combiner, Entry, Table, Typed};
use mlircontext::{Attr, AttrData, Dim, Op, OpId, Ty, TypeData, ValueId, Context};
use mlirformat::{AffineMap, Shaped};
use mlirformat::dialects::{self, shard};
use mlircontext::BlockId;
use mlircontext::{At, Mapping, StaticSingleAssignment};
use mlirformat::Dialects;

/// 循环轴的种类（上游 `utils::IteratorType`）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IteratorType {
    Parallel,
    Reduction,
}

/// 一个张量的分片（上游 `shard::Sharding`）。没有网格的为"不知道 / 不切"（上游空的 `Sharding`）
#[derive(Debug, Clone, Default)]
pub struct Sharding {
    /// 网格的符号名
    grid: Option<String>,
    /// 读出它的 `shard.sharding` 的结果（要在分区后的 IR 里重建这个分片时克隆它；不参与比较）
    source: Option<ValueId>,
    /// 张量第 i 维切在哪些网格轴上
    split_axes: Vec<Vec<i64>>,
    halo_sizes: Vec<i64>,
    dynamic_halo_sizes: Vec<ValueId>,
    sharded_dims_offsets: Vec<i64>,
    dynamic_sharded_dims_offsets: Vec<ValueId>,
}

impl Sharding {
    /// 由 `shard.sharding` 的结果 `v` 读出；不是它定义的为 `None`
    pub fn of(ssa: &StaticSingleAssignment<'_>, v: ValueId) -> Option<Self> {
        let ctx = ssa.ctx();
        let s = ssa.value(v).defining::<shard::ShardingOp>()?;
        let grid = match ctx.attr_data(s.grid) {
            AttrData::SymbolRef(p) => p.first().map(|n| String::from(ctx.sym_str(*n))),
            _ => None,
        };
        Some(Self {
            grid,
            source: Some(v),
            split_axes: s.axes(ctx)?,
            halo_sizes: s.halo_sizes(ctx),
            dynamic_halo_sizes: s.dynamic_halo_sizes.clone(),
            sharded_dims_offsets: s.sharded_dims_offsets(ctx),
            dynamic_sharded_dims_offsets: s.dynamic_sharded_dims_offsets.clone(),
        })
    }

    /// 只有网格、各维不切（上游 `Sharding(gridAttr)`）
    pub(crate) fn with_grid(grid: String) -> Self {
        Self { grid: Some(grid), ..Self::default() }
    }

    /// 读出它的 `shard.sharding` 的结果（原 IR 里的值）
    pub fn source(&self) -> Option<ValueId> {
        self.source
    }

    /// 网格的符号名
    pub fn grid(&self) -> Option<&str> {
        self.grid.as_deref()
    }

    /// 各维都不切（上游 `isFullReplication`）
    pub fn is_full_replication(&self) -> bool {
        self.split_axes.iter().all(Vec::is_empty)
    }

    /// 上游 `equalSplitAxes`：网格相同，共同的前缀相同，多出来的都是空组
    fn equal_split_axes(&self, rhs: &Self) -> bool {
        if self.grid != rhs.grid {
            return false;
        }
        let n = self.split_axes.len().min(rhs.split_axes.len());
        self.split_axes[..n] == rhs.split_axes[..n] && self.split_axes[n..].iter().all(Vec::is_empty) && rhs.split_axes[n..].iter().all(Vec::is_empty)
    }

    /// 张量类型 `ty` 切到网格 `grid`（各维大小）上之后每个设备上的类型（上游 `shardType` / `shardShapedType`）；
    /// 不是有秩张量、或秩为 0 时不变
    pub fn shard_type(&self, ctx: &Context, ty: Ty, grid: &[i64]) -> Ty {
        let mut t = ty.clone();
        let Some(s) = Shaped::of(mut t, ctx) else { return t };
        if s.kind != mlircontext::ShapedKind::Tensor {
            return t;
        }
        let Some(dims) = s.dims() else { return t };
        if dims.is_empty() {
            return t;
        }
        let out = self.shard_shape(&dims, grid);
        s.shape = Some(out.into_iter().map(Dim::from).collect());
        t
    }

    /// 上游 `shardShape`
    fn shard_shape(&self, input: &[i64], grid: &[i64]) -> Vec<i64> {
        let mut out = input.to_vec();
        let size = |axes: &[i64]| -> i64 {
            let mut n = 1i64;
            for &a in axes {
                match usize::try_from(a).ok().and_then(|a| grid.get(a)) {
                    Some(&g) if g != Shaped::DYNAMIC => n = n.saturating_mul(g),
                    _ => return Shaped::DYNAMIC,
                }
            }
            n
        };
        if !self.sharded_dims_offsets.is_empty() {
            let dynamic_grid = grid.contains(&Shaped::DYNAMIC);
            let mut pos = 1usize;
            for (axis, inner) in self.split_axes.iter().enumerate() {
                if inner.is_empty() || axis >= out.len() {
                    continue;
                }
                let at = |i: usize| self.sharded_dims_offsets.get(i).copied().unwrap_or(Shaped::DYNAMIC);
                let sz = at(pos);
                let mut same = !dynamic_grid;
                if same {
                    // 各设备上同一静态大小才保留，否则为动态
                    let shards: usize = inner.iter().filter_map(|&i| usize::try_from(i).ok().and_then(|i| grid.get(i))).map(|&g| usize::try_from(g).unwrap_or(0)).sum();
                    for i in 1..shards {
                        if at(pos + i).wrapping_sub(at(pos + i - 1)) != sz {
                            same = false;
                            break;
                        }
                    }
                    pos += shards + 1;
                }
                out[axis] = if same { sz } else { Shaped::DYNAMIC };
            }
            return out;
        }
        for (axis, inner) in self.split_axes.iter().enumerate() {
            let Some(d) = out.get_mut(axis) else { break };
            let n = size(inner);
            *d = if *d == Shaped::DYNAMIC || n == Shaped::DYNAMIC || n == 0 { Shaped::DYNAMIC } else { *d / n };
        }
        if !self.halo_sizes.is_empty() {
            let mut halo = 0usize;
            for (axis, inner) in self.split_axes.iter().enumerate() {
                let Some(d) = out.get_mut(axis) else { break };
                if *d == Shaped::DYNAMIC || inner.is_empty() {
                    continue;
                }
                match (self.halo_sizes.get(halo * 2), self.halo_sizes.get(halo * 2 + 1)) {
                    (Some(&lo), Some(&hi)) if lo >= 0 && hi >= 0 => {
                        *d += lo + hi;
                        halo += 1;
                    }
                    _ => *d = Shaped::DYNAMIC,
                }
            }
        }
        out
    }
}

/// 上游 `Sharding::operator==`：切法相同，halo 与分片偏移相同
impl PartialEq for Sharding {
    fn eq(&self, rhs: &Self) -> bool {
        self.equal_split_axes(rhs)
            && self.halo_sizes == rhs.halo_sizes
            && self.dynamic_halo_sizes == rhs.dynamic_halo_sizes
            && self.sharded_dims_offsets == rhs.sharded_dims_offsets
            && self.dynamic_sharded_dims_offsets == rhs.dynamic_sharded_dims_offsets
    }
}

impl core::fmt::Display for Sharding {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let groups: Vec<String> = self.split_axes.iter().map(|g| format!("{g:?}")).collect();
        write!(f, "Sharding<grid={}, split_axes=[{}]>", self.grid.as_deref().unwrap_or(""), groups.join(", "))
    }
}

/// [`Partition::partition`] 的写入口：只能建 op、按映射克隆、查网格、重分片
pub struct Partitioner<'p, 'a> {
    ssa: &'p mut StaticSingleAssignment<'a>,
    dialects: &'p Dialects,
    /// 认归约的组合运算
    combine: &'p CombineTable,
    /// 原 IR 的值 → 分区后的值
    map: &'p mut Mapping,
    /// 分区后的 op 依次建在这个块末尾
    block: BlockId,
    /// 查网格用的模块
    module: Option<OpId>,
}

impl<'p, 'a> Partitioner<'p, 'a> {
    pub(crate) fn new(ssa: &'p mut StaticSingleAssignment<'a>, dialects: &'p Dialects, combine: &'p CombineTable, map: &'p mut Mapping, block: BlockId, module: Option<OpId>) -> Self {
        Self { ssa, dialects, combine, map, block, module }
    }

    /// `op` 是哪种组合运算（归约体里的合并 op）
    pub(crate) fn combiner(&self, op: OpId) -> Option<Combiner> {
        self.combine.of(self.ssa, op)
    }

    /// 读 IR
    pub fn ssa(&self) -> &StaticSingleAssignment<'_> {
        self.ssa
    }

    /// 原 IR 的值 `v` 分区后的值
    pub fn mapped(&self, v: ValueId) -> ValueId {
        self.map.value(v)
    }

    /// 在分区后的块末尾新建 op `t`
    pub fn create<T: Op>(&mut self, t: &T) -> OpId {
        self.create_in(self.block, t)
    }

    /// 把原 IR 的 `op` 按映射克隆到分区后的块末尾（操作数换成分区后的值，结果记进映射）
    pub fn clone_mapped(&mut self, op: OpId) -> OpId {
        let c = self.ssa.op_mut(op).clone_op(self.map);
        self.ssa.op_mut(c).insert(At::End(self.block));
        c
    }

    /// 原 IR 的值 `from` 分区后是 `to`（pass 记结果用）
    pub(crate) fn map_value(&mut self, from: ValueId, to: ValueId) {
        self.map.map_value(from, to);
    }

    /// 符号名为 `name` 的 `shard.grid` 的各维大小（在所在模块顶层找）
    pub fn grid(&self, name: &str) -> Option<Vec<i64>> {
        Self::grid_in(self.ssa, self.module, name)
    }

    /// 模块 `module` 顶层符号名为 `name` 的 `shard.grid` 的各维大小
    pub(crate) fn grid_in(ssa: &StaticSingleAssignment<'_>, module: Option<OpId>, name: &str) -> Option<Vec<i64>> {
        let ctx = ssa.ctx();
        let m = module?;
        ssa.op(m).regions().iter().flat_map(|&r| ssa.region(r).blocks().iter().copied()).flat_map(|b| ssa.block(b).ops()).find_map(|o| {
            let g = ssa.op(o).get::<shard::GridOp>()?;
            (g.sym_name == name).then(|| g.dims(ctx))
        })
    }

    /// 分片 `s` 所在网格的各维大小；没有网格（或查不到）为空
    fn grid_of(&self, s: &Sharding) -> Vec<i64> {
        s.grid().and_then(|g| self.grid(g)).unwrap_or_default()
    }

    /// 张量类型 `ty` 按 `s` 切后的类型
    pub fn shard_type(&self, ctx: &Context, ty: Ty, s: &Sharding) -> Ty {
        if s.grid().is_none() {
            return ty.clone();
        }
        s.shard_type(ctx, ty, &self.grid_of(s))
    }

    /// 在块 `b` 末尾新建 op `t`（给本模块建 region 里的 op 用）
    fn create_in<T: Op>(&mut self, b: BlockId, t: &T) -> OpId {
        self.dialects.create_op(self.ssa, t, At::End(b))
    }

    /// 在 region `r` 末尾新建一个没有参数的块
    fn new_block(&mut self, r: mlircontext::RegionId) -> BlockId {
        self.ssa.region_mut(r).add_block()
    }

    /// 把 `op` 的第 `i` 个结果的类型改成 `ty`（只给本模块的通用做法用）
    fn set_result_type(&mut self, op: OpId, i: usize, ty: Ty) {
        let v = self.ssa.op(op).results()[i];
        self.ssa.value_mut(v).set_ty(ty);
    }
}

/// 行为"分区"：按具体 op 实现（上游 `ShardingInterface`）
pub trait Partition<'a>: Op {
    /// 各循环轴的种类（上游 `getLoopIteratorTypes`）
    fn loop_iterators(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Vec<IteratorType>;

    /// 各操作数、结果到循环轴的映射（上游 `getIndexingMaps`）
    fn indexing_maps(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Vec<AffineMap>;

    /// 改写 `op`：`operands` 是分区后的操作数，返回分区后的各结果（由 pass 记进映射）。做不了返回 `Err`
    fn partition(&self, p: &mut Partitioner<'_, 'a>, op: OpId, operands: &[ValueId], operand_shardings: &[Sharding], result_shardings: &[Sharding]) -> Result<Vec<ValueId>, String>;
}

/// 上游 `partitionTriviallyShardableOperation`：按映射克隆，各结果换成按结果分片切后的类型
pub fn trivially_shardable(ctx: &Context, p: &mut Partitioner<'_, '_>, op: OpId, result_shardings: &[Sharding]) -> Vec<ValueId> {
    let c = p.clone_mapped(op);
    let n = p.ssa().op(c).results().len();
    for (i, s) in result_shardings.iter().enumerate().take(n) {
        let ty = p.ssa().value(p.ssa().op(op).results()[i]).ty();
        let new = p.shard_type(ctx, ty, s);
        let h_ty = new;
        p.set_result_type(c, i, h_ty);
    }
    p.ssa().op(c).results().to_vec()
}

/// 一类 op 共用的分区做法，按 op 名逐个登记进表（上游的两个通用 ExternalModel 与 partition 的缺省）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shared {
    /// 上游 `IndependentParallelIteratorDomainShardingInterface` / `ElementwiseShardingInterface`：克隆后结果换成切后的类型
    Trivial,
    /// 上游 `ShardingInterface::partition` 的缺省：全复制（按映射克隆）
    Replicated,
}

impl Handler for Shared {
    fn partition(&self, ctx: &Context, p: &mut Partitioner<'_, '_>, op: OpId, _: &[ValueId], _: &[Sharding], result_shardings: &[Sharding]) -> Option<Result<Vec<ValueId>, String>> {
        Some(Ok(match self {
            Shared::Trivial => trivially_shardable(ctx, p, op, result_shardings),
            Shared::Replicated => {
                let c = p.clone_mapped(op);
                p.ssa().op(c).results().to_vec()
            }
        }))
    }
}

/// 表里的一项：知道具体类型 `T`
pub trait Handler: Send + Sync {
    fn partition(&self, p: &mut Partitioner<'_, '_>, op: OpId, operands: &[ValueId], operand_shardings: &[Sharding], result_shardings: &[Sharding]) -> Option<Result<Vec<ValueId>, String>>;
}

impl<T: for<'a> Partition<'a>> Handler for Typed<T> {
    fn partition(&self, p: &mut Partitioner<'_, '_>, op: OpId, operands: &[ValueId], operand_shardings: &[Sharding], result_shardings: &[Sharding]) -> Option<Result<Vec<ValueId>, String>> {
        let t = p.ssa().op(op).get::<T>()?;
        Some(t.partition(p, op, operands, operand_shardings, result_shardings))
    }
}

/// "分区"的注册表：完整 op 名 → 实现。由 shard-partition pass 保存
#[derive(Default)]
pub struct PartitionTable {
    table: Table<dyn Handler>,
}

impl core::ops::Deref for PartitionTable {
    type Target = Table<dyn Handler>;

    fn deref(&self) -> &Table<dyn Handler> {
        &self.table
    }
}

impl core::ops::DerefMut for PartitionTable {
    fn deref_mut(&mut self) -> &mut Table<dyn Handler> {
        &mut self.table
    }
}

impl<T: for<'a> Partition<'a> + 'static> Entry<T> for dyn Handler {
    fn entry() -> Box<Self> {
        Box::new(Typed::<T>::new())
    }
}

impl PartitionTable {
    /// 登记了上游方言全部实现的表
    pub fn upstream() -> Self {
        let mut t = Self::default();
        t.add::<dialects::arith::Constant>();
        // 上游 Bufferization / Func 的 ShardingExtensions
        t.shared::<dialects::bufferization::AllocTensorOp>(Shared::Trivial).shared::<dialects::bufferization::DeallocTensorOp>(Shared::Trivial);
        t.shared::<dialects::bufferization::MaterializeInDestinationOp>(Shared::Trivial);
        t.shared::<dialects::func::Return>(Shared::Trivial);
        tensor::register(&mut t);
        tosa::register(&mut t);
        linalg::register(&mut t);
        t
    }

    /// 登记 op `T` 用共用做法 `how`
    pub fn shared<T: Op>(&mut self, how: Shared) -> &mut Self {
        self.table.push(Typed::<T>::name(), Box::new(how));
        self
    }

    /// 按 `op` 的实现分区；没登记为 `None`
    pub(crate) fn partition(&self, p: &mut Partitioner<'_, '_>, op: OpId, operands: &[ValueId], operand_shardings: &[Sharding], result_shardings: &[Sharding]) -> Option<Result<Vec<ValueId>, String>> {
        self.handler(p.ssa(), op)?.partition(p, op, operands, operand_shardings, result_shardings)
    }
}
