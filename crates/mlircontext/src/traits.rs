//! 结构化的类型与属性：与原始数据互转，和 [`Op`](crate::Op) 对 [`Operation`](crate::Operation) 的关系一样。
//! 只管"是什么、怎么互转"；行为不放在这里。

use crate::{Attr, AttrData, Interners, Ty, TypeData};

/// 结构化的方言类型（`!llvm.array<4 x i32>` 读成长度与元素类型）
pub trait TypeTrait: Sized {
    /// 所属方言的命名空间（`llvm.array` 的 `llvm`）
    const DIALECT: &str;
    /// 名字，不含方言前缀（`array`）
    const NAME: &str;

    /// 从类型的内容取出；不是本类型或参数不合法为 `None`
    fn from_type(t: &TypeData, itn: &Interners) -> Option<Self>;

    /// 类型的内容，与 [`from_type`](Self::from_type) 成对
    fn to_type(&self, itn: &Interners) -> TypeData;

    /// 从句柄取出
    #[inline]
    fn of(t: Ty, itn: &Interners) -> Option<Self> {
        Self::from_type(itn.ty_data(t), itn)
    }

    /// 驻留后的句柄
    #[inline]
    fn ty(&self, itn: &Interners) -> Ty {
        itn.ty(self.to_type(itn))
    }
}

/// 结构化的属性（`#llvm.linkage<internal>`、`affine_map<..>`）
pub trait AttrTrait: Sized {
    /// 所属方言的命名空间；内建属性为 `builtin`
    const DIALECT: &str;
    /// 名字，不含方言前缀
    const NAME: &str;

    /// 从属性的内容取出；不是本属性或参数不合法为 `None`
    fn from_attr(a: &AttrData, itn: &Interners) -> Option<Self>;

    /// 属性的内容，与 [`from_attr`](Self::from_attr) 成对
    fn to_attr(&self, itn: &Interners) -> AttrData;

    /// 从句柄取出
    #[inline]
    fn of(a: Attr, itn: &Interners) -> Option<Self> {
        Self::from_attr(itn.attr_data(a), itn)
    }

    /// 驻留后的句柄
    #[inline]
    fn attr(&self, itn: &Interners) -> Attr {
        itn.attr(self.to_attr(itn))
    }
}

#[cfg(test)]
mod tests {
    use alloc::boxed::Box;

    use super::*;

    /// `!t.array<len, elem>`
    #[derive(Debug, PartialEq)]
    struct Array {
        len: i64,
        elem: Ty,
    }

    impl TypeTrait for Array {
        const DIALECT: &str = "t";
        const NAME: &str = "array";

        fn from_type(t: &TypeData, itn: &Interners) -> Option<Self> {
            let TypeData::Extended { name, params } = t else { return None };
            let [len, elem] = **params else { return None };
            let AttrData::Type(elem) = *itn.attr_data(elem) else { return None };
            (itn.sym_str(*name) == "t.array").then_some(Self { len: itn.attr_data(len).as_i64()?, elem })
        }

        fn to_type(&self, itn: &Interners) -> TypeData {
            TypeData::Extended { name: itn.sym("t.array"), params: Box::from([itn.attr(AttrData::int(self.len.into(), None)), itn.attr(AttrData::Type(self.elem))]) }
        }
    }

    /// 互转成对；别的类型、同名而参数个数或种类不对的都读不出
    #[test]
    fn type_round_trips() {
        let itn = Interners::default();
        let a = Array { len: 4, elem: Ty::I32 };
        let t = a.ty(&itn);
        assert_eq!(Array::of(t, &itn), Some(a));
        assert_eq!(Array::of(Ty::I32, &itn), None);
        let made = |name: &str, params: &[Attr]| itn.ty(TypeData::Extended { name: itn.sym(name), params: Box::from(params) });
        let (four, elem) = (itn.attr(AttrData::int(4, None)), itn.attr(AttrData::Type(Ty::I32)));
        assert_eq!(made("t.array", &[four, elem]), t);
        assert_eq!(Array::of(made("t.vec", &[four, elem]), &itn), None);
        assert_eq!(Array::of(made("t.array", &[four]), &itn), None);
        assert_eq!(Array::of(made("t.array", &[elem, four]), &itn), None);
    }
}
