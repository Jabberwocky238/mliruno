//! 布局的变换。布局 `#xegpu.layout` / `#xegpu.slice` 的数据（读写、各项）在 xegpu 方言（[`Layout`] = `DistributeLayout`），
//! 这里是 pass 用到的变换（MLIR `DistributeLayoutAttr` 的成员函数）：读字段，不读文本。

use alloc::boxed::Box;
use alloc::vec::Vec;

use mlirformat::dialects::xegpu::{DistributeLayout as Layout, LayoutAttr};

/// 布局的变换（MLIR `DistributeLayoutAttr` 的成员函数），实现在 [`Layout`] 上
pub(crate) trait LayoutOps: Sized {
    /// 只有 `lane_layout`、`lane_data`（与可选的 `order`）的布局
    fn lanes(lane_layout: &[i64], lane_data: &[i64], order: Option<Vec<i64>>) -> Self;
    /// 切掉 `dims` 的切片布局
    fn slice(self, dims: &[i64]) -> Self;
    /// 某项去掉各层切片维后的值（MLIR `getEffectiveLaneLayoutAsInt` 等）
    fn effective(&self, key: &str) -> Option<Vec<i64>>;
    fn lane_layout(&self) -> Vec<i64>;
    fn lane_data(&self) -> Vec<i64>;
    /// 去掉切片维后的 `inst_data`（MLIR `getEffectiveInstDataAsInt`）；没有时为空
    fn inst_data(&self) -> Vec<i64>;
    /// 去掉 `inst_data`（MLIR `dropInstData`）；什么都不剩时为 `None`
    fn drop_inst_data(&self) -> Option<Self>;
    /// 维度重排（MLIR `transposeDims`，只做非切片布局）
    fn transpose_dims(&self, perm: &[i64]) -> Option<Self>;
    /// 把 `dims` 维的 `sg_data`、`inst_data`、`lane_data` 设成 1（MLIR `setUnitDimData`）
    fn set_unit_dim_data(&self, dims: &[i64]) -> Option<Self>;
    /// 最后一维的 `sg_data`、`inst_data`、`lane_data` 按 `f` 改（MLIR `setDimData(rank - 1, ..)`，只做非切片布局）
    fn map_last_data(&self, f: impl Fn(i64) -> i64) -> Option<Self>;
    /// 去掉最后一维（MLIR `dropDims({rank - 1})`，只做非切片布局）
    fn drop_last_dim(&self) -> Option<Self>;
    /// 子组级（MLIR `isForSubgroup`：没有 `sg_layout`）
    fn for_subgroup(&self) -> bool;
    /// 工作组级（MLIR `isForWorkgroup`：有 `sg_layout`）
    fn for_workgroup(&self) -> bool;
    /// 去掉切片维后的 `sg_layout`（MLIR `getEffectiveSgLayoutAsInt`）
    fn sg_layout(&self) -> Vec<i64>;
    /// 去掉切片维后的 `sg_data`；没写时为空
    fn sg_data(&self) -> Vec<i64>;
    /// 去掉 `sg_layout`、`sg_data`（MLIR `dropSgLayoutAndData`）；什么都不剩时为 `None`
    fn drop_sg_layout_and_data(&self) -> Option<Self>;
    /// 根布局的秩
    fn root_rank(&self) -> usize;
    /// 展平成根布局 + 根布局下标里的切片维（MLIR `SliceAttr::flatten`）
    fn flatten(&self) -> (Self, Vec<i64>);
    /// 根布局的 `order`（没写时为逆序 `[r-1, .., 0]`）
    fn root_order(&self) -> Vec<i64>;
    /// 去掉切片维、重新编号后的 `order`（MLIR `getEffectiveOrderAsInt`）
    fn effective_order(&self) -> Vec<i64>;
    /// 每个子组分到的形状（MLIR `computeDistributedShape`，只做工作组级）
    fn distributed_shape(&self, shape: &[i64]) -> Option<Vec<i64>>;
    /// 子组的形状与块数（MLIR `getSgShapeAndCount`）：分不了时为原形状、1 块
    fn sg_shape_and_count(&self, shape: &[i64]) -> (Vec<i64>, usize);
    /// 子组号 `id` 拆成各维下标（按根布局的 `order`，再去掉切片维）
    fn static_ids(&self, id: i64) -> Vec<i64>;
    /// 子组 `id` 拿到的各块起点（MLIR `computeStaticDistributedCoords`）
    fn static_coords(&self, id: i64, shape: &[i64]) -> Vec<Vec<i64>>;
    /// 两个布局在子组级上分法相同（MLIR `isCompatibleWith(.., Subgroup)`）
    fn sg_compatible(&self, other: &Self, shape: &[i64]) -> bool;
    /// 子组数（MLIR `getNumSubgroups`）
    fn num_subgroups(&self) -> i64;
}

