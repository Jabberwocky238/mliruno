//! pass 层建常量（12.17.4-2）：新建常量是 [`Rewriter`] 上的方法；常量查询是 mlirformat 的 [`ConstQuery`]。所有 pass 只经这两处，不各写一份。

use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, AttrTrait, Context, Dim, ShapedKind, Sym, Ty, TypeData, ValueId};
use mlirformat::{AffineMap, Shaped};
use mlirformat::dialects::{arith, llvm, ub};
use mlircontext::At;

use crate::rewriter::{Listen, Rewriter};

/// 常量查询在数据层（mlirformat），这里只取个短路径
pub(crate) use mlirformat::ConstQuery;

/// 在 [`Context`] 上建常用的类型与属性
pub(crate) trait CtxBuild {
    /// 按各字段建形状类型：改一个形状类型时写 `ctx.shaped(Shaped { elem, ..s })`
    fn shaped(&self, s: Shaped<'_>) -> Ty;

    /// 有秩张量；动态维为 [`Shaped::DYNAMIC`]
    fn tensor(&self, dims: &[i64], elem: Ty) -> Ty;

    /// 向量；`scalable` 为真的维是可伸缩的，没写的不是
    fn scalable_vector(&self, dims: &[i64], scalable: &[bool], elem: Ty) -> Ty;

    /// 整数属性；类型是 `i1` 时为 `true` / `false`
    fn integer(&self, v: i128, ty: Ty) -> Attr;

    /// `array<i<width>: ..>`；放不进 `i64` 的取上限
    fn dense_array<T: Copy>(&self, width: u32, v: &[T]) -> Attr
    where
        i64: TryFrom<T>;

    /// `array<i64: ..>`
    fn dense_i64(&self, v: &[i64]) -> Attr;

    /// 不带类型的整数的数组 `[1, 2]`
    fn int_array(&self, v: &[i64]) -> Attr;

    /// 字符串属性
    fn str_attr(&self, s: &str) -> Attr;

    /// 各项一个字典的数组（函数参数、结果的属性）；都是空的时没有
    fn dicts(&self, ds: Vec<Vec<(Sym, Attr)>>) -> Option<Attr>;

    /// `#ub.poison`
    fn is_poison(&self, a: Attr) -> bool;

    /// 1 到 64 位整数类型的位宽
    fn scalar_int_width(&self, t: Ty) -> Option<u32>;

    /// 各维都是静态（也不可伸缩）时的形状
    fn static_shape(&self, t: Ty) -> Option<Vec<i64>>;

    /// 顶层符号引用 `@name`
    fn symbol_ref(&self, name: &str) -> Attr;

    /// 没有值的具名属性
    fn unit_attr(&self, name: &str) -> (Sym, Attr);

    /// 仿射映射的数组（`indexing_maps`）
    fn affine_maps(&self, ms: &[AffineMap]) -> Attr;

    /// 向量类型的（各维长度，各维是否可伸缩）
    fn vector_shape(&self, t: Ty) -> Option<(Vec<i64>, Vec<bool>)>;
}

impl CtxBuild for Context {
    fn tensor(&self, dims: &[i64], elem: Ty) -> Ty {
        self.ty(TypeData::Shaped { kind: ShapedKind::Tensor, shape: Some(dims.iter().map(|&d| Shaped::dim(d)).collect()), elem, extras: Default::default() })
    }

    fn scalable_vector(&self, dims: &[i64], scalable: &[bool], elem: Ty) -> Ty {
        let dim = |(i, &n): (usize, &i64)| if scalable.get(i) == Some(&true) { Dim::Scalable(n) } else { Dim::Static(n) };
        self.ty(TypeData::Shaped { kind: ShapedKind::Vector, shape: Some(dims.iter().enumerate().map(dim).collect()), elem, extras: Default::default() })
    }

    fn shaped(&self, s: Shaped<'_>) -> Ty {
        self.ty(TypeData::Shaped { kind: s.kind, shape: s.shape.map(Into::into), elem: s.elem, extras: s.extras.into() })
    }

