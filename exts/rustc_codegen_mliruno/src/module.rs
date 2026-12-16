//! 一个代码生成单元（CGU）：逐个单态项直接建 op（R39），拼成一个 `builtin.module`（[`ModuleIr`]）。

use std::collections::HashSet;

use rustc_attr_ir::Linkage;
use rustc_data_structures::marker::IntoDynSyncSend;
use rustc_data_structures::sync::par_map;
use rustc_middle::middle::codegen_fn_attrs::CodegenFnAttrFlags;
use rustc_middle::mono::MonoItem;
use rustc_middle::ty::TyCtxt;
use rustc_span::Symbol;

use mliruno::context::{Attribute, Op as _, Str, Type, ValueId};
use mliruno::format::dialects::llvm::{AddressOfOp, CallOp, ConstantOp, LLVMFuncOp, ReturnOp, SExtOp, TruncOp};

use crate::build::{self, Built, ModuleIr};
use crate::cx::Cx;
use crate::fnbuild::{self, Unsupported};
use crate::globals::{Unit, sym_attr};

/// 翻译一个 CGU；有不支持的构造时报错并返回 `None`（错误已交给 rustc 的诊断）。
///
/// 各函数在从模块派生的部分里各自翻译（rustc 以多线程模式运行时并行，见 `par_map`），每个函数用自己的局部 [`Unit`]；
/// 再按 `items_in_deterministic_order` 的顺序并入 CGU 的 `Unit`、报错。模块体的次序：全局量、函数、声明、入口包装
/// `unwind`：生成展开用的 invoke / landingpad
pub(crate) fn codegen_cgu<'s>(tcx: TyCtxt<'_>, name: Symbol, unwind: bool) -> Option<ModuleIr<'s>> {
    let cx = Cx { tcx };
    let cgu = tcx.codegen_unit(name);
    let items = cgu.items_in_deterministic_order(tcx);
    // 试验开关建 CGU 时读一次
    let indnoalias = std::env::var_os("MLIRUNO_EXP_INDNOALIAS").is_some();
    let move_arg = std::env::var_os("MLIRUNO_EXP_MOVEARG").is_some();
    let neon_intr = std::env::var_os("MLIRUNO_EXP_NEONINTR").is_some();
    let uninit_const = std::env::var_os("MLIRUNO_EXP_UNINITCONST").is_some();
    let ptr_attr = std::env::var_os("MLIRUNO_EXP_PTRATTR").is_some();
    let mut m = ModuleIr::new();
    let parts: Vec<IntoDynSyncSend<Built<'s>>> = items.iter().map(|_| IntoDynSyncSend(m.part())).collect();
    let translated: Vec<_> = par_map(items.iter().zip(parts), |((item, data), part)| {
        let MonoItem::Fn(instance) = *item else { return None };
        if tcx.codegen_instance_attrs(instance.def).flags.contains(CodegenFnAttrFlags::NAKED) {
            return None;
        }
        let sym = tcx.symbol_name(instance).name.to_string();
        let mut local = Unit::local(cx);
        let done = fnbuild::translate(cx, part.0, instance, &mut local, &sym, data.linkage == Linkage::Internal, unwind, indnoalias, move_arg, neon_intr, uninit_const, ptr_attr);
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
    m.absorb(globals);
    for f in funcs {
        m.absorb(f);
    }
    m.absorb(decls);
    defined.extend(declared);
    let mut entry = m.part();
    if entry_wrapper(tcx, cgu, &defined, &mut entry).is_some() {
        m.absorb(entry);
    }
    Some(m)
}

/// C 的 `main(argc, argv)`：调 `std::rt::lang_start::<T>(rust_main, argc, argv, sigpipe)`，结果截成 i32
/// （同 rustc_codegen_ssa 的 `maybe_create_entry_wrapper`；本地 main 所在的 CGU 或主 CGU 生成）
fn entry_wrapper<'tcx, 's>(tcx: TyCtxt<'tcx>, cgu: &rustc_middle::mono::CodegenUnit<'tcx>, declared: &HashSet<String>, b: &mut Built<'s>) -> Option<()> {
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
    let isz = Type::int(tcx.data_layout.pointer_size().bits() as u32);
    let ptr = build::ptr();
    // 本 CGU 定义了或已经声明了的不再声明
    let declared = |sym: &str| declared.contains(sym);
    let func = |sym: &str, params: &[Type<'static>], ret: &Type<'static>| LLVMFuncOp {
        sym_name: Attribute::Str { lit: Str::from(sym.to_string()), ty: None },
        function_type: Attribute::Type(build::func_type(params, Some(ret))),
        ..Default::default()
    };
    if !declared(&main_sym) {
        let f = LLVMFuncOp {
            sym_name: Attribute::Str { lit: Str::from(main_sym.clone()), ty: None },
            function_type: Attribute::Type(build::func_type(&[], None)),
            ..Default::default()
        };
        b.top(LLVMFuncOp::DIALECT, LLVMFuncOp::NAME, f.state(b.ssa.interners()));
    }
    if !declared(&start_sym) {
        b.top(LLVMFuncOp::DIALECT, LLVMFuncOp::NAME, func(&start_sym, &[ptr.clone(), isz.clone(), ptr.clone(), Type::int(8)], &isz).state(b.ssa.interners()));
    }
    let i32_ = Type::int(32);
    let main = b.top(LLVMFuncOp::DIALECT, LLVMFuncOp::NAME, func("main", &[i32_.clone(), ptr.clone()], &i32_).state(b.ssa.interners()));
    let e = b.add_block(main, 0);
    let argc = b.arg(e, i32_.clone());
    let argv = b.arg(e, ptr.clone());
    let res = |v: Option<ValueId>| v.expect("op 有结果");
    let global_name = sym_attr(&main_sym);
    let f = res(b.push(e, AddressOfOp::DIALECT, AddressOfOp::NAME, AddressOfOp { global_name, res: b.ssa.interners().legacy_ty(&ptr), ..Default::default() }.state(b.ssa.interners())));
    let n = res(b.push(e, SExtOp::DIALECT, SExtOp::NAME, SExtOp { arg: argc, res: b.ssa.interners().legacy_ty(&isz), ..Default::default() }.state(b.ssa.interners())));
    let s = res(b.push(e, ConstantOp::DIALECT, ConstantOp::NAME, ConstantOp { value: build::int_attr(i128::from(sigpipe), 8), res: b.ssa.interners().legacy_ty(&Type::int(8)), ..Default::default() }.state(b.ssa.interners())));
    let call = CallOp {
        callee_operands: vec![f, n, argv, s],
        callee: Some(sym_attr(&start_sym)),
        op_bundle_sizes: build::dense_array(32, &[]),
        result: vec![b.ssa.interners().legacy_ty(&isz)],
        ..Default::default()
    };
    let r = res(b.push(e, CallOp::DIALECT, CallOp::NAME, call.state(b.ssa.interners())));
    let t = res(b.push(e, TruncOp::DIALECT, TruncOp::NAME, TruncOp { arg: r, res: b.ssa.interners().legacy_ty(&i32_), ..Default::default() }.state(b.ssa.interners())));
    b.push(e, ReturnOp::DIALECT, ReturnOp::NAME, ReturnOp { arg: vec![t], ..Default::default() }.state(b.ssa.interners()));
    Some(())
}
