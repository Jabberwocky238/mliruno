//! 分发布局 `#xegpu.layout<..>` / `#xegpu.slice<..>`（上游 `LayoutAttr` / `SliceAttr`，合称 `DistributeLayoutAttr`）。

use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrTrait, Context, Slot};

use crate::{Cursor, ParseError, Printer, PropValue, mlir};

/// 上游 `LayoutAttr` 各项的名字，按声明顺序
const KEYS: [&str; 6] = ["sg_layout", "sg_data", "inst_data", "lane_layout", "lane_data", "order"];

/// `#xegpu.layout<..>`：各项是整数数组，没写的为 `None`
#[mlir::attr(
    "xegpu.layout",
    format = custom
)]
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

    fn parse(p: &mut Cursor<'_, '_>) -> Result<Self, ParseError> {
        p.expect("<")?;
        let mut out = Self::default();
        p.list(">", |p| {
            let key = p.ident()?;
            let Some((_, slot)) = out.fields_mut().into_iter().find(|(k, _)| *k == key) else { return p.err(format!("unknown parameter `{key}`")) };
            p.expect("=")?;
            *slot = Some(p.opt_list("[", "]", Cursor::signed)?);
            Ok(())
        })?;
        Ok(out)
    }

    fn print(&self, _: &Context, out: &mut String) {
        let xs: Vec<String> = self.fields().into_iter().filter_map(|(k, v)| v.as_ref().map(|v| format!("{k} = {v:?}"))).collect();
        out.push_str(&format!("<{}>", xs.join(", ")));
    }
}

/// `#xegpu.slice<父布局, dims = [..]>`：切掉若干维的布局
#[mlir::attr(
    "xegpu.slice",
    format = "`<` $parent `,` `dims` `=` `[` $dims `]` `>`"
)]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SliceAttr {
    /// [`LayoutAttr`] 或 [`SliceAttr`]
    pub parent: Attr,
    pub dims: Vec<i64>,
}

/// 分发布局（上游 `DistributeLayoutAttr`）：`#xegpu.layout<..>`，或切掉若干维的 `#xegpu.slice<父布局, dims = [..]>`
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DistributeLayout {
    Plain(LayoutAttr),
    Slice(Box<DistributeLayout>, Vec<i64>),
}

impl DistributeLayout {
    /// 属性是 `#xegpu.layout` / `#xegpu.slice` 时读出来
    pub fn of(a: Attr, ctx: &Context) -> Option<Self> {
        if let Some(l) = LayoutAttr::of(a, ctx) {
            return Some(Self::Plain(l));
        }
        let s = SliceAttr::of(a, ctx)?;
        Some(Self::Slice(Box::new(Self::of(s.parent, ctx)?), s.dims))
    }

    /// 写成属性
    pub fn attr(&self, ctx: &Context) -> Attr {
        match self {
            Self::Plain(l) => l.attr(ctx),
            Self::Slice(parent, dims) => SliceAttr { parent: parent.attr(ctx), dims: dims.clone() }.attr(ctx),
        }
    }

    /// 根布局（上游 `SliceAttr::flatten().getParent()`）
    pub fn root(&self) -> &LayoutAttr {
        match self {
            Self::Plain(l) => l,
            Self::Slice(parent, _) => parent.root(),
        }
    }
}

/// 作类型的参数：写完整的属性
impl PropValue for DistributeLayout {
    fn from_attr(ctx: &Context, a: Option<Attr>, _: &Slot) -> Result<Self, ()> {
        a.and_then(|a| Self::of(a, ctx)).ok_or(())
    }

    fn to_attr(&self, ctx: &Context, _: &Slot) -> Option<Attr> {
        Some(self.attr(ctx))
    }

    fn parse(p: &mut Cursor<'_, '_>, _: &Slot) -> Result<Self, ParseError> {
        let a = p.attr()?;
        Self::of(a, p.ctx()).map_or_else(|| p.err("expected `#xegpu.layout` or `#xegpu.slice`"), Ok)
    }

    fn print(&self, ctx: &Context, _: &Slot) -> String {
        Printer::attr_text(ctx, self.attr(ctx))
    }

    fn present(&self, _: &Context, _: &Slot) -> bool {
        true
    }

    fn absent(_: &Context, _: &Slot) -> Self {
        Self::Plain(LayoutAttr::default())
    }

    fn ahead(p: &mut Cursor<'_, '_>, _: &Slot) -> bool {
        p.at(b'#')
    }
}
