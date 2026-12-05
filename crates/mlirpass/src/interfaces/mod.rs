//! The interfaces of a pass's part mlirpass defines (SPEC phase 4: who defines a trait
//! implements it): their methods associated functions, on the shared SSA where they read and on a
//! `Rewriter` where they change the IR. A dialect lists which of its ops implement each in its
//! `mod.rs` with `mlirpass::interfaces!`, which writes the dialect enum's `match`; a registry
//! reaches them through its `Dialects` (no derive on the registry).

use alloc::collections::BTreeMap;
use alloc::vec::Vec;
use mlircontext::{Attribute, BlockId, OpId, Registry, RegionId, Type, Use, ValueId};
use mlirformat::{Deletion, DestructurableMemorySlot, MemorySlot, Operand};

use crate::DataLayout;

mod promotable_allocation_op_interface;
mod promotable_mem_op_interface;
mod promotable_op_interface;
mod promotable_aliaser_interface;
mod promotable_region_op_interface;
mod destructurable_allocation_op_interface;
mod safe_memory_slot_access_op_interface;
mod destructurable_accessor_op_interface;
mod destructurable_type_interface;
mod memory_space_cast_consumer_op_interface;

pub use promotable_allocation_op_interface::{visit_promotable_allocation_op_interface, which_promotable_allocation_op_interface, PromotableAllocationOpInterface, PromotableAllocationOpInterfaceDialects, PromotableAllocationOpInterfaceOps, PromotableAllocationOpInterfaceRegistry, PromotableAllocationOpInterfaceVisitor};
pub use promotable_mem_op_interface::{visit_promotable_mem_op_interface, which_promotable_mem_op_interface, PromotableMemOpInterface, PromotableMemOpInterfaceDialects, PromotableMemOpInterfaceOps, PromotableMemOpInterfaceRegistry, PromotableMemOpInterfaceVisitor};
pub use promotable_op_interface::{visit_promotable_op_interface, which_promotable_op_interface, PromotableOpInterface, PromotableOpInterfaceDialects, PromotableOpInterfaceOps, PromotableOpInterfaceRegistry, PromotableOpInterfaceVisitor};
pub use promotable_aliaser_interface::{visit_promotable_aliaser_interface, which_promotable_aliaser_interface, PromotableAliaserInterface, PromotableAliaserInterfaceDialects, PromotableAliaserInterfaceOps, PromotableAliaserInterfaceRegistry, PromotableAliaserInterfaceVisitor};
pub use promotable_region_op_interface::{visit_promotable_region_op_interface, which_promotable_region_op_interface, PromotableRegionOpInterface, PromotableRegionOpInterfaceDialects, PromotableRegionOpInterfaceOps, PromotableRegionOpInterfaceRegistry, PromotableRegionOpInterfaceVisitor};
pub use destructurable_allocation_op_interface::{visit_destructurable_allocation_op_interface, which_destructurable_allocation_op_interface, DestructurableAllocationOpInterface, DestructurableAllocationOpInterfaceDialects, DestructurableAllocationOpInterfaceOps, DestructurableAllocationOpInterfaceRegistry, DestructurableAllocationOpInterfaceVisitor};
pub use safe_memory_slot_access_op_interface::{visit_safe_memory_slot_access_op_interface, which_safe_memory_slot_access_op_interface, SafeMemorySlotAccessOpInterface, SafeMemorySlotAccessOpInterfaceDialects, SafeMemorySlotAccessOpInterfaceOps, SafeMemorySlotAccessOpInterfaceRegistry, SafeMemorySlotAccessOpInterfaceVisitor};
pub use destructurable_accessor_op_interface::{visit_destructurable_accessor_op_interface, which_destructurable_accessor_op_interface, DestructurableAccessorOpInterface, DestructurableAccessorOpInterfaceDialects, DestructurableAccessorOpInterfaceOps, DestructurableAccessorOpInterfaceRegistry, DestructurableAccessorOpInterfaceVisitor};
pub use memory_space_cast_consumer_op_interface::{visit_memory_space_cast_consumer_op_interface, which_memory_space_cast_consumer_op_interface, MemorySpaceCastConsumerOpInterface, MemorySpaceCastConsumerOpInterfaceDialects, MemorySpaceCastConsumerOpInterfaceOps, MemorySpaceCastConsumerOpInterfaceRegistry, MemorySpaceCastConsumerOpInterfaceVisitor};
pub use destructurable_type_interface::{get_subelement_index_map, get_type_at_index};
