//! 有形状的类型（tensor / memref / vector）的内容，从句柄借出。

use alloc::boxed::Box;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrTrait, Dim, Context, ShapedKind, Signedness, Ty, TypeData, AttrData};

use crate::{AffineBin, AffineExpr, AffineMap, StridedLayout};

/// 一个有形状的类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Shaped<'t> {
    pub kind: ShapedKind,
    /// 无秩为 `None`
    pub shape: Option<&'t [Dim]>,
    pub elem: Ty,
    /// 布局、内存空间、编码
    pub extras: &'t [Attr],
}

impl<'t> Shaped<'t> {
    /// 各维、步长、偏移用整数表示时，动态的那个值（MLIR `ShapedType::kDynamic`）
    pub const DYNAMIC: i64 = i64::MIN;

    /// 一维的整数表示：可伸缩的取最小长度，动态的为 [`Self::DYNAMIC`]
    pub fn dim_len(d: &Dim) -> i64 {
        match d {
            Dim::Static(n) | Dim::Scalable(n) => *n,
            Dim::Dynamic => Self::DYNAMIC,
        }
    }

    /// 整数表示成的一维，与 [`Self::dim_len`] 相对（不会得到可伸缩的）
    pub fn dim(n: i64) -> Dim {
        if n == Self::DYNAMIC { Dim::Dynamic } else { Dim::Static(n) }
    }

    /// 从句柄取出；没有形状的为 `None`
    pub fn of(t: Ty, ctx: &'t Context) -> Option<Self> {
        match ctx.ty_data(t) {
            TypeData::Shaped { kind, shape, elem, extras } => Some(Self { kind: *kind, shape: shape.as_deref(), elem: *elem, extras }),
            _ => None,
        }
    }

    fn of_kind(t: Ty, kind: ShapedKind, ctx: &'t Context) -> Option<Self> {
        Self::of(t, ctx).filter(|s| s.kind == kind)
    }

    /// memref（有秩、无秩都算）
    pub fn memref(t: Ty, ctx: &'t Context) -> Option<Self> {
        Self::of_kind(t, ShapedKind::MemRef, ctx)
    }

    /// tensor（有秩、无秩都算）
    pub fn tensor(t: Ty, ctx: &'t Context) -> Option<Self> {
        Self::of_kind(t, ShapedKind::Tensor, ctx)
    }

    pub fn vector(t: Ty, ctx: &'t Context) -> Option<Self> {
        Self::of_kind(t, ShapedKind::Vector, ctx)
    }

    /// 定长的一维向量 `vector<N x T>`：（道数，元素类型）
    pub fn fixed_vector(t: Ty, ctx: &Context) -> Option<(u64, Ty)> {
        let s = Shaped::vector(t, ctx)?;
        let [Dim::Static(n)] = s.shape? else { return None };
        Some((u64::try_from(*n).ok()?, s.elem))
    }

    /// 元素类型（没有形状的就是它自己）
    pub fn elem_of(t: Ty, ctx: &Context) -> Ty {
        ctx.elem(t)
    }

    /// 同形状的 `i1`：附加项照留；没有形状的就是 `i1`
    pub fn i1_like(t: Ty, ctx: &Context) -> Ty {
        match Shaped::of(t, ctx) {
            Some(s) => ctx.ty(TypeData::Shaped { kind: s.kind, shape: s.shape.map(Box::from), elem: Ty::I1, extras: s.extras.into() }),
            None => Ty::I1,
        }
    }

    /// 整数类型的位宽与符号，`index` 当 64 位无符号性
    pub fn int_width_of(t: Ty, ctx: &Context) -> Option<(u32, Signedness)> {
        match ctx.ty_data(t) {
            TypeData::Integer { signedness, width } => Some((*width, *signedness)),
            TypeData::Index => Some((64, Signedness::Signless)),
            _ => None,
        }
    }

    /// 换掉元素类型：形状不变，vector 不带附加项；没有形状的就是 `elem`
    pub fn with_elem(t: Ty, elem: Ty, ctx: &Context) -> Ty {
        let Some(s) = Shaped::of(t, ctx) else { return elem };
        let extras = if s.kind == ShapedKind::Vector { Box::default() } else { Box::from(s.extras) };
        ctx.ty(TypeData::Shaped { kind: s.kind, shape: s.shape.map(Box::from), elem, extras })
    }

    /// 元素的位宽（`index` 按 64）；元素不是整数、浮点为 `None`
    pub fn bit_width_of(t: Ty, ctx: &Context) -> Option<u32> {
        ctx.bit_width(t)
    }

    /// `t` 有秩时的各维
    pub fn dims_of(t: Ty, ctx: &Context) -> Option<Vec<i64>> {
        Shaped::of(t, ctx)?.dims()
    }

    /// 元素个数：没有形状的为 1，可伸缩维按最小长度；有动态维、无秩、放不下为 `None`
    pub fn count_of(t: Ty, ctx: &Context) -> Option<usize> {
        ctx.element_count(t)
    }

