// DO NOT EDIT. Written by python3 -I tools/gen_swift.py from the C header.

import CRiceMathOptimSmall

/// Calls `rm_optimsmall_options_default`; throws `OptimSmallError` when the status is not 0.
public func optionsDefault() throws -> Options {
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    var c_out = rm_optimsmall_options()
    status = rm_optimsmall_options_default(&c_out, &detail)
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
    return Options(c_out)
}

private final class Box_golden {
    let f: (Double) -> Double
    init(f: @escaping (Double) -> Double) {
        self.f = f
    }
}

/// Calls `rm_optimsmall_golden`; throws `OptimSmallError` when the status is not 0.
public func golden(_ f: @escaping (Double) -> Double, _ a: Double, _ b: Double, _ options: Options) throws -> Scalar {
    let box = Box_golden(f: f)
    let ctx = Unmanaged.passUnretained(box).toOpaque()
    let t_f: @convention(c) (Double, UnsafeMutableRawPointer?) -> Double = { a0, a1 in
    let cb = Unmanaged<Box_golden>.fromOpaque(a1!).takeUnretainedValue()
    return cb.f(a0) }
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    let c_options = options.c
    var c_out = rm_optimsmall_scalar()
    withUnsafePointer(to: c_options) { p_options in
        status = rm_optimsmall_golden(t_f, ctx, a, b, p_options, &c_out, &detail)
    }
    withExtendedLifetime(box) {}
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
    return Scalar(c_out)
}

private final class Box_brent_min {
    let f: (Double) -> Double
    init(f: @escaping (Double) -> Double) {
        self.f = f
    }
}

/// Calls `rm_optimsmall_brent_min`; throws `OptimSmallError` when the status is not 0.
public func brentMin(_ f: @escaping (Double) -> Double, _ a: Double, _ b: Double, _ options: Options) throws -> Scalar {
    let box = Box_brent_min(f: f)
    let ctx = Unmanaged.passUnretained(box).toOpaque()
    let t_f: @convention(c) (Double, UnsafeMutableRawPointer?) -> Double = { a0, a1 in
    let cb = Unmanaged<Box_brent_min>.fromOpaque(a1!).takeUnretainedValue()
    return cb.f(a0) }
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    let c_options = options.c
    var c_out = rm_optimsmall_scalar()
    withUnsafePointer(to: c_options) { p_options in
        status = rm_optimsmall_brent_min(t_f, ctx, a, b, p_options, &c_out, &detail)
    }
    withExtendedLifetime(box) {}
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
    return Scalar(c_out)
}

private final class Box_bracket_min {
    let f: (Double) -> Double
    init(f: @escaping (Double) -> Double) {
        self.f = f
    }
}

/// Calls `rm_optimsmall_bracket_min`; throws `OptimSmallError` when the status is not 0.
public func bracketMin(_ f: @escaping (Double) -> Double, _ a: Double, _ b: Double, _ options: Options) throws -> Bracket {
    let box = Box_bracket_min(f: f)
    let ctx = Unmanaged.passUnretained(box).toOpaque()
    let t_f: @convention(c) (Double, UnsafeMutableRawPointer?) -> Double = { a0, a1 in
    let cb = Unmanaged<Box_bracket_min>.fromOpaque(a1!).takeUnretainedValue()
    return cb.f(a0) }
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    let c_options = options.c
    var c_out = rm_optimsmall_bracket()
    withUnsafePointer(to: c_options) { p_options in
        status = rm_optimsmall_bracket_min(t_f, ctx, a, b, p_options, &c_out, &detail)
    }
    withExtendedLifetime(box) {}
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
    return Bracket(c_out)
}

/// Calls `rm_optimsmall_cholesky_factor`; throws `OptimSmallError` when the status is not 0.
public func choleskyFactor(_ a: inout [Double], _ n: Int) throws {
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    a.withUnsafeMutableBufferPointer { p_a in
        status = rm_optimsmall_cholesky_factor(outPtr(p_a), p_a.count, n, &detail)
    }
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
}

/// Calls `rm_optimsmall_cholesky_solve`; throws `OptimSmallError` when the status is not 0.
public func choleskySolve(_ l: [Double], _ n: Int, _ b: inout [Double]) throws {
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    l.withUnsafeBufferPointer { p_l in
        b.withUnsafeMutableBufferPointer { p_b in
            status = rm_optimsmall_cholesky_solve(inPtr(p_l), p_l.count, n, outPtr(p_b), p_b.count, &detail)
        }
    }
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
}

/// Calls `rm_optimsmall_covariance`; throws `OptimSmallError` when the status is not 0.
public func covariance(_ jac: [Double], _ m: Int, _ n: Int, _ cost: Double, _ cov: inout [Double]) throws {
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    var work = [Double](repeating: 0, count: 4 * (max(m, n) + 4) * (max(m, n) + 4))
    jac.withUnsafeBufferPointer { p_jac in
        cov.withUnsafeMutableBufferPointer { p_cov in
            work.withUnsafeMutableBufferPointer { p_work in
                status = rm_optimsmall_covariance(inPtr(p_jac), p_jac.count, m, n, cost, outPtr(p_cov), p_cov.count, outPtr(p_work), p_work.count, &detail)
            }
        }
    }
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
}

private final class Box_gradient_fd {
    let f: (UnsafeBufferPointer<Double>) -> Double
    init(f: @escaping (UnsafeBufferPointer<Double>) -> Double) {
        self.f = f
    }
}

/// Calls `rm_optimsmall_gradient_fd`; throws `OptimSmallError` when the status is not 0.
public func gradientFd(_ f: @escaping (UnsafeBufferPointer<Double>) -> Double, _ x: inout [Double], _ g: inout [Double]) throws -> UInt32 {
    let box = Box_gradient_fd(f: f)
    let ctx = Unmanaged.passUnretained(box).toOpaque()
    let t_f: @convention(c) (UnsafePointer<Double>?, Int, UnsafeMutableRawPointer?) -> Double = { a0, a1, a2 in
    let cb = Unmanaged<Box_gradient_fd>.fromOpaque(a2!).takeUnretainedValue()
    return cb.f(UnsafeBufferPointer(start: a0, count: a1)) }
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    var c_out_evaluations: UInt32 = 0
    x.withUnsafeMutableBufferPointer { p_x in
        g.withUnsafeMutableBufferPointer { p_g in
            status = rm_optimsmall_gradient_fd(t_f, ctx, outPtr(p_x), p_x.count, outPtr(p_g), p_g.count, &c_out_evaluations, &detail)
        }
    }
    withExtendedLifetime(box) {}
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
    return c_out_evaluations
}