impl LayoutOps for Layout {
    fn lanes(lane_layout: &[i64], lane_data: &[i64], order: Option<Vec<i64>>) -> Self {
        Self::Plain(LayoutAttr { lane_layout: Some(lane_layout.to_vec()), lane_data: Some(lane_data.to_vec()), order, ..LayoutAttr::default() })
    }

    fn slice(self, dims: &[i64]) -> Self {
        Self::Slice(Box::new(self), dims.to_vec())
    }

    fn effective(&self, key: &str) -> Option<Vec<i64>> {
        match self {
            Self::Plain(l) => l.field(key).map(<[i64]>::to_vec),
            Self::Slice(parent, dims) => {
                let all = parent.effective(key)?;
                Some(all.iter().enumerate().filter(|(i, _)| !dims.contains(&(*i as i64))).map(|(_, x)| *x).collect())
            }
        }
    }

    fn lane_layout(&self) -> Vec<i64> {
        self.effective("lane_layout").unwrap_or_default()
    }

    fn lane_data(&self) -> Vec<i64> {
        self.effective("lane_data").unwrap_or_default()
    }

    fn inst_data(&self) -> Vec<i64> {
        self.effective("inst_data").unwrap_or_default()
    }

    fn drop_inst_data(&self) -> Option<Self> {
        match self {
            Self::Plain(l) => {
                let rest = LayoutAttr { inst_data: None, ..l.clone() };
                (!rest.is_empty()).then_some(Self::Plain(rest))
            }
            Self::Slice(parent, dims) => Some(Self::Slice(Box::new(parent.drop_inst_data()?), dims.clone())),
        }
    }

    /// `order` 按逆排列改写，没有 `sg_layout` 与 `lane_layout` 时去掉 `order`；其余各项按 `perm` 取
    fn transpose_dims(&self, perm: &[i64]) -> Option<Self> {
        let Self::Plain(l) = self else { return None };
        let mut inv = alloc::vec![0i64; perm.len()];
        for (i, &p) in perm.iter().enumerate() {
            *inv.get_mut(usize::try_from(p).ok()?)? = i as i64;
        }
        let spread = l.sg_layout.is_some() || l.lane_layout.is_some();
        let mut out = l.clone();
        for (k, v) in out.fields_mut() {
            let Some(xs) = v.as_ref() else { continue };
            let ys: Vec<i64> = if k == "order" {
                if !spread {
                    *v = None;
                    continue;
                }
                xs.iter().map(|&d| usize::try_from(d).ok().and_then(|d| inv.get(d).copied())).collect::<Option<_>>()?
            } else {
                perm.iter().map(|&p| usize::try_from(p).ok().and_then(|p| xs.get(p).copied())).collect::<Option<_>>()?
            };
            *v = Some(ys);
        }
        Some(Self::Plain(out))
    }

