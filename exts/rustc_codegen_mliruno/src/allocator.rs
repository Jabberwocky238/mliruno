//! 分配器垫片（MLIR 版的 `rustc_codegen_llvm::allocator`）：每个分配器方法生成 `__rust_xxx` 转调
//! `__rdl_xxx`（缺省全局分配器）或 `#[global_allocator]` 的实现，外加空函数 `__rust_no_alloc_shim_is_unstable`。
//! 带 std 的可执行文件要它才链得起来。

use rustc_ast::expand::allocator::{AllocatorMethod, AllocatorTy, NO_ALLOC_SHIM_IS_UNSTABLE, default_fn_name, global_fn_name};
use rustc_middle::ty::TyCtxt;
use rustc_symbol_mangling::mangle_internal_symbol;

use mliruno::context::{Ty as IrTy, ValueId};
use mliruno::format::Dialects;
use mliruno::format::dialects::llvm::{CallOp, LLVMFuncOp, ReturnOp};

use crate::cx::Cx;
use crate::build::{ModuleIr};

/// `llvm.func`：符号、形参与返回类型（`void` 为 `None`）；外部链接
fn func(cx: Cx<'_, '_>, sym: &str, params: &[IrTy], ret: Option<IrTy>) -> LLVMFuncOp {
    LLVMFuncOp {
        sym_name: cx.str_attr(sym),
        function_type: cx.type_attr(cx.func_type(params, ret)),
        ..Default::default()
    }
}

/// 垫片模块（各 op 用 #[mlir::op] 结构体直接建）
pub(crate) fn module_ir(exec: &impl functable::Executor, tcx: TyCtxt<'_>, dialects: &Dialects, methods: &[AllocatorMethod]) -> ModuleIr {
    let mut m = ModuleIr::new(dialects);
    let ctx = m.cfg.ctx().clone();
    let cx = Cx::new(tcx, &ctx);
    let usize = cx.int(tcx.data_layout.pointer_size().bits() as u32);
    let ptr = cx.ptr();
    let mut b = m.part();
    for m in methods {
        let mut params = Vec::new();
        for input in m.inputs {
            match input.ty {
                AllocatorTy::Layout => {
                    params.push(usize);
                    params.push(usize);
                }
                AllocatorTy::Ptr => params.push(ptr),
                AllocatorTy::Usize => params.push(usize),
                AllocatorTy::Never | AllocatorTy::ResultPtr | AllocatorTy::Unit => panic!("分配器方法的参数类型不对"),
            }
        }
        let ret = match m.output {
            AllocatorTy::ResultPtr => Some(ptr),
            AllocatorTy::Unit | AllocatorTy::Never => None,
            AllocatorTy::Layout | AllocatorTy::Usize | AllocatorTy::Ptr => panic!("分配器方法的结果类型不对"),
        };
        let from = mangle_internal_symbol(tcx, &global_fn_name(m.name));
        let to = mangle_internal_symbol(tcx, &default_fn_name(m.name));
        // __rust_xxx(args) { return __rdl_xxx(args) }
        let f = b.top(&func(cx, &from, &params, ret));
        let e = b.add_block(f, 0);
        let args: Vec<ValueId> = params.iter().map(|t| b.arg(e, *t)).collect();
        let call = CallOp {
            callee_operands: args,
            callee: Some(cx.sym_attr(&to)),
            op_bundle_sizes: cx.dense_array(32, &[]),
            result: ret.into_iter().collect(),
            ..Default::default()
        };
        let r = b.push(e, &call);
        b.push(e, &ReturnOp { arg: r.into_iter().collect(), ..Default::default() });
        // 声明 __rdl_xxx
        b.top(&func(cx, &to, &params, ret));
    }
    let unstable = mangle_internal_symbol(tcx, NO_ALLOC_SHIM_IS_UNSTABLE);
    let f = b.top(&func(cx, &unstable, &[], None));
    let e = b.add_block(f, 0);
    b.push(e, &ReturnOp::default());
    m.absorb(exec, b);
    m
}
