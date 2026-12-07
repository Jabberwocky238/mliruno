//! `OneShotBufferize`：把张量语义的 op 改写成缓冲区（memref）上的 op（MLIR 的 `-one-shot-bufferize`，
//! `Bufferize.cpp` / `TensorCopyInsertion.cpp`）。
//!
//! - 每个 op 怎样缓冲化查 [`BufferizeTable`]；选项见 [`BufferizeOptions`]。
//! - `copy-before-write`：不分析，凡是写的张量操作数先拷贝（插 `bufferization.alloc_tensor copy(..)`）。
//! - 再按后序逐个缓冲化：操作数经 `to_buffer` 取缓冲区，张量结果经 `to_tensor` 包回；途中新建的张量 op 也排进工作表。
//! - 最后化掉 `to_buffer(to_tensor(x))`，删掉没人用的 `to_tensor`，检查有没有漏掉的 op。
//! - 暂缺：原地分析（不带 `copy-before-write` 时报错）、函数边界。

mod copies;

use alloc::collections::BTreeSet;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::OpId;
use mlirformat::dialects::bufferization;
use mlirformat::{Exec, SsaCfg};

use crate::behaviors::Change;
use crate::{BufferAnalysis, Behaviors, BufferizeOptions, BufferizeTable, Bufferizer, Pass, PassCx, PassError, Rewriter};
use copies::TensorCopies;

/// one-shot-bufferize
pub struct OneShotBufferize {
    options: BufferizeOptions,
    table: BufferizeTable,
    behaviors: Behaviors,
}

impl Default for OneShotBufferize {
    fn default() -> Self {
        Self::new(BufferizeOptions::default())
    }
}

impl OneShotBufferize {
    pub fn new(options: BufferizeOptions) -> Self {
        Self { options, table: BufferizeTable::upstream(), behaviors: Behaviors::upstream() }
    }

    /// 可缓冲化的表（外部扩展往里登记）
    pub fn table_mut(&mut self) -> &mut BufferizeTable {
        &mut self.table
    }
}

impl Pass for OneShotBufferize {
    fn name(&self) -> &str {
        "one-shot-bufferize"
    }

    fn anchor(&self) -> Option<&str> {
        Some("builtin.module")
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, _exec: &dyn Exec) -> Result<(), PassError> {
        let fail = |m: String| PassError::new(self.name(), m);
        if !self.options.copy_before_write {
            return Err(fail(String::from("原地分析尚未实现，只支持 copy-before-write")));
        }
        if self.options.function_boundaries {
            return Err(fail(String::from("函数边界尚未实现")));
        }
        Run { pass: self, cx, erased: BTreeSet::new() }.run(ssa, op).map_err(fail)
    }
}

/// 一次缓冲化
struct Run<'p, 'c> {
    pass: &'p OneShotBufferize,
    cx: PassCx<'c>,
    /// 删掉的 op（编号可能被新 op 复用：新建时移出）
    erased: BTreeSet<OpId>,
}

impl<'p, 'c> Run<'p, 'c> {
    fn analysis<'r, 'a>(&self, ssa: &'r SsaCfg<'a>) -> BufferAnalysis<'r, 'a>
    where
        'p: 'r,
    {
        BufferAnalysis::new(ssa, &self.pass.options, &self.pass.table)
    }

    /// 在 `ssa` 上做一步改写，记下删掉、新建的 op；返回新建的 op
    fn step<'a, R>(&mut self, ssa: &mut SsaCfg<'a>, f: impl FnOnce(&mut Bufferizer<'_, '_, 'a>) -> R) -> (R, Vec<OpId>) {
        let rw = Rewriter::new(ssa, self.cx.ctx(), self.cx.dialects(), &self.pass.behaviors);
        let mut b = Bufferizer::new(rw, &self.pass.options, &self.pass.table);
        let out = f(&mut b);
        let mut inserted = Vec::new();
        for c in b.into_rewriter().into_log() {
            match c {
                Change::Inserted(o) => {
                    self.erased.remove(&o);
                    inserted.push(o);
                }
                Change::Erased { ops, .. } => self.erased.extend(ops),
                Change::Modified(_) => {}
            }
        }
        (out, inserted)
    }

