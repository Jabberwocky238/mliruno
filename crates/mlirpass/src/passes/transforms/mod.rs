mod bubble_down_memory_space_casts;
mod canonicalize;
mod control_flow_sink;
mod cse;
mod dataflow;
mod inline;
mod licm;
mod reconcile_unrealized_casts;
mod mem2reg;
mod optimize;
#[cfg(feature = "dialect.llvm")]
mod llvm_slots;
#[cfg(feature = "dialect.memref")]
mod memref_slots;
mod memslot;
#[cfg(feature = "dialect.scf")]
mod scf_slots;
#[cfg(feature = "dialect.spirv")]
mod spirv_slots;
mod remove_dead_values;
mod sccp;
mod sroa;
mod strip_debuginfo;
mod symbol_dce;
mod symbol_privatize;
mod transform_interpreter;
mod trivial_dce;

pub use bubble_down_memory_space_casts::BubbleDownMemorySpaceCasts;
pub use canonicalize::Canonicalize;
pub use control_flow_sink::ControlFlowSink;
pub use cse::Cse;
pub use inline::Inline;
pub use reconcile_unrealized_casts::ReconcileUnrealizedCasts;
pub use trivial_dce::TrivialDce;
pub use licm::LoopInvariantCodeMotion;
pub use mem2reg::Mem2Reg;
pub use optimize::{OptLevel, Optimize};
#[cfg(feature = "dialect.llvm")]
pub use llvm_slots::LlvmSlots;
#[cfg(feature = "dialect.memref")]
pub use memslot::MemrefSlots;
pub use memslot::{Destructurable, Promotable, Slots};
#[cfg(feature = "dialect.scf")]
pub use scf_slots::ScfSlots;
#[cfg(feature = "dialect.spirv")]
pub use spirv_slots::SpirvSlots;
pub use remove_dead_values::RemoveDeadValues;
pub use sccp::Sccp;
pub use sroa::Sroa;
pub use strip_debuginfo::StripDebugInfo;
pub use symbol_dce::SymbolDce;
pub use symbol_privatize::SymbolPrivatize;
pub use transform_interpreter::TransformInterpreter;
