//! `#xegpu.layout` / `#xegpu.slice` 布局属性与 `!xegpu.tensor_desc` 类型。上游是结构化的属性 / 类型，这里的 IR 里
//! 是不透明文本（别名已展开）：按文本解析成下面的结构，改完再写回文本

use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attribute, Extended, Str, Type};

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

/// `[1, 2]`
fn ints(s: &str) -> Option<Vec<i64>> {
    let body = s.trim().strip_prefix('[')?.strip_suffix(']')?.trim();
    if body.is_empty() {
        return Some(Vec::new());
    }
    body.split(',').map(|x| x.trim().parse().ok()).collect()
}

fn list(v: &[i64]) -> String {
    let xs: Vec<String> = v.iter().map(|x| format!("{x}")).collect();
    format!("[{}]", xs.join(", "))
}

/// `#name<body>` 形式的属性
fn extended_attr(text: &str) -> Attribute<'static> {
    let name_end = text.find('<').unwrap_or(text.len());
    let ext = Extended { name: Str::from(String::from(&text[1..name_end])), body: Some(Str::from(String::from(&text[name_end..]))), params: Vec::new() };
    Attribute::Extended { ext: Box::new(ext), ty: None }
}

/// 布局（MLIR `DistributeLayoutAttr`）
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Layout {
    /// `#xegpu.layout<键 = 值, ..>`：按书写顺序保留各项的原文
    Plain(Vec<(String, String)>),
    /// `#xegpu.slice<父布局, dims = [..]>`
    Slice(Box<Layout>, Vec<i64>),
}

impl Layout {
    fn parse(text: &str) -> Option<Self> {
        let t = text.trim();
        if let Some(body) = t.strip_prefix("#xegpu.layout<").and_then(|b| b.strip_suffix('>')) {
            let mut fields = Vec::new();
            for part in split_top(body).into_iter().filter(|p| !p.is_empty()) {
                let (k, v) = part.split_once('=')?;
                fields.push((String::from(k.trim()), String::from(v.trim())));
            }
            return Some(Self::Plain(fields));
        }
        let body = t.strip_prefix("#xegpu.slice<")?.strip_suffix('>')?;
        let parts = split_top(body);
        let [parent, dims] = parts.as_slice() else { return None };
        let dims = ints(dims.strip_prefix("dims")?.trim_start().strip_prefix('=')?)?;
        Some(Self::Slice(Box::new(Self::parse(parent)?), dims))
    }

    /// 属性是布局时解析出来
    pub(super) fn of_attr(a: &Attribute<'_>) -> Option<Self> {
        let Attribute::Extended { ext, .. } = a else { return None };
        if !matches!(&*ext.name, "xegpu.layout" | "xegpu.slice") {
            return None;
        }
        Self::parse(&format!("#{}{}", ext.name, ext.body.as_deref().unwrap_or("")))
    }

    fn text(&self) -> String {
        match self {
            Self::Plain(fields) => {
                let xs: Vec<String> = fields.iter().map(|(k, v)| format!("{k} = {v}")).collect();
                format!("#xegpu.layout<{}>", xs.join(", "))
            }
            Self::Slice(parent, dims) => format!("#xegpu.slice<{}, dims = {}>", parent.text(), list(dims)),
        }
    }

