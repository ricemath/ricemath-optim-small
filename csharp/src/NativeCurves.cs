using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace RiceMath.OptimSmall;

/// <summary>The calibration curve functions of the C library.</summary>
internal static unsafe partial class Native
{
    [LibraryImport(Library, EntryPoint = "rm_optimsmall_curve_work_len")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial nuint CurveWorkLen(uint curve, nuint m);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_curve_value")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int CurveValue(uint curve, double* p, nuint p_len, double x, double* out_, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_curve_value_batch")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int CurveValueBatch(uint curve, double* p, nuint p_len, double* x, nuint x_len, double* out_, nuint out_len, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_curve_inverse_batch")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int CurveInverseBatch(uint curve, double* p, nuint p_len, double* y, nuint y_len, double* out_, nuint out_len, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_curve_gradient")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int CurveGradient(uint curve, double* p, nuint p_len, double x, double* grad, nuint grad_len, double* out_, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_curve_start")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int CurveStart(uint curve, double* x, nuint x_len, double* y, nuint y_len, double* p, nuint p_len, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_curve_fit")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int CurveFit(uint curve, double* x, nuint x_len, double* y, nuint y_len, double* weights, nuint weights_len, double* p, nuint p_len, Options* options, double* work, nuint work_len, Minimum* out_, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_curve_covariance")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int CurveCovariance(uint curve, double* x, nuint x_len, double* weights, nuint weights_len, double* p, nuint p_len, double cost, double* cov, nuint cov_len, double* work, nuint work_len, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_curve_value_u")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int CurveValueU(uint curve, double* p, nuint p_len, double* cov, nuint cov_len, double x, double* out_, double* out_sigma, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_curve_inverse")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int CurveInverse(uint curve, double* p, nuint p_len, double y, double* out_, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_curve_inverse_u")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int CurveInverseU(uint curve, double* p, nuint p_len, double* cov, nuint cov_len, double y, double sigma_y, double* out_, double* out_sigma, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_curve_half_response")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int CurveHalfResponse(uint curve, double* p, nuint p_len, double* out_, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_curve_half_response_u")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int CurveHalfResponseU(uint curve, double* p, nuint p_len, double* cov, nuint cov_len, double* out_, double* out_sigma, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_curve_value_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int CurveValueF32(uint curve, float* p, nuint p_len, float x, float* out_, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_curve_gradient_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int CurveGradientF32(uint curve, float* p, nuint p_len, float x, float* grad, nuint grad_len, float* out_, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_curve_start_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int CurveStartF32(uint curve, float* x, nuint x_len, float* y, nuint y_len, float* p, nuint p_len, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_curve_fit_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int CurveFitF32(uint curve, float* x, nuint x_len, float* y, nuint y_len, float* weights, nuint weights_len, float* p, nuint p_len, OptionsF32* options, float* work, nuint work_len, MinimumF32* out_, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_curve_covariance_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int CurveCovarianceF32(uint curve, float* x, nuint x_len, float* weights, nuint weights_len, float* p, nuint p_len, float cost, float* cov, nuint cov_len, float* work, nuint work_len, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_curve_value_u_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int CurveValueUF32(uint curve, float* p, nuint p_len, float* cov, nuint cov_len, float x, float* out_, float* out_sigma, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_curve_inverse_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int CurveInverseF32(uint curve, float* p, nuint p_len, float y, float* out_, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_curve_inverse_u_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int CurveInverseUF32(uint curve, float* p, nuint p_len, float* cov, nuint cov_len, float y, float sigma_y, float* out_, float* out_sigma, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_curve_half_response_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int CurveHalfResponseF32(uint curve, float* p, nuint p_len, float* out_, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_curve_half_response_u_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int CurveHalfResponseUF32(uint curve, float* p, nuint p_len, float* cov, nuint cov_len, float* out_, float* out_sigma, NativeDetail* detail);
}
