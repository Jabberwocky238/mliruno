//! `ConvertToEmitC`：按方言把 arith / func / memref 一起转到 emitc（MLIR 的 `-convert-to-emitc`）。
//!
//! 同上游：各方言的规则放进同一次部分转换（转不了的原样留着）；共用一个类型转换，选了 arith 时带上
//! `index` → `!emitc.size_t`。`filter-dialects` 限定只转哪些方言（空为全部）；`lower-to-cpp` 交给 func 的规则
//! （缺省真）。不补 `emitc.include`。

use alloc::string::String;
use alloc::vec::Vec;

use functable::Executor;
use mlircontext::StaticSingleAssignment;
use mlircontext::OpId;

use super::emitc_lower::EmitcTypes;
use super::{FuncToEmitC, Lowering, arith_to_emitc, memref_to_emitc};
use crate::{Pass, PassCx, PassError, RuleTable};

/// 有转到 emitc 规则的方言
const DIALECTS: [&str; 3] = ["arith", "func", "memref"];

/// 按方言转到 emitc
pub struct ConvertToEmitC {
    func: Option<FuncToEmitC>,
    lowering: Lowering,
}

impl Default for ConvertToEmitC {
    fn default() -> Self {
        Self::new(&[], None).unwrap_or_else(|_| unreachable!("没有过滤的方言"))
    }
}

impl ConvertToEmitC {
    /// 只转 `filter` 里的方言（空为全部）；`lower_to_cpp` 不给时 func 按真处理。方言没有转到 emitc 的规则时报错
    pub fn new(filter: &[String], lower_to_cpp: Option<bool>) -> Result<Self, String> {
        if let Some(d) = filter.iter().find(|d| !DIALECTS.contains(&d.as_str())) {
            return Err(alloc::format!("convert-to-emitc：方言 {d} 没有转到 emitc 的规则（可用：{}）", DIALECTS.join("、")));
        }
        let on = |d: &str| filter.is_empty() || filter.iter().any(|f| f == d);
        let types = EmitcTypes::new(on("arith"));
        let mut t = RuleTable::new();
        let mut sources: Vec<&'static str> = Vec::new();
        if on("arith") {
            arith_to_emitc::add_rules(&mut t);
            sources.push("arith");
        }
        if on("memref") {
            memref_to_emitc::add_rules(&mut t, types);
            sources.push("memref");
        }
        let sources: &'static [&'static str] = match sources[..] {
            ["arith", "memref"] => &["arith", "memref"],
            ["arith"] => &["arith"],
            ["memref"] => &["memref"],
            _ => &[],
        };
        let func = on("func").then(|| FuncToEmitC::new().lower_to_cpp(lower_to_cpp.unwrap_or(true)).types(types));
        Ok(Self { func, lowering: Lowering::partial(t, sources).target("emitc") })
    }
}

impl<E: Executor + Sync> Pass<E> for ConvertToEmitC {
    fn name(&self) -> &str {
        "convert-to-emitc"
    }

    fn needs_symbol_table(&self) -> bool {
        self.func.is_some()
    }

    fn run(&self, (exec, cx): (&E, PassCx<'_>), ssa: &mut StaticSingleAssignment<'_>, op: OpId) -> Result<(), PassError> {
        if let Some(f) = &self.func {
            f.run((exec, cx), ssa, op)?;
        }
        self.lowering.run((exec, cx), Pass::<E>::name(self), ssa, op)
    }
}
