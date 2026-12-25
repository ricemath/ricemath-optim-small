using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace RiceMath.OptimSmall;

/// <summary>The functions of the C library, one for each function of the header.</summary>
internal static unsafe partial class Native
{
    internal const string Library = "ricemath_optim_small_capi";

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_error_kind")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int ErrorKind(int code);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_error_kind_name")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial nint ErrorKindName(int code);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_version")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial nint Version();

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_options_default")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int OptionsDefault(Options* out_, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_options_default_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int OptionsDefaultF32(OptionsF32* out_, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_golden")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int Golden(delegate* unmanaged[Cdecl]<double, nint, double> f, nint ctx, double a, double b, Options* options, Scalar* out_, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_golden_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int GoldenF32(delegate* unmanaged[Cdecl]<float, nint, float> f, nint ctx, float a, float b, OptionsF32* options, ScalarF32* out_, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_brent_min")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int BrentMin(delegate* unmanaged[Cdecl]<double, nint, double> f, nint ctx, double a, double b, Options* options, Scalar* out_, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_brent_min_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int BrentMinF32(delegate* unmanaged[Cdecl]<float, nint, float> f, nint ctx, float a, float b, OptionsF32* options, ScalarF32* out_, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_bracket_min")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int BracketMin(delegate* unmanaged[Cdecl]<double, nint, double> f, nint ctx, double a, double b, Options* options, Bracket* out_, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_bracket_min_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int BracketMinF32(delegate* unmanaged[Cdecl]<float, nint, float> f, nint ctx, float a, float b, OptionsF32* options, BracketF32* out_, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_cholesky_factor")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int CholeskyFactor(double* a, nuint a_len, nuint n, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_cholesky_factor_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int CholeskyFactorF32(float* a, nuint a_len, nuint n, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_cholesky_solve")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int CholeskySolve(double* l, nuint l_len, nuint n, double* b, nuint b_len, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_cholesky_solve_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int CholeskySolveF32(float* l, nuint l_len, nuint n, float* b, nuint b_len, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_covariance")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int Covariance(double* jac, nuint jac_len, nuint m, nuint n, double cost, double* cov, nuint cov_len, double* work, nuint work_len, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_covariance_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int CovarianceF32(float* jac, nuint jac_len, nuint m, nuint n, float cost, float* cov, nuint cov_len, float* work, nuint work_len, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_gradient_fd")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int GradientFd(delegate* unmanaged[Cdecl]<double*, nuint, nint, double> f, nint ctx, double* x, nuint x_len, double* g, nuint g_len, uint* out_evaluations, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_gradient_fd_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int GradientFdF32(delegate* unmanaged[Cdecl]<float*, nuint, nint, float> f, nint ctx, float* x, nuint x_len, float* g, nuint g_len, uint* out_evaluations, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_jacobian_fd")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int JacobianFd(delegate* unmanaged[Cdecl]<double*, nuint, double*, nuint, nint, void> f, nint ctx, double* x, nuint x_len, double* r0, nuint r0_len, double* jac, nuint jac_len, double* work, nuint work_len, uint* out_evaluations, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_jacobian_fd_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int JacobianFdF32(delegate* unmanaged[Cdecl]<float*, nuint, float*, nuint, nint, void> f, nint ctx, float* x, nuint x_len, float* r0, nuint r0_len, float* jac, nuint jac_len, float* work, nuint work_len, uint* out_evaluations, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_nelder_mead")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int NelderMead(delegate* unmanaged[Cdecl]<double*, nuint, nint, double> f, nint ctx, double* x, nuint x_len, Options* options, double* work, nuint work_len, Minimum* out_, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_nelder_mead_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int NelderMeadF32(delegate* unmanaged[Cdecl]<float*, nuint, nint, float> f, nint ctx, float* x, nuint x_len, OptionsF32* options, float* work, nuint work_len, MinimumF32* out_, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_bfgs")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int Bfgs(delegate* unmanaged[Cdecl]<double*, nuint, double*, nint, double> f, nint ctx, double* x, nuint x_len, Options* options, double* work, nuint work_len, Minimum* out_, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_bfgs_fd")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int BfgsFd(delegate* unmanaged[Cdecl]<double*, nuint, nint, double> f, nint ctx, double* x, nuint x_len, Options* options, double* work, nuint work_len, Minimum* out_, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_lbfgs")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int Lbfgs(delegate* unmanaged[Cdecl]<double*, nuint, double*, nint, double> f, nint ctx, double* x, nuint x_len, nuint history, Options* options, double* work, nuint work_len, Minimum* out_, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_powell")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int Powell(delegate* unmanaged[Cdecl]<double*, nuint, nint, double> f, nint ctx, double* x, nuint x_len, Options* options, double* work, nuint work_len, Minimum* out_, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_bfgs_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int BfgsF32(delegate* unmanaged[Cdecl]<float*, nuint, float*, nint, float> f, nint ctx, float* x, nuint x_len, OptionsF32* options, float* work, nuint work_len, MinimumF32* out_, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_bfgs_fd_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int BfgsFdF32(delegate* unmanaged[Cdecl]<float*, nuint, nint, float> f, nint ctx, float* x, nuint x_len, OptionsF32* options, float* work, nuint work_len, MinimumF32* out_, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_lbfgs_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int LbfgsF32(delegate* unmanaged[Cdecl]<float*, nuint, float*, nint, float> f, nint ctx, float* x, nuint x_len, nuint history, OptionsF32* options, float* work, nuint work_len, MinimumF32* out_, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_powell_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int PowellF32(delegate* unmanaged[Cdecl]<float*, nuint, nint, float> f, nint ctx, float* x, nuint x_len, OptionsF32* options, float* work, nuint work_len, MinimumF32* out_, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_levenberg_marquardt")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int LevenbergMarquardt(delegate* unmanaged[Cdecl]<double*, nuint, double*, nuint, nint, void> residual, delegate* unmanaged[Cdecl]<double*, nuint, double*, nuint, nint, void> jacobian, nint ctx, double* x, nuint x_len, nuint m, Options* options, double* work, nuint work_len, Minimum* out_, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_levenberg_marquardt_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int LevenbergMarquardtF32(delegate* unmanaged[Cdecl]<float*, nuint, float*, nuint, nint, void> residual, delegate* unmanaged[Cdecl]<float*, nuint, float*, nuint, nint, void> jacobian, nint ctx, float* x, nuint x_len, nuint m, OptionsF32* options, float* work, nuint work_len, MinimumF32* out_, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_levenberg_marquardt_fd")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int LevenbergMarquardtFd(delegate* unmanaged[Cdecl]<double*, nuint, double*, nuint, nint, void> residual, nint ctx, double* x, nuint x_len, nuint m, Options* options, double* work, nuint work_len, Minimum* out_, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_levenberg_marquardt_fd_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int LevenbergMarquardtFdF32(delegate* unmanaged[Cdecl]<float*, nuint, float*, nuint, nint, void> residual, nint ctx, float* x, nuint x_len, nuint m, OptionsF32* options, float* work, nuint work_len, MinimumF32* out_, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_nelder_mead_work_len")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial nuint NelderMeadWorkLen(nuint n);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_bfgs_work_len")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial nuint BfgsWorkLen(nuint n);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_bfgs_fd_work_len")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial nuint BfgsFdWorkLen(nuint n);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_lbfgs_work_len")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial nuint LbfgsWorkLen(nuint n, nuint history);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_powell_work_len")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial nuint PowellWorkLen(nuint n);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_lm_work_len")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial nuint LmWorkLen(nuint m, nuint n);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_gradient_richardson")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int GradientRichardson(delegate* unmanaged[Cdecl]<double*, nuint, nint, double> f, nint ctx, double* x, nuint x_len, double* g, nuint g_len, uint* out_evaluations, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_gradient_richardson_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int GradientRichardsonF32(delegate* unmanaged[Cdecl]<float*, nuint, nint, float> f, nint ctx, float* x, nuint x_len, float* g, nuint g_len, uint* out_evaluations, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_derivative_richardson")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int DerivativeRichardson(delegate* unmanaged[Cdecl]<double, nint, double> f, nint ctx, double x, double* out_, uint* out_evaluations, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_derivative_richardson_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int DerivativeRichardsonF32(delegate* unmanaged[Cdecl]<float, nint, float> f, nint ctx, float x, float* out_, uint* out_evaluations, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_hessian_fd")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int HessianFd(delegate* unmanaged[Cdecl]<double*, nuint, nint, double> f, nint ctx, double* x, nuint x_len, double* hess, nuint hess_len, uint* out_evaluations, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_hessian_fd_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int HessianFdF32(delegate* unmanaged[Cdecl]<float*, nuint, nint, float> f, nint ctx, float* x, nuint x_len, float* hess, nuint hess_len, uint* out_evaluations, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_cholesky_logdet")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int CholeskyLogdet(double* l, nuint l_len, nuint n, double* out_, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_cholesky_logdet_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int CholeskyLogdetF32(float* l, nuint l_len, nuint n, float* out_, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_cholesky_inverse")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int CholeskyInverse(double* l, nuint l_len, nuint n, double* out_, nuint out_len, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_cholesky_inverse_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int CholeskyInverseF32(float* l, nuint l_len, nuint n, float* out_, nuint out_len, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_cholesky_rank1_update")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int CholeskyRank1Update(double* l, nuint l_len, nuint n, double* v, nuint v_len, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_cholesky_rank1_update_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int CholeskyRank1UpdateF32(float* l, nuint l_len, nuint n, float* v, nuint v_len, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_covariance_unscaled")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int CovarianceUnscaled(double* jac, nuint jac_len, nuint m, nuint n, double* cov, nuint cov_len, double* work, nuint work_len, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_covariance_unscaled_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int CovarianceUnscaledF32(float* jac, nuint jac_len, nuint m, nuint n, float* cov, nuint cov_len, float* work, nuint work_len, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_standard_errors")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int StandardErrors(double* cov, nuint cov_len, nuint n, double* se, nuint se_len, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_standard_errors_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int StandardErrorsF32(float* cov, nuint cov_len, nuint n, float* se, nuint se_len, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_correlation")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int Correlation(double* cov, nuint cov_len, nuint n, double* corr, nuint corr_len, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_correlation_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int CorrelationF32(float* cov, nuint cov_len, nuint n, float* corr, nuint corr_len, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_levenberg_marquardt_weighted")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int LevenbergMarquardtWeighted(delegate* unmanaged[Cdecl]<double*, nuint, double*, nuint, nint, void> residual, delegate* unmanaged[Cdecl]<double*, nuint, double*, nuint, nint, void> jacobian, nint ctx, double* weights, nuint weights_len, double* x, nuint x_len, nuint m, Options* options, double* work, nuint work_len, Minimum* out_, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_levenberg_marquardt_weighted_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int LevenbergMarquardtWeightedF32(delegate* unmanaged[Cdecl]<float*, nuint, float*, nuint, nint, void> residual, delegate* unmanaged[Cdecl]<float*, nuint, float*, nuint, nint, void> jacobian, nint ctx, float* weights, nuint weights_len, float* x, nuint x_len, nuint m, OptionsF32* options, float* work, nuint work_len, MinimumF32* out_, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_levenberg_marquardt_robust")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int LevenbergMarquardtRobust(delegate* unmanaged[Cdecl]<double*, nuint, double*, nuint, nint, void> residual, delegate* unmanaged[Cdecl]<double*, nuint, double*, nuint, nint, void> jacobian, nint ctx, uint loss, double f_scale, double* x, nuint x_len, nuint m, Options* options, double* work, nuint work_len, Minimum* out_, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_levenberg_marquardt_robust_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int LevenbergMarquardtRobustF32(delegate* unmanaged[Cdecl]<float*, nuint, float*, nuint, nint, void> residual, delegate* unmanaged[Cdecl]<float*, nuint, float*, nuint, nint, void> jacobian, nint ctx, uint loss, float f_scale, float* x, nuint x_len, nuint m, OptionsF32* options, float* work, nuint work_len, MinimumF32* out_, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_nelder_mead_bounded")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int NelderMeadBounded(delegate* unmanaged[Cdecl]<double*, nuint, nint, double> f, nint ctx, double* x, nuint x_len, double* lower, nuint lower_len, double* upper, nuint upper_len, Options* options, double* work, nuint work_len, Minimum* out_, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_nelder_mead_bounded_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int NelderMeadBoundedF32(delegate* unmanaged[Cdecl]<float*, nuint, nint, float> f, nint ctx, float* x, nuint x_len, float* lower, nuint lower_len, float* upper, nuint upper_len, OptionsF32* options, float* work, nuint work_len, MinimumF32* out_, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_powell_bounded")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int PowellBounded(delegate* unmanaged[Cdecl]<double*, nuint, nint, double> f, nint ctx, double* x, nuint x_len, double* lower, nuint lower_len, double* upper, nuint upper_len, Options* options, double* work, nuint work_len, Minimum* out_, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_powell_bounded_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int PowellBoundedF32(delegate* unmanaged[Cdecl]<float*, nuint, nint, float> f, nint ctx, float* x, nuint x_len, float* lower, nuint lower_len, float* upper, nuint upper_len, OptionsF32* options, float* work, nuint work_len, MinimumF32* out_, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_lm_robust_work_len")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial nuint LmRobustWorkLen(nuint m, nuint n);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_nnls")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int Nnls(double* a, nuint a_len, nuint m, nuint n, double* b, nuint b_len, double* x, nuint x_len, double* work, nuint work_len, double* out_residual_norm, uint* out_iterations, nuint* out_free_count, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_nnls_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int NnlsF32(float* a, nuint a_len, nuint m, nuint n, float* b, nuint b_len, float* x, nuint x_len, float* work, nuint work_len, float* out_residual_norm, uint* out_iterations, nuint* out_free_count, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_nnls_weighted")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int NnlsWeighted(double* a, nuint a_len, nuint m, nuint n, double* b, nuint b_len, double* sigma, nuint sigma_len, double* x, nuint x_len, double* work, nuint work_len, double* out_residual_norm, uint* out_iterations, nuint* out_free_count, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_nnls_weighted_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int NnlsWeightedF32(float* a, nuint a_len, nuint m, nuint n, float* b, nuint b_len, float* sigma, nuint sigma_len, float* x, nuint x_len, float* work, nuint work_len, float* out_residual_norm, uint* out_iterations, nuint* out_free_count, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_bounded_least_squares")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int BoundedLeastSquares(double* a, nuint a_len, nuint m, nuint n, double* b, nuint b_len, double* lower, nuint lower_len, double* upper, nuint upper_len, double* x, nuint x_len, double* work, nuint work_len, double* out_residual_norm, uint* out_iterations, nuint* out_free_count, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_bounded_least_squares_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int BoundedLeastSquaresF32(float* a, nuint a_len, nuint m, nuint n, float* b, nuint b_len, float* lower, nuint lower_len, float* upper, nuint upper_len, float* x, nuint x_len, float* work, nuint work_len, float* out_residual_norm, uint* out_iterations, nuint* out_free_count, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_nnls_with_sum_constraint")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int NnlsWithSumConstraint(double* a, nuint a_len, nuint m, nuint n, double* b, nuint b_len, double total, double* x, nuint x_len, double* work, nuint work_len, double* out_residual_norm, uint* out_iterations, nuint* out_free_count, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_nnls_with_sum_constraint_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int NnlsWithSumConstraintF32(float* a, nuint a_len, nuint m, nuint n, float* b, nuint b_len, float total, float* x, nuint x_len, float* work, nuint work_len, float* out_residual_norm, uint* out_iterations, nuint* out_free_count, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_nnls_covariance")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int NnlsCovariance(double* a, nuint a_len, nuint m, nuint n, double* x, nuint x_len, double residual_norm, double* cov, nuint cov_len, double* work, nuint work_len, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_nnls_covariance_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int NnlsCovarianceF32(float* a, nuint a_len, nuint m, nuint n, float* x, nuint x_len, float residual_norm, float* cov, nuint cov_len, float* work, nuint work_len, NativeDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_optimsmall_nnls_work_len")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial nuint NnlsWorkLen(nuint m, nuint n);
}
