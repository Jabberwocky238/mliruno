//! `ConvertToLlvm`：把实现了「转到 llvm」接口的各方言一起转成 llvm 方言（对应 MLIR `-convert-to-llvm`）。
//!
//! MLIR 把各方言接口（`ConvertToLLVMPatternInterface`）登记的转换规则合成一次部分转换；这里按方言依次跑各自的
//! 转换（只取接口那一份：vector 不做预降级，memref / complex 用缺省选项）。只转一个方言时与 MLIR 相同。
//! 方言：`filter-dialects` 给出的（须是支持的方言），没给时取 IR 里出现的；`func` 排最前（先换函数签名，
//! 之后各方言的转换直接用换好的块参数）。

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;

use functable::Executor;
use mlircontext::OpId;
use mlircontext::StaticSingleAssignment;

use super::{ArithToLlvm, CfToLlvm, ComplexRange, ComplexToLlvm, FuncToLlvm, IndexToLlvm, LlvmTypes, MathToLlvm, MemRefToLlvm, NvvmToLlvm, UbToLlvm, VectorToLlvm, VectorToLlvmOptions};
use crate::{Pass, PassCx, PassError};

/// 支持的方言，按转换先后
const DIALECTS: [&str; 10] = ["func", "arith", "cf", "complex", "index", "math", "memref", "nvvm", "ub", "vector"];

/// 各方言一起转到 llvm
pub struct ConvertToLlvm {
    types: LlvmTypes,
    filter: Vec<String>,
    /// func 用 bare-ptr 调用约定（gpu-to-rocdl 的 `use-bare-ptr-memref-call-conv`）
    bare_ptr: bool,
}

impl ConvertToLlvm {
    /// 转 IR 里出现的全部支持的方言
    pub fn new(types: LlvmTypes) -> Self {
        Self { types, filter: Vec::new(), bare_ptr: false }
    }

    /// 只转这些方言（`filter-dialects`）；有不支持的方言时 `Err` 给出它
    pub fn filter_dialects(mut self, names: &[&str]) -> Result<Self, String> {
        if let Some(bad) = names.iter().find(|n| !DIALECTS.contains(n)) {
            return Err(alloc::format!("dialect does not implement ConvertToLLVMPatternInterface: {bad}"));
        }
        self.filter = names.iter().map(|&n| String::from(n)).collect();
        Ok(self)
    }

    /// func 用 bare-ptr 调用约定
    pub fn bare_ptr_call_conv(mut self, on: bool) -> Self {
        self.bare_ptr = on;
        self
    }

    /// 方言 `name` 的那份转换
    fn lowering<E: Executor + Sync>(&self, name: &str) -> Option<Box<dyn Pass<E>>> {
        let t = self.types;
        Some(match name {
            "func" => Box::new(FuncToLlvm::new(t).bare_ptr_call_conv(self.bare_ptr)),
            "arith" => Box::new(ArithToLlvm::new(t)),
            "cf" => Box::new(CfToLlvm::new(t)),
            "complex" => Box::new(ComplexToLlvm::new(t, ComplexRange::default())),
            "index" => Box::new(IndexToLlvm::new(t)),
            "math" => Box::new(MathToLlvm::new(t)),
            "memref" => Box::new(MemRefToLlvm::new(t)),
            "nvvm" => Box::new(NvvmToLlvm::new()),
            "ub" => Box::new(UbToLlvm::new(t)),
            "vector" => Box::new(VectorToLlvm::new(t, VectorToLlvmOptions::default()).conversion_only()),
            _ => return None,
        })
    }

    /// 要转的方言，按 [`DIALECTS`] 的先后
    fn dialects(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Vec<&'static str> {
        if !self.filter.is_empty() {
            return DIALECTS.iter().copied().filter(|d| self.filter.iter().any(|f| f == d)).collect();
        }
        let present: Vec<OpId> = ssa.op(op).preorder().collect();
        DIALECTS.iter().copied().filter(|d| present.iter().any(|&o| ssa.op(o).name().split_once('.').is_some_and(|(ns, _)| ns == *d))).collect()
    }
}

impl<E: Executor + Sync> Pass<E> for ConvertToLlvm {
    fn name(&self) -> &str {
        "convert-to-llvm"
    }

    /// func、memref、cf、vector 的转换要往模块里加声明
    fn needs_symbol_table(&self) -> bool {
        true
    }

    fn run(&self, (exec, cx): (&E, PassCx<'_>), ssa: &mut StaticSingleAssignment<'_>, op: OpId) -> Result<(), PassError> {
        for d in self.dialects(ssa, op) {
            if let Some(p) = self.lowering(d) {
                p.run((exec, cx), ssa, op)?;
            }
        }
        Ok(())
    }
}
