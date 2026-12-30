//! 一个代码生成单元（CGU）：逐个单态项直接建 op（R39），拼成一个 `builtin.module`（[`ModuleIr`]）。

use std::collections::HashSet;

use rustc_attr_ir::Linkage;
use rustc_data_structures::marker::IntoDynSyncSend;
use rustc_data_structures::sync::par_map;
use rustc_middle::middle::codegen_fn_attrs::CodegenFnAttrFlags;
use rustc_middle::mono::MonoItem;
use rustc_middle::ty::TyCtxt;
use rustc_span::Symbol;

use mliruno::context::{Ty as IrTy, ValueId};
use mliruno::format::Dialects;
use mliruno::format::dialects::llvm::{AddressOfOp, CallOp, ConstantOp, LLVMFuncOp, ReturnOp, SExtOp, TruncOp};

use crate::build::{Built, ModuleIr};
use crate::cx::Cx;
use crate::fnbuild::{self, Unsupported};
use crate::globals::Unit;

/// 翻译一个 CGU；有不支持的构造时报错并返回 `None`（错误已交给 rustc 的诊断）。
///
/// 各函数在从模块派生的部分里各自翻译（rustc 以多线程模式运行时并行，见 `par_map`），每个函数用自己的局部 [`Unit`]；
/// 再按 `items_in_deterministic_order` 的顺序并入 CGU 的 `Unit`、报错。模块体的次序：全局量、函数、声明、入口包装
/// `unwind`：生成展开用的 invoke / landingpad
pub(crate) fn codegen_cgu(exec: &impl functable::Executor, tcx: TyCtxt<'_>, dialects: &Dialects, name: Symbol, unwind: bool) -> Option<ModuleIr> {
    let cgu = tcx.codegen_unit(name);
    let items = cgu.items_in_deterministic_order(tcx);
    let mut m = ModuleIr::new(dialects);
    let ctx = m.cfg.ctx().clone();
    let cx = Cx::new(tcx, &ctx);
    let parts: Vec<IntoDynSyncSend<Built>> = items.iter().map(|_| IntoDynSyncSend(m.part())).collect();
    let translated: Vec<_> = par_map(items.iter().zip(parts), |((item, data), part)| {
        let MonoItem::Fn(instance) = *item else { return None };
        if tcx.codegen_instance_attrs(instance.def).flags.contains(CodegenFnAttrFlags::NAKED) {
            return None;
        }
        let sym = tcx.symbol_name(instance).name.to_string();
        let mut local = Unit::local(cx);
        let done = fnbuild::translate(cx, part.0, instance, &mut local, &sym, data.linkage == Linkage::Internal, unwind);
        Some((sym, done.map(|f| (IntoDynSyncSend(f), local))))
    });
    let mut funcs = Vec::new();
    let mut unit = Unit::new(cx, name.as_str(), m.part());
    let mut ok = true;
    for ((item, data), done) in items.iter().zip(translated) {
        match *item {
            MonoItem::Fn(instance) => match done {
                None => {
                    tcx.dcx().span_err(tcx.def_span(instance.def_id()), "mliruno: 还不支持 naked 函数");
                    ok = false;
                }
                Some((sym, Ok((mut f, local)))) => {
                    unit.absorb(local, &mut f.0);
                    unit.defined.insert(sym);
                    funcs.push(f.0);
                }
                Some((_, Err(Unsupported(at, what)))) => {
                    tcx.dcx().span_err(at, format!("mliruno: 还不支持{what}（在 `{instance}` 里）"));
                    ok = false;
                }
            },
            MonoItem::Static(def_id) => {
                if let Err(what) = unit.define_static(def_id, data.linkage == Linkage::Internal) {
                    tcx.dcx().span_err(tcx.def_span(def_id), format!("mliruno: 还不支持{what}"));
                    ok = false;
                }
            }
            MonoItem::GlobalAsm(id) => {
                tcx.dcx().span_err(tcx.def_span(id.owner_id), "mliruno: 还不支持 global_asm!");
                ok = false;
            }
        }
    }
    if !ok {
        return None;
    }
    let mut defined = unit.defined.clone();
    let (globals, decls, declared) = match unit.finish(m.part()) {
        Ok(r) => r,
        Err(what) => {
            tcx.dcx().err(format!("mliruno: 还不支持{what}"));
            return None;
        }
    };
    m.absorb(exec, globals);
    for f in funcs {
        m.absorb(exec, f);
    }
    m.absorb(exec, decls);
    defined.extend(declared);
    let mut entry = m.part();
    if entry_wrapper(cx, cgu, &defined, &mut entry).is_some() {
        m.absorb(exec, entry);
    }
    Some(m)
}

