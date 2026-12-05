//! The passes that know no dialect (upstream `mlir/lib/Transforms`): each in its own file, all
//! in the set [`Transforms`]

mod bubble_down_memory_space_casts;
mod canonicalize;
mod cse;
mod inline;
mod control_flow_sink;
mod licm;
mod mem2reg;
mod sroa;
mod reconcile_unrealized_casts;
mod strip_debuginfo;
mod symbol_dce;
mod trivial_dce;

pub use bubble_down_memory_space_casts::BubbleDownMemorySpaceCasts;
pub use canonicalize::Canonicalizer;
pub use cse::{cse, equivalent, Cse};
pub use inline::{InlineRegistry, Inliner};
pub use control_flow_sink::ControlFlowSink;
pub use licm::LoopInvariantCodeMotion;
pub use mem2reg::{Mem2Reg, Mem2RegRegistry};
pub use sroa::{Sroa, SroaRegistry};
pub use reconcile_unrealized_casts::ReconcileUnrealizedCasts;
pub(crate) use reconcile_unrealized_casts::reconcile_casts;
pub use strip_debuginfo::StripDebugInfo;
pub use symbol_dce::SymbolDce;
pub use trivial_dce::TrivialDce;

/// Every pass that knows no dialect (not here: reconcile-unrealized-casts, which needs builtin's
/// cast, and symbol-dce, which reads symbols through mlirformat's registry)
pub type Transforms = (Canonicalizer, (Cse, (StripDebugInfo, (TrivialDce, ()))));
