//! The passes that know no dialect (upstream `mlir/lib/Transforms`): each in its own file, all
//! listed here

use mlircontext::Registry;
use moremath::Executor;

use crate::pass::{PassInfo, Passes};

mod cse;
mod strip_debuginfo;
mod trivial_dce;

pub use cse::{cse, equivalent};

/// Adds every pass that knows no dialect to `p`
pub fn add_transforms<'a, O: Registry, X: Executor + Sync>(p: &mut Passes<'a, O, X>) {
    p.add(PassInfo { name: "cse", anchor: None, options: &[], run: cse::run::<O, X> });
    p.add(PassInfo { name: "strip-debuginfo", anchor: None, options: &[], run: strip_debuginfo::run::<O, X> });
    p.add(PassInfo { name: "trivial-dce", anchor: None, options: trivial_dce::OPTIONS, run: trivial_dce::run::<O, X> });
}