    pub(super) fn attr(&self) -> Attribute<'static> {
        extended_attr(&self.text())
    }

    /// 只有 `lane_layout`、`lane_data`（与可选的 `order`）的布局
    pub(super) fn lanes(lane_layout: &[i64], lane_data: &[i64], order: Option<String>) -> Self {
        let mut fields = alloc::vec![(String::from("lane_layout"), list(lane_layout)), (String::from("lane_data"), list(lane_data))];
        if let Some(o) = order {
            fields.push((String::from("order"), o));
        }
        Self::Plain(fields)
    }

    /// 切掉 `dims` 的切片布局
    pub(super) fn slice(self, dims: &[i64]) -> Self {
        Self::Slice(Box::new(self), dims.to_vec())
    }

    /// 根布局（MLIR `SliceAttr::flatten().getParent()`）
    pub(super) fn root(&self) -> &Self {
        match self {
            Self::Plain(_) => self,
            Self::Slice(parent, _) => parent.root(),
        }
    }

    /// 根布局某项的原文
    pub(super) fn field(&self, key: &str) -> Option<&str> {
        let Self::Plain(fields) = self.root() else { return None };
        fields.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str())
    }

    /// 某项去掉各层切片维后的值（MLIR `getEffectiveLaneLayoutAsInt` 等）
    fn effective(&self, key: &str) -> Option<Vec<i64>> {
        match self {
            Self::Plain(_) => ints(self.field(key)?),
            Self::Slice(parent, dims) => {
                let all = parent.effective(key)?;
                Some(all.iter().enumerate().filter(|(i, _)| !dims.contains(&(*i as i64))).map(|(_, x)| *x).collect())
            }
        }
    }

    pub(super) fn lane_layout(&self) -> Vec<i64> {
        self.effective("lane_layout").unwrap_or_default()
    }

    pub(super) fn lane_data(&self) -> Vec<i64> {
        self.effective("lane_data").unwrap_or_default()
    }

    /// 去掉切片维后的 `inst_data`（MLIR `getEffectiveInstDataAsInt`）；没有时为空
    pub(super) fn inst_data(&self) -> Vec<i64> {
        self.effective("inst_data").unwrap_or_default()
    }

    /// 去掉 `inst_data`（MLIR `dropInstData`）；什么都不剩时为 `None`
    pub(super) fn drop_inst_data(&self) -> Option<Self> {
        match self {
            Self::Plain(fields) => {
                let rest: Vec<(String, String)> = fields.iter().filter(|(k, _)| k != "inst_data").cloned().collect();
                (!rest.is_empty()).then_some(Self::Plain(rest))
            }
            Self::Slice(parent, dims) => Some(Self::Slice(Box::new(parent.drop_inst_data()?), dims.clone())),
        }
    }

    /// 维度重排（MLIR `transposeDims`，只做非切片布局）：各数组项按 `perm` 取，`order` 按逆排列改写；
    /// 没有 `sg_layout` 与 `lane_layout` 时去掉 `order`
    pub(super) fn transpose_dims(&self, perm: &[i64]) -> Option<Self> {
        let Self::Plain(fields) = self else { return None };
        let mut inv = alloc::vec![0i64; perm.len()];
        for (i, &p) in perm.iter().enumerate() {
            *inv.get_mut(usize::try_from(p).ok()?)? = i as i64;
        }
        let spread = fields.iter().any(|(k, _)| k == "sg_layout" || k == "lane_layout");
        let mut out = Vec::new();
        for (k, v) in fields {
            let xs = ints(v)?;
            let ys: Vec<i64> = if k == "order" {
                if !spread {
                    continue;
                }
                xs.iter().map(|&d| usize::try_from(d).ok().and_then(|d| inv.get(d).copied())).collect::<Option<_>>()?
            } else {
                perm.iter().map(|&p| usize::try_from(p).ok().and_then(|p| xs.get(p).copied())).collect::<Option<_>>()?
            };
            out.push((k.clone(), list(&ys)));
        }
        Some(Self::Plain(out))
    }

    /// 把 `dims` 维的 `sg_data`、`inst_data`、`lane_data` 设成 1（MLIR `setUnitDimData`，只做非切片布局）
    pub(super) fn set_unit_dim_data(&self, dims: &[i64]) -> Option<Self> {
        if let Self::Slice(..) = self {
            // 切片布局：维号换成根布局的，改根布局（MLIR `SliceAttr::setUnitDimData`）
            let (root, fd) = self.flatten();
            let rest: Vec<i64> = (0..root.root_rank() as i64).filter(|d| !fd.contains(d)).collect();
            let mapped: Vec<i64> = dims.iter().filter_map(|&d| usize::try_from(d).ok().and_then(|d| rest.get(d).copied())).collect();
            return Some(Self::Slice(Box::new(root.set_unit_dim_data(&mapped)?), fd));
        }
        let Self::Plain(fields) = self else { return None };
        let mut out = Vec::new();
        for (k, v) in fields {
            if matches!(k.as_str(), "sg_data" | "inst_data" | "lane_data") {
                let mut xs = ints(v)?;
                for &d in dims {
                    if let Some(x) = usize::try_from(d).ok().and_then(|d| xs.get_mut(d)) {
                        *x = 1;
                    }
                }
                out.push((k.clone(), list(&xs)));
            } else {
                out.push((k.clone(), v.clone()));
            }
        }
        Some(Self::Plain(out))
    }

    /// 最后一维的 `sg_data`、`inst_data`、`lane_data` 按 `f` 改（MLIR `setDimData(rank - 1, ..)`，只做非切片布局）
    pub(super) fn map_last_data(&self, f: impl Fn(i64) -> i64) -> Option<Self> {
        let Self::Plain(fields) = self else { return None };
        let mut out = Vec::new();
        for (k, v) in fields {
            if matches!(k.as_str(), "sg_data" | "inst_data" | "lane_data") {
                let mut xs = ints(v)?;
                if let Some(x) = xs.last_mut() {
                    *x = f(*x);
                }
                out.push((k.clone(), list(&xs)));
            } else {
                out.push((k.clone(), v.clone()));
            }
        }
        Some(Self::Plain(out))
    }

    /// 去掉最后一维（MLIR `dropDims({rank - 1})`，只做非切片布局）
    pub(super) fn drop_last_dim(&self) -> Option<Self> {
        let Self::Plain(fields) = self else { return None };
        let mut out = Vec::new();
        for (k, v) in fields {
            let mut xs = ints(v)?;
            if k == "order" {
                let last = xs.len() as i64 - 1;
                xs.retain(|&d| d != last);
            } else {
                xs.pop();
            }
            if !xs.is_empty() {
                out.push((k.clone(), list(&xs)));
            }
        }
        Some(Self::Plain(out))
    }

    /// 子组级（MLIR `isForSubgroup`：没有 `sg_layout`）
    pub(super) fn for_subgroup(&self) -> bool {
        self.field("sg_layout").is_none()
    }

    /// 工作组级（MLIR `isForWorkgroup`：有 `sg_layout`）
    pub(super) fn for_workgroup(&self) -> bool {
        !self.for_subgroup()
    }

    /// 去掉切片维后的 `sg_layout`（MLIR `getEffectiveSgLayoutAsInt`）
    pub(super) fn sg_layout(&self) -> Vec<i64> {
        self.effective("sg_layout").unwrap_or_default()
    }

    /// 去掉切片维后的 `sg_data`；没写时为空
    pub(super) fn sg_data(&self) -> Vec<i64> {
        self.effective("sg_data").unwrap_or_default()
    }

    /// 去掉 `sg_layout`、`sg_data`（MLIR `dropSgLayoutAndData`）：只剩 `inst_data`、`lane_*`，`order` 随 `lane_layout` 留；
    /// 什么都不剩时为 `None`
    pub(super) fn drop_sg_layout_and_data(&self) -> Option<Self> {
        match self {
            Self::Plain(fields) => {
                let has = |k: &str| fields.iter().any(|(x, _)| x == k);
                if !has("inst_data") && !has("lane_layout") {
                    return None;
                }
                let lanes = has("lane_layout");
                let rest = fields.iter().filter(|(k, _)| matches!(k.as_str(), "inst_data" | "lane_layout" | "lane_data") || (k == "order" && lanes)).cloned().collect();
                Some(Self::Plain(rest))
            }
            Self::Slice(..) => {
                let (root, dims) = self.flatten();
                Some(Self::Slice(Box::new(root.drop_sg_layout_and_data()?), dims))
            }
        }
    }

    /// 根布局的秩
    fn root_rank(&self) -> usize {
        ["sg_layout", "lane_layout", "inst_data", "sg_data", "lane_data"].iter().find_map(|k| self.field(k).and_then(ints)).map_or(0, |v| v.len())
    }

    /// 展平成根布局 + 根布局下标里的切片维（MLIR `SliceAttr::flatten`）
    pub(super) fn flatten(&self) -> (Self, Vec<i64>) {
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

    /// 根布局的 `order`（没写时为逆序 `[r-1, .., 0]`）
    pub(super) fn root_order(&self) -> Vec<i64> {
        self.field("order").and_then(ints).unwrap_or_else(|| (0..self.root_rank() as i64).rev().collect())
    }

    /// 去掉切片维、重新编号后的 `order`（MLIR `getEffectiveOrderAsInt`）
    pub(super) fn effective_order(&self) -> Vec<i64> {
        let (_, dims) = self.flatten();
        self.root_order().into_iter().filter(|d| !dims.contains(d)).map(|d| d - dims.iter().filter(|&&s| s < d).count() as i64).collect()
    }

    /// 每个子组分到的形状（MLIR `computeDistributedShape`，只做工作组级）
    pub(super) fn distributed_shape(&self, shape: &[i64]) -> Option<Vec<i64>> {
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
    pub(super) fn sg_shape_and_count(&self, shape: &[i64]) -> (Vec<i64>, usize) {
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
    pub(super) fn static_ids(&self, id: i64) -> Vec<i64> {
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
    pub(super) fn static_coords(&self, id: i64, shape: &[i64]) -> Vec<Vec<i64>> {
        let (layout, sub) = (self.sg_layout(), self.sg_data());
        let ids = self.static_ids(id);
        let unit: Vec<i64> = shape.iter().enumerate().map(|(i, &s)| s.min(layout[i] * sub[i])).collect();
        super::common::tile_offsets(shape, &unit).into_iter().map(|u| (0..shape.len()).map(|i| (u[i] + ids[i] * sub[i]) % shape[i]).collect()).collect()
    }

    /// 两个布局在子组级上分法相同（MLIR `isCompatibleWith(.., Subgroup)`）
    pub(super) fn sg_compatible(&self, other: &Self, shape: &[i64]) -> bool {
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
    pub(super) fn num_subgroups(&self) -> i64 {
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
