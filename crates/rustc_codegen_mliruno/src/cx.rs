//! 布局查询用的上下文：单态化完成后的类型，一律用 `fully_monomorphized` 的类型环境。

use rustc_abi::{Float, HasDataLayout, Primitive, Scalar, TargetDataLayout};
use rustc_middle::ty::layout::{HasTyCtxt, HasTypingEnv, LayoutError, LayoutOfHelpers};
use rustc_middle::ty::{Ty, TyCtxt, TypingEnv};
use rustc_span::Span;

#[derive(Clone, Copy)]
pub(crate) struct Cx<'tcx> {
    pub(crate) tcx: TyCtxt<'tcx>,
}

impl<'tcx> LayoutOfHelpers<'tcx> for Cx<'tcx> {
    fn handle_layout_err(&self, err: LayoutError<'tcx>, span: Span, ty: Ty<'tcx>) -> ! {
        self.tcx.dcx().span_fatal(span, format!("mliruno: 取不到 `{ty}` 的布局: {err}"))
    }
}

impl<'tcx> HasTyCtxt<'tcx> for Cx<'tcx> {
    fn tcx(&self) -> TyCtxt<'tcx> {
        self.tcx
    }
}

impl<'tcx> HasTypingEnv<'tcx> for Cx<'tcx> {
    fn typing_env(&self) -> TypingEnv<'tcx> {
        TypingEnv::fully_monomorphized()
    }
}

impl HasDataLayout for Cx<'_> {
    fn data_layout(&self) -> &TargetDataLayout {
        &self.tcx.data_layout
    }
}

impl Cx<'_> {
    /// 指针宽度的整数类型（`usize` / `isize`）
    pub(crate) fn isize_ty(&self) -> String {
        format!("i{}", self.tcx.data_layout.pointer_size().bits())
    }

    /// 标量作为 SSA 值时的 llvm 类型：bool 是 `i1`
    pub(crate) fn imm_ty(&self, s: Scalar) -> Option<String> {
        Some(match s.primitive() {
            Primitive::Bool => "i1".into(),
            Primitive::Int(i, _) => format!("i{}", i.size().bits()),
            Primitive::Float(Float::F16) => "f16".into(),
            Primitive::Float(Float::F16B) => "bf16".into(),
            Primitive::Float(Float::F32) => "f32".into(),
            Primitive::Float(Float::F64) => "f64".into(),
            Primitive::Float(Float::F128) => "f128".into(),
            Primitive::Float(_) => return None,
            Primitive::Pointer(_) => "!llvm.ptr".into(),
        })
    }

    /// 标量在内存里的 llvm 类型：bool 占一个字节，是 `i8`
    pub(crate) fn mem_ty(&self, s: Scalar) -> Option<String> {
        match s.primitive() {
            Primitive::Bool => Some("i8".into()),
            _ => self.imm_ty(s),
        }
    }
}
