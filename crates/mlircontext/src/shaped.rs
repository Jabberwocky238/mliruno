//! 有形状类型的视图（MLIR `ShapedType` / `MemRefType` / `VectorType` / `TensorType`）与 memref 的布局。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::{AffineBin as Bin, AffineExpr, AffineMap, Attribute, Dim, Shaped, ShapedKind, Str, Type};

/// [`MemRefType`](crate::MemRefType)、[`VectorType`](crate::VectorType)、[`TensorType`](crate::TensorType) 共有的查询
pub trait ShapedType<'s, 'a: 's> {
    /// 视图借用的 `Shaped`
    fn shaped(&self) -> &'s Shaped<'a>;

    /// 各维（无秩时为 `None`）
    #[inline]
    fn shape(&self) -> Option<&'s [Dim]> {
        self.shaped().shape.as_deref()
    }

    /// 各维的长度（动态维为 `i64::MIN`，同 [`Shaped::dims`]；无秩时为 `None`）
    #[inline]
    fn dims(&self) -> Option<alloc::vec::Vec<i64>> {
        self.shaped().dims()
    }

    /// 秩（无秩时为 `None`）
    #[inline]
    fn rank(&self) -> Option<usize> {
        self.shape().map(<[Dim]>::len)
    }

    /// 有秩
    #[inline]
    fn has_rank(&self) -> bool {
        self.shape().is_some()
    }

    /// 各维都是静态的（有秩且没有动态维）
    #[inline]
    fn has_static_shape(&self) -> bool {
        self.shape().is_some_and(|s| !s.iter().any(|d| matches!(d, Dim::Dynamic)))
    }

    /// 元素类型
    #[inline]
    fn elem(&self) -> &'s Type<'a> {
        &self.shaped().elem
    }
}

/// memref 类型的视图：`MemRefType::try_from(&ty)` 相当于 MLIR 的 `dyn_cast<BaseMemRefType>`（有秩、无秩都算）
#[derive(Debug, Clone, Copy)]
pub struct MemRefType<'s, 'a> {
    shaped: &'s Shaped<'a>,
}

impl<'s, 'a> TryFrom<&'s Type<'a>> for MemRefType<'s, 'a> {
    type Error = ();

    #[inline]
    fn try_from(t: &'s Type<'a>) -> Result<Self, ()> {
        match t {
            Type::Shaped(s) if s.kind == ShapedKind::MemRef => Ok(Self { shaped: s }),
            _ => Err(()),
        }
    }
}

impl<'s, 'a> ShapedType<'s, 'a> for MemRefType<'s, 'a> {
    #[inline]
    fn shaped(&self) -> &'s Shaped<'a> {
        self.shaped
    }
}

impl<'s, 'a> MemRefType<'s, 'a> {
    /// 布局属性（`strided<..>` / `affine_map<..>`；没写为 `None`，即恒等布局）
    #[inline]
    pub fn layout(&self) -> Option<&'s Attribute<'a>> {
        self.shaped.layout()
    }

    /// `strided<..>` 布局
    #[inline]
    pub fn strided(&self) -> Option<StridedLayout> {
        self.shaped.strided()
    }

    /// 内存空间（没写为 `None`）
    #[inline]
    pub fn memory_space(&self) -> Option<&'s Attribute<'a>> {
        self.shaped.memory_space()
    }