    fn set_unit_dim_data(&self, dims: &[i64]) -> Option<Self> {
        if let Self::Slice(..) = self {
            // 切片布局：维号换成根布局的，改根布局（MLIR `SliceAttr::setUnitDimData`）
            let (root, fd) = self.flatten();
            let rest: Vec<i64> = (0..root.root_rank() as i64).filter(|d| !fd.contains(d)).collect();
            let mapped: Vec<i64> = dims.iter().filter_map(|&d| usize::try_from(d).ok().and_then(|d| rest.get(d).copied())).collect();
            return Some(Self::Slice(Box::new(root.set_unit_dim_data(&mapped)?), fd));
        }
        let Self::Plain(l) = self else { return None };
        let mut out = l.clone();
        for xs in [&mut out.sg_data, &mut out.inst_data, &mut out.lane_data].into_iter().flatten() {
            for &d in dims {
                if let Some(x) = usize::try_from(d).ok().and_then(|d| xs.get_mut(d)) {
                    *x = 1;
                }
            }
        }
        Some(Self::Plain(out))
    }

    fn map_last_data(&self, f: impl Fn(i64) -> i64) -> Option<Self> {
        let Self::Plain(l) = self else { return None };
        let mut out = l.clone();
        for xs in [&mut out.sg_data, &mut out.inst_data, &mut out.lane_data].into_iter().flatten() {
            if let Some(x) = xs.last_mut() {
                *x = f(*x);
            }
        }
        Some(Self::Plain(out))
    }

    fn drop_last_dim(&self) -> Option<Self> {
        let Self::Plain(l) = self else { return None };
        let mut out = l.clone();
        for (k, v) in out.fields_mut() {
            let Some(xs) = v.as_mut() else { continue };
            if k == "order" {
                let last = xs.len() as i64 - 1;
                xs.retain(|&d| d != last);
            } else {
                xs.pop();
            }
            if xs.is_empty() {
                *v = None;
            }
        }
        Some(Self::Plain(out))
    }

    fn for_subgroup(&self) -> bool {
        self.root().sg_layout.is_none()
    }

    fn for_workgroup(&self) -> bool {
        !self.for_subgroup()
    }

    fn sg_layout(&self) -> Vec<i64> {
        self.effective("sg_layout").unwrap_or_default()
    }

    fn sg_data(&self) -> Vec<i64> {
        self.effective("sg_data").unwrap_or_default()
    }

    /// 只剩 `inst_data`、`lane_*`，`order` 随 `lane_layout` 留
    fn drop_sg_layout_and_data(&self) -> Option<Self> {
        match self {
            Self::Plain(l) => {
                if l.inst_data.is_none() && l.lane_layout.is_none() {
                    return None;
                }
                let order = if l.lane_layout.is_some() { l.order.clone() } else { None };
                Some(Self::Plain(LayoutAttr { inst_data: l.inst_data.clone(), lane_layout: l.lane_layout.clone(), lane_data: l.lane_data.clone(), order, ..LayoutAttr::default() }))
            }
            Self::Slice(..) => {
                let (root, dims) = self.flatten();
                Some(Self::Slice(Box::new(root.drop_sg_layout_and_data()?), dims))
            }
        }
    }

    fn root_rank(&self) -> usize {
        let r = self.root();
        [&r.sg_layout, &r.lane_layout, &r.inst_data, &r.sg_data, &r.lane_data].into_iter().find_map(|v| v.as_ref()).map_or(0, |d| d.len())
    }

    fn flatten(&self) -> (Self, Vec<i64>) {
        match self {
            Self::Plain(_) => (self.clone(), Vec::new()),
            Self::Slice(parent, dims) => {
                let (root, mut pd) = parent.flatten();
                let rest: Vec<i64> = (0..root.root_rank() as i64).filter(|d| !pd.contains(d)).collect();
                pd.extend(dims.iter().filter_map(|&d| usize::try_from(d).ok().and_then(|d| rest.get(d).copied())));
                pd.sort_unstable();
                (root, pd)
            }
        }
    }

    fn root_order(&self) -> Vec<i64> {
        self.root().order.clone().unwrap_or_else(|| (0..self.root_rank() as i64).rev().collect())
    }

    fn effective_order(&self) -> Vec<i64> {
        let (_, dims) = self.flatten();
        self.root_order().into_iter().filter(|d| !dims.contains(d)).map(|d| d - dims.iter().filter(|&&s| s < d).count() as i64).collect()
    }

