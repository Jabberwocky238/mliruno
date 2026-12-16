//! 分配器垫片（MLIR 版的 `rustc_codegen_llvm::allocator`）：每个分配器方法生成 `__rust_xxx` 转调
//! `__rdl_xxx`（缺省全局分配器）或 `#[global_allocator]` 的实现，外加空函数 `__rust_no_alloc_shim_is_unstable`。
//! 带 std 的可执行文件要它才链得起来。

use rustc_ast::expand::allocator::{AllocatorMethod, AllocatorTy, NO_ALLOC_SHIM_IS_UNSTABLE, default_fn_name, global_fn_name};
use rustc_middle::ty::TyCtxt;
use rustc_symbol_mangling::mangle_internal_symbol;

use mliruno::context::{Attribute, Op as _, Str, Type, ValueId};
use mliruno::format::dialects::llvm::{CallOp, LLVMFuncOp, ReturnOp};

use crate::build::{self, ModuleIr};
use crate::globals::sym_attr;

/// `llvm.func`：符号、形参与返回类型（`void` 为 `None`）；外部链接
fn func(sym: &str, params: &[Type<'static>], ret: Option<&Type<'static>>) -> LLVMFuncOp {
    LLVMFuncOp {
        sym_name: Attribute::Str { lit: Str::from(sym.to_string()), ty: None },
        function_type: Attribute::Type(build::func_type(params, ret)),
        ..Default::default()
    }
}

/// 垫片模块（各 op 用 #[mlir::op] 结构体直接建）
pub(crate) fn module_ir<'s>(tcx: TyCtxt<'_>, methods: &[AllocatorMethod]) -> ModuleIr<'s> {
    let usize = Type::int(tcx.data_layout.pointer_size().bits() as u32);
    let ptr = build::ptr();
    let mut m = ModuleIr::new();
    let mut b = m.part();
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
            AllocatorTy::ResultPtr => Some(ptr.clone()),
            AllocatorTy::Unit | AllocatorTy::Never => None,
            AllocatorTy::Layout | AllocatorTy::Usize | AllocatorTy::Ptr => panic!("分配器方法的结果类型不对"),
        };
        let from = mangle_internal_symbol(tcx, &global_fn_name(m.name));
        let to = mangle_internal_symbol(tcx, &default_fn_name(m.name));
        // __rust_xxx(args) { return __rdl_xxx(args) }
        let f = b.top(LLVMFuncOp::DIALECT, LLVMFuncOp::NAME, func(&from, &params, ret.as_ref()).state(b.ssa.interners()));
        let e = b.add_block(f, 0);
        let args: Vec<ValueId> = params.iter().map(|t| b.arg(e, t.clone())).collect();
        let call = CallOp {
            callee_operands: args,
            callee: Some(sym_attr(&to)),
            op_bundle_sizes: build::dense_array(32, &[]),
            result: ret.iter().map(|t| b.ssa.interners().legacy_ty(t)).collect(),
            ..Default::default()
        };
        let r = b.push(e, CallOp::DIALECT, CallOp::NAME, call.state(b.ssa.interners()));
        b.push(e, ReturnOp::DIALECT, ReturnOp::NAME, ReturnOp { arg: r.into_iter().collect(), ..Default::default() }.state(b.ssa.interners()));
        // 声明 __rdl_xxx
        b.top(LLVMFuncOp::DIALECT, LLVMFuncOp::NAME, func(&to, &params, ret.as_ref()).state(b.ssa.interners()));
    }
    let unstable = mangle_internal_symbol(tcx, NO_ALLOC_SHIM_IS_UNSTABLE);
    let f = b.top(LLVMFuncOp::DIALECT, LLVMFuncOp::NAME, func(&unstable, &[], None).state(b.ssa.interners()));
    let e = b.add_block(f, 0);
    b.push(e, ReturnOp::DIALECT, ReturnOp::NAME, ReturnOp::default().state(b.ssa.interners()));
    m.absorb(b);
    m
}
