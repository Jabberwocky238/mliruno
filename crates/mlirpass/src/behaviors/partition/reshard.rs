//! 重分片（上游 `Partition.cpp` 的 `reshard` 与四种 `ReshardingPattern`）：把已按源分片切好的值变成按目标分片切好的值。
//!
//! 逐个张量维试四种模式（次序同上游）：
//! - update_halo：只有 halo 不同——取出源的"核"，拷进按目标 halo 留好边的新张量，再 `shard.update_halo`；
//! - move_last_split_axis：某一维的最后一根网格轴挪到另一维的最前——`shard.all_to_all`；
//! - split_last_axis：某一维再多切一根网格轴——`shard.all_slice`；
//! - unsplit_last_axes：某一维去掉末尾几根网格轴——`shard.all_gather`。

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{ApInt, Attribute, Const, Dim, Str, Ty, Type, ValueId};
use mlirformat::dialects::{shard, tensor};

use super::{Partitioner, Sharding};

/// 一次重分片的一步：（新值，它的分片）
type Step = (ValueId, Sharding);

/// 上游 `gatherDimension`
fn gather_dim(d: i64, n: i64) -> i64 {
    if d == Dim::DYNAMIC || n == Dim::DYNAMIC { Dim::DYNAMIC } else { d.saturating_mul(n) }
}

/// 上游 `shardDimension`
fn shard_dim(d: i64, n: i64) -> i64 {
    if d == Dim::DYNAMIC || n == Dim::DYNAMIC || n == 0 { Dim::DYNAMIC } else { d / n }
}

fn index_attr(x: i64) -> Attribute<'static> {
    Attribute::from(Const::int(ApInt::new(64, i128::from(x)), Type::Index))
}

fn grid_attr(name: &str) -> Attribute<'static> {
    Attribute::SymbolRef(vec![Str::from(String::from(name))])
}

/// `[[0], [], [1, 2]]` 形式的网格轴组属性（上游 `GridAxesArrayAttr`）
fn axes_attr(groups: &[Vec<i64>]) -> Attribute<'static> {
    Attribute::Array(groups.iter().map(|g| Attribute::Array(g.iter().map(|&x| Attribute::bare_int(x)).collect())).collect())
}

/// 网格第 `axis` 维的大小
fn grid_size(grid: &[i64], axis: i64) -> i64 {
    usize::try_from(axis).ok().and_then(|a| grid.get(a)).copied().unwrap_or(Dim::DYNAMIC)
}

