//! 一个代码生成单元（CGU）：逐个单态项翻译，拼成 `module` 的 llvm 方言文本。

use rustc_attr_ir::Linkage;
use rustc_data_structures::sync::par_map;
use rustc_middle::middle::codegen_fn_attrs::CodegenFnAttrFlags;
use rustc_middle::mono::MonoItem;
use rustc_middle::ty::TyCtxt;
use rustc_span::Symbol;

use mliruno::context::Context;
use mliruno::format::Dialects;
use mliruno::format::dialects::builtin::BuiltinDialect;
use mliruno::format::dialects::llvm::LlvmDialect;
use mliruno::moremath::ThreadMulti;

use mliruno::context::{Attribute, Op as _, Str, Type, ValueId};
use mliruno::format::dialects::llvm::{AddressOfOp, CallOp, ConstantOp, LLVMFuncOp, ReturnOp, SExtOp, TruncOp};

use mliruno::format::SsaCfg;
use rustc_data_structures::marker::IntoDynSyncSend;

use crate::build::{self, Built};
use crate::fnbuild;
use crate::cx::Cx;
use crate::function::{FnCx, Unsupported};
use crate::globals::Unit;

/// 一个函数翻译出来的样子：R39 过渡期，新路径直接建好的 op，或文本路径的文本
enum Body<'s> {
    Ops(IntoDynSyncSend<SsaCfg<'s>>),
    Text(String),
}

