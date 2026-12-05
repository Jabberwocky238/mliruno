//! `OffsetSizeAndStrideOpInterface`

use super::*;

/// Common interface for ops that allow specifying mixed dynamic and static
/// offsets, sizes and strides variadic operands.
/// Ops that implement this interface need to expose the following methods:
///   1. `getArrayAttrMaxRanks` to specify the length of static integer
///       attributes.
///   2. `offsets`, `sizes` and `strides` variadic operands.
///   3. `static_offsets`, resp. `static_sizes` and `static_strides` integer
///       array attributes.
///   4. `getOffsetSizeAndStrideStartOperandIndex` method that specifies the
///      starting index of the OffsetSizeAndStrideOpInterface operands
///
/// The invariants of this interface are:
///   1. `static_offsets`, `static_sizes` and `static_strides` have length
///       exactly `getArrayAttrMaxRanks()`[0] (resp. [1], [2]).
///   2. `offsets`, `sizes` and `strides` have each length at most
///      `getArrayAttrMaxRanks()`[0] (resp. [1], [2]).
///   3. if an entry of `static_offsets` (resp. `static_sizes`,
///      `static_strides`) is equal to a special sentinel value, namely
///      `ShapedType::kDynamic`, then the corresponding entry is a dynamic
///      offset (resp. size, stride).
///   4. a variadic `offset` (resp. `sizes`, `strides`) operand  must be present
///      for each dynamic offset (resp. size, stride).
///   5. `offsets`, `sizes` and `strides` operands are specified in this order
///      at operand index starting at `getOffsetSizeAndStrideStartOperandIndex`.
///   6. `offsets` and `sizes` operands are non-negative.
///
/// This interface is useful to factor out common behavior and provide support
/// for carrying or injecting static behavior through the use of the static
/// attributes.
///
pub trait OffsetSizeAndStrideOpInterface<'a>: Op<'a> {
    /// Return the number of leading operands before the `offsets`, `sizes` and
    /// and `strides` operands.
    ///
    fn get_offset_size_and_stride_start_operand_index<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> u32;

    /// Return the expected rank of each of the`static_offsets`, `static_sizes`
    /// and `static_strides` attributes.
    ///
    fn get_array_attr_max_ranks<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> [u32; 3];

    /// Return the dynamic offset operands.
    ///
    fn get_offsets<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Vec<ValueId>;

    /// Return the dynamic size operands.
    ///
    fn get_sizes<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Vec<ValueId>;

    /// Return the dynamic stride operands.
    ///
    fn get_strides<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Vec<ValueId>;

    /// Return the static offset attributes.
    ///
    fn get_static_offsets<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Vec<i64>;

    /// Return the static size attributes.
    ///
    fn get_static_sizes<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Vec<i64>;

    /// Return the dynamic stride attributes.
    ///
    fn get_static_strides<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Vec<i64>;

    /// Return a vector of all the static or dynamic offsets of the op.
    ///
    fn get_mixed_offsets<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Vec<Ofr> {
        mixed(&self.get_static_offsets(ssa, op), &self.get_offsets(ssa, op))
    }

    /// Return a vector of all the static or dynamic sizes of the op.
    ///
    fn get_mixed_sizes<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Vec<Ofr> {
        mixed(&self.get_static_sizes(ssa, op), &self.get_sizes(ssa, op))
    }

    /// Return a vector of all the static or dynamic strides of the op.
    ///
    fn get_mixed_strides<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Vec<Ofr> {
        mixed(&self.get_static_strides(ssa, op), &self.get_strides(ssa, op))
    }

