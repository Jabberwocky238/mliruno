//! 布局查询用的上下文：单态化完成后的类型，一律用 `fully_monomorphized` 的类型环境。

use rustc_abi::{Float, HasDataLayout, Primitive, Scalar, TargetDataLayout};
use rustc_abi::BackendRepr;
use rustc_middle::ty::layout::{HasTyCtxt, HasTypingEnv, LayoutError, LayoutOf, LayoutOfHelpers, TyAndLayout};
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

impl<'tcx> Cx<'tcx> {
    pub(crate) fn size_of(&self, ty: Ty<'tcx>) -> u64 {
        self.layout_of(ty).size.bytes()
    }

    /// 本后端的调用约定（见 function.rs 开头）：形参类型与返回类型；有不认识的标量返回 `None`
    pub(crate) fn lower_sig(
        &self,
        args: impl Iterator<Item = TyAndLayout<'tcx>>,
        ret: TyAndLayout<'tcx>,
    ) -> Option<(Vec<String>, Option<String>)> {
        let mut params = Vec::new();
        let ret = if ret.is_zst() {
            None
        } else {
            match ret.backend_repr {
                BackendRepr::Scalar(s) => Some(self.imm_ty(s)?),
                BackendRepr::ScalarPair { a, b, .. } => {
                    Some(format!("!llvm.struct<({}, {})>", self.imm_ty(a)?, self.imm_ty(b)?))
                }
                _ => {
                    params.push("!llvm.ptr".to_string());
                    None
                }
            }
        };
        for l in args {
            if l.is_zst() {
                continue;
            }
            match l.backend_repr {
                BackendRepr::Scalar(s) => params.push(self.imm_ty(s)?),
                BackendRepr::ScalarPair { a, b, .. } => {
                    params.push(self.imm_ty(a)?);
                    params.push(self.imm_ty(b)?);
                }
                _ => params.push("!llvm.ptr".to_string()),
            }
        }
        Some((params, ret))
    }
}