    /// 线性布局表达式的各项累加进步长与偏移：`d_i`、`d_i * c`、`d_i * s_j`（动态）、常量、符号（动态偏移）；其它形式为 `None`
    fn linear_terms(e: &AffineExpr, strides: &mut [i64], offset: &mut i64) -> Option<()> {
        let add = |acc: &mut i64, v: i64| *acc = if *acc == Dim::DYNAMIC || v == Dim::DYNAMIC { Dim::DYNAMIC } else { *acc + v };
        match e {
            AffineExpr::Bin(Bin::Add, l, r) => {
                Self::linear_terms(l, strides, offset)?;
                Self::linear_terms(r, strides, offset)
            }
            AffineExpr::Dim(d) => Some(add(strides.get_mut(*d as usize)?, 1)),
            AffineExpr::Const(c) => Some(add(offset, *c)),
            AffineExpr::Sym(_) => Some(add(offset, Dim::DYNAMIC)),
            AffineExpr::Bin(Bin::Mul, l, r) => {
                let factor = |x: &AffineExpr| match x {
                    AffineExpr::Const(c) => Some(*c),
                    AffineExpr::Sym(_) => Some(Dim::DYNAMIC),
                    _ => None,
                };
                match (&**l, &**r) {
                    (AffineExpr::Dim(d), f) | (f, AffineExpr::Dim(d)) => Some(add(strides.get_mut(*d as usize)?, factor(f)?)),
                    (a, b) => {
                        factor(a)?;
                        factor(b)?;
                        Some(add(offset, Dim::DYNAMIC))
                    }
                }
            }
            _ => None,
        }
    }

    /// MLIR `getStridesAndOffset`：有秩 memref 的步长与偏移（动态的为 `Dim::DYNAMIC`）。`strided<..>` 照写；
    /// 没有布局或恒等布局按行主序推（某维之后有动态大小则更外层步长动态）；单结果的线性 `affine_map` 按系数
    /// （乘符号的项为动态）；其它布局与无秩为 `None`
    pub fn strides_and_offset(&self) -> Option<(Vec<i64>, i64)> {
        let shape = self.shape()?;
        if let Some(l) = self.layout().filter(|l| !l.is_identity_map()) {
            if let Some(s) = self.strided() {
                return Some((s.strides, s.offset));
            }
            let map = AffineMap::try_from(l).ok()?;
            let [e] = &map.results[..] else { return None };
            if map.dims as usize != shape.len() {
                return None;
            }
            let mut strides = alloc::vec![0i64; shape.len()];
            let mut offset = 0i64;
            Self::linear_terms(&e.simplify(map.dims, map.syms), &mut strides, &mut offset)?;
            return Some((strides, offset));
        }
        let mut strides = alloc::vec![0; shape.len()];
        let mut acc = 1i64;
        for (i, d) in shape.iter().enumerate().rev() {
            strides[i] = acc;
            acc = match (acc, d) {
                (Dim::DYNAMIC, _) | (_, Dim::Dynamic | Dim::Scalable(_)) => Dim::DYNAMIC,
                (a, Dim::Static(n)) => a.checked_mul(*n).unwrap_or(Dim::DYNAMIC),
            };
        }
        Some((strides, 0))
    }
}

/// vector 类型的视图：`VectorType::try_from(&ty)` 相当于 MLIR 的 `dyn_cast<VectorType>`
#[derive(Debug, Clone, Copy)]
pub struct VectorType<'s, 'a> {
    shaped: &'s Shaped<'a>,
}

impl<'s, 'a> TryFrom<&'s Type<'a>> for VectorType<'s, 'a> {
    type Error = ();

    #[inline]
    fn try_from(t: &'s Type<'a>) -> Result<Self, ()> {
        match t {
            Type::Shaped(s) if s.kind == ShapedKind::Vector => Ok(Self { shaped: s }),
            _ => Err(()),
        }
    }
}

impl<'s, 'a> ShapedType<'s, 'a> for VectorType<'s, 'a> {
    #[inline]
    fn shaped(&self) -> &'s Shaped<'a> {
        self.shaped
    }
}

impl VectorType<'_, '_> {
    /// 有可伸缩维（`vector<[4]xf32>`）
    #[inline]
    pub fn is_scalable(&self) -> bool {
        self.shape().is_some_and(|s| s.iter().any(|d| matches!(d, Dim::Scalable(_))))
    }

    /// 各维是否可伸缩
    #[inline]
    pub fn scalable_dims(&self) -> alloc::vec::Vec<bool> {
        self.shape().map_or_else(alloc::vec::Vec::new, |s| s.iter().map(|d| matches!(d, Dim::Scalable(_))).collect())
    }
}