    /// 有秩时的各维
    pub fn dims(&self) -> Option<Vec<i64>> {
        Some(self.shape?.iter().map(Self::dim_len).collect())
    }

    pub fn rank(&self) -> Option<usize> {
        self.shape.map(<[Dim]>::len)
    }

    /// 布局（`strided<..>` / `affine_map<..>`）；没写为 `None`，即恒等布局
    pub fn layout(&self, ctx: &Context) -> Option<Attr> {
        self.extras.iter().copied().find(|&a| Shaped::is_layout(ctx, a))
    }

    /// 内存空间；没写为 `None`
    pub fn memory_space(&self, ctx: &Context) -> Option<Attr> {
        self.extras.iter().copied().find(|&a| !Shaped::is_layout(ctx, a))
    }

    /// `strided<..>` 布局
    pub fn strided(&self, ctx: &Context) -> Option<StridedLayout> {
        StridedLayout::of(self.layout(ctx)?, ctx)
    }

    /// 有秩 memref 的步长与偏移（MLIR `getStridesAndOffset`；动态的为 [`Self::DYNAMIC`]）。`strided<..>` 照写；没有布局或
    /// 恒等布局按行主序推（某维之后有动态大小则更外层步长动态）；单结果的线性 `affine_map` 按系数（乘符号的项为动态）；
    /// 其它布局与无秩为 `None`
    pub fn strides_and_offset(&self, ctx: &Context) -> Option<(Vec<i64>, i64)> {
        let shape = self.shape?;
        if let Some(l) = self.layout(ctx).filter(|&l| !AffineMap::is_identity_attr(ctx, l)) {
            if let Some(s) = self.strided(ctx) {
                return Some((s.strides, s.offset));
            }
            let map = AffineMap::of(l, ctx)?;
            let [e] = &map.results[..] else { return None };
            if map.dims as usize != shape.len() {
                return None;
            }
            let (mut strides, mut offset) = (vec![0; shape.len()], 0);
            Shaped::linear_terms(&e.simplify(map.dims, map.syms), &mut strides, &mut offset)?;
            return Some((strides, offset));
        }
        let mut strides = vec![0; shape.len()];
        let mut acc = 1i64;
        for (stride, d) in strides.iter_mut().zip(shape).rev() {
            *stride = acc;
            acc = match d {
                Dim::Static(n) if acc != Shaped::DYNAMIC => acc.checked_mul(*n).unwrap_or(Shaped::DYNAMIC),
                _ => Shaped::DYNAMIC,
            };
        }
        Some((strides, 0))
    }

    /// 各维都是静态大小（可伸缩的不算）
    pub fn is_static(&self) -> bool {
        self.shape.is_some_and(|d| d.iter().all(|x| matches!(x, Dim::Static(_))))
    }
}

impl Shaped<'_> {
    /// 线性布局表达式的各项累加进步长与偏移：`d_i`、`d_i * c`、`d_i * s_j`（动态）、常量、符号（动态偏移）；其它形式为 `None`
    fn linear_terms(e: &AffineExpr, strides: &mut [i64], offset: &mut i64) -> Option<()> {
        let add = |acc: &mut i64, v: i64| *acc = if *acc == Shaped::DYNAMIC || v == Shaped::DYNAMIC { Shaped::DYNAMIC } else { *acc + v };
        let factor = |x: &AffineExpr| match x {
            AffineExpr::Const(c) => Some(*c),
            AffineExpr::Sym(_) => Some(Shaped::DYNAMIC),
            _ => None,
        };
        match e {
            AffineExpr::Bin(AffineBin::Add, l, r) => {
                Shaped::linear_terms(l, strides, offset)?;
                Shaped::linear_terms(r, strides, offset)
            }
            AffineExpr::Dim(d) => Some(add(strides.get_mut(*d as usize)?, 1)),
            AffineExpr::Const(c) => Some(add(offset, *c)),
            AffineExpr::Sym(_) => Some(add(offset, Shaped::DYNAMIC)),
            AffineExpr::Bin(AffineBin::Mul, l, r) => match (&**l, &**r) {
                (AffineExpr::Dim(d), f) | (f, AffineExpr::Dim(d)) => Some(add(strides.get_mut(*d as usize)?, factor(f)?)),
                (a, b) => {
                    factor(a)?;
                    factor(b)?;
                    Some(add(offset, Shaped::DYNAMIC))
                }
            },
            _ => None,
        }
    }
}

/// 附加属性的种类
impl Shaped<'_> {
    /// 布局属性：`strided<..>`、`affine_map<..>`
    pub(crate) fn is_layout(ctx: &Context, a: Attr) -> bool {
        matches!(ctx.attr_data(a), AttrData::Builtin { name, .. } if matches!(ctx.sym_str(*name), "strided" | "affine_map"))
    }
}
