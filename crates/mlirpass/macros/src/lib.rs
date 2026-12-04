//! mlirpass's proc macros, reached through `mlirpass` (never `mlirpass_macros::` directly).
//!
//! The old ones (`#[pass]`, `#[patterns]`, `#[ops]`, `blocks!`) wrote code for `Body` and
//! `Box<dyn Op>` and are gone with the port onto SSA<O>. Passes and patterns are now types
//! composed statically (no function pointers, no dynamic dispatch); a macro comes back here only
//! where that needs one, one macro per file.