    /// Return true if the offset `idx` is dynamic.
    fn is_dynamic_offset<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, idx: u32) -> bool {
        self.get_static_offsets(ssa, op).get(idx as usize) == Some(&Dim::DYNAMIC)
    }

    /// Return true if the size `idx` is dynamic.
    fn is_dynamic_size<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, idx: u32) -> bool {
        self.get_static_sizes(ssa, op).get(idx as usize) == Some(&Dim::DYNAMIC)
    }

    /// Return true if the stride `idx` is dynamic.
    fn is_dynamic_stride<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, idx: u32) -> bool {
        self.get_static_strides(ssa, op).get(idx as usize) == Some(&Dim::DYNAMIC)
    }

    /// Assert the offset `idx` is a static constant and return its value.
    ///
    fn get_static_offset<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, idx: u32) -> i64 {
        self.get_static_offsets(ssa, op)[idx as usize]
    }

    /// Assert the size `idx` is a static constant and return its value.
    ///
    fn get_static_size<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, idx: u32) -> i64 {
        self.get_static_sizes(ssa, op)[idx as usize]
    }

    /// Assert the stride `idx` is a static constant and return its value.
    ///
    fn get_static_stride<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, idx: u32) -> i64 {
        self.get_static_strides(ssa, op)[idx as usize]
    }

    /// Assert the offset `idx` is dynamic and return the position of the
    /// corresponding operand.
    ///
    fn get_index_of_dynamic_offset<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, idx: u32) -> u32 {
        self.get_offset_size_and_stride_start_operand_index(ssa, op) + 0 + dynamic_before(&self.get_static_offsets(ssa, op), idx)
    }

    /// Assert the size `idx` is dynamic and return the position of the
    /// corresponding operand.
    ///
    fn get_index_of_dynamic_size<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, idx: u32) -> u32 {
        self.get_offset_size_and_stride_start_operand_index(ssa, op) + self.get_offsets(ssa, op).len() as u32 + dynamic_before(&self.get_static_sizes(ssa, op), idx)
    }

    /// Assert the stride `idx` is dynamic and return the position of the
    /// corresponding operand.
    ///
    fn get_index_of_dynamic_stride<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, idx: u32) -> u32 {
        self.get_offset_size_and_stride_start_operand_index(ssa, op) + (self.get_offsets(ssa, op).len() + self.get_sizes(ssa, op).len()) as u32 + dynamic_before(&self.get_static_strides(ssa, op), idx)
    }

    /// Assert the offset `idx` is dynamic and return its value.
    ///
    fn get_dynamic_offset<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, idx: u32) -> ValueId {
        self.get_offsets(ssa, op)[dynamic_before(&self.get_static_offsets(ssa, op), idx) as usize]
    }

    /// Assert the size `idx` is dynamic and return its value.
    ///
    fn get_dynamic_size<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, idx: u32) -> ValueId {
        self.get_sizes(ssa, op)[dynamic_before(&self.get_static_sizes(ssa, op), idx) as usize]
    }

    /// Assert the stride `idx` is dynamic and return its value.
    ///
    fn get_dynamic_stride<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, idx: u32) -> ValueId {
        self.get_strides(ssa, op)[dynamic_before(&self.get_static_strides(ssa, op), idx) as usize]
    }

    /// Return true if all `other`'s offsets, sizes and strides are the same.
    /// Takes a custom `cmp` comparison function on OpFoldResult to avoid taking
    /// a dialect dependence.
    ///
    /// mlirformat: `other`'s mixed offsets, sizes and strides given (what
    /// `same_offsets_sizes_strides` reads off the other op), `cmp` a type parameter (no `dyn`)
    fn is_same_as<O: crate::Registry<'a>, F: Fn(Ofr, Ofr) -> bool>(&self, ssa: &SSA<'a, O>, op: OpId, other: &[Vec<Ofr>; 3], cmp: F) -> bool {
        let same = |l: Vec<Ofr>, r: &[Ofr]| l.len() == r.len() && l.into_iter().zip(r).all(|(l, r)| cmp(l, *r));
        same(self.get_mixed_offsets(ssa, op), &other[0]) && same(self.get_mixed_sizes(ssa, op), &other[1]) && same(self.get_mixed_strides(ssa, op), &other[2])
    }

    /// Return true if all strides are guaranteed to be 1.
    fn has_unit_stride<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> bool {
        self.get_mixed_strides(ssa, op).iter().all(|s| *s == Ofr::C(1))
    }

    /// Return true if all offsets are guaranteed to be 0.
    fn has_zero_offset<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> bool {
        self.get_mixed_offsets(ssa, op).iter().all(|s| *s == Ofr::C(0))
    }
}

