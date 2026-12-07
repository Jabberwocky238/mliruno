//! `SymbolDce`：删掉没人引用、可以丢弃的符号（MLIR 的 `-symbol-dce`，`SymbolDCE.cpp`）。
//!
//! - 符号：`Table<dyn SymbolOp>` 里登记的 op（经 `Symbol` 取名字与可见性）；按名字找符号走 `SymbolTables` 的缓存。
//! - 可丢弃：所在符号表对外不可见（隐藏）或自己是 private，并且不是 public（MLIR 的 `canDiscardOnUseEmpty`）。
//! - 存活：符号表里不是符号的 op、不可丢弃的符号是根；从活的 op 出发，它（连同不属于嵌套符号表的内部 op）引用的
//!   符号都活。嵌套的符号表递归处理：所在表隐藏、它不是符号、或它是 private 时，它也隐藏。
//! - 最后删掉各符号表里没有存活的符号。

use alloc::vec::Vec;

use mlircontext::{Attribute, Context, IdSet, OpId, Traits};
use mlirformat::{Exec, SsaCfg, SymbolOp, SymbolTables, SymbolVisibility, Table};

use crate::{Pass, PassCx, PassError};

/// 删掉没人引用的可丢弃符号
#[derive(Default)]
pub struct SymbolDce;

impl SymbolDce {
    pub fn new() -> Self {
        Self
    }
}

impl Pass for SymbolDce {
    fn name(&self) -> &str {
        "symbol-dce"
    }

    fn needs_symbol_table(&self) -> bool {
        true
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, _exec: &dyn Exec) -> Result<(), PassError> {
        let ctx = cx.ctx();
        if !ctx.has_trait(ssa.op(op).data(), Traits::SYMBOL_TABLE) {
            return Err(PassError::new(self.name(), format!("{} 不是符号表，不能跑 symbol-dce", ssa.op(op).data().name())));
        }
        let mut dce = Dce { ctx, symbols: Table::symbols(), tables: SymbolTables::new() };
        // 顶层的符号表对外不可见；自己是符号且在别的 op 里时看它是不是 private
        let hidden = match ssa.op(op).parent_op() {
            Some(_) if dce.is_symbol(ssa, op) => dce.visibility(ssa, op) == SymbolVisibility::Private,
            _ => true,
        };
        let mut live = IdSet::default();
        dce.liveness(ssa, op, hidden, &mut live);
        // 根和其中（任意深度）的符号表：各自第一个 region 里没有存活的符号都删掉
        let tables: Vec<OpId> = ssa.op(op).preorder().filter(|&o| ctx.has_trait(ssa.op(o).data(), Traits::SYMBOL_TABLE)).collect();
        let mut dead = Vec::new();
        for t in tables {
            for &r in ssa.op(t).regions().iter().take(1) {
                for &b in ssa.region(r).blocks() {
                    dead.extend(ssa.block(b).ops().filter(|&o| dce.is_symbol(ssa, o) && !live.contains(&o)));
                }
            }
        }
        for o in dead {
            if ssa.op(o).exists() {
                ssa.op_mut(o).erase();
            }
        }
        Ok(())
    }
}

/// 一次 symbol-dce：带符号的 op 的表，以及按符号表 op 缓存的"名字 → 符号"
struct Dce<'c> {
    ctx: &'c Context,
    symbols: Table<dyn SymbolOp>,
    tables: SymbolTables,
}

