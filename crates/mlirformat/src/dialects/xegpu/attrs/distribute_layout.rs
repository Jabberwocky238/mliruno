use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrTrait, Context, Slot};

use crate::{Cursor, ParseError, Printer, PropValue};
use crate::dialects::xegpu::{LayoutAttr, SliceAttr};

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
