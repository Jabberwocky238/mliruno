//! 分配器垫片（MLIR 版的 `rustc_codegen_llvm::allocator`）：每个分配器方法生成 `__rust_xxx` 转调
//! `__rdl_xxx`（缺省全局分配器）或 `#[global_allocator]` 的实现，外加空函数 `__rust_no_alloc_shim_is_unstable`。
//! 带 std 的可执行文件要它才链得起来。

use rustc_ast::expand::allocator::{AllocatorMethod, AllocatorTy, NO_ALLOC_SHIM_IS_UNSTABLE, default_fn_name, global_fn_name};
use rustc_middle::ty::TyCtxt;
use rustc_symbol_mangling::mangle_internal_symbol;

use crate::globals::{func_decl, func_head, symbol_ref};

/// 垫片模块的 llvm 方言文本
pub(crate) fn module_text(tcx: TyCtxt<'_>, methods: &[AllocatorMethod]) -> String {
    let usize = format!("i{}", tcx.data_layout.pointer_size().bits());
    let ptr = "!llvm.ptr".to_string();
    let mut text = String::from("module {\n");
    for m in methods {
        let mut params = Vec::new();
        for input in m.inputs {
            match input.ty {
                AllocatorTy::Layout => {
                    params.push(usize.clone());
                    params.push(usize.clone());
                }
                AllocatorTy::Ptr => params.push(ptr.clone()),
                AllocatorTy::Usize => params.push(usize.clone()),
                AllocatorTy::Never | AllocatorTy::ResultPtr | AllocatorTy::Unit => panic!("分配器方法的参数类型不对"),
            }
        }
        let ret = match m.output {
            AllocatorTy::ResultPtr => Some(ptr.as_str()),
            AllocatorTy::Unit | AllocatorTy::Never => None,
            AllocatorTy::Layout | AllocatorTy::Usize | AllocatorTy::Ptr => panic!("分配器方法的结果类型不对"),
        };
        let from = mangle_internal_symbol(tcx, &global_fn_name(m.name));
        let to = mangle_internal_symbol(tcx, &default_fn_name(m.name));
        let args: Vec<String> = (0..params.len()).map(|i| format!("%arg{i}")).collect();
        let decl_args: Vec<String> = args.iter().zip(&params).map(|(a, t)| format!("{a}: {t}")).collect();
        let call = format!(
            "\"llvm.call\"({}) <{{callee = {}, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: {}, 0>}}> : ({}) -> {}",
            args.join(", "),
            symbol_ref(&to),
            args.len(),
            params.join(", "),
            ret.unwrap_or("()")
        );
        let body = match ret {
            Some(t) => format!("  %r = {call}\n  llvm.return %r : {t}\n"),
            None => format!("  {call}\n  llvm.return\n"),
        };
        text.push_str(&format!("{} ({{\n^entry({}):\n{body}}}) : () -> ()\n", func_head(&from, &params, ret, false, None), decl_args.join(", ")));
        text.push_str(&func_decl(&to, &params, ret));
    }
    let unstable = mangle_internal_symbol(tcx, NO_ALLOC_SHIM_IS_UNSTABLE);
    text.push_str(&format!("{} ({{\n^entry:\n  llvm.return\n}}) : () -> ()\n", func_head(&unstable, &[], None, false, None)));
    text.push_str("}\n");
    text
}
