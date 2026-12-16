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

use crate::cx::Cx;
use crate::function::{FnCx, Unsupported};
use crate::globals::Unit;

/// 翻译一个 CGU；有不支持的构造时报错并返回 `None`（错误已交给 rustc 的诊断）。
///
/// 各函数先各自翻译（rustc 以多线程模式运行时并行，见 `par_map`），每个函数用自己的局部 [`Unit`]；
/// 再按 `items_in_deterministic_order` 的顺序并入 CGU 的 `Unit`、报错，输出与逐个串行翻译逐字节相同
/// `unwind`：生成展开用的 invoke / landingpad（见 [`FnCx::new`]）
pub(crate) fn codegen_cgu(tcx: TyCtxt<'_>, name: Symbol, unwind: bool, exec: &ThreadMulti) -> Option<String> {
    let cx = Cx { tcx };
    let cgu = tcx.codegen_unit(name);
    let items = cgu.items_in_deterministic_order(tcx);
    let translated: Vec<_> = par_map(&items, |(item, data)| {
        let MonoItem::Fn(instance) = *item else { return None };
        if tcx.codegen_instance_attrs(instance.def).flags.contains(CodegenFnAttrFlags::NAKED) {
            return None;
        }
        let sym = tcx.symbol_name(instance).name.to_string();
        let mut local = Unit::local(cx);
        let text = FnCx::new(cx, instance, &mut local, unwind).translate(&sym, data.linkage == Linkage::Internal);
        Some((sym, text.map(|t| (t, local))))
    });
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
                Some((sym, Ok((text, local)))) => {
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
    if let Some(w) = entry_wrapper(tcx, cgu, &defined, &decls) {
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
fn entry_wrapper<'tcx>(tcx: TyCtxt<'tcx>, cgu: &rustc_middle::mono::CodegenUnit<'tcx>, defined: &std::collections::HashSet<String>, decls: &[String]) -> Option<String> {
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
    let isz = format!("i{}", tcx.data_layout.pointer_size().bits());
    let ptr = "!llvm.ptr".to_string();
    let mut out = String::new();
    let declared = |sym: &str| defined.contains(sym) || decls.iter().any(|d| d.contains(&format!("sym_name = {}", crate::globals::quote(sym))));
    if !declared(&main_sym) {
        out.push_str(&crate::globals::func_decl(&main_sym, &[], None));
    }
    if !declared(&start_sym) {
        out.push_str(&crate::globals::func_decl(&start_sym, &[ptr.clone(), isz.clone(), ptr.clone(), "i8".to_string()], Some(&isz)));
    }
    let head = crate::globals::func_head("main", &["i32".to_string(), ptr.clone()], Some("i32"), false, None);
    out.push_str(&format!(
        "{head} ({{\n^entry(%argc: i32, %argv: !llvm.ptr):\n\
  %f = llvm.mlir.addressof {main} : !llvm.ptr\n\
  %n = llvm.sext %argc : i32 to {isz}\n\
  %s = llvm.mlir.constant({sigpipe} : i8) : i8\n\
  %r = \"llvm.call\"(%f, %n, %argv, %s) <{{callee = {start}, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 4, 0>}}> : (!llvm.ptr, {isz}, !llvm.ptr, i8) -> {isz}\n\
  %t = llvm.trunc %r : {isz} to i32\n\
  llvm.return %t : i32\n}}) : () -> ()\n",
        main = crate::globals::symbol_ref(&main_sym),
        start = crate::globals::symbol_ref(&start_sym),
    ));
    Some(out)
}
