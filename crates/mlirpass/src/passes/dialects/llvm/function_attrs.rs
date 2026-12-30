//! `FunctionAttrs`（`llvm-function-attrs`）：推出模块里定义的函数哪些指针参数不被捕获，标上 `llvm.nocapture`（LLVM
//! `FunctionAttrs` 的 `addArgumentAttrs` 的常用部分；mliruno 专有）。
//!
//! 参数不被捕获：调用结束后函数不再留着这个地址（没存进内存、没返回、没转成整数……），调用方传进去的栈对象在调用之后
//! 仍只经调用方自己的地址访问。判断：参数（及由它 `getelementptr` 派生的地址）的每处用处都是
//! - 读 / 写的地址（写入的值是它就算捕获）、`icmp` 的操作数；
//! - `memcpy` / `memmove` / `memset` / `lifetime` 这几个内建函数的指针操作数；
//! - 直接调用的实参，且被调函数对应的参数也不被捕获（已有 `llvm.nocapture`，或本轮之前推出的）。
//!
//! 别的用处（块参数、`select`、`ptrtoint`、返回、存进内存、间接调用、调用外部函数……）都算捕获。从全不捕获未知出发
//! 反复推到不变（被调的先推出来，调用方下一轮接上；互相递归的保守算捕获）。别名层（`crate::analysis`）据此判断：只传给
//! 不捕获参数的 `alloca`，别的调用改不到它。

use mlircontext::TypeTrait;
use crate::consts::Signature;
use alloc::string::String;
use alloc::vec::Vec;
use std::collections::HashMap;

use functable::MultiThreadExecutor;
use mlircontext::{Attr, AttrData, Sym, OpId, Traits, ValueId, Context};
use mlirformat::dialects::llvm;
use mlircontext::StaticSingleAssignment;

use crate::analysis::{symbol_ref_name, ParamCapture};
use crate::{Pass, PassCx, PassError};

/// 参数属性名
const NOCAPTURE: &str = "llvm.nocapture";

/// llvm-function-attrs
#[derive(Default)]
pub struct FunctionAttrs;

impl FunctionAttrs {
    pub fn new() -> Self {
        Self
    }
}

/// 第 `i` 个参数已有属性 `name`
fn has_arg_attr(ctx: &Context, attrs: &Option<Attr>, i: usize, name: &str) -> bool {
    let Some(AttrData::Array(all)) = attrs.map(|x| ctx.attr_data(x)) else { return false };
    let Some(AttrData::Dict(d)) = all.get(i).map(|x| ctx.attr_data(*x)) else { return false };
    d.iter().any(|n| ctx.sym_str(n.0) == name)
}

/// 函数 `f` 的各参数是否已知不被捕获
fn nocapture_of(ctx: &Context, f: &llvm::LLVMFuncOp, n: usize) -> Vec<bool> {
    (0..n).map(|i| has_arg_attr(ctx, &f.arg_attrs, i, NOCAPTURE)).collect()
}

/// 参数属性字典 `old` 加上不捕获
fn with_nocapture(ctx: &Context, old: &[(Sym, Attr)]) -> Attr {
    ctx.attr(AttrData::Dict(old.iter().copied().chain([(ctx.sym(NOCAPTURE), Attr::UNIT)]).collect()))
}

impl Pass for FunctionAttrs {
    fn name(&self) -> &str {
        "llvm-function-attrs"
    }

