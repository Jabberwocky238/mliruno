//! The ids of an IR's ops, SSA values, blocks and regions
//!
//! An id is its segment and its index there: an IR is built (parsed, rewritten, named) a segment at
//! a time, in parallel, and segments put together keep their ids. Text names them only through a
//! [`NameTable`](crate::NameTable).

use crate::Id;

macro_rules! ids {
    ($($(#[$m:meta])* $id:ident;)*) => {$(
        $(#[$m])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, ::serde::Serialize, ::serde::Deserialize)]
        pub struct $id(core::num::NonZeroU64);

        impl $id {
            /// The `index`th id of segment `seg`
            #[inline]
            pub const fn at(seg: u32, index: u32) -> Self {
                match core::num::NonZeroU64::new(((seg as u64 + 1) << 32) | index as u64) {
                    Some(n) => Self(n),
                    None => unreachable!(),
                }
            }

            #[inline]
            pub const fn raw(self) -> u64 {
                self.0.get()
            }

            #[inline]
            pub const fn from_raw(raw: u64) -> Self {
                match core::num::NonZeroU64::new(raw) {
                    Some(n) => Self(n),
                    None => unreachable!(),
                }
            }
        }

        /// No id yet: what an op struct built with `Default` holds until the field is set
        impl Default for $id {
            #[inline]
            fn default() -> Self {
                Self(core::num::NonZeroU64::MAX)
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
        }

        impl crate::IntoStatic for $id {
            type Static = $id;
            #[inline]
            fn into_static(self) -> $id {
                self
            }
        }

        impl crate::Reborrow for $id {
            type Of<'s> = $id where Self: 's;
            #[inline]
            fn reborrow(&self) -> $id {
                *self
            }
        }
    )*};
}

ids! {
    /// An op
    OpId;
    /// An SSA value: an op's result or a block's argument
    ValueId;
    /// A block
    BlockId;
    /// A region
    RegionId;
}
