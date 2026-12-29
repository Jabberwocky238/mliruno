use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{AttrTrait, Context, Ty};

use crate::{Cursor, ParseError, Printer, Shaped, mlir};
use crate::dialects::xegpu::{BlockTensorDesc, DistributeLayout, MemorySpace};

/// `!xegpu.tensor_desc<形状x元素, #xegpu.block_tdesc_attr<..>, 布局>`；编码全是缺省值时不写
#[mlir::ty("xegpu.tensor_desc")]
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
