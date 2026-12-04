#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.match.structured.classify_convolution_dims`: Checks if an operation has convolution-like dimensions and returns them
///
/// Checks if the structured payload op has convolution-like dimensions as
/// follows:
///
///   C(batch, depth, oi, oc) += A(batch, depth, oi, ic) * B(fl, depth, ic, oc)
///
/// That is:
///
///   - 'batch' are parallel dimensions used in the input and result;
///   - 'output_image' ('oi') are parallel dimensions used in the input and result;
///   - 'output_channel' ('oc') are parallel dimensions used in the filter and result;
///   - 'filter_loop' ('fl') are reduction dimensions representing the dimensions of the sliding window;
///   - 'input_channel' ('ic') are reduction dimensions present only in the input and filter.
///   - 'depth' ('ic') are parallel dimensions present in the input, filter, and output.
///
/// Additionally this will match stride and dilation information for the convolution:
///   - 'strides' are the static strides per convolution window dimension;
///   - 'dilations' are the static dilations per convolution window dimension.
///
/// Note that this doesn't check the operation in the body.
///
///
/// This op can only appear immediately inside a `transform.match.structured`
/// op and apply to its first block argument because it assumes the payload
/// to have been already checked for being a single structured op.
///
///
/// #### Return modes
///
/// Succeeds if the operation has the convolution-like dimensions, produces a
/// silenceable failure otherwise.
#[mlir::op("transform.match.structured.classify_convolution_dims", format = "$operand_handle attr-dict `:` functional-type($operand_handle, $batch $output_image $output_channel $filter_loop $input_channel $depth $strides $dilations)", results(batch, output_image, output_channel, filter_loop, input_channel, depth, strides, dilations))]
pub struct MatchStructuredClassifyConvolutionDimsOp<'a> {
    #[slot(operand_handle_ty)]
    pub operand_handle: ValueId,
    pub operand_handle_ty: Type<'a>,
    pub batch: Type<'a>,
    pub output_image: Type<'a>,
    pub output_channel: Type<'a>,
    pub filter_loop: Type<'a>,
    pub input_channel: Type<'a>,
    pub depth: Type<'a>,
    pub strides: Type<'a>,
    pub dilations: Type<'a>,
}
