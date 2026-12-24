//! `TosaToMLProgram`：tosa 的有状态 op → ml_program（MLIR 的 `-tosa-to-mlprogram`，
//! `Conversion/TosaToMLProgram/TosaToMLProgram.cpp`）。
//!
//! - `tosa.variable` → `ml_program.global private mutable`（初值照搬）；
//! - `tosa.variable_read` → `ml_program.global_load`；
//! - `tosa.variable_write` → `ml_program.global_store`。
//!
//! 部分转换：其余 tosa op 原样留着。

use alloc::string::String;
use alloc::vec;

use functable::MultiThreadExecutor;
use mlircontext::{Attribute, OpId, Str};
use mlirformat::dialects::{ml_program, tosa};
use mlirformat::SsaCfg;

use super::Lowering;
use crate::{Pass, PassCx, PassError, Rewriter, Rule, RuleTable};

/// tosa 变量 → ml_program 全局量
pub struct TosaToMLProgram {
    lowering: Lowering,
}

impl Default for TosaToMLProgram {
    fn default() -> Self {
        Self::new()
    }
}

impl TosaToMLProgram {
    pub fn new() -> Self {
        let mut rules = RuleTable::new();
        rules.add(VariableToGlobal).add(VariableWriteToStore).add(VariableReadToLoad);
        Self { lowering: Lowering::partial(rules, &["tosa"]) }
    }
}

impl Pass for TosaToMLProgram {
    fn name(&self) -> &str {
        "tosa-to-mlprogram"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        self.lowering.run(self.name(), cx, ssa, op, exec)
    }
}

/// 符号名属性（`"name"` 或 `@name`）里的名字
fn symbol_name(a: &Attribute<'_>) -> Option<String> {
    match a {
        Attribute::Str { lit, .. } => Some(String::from(&**lit)),
        Attribute::SymbolRef(path) => path.last().map(|s| String::from(&**s)),
        _ => None,
    }
}

fn symbol_ref(name: String) -> Attribute<'static> {
    Attribute::SymbolRef(vec![Str::from(name)])
}

struct VariableToGlobal;

impl<'a> Rule<'a> for VariableToGlobal {
    type Root = tosa::VariableOp;

    fn rewrite(&self, v: &tosa::VariableOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let (Some(sym_name), Some(type_)) = (symbol_name(&v.sym_name), v.variable_type()) else { return false };
        let g = ml_program::GlobalOp { sym_name, type_, is_mutable: true, value: v.initial_value.clone(), sym_visibility: Some(String::from("private")), ..Default::default() };
        // 没有结果：建新的、删旧的
        rw.create(&g, op);
        rw.erase(op);
        true
    }
}

struct VariableWriteToStore;

impl<'a> Rule<'a> for VariableWriteToStore {
    type Root = tosa::VariableWriteOp;

    fn rewrite(&self, w: &tosa::VariableWriteOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(name) = symbol_name(&w.name) else { return false };
        rw.create(&ml_program::GlobalStoreOp { global: symbol_ref(name), value: w.input1, ..Default::default() }, op);
        rw.erase(op);
        true
    }
}

struct VariableReadToLoad;

impl<'a> Rule<'a> for VariableReadToLoad {
    type Root = tosa::VariableReadOp;

    fn rewrite(&self, r: &tosa::VariableReadOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(name) = symbol_name(&r.name) else { return false };
        let result = r.output1;
        rw.replace_with(op, &ml_program::GlobalLoadOp { global: symbol_ref(name), result, ..Default::default() })
    }
}
