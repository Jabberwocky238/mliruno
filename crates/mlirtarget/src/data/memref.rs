//! `memref.global`：`memref<形状 x 元素>` 的全局缓冲区。
//!
//! - 没有初值：外部声明；`uninitialized`：全零；`dense<..>`：按元素编码。
//! - `constant` 放只读节；可写且全零的放 `.bss`（与 LLVM 一致：常量不进 `.bss`）。
//! - `"private"` 为局部符号，否则全局。
//! - 对齐：`alignment` 属性，否则元素大小；超过 16 字节的提到 16（LLVM `DataLayout::getPreferredAlign` 的规则）。

use alloc::format;
use alloc::string::String;

use mlircontext::{Attribute, Dim, OpId, ShapedKind, Type};
use mlirformat::SsaCfg;
use mlirformat::dialects::memref::GlobalOp;

use super::{Global, GlobalData, Init, elem_size, encode_dense};
use crate::{Binding, Layout, TargetError};

impl<'a> GlobalData<'a> for GlobalOp {
    fn global(&self, _: &SsaCfg<'a>, _: OpId, layout: &Layout) -> Result<Global, TargetError> {
        let err = |why: &str| TargetError::new(format!("memref.global @{}：{why}", self.sym_name));
        let Type::Shaped(s) = &self.type_ else { return Err(err("类型不是 memref")) };
        if s.kind != ShapedKind::MemRef {
            return Err(err("类型不是 memref"));
        }
        let mut count = 1u64;
        for d in s.shape.as_deref().unwrap_or(&[]) {
            let Dim::Static(n) = d else { return Err(err("形状不是静态的")) };
            count *= u64::try_from(*n).map_err(|_| err("负的维度"))?;
        }
        let elem = elem_size(&s.elem, layout).ok_or_else(|| err(&format!("不支持的元素类型 {}", s.elem)))?;
        let size = count * elem;
        let align = match &self.alignment {
            Some(Attribute::Int { lit, .. }) => lit.parse().map_err(|_| err("坏的 alignment"))?,
            Some(_) => return Err(err("坏的 alignment")),
            None if size > 16 => 16,
            None => elem,
        };
        let init = match &self.initial_value {
            None => Init::External,
            Some(Attribute::Unit) => Init::Zero(size),
            Some(a) => {
                let bytes = encode_dense(a, &s.elem, count, layout).map_err(|e| err(&e.to_string()))?;
                if !self.constant && bytes.iter().all(|&b| b == 0) {
                    Init::Zero(size)
                } else {
                    Init::Bytes { bytes, relocs: alloc::vec::Vec::new() }
                }
            }
        };
        Ok(Global {
            name: String::from(&*self.sym_name),
            binding: if self.sym_visibility.as_deref() == Some("private") { Binding::Local } else { Binding::Global },
            init,
            align,
            read_only: self.constant,
            section: None,
        })
    }
}