private final class Box_jacobian_fd {
    let f: (UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void
    init(f: @escaping (UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void) {
        self.f = f
    }
}

/// Calls `rm_optimsmall_jacobian_fd`; throws `OptimSmallError` when the status is not 0.
public func jacobianFd(_ f: @escaping (UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void, _ x: inout [Double], _ r0: [Double], _ jac: inout [Double]) throws -> UInt32 {
    let box = Box_jacobian_fd(f: f)
    let ctx = Unmanaged.passUnretained(box).toOpaque()
    let t_f: @convention(c) (UnsafePointer<Double>?, Int, UnsafeMutablePointer<Double>?, Int, UnsafeMutableRawPointer?) -> Void = { a0, a1, a2, a3, a4 in
    let cb = Unmanaged<Box_jacobian_fd>.fromOpaque(a4!).takeUnretainedValue()
    return cb.f(UnsafeBufferPointer(start: a0, count: a1), UnsafeMutableBufferPointer(start: a2, count: a3)) }
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    var work = [Double](repeating: 0, count: 4 * (max(x.count, r0.count, jac.count) + 4) * (max(x.count, r0.count, jac.count) + 4))
    var c_out_evaluations: UInt32 = 0
    x.withUnsafeMutableBufferPointer { p_x in
        r0.withUnsafeBufferPointer { p_r0 in
            jac.withUnsafeMutableBufferPointer { p_jac in
                work.withUnsafeMutableBufferPointer { p_work in
                    status = rm_optimsmall_jacobian_fd(t_f, ctx, outPtr(p_x), p_x.count, inPtr(p_r0), p_r0.count, outPtr(p_jac), p_jac.count, outPtr(p_work), p_work.count, &c_out_evaluations, &detail)
                }
            }
        }
    }
    withExtendedLifetime(box) {}
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
    return c_out_evaluations
}

private final class Box_nelder_mead {
    let f: (UnsafeBufferPointer<Double>) -> Double
    init(f: @escaping (UnsafeBufferPointer<Double>) -> Double) {
        self.f = f
    }
}

/// Calls `rm_optimsmall_nelder_mead`; throws `OptimSmallError` when the status is not 0.
public func nelderMead(_ f: @escaping (UnsafeBufferPointer<Double>) -> Double, _ x: inout [Double], _ options: Options) throws -> Minimum {
    let box = Box_nelder_mead(f: f)
    let ctx = Unmanaged.passUnretained(box).toOpaque()
    let t_f: @convention(c) (UnsafePointer<Double>?, Int, UnsafeMutableRawPointer?) -> Double = { a0, a1, a2 in
    let cb = Unmanaged<Box_nelder_mead>.fromOpaque(a2!).takeUnretainedValue()
    return cb.f(UnsafeBufferPointer(start: a0, count: a1)) }
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    let c_options = options.c
    var work = [Double](repeating: 0, count: rm_optimsmall_nelder_mead_work_len(x.count))
    var c_out = rm_optimsmall_minimum()
    x.withUnsafeMutableBufferPointer { p_x in
        withUnsafePointer(to: c_options) { p_options in
            work.withUnsafeMutableBufferPointer { p_work in
                status = rm_optimsmall_nelder_mead(t_f, ctx, outPtr(p_x), p_x.count, p_options, outPtr(p_work), p_work.count, &c_out, &detail)
            }
        }
    }
    withExtendedLifetime(box) {}
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
    return Minimum(c_out)
}

private final class Box_powell {
    let f: (UnsafeBufferPointer<Double>) -> Double
    init(f: @escaping (UnsafeBufferPointer<Double>) -> Double) {
        self.f = f
    }
}

/// Calls `rm_optimsmall_powell`; throws `OptimSmallError` when the status is not 0.
public func powell(_ f: @escaping (UnsafeBufferPointer<Double>) -> Double, _ x: inout [Double], _ options: Options) throws -> Minimum {
    let box = Box_powell(f: f)
    let ctx = Unmanaged.passUnretained(box).toOpaque()
    let t_f: @convention(c) (UnsafePointer<Double>?, Int, UnsafeMutableRawPointer?) -> Double = { a0, a1, a2 in
    let cb = Unmanaged<Box_powell>.fromOpaque(a2!).takeUnretainedValue()
    return cb.f(UnsafeBufferPointer(start: a0, count: a1)) }
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    let c_options = options.c
    var work = [Double](repeating: 0, count: rm_optimsmall_powell_work_len(x.count))
    var c_out = rm_optimsmall_minimum()
    x.withUnsafeMutableBufferPointer { p_x in
        withUnsafePointer(to: c_options) { p_options in
            work.withUnsafeMutableBufferPointer { p_work in
                status = rm_optimsmall_powell(t_f, ctx, outPtr(p_x), p_x.count, p_options, outPtr(p_work), p_work.count, &c_out, &detail)
            }
        }
    }
    withExtendedLifetime(box) {}
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
    return Minimum(c_out)
}

private final class Box_bfgs {
    let f: (UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Double
    init(f: @escaping (UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Double) {
        self.f = f
    }
}

/// Calls `rm_optimsmall_bfgs`; throws `OptimSmallError` when the status is not 0.
public func bfgs(_ f: @escaping (UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Double, _ x: inout [Double], _ options: Options) throws -> Minimum {
    let box = Box_bfgs(f: f)
    let ctx = Unmanaged.passUnretained(box).toOpaque()
    let t_f: @convention(c) (UnsafePointer<Double>?, Int, UnsafeMutablePointer<Double>?, UnsafeMutableRawPointer?) -> Double = { a0, a1, a2, a3 in
    let cb = Unmanaged<Box_bfgs>.fromOpaque(a3!).takeUnretainedValue()
    return cb.f(UnsafeBufferPointer(start: a0, count: a1), UnsafeMutableBufferPointer(start: a2, count: a1)) }
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    let c_options = options.c
    var work = [Double](repeating: 0, count: rm_optimsmall_bfgs_work_len(x.count))
    var c_out = rm_optimsmall_minimum()
    x.withUnsafeMutableBufferPointer { p_x in
        withUnsafePointer(to: c_options) { p_options in
            work.withUnsafeMutableBufferPointer { p_work in
                status = rm_optimsmall_bfgs(t_f, ctx, outPtr(p_x), p_x.count, p_options, outPtr(p_work), p_work.count, &c_out, &detail)
            }
        }
    }
    withExtendedLifetime(box) {}
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
    return Minimum(c_out)
}

private final class Box_bfgs_fd {
    let f: (UnsafeBufferPointer<Double>) -> Double
    init(f: @escaping (UnsafeBufferPointer<Double>) -> Double) {
        self.f = f
    }
}

/// Calls `rm_optimsmall_bfgs_fd`; throws `OptimSmallError` when the status is not 0.
public func bfgsFd(_ f: @escaping (UnsafeBufferPointer<Double>) -> Double, _ x: inout [Double], _ options: Options) throws -> Minimum {
    let box = Box_bfgs_fd(f: f)
    let ctx = Unmanaged.passUnretained(box).toOpaque()
    let t_f: @convention(c) (UnsafePointer<Double>?, Int, UnsafeMutableRawPointer?) -> Double = { a0, a1, a2 in
    let cb = Unmanaged<Box_bfgs_fd>.fromOpaque(a2!).takeUnretainedValue()
    return cb.f(UnsafeBufferPointer(start: a0, count: a1)) }
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    let c_options = options.c
    var work = [Double](repeating: 0, count: rm_optimsmall_bfgs_fd_work_len(x.count))
    var c_out = rm_optimsmall_minimum()
    x.withUnsafeMutableBufferPointer { p_x in
        withUnsafePointer(to: c_options) { p_options in
            work.withUnsafeMutableBufferPointer { p_work in
                status = rm_optimsmall_bfgs_fd(t_f, ctx, outPtr(p_x), p_x.count, p_options, outPtr(p_work), p_work.count, &c_out, &detail)
            }
        }
    }
    withExtendedLifetime(box) {}
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
    return Minimum(c_out)
}

private final class Box_lbfgs {
    let f: (UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Double
    init(f: @escaping (UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Double) {
        self.f = f
    }
}

/// Calls `rm_optimsmall_lbfgs`; throws `OptimSmallError` when the status is not 0.
public func lbfgs(_ f: @escaping (UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Double, _ x: inout [Double], _ history: Int, _ options: Options) throws -> Minimum {
    let box = Box_lbfgs(f: f)
    let ctx = Unmanaged.passUnretained(box).toOpaque()
    let t_f: @convention(c) (UnsafePointer<Double>?, Int, UnsafeMutablePointer<Double>?, UnsafeMutableRawPointer?) -> Double = { a0, a1, a2, a3 in
    let cb = Unmanaged<Box_lbfgs>.fromOpaque(a3!).takeUnretainedValue()
    return cb.f(UnsafeBufferPointer(start: a0, count: a1), UnsafeMutableBufferPointer(start: a2, count: a1)) }
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    let c_options = options.c
    var work = [Double](repeating: 0, count: rm_optimsmall_lbfgs_work_len(x.count, history))
    var c_out = rm_optimsmall_minimum()
    x.withUnsafeMutableBufferPointer { p_x in
        withUnsafePointer(to: c_options) { p_options in
            work.withUnsafeMutableBufferPointer { p_work in
                status = rm_optimsmall_lbfgs(t_f, ctx, outPtr(p_x), p_x.count, history, p_options, outPtr(p_work), p_work.count, &c_out, &detail)
            }
        }
    }
    withExtendedLifetime(box) {}
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
    return Minimum(c_out)
}

private final class Box_levenberg_marquardt {
    let residual: (UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void
    let jacobian: (UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void
    init(residual: @escaping (UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void, jacobian: @escaping (UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void) {
        self.residual = residual
        self.jacobian = jacobian
    }
}

/// Calls `rm_optimsmall_levenberg_marquardt`; throws `OptimSmallError` when the status is not 0.
public func levenbergMarquardt(_ residual: @escaping (UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void, _ jacobian: @escaping (UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void, _ x: inout [Double], _ m: Int, _ options: Options) throws -> Minimum {
    let box = Box_levenberg_marquardt(residual: residual, jacobian: jacobian)
    let ctx = Unmanaged.passUnretained(box).toOpaque()
    let t_residual: @convention(c) (UnsafePointer<Double>?, Int, UnsafeMutablePointer<Double>?, Int, UnsafeMutableRawPointer?) -> Void = { a0, a1, a2, a3, a4 in
    let cb = Unmanaged<Box_levenberg_marquardt>.fromOpaque(a4!).takeUnretainedValue()
    return cb.residual(UnsafeBufferPointer(start: a0, count: a1), UnsafeMutableBufferPointer(start: a2, count: a3)) }
    let t_jacobian: @convention(c) (UnsafePointer<Double>?, Int, UnsafeMutablePointer<Double>?, Int, UnsafeMutableRawPointer?) -> Void = { a0, a1, a2, a3, a4 in
    let cb = Unmanaged<Box_levenberg_marquardt>.fromOpaque(a4!).takeUnretainedValue()
    return cb.jacobian(UnsafeBufferPointer(start: a0, count: a1), UnsafeMutableBufferPointer(start: a2, count: a3)) }
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    let c_options = options.c
    var work = [Double](repeating: 0, count: rm_optimsmall_lm_work_len(m, x.count))
    var c_out = rm_optimsmall_minimum()
    x.withUnsafeMutableBufferPointer { p_x in
        withUnsafePointer(to: c_options) { p_options in
            work.withUnsafeMutableBufferPointer { p_work in
                status = rm_optimsmall_levenberg_marquardt(t_residual, t_jacobian, ctx, outPtr(p_x), p_x.count, m, p_options, outPtr(p_work), p_work.count, &c_out, &detail)
            }
        }
    }
    withExtendedLifetime(box) {}
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
    return Minimum(c_out)
}

private final class Box_levenberg_marquardt_fd {
    let residual: (UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void
    init(residual: @escaping (UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void) {
        self.residual = residual
    }
}

/// Calls `rm_optimsmall_levenberg_marquardt_fd`; throws `OptimSmallError` when the status is not 0.
public func levenbergMarquardtFd(_ residual: @escaping (UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void, _ x: inout [Double], _ m: Int, _ options: Options) throws -> Minimum {
    let box = Box_levenberg_marquardt_fd(residual: residual)
    let ctx = Unmanaged.passUnretained(box).toOpaque()
    let t_residual: @convention(c) (UnsafePointer<Double>?, Int, UnsafeMutablePointer<Double>?, Int, UnsafeMutableRawPointer?) -> Void = { a0, a1, a2, a3, a4 in
    let cb = Unmanaged<Box_levenberg_marquardt_fd>.fromOpaque(a4!).takeUnretainedValue()
    return cb.residual(UnsafeBufferPointer(start: a0, count: a1), UnsafeMutableBufferPointer(start: a2, count: a3)) }
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    let c_options = options.c
    var work = [Double](repeating: 0, count: rm_optimsmall_lm_work_len(m, x.count))
    var c_out = rm_optimsmall_minimum()
    x.withUnsafeMutableBufferPointer { p_x in
        withUnsafePointer(to: c_options) { p_options in
            work.withUnsafeMutableBufferPointer { p_work in
                status = rm_optimsmall_levenberg_marquardt_fd(t_residual, ctx, outPtr(p_x), p_x.count, m, p_options, outPtr(p_work), p_work.count, &c_out, &detail)
            }
        }
    }
    withExtendedLifetime(box) {}
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
    return Minimum(c_out)
}

/// Calls `rm_optimsmall_nelder_mead_work_len`.
public func nelderMeadWorkLen(_ n: Int) -> Int {
    rm_optimsmall_nelder_mead_work_len(n)
}

/// Calls `rm_optimsmall_powell_work_len`.
public func powellWorkLen(_ n: Int) -> Int {
    rm_optimsmall_powell_work_len(n)
}

/// Calls `rm_optimsmall_bfgs_work_len`.
public func bfgsWorkLen(_ n: Int) -> Int {
    rm_optimsmall_bfgs_work_len(n)
}

/// Calls `rm_optimsmall_bfgs_fd_work_len`.
public func bfgsFdWorkLen(_ n: Int) -> Int {
    rm_optimsmall_bfgs_fd_work_len(n)
}

/// Calls `rm_optimsmall_lbfgs_work_len`.
public func lbfgsWorkLen(_ n: Int, _ history: Int) -> Int {
    rm_optimsmall_lbfgs_work_len(n, history)
}

/// Calls `rm_optimsmall_lm_work_len`.
public func lmWorkLen(_ m: Int, _ n: Int) -> Int {
    rm_optimsmall_lm_work_len(m, n)
}

private final class Box_gradient_richardson {
    let f: (UnsafeBufferPointer<Double>) -> Double
    init(f: @escaping (UnsafeBufferPointer<Double>) -> Double) {
        self.f = f
    }
}

/// Calls `rm_optimsmall_gradient_richardson`; throws `OptimSmallError` when the status is not 0.
public func gradientRichardson(_ f: @escaping (UnsafeBufferPointer<Double>) -> Double, _ x: inout [Double], _ g: inout [Double]) throws -> UInt32 {
    let box = Box_gradient_richardson(f: f)
    let ctx = Unmanaged.passUnretained(box).toOpaque()
    let t_f: @convention(c) (UnsafePointer<Double>?, Int, UnsafeMutableRawPointer?) -> Double = { a0, a1, a2 in
    let cb = Unmanaged<Box_gradient_richardson>.fromOpaque(a2!).takeUnretainedValue()
    return cb.f(UnsafeBufferPointer(start: a0, count: a1)) }
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    var c_out_evaluations: UInt32 = 0
    x.withUnsafeMutableBufferPointer { p_x in
        g.withUnsafeMutableBufferPointer { p_g in
            status = rm_optimsmall_gradient_richardson(t_f, ctx, outPtr(p_x), p_x.count, outPtr(p_g), p_g.count, &c_out_evaluations, &detail)
        }
    }
    withExtendedLifetime(box) {}
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
    return c_out_evaluations
}

private final class Box_derivative_richardson {
    let f: (Double) -> Double
    init(f: @escaping (Double) -> Double) {
        self.f = f
    }
}

/// Calls `rm_optimsmall_derivative_richardson`; throws `OptimSmallError` when the status is not 0.
public func derivativeRichardson(_ f: @escaping (Double) -> Double, _ x: Double) throws -> DerivativeRichardsonResult {
    let box = Box_derivative_richardson(f: f)
    let ctx = Unmanaged.passUnretained(box).toOpaque()
    let t_f: @convention(c) (Double, UnsafeMutableRawPointer?) -> Double = { a0, a1 in
    let cb = Unmanaged<Box_derivative_richardson>.fromOpaque(a1!).takeUnretainedValue()
    return cb.f(a0) }
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    var c_out: Double = Double(0)
    var c_out_evaluations: UInt32 = 0
    status = rm_optimsmall_derivative_richardson(t_f, ctx, x, &c_out, &c_out_evaluations, &detail)
    withExtendedLifetime(box) {}
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
    return DerivativeRichardsonResult(value: c_out, evaluations: c_out_evaluations)
}

private final class Box_hessian_fd {
    let f: (UnsafeBufferPointer<Double>) -> Double
    init(f: @escaping (UnsafeBufferPointer<Double>) -> Double) {
        self.f = f
    }
}

/// Calls `rm_optimsmall_hessian_fd`; throws `OptimSmallError` when the status is not 0.
public func hessianFd(_ f: @escaping (UnsafeBufferPointer<Double>) -> Double, _ x: inout [Double], _ hess: inout [Double]) throws -> UInt32 {
    let box = Box_hessian_fd(f: f)
    let ctx = Unmanaged.passUnretained(box).toOpaque()
    let t_f: @convention(c) (UnsafePointer<Double>?, Int, UnsafeMutableRawPointer?) -> Double = { a0, a1, a2 in
    let cb = Unmanaged<Box_hessian_fd>.fromOpaque(a2!).takeUnretainedValue()
    return cb.f(UnsafeBufferPointer(start: a0, count: a1)) }
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    var c_out_evaluations: UInt32 = 0
    x.withUnsafeMutableBufferPointer { p_x in
        hess.withUnsafeMutableBufferPointer { p_hess in
            status = rm_optimsmall_hessian_fd(t_f, ctx, outPtr(p_x), p_x.count, outPtr(p_hess), p_hess.count, &c_out_evaluations, &detail)
        }
    }
    withExtendedLifetime(box) {}
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
    return c_out_evaluations
}

/// Calls `rm_optimsmall_cholesky_logdet`; throws `OptimSmallError` when the status is not 0.
public func choleskyLogdet(_ l: [Double], _ n: Int) throws -> Double {
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    var c_out: Double = Double(0)
    l.withUnsafeBufferPointer { p_l in
        status = rm_optimsmall_cholesky_logdet(inPtr(p_l), p_l.count, n, &c_out, &detail)
    }
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
    return c_out
}

/// Calls `rm_optimsmall_cholesky_inverse`; throws `OptimSmallError` when the status is not 0.
public func choleskyInverse(_ l: [Double], _ n: Int, _ out: inout [Double]) throws {
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    l.withUnsafeBufferPointer { p_l in
        out.withUnsafeMutableBufferPointer { p_out in
            status = rm_optimsmall_cholesky_inverse(inPtr(p_l), p_l.count, n, outPtr(p_out), p_out.count, &detail)
        }
    }
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
}

/// Calls `rm_optimsmall_cholesky_rank1_update`; throws `OptimSmallError` when the status is not 0.
public func choleskyRank1Update(_ l: inout [Double], _ n: Int, _ v: inout [Double]) throws {
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    l.withUnsafeMutableBufferPointer { p_l in
        v.withUnsafeMutableBufferPointer { p_v in
            status = rm_optimsmall_cholesky_rank1_update(outPtr(p_l), p_l.count, n, outPtr(p_v), p_v.count, &detail)
        }
    }
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
}

/// Calls `rm_optimsmall_covariance_unscaled`; throws `OptimSmallError` when the status is not 0.
public func covarianceUnscaled(_ jac: [Double], _ m: Int, _ n: Int, _ cov: inout [Double]) throws {
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    var work = [Double](repeating: 0, count: 4 * (max(m, n) + 4) * (max(m, n) + 4))
    jac.withUnsafeBufferPointer { p_jac in
        cov.withUnsafeMutableBufferPointer { p_cov in
            work.withUnsafeMutableBufferPointer { p_work in
                status = rm_optimsmall_covariance_unscaled(inPtr(p_jac), p_jac.count, m, n, outPtr(p_cov), p_cov.count, outPtr(p_work), p_work.count, &detail)
            }
        }
    }
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
}

/// Calls `rm_optimsmall_standard_errors`; throws `OptimSmallError` when the status is not 0.
public func standardErrors(_ cov: [Double], _ n: Int, _ se: inout [Double]) throws {
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    cov.withUnsafeBufferPointer { p_cov in
        se.withUnsafeMutableBufferPointer { p_se in
            status = rm_optimsmall_standard_errors(inPtr(p_cov), p_cov.count, n, outPtr(p_se), p_se.count, &detail)
        }
    }
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
}

/// Calls `rm_optimsmall_correlation`; throws `OptimSmallError` when the status is not 0.
public func correlation(_ cov: [Double], _ n: Int, _ corr: inout [Double]) throws {
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    cov.withUnsafeBufferPointer { p_cov in
        corr.withUnsafeMutableBufferPointer { p_corr in
            status = rm_optimsmall_correlation(inPtr(p_cov), p_cov.count, n, outPtr(p_corr), p_corr.count, &detail)
        }
    }
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
}

private final class Box_levenberg_marquardt_weighted {
    let residual: (UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void
    let jacobian: (UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void
    init(residual: @escaping (UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void, jacobian: @escaping (UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void) {
        self.residual = residual
        self.jacobian = jacobian
    }
}

/// Calls `rm_optimsmall_levenberg_marquardt_weighted`; throws `OptimSmallError` when the status is not 0.
public func levenbergMarquardtWeighted(_ residual: @escaping (UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void, _ jacobian: @escaping (UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void, _ weights: [Double], _ x: inout [Double], _ m: Int, _ options: Options) throws -> Minimum {
    let box = Box_levenberg_marquardt_weighted(residual: residual, jacobian: jacobian)
    let ctx = Unmanaged.passUnretained(box).toOpaque()
    let t_residual: @convention(c) (UnsafePointer<Double>?, Int, UnsafeMutablePointer<Double>?, Int, UnsafeMutableRawPointer?) -> Void = { a0, a1, a2, a3, a4 in
    let cb = Unmanaged<Box_levenberg_marquardt_weighted>.fromOpaque(a4!).takeUnretainedValue()
    return cb.residual(UnsafeBufferPointer(start: a0, count: a1), UnsafeMutableBufferPointer(start: a2, count: a3)) }
    let t_jacobian: @convention(c) (UnsafePointer<Double>?, Int, UnsafeMutablePointer<Double>?, Int, UnsafeMutableRawPointer?) -> Void = { a0, a1, a2, a3, a4 in
    let cb = Unmanaged<Box_levenberg_marquardt_weighted>.fromOpaque(a4!).takeUnretainedValue()
    return cb.jacobian(UnsafeBufferPointer(start: a0, count: a1), UnsafeMutableBufferPointer(start: a2, count: a3)) }
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    let c_options = options.c
    var work = [Double](repeating: 0, count: rm_optimsmall_lm_work_len(m, x.count))
    var c_out = rm_optimsmall_minimum()
    weights.withUnsafeBufferPointer { p_weights in
        x.withUnsafeMutableBufferPointer { p_x in
            withUnsafePointer(to: c_options) { p_options in
                work.withUnsafeMutableBufferPointer { p_work in
                    status = rm_optimsmall_levenberg_marquardt_weighted(t_residual, t_jacobian, ctx, inPtr(p_weights), p_weights.count, outPtr(p_x), p_x.count, m, p_options, outPtr(p_work), p_work.count, &c_out, &detail)
                }
            }
        }
    }
    withExtendedLifetime(box) {}
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
    return Minimum(c_out)
}

private final class Box_levenberg_marquardt_robust {
    let residual: (UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void
    let jacobian: (UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void
    init(residual: @escaping (UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void, jacobian: @escaping (UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void) {
        self.residual = residual
        self.jacobian = jacobian
    }
}

/// Calls `rm_optimsmall_levenberg_marquardt_robust`; throws `OptimSmallError` when the status is not 0.
public func levenbergMarquardtRobust(_ residual: @escaping (UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void, _ jacobian: @escaping (UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void, _ loss: UInt32, _ fScale: Double, _ x: inout [Double], _ m: Int, _ options: Options) throws -> Minimum {
    let box = Box_levenberg_marquardt_robust(residual: residual, jacobian: jacobian)
    let ctx = Unmanaged.passUnretained(box).toOpaque()
    let t_residual: @convention(c) (UnsafePointer<Double>?, Int, UnsafeMutablePointer<Double>?, Int, UnsafeMutableRawPointer?) -> Void = { a0, a1, a2, a3, a4 in
    let cb = Unmanaged<Box_levenberg_marquardt_robust>.fromOpaque(a4!).takeUnretainedValue()
    return cb.residual(UnsafeBufferPointer(start: a0, count: a1), UnsafeMutableBufferPointer(start: a2, count: a3)) }
    let t_jacobian: @convention(c) (UnsafePointer<Double>?, Int, UnsafeMutablePointer<Double>?, Int, UnsafeMutableRawPointer?) -> Void = { a0, a1, a2, a3, a4 in
    let cb = Unmanaged<Box_levenberg_marquardt_robust>.fromOpaque(a4!).takeUnretainedValue()
    return cb.jacobian(UnsafeBufferPointer(start: a0, count: a1), UnsafeMutableBufferPointer(start: a2, count: a3)) }
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    let c_options = options.c
    var work = [Double](repeating: 0, count: rm_optimsmall_lm_robust_work_len(m, x.count))
    var c_out = rm_optimsmall_minimum()
    x.withUnsafeMutableBufferPointer { p_x in
        withUnsafePointer(to: c_options) { p_options in
            work.withUnsafeMutableBufferPointer { p_work in
                status = rm_optimsmall_levenberg_marquardt_robust(t_residual, t_jacobian, ctx, loss, fScale, outPtr(p_x), p_x.count, m, p_options, outPtr(p_work), p_work.count, &c_out, &detail)
            }
        }
    }
    withExtendedLifetime(box) {}
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
    return Minimum(c_out)
}

private final class Box_nelder_mead_bounded {
    let f: (UnsafeBufferPointer<Double>) -> Double
    init(f: @escaping (UnsafeBufferPointer<Double>) -> Double) {
        self.f = f
    }
}

/// Calls `rm_optimsmall_nelder_mead_bounded`; throws `OptimSmallError` when the status is not 0.
public func nelderMeadBounded(_ f: @escaping (UnsafeBufferPointer<Double>) -> Double, _ x: inout [Double], _ lower: [Double], _ upper: [Double], _ options: Options) throws -> Minimum {
    let box = Box_nelder_mead_bounded(f: f)
    let ctx = Unmanaged.passUnretained(box).toOpaque()
    let t_f: @convention(c) (UnsafePointer<Double>?, Int, UnsafeMutableRawPointer?) -> Double = { a0, a1, a2 in
    let cb = Unmanaged<Box_nelder_mead_bounded>.fromOpaque(a2!).takeUnretainedValue()
    return cb.f(UnsafeBufferPointer(start: a0, count: a1)) }
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    let c_options = options.c
    var work = [Double](repeating: 0, count: 4 * (max(x.count, lower.count, upper.count) + 4) * (max(x.count, lower.count, upper.count) + 4))
    var c_out = rm_optimsmall_minimum()
    x.withUnsafeMutableBufferPointer { p_x in
        lower.withUnsafeBufferPointer { p_lower in
            upper.withUnsafeBufferPointer { p_upper in
                withUnsafePointer(to: c_options) { p_options in
                    work.withUnsafeMutableBufferPointer { p_work in
                        status = rm_optimsmall_nelder_mead_bounded(t_f, ctx, outPtr(p_x), p_x.count, inPtr(p_lower), p_lower.count, inPtr(p_upper), p_upper.count, p_options, outPtr(p_work), p_work.count, &c_out, &detail)
                    }
                }
            }
        }
    }
    withExtendedLifetime(box) {}
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
    return Minimum(c_out)
}

private final class Box_powell_bounded {
    let f: (UnsafeBufferPointer<Double>) -> Double
    init(f: @escaping (UnsafeBufferPointer<Double>) -> Double) {
        self.f = f
    }
}

/// Calls `rm_optimsmall_powell_bounded`; throws `OptimSmallError` when the status is not 0.
public func powellBounded(_ f: @escaping (UnsafeBufferPointer<Double>) -> Double, _ x: inout [Double], _ lower: [Double], _ upper: [Double], _ options: Options) throws -> Minimum {
    let box = Box_powell_bounded(f: f)
    let ctx = Unmanaged.passUnretained(box).toOpaque()
    let t_f: @convention(c) (UnsafePointer<Double>?, Int, UnsafeMutableRawPointer?) -> Double = { a0, a1, a2 in
    let cb = Unmanaged<Box_powell_bounded>.fromOpaque(a2!).takeUnretainedValue()
    return cb.f(UnsafeBufferPointer(start: a0, count: a1)) }
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    let c_options = options.c
    var work = [Double](repeating: 0, count: 4 * (max(x.count, lower.count, upper.count) + 4) * (max(x.count, lower.count, upper.count) + 4))
    var c_out = rm_optimsmall_minimum()
    x.withUnsafeMutableBufferPointer { p_x in
        lower.withUnsafeBufferPointer { p_lower in
            upper.withUnsafeBufferPointer { p_upper in
                withUnsafePointer(to: c_options) { p_options in
                    work.withUnsafeMutableBufferPointer { p_work in
                        status = rm_optimsmall_powell_bounded(t_f, ctx, outPtr(p_x), p_x.count, inPtr(p_lower), p_lower.count, inPtr(p_upper), p_upper.count, p_options, outPtr(p_work), p_work.count, &c_out, &detail)
                    }
                }
            }
        }
    }
    withExtendedLifetime(box) {}
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
    return Minimum(c_out)
}

private final class Box_odr_fit {
    let model: (UnsafeBufferPointer<Double>, UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void
    let deriv: (UnsafeBufferPointer<Double>, UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void
    init(model: @escaping (UnsafeBufferPointer<Double>, UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void, deriv: @escaping (UnsafeBufferPointer<Double>, UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void) {
        self.model = model
        self.deriv = deriv
    }
}

/// Calls `rm_optimsmall_odr_fit`; throws `OptimSmallError` when the status is not 0.
public func odrFit(_ model: @escaping (UnsafeBufferPointer<Double>, UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void, _ deriv: @escaping (UnsafeBufferPointer<Double>, UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void, _ n: Int, _ m: Int, _ q: Int, _ x: [Double], _ y: [Double], _ sigmaX: [Double], _ sigmaY: [Double], _ beta: inout [Double], _ delta: inout [Double], _ cov: inout [Double], _ options: Options) throws -> Odr {
    let box = Box_odr_fit(model: model, deriv: deriv)
    let ctx = Unmanaged.passUnretained(box).toOpaque()
    let t_model: @convention(c) (UnsafePointer<Double>?, Int, UnsafePointer<Double>?, Int, UnsafeMutablePointer<Double>?, Int, UnsafeMutableRawPointer?) -> Void = { a0, a1, a2, a3, a4, a5, a6 in
    let cb = Unmanaged<Box_odr_fit>.fromOpaque(a6!).takeUnretainedValue()
    return cb.model(UnsafeBufferPointer(start: a0, count: a1), UnsafeBufferPointer(start: a2, count: a3), UnsafeMutableBufferPointer(start: a4, count: a5)) }
    let t_deriv: @convention(c) (UnsafePointer<Double>?, Int, UnsafePointer<Double>?, Int, UnsafeMutablePointer<Double>?, Int, UnsafeMutablePointer<Double>?, Int, UnsafeMutableRawPointer?) -> Void = { a0, a1, a2, a3, a4, a5, a6, a7, a8 in
    let cb = Unmanaged<Box_odr_fit>.fromOpaque(a8!).takeUnretainedValue()
    return cb.deriv(UnsafeBufferPointer(start: a0, count: a1), UnsafeBufferPointer(start: a2, count: a3), UnsafeMutableBufferPointer(start: a4, count: a5), UnsafeMutableBufferPointer(start: a6, count: a7)) }
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    let c_options = options.c
    var work = [Double](repeating: 0, count: 4 * (max(n, m, q) + 4) * (max(n, m, q) + 4))
    var c_out = rm_optimsmall_odr()
    x.withUnsafeBufferPointer { p_x in
        y.withUnsafeBufferPointer { p_y in
            sigmaX.withUnsafeBufferPointer { p_sigmaX in
                sigmaY.withUnsafeBufferPointer { p_sigmaY in
                    beta.withUnsafeMutableBufferPointer { p_beta in
                        delta.withUnsafeMutableBufferPointer { p_delta in
                            cov.withUnsafeMutableBufferPointer { p_cov in
                                withUnsafePointer(to: c_options) { p_options in
                                    work.withUnsafeMutableBufferPointer { p_work in
                                        status = rm_optimsmall_odr_fit(t_model, t_deriv, ctx, n, m, q, inPtr(p_x), p_x.count, inPtr(p_y), p_y.count, inPtr(p_sigmaX), p_sigmaX.count, inPtr(p_sigmaY), p_sigmaY.count, outPtr(p_beta), p_beta.count, outPtr(p_delta), p_delta.count, outPtr(p_cov), p_cov.count, p_options, outPtr(p_work), p_work.count, &c_out, &detail)
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    withExtendedLifetime(box) {}
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
    return Odr(c_out)
}

private final class Box_odr_fit_cov {
    let model: (UnsafeBufferPointer<Double>, UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void
    let deriv: (UnsafeBufferPointer<Double>, UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void
    init(model: @escaping (UnsafeBufferPointer<Double>, UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void, deriv: @escaping (UnsafeBufferPointer<Double>, UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void) {
        self.model = model
        self.deriv = deriv
    }
}

/// Calls `rm_optimsmall_odr_fit_cov`; throws `OptimSmallError` when the status is not 0.
public func odrFitCov(_ model: @escaping (UnsafeBufferPointer<Double>, UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void, _ deriv: @escaping (UnsafeBufferPointer<Double>, UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void, _ n: Int, _ m: Int, _ q: Int, _ x: [Double], _ y: [Double], _ errCov: [Double], _ beta: inout [Double], _ delta: inout [Double], _ cov: inout [Double], _ options: Options) throws -> Odr {
    let box = Box_odr_fit_cov(model: model, deriv: deriv)
    let ctx = Unmanaged.passUnretained(box).toOpaque()
    let t_model: @convention(c) (UnsafePointer<Double>?, Int, UnsafePointer<Double>?, Int, UnsafeMutablePointer<Double>?, Int, UnsafeMutableRawPointer?) -> Void = { a0, a1, a2, a3, a4, a5, a6 in
    let cb = Unmanaged<Box_odr_fit_cov>.fromOpaque(a6!).takeUnretainedValue()
    return cb.model(UnsafeBufferPointer(start: a0, count: a1), UnsafeBufferPointer(start: a2, count: a3), UnsafeMutableBufferPointer(start: a4, count: a5)) }
    let t_deriv: @convention(c) (UnsafePointer<Double>?, Int, UnsafePointer<Double>?, Int, UnsafeMutablePointer<Double>?, Int, UnsafeMutablePointer<Double>?, Int, UnsafeMutableRawPointer?) -> Void = { a0, a1, a2, a3, a4, a5, a6, a7, a8 in
    let cb = Unmanaged<Box_odr_fit_cov>.fromOpaque(a8!).takeUnretainedValue()
    return cb.deriv(UnsafeBufferPointer(start: a0, count: a1), UnsafeBufferPointer(start: a2, count: a3), UnsafeMutableBufferPointer(start: a4, count: a5), UnsafeMutableBufferPointer(start: a6, count: a7)) }
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    let c_options = options.c
    var work = [Double](repeating: 0, count: 4 * (max(n, m, q) + 4) * (max(n, m, q) + 4))
    var c_out = rm_optimsmall_odr()
    x.withUnsafeBufferPointer { p_x in
        y.withUnsafeBufferPointer { p_y in
            errCov.withUnsafeBufferPointer { p_errCov in
                beta.withUnsafeMutableBufferPointer { p_beta in
                    delta.withUnsafeMutableBufferPointer { p_delta in
                        cov.withUnsafeMutableBufferPointer { p_cov in
                            withUnsafePointer(to: c_options) { p_options in
                                work.withUnsafeMutableBufferPointer { p_work in
                                    status = rm_optimsmall_odr_fit_cov(t_model, t_deriv, ctx, n, m, q, inPtr(p_x), p_x.count, inPtr(p_y), p_y.count, inPtr(p_errCov), p_errCov.count, outPtr(p_beta), p_beta.count, outPtr(p_delta), p_delta.count, outPtr(p_cov), p_cov.count, p_options, outPtr(p_work), p_work.count, &c_out, &detail)
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    withExtendedLifetime(box) {}
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
    return Odr(c_out)
}

private final class Box_odr_fit_fd {
    let model: (UnsafeBufferPointer<Double>, UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void
    init(model: @escaping (UnsafeBufferPointer<Double>, UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void) {
        self.model = model
    }
}

/// Calls `rm_optimsmall_odr_fit_fd`; throws `OptimSmallError` when the status is not 0.
public func odrFitFd(_ model: @escaping (UnsafeBufferPointer<Double>, UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void, _ n: Int, _ m: Int, _ q: Int, _ x: [Double], _ y: [Double], _ sigmaX: [Double], _ sigmaY: [Double], _ beta: inout [Double], _ delta: inout [Double], _ cov: inout [Double], _ options: Options) throws -> Odr {
    let box = Box_odr_fit_fd(model: model)
    let ctx = Unmanaged.passUnretained(box).toOpaque()
    let t_model: @convention(c) (UnsafePointer<Double>?, Int, UnsafePointer<Double>?, Int, UnsafeMutablePointer<Double>?, Int, UnsafeMutableRawPointer?) -> Void = { a0, a1, a2, a3, a4, a5, a6 in
    let cb = Unmanaged<Box_odr_fit_fd>.fromOpaque(a6!).takeUnretainedValue()
    return cb.model(UnsafeBufferPointer(start: a0, count: a1), UnsafeBufferPointer(start: a2, count: a3), UnsafeMutableBufferPointer(start: a4, count: a5)) }
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    let c_options = options.c
    var work = [Double](repeating: 0, count: 4 * (max(n, m, q) + 4) * (max(n, m, q) + 4))
    var c_out = rm_optimsmall_odr()
    x.withUnsafeBufferPointer { p_x in
        y.withUnsafeBufferPointer { p_y in
            sigmaX.withUnsafeBufferPointer { p_sigmaX in
                sigmaY.withUnsafeBufferPointer { p_sigmaY in
                    beta.withUnsafeMutableBufferPointer { p_beta in
                        delta.withUnsafeMutableBufferPointer { p_delta in
                            cov.withUnsafeMutableBufferPointer { p_cov in
                                withUnsafePointer(to: c_options) { p_options in
                                    work.withUnsafeMutableBufferPointer { p_work in
                                        status = rm_optimsmall_odr_fit_fd(t_model, ctx, n, m, q, inPtr(p_x), p_x.count, inPtr(p_y), p_y.count, inPtr(p_sigmaX), p_sigmaX.count, inPtr(p_sigmaY), p_sigmaY.count, outPtr(p_beta), p_beta.count, outPtr(p_delta), p_delta.count, outPtr(p_cov), p_cov.count, p_options, outPtr(p_work), p_work.count, &c_out, &detail)
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    withExtendedLifetime(box) {}
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
    return Odr(c_out)
}

private final class Box_odr_fit_implicit {
    let model: (UnsafeBufferPointer<Double>, UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void
    let deriv: (UnsafeBufferPointer<Double>, UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void
    init(model: @escaping (UnsafeBufferPointer<Double>, UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void, deriv: @escaping (UnsafeBufferPointer<Double>, UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void) {
        self.model = model
        self.deriv = deriv
    }
}

/// Calls `rm_optimsmall_odr_fit_implicit`; throws `OptimSmallError` when the status is not 0.
public func odrFitImplicit(_ model: @escaping (UnsafeBufferPointer<Double>, UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void, _ deriv: @escaping (UnsafeBufferPointer<Double>, UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void, _ n: Int, _ m: Int, _ q: Int, _ x: [Double], _ y: [Double], _ sigmaX: [Double], _ sigmaY: [Double], _ beta: inout [Double], _ delta: inout [Double], _ cov: inout [Double], _ options: Options) throws -> Odr {
    let box = Box_odr_fit_implicit(model: model, deriv: deriv)
    let ctx = Unmanaged.passUnretained(box).toOpaque()
    let t_model: @convention(c) (UnsafePointer<Double>?, Int, UnsafePointer<Double>?, Int, UnsafeMutablePointer<Double>?, Int, UnsafeMutableRawPointer?) -> Void = { a0, a1, a2, a3, a4, a5, a6 in
    let cb = Unmanaged<Box_odr_fit_implicit>.fromOpaque(a6!).takeUnretainedValue()
    return cb.model(UnsafeBufferPointer(start: a0, count: a1), UnsafeBufferPointer(start: a2, count: a3), UnsafeMutableBufferPointer(start: a4, count: a5)) }
    let t_deriv: @convention(c) (UnsafePointer<Double>?, Int, UnsafePointer<Double>?, Int, UnsafeMutablePointer<Double>?, Int, UnsafeMutablePointer<Double>?, Int, UnsafeMutableRawPointer?) -> Void = { a0, a1, a2, a3, a4, a5, a6, a7, a8 in
    let cb = Unmanaged<Box_odr_fit_implicit>.fromOpaque(a8!).takeUnretainedValue()
    return cb.deriv(UnsafeBufferPointer(start: a0, count: a1), UnsafeBufferPointer(start: a2, count: a3), UnsafeMutableBufferPointer(start: a4, count: a5), UnsafeMutableBufferPointer(start: a6, count: a7)) }
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    let c_options = options.c
    var work = [Double](repeating: 0, count: 4 * (max(n, m, q) + 4) * (max(n, m, q) + 4))
    var c_out = rm_optimsmall_odr()
    x.withUnsafeBufferPointer { p_x in
        y.withUnsafeBufferPointer { p_y in
            sigmaX.withUnsafeBufferPointer { p_sigmaX in
                sigmaY.withUnsafeBufferPointer { p_sigmaY in
                    beta.withUnsafeMutableBufferPointer { p_beta in
                        delta.withUnsafeMutableBufferPointer { p_delta in
                            cov.withUnsafeMutableBufferPointer { p_cov in
                                withUnsafePointer(to: c_options) { p_options in
                                    work.withUnsafeMutableBufferPointer { p_work in
                                        status = rm_optimsmall_odr_fit_implicit(t_model, t_deriv, ctx, n, m, q, inPtr(p_x), p_x.count, inPtr(p_y), p_y.count, inPtr(p_sigmaX), p_sigmaX.count, inPtr(p_sigmaY), p_sigmaY.count, outPtr(p_beta), p_beta.count, outPtr(p_delta), p_delta.count, outPtr(p_cov), p_cov.count, p_options, outPtr(p_work), p_work.count, &c_out, &detail)
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    withExtendedLifetime(box) {}
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
    return Odr(c_out)
}

private final class Box_odr_fixed {
    let model: (UnsafeBufferPointer<Double>, UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void
    let deriv: (UnsafeBufferPointer<Double>, UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void
    init(model: @escaping (UnsafeBufferPointer<Double>, UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void, deriv: @escaping (UnsafeBufferPointer<Double>, UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void) {
        self.model = model
        self.deriv = deriv
    }
}

/// Calls `rm_optimsmall_odr_fixed`; throws `OptimSmallError` when the status is not 0.
public func odrFixed(_ model: @escaping (UnsafeBufferPointer<Double>, UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void, _ deriv: @escaping (UnsafeBufferPointer<Double>, UnsafeBufferPointer<Double>, UnsafeMutableBufferPointer<Double>, UnsafeMutableBufferPointer<Double>) -> Void, _ n: Int, _ m: Int, _ q: Int, _ x: [Double], _ y: [Double], _ sigmaX: [Double], _ sigmaY: [Double], _ fixed: [Double], _ lower: [Double], _ upper: [Double], _ beta: inout [Double], _ delta: inout [Double], _ cov: inout [Double], _ options: Options) throws -> Odr {
    let box = Box_odr_fixed(model: model, deriv: deriv)
    let ctx = Unmanaged.passUnretained(box).toOpaque()
    let t_model: @convention(c) (UnsafePointer<Double>?, Int, UnsafePointer<Double>?, Int, UnsafeMutablePointer<Double>?, Int, UnsafeMutableRawPointer?) -> Void = { a0, a1, a2, a3, a4, a5, a6 in
    let cb = Unmanaged<Box_odr_fixed>.fromOpaque(a6!).takeUnretainedValue()
    return cb.model(UnsafeBufferPointer(start: a0, count: a1), UnsafeBufferPointer(start: a2, count: a3), UnsafeMutableBufferPointer(start: a4, count: a5)) }
    let t_deriv: @convention(c) (UnsafePointer<Double>?, Int, UnsafePointer<Double>?, Int, UnsafeMutablePointer<Double>?, Int, UnsafeMutablePointer<Double>?, Int, UnsafeMutableRawPointer?) -> Void = { a0, a1, a2, a3, a4, a5, a6, a7, a8 in
    let cb = Unmanaged<Box_odr_fixed>.fromOpaque(a8!).takeUnretainedValue()
    return cb.deriv(UnsafeBufferPointer(start: a0, count: a1), UnsafeBufferPointer(start: a2, count: a3), UnsafeMutableBufferPointer(start: a4, count: a5), UnsafeMutableBufferPointer(start: a6, count: a7)) }
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    let c_options = options.c
    var work = [Double](repeating: 0, count: 4 * (max(n, m, q) + 4) * (max(n, m, q) + 4))
    var c_out = rm_optimsmall_odr()
    x.withUnsafeBufferPointer { p_x in
        y.withUnsafeBufferPointer { p_y in
            sigmaX.withUnsafeBufferPointer { p_sigmaX in
                sigmaY.withUnsafeBufferPointer { p_sigmaY in
                    fixed.withUnsafeBufferPointer { p_fixed in
                        lower.withUnsafeBufferPointer { p_lower in
                            upper.withUnsafeBufferPointer { p_upper in
                                beta.withUnsafeMutableBufferPointer { p_beta in
                                    delta.withUnsafeMutableBufferPointer { p_delta in
                                        cov.withUnsafeMutableBufferPointer { p_cov in
                                            withUnsafePointer(to: c_options) { p_options in
                                                work.withUnsafeMutableBufferPointer { p_work in
                                                    status = rm_optimsmall_odr_fixed(t_model, t_deriv, ctx, n, m, q, inPtr(p_x), p_x.count, inPtr(p_y), p_y.count, inPtr(p_sigmaX), p_sigmaX.count, inPtr(p_sigmaY), p_sigmaY.count, inPtr(p_fixed), p_fixed.count, inPtr(p_lower), p_lower.count, inPtr(p_upper), p_upper.count, outPtr(p_beta), p_beta.count, outPtr(p_delta), p_delta.count, outPtr(p_cov), p_cov.count, p_options, outPtr(p_work), p_work.count, &c_out, &detail)
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    withExtendedLifetime(box) {}
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
    return Odr(c_out)
}

/// Calls `rm_optimsmall_odr_work_len`.
public func odrWorkLen(_ n: Int, _ p: Int, _ m: Int, _ q: Int) -> Int {
    rm_optimsmall_odr_work_len(n, p, m, q)
}

/// Calls `rm_optimsmall_odr_fit_model`; throws `OptimSmallError` when the status is not 0.
public func odrFitModel(_ model: UInt32, _ n: Int, _ x: [Double], _ y: [Double], _ sigmaX: [Double], _ sigmaY: [Double], _ beta: inout [Double], _ delta: inout [Double], _ cov: inout [Double], _ options: Options) throws -> Odr {
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    let c_options = options.c
    var work = [Double](repeating: 0, count: 4 * (n + 4) * (n + 4))
    var c_out = rm_optimsmall_odr()
    x.withUnsafeBufferPointer { p_x in
        y.withUnsafeBufferPointer { p_y in
            sigmaX.withUnsafeBufferPointer { p_sigmaX in
                sigmaY.withUnsafeBufferPointer { p_sigmaY in
                    beta.withUnsafeMutableBufferPointer { p_beta in
                        delta.withUnsafeMutableBufferPointer { p_delta in
                            cov.withUnsafeMutableBufferPointer { p_cov in
                                withUnsafePointer(to: c_options) { p_options in
                                    work.withUnsafeMutableBufferPointer { p_work in
                                        status = rm_optimsmall_odr_fit_model(model, n, inPtr(p_x), p_x.count, inPtr(p_y), p_y.count, inPtr(p_sigmaX), p_sigmaX.count, inPtr(p_sigmaY), p_sigmaY.count, outPtr(p_beta), p_beta.count, outPtr(p_delta), p_delta.count, outPtr(p_cov), p_cov.count, p_options, outPtr(p_work), p_work.count, &c_out, &detail)
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
    return Odr(c_out)
}

/// Calls `rm_optimsmall_curve_value`; throws `OptimSmallError` when the status is not 0.
public func curveValue(_ curve: UInt32, _ p: [Double], _ x: Double) throws -> Double {
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    var c_out: Double = Double(0)
    p.withUnsafeBufferPointer { p_p in
        status = rm_optimsmall_curve_value(curve, inPtr(p_p), p_p.count, x, &c_out, &detail)
    }
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
    return c_out
}

/// Calls `rm_optimsmall_curve_gradient`; throws `OptimSmallError` when the status is not 0.
public func curveGradient(_ curve: UInt32, _ p: [Double], _ x: Double, _ grad: inout [Double]) throws -> Double {
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    var c_out: Double = Double(0)
    p.withUnsafeBufferPointer { p_p in
        grad.withUnsafeMutableBufferPointer { p_grad in
            status = rm_optimsmall_curve_gradient(curve, inPtr(p_p), p_p.count, x, outPtr(p_grad), p_grad.count, &c_out, &detail)
        }
    }
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
    return c_out
}

/// Calls `rm_optimsmall_curve_start`; throws `OptimSmallError` when the status is not 0.
public func curveStart(_ curve: UInt32, _ x: [Double], _ y: [Double], _ p: inout [Double]) throws {
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    x.withUnsafeBufferPointer { p_x in
        y.withUnsafeBufferPointer { p_y in
            p.withUnsafeMutableBufferPointer { p_p in
                status = rm_optimsmall_curve_start(curve, inPtr(p_x), p_x.count, inPtr(p_y), p_y.count, outPtr(p_p), p_p.count, &detail)
            }
        }
    }
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
}

/// Calls `rm_optimsmall_curve_fit`; throws `OptimSmallError` when the status is not 0.
public func curveFit(_ curve: UInt32, _ x: [Double], _ y: [Double], _ weights: [Double], _ p: inout [Double], _ options: Options) throws -> Minimum {
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    let c_options = options.c
    var work = [Double](repeating: 0, count: rm_optimsmall_curve_work_len(curve, x.count))
    var c_out = rm_optimsmall_minimum()
    x.withUnsafeBufferPointer { p_x in
        y.withUnsafeBufferPointer { p_y in
            weights.withUnsafeBufferPointer { p_weights in
                p.withUnsafeMutableBufferPointer { p_p in
                    withUnsafePointer(to: c_options) { p_options in
                        work.withUnsafeMutableBufferPointer { p_work in
                            status = rm_optimsmall_curve_fit(curve, inPtr(p_x), p_x.count, inPtr(p_y), p_y.count, inPtr(p_weights), p_weights.count, outPtr(p_p), p_p.count, p_options, outPtr(p_work), p_work.count, &c_out, &detail)
                        }
                    }
                }
            }
        }
    }
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
    return Minimum(c_out)
}

/// Calls `rm_optimsmall_curve_covariance`; throws `OptimSmallError` when the status is not 0.
public func curveCovariance(_ curve: UInt32, _ x: [Double], _ weights: [Double], _ p: [Double], _ cost: Double, _ cov: inout [Double]) throws {
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    var work = [Double](repeating: 0, count: 4 * (max(x.count, weights.count, p.count, cov.count) + 4) * (max(x.count, weights.count, p.count, cov.count) + 4))
    x.withUnsafeBufferPointer { p_x in
        weights.withUnsafeBufferPointer { p_weights in
            p.withUnsafeBufferPointer { p_p in
                cov.withUnsafeMutableBufferPointer { p_cov in
                    work.withUnsafeMutableBufferPointer { p_work in
                        status = rm_optimsmall_curve_covariance(curve, inPtr(p_x), p_x.count, inPtr(p_weights), p_weights.count, inPtr(p_p), p_p.count, cost, outPtr(p_cov), p_cov.count, outPtr(p_work), p_work.count, &detail)
                    }
                }
            }
        }
    }
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
}

/// Calls `rm_optimsmall_curve_value_u`; throws `OptimSmallError` when the status is not 0.
public func curveValueU(_ curve: UInt32, _ p: [Double], _ cov: [Double], _ x: Double) throws -> CurveValueUResult {
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    var c_out: Double = Double(0)
    var c_out_sigma: Double = Double(0)
    p.withUnsafeBufferPointer { p_p in
        cov.withUnsafeBufferPointer { p_cov in
            status = rm_optimsmall_curve_value_u(curve, inPtr(p_p), p_p.count, inPtr(p_cov), p_cov.count, x, &c_out, &c_out_sigma, &detail)
        }
    }
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
    return CurveValueUResult(value: c_out, sigma: c_out_sigma)
}

/// Calls `rm_optimsmall_curve_inverse`; throws `OptimSmallError` when the status is not 0.
public func curveInverse(_ curve: UInt32, _ p: [Double], _ y: Double) throws -> Double {
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    var c_out: Double = Double(0)
    p.withUnsafeBufferPointer { p_p in
        status = rm_optimsmall_curve_inverse(curve, inPtr(p_p), p_p.count, y, &c_out, &detail)
    }
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
    return c_out
}

/// Calls `rm_optimsmall_curve_inverse_u`; throws `OptimSmallError` when the status is not 0.
public func curveInverseU(_ curve: UInt32, _ p: [Double], _ cov: [Double], _ y: Double, _ sigmaY: Double) throws -> CurveInverseUResult {
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    var c_out: Double = Double(0)
    var c_out_sigma: Double = Double(0)
    p.withUnsafeBufferPointer { p_p in
        cov.withUnsafeBufferPointer { p_cov in
            status = rm_optimsmall_curve_inverse_u(curve, inPtr(p_p), p_p.count, inPtr(p_cov), p_cov.count, y, sigmaY, &c_out, &c_out_sigma, &detail)
        }
    }
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
    return CurveInverseUResult(value: c_out, sigma: c_out_sigma)
}

/// Calls `rm_optimsmall_curve_half_response`; throws `OptimSmallError` when the status is not 0.
public func curveHalfResponse(_ curve: UInt32, _ p: [Double]) throws -> Double {
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    var c_out: Double = Double(0)
    p.withUnsafeBufferPointer { p_p in
        status = rm_optimsmall_curve_half_response(curve, inPtr(p_p), p_p.count, &c_out, &detail)
    }
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
    return c_out
}

/// Calls `rm_optimsmall_curve_half_response_u`; throws `OptimSmallError` when the status is not 0.
public func curveHalfResponseU(_ curve: UInt32, _ p: [Double], _ cov: [Double]) throws -> CurveHalfResponseUResult {
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    var c_out: Double = Double(0)
    var c_out_sigma: Double = Double(0)
    p.withUnsafeBufferPointer { p_p in
        cov.withUnsafeBufferPointer { p_cov in
            status = rm_optimsmall_curve_half_response_u(curve, inPtr(p_p), p_p.count, inPtr(p_cov), p_cov.count, &c_out, &c_out_sigma, &detail)
        }
    }
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
    return CurveHalfResponseUResult(value: c_out, sigma: c_out_sigma)
}

/// Calls `rm_optimsmall_curve_value_batch`; throws `OptimSmallError` when the status is not 0.
public func curveValueBatch(_ curve: UInt32, _ p: [Double], _ x: [Double], _ out: inout [Double]) throws {
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    p.withUnsafeBufferPointer { p_p in
        x.withUnsafeBufferPointer { p_x in
            out.withUnsafeMutableBufferPointer { p_out in
                status = rm_optimsmall_curve_value_batch(curve, inPtr(p_p), p_p.count, inPtr(p_x), p_x.count, outPtr(p_out), p_out.count, &detail)
            }
        }
    }
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
}

/// Calls `rm_optimsmall_curve_inverse_batch`; throws `OptimSmallError` when the status is not 0.
public func curveInverseBatch(_ curve: UInt32, _ p: [Double], _ y: [Double], _ out: inout [Double]) throws {
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    p.withUnsafeBufferPointer { p_p in
        y.withUnsafeBufferPointer { p_y in
            out.withUnsafeMutableBufferPointer { p_out in
                status = rm_optimsmall_curve_inverse_batch(curve, inPtr(p_p), p_p.count, inPtr(p_y), p_y.count, outPtr(p_out), p_out.count, &detail)
            }
        }
    }
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
}

/// Calls `rm_optimsmall_curve_work_len`.
public func curveWorkLen(_ curve: UInt32, _ m: Int) -> Int {
    rm_optimsmall_curve_work_len(curve, m)
}

/// Calls `rm_optimsmall_lm_robust_work_len`.
public func lmRobustWorkLen(_ m: Int, _ n: Int) -> Int {
    rm_optimsmall_lm_robust_work_len(m, n)
}

/// Calls `rm_optimsmall_nnls`; throws `OptimSmallError` when the status is not 0.
public func nnls(_ a: [Double], _ m: Int, _ n: Int, _ b: [Double], _ x: inout [Double]) throws -> NnlsResult {
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    var work = [Double](repeating: 0, count: rm_optimsmall_nnls_work_len(m, n))
    var c_out_residual_norm: Double = Double(0)
    var c_out_iterations: UInt32 = 0
    var c_out_free_count: Int = 0
    a.withUnsafeBufferPointer { p_a in
        b.withUnsafeBufferPointer { p_b in
            x.withUnsafeMutableBufferPointer { p_x in
                work.withUnsafeMutableBufferPointer { p_work in
                    status = rm_optimsmall_nnls(inPtr(p_a), p_a.count, m, n, inPtr(p_b), p_b.count, outPtr(p_x), p_x.count, outPtr(p_work), p_work.count, &c_out_residual_norm, &c_out_iterations, &c_out_free_count, &detail)
                }
            }
        }
    }
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
    return NnlsResult(residualNorm: c_out_residual_norm, iterations: c_out_iterations, freeCount: c_out_free_count)
}

/// Calls `rm_optimsmall_nnls_weighted`; throws `OptimSmallError` when the status is not 0.
public func nnlsWeighted(_ a: [Double], _ m: Int, _ n: Int, _ b: [Double], _ sigma: [Double], _ x: inout [Double]) throws -> NnlsWeightedResult {
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    var work = [Double](repeating: 0, count: rm_optimsmall_nnls_work_len(m, n))
    var c_out_residual_norm: Double = Double(0)
    var c_out_iterations: UInt32 = 0
    var c_out_free_count: Int = 0
    a.withUnsafeBufferPointer { p_a in
        b.withUnsafeBufferPointer { p_b in
            sigma.withUnsafeBufferPointer { p_sigma in
                x.withUnsafeMutableBufferPointer { p_x in
                    work.withUnsafeMutableBufferPointer { p_work in
                        status = rm_optimsmall_nnls_weighted(inPtr(p_a), p_a.count, m, n, inPtr(p_b), p_b.count, inPtr(p_sigma), p_sigma.count, outPtr(p_x), p_x.count, outPtr(p_work), p_work.count, &c_out_residual_norm, &c_out_iterations, &c_out_free_count, &detail)
                    }
                }
            }
        }
    }
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
    return NnlsWeightedResult(residualNorm: c_out_residual_norm, iterations: c_out_iterations, freeCount: c_out_free_count)
}

/// Calls `rm_optimsmall_bounded_least_squares`; throws `OptimSmallError` when the status is not 0.
public func boundedLeastSquares(_ a: [Double], _ m: Int, _ n: Int, _ b: [Double], _ lower: [Double], _ upper: [Double], _ x: inout [Double]) throws -> BoundedLeastSquaresResult {
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    var work = [Double](repeating: 0, count: rm_optimsmall_nnls_work_len(m, n))
    var c_out_residual_norm: Double = Double(0)
    var c_out_iterations: UInt32 = 0
    var c_out_free_count: Int = 0
    a.withUnsafeBufferPointer { p_a in
        b.withUnsafeBufferPointer { p_b in
            lower.withUnsafeBufferPointer { p_lower in
                upper.withUnsafeBufferPointer { p_upper in
                    x.withUnsafeMutableBufferPointer { p_x in
                        work.withUnsafeMutableBufferPointer { p_work in
                            status = rm_optimsmall_bounded_least_squares(inPtr(p_a), p_a.count, m, n, inPtr(p_b), p_b.count, inPtr(p_lower), p_lower.count, inPtr(p_upper), p_upper.count, outPtr(p_x), p_x.count, outPtr(p_work), p_work.count, &c_out_residual_norm, &c_out_iterations, &c_out_free_count, &detail)
                        }
                    }
                }
            }
        }
    }
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
    return BoundedLeastSquaresResult(residualNorm: c_out_residual_norm, iterations: c_out_iterations, freeCount: c_out_free_count)
}

/// Calls `rm_optimsmall_nnls_covariance`; throws `OptimSmallError` when the status is not 0.
public func nnlsCovariance(_ a: [Double], _ m: Int, _ n: Int, _ x: [Double], _ residualNorm: Double, _ cov: inout [Double]) throws {
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    var work = [Double](repeating: 0, count: 4 * (max(m, n) + 4) * (max(m, n) + 4))
    a.withUnsafeBufferPointer { p_a in
        x.withUnsafeBufferPointer { p_x in
            cov.withUnsafeMutableBufferPointer { p_cov in
                work.withUnsafeMutableBufferPointer { p_work in
                    status = rm_optimsmall_nnls_covariance(inPtr(p_a), p_a.count, m, n, inPtr(p_x), p_x.count, residualNorm, outPtr(p_cov), p_cov.count, outPtr(p_work), p_work.count, &detail)
                }
            }
        }
    }
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
}

/// Calls `rm_optimsmall_nnls_with_sum_constraint`; throws `OptimSmallError` when the status is not 0.
public func nnlsWithSumConstraint(_ a: [Double], _ m: Int, _ n: Int, _ b: [Double], _ total: Double, _ x: inout [Double]) throws -> NnlsWithSumConstraintResult {
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    var work = [Double](repeating: 0, count: rm_optimsmall_nnls_work_len(m, n))
    var c_out_residual_norm: Double = Double(0)
    var c_out_iterations: UInt32 = 0
    var c_out_free_count: Int = 0
    a.withUnsafeBufferPointer { p_a in
        b.withUnsafeBufferPointer { p_b in
            x.withUnsafeMutableBufferPointer { p_x in
                work.withUnsafeMutableBufferPointer { p_work in
                    status = rm_optimsmall_nnls_with_sum_constraint(inPtr(p_a), p_a.count, m, n, inPtr(p_b), p_b.count, total, outPtr(p_x), p_x.count, outPtr(p_work), p_work.count, &c_out_residual_norm, &c_out_iterations, &c_out_free_count, &detail)
                }
            }
        }
    }
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
    return NnlsWithSumConstraintResult(residualNorm: c_out_residual_norm, iterations: c_out_iterations, freeCount: c_out_free_count)
}

/// Calls `rm_optimsmall_nnls_work_len`.
public func nnlsWorkLen(_ m: Int, _ n: Int) -> Int {
    rm_optimsmall_nnls_work_len(m, n)
}
