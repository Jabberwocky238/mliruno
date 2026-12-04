#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `smt.declare_fun`: declare a symbolic value of a given sort
///
/// This operation declares a symbolic value just as the `declare-const` and
/// `declare-fun` statements in SMT-LIB 2.7. The result type determines the SMT
/// sort of the symbolic value. The returned value can then be used to refer to
/// the symbolic value instead of using the identifier like in SMT-LIB.
///
/// The optionally provided string will be used as a prefix for the newly
/// generated identifier (useful for easier readability when exporting to
/// SMT-LIB). Each `declare` will always provide a unique new symbolic value
/// even if the identifier strings are the same.
///
/// Note that there does not exist a separate operation equivalent to
/// SMT-LIBs `define-fun` since
/// ```text
/// (define-fun f (a Int) Int (-a))
/// ```
/// is only syntactic sugar for
/// ```text
/// %f = smt.declare_fun : !smt.func<(!smt.int) !smt.int>
/// %0 = smt.forall {
/// ^bb0(%arg0: !smt.int):
///   %1 = smt.apply_func %f(%arg0) : !smt.func<(!smt.int) !smt.int>
///   %2 = smt.int.neg %arg0
///   %3 = smt.eq %1, %2 : !smt.int
///   smt.yield %3 : !smt.bool
/// }
/// smt.assert %0
/// ```
///
/// Note that this operation cannot be marked as Pure since two operations (even
/// with the same identifier string) could then be CSEd, leading to incorrect
/// behavior.
#[mlir::op("smt.declare_fun", format = "($namePrefix^)? attr-dict `:` qualified(type($result))", results(result), effects(alloc(result = 0)), ods("namePrefix" = C::Str))]
pub struct DeclareFunOp<'a> {
    #[attr(name = "namePrefix")]
    pub name_prefix: Option<Attribute<'a>>,
    pub result: Type<'a>,
}
