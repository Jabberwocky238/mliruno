//! The op interfaces of MLIR's ODS (`mlir/Interfaces/*.td`, and the `mlir/IR` ones those build
//! on): a trait for each, written by hand (once generated from the `.td` files),
//! one file for each `.td`, and the types their methods take and give ([`types`]).
//!
//! An interface trait is generic over the IR context `C` its methods see ([`Context`]): this
//! crate has the traits, a crate above has the IR and implements them. An op struct implements
//! the interfaces it has and records so in an [`Implementations`] with [`implement!`](crate::implement);
//! a pass then asks for `op` as `dyn I<'a, C>` with [`Implementations::cast`].

use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use core::any::{Any, TypeId};

use crate::Op;

mod types;
pub use types::*;

mod alignment_attr_interface;
pub use alignment_attr_interface::*;
mod allocation_op_interface;
pub use allocation_op_interface::*;
mod call_interfaces;
pub use call_interfaces::*;
mod cast_interfaces;
pub use cast_interfaces::*;
mod control_flow_interfaces;
pub use control_flow_interfaces::*;
mod data_layout_interfaces;
pub use data_layout_interfaces::*;
mod destination_style_op_interface;
pub use destination_style_op_interface::*;
mod function_interfaces;
pub use function_interfaces::*;
mod indexing_map_op_interface;
pub use indexing_map_op_interface::*;
mod infer_int_divisibility_op_interface;
pub use infer_int_divisibility_op_interface::*;
mod infer_int_range_interface;
pub use infer_int_range_interface::*;
mod infer_strided_metadata_interface;
pub use infer_strided_metadata_interface::*;
mod infer_type_op_interface;
pub use infer_type_op_interface::*;
mod loop_like_interface;
pub use loop_like_interface::*;
mod mem_op_interfaces;
pub use mem_op_interfaces::*;
mod memory_slot_interfaces;
pub use memory_slot_interfaces::*;
mod op_asm_interface;
pub use op_asm_interface::*;
mod parallel_combining_op_interface;
pub use parallel_combining_op_interface::*;
mod region_kind_interface;
pub use region_kind_interface::*;
mod shaped_op_interfaces;
pub use shaped_op_interfaces::*;
mod side_effect_interfaces;
pub use side_effect_interfaces::*;
mod subset_op_interface;
pub use subset_op_interface::*;
mod symbol_interfaces;
pub use symbol_interfaces::*;
mod tiling_interface;
pub use tiling_interface::*;
mod transform_interfaces;
pub use transform_interfaces::*;
mod vector_interfaces;
pub use vector_interfaces::*;
mod view_like_interface;
pub use view_like_interface::*;
mod arith_ops_interfaces;
pub use arith_ops_interfaces::*;
mod maskable_op_interface;
pub use maskable_op_interface::*;
mod masking_op_interface;
pub use masking_op_interface::*;

/// What every op interface is: an op struct's
pub trait OpInterface<'a>: Op<'a> {}

impl<'a, T: Op<'a>> OpInterface<'a> for T {}

/// The IR an interface method sees, named by a type of no lifetime of its own (`TypeId` asks
/// for `'static`): `Ir<'a>` is what a method reads the op's IR from, `Builder<'r, 'a>` what one
/// that makes IR (an `OpBuilder`, a `RewriterBase` in C++) makes it with, and `DataLayout` what
/// answers the size and alignment of a type (`mlir::DataLayout`).
pub trait Context: 'static {
    type Ir<'a>: ?Sized;
    type Builder<'r, 'a: 'r>: ?Sized;
    type DataLayout: ?Sized;
    /// RewritePatternSet: the rewrite patterns a pattern descriptor adds to
    type Patterns: ?Sized;
    /// The conversion patterns a conversion pattern descriptor adds to
    type ConversionPatterns<'a>: ?Sized;
    type TypeConverter<'a>: ?Sized;
    type ConversionTarget<'a>: ?Sized;
}

/// An interface trait, as a key of [`Implementations`]: implemented for `dyn I<'static, C>`, with
/// `Dyn<'a>` the trait object of any lifetime
pub trait Interface: 'static {
    type Dyn<'a>: ?Sized + 'a;
}

/// How an op struct, seen as `dyn Op`, is seen as the interface `I`
pub type Cast<I> = for<'s, 'a> fn(&'s (dyn Op<'a> + 'a)) -> Option<&'s <I as Interface>::Dyn<'a>>;

/// The interfaces each op struct implements: for an op struct's key and an interface, how to
/// see the one as the other
#[derive(Default)]
pub struct Implementations {
    casts: BTreeMap<(TypeId, TypeId), Box<dyn Any + Send + Sync>>,
}

impl Implementations {
    pub fn new() -> Self {
        Self::default()
    }

    /// Records that the op struct whose key is `op` implements `I`, seen so by `cast`. Use
    /// [`implement!`](crate::implement), which writes `cast`.
    pub fn implement<I: Interface + ?Sized>(&mut self, op: TypeId, cast: Cast<I>) -> &mut Self {
        self.casts.insert((op, TypeId::of::<I>()), Box::new(cast));
        self
    }

    /// `op` as the interface `I`, if its struct implements it:
    /// `cast::<dyn BranchOpInterface<'static, C>>(op)`
    pub fn cast<'s, 'a, I: Interface + ?Sized>(&self, op: &'s (dyn Op<'a> + 'a)) -> Option<&'s I::Dyn<'a>> {
        let cast = self.casts.get(&(op.type_key(), TypeId::of::<I>()))?;
        cast.downcast_ref::<Cast<I>>()?(op)
    }

    /// Whether the op struct whose key is `op` implements `I`
    pub fn implements<I: Interface + ?Sized>(&self, op: TypeId) -> bool {
        self.casts.contains_key(&(op, TypeId::of::<I>()))
    }
}

/// Records in `$reg` (an [`Implementations`]) that op struct `$op` implements each interface
/// trait `$i` over context `$c` (names in scope):
/// `implement!(reg, Pass, CondBr: BranchOpInterface, WeightedBranchOpInterface);`
#[macro_export]
macro_rules! implement {
    ($reg:expr, $c:ty, $op:ident: $($i:ident),+ $(,)?) => {{
        let key = <$op<'static> as $crate::Op<'static>>::static_key();
        $(
            $reg.implement::<dyn $i<'static, $c>>(key, |op| {
                $crate::downcast_ref::<$op<'_>>(op).map(|o| o as &dyn $i<'_, $c>)
            });
        )+
    }};
}
