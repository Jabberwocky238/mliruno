//! [`SymbolTables`]：一次运行里按符号表 op 缓存的多张 [`SymbolTable`]（同 MLIR 的 `SymbolTableCollection`）

use alloc::collections::BTreeMap;

use mlircontext::{Context, OpId, Traits};

use super::SsaCfg;
use super::symbol_table::{SymbolOp, SymbolTable};
use crate::Table;

/// 按符号表 op 缓存的符号表：每张第一次用到时建，之后复用
#[derive(Debug, Clone, Default)]
pub struct SymbolTables {
    tables: BTreeMap<OpId, SymbolTable>,
}

impl SymbolTables {
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// 符号表 op `op` 的表（没有就建）；`op` 不是"一个 region、一个块"时为 `None`
    pub fn get(&mut self, symbols: &Table<dyn SymbolOp>, ssa: &SsaCfg<'_>, op: OpId) -> Option<&mut SymbolTable> {
        if !self.tables.contains_key(&op) {
            let t = SymbolTable::new(symbols, ssa.op_ref(op))?;
            self.tables.insert(op, t);
        }
        self.tables.get_mut(&op)
    }

    /// 离 `op` 最近的符号表 op：`op` 自己或往外第一个带 `SymbolTable` trait 的 op
    pub fn nearest(ctx: &Context, ssa: &SsaCfg<'_>, op: OpId) -> Option<OpId> {
        let o = ssa.op_ref(op);
        core::iter::once(op).chain(o.ancestors()).find(|&a| ctx.has_trait(ssa.op_ref(a).data(), Traits::SYMBOL_TABLE))
    }

    /// 在离 `from` 最近的符号表里找 `name`
    pub fn lookup_near(&mut self, ctx: &Context, symbols: &Table<dyn SymbolOp>, ssa: &SsaCfg<'_>, from: OpId, name: &str) -> Option<OpId> {
        let t = Self::nearest(ctx, ssa, from)?;
        self.get(symbols, ssa, t)?.lookup(name)
    }

    /// 符号表 op 被删或整体改了：丢掉它的缓存
    #[inline]
    pub fn invalidate(&mut self, op: OpId) {
        self.tables.remove(&op);
    }
}

#[cfg(test)]
mod tests {
    use mlircontext::Context;

    use super::SymbolTables;
    use crate::dialects::{arith, builtin, func};
    use crate::{Dialect, Dialects, SymbolOp, Table};

    #[test]
    fn nearest_table_from_inside() {
        let mut b = builtin::BuiltinDialect::default();
        b.register_op::<builtin::ModuleOp>();
        let mut f = func::FuncDialect::default();
        f.register_op::<func::FuncOp>();
        f.register_op::<func::Return>();
        let mut a = arith::ArithDialect::default();
        a.register_op::<arith::AddI>();
        let mut ds = Dialects::new();
        ds.add(b);
        ds.add(f);
        ds.add(a);
        let mut ctx = Context::new();
        ds.declare_traits(&mut ctx);
        let src = "module {\n  module @inner {\n    func.func @h(%arg0: i32) -> i32 {\n      %0 = arith.addi %arg0, %arg0 : i32\n      return %0 : i32\n    }\n  }\n  func.func @g() {\n    return\n  }\n}\n";
        let ssa = ds.parse(&ctx, src, &moremath::ThreadSingle).unwrap();
        let symbols: Table<dyn SymbolOp> = Table::symbols();
        let add = ssa.all_ops().find(|&o| ssa.op_ref(o).is::<arith::AddI>()).unwrap();
        let inner = SymbolTables::nearest(&ctx, &ssa, add).unwrap();
        assert_eq!(symbols.symbol_name(ssa.op_ref(inner)).as_deref(), Some("inner"));
        let mut ts = SymbolTables::new();
        // 内层表里有 @h 没有 @g；外层反之
        assert!(ts.lookup_near(&ctx, &symbols, &ssa, add, "h").is_some());
        assert!(ts.lookup_near(&ctx, &symbols, &ssa, add, "g").is_none());
        let outer = SymbolTables::nearest(&ctx, &ssa, ssa.op_ref(inner).parent_op().unwrap()).unwrap();
        assert!(ts.get(&symbols, &ssa, outer).unwrap().lookup("g").is_some());
    }
}