    fn needs_symbol_table(&self) -> bool {
        true
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, _exec: &MultiThreadExecutor) -> Result<(), PassError> {
        let ctx = cx.ctx();
        let Some(&r) = ssa.op(op).regions().first() else { return Ok(()) };
        let Some(&top) = ssa.region(r).blocks().first() else { return Ok(()) };
        // （函数 op，名字，参数，有没有函数体）
        let mut funcs: Vec<(OpId, String, Vec<ValueId>)> = Vec::new();
        let mut known: HashMap<String, Vec<bool>> = HashMap::new();
        for o in ssa.block(top).ops().collect::<Vec<_>>() {
            let Some(f) = ssa.op(o).get::<llvm::LLVMFuncOp>() else { continue };
            let Some(name) = symbol_ref_name(ctx, f.sym_name) else { continue };
            let body = ssa.op(o).regions().first().and_then(|&fr| ssa.region(fr).blocks().first().copied());
            let args: Vec<ValueId> = body.map_or_else(Vec::new, |b| ssa.block(b).args().to_vec());
            let n = match ctx.attr_data(f.function_type) {
                AttrData::Type(t) => mlirformat::dialects::llvm::LlvmFunc::of(*t, ctx).map(|f| f.inputs.len()).or_else(|| Signature::of(ctx, *t).map(|f| f.inputs.len())).unwrap_or(args.len()),
                _ => args.len(),
            };
            known.insert(name.clone(), nocapture_of(ctx, &f, n));
            if body.is_some() && !ctx.has_trait(ssa.op(o).data(), Traits::IS_ISOLATED_FROM_ABOVE) {
                continue;
            }
            if body.is_some() {
                funcs.push((o, name, args));
            }
        }
        let ParamCapture { known, proven: changed_any } = ParamCapture::solve(ssa, &funcs, known);
        // 调用点也标上（按函数并行跑的 pass 把函数单独借出来，看不到别的函数的声明）：直接调用里传给不捕获参数的实参
        let all_funcs: Vec<OpId> = ssa.block(top).ops().filter(|&o| ssa.op(o).is::<llvm::LLVMFuncOp>()).collect();
        for f in all_funcs {
            let calls: Vec<OpId> = ssa.op(f).preorder().filter(|&c| ssa.op(c).is::<llvm::CallOp>()).collect();
            for c in calls {
                let Some(callee) = llvm::CallOp::callee_of(ssa, c).and_then(|a| symbol_ref_name(ctx, a)) else { continue };
                let Some(flags) = known.get(&callee) else { continue };
                let n = llvm::CallOp::callee_operands_of(ssa, c).map_or(0, <[_]>::len);
                if !flags.iter().take(n).any(|&b| b) {
                    continue;
                }
                let Some(mut call) = ssa.op(c).get::<llvm::CallOp>() else { continue };
                let mut all: Vec<Attr> = match call.arg_attrs.take().map(|x| ctx.attr_data(x)) {
                    Some(AttrData::Array(a)) => a.to_vec(),
                    _ => Vec::new(),
                };
                while all.len() < n {
                    all.push(ctx.attr(AttrData::Dict(Default::default())));
                }
                let mut changed = false;
                for (i, d) in all.iter_mut().enumerate().take(n) {
                    if flags.get(i).copied().unwrap_or(false)
                        && let AttrData::Dict(old) = ctx.attr_data(*d)
                        && !old.iter().any(|x| ctx.sym_str(x.0) == NOCAPTURE)
                    {
                        *d = with_nocapture(ctx, old);
                        changed = true;
                    }
                }
                call.arg_attrs = Some(ctx.attr(AttrData::Array(all.into())));
                if changed {
                    let _ = ssa.op_mut(c).update(&call);
                }
            }
        }
        // 写回参数属性
        for (o, i) in changed_any {
            let Some(mut f) = ssa.op(o).get::<llvm::LLVMFuncOp>() else { continue };
            let n = ssa.op(o).regions().first().and_then(|&fr| ssa.region(fr).blocks().first().copied()).map_or(0, |b| ssa.block(b).args().len());
            let mut all: Vec<Attr> = match f.arg_attrs.take().map(|x| ctx.attr_data(x)) {
                Some(AttrData::Array(a)) => a.to_vec(),
                _ => Vec::new(),
            };
            while all.len() < n {
                all.push(ctx.attr(AttrData::Dict(Default::default())));
            }
            if let Some(d) = all.get_mut(i)
                && let AttrData::Dict(old) = ctx.attr_data(*d)
                && !old.iter().any(|x| ctx.sym_str(x.0) == NOCAPTURE)
            {
                *d = with_nocapture(ctx, old);
            }
            f.arg_attrs = Some(ctx.attr(AttrData::Array(all.into())));
            let _ = ssa.op_mut(o).update(&f);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use mlircontext::Context;
    use mlirformat::dialects::{builtin, llvm};
    use mlirformat::Dialects;

    use super::*;
    use crate::PassManager;

    fn run(src: &str) -> String {
        let mut ds = Dialects::new();
        ds.add(builtin::BuiltinDialect::all());
        ds.add(llvm::LlvmDialect::all());
        let mut ctx = Context::new();
        ds.declare(&mut ctx);
        let mut cfg = ds.parse(&ctx, src, &crate::test_exec()).unwrap();
        let mut ssa = StaticSingleAssignment::new(&mut cfg);
        PassManager::new().add(FunctionAttrs::new()).run(PassCx::new(&ctx, &ds), &mut ssa, &crate::test_exec()).unwrap();
        ds.print(&ctx, &ssa, false, &crate::test_exec())
    }

    /// 只读写经参数的地址：不捕获；把参数存进内存：捕获；调用不捕获的函数：也不捕获（下一轮接上）
    #[test]
    fn infers_nocapture() {
        let got = run(r#"llvm.func internal @g(%p: !llvm.ptr) {
  %c1 = llvm.mlir.constant(1 : i64) : i64
  %q = llvm.getelementptr %p[8] : (!llvm.ptr) -> !llvm.ptr, i8
  %x = llvm.load %q : !llvm.ptr -> i64
  %y = llvm.add %x, %c1 : i64
  llvm.store %y, %q : i64, !llvm.ptr
  llvm.return
}
llvm.func internal @h(%p: !llvm.ptr, %out: !llvm.ptr) {
  llvm.store %p, %out : !llvm.ptr, !llvm.ptr
  llvm.return
}
llvm.func internal @k(%p: !llvm.ptr) {
  llvm.call @g(%p) : (!llvm.ptr) -> ()
  llvm.return
}
"#);
        let line = |name: &str| got.lines().find(|l| l.contains(&alloc::format!("llvm.func internal @{name}("))).unwrap_or("").to_string();
        let first = "%arg0: !llvm.ptr {llvm.nocapture";
        assert!(line("g").contains(first), "{got}");
        assert!(line("k").contains(first), "{got}");
        // h 的 %p 存进了内存（捕获）；%out 只作写的地址（不捕获）
        assert!(!line("h").contains(first) && line("h").contains("%arg1: !llvm.ptr {llvm.nocapture"), "{got}");
    }
}
