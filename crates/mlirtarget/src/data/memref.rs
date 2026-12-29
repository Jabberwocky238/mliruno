//! `memref.global`：`memref<形状 x 元素>` 的全局缓冲区。
//!
//! - 没有初值：外部声明；`uninitialized`：全零；`dense<..>`：按元素编码。
//! - `constant` 放只读节；可写且全零的放 `.bss`（与 LLVM 一致：常量不进 `.bss`）。
//! - `"private"` 为局部符号，否则全局。
//! - 对齐：`alignment` 属性，否则元素大小；超过 16 字节的提到 16（LLVM `DataLayout::getPreferredAlign` 的规则）。

use alloc::format;
use alloc::string::ToString;

use mlircontext::{Attr, OpId, StaticSingleAssignment};
use mlirformat::dialects::memref::GlobalOp;
use mlirformat::{Printer, Shaped, Symbol};

use super::{Global, GlobalData, Init, elem_size, encode_dense};
use crate::{Layout, TargetError};

impl GlobalData for GlobalOp {
    fn global(&self, ssa: &StaticSingleAssignment<'_>, _: OpId, layout: &Layout) -> Result<Global, TargetError> {
        let ctx = ssa.ctx();
        let err = |why: &str| TargetError::new(format!("memref.global @{}：{why}", self.sym_name));
        let s = Shaped::memref(self.type_, ctx).ok_or_else(|| err("类型不是 memref"))?;
        let count = ctx.element_count(self.type_).ok_or_else(|| err("形状不是静态的"))? as u64;
        let elem = elem_size(ctx, s.elem, layout).ok_or_else(|| err(&format!("不支持的元素类型 {}", Printer::type_text(ctx, s.elem))))?;
        let size = count * elem;
        let align = match self.alignment {
            Some(a) => ctx.attr_data(a).as_i64().and_then(|v| u64::try_from(v).ok()).ok_or_else(|| err("坏的 alignment"))?,
            None if size > 16 => 16,
            None => elem,
        };
        let init = match self.initial_value {
            None => Init::External,
            Some(a) if a == Attr::UNIT => Init::Zero(size),
            Some(a) => {
                let bytes = encode_dense(ctx, a, layout).map_err(|e| err(&e.to_string()))?;
                if bytes.len() as u64 != size {
                    return Err(err(&format!("初值 {} 字节，类型 {size} 字节", bytes.len())));
                }
                Init::of_bytes(bytes, self.constant)
            }
        };
        Ok(Global::new(self.sym_name.as_str(), self.linkage(ctx), init, align).read_only(self.constant))
    }
}
