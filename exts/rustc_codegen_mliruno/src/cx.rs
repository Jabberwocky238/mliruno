//! 布局查询用的上下文：单态化完成后的类型，一律用 `fully_monomorphized` 的类型环境。

use rustc_abi::{Float, HasDataLayout, Primitive, Scalar, TargetDataLayout};
use rustc_abi::BackendRepr;
use rustc_middle::ty::layout::{HasTyCtxt, HasTypingEnv, LayoutError, LayoutOf, LayoutOfHelpers, TyAndLayout};
use rustc_middle::ty::{Ty, TyCtxt, TypingEnv};
use rustc_span::Span;

use mliruno::context::{Attr, AttrData, Context, Dim, FloatKind, ShapedKind, Sym, Ty as IrTy, TypeData, TypeTrait};
use mliruno::format::dialects::llvm::{LlvmArray, LlvmFunc, LlvmPtr, LlvmStruct};
use mliruno::format::{ApFloat, ApInt, Const, Scalar as ConstVal};
use rustc_data_structures::marker::IntoDynSyncSend;

/// `'tcx`：rustc 的数据；`'c`：建 IR 用的上下文
#[derive(Clone, Copy)]
pub(crate) struct Cx<'tcx, 'c> {
    pub(crate) tcx: TyCtxt<'tcx>,
    /// 类型、属性驻留在这里；各函数并行翻译时共用
    ctx: IntoDynSyncSend<&'c Context>,
}

/// 建 IR 的类型与属性
impl<'tcx, 'c> Cx<'tcx, 'c> {
    pub(crate) fn new(tcx: TyCtxt<'tcx>, ctx: &'c Context) -> Self {
        Self { tcx, ctx: IntoDynSyncSend(ctx) }
    }

    pub(crate) fn ctx(&self) -> &'c Context {
        self.ctx.0
    }

    pub(crate) fn int(&self, width: u32) -> IrTy {
        self.ctx().int(width)
    }

    /// 整数类型的位宽；不是整数为 `None`
    pub(crate) fn int_width(&self, t: IrTy) -> Option<u32> {
        match self.ctx().ty_data(t) {
            TypeData::Integer { width, .. } => Some(*width),
            _ => None,
        }
    }

    pub(crate) fn vector(&self, dims: &[i64], elem: IrTy) -> IrTy {
        self.ctx().vector(dims, elem)
    }

    /// `!llvm.ptr`
    pub(crate) fn ptr(&self) -> IrTy {
        LlvmPtr::default().ty(self.ctx())
    }

    /// `!llvm.array<n x i8>`
    pub(crate) fn bytes(&self, n: usize) -> IrTy {
        LlvmArray { len: n as u64, elem: IrTy::I8 }.ty(self.ctx())
    }

    /// `!llvm.struct<packed (..)>`
    pub(crate) fn packed(&self, elems: &[IrTy]) -> IrTy {
        LlvmStruct { packed: true, fields: Some(elems.to_vec()), ..Default::default() }.ty(self.ctx())
    }

    /// 标量对 `!llvm.struct<(a, b)>`
    pub(crate) fn pair(&self, a: IrTy, b: IrTy) -> IrTy {
        LlvmStruct { fields: Some(vec![a, b]), ..Default::default() }.ty(self.ctx())
    }

    /// 函数类型 `!llvm.func<ret (params)>`，没有返回值是 `void`
    pub(crate) fn func_type(&self, params: &[IrTy], result: Option<IrTy>) -> IrTy {
        LlvmFunc { inputs: params.to_vec(), result, variadic: false }.ty(self.ctx())
    }

    /// 变参函数的类型 `!llvm.func<ret (fixed, ...)>`：变参调用靠它知道哪些是固定参数
    pub(crate) fn variadic_type(&self, fixed: &[IrTy], result: Option<IrTy>) -> IrTy {
        LlvmFunc { inputs: fixed.to_vec(), result, variadic: true }.ty(self.ctx())
    }

    pub(crate) fn sym(&self, s: &str) -> Sym {
        self.ctx().sym(s)
    }

    pub(crate) fn type_attr(&self, t: IrTy) -> Attr {
        self.ctx().attr(AttrData::Type(t))
    }

    pub(crate) fn bool_attr(&self, b: bool) -> Attr {
        self.ctx().attr(AttrData::Bool(b))
    }

    pub(crate) fn str_attr(&self, s: &str) -> Attr {
        self.ctx().attr(AttrData::Str { text: self.sym(s), ty: None })
    }

    /// 符号引用 `@sym`
    pub(crate) fn sym_attr(&self, sym: &str) -> Attr {
        self.ctx().attr(AttrData::SymbolRef([self.sym(sym)].into()))
    }

    /// 各项一个字典的数组（参数、返回值的属性）
    pub(crate) fn dicts(&self, ds: Vec<Vec<(Sym, Attr)>>) -> Attr {
        self.ctx().attr(AttrData::Array(ds.into_iter().map(|d| self.ctx().attr(AttrData::Dict(d.into()))).collect()))
    }

    /// 整数属性 `n : iW`
    pub(crate) fn int_attr(&self, n: i128, width: u32) -> Attr {
        ApInt::new(width, n).attr(self.ctx(), self.int(width))
    }

    pub(crate) fn float_attr(&self, v: ApFloat, ty: IrTy) -> Attr {
        v.attr(self.ctx(), ty)
    }

    /// 浮点类型 `ty`、位型为 `bits` 的常量属性。只给 ApFloat 装不下的宽浮点（f128）用
    pub(crate) fn float_bits_attr(&self, bits: u128, ty: IrTy) -> Attr {
        let &TypeData::Float(kind) = self.ctx().ty_data(ty) else { unreachable!("浮点类型的位型") };
        self.ctx().attr(AttrData::Float { kind, bits: [bits as u64, (bits >> 64) as u64], ty: Some(ty) })
    }

    /// `array<iW: ..>`
    pub(crate) fn dense_array(&self, width: u32, values: &[i128]) -> Attr {
        self.ctx().attr(AttrData::DenseArray { elem: self.int(width), values: values.iter().map(|&v| v as i64).collect() })
    }

    /// 字节 → `dense<[..]> : tensor<Nxi8>`
    pub(crate) fn dense_bytes(&self, bytes: &[u8]) -> Attr {
        let values = bytes.iter().map(|&b| ConstVal::Int(ApInt::new(8, i128::from(b as i8)))).collect();
        let ty = self.ctx().ty(TypeData::Shaped { kind: ShapedKind::Tensor, shape: Some([Dim::Static(bytes.len() as i64)].into()), elem: IrTy::I8, extras: Default::default() });
        Const { ty, values, elements: true }.into_attr(self.ctx())
    }
}

