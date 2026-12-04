#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl.apply_native_rewrite`: Apply a native rewrite method inside of pdl.rewrite region
///
/// `pdl.apply_native_rewrite` operations apply a native C++ function, that has
/// been registered externally with the consumer of PDL, to perform a rewrite
/// and optionally return a number of values. The native function may accept any
/// number of arguments. This operation is used within a pdl.rewrite region to enable
/// the interleaving of native rewrite methods with other pdl constructs.
///
/// Example:
///
/// ```mlir
/// // Apply a native rewrite method that returns an attribute.
/// %ret = pdl.apply_native_rewrite "myNativeFunc"(%arg0, %attr1) : !pdl.attribute
/// ```
///
/// ```c++
/// // The native rewrite as defined in C++:
/// static Attribute myNativeFunc(PatternRewriter &rewriter, Value arg0, Attribute arg1) {
///   // Just return the second arg.
///   return arg1;
/// }
///
/// void registerNativeRewrite(PDLPatternModule &pdlModule) {
///   pdlModule.registerRewriteFunction("myNativeFunc", myNativeFunc);
/// }
/// ```
#[mlir::op("pdl.apply_native_rewrite", format = "$name (`(` $args^ `:` type($args) `)`)? (`:` type($results)^)? attr-dict", results(results), traits(HasParent = [RewriteOp]), ods("name" = C::Str))]
pub struct ApplyNativeRewriteOp<'a> {
    #[slot(args_ty)]
    pub args: Vec<ValueId>,
    pub name: Attribute<'a>,
    pub args_ty: Vec<Type<'a>>,
    pub results: Vec<Type<'a>>,
}
