#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// If the $kind attribute is set to `wait`, it causes the
/// executing thread to wait until all prerequisite grids in flight
/// have completed and all the memory operations from the prerequisite grids
/// are performed and made visible to the current grid.
///
/// When the $kind is launch_dependents, it signals that specific dependents
/// the runtime system designated to react to this instruction can be scheduled
/// as soon as all other CTAs in the grid issue the same instruction or have
/// completed.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/#parallel-synchronization-and-communication-instructions-griddepcontrol)
#[mlir::op("nvvm.griddepcontrol", format = "$kind attr-dict", ods("kind" = C::Dialect("nvvm.grid_dep_action")))]
pub struct GriddepcontrolOp<'a> {
    #[attr(dialect = "nvvm<grid_dep_action")]
    pub kind: Attribute<'a>,
}
