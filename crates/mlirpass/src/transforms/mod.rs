//! The passes that know no dialect (upstream `mlir/lib/Transforms`): each in its own file, all
//! in the set [`Transforms`]

mod canonicalize;
mod cse;
mod reconcile_unrealized_casts;
mod strip_debuginfo;
mod trivial_dce;

pub use canonicalize::Canonicalizer;
pub use cse::{cse, equivalent, Cse};
pub use reconcile_unrealized_casts::ReconcileUnrealizedCasts;
pub use strip_debuginfo::StripDebugInfo;
pub use trivial_dce::TrivialDce;

/// Every pass that knows no dialect (reconcile-unrealized-casts needs builtin's cast: not here)
pub type Transforms = (Canonicalizer, (Cse, (StripDebugInfo, (TrivialDce, ()))));
