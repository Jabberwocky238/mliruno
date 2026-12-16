//! 两边共用的 MIR 辅助：冷块、调用约定、unsize 的被指向类型；内联汇编的寄存器辅助（见 asm.rs）。
//! MIR 的翻译在 fnbuild.rs（R39 起直接建 op；原来拼文本的实现已删）。

use rustc_middle::mir::{Body, TerminatorKind};
use rustc_middle::ty::layout::{HasTypingEnv, LayoutOf};
use rustc_middle::ty::{self, Ty};

mod asm;

pub(crate) use asm::{GP_POOL, Reg, constraint, is_empty_template, named, spell};

use crate::cx::Cx;

/// 冷的 MIR 块（[`cold_blocks`]）：两个去向冷热不同的条件跳转带 branch_weights
    cold: Vec<bool>,
}

/// 冷的 MIR 块（同 cg_ssa 的 `find_cold_blocks`）：以调用 `#[cold]` 函数（含 `core::hint::cold_path` / `intrinsics::cold_path`，
/// likely / unlikely 由它写成）或 `unreachable` 结束的块，以及后继都冷（至少一个）的块；按后序从后往前推
pub(crate) fn cold_blocks<'tcx>(tcx: ty::TyCtxt<'tcx>, mir: &'tcx Body<'tcx>) -> Vec<bool> {
    let mut cold = vec![false; mir.basic_blocks.len()];
    for (bb, data) in mir::traversal::postorder(mir) {
        let t = &data.terminator;
        match &t.kind {
            TerminatorKind::Call { func, .. } | TerminatorKind::TailCall { func, .. }
                if let ty::FnDef(def_id, _) = *func.ty(&mir.local_decls, tcx).kind()
                    && tcx.codegen_fn_attrs(def_id).flags.contains(rustc_middle::middle::codegen_fn_attrs::CodegenFnAttrFlags::COLD) =>
            {
                cold[bb.as_usize()] = true;
                continue;
            }
            TerminatorKind::Unreachable => {
                cold[bb.as_usize()] = true;
                continue;
            }
            _ => {}
        }
        let mut succ = t.successors();
        if let Some(first) = succ.next()
            && cold[first.as_usize()]
            && succ.all(|s| cold[s.as_usize()])
        {
            cold[bb.as_usize()] = true;
        }
    }
    cold
}

/// unsize 的源与目标的被指向类型（同 cg_ssa 的 `unsize_ptr`）：指针（`&T`、`*T`、`Box<T>`）直接取；
/// 同一个结构体（`Arc<T>` → `Arc<dyn Tr>`、`NonNull<T>` …）沿唯一的非 ZST 字段往下找，它的值的表示与那个字段相同；
/// 模式类型剥掉模式
pub(crate) fn unsize_pointees<'tcx>(cx: Cx<'tcx>, from: Ty<'tcx>, to: Ty<'tcx>) -> Option<(Ty<'tcx>, Ty<'tcx>)> {
    if let (Some(src), Some(dst)) = (from.builtin_deref(true), to.builtin_deref(true)) {
        return Some((src, dst));
    }
    // 模式类型（`NonNull` 的字段 `pattern_type!(*const T is !null)`）：值的表示同里面的类型
    if let (ty::Pat(a, _), ty::Pat(b, _)) = (from.kind(), to.kind()) {
        return unsize_pointees(cx, *a, *b);
    }
    let (ty::Adt(a, args_a), ty::Adt(b, args_b)) = (from.kind(), to.kind()) else { return None };
    if a != b || !a.is_struct() {
        return None;
    }
    let tcx = cx.tcx;
let env = cx.typing_env();
    let mut found = None;
    for f in a.non_enum_variant().fields.iter() {
        let fa = tcx.normalize_erasing_regions(env, f.ty(tcx, *args_a));
        if cx.layout_of(fa).is_zst() {
            continue;
        }
        // 只能有一个非 ZST 字段（CoerceUnsized 的要求）
        if found.is_some() {
            return None;
        }
        found = Some((fa, tcx.normalize_erasing_regions(env, f.ty(tcx, *args_b))));
    }
    let (fa, fb) = found?;
    unsize_pointees(cx, fa, fb)
}

/// 函数类型 `fty` 的调用约定不是 Rust 内部的（`extern "C"` 等）
pub(crate) fn foreign_abi<'tcx>(cx: Cx<'tcx>, fty: Ty<'tcx>) -> bool {
    use rustc_abi::ExternAbi;
    matches!(fty.kind(), ty::FnDef(..) | ty::FnPtr(..)) && !matches!(fty.fn_sig(cx.tcx).abi(), ExternAbi::Rust | ExternAbi::RustCall | ExternAbi::RustCold)
}
