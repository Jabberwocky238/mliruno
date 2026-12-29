use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{AttrTrait, Context, Ty};

use crate::{Cursor, ParseError, Printer, Shaped, mlir};
use crate::dialects::xegpu::{BlockTensorDesc, DistributeLayout, MemorySpace};

/// `!xegpu.tensor_desc<形状x元素, #xegpu.block_tdesc_attr<..>, 布局>`；编码全是缺省值时不写
#[mlir::ty(
    "xegpu.tensor_desc",
    format = "`<` shape($shape, $elem) oilist(`,` block_tdesc($slm, $array_length, $boundary_check) | `,` $layout) `>`"
)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TensorDesc {
    /// 各维；动态维为 [`Shaped::DYNAMIC`]
    pub shape: Vec<i64>,
    pub elem: Ty,
    /// `memory_space = slm`（缺省 `global`）
    #[param(default)]
    pub slm: bool,
    /// `array_length`（缺省 1）
    #[param(default = 1)]
    pub array_length: i64,
    /// `boundary_check`（缺省 `true`）
    #[param(default = true)]
    pub boundary_check: bool,
    pub layout: Option<DistributeLayout>,
}

/// 指令 `block_tdesc`：编码 [`BlockTensorDesc`] 的各项
impl Cursor<'_, '_> {
    pub(crate) fn block_tdesc(&mut self) -> Result<(bool, i64, bool), ParseError> {
        let a = self.attr()?;
        let Some(b) = BlockTensorDesc::of(a, self.ctx()) else { return self.err("expected `#xegpu.block_tdesc_attr`") };
        Ok((b.memory_space == MemorySpace::slm, b.array_length, b.boundary_check))
    }
}

impl Printer<'_> {
    pub(crate) fn block_tdesc(ctx: &Context, slm: &bool, array_length: &i64, boundary_check: &bool) -> String {
        let memory_space = if *slm { MemorySpace::slm } else { MemorySpace::global };
        Printer::attr_text(ctx, BlockTensorDesc { memory_space, array_length: *array_length, boundary_check: *boundary_check }.attr(ctx))
    }
}

impl TensorDesc {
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