    /// 每个子组分到的形状（MLIR `computeDistributedShape`，只做工作组级）
    fn distributed_shape(&self, shape: &[i64]) -> Option<Vec<i64>> {
        let (layout, sub) = (self.sg_layout(), self.sg_data());
        if layout.len() != shape.len() || sub.len() != shape.len() {
            return None;
        }
        let mut out = Vec::new();
        for (i, &dim) in shape.iter().enumerate() {
            let unit = layout[i] * sub[i];
            if unit != 0 && dim % unit == 0 {
                let d = dim / layout[i];
                if d % sub[i] != 0 {
                    return None;
                }
                out.push(d);
            } else if dim == sub[i] {
                out.push(dim);
            } else {
                return None;
            }
        }
        Some(out)
    }

    /// 子组的形状与块数（MLIR `getSgShapeAndCount`）：分不了时为原形状、1 块
    fn sg_shape_and_count(&self, shape: &[i64]) -> (Vec<i64>, usize) {
        match self.distributed_shape(shape) {
            Some(d) => {
                let sub = self.sg_data();
                let n = d.iter().product::<i64>() / sub.iter().product::<i64>().max(1);
                (sub, usize::try_from(n).unwrap_or(1))
            }
            None => (shape.to_vec(), 1),
        }
    }

    /// 子组号 `id` 拆成各维下标（按根布局的 `order`，再去掉切片维）
    fn static_ids(&self, id: i64) -> Vec<i64> {
        let (root, dims) = self.flatten();
        let layout = root.sg_layout();
        let mut ids = alloc::vec![0; layout.len()];
        let mut rem = id;
        for d in root.root_order() {
            let Some(&n) = usize::try_from(d).ok().and_then(|d| layout.get(d)) else { continue };
            if n != 0 {
                ids[d as usize] = rem % n;
                rem /= n;
            }
        }
        ids.into_iter().enumerate().filter(|(i, _)| !dims.contains(&(*i as i64))).map(|(_, x)| x).collect()
    }

    /// 子组 `id` 拿到的各块起点（MLIR `computeStaticDistributedCoords`）
    fn static_coords(&self, id: i64, shape: &[i64]) -> Vec<Vec<i64>> {
        let (layout, sub) = (self.sg_layout(), self.sg_data());
        let ids = self.static_ids(id);
        let unit: Vec<i64> = shape.iter().enumerate().map(|(i, &s)| s.min(layout[i] * sub[i])).collect();
        tile_offsets(shape, &unit).into_iter().map(|u| (0..shape.len()).map(|i| (u[i] + ids[i] * sub[i]) % shape[i]).collect()).collect()
    }

    /// 两个布局在子组级上分法相同（MLIR `isCompatibleWith(.., Subgroup)`）
    fn sg_compatible(&self, other: &Self, shape: &[i64]) -> bool {
        if self.effective_order() == other.effective_order() && self.sg_layout() == other.sg_layout() && self.sg_data() == other.sg_data() {
            return true;
        }
        if self.sg_data().is_empty() || other.sg_data().is_empty() {
            return false;
        }
        let n: i64 = self.flatten().0.sg_layout().iter().product();
        (0..n).all(|id| self.static_coords(id, shape) == other.static_coords(id, shape))
    }

    /// 子组数（MLIR `getNumSubgroups`）
    fn num_subgroups(&self) -> i64 {
        self.flatten().0.sg_layout().iter().product()
    }
}

/// 各块的起点（行主序，MLIR `StaticTileOffsetRange`）
pub(crate) fn tile_offsets(shape: &[i64], tile: &[i64]) -> Vec<Vec<i64>> {
    let counts: Vec<i64> = shape.iter().zip(tile).map(|(s, t)| s / t).collect();
    let total: i64 = counts.iter().product();
    (0..total)
        .map(|mut k| {
            let mut off = vec![0; shape.len()];
            for d in (0..shape.len()).rev() {
                off[d] = (k % counts[d]) * tile[d];
                k /= counts[d];
            }
            off
        })
        .collect()
}
