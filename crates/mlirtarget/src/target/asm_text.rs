//! 汇编 `.s`：机器指令方言的 asm 形式

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use functable::{Executor, MultiThreadExecutor};
use mlirformat::dialects::func::FuncOp;

use super::{Module, Target};
use crate::object_builder::BATCH;
use crate::{TargetEmitter, TargetError};

/// 汇编 `.s`：`.text` 里按顺序放模块的函数（非 private 的带 `.globl`），函数体是各 op 的 `AsmPrint`；
/// 函数由 `exec` 并行打印，按顺序写出。只有声明的函数与模块里的其他 op 不出东西
pub struct AsmText<'i, 'a> {
    module: Module<'i, 'a>,
}

impl<'i, 'a> AsmText<'i, 'a> {
    pub fn new(module: Module<'i, 'a>) -> Self {
        Self { module }
    }
}

impl Target for AsmText<'_, '_> {
    fn emit(&self, out: &mut dyn TargetEmitter, exec: &MultiThreadExecutor) -> Result<(), TargetError> {
        let m = self.module;
        let funcs: Vec<_> = m.ops().into_iter().filter_map(|op| m.ssa.op(op).get::<FuncOp>()).filter(|f| !m.ssa.region(f.body).blocks().is_empty()).collect();
        out.write_all(b"\t.text\n")?;
        for funcs in funcs.chunks(exec.threads() * BATCH) {
            let mut texts: Vec<_> = funcs.iter().map(|_| None).collect();
            exec.scope(|s| {
                for (f, text) in funcs.iter().zip(&mut texts) {
                    s.execute(move || *text = Some(function(m, f)), None);
                }
            });
            for text in texts.into_iter().flatten() {
                out.write_all(text?.as_bytes())?;
            }
        }
        out.flush()?;
        Ok(())
    }
}

/// 一个函数的汇编（在任务里跑）：块标签顶格，指令缩进一个制表符
fn function(m: Module<'_, '_>, f: &FuncOp) -> Result<String, TargetError> {
    let body = m.dialects.print_asm(m.ctx, m.ssa, f.body).map_err(|e| TargetError::new(format!("@{}：{e}", f.sym_name)))?;
    let mut s = String::new();
    if f.sym_visibility.as_deref() != Some("private") {
        s.push_str(&format!("\t.globl {}\n", f.sym_name));
    }
    s.push_str(&format!("{}:\n", f.sym_name));
    for l in body.lines() {
        if l.ends_with(':') {
            s.push_str(l);
        } else {
            s.push('\t');
            s.push_str(l.trim_start());
        }
        s.push('\n');
    }
    Ok(s)
}