impl<'tcx> LayoutOfHelpers<'tcx> for Cx<'tcx, '_> {
    fn handle_layout_err(&self, err: LayoutError<'tcx>, span: Span, ty: Ty<'tcx>) -> ! {
        self.tcx.dcx().span_fatal(span, format!("mliruno: 取不到 `{ty}` 的布局: {err}"))
    }
}

impl<'tcx> HasTyCtxt<'tcx> for Cx<'tcx, '_> {
    fn tcx(&self) -> TyCtxt<'tcx> {
        self.tcx
    }
}

impl<'tcx> HasTypingEnv<'tcx> for Cx<'tcx, '_> {
    fn typing_env(&self) -> TypingEnv<'tcx> {
        TypingEnv::fully_monomorphized()
    }
}

impl HasDataLayout for Cx<'_, '_> {
    fn data_layout(&self) -> &TargetDataLayout {
        &self.tcx.data_layout
    }
}

impl Cx<'_, '_> {
    /// 指针宽度的整数类型（`usize` / `isize`）
    pub(crate) fn isize_ty(&self) -> IrTy {
        self.int(self.tcx.data_layout.pointer_size().bits() as u32)
    }

    /// 标量作为 SSA 值时的 llvm 类型：bool 是 `i1`
    pub(crate) fn imm_ty(&self, s: Scalar) -> Option<IrTy> {
        Some(match s.primitive() {
            Primitive::Bool => IrTy::I1,
            Primitive::Int(i, _) => self.int(i.size().bits() as u32),
            Primitive::Float(Float::F16) => IrTy::F16,
            Primitive::Float(Float::F16B) => IrTy::BF16,
            Primitive::Float(Float::F32) => IrTy::F32,
            Primitive::Float(Float::F64) => IrTy::F64,
            Primitive::Float(Float::F128) => self.ctx().ty(TypeData::Float(FloatKind::F128)),
            Primitive::Float(_) => return None,
            Primitive::Pointer(_) => self.ptr(),
        })
    }

    /// 标量在内存里的 llvm 类型：bool 占一个字节，是 `i8`
    pub(crate) fn mem_ty(&self, s: Scalar) -> Option<IrTy> {
        match s.primitive() {
            Primitive::Bool => Some(IrTy::I8),
            _ => self.imm_ty(s),
        }
    }
}

impl<'tcx> Cx<'tcx, '_> {
    pub(crate) fn size_of(&self, ty: Ty<'tcx>) -> u64 {
        self.layout_of(ty).size.bytes()
    }

    /// 本后端的调用约定（见 function.rs 开头）：形参类型与返回类型；有不认识的标量返回 `None`
    pub(crate) fn lower_sig(
        &self,
        args: impl Iterator<Item = TyAndLayout<'tcx>>,
        ret: TyAndLayout<'tcx>,
    ) -> Option<(Vec<IrTy>, Option<IrTy>)> {
        let mut params = Vec::new();
        let ret = if ret.is_zst() {
            None
        } else {
            match ret.backend_repr {
                BackendRepr::Scalar(s) => Some(self.imm_ty(s)?),
                BackendRepr::ScalarPair { a, b, .. } => {
                    Some(self.pair(self.imm_ty(a)?, self.imm_ty(b)?))
                }
                _ => {
                    params.push(self.ptr());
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
                _ => params.push(self.ptr()),
            }
        }
        Some((params, ret))
    }
}