impl Dce<'_> {
    /// `o` 是符号 op
    fn is_symbol(&self, ssa: &SsaCfg<'_>, o: OpId) -> bool {
        self.symbols.symbol_name(ssa.op(o)).is_some()
    }

    /// 符号 `o` 的可见性（不是符号时按 `public`）
    fn visibility(&self, ssa: &SsaCfg<'_>, o: OpId) -> SymbolVisibility {
        self.symbols.symbol_visibility(ssa.op(o)).unwrap_or_default()
    }

    /// 计算符号表 `table` 里存活的符号（MLIR `SymbolDCE::computeLiveness`）；`hidden`：表对外不可见
    fn liveness(&mut self, ssa: &SsaCfg<'_>, table: OpId, hidden: bool, live: &mut IdSet<OpId>) {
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
    fn resolve(&mut self, ssa: &SsaCfg<'_>, table: OpId, path: &[alloc::string::String]) -> Vec<OpId> {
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
fn symbol_uses(ctx: &Context, ssa: &SsaCfg<'_>, o: OpId, out: &mut Vec<Vec<alloc::string::String>>) {
    let op = ssa.op(o).data();
    for p in op.props() {
        if let Some(v) = &p.value {
            attr_refs(v, out);
        }
    }
    for a in op.attrs() {
        if let Some(v) = &a.value {
            attr_refs(v, out);
        }
    }
    for &r in ssa.op(o).regions() {
        for &b in ssa.region(r).blocks() {
            for x in ssa.block(b).ops() {
                if ctx.has_trait(ssa.op(x).data(), Traits::SYMBOL_TABLE) {
                    // 嵌套符号表本身的属性算，里面的不算
                    let xo = ssa.op(x).data();
                    for p in xo.props() {
                        if let Some(v) = &p.value {
                            attr_refs(v, out);
                        }
                    }
                    for a in xo.attrs() {
                        if let Some(v) = &a.value {
                            attr_refs(v, out);
                        }
                    }
                } else {
                    symbol_uses(ctx, ssa, x, out);
                }
            }
        }
    }
}

/// 属性（递归进数组、字典、方言属性的参数）里的符号引用
pub(super) fn attr_refs(a: &Attribute<'_>, out: &mut Vec<Vec<alloc::string::String>>) {
    match a {
        Attribute::SymbolRef(path) => out.push(path.iter().map(|s| alloc::string::String::from(&**s)).collect()),
        Attribute::Array(xs) => xs.iter().for_each(|x| attr_refs(x, out)),
        Attribute::Dict(xs) => xs.iter().filter_map(|n| n.value.as_ref()).for_each(|x| attr_refs(x, out)),
        Attribute::Extended { ext, .. } => ext.params.iter().for_each(|x| attr_refs(x, out)),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use mlircontext::Context;
    use mlirformat::{dialect, Dialects};
    use moremath::ThreadSingle;

    use super::*;
    use crate::PassManager;

    fn run(src: &str) -> alloc::string::String {
        let mut ds = Dialects::new();
        ds.add(dialect!(Builtin));
        ds.add(dialect!(Func));
        let mut ctx = Context::new();
        ds.declare_traits(&mut ctx);
        let mut ssa = ds.parse(&ctx, src, &ThreadSingle).unwrap();
        PassManager::new().add(SymbolDce::new()).run(PassCx::new(&ctx, &ds), &mut ssa, &ThreadSingle).unwrap();
        ds.print(&ctx, &ssa, false, &ThreadSingle)
    }

    /// 与 `mlir-opt --symbol-dce` 的输出一致：private / nested 且没人引用的删掉；没名字的 module 不是符号；
    /// public 的不删；经 `@m::@h` 引用的沿途符号都活
    #[test]
    fn matches_mlir_opt() {
        let src = r#"module {
  func.func private @dead() { return }
  func.func private @used() { return }
  func.func @pub() { call @used() : () -> () 
 return }
  func.func nested @nest() { return }
  module {
    func.func private @inner_dead() { return }
  }
  module @m {
    func.func nested @h() { return }
    func.func @hp() { return }
  }
  module @m2 attributes {sym_visibility = "private"} {
    func.func @x() { return }
  }
  func.func private @ref_nested() attributes {r = @m::@h} { return }
  func.func @user() attributes {ref = @ref_nested} { return }
}
"#;
        let want = r#"module {
  func.func private @used() {
    return
  }
  func.func @pub() {
    call @used() : () -> ()
    return
  }
  module {
  }
  module @m {
    func.func nested @h() {
      return
    }
    func.func @hp() {
      return
    }
  }
  func.func private @ref_nested() attributes {r = @m::@h} {
    return
  }
  func.func @user() attributes {ref = @ref_nested} {
    return
  }
}
"#;
        assert_eq!(run(src), want);
    }
}
