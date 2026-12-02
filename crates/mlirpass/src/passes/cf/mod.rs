

#[cfg(all(feature = "dialect.scf", feature = "dialect.func"))]
mod lift_control_flow_to_scf;
#[cfg(all(feature = "dialect.scf", feature = "dialect.func"))]
pub use lift_control_flow_to_scf::*;