fn tensor_of(dims: &[i64], elem: &Type<'_>) -> Type<'static> {
    use mlircontext::IntoStatic;
    Type::tensor(dims, elem.clone()).into_static()
}

impl Sharding {
    /// 只有 halo 相同（上游 `equalHaloSizes`）
    fn equal_halo_sizes(&self, rhs: &Self) -> bool {
        self.halo_sizes == rhs.halo_sizes && self.dynamic_halo_sizes == rhs.dynamic_halo_sizes
    }

    /// 有静态的分片偏移（上游 `hasStaticOffsets` 的一边）
    fn has_offsets(&self) -> bool {
        !self.sharded_dims_offsets.is_empty()
    }

    /// 网格与各维的轴换成 `split_axes`、没有 halo / 偏移的分片（上游 `Sharding::get(grid, splitAxes)`）
    fn with_axes(&self, split_axes: Vec<Vec<i64>>) -> Self {
        Self { grid: self.grid.clone(), split_axes, ..Self::default() }
    }

    /// 张量第 `dim` 维的网格轴（超出为空）
    fn axes_at(&self, dim: usize) -> &[i64] {
        self.split_axes.get(dim).map_or(&[], Vec::as_slice)
    }
}

/// 上游 `hasStaticOffsets`
fn has_offsets(a: &Sharding, b: &Sharding) -> bool {
    a.has_offsets() || b.has_offsets()
}

/// 上游 `hasStaticOffsetsOrHalos`
fn has_offsets_or_halos(a: &Sharding, b: &Sharding) -> bool {
    has_offsets(a, b) || !a.halo_sizes.is_empty() || !b.halo_sizes.is_empty()
}

impl<'a> Partitioner<'_, 'a> {
    /// 把已按 `from` 切好的 `sharded`（原值类型为 `unsharded`）重分片成 `to`（上游 `reshard`）
    pub fn reshard(&mut self, sharded: ValueId, unsharded: &Type<'_>, from: &Sharding, to: &Sharding) -> Result<ValueId, String> {
        if from == to || (from.is_full_replication() && to.is_full_replication()) {
            return Ok(sharded);
        }
        let name = from.grid().or(to.grid()).map(String::from).unwrap_or_default();
        let grid = self.grid(&name).unwrap_or_default();
        let target_ty = to.shard_type(unsharded, &grid);
        let rank = target_ty.dims().map_or(0, |d| d.len());
        let (mut cur, mut cs) = (sharded, from.clone());
        for dim in 0..rank {
            if cs == *to {
                break;
            }
            let step = self
                .update_halo(&name, dim, &cs, to, cur)
                .or_else(|| self.move_last_split_axis(&name, &grid, dim, &cs, to, unsharded, cur))
                .or_else(|| self.split_last_axis(&name, &grid, dim, &cs, to, cur))
                .or_else(|| self.unsplit_last_axes(&name, &grid, dim, &cs, to, unsharded, cur));
            if let Some((v, s)) = step {
                cur = v;
                cs = s;
            }
        }
        let got = self.ssa.value(cur).ty().clone();
        if cs != *to || got != target_ty {
            return Err(format!("Failed to reshard; probably hitting an unknown resharding pattern: got {cs} expected {to} got type {got} expected {target_ty}"));
        }
        Ok(cur)
    }

    /// 当前值 `v` 的形状与元素类型
    fn shape_of(&self, v: ValueId) -> (Vec<i64>, Type<'static>) {
        use mlircontext::IntoStatic;
        let ty = self.ssa.value(v).ty();
        (ty.dims().unwrap_or_default(), ty.element_type().clone().into_static())
    }

    /// 新建 op `t`，返回它的第一个结果
    fn create_value<T: mlircontext::Op<'a>>(&mut self, t: &T) -> ValueId {
        let o = self.create(t);
        self.ssa.op(o).result(0)
    }

    /// 上游 `UpdateHaloPattern`：只在第 0 维触发、一次处理全部维；切法相同、没有分片偏移、halo 不同
    fn update_halo(&mut self, name: &str, dim: usize, src: &Sharding, tgt: &Sharding, cur: ValueId) -> Option<Step> {
        if dim != 0 || !src.equal_split_axes(tgt) || has_offsets(src, tgt) || src.equal_halo_sizes(tgt) {
            return None;
        }
        let (shape, elem) = self.shape_of(cur);
        if shape.contains(&Dim::DYNAMIC) || tgt.halo_sizes.contains(&Dim::DYNAMIC) {
            return None;
        }
        let rank = shape.len();
        let (sh, th) = (&src.halo_sizes, &tgt.halo_sizes);
        let at = |h: &[i64], i: usize| h.get(i).copied().unwrap_or(0);
        let (mut src_offs, mut tgt_offs) = (vec![0i64; rank], vec![0i64; rank]);
        let (mut out, mut core) = (shape.clone(), shape.clone());
        for i in 0..rank {
            if src.split_axes.get(i).is_some_and(|g| !g.is_empty()) {
                if !sh.is_empty() {
                    core[i] -= at(sh, i * 2) + at(sh, i * 2 + 1);
                    src_offs[i] = at(sh, i * 2);
                }
                tgt_offs[i] = at(th, i * 2);
                out[i] = core[i] + at(th, i * 2) + at(th, i * 2 + 1);
            }
        }
        let strides = vec![1i64; rank];
        let out_ty = tensor_of(&out, &elem);
        let core_ty = tensor_of(&core, &elem);
        let init = self.create_value(&tensor::EmptyOp { dynamic_sizes: Vec::new(), result: self.ssa.interners().legacy_ty(&out_ty), ..Default::default() });
        let piece = self.create_value(&tensor::ExtractSliceOp {
            source: cur,
            static_offsets: Attribute::dense_i64(&src_offs),
            static_sizes: Attribute::dense_i64(&core),
            static_strides: Attribute::dense_i64(&strides),
            result: self.ssa().interners().legacy_ty(&core_ty),
            ..Default::default()
        });
        let ins = self.create_value(&tensor::InsertSliceOp {
            source: piece,
            dest: init,
            static_offsets: Attribute::dense_i64(&tgt_offs),
            static_sizes: Attribute::dense_i64(&core),
            static_strides: Attribute::dense_i64(&strides),
            result: self.ssa().interners().legacy_ty(&out_ty),
            ..Default::default()
        });
        let halo_sizes: Vec<ValueId> = tgt.dynamic_halo_sizes.iter().map(|&v| self.mapped(v)).collect();
        let res = self.create_value(&shard::UpdateHaloOp {
            destination: ins,
            grid: grid_attr(name),
            split_axes: axes_attr(&src.split_axes),
            halo_sizes,
            static_halo_sizes: Some(Attribute::dense_i64(th)),
            result: self.ssa().interners().legacy_ty(&out_ty),
            ..Default::default()
        });
        Some((res, tgt.clone()))
    }

    /// 上游 `MoveLastSplitAxisPattern`：第 `dim` 维的最后一根网格轴挪到另一维最前（`shard.all_to_all`）
    #[allow(clippy::too_many_arguments)]
    fn move_last_split_axis(&mut self, name: &str, grid: &[i64], dim: usize, src: &Sharding, tgt: &Sharding, unsharded: &Type<'_>, cur: ValueId) -> Option<Step> {
        if has_offsets_or_halos(src, tgt) || dim >= src.split_axes.len() || dim >= tgt.split_axes.len() {
            return None;
        }
        let src_axes = src.axes_at(dim);
        let (&moved, rest) = src_axes.split_last()?;
        if tgt.axes_at(dim) != rest {
            return None;
        }
        let to_dim = (0..tgt.split_axes.len()).filter(|&t| t != dim).find(|&t| {
            let ta = tgt.axes_at(t);
            ta.first() == Some(&moved) && src.axes_at(t) == &ta[1..]
        })?;
        let mut axes = src.split_axes.clone();
        while axes.len() <= to_dim {
            axes.push(Vec::new());
        }
        axes[dim].pop();
        axes[to_dim].insert(0, moved);
        let result = src.with_axes(axes);
        let (mut shape, elem) = self.shape_of(cur);
        let n = grid_size(grid, moved);
        shape[dim] = gather_dim(shape[dim], n);
        shape[to_dim] = shard_dim(shape[to_dim], n);
        let a2a = self.create_value(&shard::AllToAllOp {
            grid: grid_attr(name),
            grid_axes: Some(Attribute::dense_array(16, &[moved])),
            input: cur,
            split_axis: index_attr(to_dim as i64),
            concat_axis: index_attr(dim as i64),
            result: self.ssa().interners().legacy_ty(&tensor_of(&shape, &elem)),
            ..Default::default()
        });
        let dest = result.shard_type(unsharded, grid);
        let c = self.create_value(&tensor::CastOp { source: a2a, dest: self.ssa.interners().legacy_ty(&dest), ..Default::default() });
        Some((c, result))
    }

    /// 上游 `SplitLastAxisPattern`：第 `dim` 维末尾再多切一根网格轴（`shard.all_slice`）
    fn split_last_axis(&mut self, name: &str, grid: &[i64], dim: usize, src: &Sharding, tgt: &Sharding, cur: ValueId) -> Option<Step> {
        if has_offsets_or_halos(src, tgt) || dim >= tgt.split_axes.len() {
            return None;
        }
        let tgt_axes = tgt.axes_at(dim);
        if dim < src.split_axes.len() {
            let src_axes = src.axes_at(dim);
            if src_axes.len() + 1 != tgt_axes.len() || src_axes != &tgt_axes[..tgt_axes.len() - 1] {
                return None;
            }
        } else if tgt_axes.len() != 1 {
            return None;
        }
        let axis = *tgt_axes.last()?;
        let mut axes = src.split_axes.clone();
        while axes.len() <= dim {
            axes.push(Vec::new());
        }
        axes[dim].push(axis);
        let result = src.with_axes(axes);
        let (mut shape, elem) = self.shape_of(cur);
        shape[dim] = shard_dim(shape[dim], grid_size(grid, axis));
        let v = self.create_value(&shard::AllSliceOp {
            grid: grid_attr(name),
            grid_axes: Some(Attribute::dense_array(16, &[axis])),
            input: cur,
            slice_axis: index_attr(dim as i64),
            result: self.ssa().interners().legacy_ty(&tensor_of(&shape, &elem)),
            ..Default::default()
        });
        Some((v, result))
    }

    /// 上游 `UnsplitLastAxesPattern`：第 `dim` 维去掉末尾几根网格轴（`shard.all_gather`）
    #[allow(clippy::too_many_arguments)]
    fn unsplit_last_axes(&mut self, name: &str, grid: &[i64], dim: usize, src: &Sharding, tgt: &Sharding, unsharded: &Type<'_>, cur: ValueId) -> Option<Step> {
        if has_offsets_or_halos(src, tgt) || dim >= src.split_axes.len() {
            return None;
        }
        let src_axes = src.axes_at(dim);
        let keep = if dim < tgt.split_axes.len() {
            let tgt_axes = tgt.axes_at(dim);
            if src_axes.len() <= tgt_axes.len() || &src_axes[..tgt_axes.len()] != tgt_axes {
                return None;
            }
            tgt_axes.len()
        } else {
            if src_axes.is_empty() {
                return None;
            }
            0
        };
        let unsplit: Vec<i64> = src_axes[keep..].to_vec();
        let mut axes = src.split_axes.clone();
        axes[dim].truncate(keep);
        let result = src.with_axes(axes);
        let (mut shape, elem) = self.shape_of(cur);
        for &a in &unsplit {
            shape[dim] = gather_dim(shape[dim], grid_size(grid, a));
        }
        let ag = self.create_value(&shard::AllGatherOp {
            grid: grid_attr(name),
            grid_axes: Some(Attribute::dense_array(16, &unsplit)),
            input: cur,
            gather_axis: index_attr(dim as i64),
            result: self.ssa().interners().legacy_ty(&tensor_of(&shape, &elem)),
            ..Default::default()
        });
        let dest = result.shard_type(unsharded, grid);
        let c = self.create_value(&tensor::CastOp { source: ag, dest: self.ssa.interners().legacy_ty(&dest), ..Default::default() });
        Some((c, result))
    }
}
