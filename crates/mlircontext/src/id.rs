//! op、值、块、region 的 id。高 32 位是段号加一、低 32 位是段内序号：分开构建的 IR 各用一段，合并时 id 不变。

use core::num::NonZeroU64;

/// 按段分配的 id
pub trait Id: Copy {
    /// 段号
    fn seg(self) -> u32;
    /// 段内序号
    fn index(self) -> u32;
    /// 段 `seg` 里的第 `index` 个
    fn at(seg: u32, index: u32) -> Self;
}

macro_rules! ids {
    ($($(#[$m:meta])* $id:ident;)*) => {$(
        $(#[$m])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $id(NonZeroU64);

        impl $id {
            /// 段 `seg` 里的第 `index` 个
            #[inline]
            pub const fn at(seg: u32, index: u32) -> Self {
                Self::from_raw(((seg as u64 + 1) << 32) | index as u64)
            }

            #[inline]
            pub const fn raw(self) -> u64 {
                self.0.get()
            }

            /// `raw` 须来自 [`Self::raw`]
            #[inline]
            pub const fn from_raw(raw: u64) -> Self {
                match NonZeroU64::new(raw) {
                    Some(n) => Self(n),
                    None => panic!("id 不能为 0"),
                }
            }
        }

        /// 还没有 id：op 结构体以 `Default` 建出、字段还没填时的值
        impl Default for $id {
            #[inline]
            fn default() -> Self {
                Self(NonZeroU64::MAX)
            }
        }

        impl Id for $id {
            #[inline]
            fn seg(self) -> u32 {
                ((self.0.get() >> 32) - 1) as u32
            }

            #[inline]
            fn index(self) -> u32 {
                self.0.get() as u32
            }

            #[inline]
            fn at(seg: u32, index: u32) -> Self {
                Self::at(seg, index)
            }
        }
    )*};
}

ids! {
    /// op
    OpId;
    /// SSA 值：op 的结果或块参数
    ValueId;
    /// 块
    BlockId;
    /// region
    RegionId;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn segments_and_order() {
        let a = OpId::at(3, 7);
        assert_eq!((a.seg(), a.index()), (3, 7));
        assert_eq!(OpId::from_raw(a.raw()), a);
        assert!(OpId::at(0, u32::MAX) < OpId::at(1, 0), "先比段号");
        assert_ne!(OpId::default(), a);
        assert_eq!(size_of::<Option<OpId>>(), 8);
    }
}