/// The mixed list of `statics` (a dynamic entry the next of `dynamic`)
fn mixed(statics: &[i64], dynamic: &[ValueId]) -> Vec<Ofr> {
    let mut dynamic = dynamic.iter();
    statics.iter().map(|c| if *c == Dim::DYNAMIC { dynamic.next().map_or(Ofr::C(*c), |v| Ofr::V(*v)) } else { Ofr::C(*c) }).collect()
}

/// How many dynamic entries `statics` has before `idx`
fn dynamic_before(statics: &[i64], idx: u32) -> u32 {
    statics[..(idx as usize).min(statics.len())].iter().filter(|s| **s == Dim::DYNAMIC).count() as u32
}

pub trait OffsetSizeAndStrideOpInterfaceVisitor<'a> {
    type Out;

    fn visit<T: OffsetSizeAndStrideOpInterface<'a>>(self, op: &T) -> Self::Out;
}

pub trait OffsetSizeAndStrideOpInterfaceOps<'a> {
    fn visit_offset_size_and_stride_op_interface<V: OffsetSizeAndStrideOpInterfaceVisitor<'a>>(&self, v: V) -> Option<V::Out>;
}

/// The mixed offsets, sizes and strides of `op` (`None` when it has no
/// `OffsetSizeAndStrideOpInterface`)
pub fn mixed_offsets_sizes_strides<'a, O: crate::Registry<'a> + OffsetSizeAndStrideOpInterfaceOps<'a>>(ssa: &SSA<'a, O>, op: OpId) -> Option<[Vec<Ofr>; 3]> {
    struct Get<'s, 'a, O>(&'s SSA<'a, O>, OpId);
    impl<'a, O: crate::Registry<'a>> OffsetSizeAndStrideOpInterfaceVisitor<'a> for Get<'_, 'a, O> {
        type Out = [Vec<Ofr>; 3];
        fn visit<T: OffsetSizeAndStrideOpInterface<'a>>(self, x: &T) -> [Vec<Ofr>; 3] {
            [x.get_mixed_offsets(self.0, self.1), x.get_mixed_sizes(self.0, self.1), x.get_mixed_strides(self.0, self.1)]
        }
    }
    ssa.op(op).visit_offset_size_and_stride_op_interface(Get(ssa, op))
}

/// The index of `op`'s first offset, size or stride operand
pub fn offset_size_and_stride_start<'a, O: crate::Registry<'a> + OffsetSizeAndStrideOpInterfaceOps<'a>>(ssa: &SSA<'a, O>, op: OpId) -> Option<u32> {
    struct Get<'s, 'a, O>(&'s SSA<'a, O>, OpId);
    impl<'a, O: crate::Registry<'a>> OffsetSizeAndStrideOpInterfaceVisitor<'a> for Get<'_, 'a, O> {
        type Out = u32;
        fn visit<T: OffsetSizeAndStrideOpInterface<'a>>(self, x: &T) -> u32 {
            x.get_offset_size_and_stride_start_operand_index(self.0, self.1)
        }
    }
    ssa.op(op).visit_offset_size_and_stride_op_interface(Get(ssa, op))
}

/// Whether `a` and `b` have the same offsets, sizes and strides, as `cmp` compares them
/// (`isSameAs`; false when either has no `OffsetSizeAndStrideOpInterface`)
pub fn same_offsets_sizes_strides<'a, O: crate::Registry<'a> + OffsetSizeAndStrideOpInterfaceOps<'a>>(ssa: &SSA<'a, O>, a: OpId, b: OpId, cmp: impl Fn(Ofr, Ofr) -> bool) -> bool {
    struct Same<'s, 'a, O, F>(&'s SSA<'a, O>, OpId, [Vec<Ofr>; 3], F);
    impl<'a, O: crate::Registry<'a>, F: Fn(Ofr, Ofr) -> bool> OffsetSizeAndStrideOpInterfaceVisitor<'a> for Same<'_, 'a, O, F> {
        type Out = bool;
        fn visit<T: OffsetSizeAndStrideOpInterface<'a>>(self, x: &T) -> bool {
            x.is_same_as(self.0, self.1, &self.2, self.3)
        }
    }
    let Some(other) = mixed_offsets_sizes_strides(ssa, b) else { return false };
    ssa.op(a).visit_offset_size_and_stride_op_interface(Same(ssa, a, other, cmp)).unwrap_or(false)
}