    fn integer(&self, v: i128, ty: Ty) -> Attr {
        self.attr(if self.ty_data(ty).is_int(1) { AttrData::Bool(v != 0) } else { AttrData::int(v, Some(ty)) })
    }

    fn dense_array<T: Copy>(&self, width: u32, v: &[T]) -> Attr
    where
        i64: TryFrom<T>,
    {
        self.attr(AttrData::DenseArray { elem: self.int(width), values: v.iter().map(|&x| i64::try_from(x).unwrap_or(i64::MAX)).collect() })
    }

    fn dense_i64(&self, v: &[i64]) -> Attr {
        self.dense_array(64, v)
    }

    fn int_array(&self, v: &[i64]) -> Attr {
        self.attr(AttrData::Array(v.iter().map(|&value| self.attr(AttrData::Int { value, ty: None })).collect()))
    }

    fn str_attr(&self, s: &str) -> Attr {
        self.attr(AttrData::Str { text: self.sym(s), ty: None })
    }

    fn dicts(&self, ds: Vec<Vec<(Sym, Attr)>>) -> Option<Attr> {
        ds.iter().any(|d| !d.is_empty()).then(|| self.attr(AttrData::Array(ds.into_iter().map(|d| self.attr(AttrData::Dict(d.into()))).collect())))
    }

    fn is_poison(&self, a: Attr) -> bool {
        ub::PoisonAttr::of(a, self).is_some()
    }

    fn scalar_int_width(&self, t: Ty) -> Option<u32> {
        match self.ty_data(t) {
            TypeData::Integer { width: width @ 1..=64, .. } => Some(*width),
            _ => None,
        }
    }

    fn static_shape(&self, t: Ty) -> Option<Vec<i64>> {
        Shaped::of(t, self)?.shape?.iter().map(|d| if let Dim::Static(n) = d { Some(*n) } else { None }).collect()
    }

    fn symbol_ref(&self, name: &str) -> Attr {
        self.attr(AttrData::SymbolRef([self.sym(name)].into()))
    }

    fn unit_attr(&self, name: &str) -> (Sym, Attr) {
        (self.sym(name), self.attr(AttrData::Unit))
    }

    fn affine_maps(&self, ms: &[AffineMap]) -> Attr {
        self.attr(AttrData::Array(ms.iter().map(|m| m.attr(self)).collect()))
    }

    fn vector_shape(&self, t: Ty) -> Option<(Vec<i64>, Vec<bool>)> {
        let s = Shaped::vector(t, self)?;
        let dims = s.shape.as_ref()?;
        Some((dims.iter().map(Shaped::dim_len).collect(), dims.iter().map(|d| matches!(d, Dim::Scalable(_))).collect()))
    }
}

/// 函数的参数与结果类型
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Signature {
    pub(crate) inputs: Vec<Ty>,
    pub(crate) results: Vec<Ty>,
}

impl Signature {
    /// `t` 是函数类型时
    pub(crate) fn of(ctx: &Context, t: Ty) -> Option<Self> {
        match ctx.ty_data(t) {
            TypeData::Function { inputs, results } => Some(Self { inputs: inputs.to_vec(), results: results.to_vec() }),
            _ => None,
        }
    }

    pub(crate) fn ty(&self, ctx: &Context) -> Ty {
        ctx.ty(TypeData::Function { inputs: self.inputs.clone().into(), results: self.results.clone().into() })
    }
}

/// 新建常量
impl<L: Listen> Rewriter<'_, '_, L> {
    /// `arith.constant k : index`
    pub(crate) fn index_const(&mut self, ctx: &Context, k: i64, at: At) -> ValueId {
        self.new_value(&arith::Constant { value: ctx.integer(i128::from(k), Ty::INDEX), result: Ty::INDEX, ..Default::default() }, at)
    }