/// C 的 `main(argc, argv)`：调 `std::rt::lang_start::<T>(rust_main, argc, argv, sigpipe)`，结果截成 i32
/// （同 rustc_codegen_ssa 的 `maybe_create_entry_wrapper`；本地 main 所在的 CGU 或主 CGU 生成）
fn entry_wrapper<'tcx>(cx: Cx<'tcx, '_>, cgu: &rustc_middle::mono::CodegenUnit<'tcx>, declared: &HashSet<String>, b: &mut Built) -> Option<()> {
    let tcx = cx.tcx;
    use rustc_attr_ir::LangItem;
    use rustc_middle::ty::{Instance, TypingEnv};
    use rustc_session::config::EntryFnType;
    let (main_def_id, entry_type) = tcx.entry_fn(())?;
    let instance = Instance::mono(tcx, main_def_id);
    if main_def_id.is_local() {
        if !cgu.contains_item(&MonoItem::Fn(instance)) {
            return None;
        }
    } else if !cgu.is_primary() {
        return None;
    }
    let EntryFnType::Main { sigpipe } = entry_type;
    let env = TypingEnv::fully_monomorphized();
    let ret = tcx.fn_sig(main_def_id).no_bound_vars()?.output();
    let ret = tcx.normalize_erasing_regions(env, rustc_middle::ty::Unnormalized::new_wip(ret.no_bound_vars()?));
    let start_def = tcx.require_lang_item(LangItem::Start, rustc_span::DUMMY_SP);
    let start = Instance::expect_resolve(tcx, env, start_def, tcx.mk_args(&[ret.into()]), rustc_span::DUMMY_SP);
    let main_sym = tcx.symbol_name(instance).name.to_string();
    let start_sym = tcx.symbol_name(start).name.to_string();
    let isz = cx.int(tcx.data_layout.pointer_size().bits() as u32);
    let ptr = cx.ptr();
    // 本 CGU 定义了或已经声明了的不再声明
    let declared = |sym: &str| declared.contains(sym);
    let func = |sym: &str, params: &[IrTy], ret: IrTy| LLVMFuncOp {
        sym_name: cx.str_attr(sym),
        function_type: cx.type_attr(cx.func_type(params, Some(ret))),
        ..Default::default()
    };
    if !declared(&main_sym) {
        let f = LLVMFuncOp {
            sym_name: cx.str_attr(&main_sym),
            function_type: cx.type_attr(cx.func_type(&[], None)),
            ..Default::default()
        };
        b.top(&f);
    }
    if !declared(&start_sym) {
        b.top(&func(&start_sym, &[ptr, isz, ptr, IrTy::I8], isz));
    }
    let i32_ = IrTy::I32;
    let main = b.top(&func("main", &[i32_, ptr], i32_));
    let e = b.add_block(main, 0);
    let argc = b.arg(e, i32_);
    let argv = b.arg(e, ptr);
    let res = |v: Option<ValueId>| v.expect("op 有结果");
    let global_name = cx.sym_attr(&main_sym);
    let f = res(b.push(e, &AddressOfOp { global_name, res: ptr, ..Default::default() }));
    let n = res(b.push(e, &SExtOp { arg: argc, res: isz, ..Default::default() }));
    let s = res(b.push(e, &ConstantOp { value: cx.int_attr(i128::from(sigpipe), 8), res: IrTy::I8, ..Default::default() }));
    let call = CallOp {
        callee_operands: vec![f, n, argv, s],
        callee: Some(cx.sym_attr(&start_sym)),
        op_bundle_sizes: cx.dense_array(32, &[]),
        result: vec![isz],
        ..Default::default()
    };
    let r = res(b.push(e, &call));
    let t = res(b.push(e, &TruncOp { arg: r, res: i32_, ..Default::default() }));
    b.push(e, &ReturnOp { arg: vec![t], ..Default::default() });
    Some(())
}
