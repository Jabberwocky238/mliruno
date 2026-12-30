//! `SymbolDce`：删掉没人引用、可以丢弃的符号（MLIR 的 `-symbol-dce`，`SymbolDCE.cpp`）。
//!
//! - 符号：`Table<dyn SymbolOp>` 里登记的 op（经 `Symbol` 取名字与可见性）；按名字找符号走 `SymbolTables` 的缓存。
//! - 可丢弃：所在符号表对外不可见（隐藏）或自己是 private，并且不是 public（MLIR 的 `canDiscardOnUseEmpty`）。
//! - 存活：符号表里不是符号的 op、不可丢弃的符号是根；从活的 op 出发，它（连同不属于嵌套符号表的内部 op）引用的
//!   符号都活。嵌套的符号表递归处理：所在表隐藏、它不是符号、或它是 private 时，它也隐藏。
//! - 最后删掉各符号表里没有存活的符号。

use alloc::vec::Vec;

use functable::Executor;
use mlircontext::{IdSet, OpId, Traits};
use mlircontext::StaticSingleAssignment;
use mlirformat::SymbolVisibility;

use crate::analysis::SymbolLiveness;
use crate::{Pass, PassCx, PassError};

/// 删掉没人引用的可丢弃符号
#[derive(Default)]
pub struct SymbolDce;

impl SymbolDce {
    pub fn new() -> Self {
        Self
    }
}

impl<E: Executor + Sync> Pass<E> for SymbolDce {
    fn name(&self) -> &str {
        "symbol-dce"
    }

    fn needs_symbol_table(&self) -> bool {
        true
    }

    fn run(&self, (_, cx): (&E, PassCx<'_>), ssa: &mut StaticSingleAssignment<'_>, op: OpId) -> Result<(), PassError> {
        let ctx = cx.ctx();
        if !ctx.has_trait(ssa.op(op).data(), Traits::SYMBOL_TABLE) {
            return Err(PassError::new(Pass::<E>::name(self), format!("{} 不是符号表，不能跑 symbol-dce", ssa.ctx().sym_str(ssa.op(op).data().name()))).at(op));
        }
        let mut dce = SymbolLiveness::new(ctx);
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

#[cfg(test)]
mod tests {
    use mlircontext::Context;
    use mlirformat::{dialect, Dialects};

    use super::*;
    use crate::PassManager;

    fn run(src: &str) -> alloc::string::String {
        let mut ds = Dialects::new();
        ds.add(dialect!(Builtin));
        ds.add(dialect!(Func));
        let mut ctx = Context::new();
        ds.declare(&mut ctx);
        let mut cfg = ds.parse((&crate::test_exec(), &ctx), src).unwrap();
        let mut ssa = StaticSingleAssignment::new(&mut cfg);
        PassManager::new().add(SymbolDce::new()).run((&crate::test_exec(), PassCx::new(&ctx, &ds, &crate::Behaviors::upstream(&ds))), &mut ssa).unwrap();
        ds.print((&crate::test_exec(), &ctx), &ssa, false)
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
