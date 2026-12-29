//! 符号：谁引用了谁、哪些符号活着。
//! - [`attr_refs`] / [`own_refs`] / [`refs_in`]：属性、op、op 连同内部里的符号引用；
//! - [`SymbolLiveness`]：符号表里存活的符号（MLIR `SymbolDCE::computeLiveness`）。

use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, Context, IdSet, OpId, Traits};
use mlircontext::StaticSingleAssignment;
use mlirformat::{SymbolOp, SymbolTables, SymbolVisibility, Table};

/// 符号活性：带符号的 op 的表，以及按符号表 op 缓存的"名字 → 符号"
pub(crate) struct SymbolLiveness<'c> {
    ctx: &'c Context,
    symbols: Table<dyn SymbolOp>,
    tables: SymbolTables,
}

impl<'c> SymbolLiveness<'c> {
    pub(crate) fn new(ctx: &'c Context) -> Self {
        Self { ctx, symbols: Table::symbols(), tables: SymbolTables::new() }
    }

    /// `o` 是符号 op
    pub(crate) fn is_symbol(&self, ssa: &StaticSingleAssignment<'_>, o: OpId) -> bool {
        self.symbols.symbol_name(ssa.op(o)).is_some()
    }

    /// 符号 `o` 的可见性（不是符号时按 `public`）
    pub(crate) fn visibility(&self, ssa: &StaticSingleAssignment<'_>, o: OpId) -> SymbolVisibility {
        self.symbols.symbol_visibility(ssa.op(o)).unwrap_or_default()
    }

    /// 计算符号表 `table` 里存活的符号（MLIR `SymbolDCE::computeLiveness`）；`hidden`：表对外不可见
    pub(crate) fn liveness(&mut self, ssa: &StaticSingleAssignment<'_>, table: OpId, hidden: bool, live: &mut IdSet<OpId>) {
        let mut work: Vec<OpId> = Vec::new();
        for &r in ssa.op(table).regions().iter().take(1) {
            for &b in ssa.region(r).blocks() {
                for o in ssa.block(b).ops() {
                    if !self.is_symbol(ssa, o) {
                        work.push(o);
                        continue;
                    }
                    let vis = self.visibility(ssa, o);
                    let discardable = (hidden || vis == SymbolVisibility::Private) && vis != SymbolVisibility::Public;
                    if !discardable && live.insert(o) {
                        work.push(o);
                    }
                }
            }
        }
        while let Some(o) = work.pop() {
            if self.ctx.has_trait(ssa.op(o).data(), Traits::SYMBOL_TABLE) {
                let inner_hidden = hidden || !self.is_symbol(ssa, o) || self.visibility(ssa, o) == SymbolVisibility::Private;
                self.liveness(ssa, o, inner_hidden, live);
            } else {
                // 不是符号表：内部带 region 的 op 也要看（其中可能有嵌套的符号表）
                for &r in ssa.op(o).regions() {
                    for &b in ssa.region(r).blocks() {
                        work.extend(ssa.block(b).ops().filter(|&x| !ssa.op(x).regions().is_empty()));
                    }
                }
            }
            let Some(parent) = ssa.op(o).parent_op() else { continue };
            if !self.ctx.has_trait(ssa.op(parent).data(), Traits::SYMBOL_TABLE) {
                continue;
            }
            let mut refs = Vec::new();
            symbol_uses(self.ctx, ssa, o, &mut refs);
            for path in refs {
                for s in self.resolve(ssa, parent, &path) {
                    if live.insert(s) {
                        work.push(s);
                    }
                }
            }
        }
    }

    /// 在符号表 `table` 里按路径 `@a::@b` 找符号：返回沿途找到的各个符号（找不到的那一段之后停止）
    fn resolve(&mut self, ssa: &StaticSingleAssignment<'_>, table: OpId, path: &[String]) -> Vec<OpId> {
        let mut out = Vec::new();
        let mut scope = table;
        for name in path {
            let Some(s) = self.tables.get(&self.symbols, ssa, scope).and_then(|t| t.lookup(name)) else { break };
            out.push(s);
            scope = s;
        }
        out
    }
}

/// `o` 及其内部（不进入嵌套符号表）的属性里引用的符号路径（MLIR `SymbolTable::getSymbolUses`）
fn symbol_uses(ctx: &Context, ssa: &StaticSingleAssignment<'_>, o: OpId, out: &mut Vec<Vec<String>>) {
    let mut walk = ssa.op(o).preorder();
    while let Some(x) = walk.next() {
        let op = ssa.op(x).data();
        for (_, v) in op.prop_list(ssa.ctx()).chain(op.attr_list(ssa.ctx())) {
            attr_refs(ctx, v, out);
        }
        // 嵌套符号表本身的属性算，里面的不算
        if x != o && ctx.has_trait(op, Traits::SYMBOL_TABLE) {
            walk.skip_regions();
        }
    }
}

/// 属性（递归进数组、字典、方言属性的参数）里的符号引用
pub(crate) fn attr_refs(ctx: &Context, a: Attr, out: &mut Vec<Vec<String>>) {
    match ctx.attr_data(a) {
        AttrData::SymbolRef(path) => out.push(path.iter().map(|s| String::from(ctx.sym_str(*s))).collect()),
        AttrData::Array(xs) => xs.iter().for_each(|x| attr_refs(ctx, *x, out)),
        AttrData::Dict(xs) => xs.iter().filter_map(|n| n.1.as_ref()).for_each(|x| attr_refs(ctx, x, out)),
        AttrData::Extended { ext, .. } => ext.params.iter().for_each(|x| attr_refs(ctx, x, out)),
        _ => {}
    }
}

/// `o` 自己（不含内部 op）的属性里的符号引用
pub(crate) fn own_refs(ssa: &StaticSingleAssignment<'_>, o: OpId) -> Vec<Vec<String>> {
    let ctx = ssa.ctx();
    let op = ssa.op(o).data();
    let mut out = Vec::new();
    for (_, v) in op.prop_list(ssa.ctx()) {
        attr_refs(ctx, v, &mut out);
    }
    for (_, v) in op.attr_list(ssa.ctx()) {
        attr_refs(ctx, v, &mut out);
    }
    out
}

/// `o` 及其内部的 op 的属性里的符号引用
pub(crate) fn refs_in(ssa: &StaticSingleAssignment<'_>, o: OpId) -> Vec<Vec<String>> {
    ssa.op(o).preorder().flat_map(|x| own_refs(ssa, x)).collect()
}