/// 翻译一个 CGU；有不支持的构造时报错并返回 `None`（错误已交给 rustc 的诊断）。
///
/// 各函数先各自翻译（rustc 以多线程模式运行时并行，见 `par_map`），每个函数用自己的局部 [`Unit`]；
/// 再按 `items_in_deterministic_order` 的顺序并入 CGU 的 `Unit`、报错，输出与逐个串行翻译逐字节相同
/// `unwind`：生成展开用的 invoke / landingpad（见 [`FnCx::new`]）
pub(crate) fn codegen_cgu(tcx: TyCtxt<'_>, name: Symbol, unwind: bool, exec: &ThreadMulti) -> Option<String> {
    let cx = Cx { tcx };
    let cgu = tcx.codegen_unit(name);
    let items = cgu.items_in_deterministic_order(tcx);
    // R39：先试按函数直接建 op（fnbuild），有没覆盖的构造再整个函数走文本翻译；两个开关建 CGU 时读一次
    let indnoalias = std::env::var_os("MLIRUNO_EXP_INDNOALIAS").is_some();
    let move_arg = std::env::var_os("MLIRUNO_EXP_MOVEARG").is_some();
    let stats = std::env::var_os("MLIRUNO_R39_STATS").is_some();
    let fns = Built::new();
    let fns_ = IntoDynSyncSend(&fns);
    let translated: Vec<_> = par_map(&items, |(item, data)| {
        let MonoItem::Fn(instance) = *item else { return None };
        if tcx.codegen_instance_attrs(instance.def).flags.contains(CodegenFnAttrFlags::NAKED) {
            return None;
        }
        let sym = tcx.symbol_name(instance).name.to_string();
        let internal = data.linkage == Linkage::Internal;
        let mut local = Unit::local(cx);
        if let Ok(ssa) = fnbuild::translate(cx, fns_.ctx(), instance, &mut local, &sym, internal, unwind, indnoalias, move_arg) {
            return Some((sym, Ok((Body::Ops(IntoDynSyncSend(ssa)), local))));
        }
        let mut local = Unit::local(cx);
        let text = FnCx::new(cx, instance, &mut local, unwind).translate(&sym, internal);
        Some((sym, text.map(|t| (Body::Text(t), local))))
    });
    let (mut built_fns, mut all_fns) = (0usize, 0usize);
    let mut funcs = String::new();
    let mut unit = Unit::new(cx, name.as_str());
    let mut ok = true;
    for ((item, data), done) in items.iter().zip(translated) {
        match *item {
            MonoItem::Fn(instance) => match done {
                None => {
                    tcx.dcx().span_err(tcx.def_span(instance.def_id()), "mliruno: 还不支持 naked 函数");
                    ok = false;
                }
                Some((sym, Ok((body, local)))) => {
                    all_fns += 1;
                    let text = match body {
                        Body::Text(t) => t,
                        Body::Ops(ssa) => {
                            built_fns += 1;
                            fns.print_other(&ssa.0, exec)
                        }
                    };
                    funcs.push_str(&unit.absorb(local, &text));
                    unit.defined.insert(sym);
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
    if stats {
        eprintln!("MLIRUNO_R39\t{}\t{built_fns}\t{all_fns}", name.as_str());
    }
    if !ok {
        return None;
    }
    let defined = unit.defined.clone();
    let (globals, decls) = match unit.finish(exec) {
        Ok(r) => r,
        Err(what) => {
            tcx.dcx().err(format!("mliruno: 还不支持{what}"));
            return None;
        }
    };
    let mut text = String::from("module {\n");
    text.push_str(&globals);
    text.push_str(&funcs);
    for d in &decls {
        text.push_str(d);
    }
    if let Some(w) = entry_wrapper(tcx, cgu, &defined, &decls, exec) {
        text.push_str(&w);
    }
    text.push_str("}\n");
    Some(text)
}

/// `--emit=llvm-ir`：用 mliruno 解析生成的文本（不合法就是本后端的错），再按 custom 形式打印。不碰 `TyCtxt`，可在线程池里跑
pub(crate) fn validate(text: &str, exec: &ThreadMulti) -> Result<String, String> {
    let mut dialects = Dialects::new();
    dialects.add(BuiltinDialect::all());
    dialects.add(LlvmDialect::all());
    let mut ctx = Context::new();
    dialects.declare_traits(&mut ctx);
    match dialects.parse(&ctx, text, exec) {
        Ok(ssa) => Ok(dialects.print(&ctx, &ssa, false, exec)),
        Err(e) => Err(format!("后端生成的 IR 不合法: {e}")),
    }
}

/// C 的 `main(argc, argv)`：调 `std::rt::lang_start::<T>(rust_main, argc, argv, sigpipe)`，结果截成 i32
/// （同 rustc_codegen_ssa 的 `maybe_create_entry_wrapper`；本地 main 所在的 CGU 或主 CGU 生成）
fn entry_wrapper<'tcx>(tcx: TyCtxt<'tcx>, cgu: &rustc_middle::mono::CodegenUnit<'tcx>, defined: &std::collections::HashSet<String>, decls: &[String], exec: &ThreadMulti) -> Option<String> {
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
    let declared = |sym: &str| defined.contains(sym) || decls.iter().any(|d| d.contains(&format!("sym_name = {}", crate::globals::quote(sym))));
    let mut b = Built::new();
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
        b.top(LLVMFuncOp::DIALECT, LLVMFuncOp::NAME, f.state());
    }
    if !declared(&start_sym) {
        b.top(LLVMFuncOp::DIALECT, LLVMFuncOp::NAME, func(&start_sym, &[ptr.clone(), isz.clone(), ptr.clone(), Type::int(8)], &isz).state());
    }
    let i32_ = Type::int(32);
    let main = b.top(LLVMFuncOp::DIALECT, LLVMFuncOp::NAME, func("main", &[i32_.clone(), ptr.clone()], &i32_).state());
    let e = b.add_block(main, 0);
    let argc = b.arg(e, i32_.clone());
    let argv = b.arg(e, ptr.clone());
    let res = |v: Option<ValueId>| v.expect("op 有结果");
    let global_name = Attribute::SymbolRef(vec![Str::from(crate::globals::symbol_ref(&main_sym)[1..].to_string())]);
    let f = res(b.push(e, AddressOfOp::DIALECT, AddressOfOp::NAME, AddressOfOp { global_name, res: ptr.clone(), ..Default::default() }.state()));
    let n = res(b.push(e, SExtOp::DIALECT, SExtOp::NAME, SExtOp { arg: argc, res: isz.clone(), ..Default::default() }.state()));
    let s = res(b.push(e, ConstantOp::DIALECT, ConstantOp::NAME, ConstantOp { value: build::int_attr(i128::from(sigpipe), 8), res: Type::int(8), ..Default::default() }.state()));
    let call = CallOp {
        callee_operands: vec![f, n, argv, s],
        callee: Some(Attribute::SymbolRef(vec![Str::from(crate::globals::symbol_ref(&start_sym)[1..].to_string())])),
        op_bundle_sizes: build::dense_array(32, &[]),
        result: vec![isz],
        ..Default::default()
    };
    let r = res(b.push(e, CallOp::DIALECT, CallOp::NAME, call.state()));
    let t = res(b.push(e, TruncOp::DIALECT, TruncOp::NAME, TruncOp { arg: r, res: i32_, ..Default::default() }.state()));
    b.push(e, ReturnOp::DIALECT, ReturnOp::NAME, ReturnOp { arg: vec![t], ..Default::default() }.state());
    let out = b.print(exec);
    Some(out)
}