/// tensor 类型的视图：`TensorType::try_from(&ty)` 相当于 MLIR 的 `dyn_cast<TensorType>`（有秩、无秩都算）
#[derive(Debug, Clone, Copy)]
pub struct TensorType<'s, 'a> {
    shaped: &'s Shaped<'a>,
}

impl<'s, 'a> TryFrom<&'s Type<'a>> for TensorType<'s, 'a> {
    type Error = ();

    #[inline]
    fn try_from(t: &'s Type<'a>) -> Result<Self, ()> {
        match t {
            Type::Shaped(s) if s.kind == ShapedKind::Tensor => Ok(Self { shaped: s }),
            _ => Err(()),
        }
    }
}

impl<'s, 'a> ShapedType<'s, 'a> for TensorType<'s, 'a> {
    #[inline]
    fn shaped(&self) -> &'s Shaped<'a> {
        self.shaped
    }
}

impl<'s, 'a> TensorType<'s, 'a> {
    /// 编码属性（`tensor<4xf32, #enc>` 的 `#enc`；没写为 `None`）
    #[inline]
    pub fn encoding(&self) -> Option<&'s Attribute<'a>> {
        self.shaped.extras.first()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StridedLayout {
    pub strides: Vec<i64>,
    pub offset: i64,
}

impl StridedLayout {
    #[inline]
    pub fn is_identity(&self) -> bool {
        self.offset == 0 && matches!(self.strides[..], [] | [1])
    }
}

impl TryFrom<&Attribute<'_>> for StridedLayout {
    type Error = ();

    fn try_from(a: &Attribute<'_>) -> Result<Self, ()> {
        let Attribute::Builtin { name, body, .. } = a else { return Err(()) };
        if name != "strided" {
            return Err(());
        }
        let inner = body.trim().strip_prefix('<').and_then(|b| b.strip_suffix('>')).ok_or(())?;
        let (list, rest) = inner.split_once(']').ok_or(())?;
        let num = |t: &str| if t.trim() == "?" { Ok(Dim::DYNAMIC) } else { t.trim().parse().map_err(|_| ()) };
        let strides = list.trim_start().strip_prefix('[').ok_or(())?.split(',').filter(|t| !t.trim().is_empty()).map(num).collect::<Result<Vec<_>, ()>>()?;
        let offset = match rest.split_once("offset:") {
            Some((_, o)) => num(o)?,
            None => 0,
        };
        Ok(StridedLayout { strides, offset })
    }
}

impl From<StridedLayout> for Attribute<'_> {
    fn from(l: StridedLayout) -> Self {
        let num = |n: i64| if n == Dim::DYNAMIC { String::from("?") } else { format!("{n}") };
        let list = l.strides.iter().map(|n| num(*n)).collect::<Vec<_>>().join(", ");
        let body = if l.offset == 0 { format!("<[{list}]>") } else { format!("<[{list}], offset: {}>", num(l.offset)) };
        Attribute::Builtin { name: Str::Borrowed("strided"), body: Str::Owned(body), ty: None }
    }
}

impl Attribute<'_> {
    #[inline]
    pub fn is_layout(&self) -> bool {
        matches!(self, Attribute::Builtin { name, .. } if name == "strided" || name == "affine_map")
    }

    #[inline]
    pub fn is_identity_map(&self) -> bool {
        crate::AffineMap::try_from(self).is_ok_and(|m| m.is_identity())
    }
}

impl<'a> Shaped<'a> {
    #[inline]
    pub fn layout(&self) -> Option<&Attribute<'a>> {
        self.extras.iter().find(|a| a.is_layout())
    }

    #[inline]
    pub fn strided(&self) -> Option<StridedLayout> {
        StridedLayout::try_from(self.layout()?).ok()
    }

    #[inline]
    pub fn memory_space(&self) -> Option<&Attribute<'a>> {
        self.extras.iter().find(|a| !a.is_layout())
    }
}
