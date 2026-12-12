//! memref 类型的视图（MLIR `MemRefType` / `BaseMemRefType`）。

use alloc::vec::Vec;

use crate::{AffineBin as Bin, AffineExpr, AffineMap, Attribute, Dim, Shaped, ShapedKind, ShapedType, StridedLayout, Type};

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
