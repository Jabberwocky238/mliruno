//! `!xegpu.tensor_desc` 类型（IR 里是不透明文本，按文本解析，改完再写回）与布局的变换。
//! 布局 `#xegpu.layout` / `#xegpu.slice` 的数据（读写、各项）在 xegpu 方言（[`Layout`] = `DistributeLayout`），
//! 这里是 pass 用到的变换（MLIR `DistributeLayoutAttr` 的成员函数）：读字段，不读文本。

use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Extended, Str, Type};
use mlirformat::dialects::xegpu::{DistributeLayout as Layout, LayoutAttr};

/// 顶层逗号切分（括号、尖括号、方括号、花括号与引号里的逗号不切）
fn split_top(s: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let (mut depth, mut quoted, mut start) = (0i32, false, 0);
    for (i, c) in s.char_indices() {
        match c {
            '"' => quoted = !quoted,
            '<' | '[' | '(' | '{' if !quoted => depth += 1,
            '>' | ']' | ')' | '}' if !quoted => depth -= 1,
            ',' if !quoted && depth == 0 => {
                out.push(s[start..i].trim());
                start = i + 1;
            }
            _ => {}
        }
    }
    out.push(s[start..].trim());
    out
}

/// 布局的变换（MLIR `DistributeLayoutAttr` 的成员函数），实现在 [`Layout`] 上
pub(super) trait LayoutOps: Sized {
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
        [&r.sg_layout, &r.lane_layout, &r.inst_data, &r.sg_data, &r.lane_data].into_iter().find_map(|v| v.as_ref()).map_or(0, Vec::len)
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
        super::common::tile_offsets(shape, &unit).into_iter().map(|u| (0..shape.len()).map(|i| (u[i] + ids[i] * sub[i]) % shape[i]).collect()).collect()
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

/// `!xegpu.tensor_desc<形状x元素, ..>`
#[derive(Clone, Debug)]
pub(super) struct TensorDesc {
    pub(super) shape: Vec<i64>,
    elem: String,
    /// `#xegpu.block_tdesc_attr<..>` 的各项原文（`array_length = 2 : i64` 等）
    encoding: Vec<(String, String)>,
    /// 其余编码（如 `#xegpu.scatter_tdesc_attr<..>`）的原文
    others: Vec<String>,
    pub(super) layout: Option<Layout>,
}

impl TensorDesc {
    pub(super) fn parse(ty: &Type<'_>) -> Option<Self> {
        let Type::Extended(ext) = ty else { return None };
        if &*ext.name != "xegpu.tensor_desc" {
            return None;
        }
        let body = ext.body.as_deref()?.trim().strip_prefix('<')?.strip_suffix('>')?;
        let parts = split_top(body);
        let (head, rest) = parts.split_first()?;
        let mut shape = Vec::new();
        let mut s = *head;
        loop {
            let n = s.bytes().take_while(u8::is_ascii_digit).count();
            if n == 0 || s.as_bytes().get(n) != Some(&b'x') {
                break;
            }
            shape.push(s[..n].parse().ok()?);
            s = &s[n + 1..];
        }
        let mut desc = Self { shape, elem: String::from(s), encoding: Vec::new(), others: Vec::new(), layout: None };
        for p in rest {
            if let Some(b) = p.strip_prefix("#xegpu.block_tdesc_attr<").and_then(|b| b.strip_suffix('>')) {
                for f in split_top(b).into_iter().filter(|f| !f.is_empty()) {
                    let (k, v) = f.split_once('=')?;
                    desc.encoding.push((String::from(k.trim()), String::from(v.trim())));
                }
            } else if p.starts_with("#xegpu.layout<") || p.starts_with("#xegpu.slice<") {
                desc.layout = Some(Layout::parse(p)?);
            } else {
                desc.others.push(String::from(*p));
            }
        }
        Some(desc)
    }

    pub(super) fn ty(&self) -> Type<'static> {
        let mut body = String::from("<");
        for d in &self.shape {
            body.push_str(&format!("{d}x"));
        }
        body.push_str(&self.elem);
        if !self.encoding.is_empty() {
            let xs: Vec<String> = self.encoding.iter().map(|(k, v)| format!("{k} = {v}")).collect();
            body.push_str(&format!(", #xegpu.block_tdesc_attr<{}>", xs.join(", ")));
        }
        for o in &self.others {
            body.push_str(&format!(", {o}"));
        }
        if let Some(l) = &self.layout {
            body.push_str(&format!(", {}", l.text()));
        }
        body.push('>');
        Type::Extended(Box::new(Extended { name: Str::from("xegpu.tensor_desc"), body: Some(Str::from(body)), params: Vec::new() }))
    }

    pub(super) fn array_length(&self) -> i64 {
        let v = self.encoding.iter().find(|(k, _)| k == "array_length").map(|(_, v)| v.as_str());
        v.and_then(|v| v.split(':').next()?.trim().parse().ok()).unwrap_or(1)
    }

    /// 改数组长（1 为缺省，不写出；同上游的书写顺序：`memory_space` 之后、`boundary_check` 之前）
    pub(super) fn set_array_length(&mut self, n: i64) {
        self.encoding.retain(|(k, _)| k != "array_length");
        if n != 1 {
            let at = self.encoding.iter().position(|(k, _)| k != "memory_space").unwrap_or(self.encoding.len());
            self.encoding.insert(at, (String::from("array_length"), format!("{n} : i64")));
        }
    }

    /// 元素位宽
    pub(super) fn elem_bits(&self) -> Option<u32> {
        let e = self.elem.as_str();
        match e {
            "index" => return Some(64),
            "bf16" => return Some(16),
            "tf32" => return Some(19),
            _ => {}
        }
        let digits = e.strip_prefix("si").or_else(|| e.strip_prefix("ui")).or_else(|| e.strip_prefix('i')).or_else(|| e.strip_prefix('f'))?;
        let n = digits.bytes().take_while(u8::is_ascii_digit).count();
        digits[..n].parse().ok()
    }

    /// 换成 `bits` 位整数元素
    pub(super) fn with_int_elem(mut self, bits: u32) -> Self {
        self.elem = format!("i{bits}");
        self
    }
}
