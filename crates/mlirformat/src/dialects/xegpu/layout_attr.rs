//! `#xegpu.layout<..>` / `#xegpu.slice<..>` 的结构化读法（上游 `LayoutAttr` / `SliceAttr`，合称 `DistributeLayoutAttr`）：
//! 属性在 mlircontext 里只是方言属性（名字 + 尖括号正文），各项的含义只有 xegpu 方言知道，读写正文的逻辑放在这里。
//! 打印按上游 `LayoutAttr` 的参数声明顺序（`sg_layout`、`sg_data`、`inst_data`、`lane_layout`、`lane_data`、`order`），
//! 没有的项不写，同上游 `struct(params)` 的写法。

use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attribute, Extended, Str};

/// 上游 `LayoutAttr` 各项的名字，按声明顺序
const KEYS: [&str; 6] = ["sg_layout", "sg_data", "inst_data", "lane_layout", "lane_data", "order"];

/// `#xegpu.layout<..>`：各项是整数数组，没写的为 `None`
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LayoutAttr {
    pub sg_layout: Option<Vec<i64>>,
    pub sg_data: Option<Vec<i64>>,
    pub inst_data: Option<Vec<i64>>,
    pub lane_layout: Option<Vec<i64>>,
    pub lane_data: Option<Vec<i64>>,
    pub order: Option<Vec<i64>>,
}

impl LayoutAttr {
    /// 各项（名字，值），按声明顺序
    pub fn fields(&self) -> [(&'static str, &Option<Vec<i64>>); 6] {
        [(KEYS[0], &self.sg_layout), (KEYS[1], &self.sg_data), (KEYS[2], &self.inst_data), (KEYS[3], &self.lane_layout), (KEYS[4], &self.lane_data), (KEYS[5], &self.order)]
    }

    /// 同 [`LayoutAttr::fields`]，可改
    pub fn fields_mut(&mut self) -> [(&'static str, &mut Option<Vec<i64>>); 6] {
        [
            (KEYS[0], &mut self.sg_layout),
            (KEYS[1], &mut self.sg_data),
            (KEYS[2], &mut self.inst_data),
            (KEYS[3], &mut self.lane_layout),
            (KEYS[4], &mut self.lane_data),
            (KEYS[5], &mut self.order),
        ]
    }

    /// 按名字取一项
    pub fn field(&self, key: &str) -> Option<&[i64]> {
        self.fields().into_iter().find(|(k, _)| *k == key).and_then(|(_, v)| v.as_deref())
    }

    /// 一项都没有
    pub fn is_empty(&self) -> bool {
        self.fields().iter().all(|(_, v)| v.is_none())
    }

    /// 读正文 `k = [..], ..`（不含尖括号）；有不认识的项或值不是整数数组时为 `None`
    fn parse_body(body: &str) -> Option<Self> {
        let mut out = Self::default();
        let mut rest = body.trim();
        while !rest.is_empty() {
            let (key, after) = rest.split_once('=')?;
            let after = after.trim_start().strip_prefix('[')?;
            let (list, after) = after.split_once(']')?;
            let slot = out.fields_mut().into_iter().find(|(k, _)| *k == key.trim())?.1;
            *slot = Some(ints(list)?);
            rest = after.trim_start();
            rest = rest.strip_prefix(',').map_or(rest, str::trim_start);
        }
        Some(out)
    }

    /// `#xegpu.layout<..>` 的写法
    pub fn text(&self) -> String {
        let xs: Vec<String> = self.fields().into_iter().filter_map(|(k, v)| v.as_ref().map(|v| format!("{k} = {}", list(v)))).collect();
        format!("#xegpu.layout<{}>", xs.join(", "))
    }
}

/// 分发布局（上游 `DistributeLayoutAttr`）：`#xegpu.layout<..>`，或切掉若干维的 `#xegpu.slice<父布局, dims = [..]>`
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DistributeLayout {
    Plain(LayoutAttr),
    Slice(Box<DistributeLayout>, Vec<i64>),
}

impl DistributeLayout {
    /// 属性是 `#xegpu.layout` / `#xegpu.slice` 时读出来
    pub fn of(a: &Attribute<'_>) -> Option<Self> {
        let Attribute::Extended { ext, .. } = a else { return None };
        if !matches!(&*ext.name, "xegpu.layout" | "xegpu.slice") {
            return None;
        }
        Self::parse(&format!("#{}{}", ext.name, ext.body.as_deref().unwrap_or("")))
    }

    /// 读写法 `#xegpu.layout<..>` / `#xegpu.slice<..>`（类型正文里出现的也是这种写法）
    pub fn parse(text: &str) -> Option<Self> {
        let t = text.trim();
        if let Some(body) = t.strip_prefix("#xegpu.layout<").and_then(|b| b.strip_suffix('>')) {
            return LayoutAttr::parse_body(body).map(Self::Plain);
        }
        let body = t.strip_prefix("#xegpu.slice<")?.strip_suffix('>')?;
        // 切片维总在最后：`父布局, dims = [..]`
        let at = body.rfind("dims")?;
        let parent = body[..at].trim_end().strip_suffix(',')?;
        let dims = body[at + "dims".len()..].trim_start().strip_prefix('=')?.trim();
        let dims = ints(dims.strip_prefix('[')?.strip_suffix(']')?)?;
        Some(Self::Slice(Box::new(Self::parse(parent)?), dims))
    }

    /// 写法
    pub fn text(&self) -> String {
        match self {
            Self::Plain(l) => l.text(),
            Self::Slice(parent, dims) => format!("#xegpu.slice<{}, dims = {}>", parent.text(), list(dims)),
        }
    }

    /// 写成属性
    pub fn attr(&self) -> Attribute<'static> {
        let text = self.text();
        let name_end = text.find('<').unwrap_or(text.len());
        let ext = Extended { name: Str::from(String::from(&text[1..name_end])), body: Some(Str::from(String::from(&text[name_end..]))), params: Vec::new() };
        Attribute::Extended { ext: Box::new(ext), ty: None }
    }

    /// 根布局（上游 `SliceAttr::flatten().getParent()`）
    pub fn root(&self) -> &LayoutAttr {
        match self {
            Self::Plain(l) => l,
            Self::Slice(parent, _) => parent.root(),
        }
    }
}

/// `1, 2`（方括号里面）
fn ints(s: &str) -> Option<Vec<i64>> {
    let body = s.trim();
    if body.is_empty() {
        return Some(Vec::new());
    }
    body.split(',').map(|x| x.trim().parse().ok()).collect()
}

/// `[1, 2]`
fn list(v: &[i64]) -> String {
    let xs: Vec<String> = v.iter().map(|x| format!("{x}")).collect();
    format!("[{}]", xs.join(", "))
}
