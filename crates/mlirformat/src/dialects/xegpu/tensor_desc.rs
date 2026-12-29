//! `!xegpu.tensor_desc<..>` 与它的编码 `#xegpu.block_tdesc_attr<..>`（上游 `TensorDescType`、`BlockTensorDescAttr`）。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{AttrTrait, Context, Ty};

use super::{DistributeLayout, MemorySpace};
use crate::{Cases, Cursor, ParseError, Printer, Shaped, mlir};

/// `!xegpu.tensor_desc<形状x元素, #xegpu.block_tdesc_attr<..>, 布局>`；编码全是缺省值时不写
#[mlir::ty(
    "xegpu.tensor_desc",
    format = custom
)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TensorDesc {
    /// 各维；动态维为 [`Shaped::DYNAMIC`]
    pub shape: Vec<i64>,
    pub elem: Ty,
    /// `memory_space = slm`（缺省 `global`）
    pub slm: bool,
    /// `array_length`（缺省 1）
    pub array_length: i64,
    /// `boundary_check`（缺省 `true`）
    pub boundary_check: bool,
    pub layout: Option<DistributeLayout>,
}

/// `#xegpu.block_tdesc_attr<array_length = 2 : i64>`；各项等于缺省值时不写
#[mlir::attr(
    "xegpu.block_tdesc_attr",
    format = custom
)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlockTensorDesc {
    pub memory_space: MemorySpace,
    pub array_length: i64,
    pub boundary_check: bool,
}

impl Default for BlockTensorDesc {
    fn default() -> Self {
        Self { memory_space: MemorySpace::global, array_length: 1, boundary_check: true }
    }
}

impl BlockTensorDesc {
    fn parse(p: &mut Cursor<'_, '_>) -> Result<Self, ParseError> {
        p.expect("<")?;
        let mut b = Self::default();
        p.list(">", |p| {
            let key = p.ident()?;
            p.expect("=")?;
            match key {
                "memory_space" => b.memory_space = Cursor::parse_case(p, false)?,
                "array_length" => {
                    let a = p.attr()?;
                    let Some(n) = p.ctx().attr_data(a).as_i64() else { return p.err("expected integer") };
                    b.array_length = n;
                }
                "boundary_check" => b.boundary_check = p.bool_word()?,
                _ => return p.err(format!("unknown parameter `{key}`")),
            }
            Ok(())
        })?;
        Ok(b)
    }

    fn print(&self, _: &Context, out: &mut String) {
        let d = Self::default();
        let mut xs = Vec::new();
        if self.memory_space != d.memory_space {
            xs.push(format!("memory_space = {}", self.memory_space.word()));
        }
        if self.array_length != d.array_length {
            xs.push(format!("array_length = {} : i64", self.array_length));
        }
        if !self.boundary_check {
            xs.push(String::from("boundary_check = false"));
        }
        out.push_str(&format!("<{}>", xs.join(", ")));
    }
}

impl TensorDesc {
    fn parse(p: &mut Cursor<'_, '_>) -> Result<Self, ParseError> {
        p.expect("<")?;
        let (shape, elem) = p.shape_and_elem()?;
        let (mut block, mut layout) = (BlockTensorDesc::default(), None);
        while p.eat(",") {
            let a = p.attr()?;
            if let Some(b) = BlockTensorDesc::of(a, p.ctx()) {
                block = b;
            } else if let Some(l) = DistributeLayout::of(a, p.ctx()) {
                layout = Some(l);
            } else {
                return p.err("expected `#xegpu.block_tdesc_attr` or a layout");
            }
        }
        p.expect(">")?;
        Ok(Self { shape, elem, slm: block.memory_space == MemorySpace::slm, array_length: block.array_length, boundary_check: block.boundary_check, layout })
    }

    fn print(&self, ctx: &Context, out: &mut String) {
        out.push_str(&format!("<{}", Printer::shape_and_elem(ctx, &self.shape, self.elem)));
        let memory_space = if self.slm { MemorySpace::slm } else { MemorySpace::global };
        let block = BlockTensorDesc { memory_space, array_length: self.array_length, boundary_check: self.boundary_check };
        if block != BlockTensorDesc::default() {
            out.push_str(&format!(", {}", Printer::attr_text(ctx, block.attr(ctx))));
        }
        if let Some(l) = &self.layout {
            out.push_str(&format!(", {}", Printer::attr_text(ctx, l.attr(ctx))));
        }
        out.push('>');
    }

    /// 元素位宽（`index` 为 64）
    pub fn elem_bits(&self, ctx: &Context) -> Option<u32> {
        Shaped::bit_width_of(self.elem, ctx)
    }

    /// 换成 `bits` 位整数元素
    pub fn with_int_elem(mut self, bits: u32, ctx: &Context) -> Self {
        self.elem = ctx.int(bits);
        self
    }
}