    /// `arith.constant k : i<w>`（`i1` 写成 `true` / `false`）
    pub(crate) fn int_const(&mut self, ctx: &Context, w: u32, k: i64, at: At) -> ValueId {
        let ty = ctx.int(w);
        self.new_value(&arith::Constant { value: ctx.integer(i128::from(k), ty), result: ty, ..Default::default() }, at)
    }

    /// `llvm.mlir.constant`：`w` 位整数常量，值取位模式 `v` 的低 `w` 位，按有符号写；`i1` 写成 `true` / `false`
    /// （各 pass 建 llvm 整数常量只经这一处）
    pub(crate) fn llvm_const_bits(&mut self, ctx: &Context, w: u32, v: u64, at: At) -> ValueId {
        let ty = ctx.int(w);
        let low = if w >= 64 { v } else { v & ((1u64 << w) - 1) };
        let value = if w == 1 {
            ctx.attr(AttrData::Bool(low & 1 == 1))
        } else {
            let signed = if w >= 64 { low as i64 } else { ((low << (64 - w)) as i64) >> (64 - w) };
            ctx.attr(AttrData::int(i128::from(signed), Some(ty)))
        };
        self.new_value(&llvm::ConstantOp { value, res: ty, ..Default::default() }, at)
    }
}

/// 把 `v` 截到 `w` 位再按有符号解释（`i1` 按无符号：0 / 1）
pub(crate) const fn normalize(v: i64, w: u32) -> i64 {
    if w >= 64 {
        v
    } else if w == 1 {
        v & 1
    } else {
        (v << (64 - w)) >> (64 - w)
    }
}

/// `dense<..>` 原文里的一个整数（`42`、`-1`、`0x10`）
fn parse_int(lit: &str) -> Option<i64> {
    let lit = lit.trim();
    let (neg, body) = lit.strip_prefix('-').map_or((false, lit), |b| (true, b));
    let v = if let Some(h) = body.strip_prefix("0x").or_else(|| body.strip_prefix("0X")) {
        u64::from_str_radix(h, 16).ok()? as i64
    } else {
        body.parse::<u64>().ok()? as i64
    };
    Some(if neg { v.wrapping_neg() } else { v })
}

/// `case_values`（`dense<[1, 2]> : vector<2xi32>`；元素多时常量层写成 `dense<"0x..">`，各元素的小端字节）里的整数
pub(crate) fn case_values(ctx: &Context, a: &Option<Attr>) -> Option<Vec<i64>> {
    let &Some(a) = a else { return Some(Vec::new()) };
    // 带类型的稠密常量（十进制列表与十六进制）都由常量层读，同它写出时的约定。只读不宽于 64 位的元素：`ints` 把每个元素
    // 截成 i64，i128 的 case 会被截错（probe switch128 回归）；宽的照旧（十进制超出 i64 时读不出，留给 `case_values_wide`）
    let narrow = matches!(ctx.attr_data(a), AttrData::Builtin { ty: Some(t), .. } if Shaped::int_width_of(ctx.elem(*t), ctx).is_some_and(|(w, _)| w <= 64));
    if narrow && let Some(c) = mlirformat::Const::of(ctx, a) {
        return c.ints(ctx);
    }
    let body = match ctx.attr_data(a) {
        AttrData::Builtin { body, .. } => ctx.sym_str(*body),
        AttrData::DenseArray { values, .. } => return Some(values.to_vec()),
        _ => return None,
    };
    body.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-'))
        .filter(|s| !s.is_empty() && *s != "dense")
        .map(parse_int)
        .collect()
}

/// `i128` 的 `case_values`（`dense<[...]>` 里的十进制，超出 64 位）
pub(crate) fn case_values_wide(ctx: &Context, a: &Option<Attr>) -> Option<Vec<i128>> {
    let Some(AttrData::Builtin { body, .. }) = a.map(|x| ctx.attr_data(x)) else { return a.is_none().then(Vec::new) };
    ctx.sym_str(*body).split(|c: char| !(c.is_ascii_alphanumeric() || c == '-'))
        .filter(|s| !s.is_empty() && *s != "dense")
        .map(|s| s.parse::<i128>().ok())
        .collect()
}
