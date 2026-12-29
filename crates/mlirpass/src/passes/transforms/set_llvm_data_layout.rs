//! `SetLlvmModuleDataLayout`（`set-llvm-module-datalayout`）：在 `builtin.module` 上设 `llvm.data_layout`（上游
//! `FuncToLLVM.cpp` 的 `SetLLVMModuleDataLayoutPass`），选项 `data-layout` 缺省为空串。
//!
//! 上游先用 LLVM 的 `DataLayout::parse` 校验字符串；这里只查每一段（`-` 分隔）的类别字母是 LLVM 认识的那些，
//! 不认识的报错。

use crate::consts::CtxBuild;
use alloc::string::String;

use functable::MultiThreadExecutor;
use mlircontext::{Attr, AttrData, Sym, OpId};
use mlirformat::dialects::builtin;
use mlircontext::StaticSingleAssignment;

use crate::{Pass, PassCx, PassError};

/// `set-llvm-module-datalayout`
#[derive(Default)]
pub struct SetLlvmModuleDataLayout {
    layout: String,
}

impl SetLlvmModuleDataLayout {
    pub fn new(layout: impl Into<String>) -> Self {
        Self { layout: layout.into() }
    }
}

/// LLVM 数据布局各段的开头（`LangRef` 的 Data Layout）
const SPEC_HEADS: &[&str] = &["e", "E", "m:", "p", "i", "f", "v", "a", "n", "S", "A", "P", "G", "F", "ni:", "s"];

impl Pass for SetLlvmModuleDataLayout {
    fn name(&self) -> &str {
        "set-llvm-module-datalayout"
    }

    fn run<'a>(&self, _cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, root: OpId, _exec: &MultiThreadExecutor) -> Result<(), PassError> {
        let ctx = _cx.ctx();
        if let Some(bad) = self.layout.split('-').filter(|_| !self.layout.is_empty()).find(|s| !SPEC_HEADS.iter().any(|h| s.starts_with(h))) {
            return Err(PassError::new(self.name(), alloc::format!("数据布局里不认识的一段：`{bad}`")).at(root));
        }
        let Some(mut m) = ssa.op(root).get::<builtin::ModuleOp>() else {
            return Err(PassError::new(self.name(), "只能跑在 builtin.module 上").at(root));
        };
        let value = Some(ctx.str_attr(&self.layout.clone()));
        match m.attrs.iter_mut().find(|a| &*a.name == "llvm.data_layout") {
            Some(a) => a.value = value,
            None => m.attrs.push((ctx.sym("llvm.data_layout"), value.unwrap_or(Attr::UNIT))),
        }
        ssa.op_mut(root).update(&m).map_err(|e| PassError::new(self.name(), alloc::format!("{e:?}")))?;
        Ok(())
    }
}