    fn run(&mut self, ssa: &mut SsaCfg<'_>, root: OpId) -> Result<(), String> {
        if self.pass.options.copy_before_write {
            self.insert_copies(ssa, root)?;
        }
        let mut to_buffer: Vec<OpId> = ssa.op(root).preorder().filter(|&o| ssa.op(o).is::<bufferization::ToBufferOp>()).collect();
        let mut work: Vec<OpId> = {
            let a = self.analysis(ssa);
            ssa.op(root).postorder().into_iter().filter(|&o| a.allowed(o) && a.tensor_semantics(o)).collect()
        };
        let mut i = 0;
        while i < work.len() {
            let o = work[i];
            i += 1;
            if self.erased.contains(&o) || !ssa.op(o).exists() {
                continue;
            }
            let name = String::from(ssa.op(o).name());
            let h = {
                let a = self.analysis(ssa);
                if !a.tensor_semantics(o) || !a.allowed(o) {
                    continue;
                }
                match self.pass.table.get(&name) {
                    Some(h) => h,
                    None => continue,
                }
            };
            let (r, inserted) = self.step(ssa, |b| h.bufferize(o, b));
            r.map_err(|m| if m.is_empty() { format!("'{name}' failed to bufferize op") } else { format!("{m}; failed to bufferize op") })?;
            let a = self.analysis(ssa);
            for n in inserted {
                if !ssa.op(n).exists() {
                    continue;
                }
                if ssa.op(n).is::<bufferization::ToBufferOp>() {
                    to_buffer.push(n);
                } else if !ssa.op(n).is::<bufferization::ToTensorOp>() && a.tensor_semantics(n) && a.allowed(n) {
                    work.push(n);
                }
            }
        }
        if self.erased.contains(&root) {
            return Ok(());
        }
        for o in to_buffer {
            if self.erased.contains(&o) || !ssa.op(o).is::<bufferization::ToBufferOp>() {
                continue;
            }
            self.step(ssa, |b| b.fold_to_buffer(o));
        }
        let dead: Vec<OpId> = ssa.op(root).postorder().into_iter().filter(|&o| ssa.op(o).is::<bufferization::ToTensorOp>()).collect();
        for o in dead {
            if ssa.op(o).exists() && !ssa.value(ssa.op(o).result(0)).has_uses() {
                self.step(ssa, |b| b.rw().erase(o));
            }
        }
        if self.pass.options.allow_unknown_ops {
            return Ok(());
        }
        let a = self.analysis(ssa);
        for &o in &work {
            if self.erased.contains(&o) || !ssa.op(o).exists() || !a.tensor_semantics(o) || !a.allowed(o) {
                continue;
            }
            if ssa.op(o).is::<bufferization::ToTensorOp>() || ssa.op(o).is::<bufferization::ToBufferOp>() {
                continue;
            }
            let unused = ssa.op(o).results().iter().all(|&v| !ssa.value(v).has_uses());
            if unused && self.pass.behaviors.speculation().pure(self.cx.ctx(), ssa, o) {
                continue;
            }
            return Err(format!("'{}' op was not bufferized", ssa.op(o).name()));
        }
        Ok(())
    }

    /// 先序遍历（不进入嵌套的模块），给登记过的 op 解决冲突
    fn insert_copies(&mut self, ssa: &mut SsaCfg<'_>, root: OpId) -> Result<(), String> {
        let ops: Vec<OpId> = ssa.op(root).preorder().filter(|&o| !ssa.op(o).ancestors().take_while(|&p| p != root).any(|p| p != o && ssa.op(p).name() == "builtin.module")).collect();
        for o in ops {
            if self.analysis(ssa).handler(o).is_none() {
                continue;
            }
            self.step(ssa, |b| TensorCopies::new(b).resolve(o)).0?;
        }
        Ok(())
    }
}
