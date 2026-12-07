//! `SymbolDce`：删掉没人引用、可以丢弃的符号（MLIR 的 `-symbol-dce`，`SymbolDCE.cpp`）。
//!
//! - 符号：带 `sym_name` 的 op；可见性取 `sym_visibility`（`public` 缺省、`private`、`nested`）。
//! - 可丢弃：所在符号表对外不可见（隐藏）或自己是 private，并且不是 public（MLIR 的 `canDiscardOnUseEmpty`）。
//! - 存活：符号表里不是符号的 op、不可丢弃的符号是根；从活的 op 出发，它（连同不属于嵌套符号表的内部 op）引用的
//!   符号都活。嵌套的符号表递归处理：所在表隐藏、它不是符号、或它是 private 时，它也隐藏。
//! - 最后删掉各符号表里没有存活的符号。

use alloc::vec::Vec;

use mlircontext::{Attribute, Context, IdSet, OpId, Operation, Traits};
use mlirformat::{Exec, SsaCfg};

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
        if !ctx.has_trait(ssa.op(op), Traits::SYMBOL_TABLE) {
            return Err(PassError::new(self.name(), format!("{} 不是符号表，不能跑 symbol-dce", ssa.op(op).name())));
        }
        // 顶层的符号表对外不可见；自己是符号且在别的 op 里时看它是不是 private
        let hidden = match ssa.parent_op(op) {
            Some(_) if symbol_name(ssa.op(op)).is_some() => visibility(ssa.op(op)) == "private",
            _ => true,
        };
        let mut live = IdSet::default();
        liveness(ctx, ssa, op, hidden, &mut live);
        // 根和其中（任意深度）的符号表：各自第一个 region 里没有存活的符号都删掉
        let tables: Vec<OpId> = ssa.preorder(op).filter(|&o| ctx.has_trait(ssa.op(o), Traits::SYMBOL_TABLE)).collect();
        let mut dead = Vec::new();
        for t in tables {
            for &r in ssa.regions(t).iter().take(1) {
                for &b in ssa.blocks(r) {
                    dead.extend(ssa.block_ops(b).filter(|&o| symbol_name(ssa.op(o)).is_some() && !live.contains(&o)));
                }
            }
        }
        for o in dead {
            if ssa.contains(o) {
                ssa.erase(o);
            }
        }
        Ok(())
    }
}

/// `op` 的符号名（`sym_name`）
pub(super) fn symbol_name<'o>(op: &'o Operation<'_>) -> Option<&'o str> {
    match &op.prop("sym_name").or_else(|| op.attr("sym_name"))?.value {
        Some(Attribute::Str { lit, .. }) => Some(lit),
        _ => None,
    }
}

/// `op` 的可见性（缺省 `public`）
pub(super) fn visibility<'o>(op: &'o Operation<'_>) -> &'o str {
    match op.prop("sym_visibility").or_else(|| op.attr("sym_visibility")).and_then(|a| a.value.as_ref()) {
        Some(Attribute::Str { lit, .. }) => lit,
        _ => "public",
    }
}

/// 计算符号表 `table` 里存活的符号（MLIR `SymbolDCE::computeLiveness`）；`hidden`：表对外不可见
fn liveness(ctx: &Context, ssa: &SsaCfg<'_>, table: OpId, hidden: bool, live: &mut IdSet<OpId>) {
    let mut work: Vec<OpId> = Vec::new();
    for &r in ssa.regions(table).iter().take(1) {
        for &b in ssa.blocks(r) {
            for o in ssa.block_ops(b) {
                let op = ssa.op(o);
                if symbol_name(op).is_none() {
                    work.push(o);
                    continue;
                }
                let vis = visibility(op);
                let discardable = (hidden || vis == "private") && vis != "public";
                if !discardable && live.insert(o) {
                    work.push(o);
                }
            }
        }
    }
    while let Some(o) = work.pop() {
        let op = ssa.op(o);
        if ctx.has_trait(op, Traits::SYMBOL_TABLE) {
            let inner_hidden = hidden || symbol_name(op).is_none() || visibility(op) == "private";
            liveness(ctx, ssa, o, inner_hidden, live);
        } else {
            // 不是符号表：内部带 region 的 op 也要看（其中可能有嵌套的符号表）
            for &r in ssa.regions(o) {
                for &b in ssa.blocks(r) {
                    work.extend(ssa.block_ops(b).filter(|&x| !ssa.regions(x).is_empty()));
                }
            }
        }
        let Some(parent) = ssa.parent_op(o) else { continue };
        if !ctx.has_trait(ssa.op(parent), Traits::SYMBOL_TABLE) {
            continue;
        }
        let mut refs = Vec::new();
        symbol_uses(ctx, ssa, o, &mut refs);
        for path in refs {
            for s in resolve(ssa, parent, &path) {
                if live.insert(s) {
                    work.push(s);
                }
            }
        }
    }
}

/// `o` 及其内部（不进入嵌套符号表）的属性里引用的符号路径（MLIR `SymbolTable::getSymbolUses`）
fn symbol_uses(ctx: &Context, ssa: &SsaCfg<'_>, o: OpId, out: &mut Vec<Vec<alloc::string::String>>) {
    let op = ssa.op(o);
    if let Some(p) = op.props() {
        attr_refs(p, out);
    }
    for a in op.attrs() {
        if let Some(v) = &a.value {
            attr_refs(v, out);
        }
    }
    for &r in ssa.regions(o) {
        for &b in ssa.blocks(r) {
            for x in ssa.block_ops(b) {
                if ctx.has_trait(ssa.op(x), Traits::SYMBOL_TABLE) {
                    // 嵌套符号表本身的属性算，里面的不算
                    let xo = ssa.op(x);
                    if let Some(p) = xo.props() {
                        attr_refs(p, out);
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

/// 在符号表 `table` 里按路径 `@a::@b` 找符号：返回沿途找到的各个符号（找不到的那一段之后停止）
fn resolve(ssa: &SsaCfg<'_>, table: OpId, path: &[alloc::string::String]) -> Vec<OpId> {
    let mut out = Vec::new();
    let mut scope = table;
    for name in path {
        let mut found = None;
        if let Some(&r) = ssa.regions(scope).first() {
            for &b in ssa.blocks(r) {
                found = ssa.block_ops(b).find(|&o| symbol_name(ssa.op(o)) == Some(name.as_str()));
                if found.is_some() {
                    break;
                }
            }
        }
        let Some(s) = found else { break };
        out.push(s);
        scope = s;
    }
    out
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
