// DO NOT EDIT. Written by python3 -I tools/gen_swift.py from the C header.

import CRiceMathOptimSmall

/// Calls `rm_optimsmall_options_default_f32`; throws `OptimSmallError` when the status is not 0.
public func optionsDefaultF32() throws -> Options32 {
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    var c_out = rm_optimsmall_options_f32()
    status = rm_optimsmall_options_default_f32(&c_out, &detail)
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
    return Options32(c_out)
}

private final class Box_golden_f32 {
    let f: (Float) -> Float
    init(f: @escaping (Float) -> Float) {
        self.f = f
    }
}

/// Calls `rm_optimsmall_golden_f32`; throws `OptimSmallError` when the status is not 0.
public func golden(_ f: @escaping (Float) -> Float, _ a: Float, _ b: Float, _ options: Options32) throws -> Scalar32 {
    let box = Box_golden_f32(f: f)
    let ctx = Unmanaged.passUnretained(box).toOpaque()
    let t_f: @convention(c) (Float, UnsafeMutableRawPointer?) -> Float = { a0, a1 in
    let cb = Unmanaged<Box_golden_f32>.fromOpaque(a1!).takeUnretainedValue()
    return cb.f(a0) }
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    let c_options = options.c
    var c_out = rm_optimsmall_scalar_f32()
    withUnsafePointer(to: c_options) { p_options in
        status = rm_optimsmall_golden_f32(t_f, ctx, a, b, p_options, &c_out, &detail)
    }
    withExtendedLifetime(box) {}
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
    return Scalar32(c_out)
}

private final class Box_brent_min_f32 {
    let f: (Float) -> Float
    init(f: @escaping (Float) -> Float) {
        self.f = f
    }
}

/// Calls `rm_optimsmall_brent_min_f32`; throws `OptimSmallError` when the status is not 0.
public func brentMin(_ f: @escaping (Float) -> Float, _ a: Float, _ b: Float, _ options: Options32) throws -> Scalar32 {
    let box = Box_brent_min_f32(f: f)
    let ctx = Unmanaged.passUnretained(box).toOpaque()
    let t_f: @convention(c) (Float, UnsafeMutableRawPointer?) -> Float = { a0, a1 in
    let cb = Unmanaged<Box_brent_min_f32>.fromOpaque(a1!).takeUnretainedValue()
    return cb.f(a0) }
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    let c_options = options.c
    var c_out = rm_optimsmall_scalar_f32()
    withUnsafePointer(to: c_options) { p_options in
        status = rm_optimsmall_brent_min_f32(t_f, ctx, a, b, p_options, &c_out, &detail)
    }
    withExtendedLifetime(box) {}
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
    return Scalar32(c_out)
}

private final class Box_bracket_min_f32 {
    let f: (Float) -> Float
    init(f: @escaping (Float) -> Float) {
        self.f = f
    }
}

/// Calls `rm_optimsmall_bracket_min_f32`; throws `OptimSmallError` when the status is not 0.
public func bracketMin(_ f: @escaping (Float) -> Float, _ a: Float, _ b: Float, _ options: Options32) throws -> Bracket32 {
    let box = Box_bracket_min_f32(f: f)
    let ctx = Unmanaged.passUnretained(box).toOpaque()
    let t_f: @convention(c) (Float, UnsafeMutableRawPointer?) -> Float = { a0, a1 in
    let cb = Unmanaged<Box_bracket_min_f32>.fromOpaque(a1!).takeUnretainedValue()
    return cb.f(a0) }
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    let c_options = options.c
    var c_out = rm_optimsmall_bracket_f32()
    withUnsafePointer(to: c_options) { p_options in
        status = rm_optimsmall_bracket_min_f32(t_f, ctx, a, b, p_options, &c_out, &detail)
    }
    withExtendedLifetime(box) {}
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
    return Bracket32(c_out)
}

/// Calls `rm_optimsmall_cholesky_factor_f32`; throws `OptimSmallError` when the status is not 0.
public func choleskyFactor(_ a: inout [Float], _ n: Int) throws {
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    a.withUnsafeMutableBufferPointer { p_a in
        status = rm_optimsmall_cholesky_factor_f32(outPtr(p_a), p_a.count, n, &detail)
    }
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
}

/// Calls `rm_optimsmall_cholesky_solve_f32`; throws `OptimSmallError` when the status is not 0.
public func choleskySolve(_ l: [Float], _ n: Int, _ b: inout [Float]) throws {
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    l.withUnsafeBufferPointer { p_l in
        b.withUnsafeMutableBufferPointer { p_b in
            status = rm_optimsmall_cholesky_solve_f32(inPtr(p_l), p_l.count, n, outPtr(p_b), p_b.count, &detail)
        }
    }
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
}

/// Calls `rm_optimsmall_covariance_f32`; throws `OptimSmallError` when the status is not 0.
public func covariance(_ jac: [Float], _ m: Int, _ n: Int, _ cost: Float, _ cov: inout [Float]) throws {
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    var work = [Float](repeating: 0, count: 4 * (max(m, n) + 4) * (max(m, n) + 4))
    jac.withUnsafeBufferPointer { p_jac in
        cov.withUnsafeMutableBufferPointer { p_cov in
            work.withUnsafeMutableBufferPointer { p_work in
                status = rm_optimsmall_covariance_f32(inPtr(p_jac), p_jac.count, m, n, cost, outPtr(p_cov), p_cov.count, outPtr(p_work), p_work.count, &detail)
            }
        }
    }
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
}

private final class Box_gradient_fd_f32 {
    let f: (UnsafeBufferPointer<Float>) -> Float
    init(f: @escaping (UnsafeBufferPointer<Float>) -> Float) {
        self.f = f
    }
}

/// Calls `rm_optimsmall_gradient_fd_f32`; throws `OptimSmallError` when the status is not 0.
public func gradientFd(_ f: @escaping (UnsafeBufferPointer<Float>) -> Float, _ x: inout [Float], _ g: inout [Float]) throws -> UInt32 {
    let box = Box_gradient_fd_f32(f: f)
    let ctx = Unmanaged.passUnretained(box).toOpaque()
    let t_f: @convention(c) (UnsafePointer<Float>?, Int, UnsafeMutableRawPointer?) -> Float = { a0, a1, a2 in
    let cb = Unmanaged<Box_gradient_fd_f32>.fromOpaque(a2!).takeUnretainedValue()
    return cb.f(UnsafeBufferPointer(start: a0, count: a1)) }
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    var c_out_evaluations: UInt32 = 0
    x.withUnsafeMutableBufferPointer { p_x in
        g.withUnsafeMutableBufferPointer { p_g in
            status = rm_optimsmall_gradient_fd_f32(t_f, ctx, outPtr(p_x), p_x.count, outPtr(p_g), p_g.count, &c_out_evaluations, &detail)
        }
    }
    withExtendedLifetime(box) {}
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
    return c_out_evaluations
}

private final class Box_jacobian_fd_f32 {
    let f: (UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void
    init(f: @escaping (UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void) {
        self.f = f
    }
}

/// Calls `rm_optimsmall_jacobian_fd_f32`; throws `OptimSmallError` when the status is not 0.
public func jacobianFd(_ f: @escaping (UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void, _ x: inout [Float], _ r0: [Float], _ jac: inout [Float]) throws -> UInt32 {
    let box = Box_jacobian_fd_f32(f: f)
    let ctx = Unmanaged.passUnretained(box).toOpaque()
    let t_f: @convention(c) (UnsafePointer<Float>?, Int, UnsafeMutablePointer<Float>?, Int, UnsafeMutableRawPointer?) -> Void = { a0, a1, a2, a3, a4 in
    let cb = Unmanaged<Box_jacobian_fd_f32>.fromOpaque(a4!).takeUnretainedValue()
    return cb.f(UnsafeBufferPointer(start: a0, count: a1), UnsafeMutableBufferPointer(start: a2, count: a3)) }
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    var work = [Float](repeating: 0, count: 4 * (max(x.count, r0.count, jac.count) + 4) * (max(x.count, r0.count, jac.count) + 4))
    var c_out_evaluations: UInt32 = 0
    x.withUnsafeMutableBufferPointer { p_x in
        r0.withUnsafeBufferPointer { p_r0 in
            jac.withUnsafeMutableBufferPointer { p_jac in
                work.withUnsafeMutableBufferPointer { p_work in
                    status = rm_optimsmall_jacobian_fd_f32(t_f, ctx, outPtr(p_x), p_x.count, inPtr(p_r0), p_r0.count, outPtr(p_jac), p_jac.count, outPtr(p_work), p_work.count, &c_out_evaluations, &detail)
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

private final class Box_nelder_mead_f32 {
    let f: (UnsafeBufferPointer<Float>) -> Float
    init(f: @escaping (UnsafeBufferPointer<Float>) -> Float) {
        self.f = f
    }
}

/// Calls `rm_optimsmall_nelder_mead_f32`; throws `OptimSmallError` when the status is not 0.
public func nelderMead(_ f: @escaping (UnsafeBufferPointer<Float>) -> Float, _ x: inout [Float], _ options: Options32) throws -> Minimum32 {
    let box = Box_nelder_mead_f32(f: f)
    let ctx = Unmanaged.passUnretained(box).toOpaque()
    let t_f: @convention(c) (UnsafePointer<Float>?, Int, UnsafeMutableRawPointer?) -> Float = { a0, a1, a2 in
    let cb = Unmanaged<Box_nelder_mead_f32>.fromOpaque(a2!).takeUnretainedValue()
    return cb.f(UnsafeBufferPointer(start: a0, count: a1)) }
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    let c_options = options.c
    var work = [Float](repeating: 0, count: rm_optimsmall_nelder_mead_work_len(x.count))
    var c_out = rm_optimsmall_minimum_f32()
    x.withUnsafeMutableBufferPointer { p_x in
        withUnsafePointer(to: c_options) { p_options in
            work.withUnsafeMutableBufferPointer { p_work in
                status = rm_optimsmall_nelder_mead_f32(t_f, ctx, outPtr(p_x), p_x.count, p_options, outPtr(p_work), p_work.count, &c_out, &detail)
            }
        }
    }
    withExtendedLifetime(box) {}
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
    return Minimum32(c_out)
}

private final class Box_powell_f32 {
    let f: (UnsafeBufferPointer<Float>) -> Float
    init(f: @escaping (UnsafeBufferPointer<Float>) -> Float) {
        self.f = f
    }
}

/// Calls `rm_optimsmall_powell_f32`; throws `OptimSmallError` when the status is not 0.
public func powell(_ f: @escaping (UnsafeBufferPointer<Float>) -> Float, _ x: inout [Float], _ options: Options32) throws -> Minimum32 {
    let box = Box_powell_f32(f: f)
    let ctx = Unmanaged.passUnretained(box).toOpaque()
    let t_f: @convention(c) (UnsafePointer<Float>?, Int, UnsafeMutableRawPointer?) -> Float = { a0, a1, a2 in
    let cb = Unmanaged<Box_powell_f32>.fromOpaque(a2!).takeUnretainedValue()
    return cb.f(UnsafeBufferPointer(start: a0, count: a1)) }
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    let c_options = options.c
    var work = [Float](repeating: 0, count: rm_optimsmall_powell_work_len(x.count))
    var c_out = rm_optimsmall_minimum_f32()
    x.withUnsafeMutableBufferPointer { p_x in
        withUnsafePointer(to: c_options) { p_options in
            work.withUnsafeMutableBufferPointer { p_work in
                status = rm_optimsmall_powell_f32(t_f, ctx, outPtr(p_x), p_x.count, p_options, outPtr(p_work), p_work.count, &c_out, &detail)
            }
        }
    }
    withExtendedLifetime(box) {}
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
    return Minimum32(c_out)
}

private final class Box_bfgs_f32 {
    let f: (UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Float
    init(f: @escaping (UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Float) {
        self.f = f
    }
}

/// Calls `rm_optimsmall_bfgs_f32`; throws `OptimSmallError` when the status is not 0.
public func bfgs(_ f: @escaping (UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Float, _ x: inout [Float], _ options: Options32) throws -> Minimum32 {
    let box = Box_bfgs_f32(f: f)
    let ctx = Unmanaged.passUnretained(box).toOpaque()
    let t_f: @convention(c) (UnsafePointer<Float>?, Int, UnsafeMutablePointer<Float>?, UnsafeMutableRawPointer?) -> Float = { a0, a1, a2, a3 in
    let cb = Unmanaged<Box_bfgs_f32>.fromOpaque(a3!).takeUnretainedValue()
    return cb.f(UnsafeBufferPointer(start: a0, count: a1), UnsafeMutableBufferPointer(start: a2, count: a1)) }
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    let c_options = options.c
    var work = [Float](repeating: 0, count: rm_optimsmall_bfgs_work_len(x.count))
    var c_out = rm_optimsmall_minimum_f32()
    x.withUnsafeMutableBufferPointer { p_x in
        withUnsafePointer(to: c_options) { p_options in
            work.withUnsafeMutableBufferPointer { p_work in
                status = rm_optimsmall_bfgs_f32(t_f, ctx, outPtr(p_x), p_x.count, p_options, outPtr(p_work), p_work.count, &c_out, &detail)
            }
        }
    }
    withExtendedLifetime(box) {}
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
    return Minimum32(c_out)
}

private final class Box_bfgs_fd_f32 {
    let f: (UnsafeBufferPointer<Float>) -> Float
    init(f: @escaping (UnsafeBufferPointer<Float>) -> Float) {
        self.f = f
    }
}

/// Calls `rm_optimsmall_bfgs_fd_f32`; throws `OptimSmallError` when the status is not 0.
public func bfgsFd(_ f: @escaping (UnsafeBufferPointer<Float>) -> Float, _ x: inout [Float], _ options: Options32) throws -> Minimum32 {
    let box = Box_bfgs_fd_f32(f: f)
    let ctx = Unmanaged.passUnretained(box).toOpaque()
    let t_f: @convention(c) (UnsafePointer<Float>?, Int, UnsafeMutableRawPointer?) -> Float = { a0, a1, a2 in
    let cb = Unmanaged<Box_bfgs_fd_f32>.fromOpaque(a2!).takeUnretainedValue()
    return cb.f(UnsafeBufferPointer(start: a0, count: a1)) }
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    let c_options = options.c
    var work = [Float](repeating: 0, count: rm_optimsmall_bfgs_fd_work_len(x.count))
    var c_out = rm_optimsmall_minimum_f32()
    x.withUnsafeMutableBufferPointer { p_x in
        withUnsafePointer(to: c_options) { p_options in
            work.withUnsafeMutableBufferPointer { p_work in
                status = rm_optimsmall_bfgs_fd_f32(t_f, ctx, outPtr(p_x), p_x.count, p_options, outPtr(p_work), p_work.count, &c_out, &detail)
            }
        }
    }
    withExtendedLifetime(box) {}
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
    return Minimum32(c_out)
}

private final class Box_lbfgs_f32 {
    let f: (UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Float
    init(f: @escaping (UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Float) {
        self.f = f
    }
}

/// Calls `rm_optimsmall_lbfgs_f32`; throws `OptimSmallError` when the status is not 0.
public func lbfgs(_ f: @escaping (UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Float, _ x: inout [Float], _ history: Int, _ options: Options32) throws -> Minimum32 {
    let box = Box_lbfgs_f32(f: f)
    let ctx = Unmanaged.passUnretained(box).toOpaque()
    let t_f: @convention(c) (UnsafePointer<Float>?, Int, UnsafeMutablePointer<Float>?, UnsafeMutableRawPointer?) -> Float = { a0, a1, a2, a3 in
    let cb = Unmanaged<Box_lbfgs_f32>.fromOpaque(a3!).takeUnretainedValue()
    return cb.f(UnsafeBufferPointer(start: a0, count: a1), UnsafeMutableBufferPointer(start: a2, count: a1)) }
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    let c_options = options.c
    var work = [Float](repeating: 0, count: rm_optimsmall_lbfgs_work_len(x.count, history))
    var c_out = rm_optimsmall_minimum_f32()
    x.withUnsafeMutableBufferPointer { p_x in
        withUnsafePointer(to: c_options) { p_options in
            work.withUnsafeMutableBufferPointer { p_work in
                status = rm_optimsmall_lbfgs_f32(t_f, ctx, outPtr(p_x), p_x.count, history, p_options, outPtr(p_work), p_work.count, &c_out, &detail)
            }
        }
    }
    withExtendedLifetime(box) {}
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
    return Minimum32(c_out)
}

private final class Box_levenberg_marquardt_f32 {
    let residual: (UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void
    let jacobian: (UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void
    init(residual: @escaping (UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void, jacobian: @escaping (UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void) {
        self.residual = residual
        self.jacobian = jacobian
    }
}

/// Calls `rm_optimsmall_levenberg_marquardt_f32`; throws `OptimSmallError` when the status is not 0.
public func levenbergMarquardt(_ residual: @escaping (UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void, _ jacobian: @escaping (UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void, _ x: inout [Float], _ m: Int, _ options: Options32) throws -> Minimum32 {
    let box = Box_levenberg_marquardt_f32(residual: residual, jacobian: jacobian)
    let ctx = Unmanaged.passUnretained(box).toOpaque()
    let t_residual: @convention(c) (UnsafePointer<Float>?, Int, UnsafeMutablePointer<Float>?, Int, UnsafeMutableRawPointer?) -> Void = { a0, a1, a2, a3, a4 in
    let cb = Unmanaged<Box_levenberg_marquardt_f32>.fromOpaque(a4!).takeUnretainedValue()
    return cb.residual(UnsafeBufferPointer(start: a0, count: a1), UnsafeMutableBufferPointer(start: a2, count: a3)) }
    let t_jacobian: @convention(c) (UnsafePointer<Float>?, Int, UnsafeMutablePointer<Float>?, Int, UnsafeMutableRawPointer?) -> Void = { a0, a1, a2, a3, a4 in
    let cb = Unmanaged<Box_levenberg_marquardt_f32>.fromOpaque(a4!).takeUnretainedValue()
    return cb.jacobian(UnsafeBufferPointer(start: a0, count: a1), UnsafeMutableBufferPointer(start: a2, count: a3)) }
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    let c_options = options.c
    var work = [Float](repeating: 0, count: rm_optimsmall_lm_work_len(m, x.count))
    var c_out = rm_optimsmall_minimum_f32()
    x.withUnsafeMutableBufferPointer { p_x in
        withUnsafePointer(to: c_options) { p_options in
            work.withUnsafeMutableBufferPointer { p_work in
                status = rm_optimsmall_levenberg_marquardt_f32(t_residual, t_jacobian, ctx, outPtr(p_x), p_x.count, m, p_options, outPtr(p_work), p_work.count, &c_out, &detail)
            }
        }
    }
    withExtendedLifetime(box) {}
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
    return Minimum32(c_out)
}

private final class Box_levenberg_marquardt_fd_f32 {
    let residual: (UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void
    init(residual: @escaping (UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void) {
        self.residual = residual
    }
}

/// Calls `rm_optimsmall_levenberg_marquardt_fd_f32`; throws `OptimSmallError` when the status is not 0.
public func levenbergMarquardtFd(_ residual: @escaping (UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void, _ x: inout [Float], _ m: Int, _ options: Options32) throws -> Minimum32 {
    let box = Box_levenberg_marquardt_fd_f32(residual: residual)
    let ctx = Unmanaged.passUnretained(box).toOpaque()
    let t_residual: @convention(c) (UnsafePointer<Float>?, Int, UnsafeMutablePointer<Float>?, Int, UnsafeMutableRawPointer?) -> Void = { a0, a1, a2, a3, a4 in
    let cb = Unmanaged<Box_levenberg_marquardt_fd_f32>.fromOpaque(a4!).takeUnretainedValue()
    return cb.residual(UnsafeBufferPointer(start: a0, count: a1), UnsafeMutableBufferPointer(start: a2, count: a3)) }
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    let c_options = options.c
    var work = [Float](repeating: 0, count: rm_optimsmall_lm_work_len(m, x.count))
    var c_out = rm_optimsmall_minimum_f32()
    x.withUnsafeMutableBufferPointer { p_x in
        withUnsafePointer(to: c_options) { p_options in
            work.withUnsafeMutableBufferPointer { p_work in
                status = rm_optimsmall_levenberg_marquardt_fd_f32(t_residual, ctx, outPtr(p_x), p_x.count, m, p_options, outPtr(p_work), p_work.count, &c_out, &detail)
            }
        }
    }
    withExtendedLifetime(box) {}
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
    return Minimum32(c_out)
}

private final class Box_gradient_richardson_f32 {
    let f: (UnsafeBufferPointer<Float>) -> Float
    init(f: @escaping (UnsafeBufferPointer<Float>) -> Float) {
        self.f = f
    }
}

/// Calls `rm_optimsmall_gradient_richardson_f32`; throws `OptimSmallError` when the status is not 0.
public func gradientRichardson(_ f: @escaping (UnsafeBufferPointer<Float>) -> Float, _ x: inout [Float], _ g: inout [Float]) throws -> UInt32 {
    let box = Box_gradient_richardson_f32(f: f)
    let ctx = Unmanaged.passUnretained(box).toOpaque()
    let t_f: @convention(c) (UnsafePointer<Float>?, Int, UnsafeMutableRawPointer?) -> Float = { a0, a1, a2 in
    let cb = Unmanaged<Box_gradient_richardson_f32>.fromOpaque(a2!).takeUnretainedValue()
    return cb.f(UnsafeBufferPointer(start: a0, count: a1)) }
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    var c_out_evaluations: UInt32 = 0
    x.withUnsafeMutableBufferPointer { p_x in
        g.withUnsafeMutableBufferPointer { p_g in
            status = rm_optimsmall_gradient_richardson_f32(t_f, ctx, outPtr(p_x), p_x.count, outPtr(p_g), p_g.count, &c_out_evaluations, &detail)
        }
    }
    withExtendedLifetime(box) {}
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
    return c_out_evaluations
}

private final class Box_derivative_richardson_f32 {
    let f: (Float) -> Float
    init(f: @escaping (Float) -> Float) {
        self.f = f
    }
}

/// Calls `rm_optimsmall_derivative_richardson_f32`; throws `OptimSmallError` when the status is not 0.
public func derivativeRichardson(_ f: @escaping (Float) -> Float, _ x: Float) throws -> DerivativeRichardsonResult32 {
    let box = Box_derivative_richardson_f32(f: f)
    let ctx = Unmanaged.passUnretained(box).toOpaque()
    let t_f: @convention(c) (Float, UnsafeMutableRawPointer?) -> Float = { a0, a1 in
    let cb = Unmanaged<Box_derivative_richardson_f32>.fromOpaque(a1!).takeUnretainedValue()
    return cb.f(a0) }
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    var c_out: Float = Float(0)
    var c_out_evaluations: UInt32 = 0
    status = rm_optimsmall_derivative_richardson_f32(t_f, ctx, x, &c_out, &c_out_evaluations, &detail)
    withExtendedLifetime(box) {}
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
    return DerivativeRichardsonResult32(value: c_out, evaluations: c_out_evaluations)
}

private final class Box_hessian_fd_f32 {
    let f: (UnsafeBufferPointer<Float>) -> Float
    init(f: @escaping (UnsafeBufferPointer<Float>) -> Float) {
        self.f = f
    }
}

/// Calls `rm_optimsmall_hessian_fd_f32`; throws `OptimSmallError` when the status is not 0.
public func hessianFd(_ f: @escaping (UnsafeBufferPointer<Float>) -> Float, _ x: inout [Float], _ hess: inout [Float]) throws -> UInt32 {
    let box = Box_hessian_fd_f32(f: f)
    let ctx = Unmanaged.passUnretained(box).toOpaque()
    let t_f: @convention(c) (UnsafePointer<Float>?, Int, UnsafeMutableRawPointer?) -> Float = { a0, a1, a2 in
    let cb = Unmanaged<Box_hessian_fd_f32>.fromOpaque(a2!).takeUnretainedValue()
    return cb.f(UnsafeBufferPointer(start: a0, count: a1)) }
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    var c_out_evaluations: UInt32 = 0
    x.withUnsafeMutableBufferPointer { p_x in
        hess.withUnsafeMutableBufferPointer { p_hess in
            status = rm_optimsmall_hessian_fd_f32(t_f, ctx, outPtr(p_x), p_x.count, outPtr(p_hess), p_hess.count, &c_out_evaluations, &detail)
        }
    }
    withExtendedLifetime(box) {}
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
    return c_out_evaluations
}

/// Calls `rm_optimsmall_cholesky_logdet_f32`; throws `OptimSmallError` when the status is not 0.
public func choleskyLogdet(_ l: [Float], _ n: Int) throws -> Float {
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    var c_out: Float = Float(0)
    l.withUnsafeBufferPointer { p_l in
        status = rm_optimsmall_cholesky_logdet_f32(inPtr(p_l), p_l.count, n, &c_out, &detail)
    }
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
    return c_out
}

/// Calls `rm_optimsmall_cholesky_inverse_f32`; throws `OptimSmallError` when the status is not 0.
public func choleskyInverse(_ l: [Float], _ n: Int, _ out: inout [Float]) throws {
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    l.withUnsafeBufferPointer { p_l in
        out.withUnsafeMutableBufferPointer { p_out in
            status = rm_optimsmall_cholesky_inverse_f32(inPtr(p_l), p_l.count, n, outPtr(p_out), p_out.count, &detail)
        }
    }
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
}

/// Calls `rm_optimsmall_cholesky_rank1_update_f32`; throws `OptimSmallError` when the status is not 0.
public func choleskyRank1Update(_ l: inout [Float], _ n: Int, _ v: inout [Float]) throws {
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    l.withUnsafeMutableBufferPointer { p_l in
        v.withUnsafeMutableBufferPointer { p_v in
            status = rm_optimsmall_cholesky_rank1_update_f32(outPtr(p_l), p_l.count, n, outPtr(p_v), p_v.count, &detail)
        }
    }
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
}

/// Calls `rm_optimsmall_covariance_unscaled_f32`; throws `OptimSmallError` when the status is not 0.
public func covarianceUnscaled(_ jac: [Float], _ m: Int, _ n: Int, _ cov: inout [Float]) throws {
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    var work = [Float](repeating: 0, count: 4 * (max(m, n) + 4) * (max(m, n) + 4))
    jac.withUnsafeBufferPointer { p_jac in
        cov.withUnsafeMutableBufferPointer { p_cov in
            work.withUnsafeMutableBufferPointer { p_work in
                status = rm_optimsmall_covariance_unscaled_f32(inPtr(p_jac), p_jac.count, m, n, outPtr(p_cov), p_cov.count, outPtr(p_work), p_work.count, &detail)
            }
        }
    }
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
}

/// Calls `rm_optimsmall_standard_errors_f32`; throws `OptimSmallError` when the status is not 0.
public func standardErrors(_ cov: [Float], _ n: Int, _ se: inout [Float]) throws {
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    cov.withUnsafeBufferPointer { p_cov in
        se.withUnsafeMutableBufferPointer { p_se in
            status = rm_optimsmall_standard_errors_f32(inPtr(p_cov), p_cov.count, n, outPtr(p_se), p_se.count, &detail)
        }
    }
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
}

/// Calls `rm_optimsmall_correlation_f32`; throws `OptimSmallError` when the status is not 0.
public func correlation(_ cov: [Float], _ n: Int, _ corr: inout [Float]) throws {
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    cov.withUnsafeBufferPointer { p_cov in
        corr.withUnsafeMutableBufferPointer { p_corr in
            status = rm_optimsmall_correlation_f32(inPtr(p_cov), p_cov.count, n, outPtr(p_corr), p_corr.count, &detail)
        }
    }
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
}

private final class Box_levenberg_marquardt_weighted_f32 {
    let residual: (UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void
    let jacobian: (UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void
    init(residual: @escaping (UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void, jacobian: @escaping (UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void) {
        self.residual = residual
        self.jacobian = jacobian
    }
}

/// Calls `rm_optimsmall_levenberg_marquardt_weighted_f32`; throws `OptimSmallError` when the status is not 0.
public func levenbergMarquardtWeighted(_ residual: @escaping (UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void, _ jacobian: @escaping (UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void, _ weights: [Float], _ x: inout [Float], _ m: Int, _ options: Options32) throws -> Minimum32 {
    let box = Box_levenberg_marquardt_weighted_f32(residual: residual, jacobian: jacobian)
    let ctx = Unmanaged.passUnretained(box).toOpaque()
    let t_residual: @convention(c) (UnsafePointer<Float>?, Int, UnsafeMutablePointer<Float>?, Int, UnsafeMutableRawPointer?) -> Void = { a0, a1, a2, a3, a4 in
    let cb = Unmanaged<Box_levenberg_marquardt_weighted_f32>.fromOpaque(a4!).takeUnretainedValue()
    return cb.residual(UnsafeBufferPointer(start: a0, count: a1), UnsafeMutableBufferPointer(start: a2, count: a3)) }
    let t_jacobian: @convention(c) (UnsafePointer<Float>?, Int, UnsafeMutablePointer<Float>?, Int, UnsafeMutableRawPointer?) -> Void = { a0, a1, a2, a3, a4 in
    let cb = Unmanaged<Box_levenberg_marquardt_weighted_f32>.fromOpaque(a4!).takeUnretainedValue()
    return cb.jacobian(UnsafeBufferPointer(start: a0, count: a1), UnsafeMutableBufferPointer(start: a2, count: a3)) }
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    let c_options = options.c
    var work = [Float](repeating: 0, count: rm_optimsmall_lm_work_len(m, x.count))
    var c_out = rm_optimsmall_minimum_f32()
    weights.withUnsafeBufferPointer { p_weights in
        x.withUnsafeMutableBufferPointer { p_x in
            withUnsafePointer(to: c_options) { p_options in
                work.withUnsafeMutableBufferPointer { p_work in
                    status = rm_optimsmall_levenberg_marquardt_weighted_f32(t_residual, t_jacobian, ctx, inPtr(p_weights), p_weights.count, outPtr(p_x), p_x.count, m, p_options, outPtr(p_work), p_work.count, &c_out, &detail)
                }
            }
        }
    }
    withExtendedLifetime(box) {}
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
    return Minimum32(c_out)
}

private final class Box_levenberg_marquardt_robust_f32 {
    let residual: (UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void
    let jacobian: (UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void
    init(residual: @escaping (UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void, jacobian: @escaping (UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void) {
        self.residual = residual
        self.jacobian = jacobian
    }
}

/// Calls `rm_optimsmall_levenberg_marquardt_robust_f32`; throws `OptimSmallError` when the status is not 0.
public func levenbergMarquardtRobust(_ residual: @escaping (UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void, _ jacobian: @escaping (UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void, _ loss: UInt32, _ fScale: Float, _ x: inout [Float], _ m: Int, _ options: Options32) throws -> Minimum32 {
    let box = Box_levenberg_marquardt_robust_f32(residual: residual, jacobian: jacobian)
    let ctx = Unmanaged.passUnretained(box).toOpaque()
    let t_residual: @convention(c) (UnsafePointer<Float>?, Int, UnsafeMutablePointer<Float>?, Int, UnsafeMutableRawPointer?) -> Void = { a0, a1, a2, a3, a4 in
    let cb = Unmanaged<Box_levenberg_marquardt_robust_f32>.fromOpaque(a4!).takeUnretainedValue()
    return cb.residual(UnsafeBufferPointer(start: a0, count: a1), UnsafeMutableBufferPointer(start: a2, count: a3)) }
    let t_jacobian: @convention(c) (UnsafePointer<Float>?, Int, UnsafeMutablePointer<Float>?, Int, UnsafeMutableRawPointer?) -> Void = { a0, a1, a2, a3, a4 in
    let cb = Unmanaged<Box_levenberg_marquardt_robust_f32>.fromOpaque(a4!).takeUnretainedValue()
    return cb.jacobian(UnsafeBufferPointer(start: a0, count: a1), UnsafeMutableBufferPointer(start: a2, count: a3)) }
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    let c_options = options.c
    var work = [Float](repeating: 0, count: rm_optimsmall_lm_robust_work_len(m, x.count))
    var c_out = rm_optimsmall_minimum_f32()
    x.withUnsafeMutableBufferPointer { p_x in
        withUnsafePointer(to: c_options) { p_options in
            work.withUnsafeMutableBufferPointer { p_work in
                status = rm_optimsmall_levenberg_marquardt_robust_f32(t_residual, t_jacobian, ctx, loss, fScale, outPtr(p_x), p_x.count, m, p_options, outPtr(p_work), p_work.count, &c_out, &detail)
            }
        }
    }
    withExtendedLifetime(box) {}
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
    return Minimum32(c_out)
}

private final class Box_nelder_mead_bounded_f32 {
    let f: (UnsafeBufferPointer<Float>) -> Float
    init(f: @escaping (UnsafeBufferPointer<Float>) -> Float) {
        self.f = f
    }
}

/// Calls `rm_optimsmall_nelder_mead_bounded_f32`; throws `OptimSmallError` when the status is not 0.
public func nelderMeadBounded(_ f: @escaping (UnsafeBufferPointer<Float>) -> Float, _ x: inout [Float], _ lower: [Float], _ upper: [Float], _ options: Options32) throws -> Minimum32 {
    let box = Box_nelder_mead_bounded_f32(f: f)
    let ctx = Unmanaged.passUnretained(box).toOpaque()
    let t_f: @convention(c) (UnsafePointer<Float>?, Int, UnsafeMutableRawPointer?) -> Float = { a0, a1, a2 in
    let cb = Unmanaged<Box_nelder_mead_bounded_f32>.fromOpaque(a2!).takeUnretainedValue()
    return cb.f(UnsafeBufferPointer(start: a0, count: a1)) }
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    let c_options = options.c
    var work = [Float](repeating: 0, count: 4 * (max(x.count, lower.count, upper.count) + 4) * (max(x.count, lower.count, upper.count) + 4))
    var c_out = rm_optimsmall_minimum_f32()
    x.withUnsafeMutableBufferPointer { p_x in
        lower.withUnsafeBufferPointer { p_lower in
            upper.withUnsafeBufferPointer { p_upper in
                withUnsafePointer(to: c_options) { p_options in
                    work.withUnsafeMutableBufferPointer { p_work in
                        status = rm_optimsmall_nelder_mead_bounded_f32(t_f, ctx, outPtr(p_x), p_x.count, inPtr(p_lower), p_lower.count, inPtr(p_upper), p_upper.count, p_options, outPtr(p_work), p_work.count, &c_out, &detail)
                    }
                }
            }
        }
    }
    withExtendedLifetime(box) {}
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
    return Minimum32(c_out)
}

private final class Box_powell_bounded_f32 {
    let f: (UnsafeBufferPointer<Float>) -> Float
    init(f: @escaping (UnsafeBufferPointer<Float>) -> Float) {
        self.f = f
    }
}

/// Calls `rm_optimsmall_powell_bounded_f32`; throws `OptimSmallError` when the status is not 0.
public func powellBounded(_ f: @escaping (UnsafeBufferPointer<Float>) -> Float, _ x: inout [Float], _ lower: [Float], _ upper: [Float], _ options: Options32) throws -> Minimum32 {
    let box = Box_powell_bounded_f32(f: f)
    let ctx = Unmanaged.passUnretained(box).toOpaque()
    let t_f: @convention(c) (UnsafePointer<Float>?, Int, UnsafeMutableRawPointer?) -> Float = { a0, a1, a2 in
    let cb = Unmanaged<Box_powell_bounded_f32>.fromOpaque(a2!).takeUnretainedValue()
    return cb.f(UnsafeBufferPointer(start: a0, count: a1)) }
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    let c_options = options.c
    var work = [Float](repeating: 0, count: 4 * (max(x.count, lower.count, upper.count) + 4) * (max(x.count, lower.count, upper.count) + 4))
    var c_out = rm_optimsmall_minimum_f32()
    x.withUnsafeMutableBufferPointer { p_x in
        lower.withUnsafeBufferPointer { p_lower in
            upper.withUnsafeBufferPointer { p_upper in
                withUnsafePointer(to: c_options) { p_options in
                    work.withUnsafeMutableBufferPointer { p_work in
                        status = rm_optimsmall_powell_bounded_f32(t_f, ctx, outPtr(p_x), p_x.count, inPtr(p_lower), p_lower.count, inPtr(p_upper), p_upper.count, p_options, outPtr(p_work), p_work.count, &c_out, &detail)
                    }
                }
            }
        }
    }
    withExtendedLifetime(box) {}
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
    return Minimum32(c_out)
}

private final class Box_odr_fit_f32 {
    let model: (UnsafeBufferPointer<Float>, UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void
    let deriv: (UnsafeBufferPointer<Float>, UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void
    init(model: @escaping (UnsafeBufferPointer<Float>, UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void, deriv: @escaping (UnsafeBufferPointer<Float>, UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void) {
        self.model = model
        self.deriv = deriv
    }
}

/// Calls `rm_optimsmall_odr_fit_f32`; throws `OptimSmallError` when the status is not 0.
public func odrFit(_ model: @escaping (UnsafeBufferPointer<Float>, UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void, _ deriv: @escaping (UnsafeBufferPointer<Float>, UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void, _ n: Int, _ m: Int, _ q: Int, _ x: [Float], _ y: [Float], _ sigmaX: [Float], _ sigmaY: [Float], _ beta: inout [Float], _ delta: inout [Float], _ cov: inout [Float], _ options: Options32) throws -> Odr32 {
    let box = Box_odr_fit_f32(model: model, deriv: deriv)
    let ctx = Unmanaged.passUnretained(box).toOpaque()
    let t_model: @convention(c) (UnsafePointer<Float>?, Int, UnsafePointer<Float>?, Int, UnsafeMutablePointer<Float>?, Int, UnsafeMutableRawPointer?) -> Void = { a0, a1, a2, a3, a4, a5, a6 in
    let cb = Unmanaged<Box_odr_fit_f32>.fromOpaque(a6!).takeUnretainedValue()
    return cb.model(UnsafeBufferPointer(start: a0, count: a1), UnsafeBufferPointer(start: a2, count: a3), UnsafeMutableBufferPointer(start: a4, count: a5)) }
    let t_deriv: @convention(c) (UnsafePointer<Float>?, Int, UnsafePointer<Float>?, Int, UnsafeMutablePointer<Float>?, Int, UnsafeMutablePointer<Float>?, Int, UnsafeMutableRawPointer?) -> Void = { a0, a1, a2, a3, a4, a5, a6, a7, a8 in
    let cb = Unmanaged<Box_odr_fit_f32>.fromOpaque(a8!).takeUnretainedValue()
    return cb.deriv(UnsafeBufferPointer(start: a0, count: a1), UnsafeBufferPointer(start: a2, count: a3), UnsafeMutableBufferPointer(start: a4, count: a5), UnsafeMutableBufferPointer(start: a6, count: a7)) }
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    let c_options = options.c
    var work = [Float](repeating: 0, count: 4 * (max(n, m, q) + 4) * (max(n, m, q) + 4))
    var c_out = rm_optimsmall_odr_f32()
    x.withUnsafeBufferPointer { p_x in
        y.withUnsafeBufferPointer { p_y in
            sigmaX.withUnsafeBufferPointer { p_sigmaX in
                sigmaY.withUnsafeBufferPointer { p_sigmaY in
                    beta.withUnsafeMutableBufferPointer { p_beta in
                        delta.withUnsafeMutableBufferPointer { p_delta in
                            cov.withUnsafeMutableBufferPointer { p_cov in
                                withUnsafePointer(to: c_options) { p_options in
                                    work.withUnsafeMutableBufferPointer { p_work in
                                        status = rm_optimsmall_odr_fit_f32(t_model, t_deriv, ctx, n, m, q, inPtr(p_x), p_x.count, inPtr(p_y), p_y.count, inPtr(p_sigmaX), p_sigmaX.count, inPtr(p_sigmaY), p_sigmaY.count, outPtr(p_beta), p_beta.count, outPtr(p_delta), p_delta.count, outPtr(p_cov), p_cov.count, p_options, outPtr(p_work), p_work.count, &c_out, &detail)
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
    return Odr32(c_out)
}

private final class Box_odr_fit_cov_f32 {
    let model: (UnsafeBufferPointer<Float>, UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void
    let deriv: (UnsafeBufferPointer<Float>, UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void
    init(model: @escaping (UnsafeBufferPointer<Float>, UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void, deriv: @escaping (UnsafeBufferPointer<Float>, UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void) {
        self.model = model
        self.deriv = deriv
    }
}

/// Calls `rm_optimsmall_odr_fit_cov_f32`; throws `OptimSmallError` when the status is not 0.
public func odrFitCov(_ model: @escaping (UnsafeBufferPointer<Float>, UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void, _ deriv: @escaping (UnsafeBufferPointer<Float>, UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void, _ n: Int, _ m: Int, _ q: Int, _ x: [Float], _ y: [Float], _ errCov: [Float], _ beta: inout [Float], _ delta: inout [Float], _ cov: inout [Float], _ options: Options32) throws -> Odr32 {
    let box = Box_odr_fit_cov_f32(model: model, deriv: deriv)
    let ctx = Unmanaged.passUnretained(box).toOpaque()
    let t_model: @convention(c) (UnsafePointer<Float>?, Int, UnsafePointer<Float>?, Int, UnsafeMutablePointer<Float>?, Int, UnsafeMutableRawPointer?) -> Void = { a0, a1, a2, a3, a4, a5, a6 in
    let cb = Unmanaged<Box_odr_fit_cov_f32>.fromOpaque(a6!).takeUnretainedValue()
    return cb.model(UnsafeBufferPointer(start: a0, count: a1), UnsafeBufferPointer(start: a2, count: a3), UnsafeMutableBufferPointer(start: a4, count: a5)) }
    let t_deriv: @convention(c) (UnsafePointer<Float>?, Int, UnsafePointer<Float>?, Int, UnsafeMutablePointer<Float>?, Int, UnsafeMutablePointer<Float>?, Int, UnsafeMutableRawPointer?) -> Void = { a0, a1, a2, a3, a4, a5, a6, a7, a8 in
    let cb = Unmanaged<Box_odr_fit_cov_f32>.fromOpaque(a8!).takeUnretainedValue()
    return cb.deriv(UnsafeBufferPointer(start: a0, count: a1), UnsafeBufferPointer(start: a2, count: a3), UnsafeMutableBufferPointer(start: a4, count: a5), UnsafeMutableBufferPointer(start: a6, count: a7)) }
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    let c_options = options.c
    var work = [Float](repeating: 0, count: 4 * (max(n, m, q) + 4) * (max(n, m, q) + 4))
    var c_out = rm_optimsmall_odr_f32()
    x.withUnsafeBufferPointer { p_x in
        y.withUnsafeBufferPointer { p_y in
            errCov.withUnsafeBufferPointer { p_errCov in
                beta.withUnsafeMutableBufferPointer { p_beta in
                    delta.withUnsafeMutableBufferPointer { p_delta in
                        cov.withUnsafeMutableBufferPointer { p_cov in
                            withUnsafePointer(to: c_options) { p_options in
                                work.withUnsafeMutableBufferPointer { p_work in
                                    status = rm_optimsmall_odr_fit_cov_f32(t_model, t_deriv, ctx, n, m, q, inPtr(p_x), p_x.count, inPtr(p_y), p_y.count, inPtr(p_errCov), p_errCov.count, outPtr(p_beta), p_beta.count, outPtr(p_delta), p_delta.count, outPtr(p_cov), p_cov.count, p_options, outPtr(p_work), p_work.count, &c_out, &detail)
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
    return Odr32(c_out)
}

private final class Box_odr_fit_fd_f32 {
    let model: (UnsafeBufferPointer<Float>, UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void
    init(model: @escaping (UnsafeBufferPointer<Float>, UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void) {
        self.model = model
    }
}

/// Calls `rm_optimsmall_odr_fit_fd_f32`; throws `OptimSmallError` when the status is not 0.
public func odrFitFd(_ model: @escaping (UnsafeBufferPointer<Float>, UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void, _ n: Int, _ m: Int, _ q: Int, _ x: [Float], _ y: [Float], _ sigmaX: [Float], _ sigmaY: [Float], _ beta: inout [Float], _ delta: inout [Float], _ cov: inout [Float], _ options: Options32) throws -> Odr32 {
    let box = Box_odr_fit_fd_f32(model: model)
    let ctx = Unmanaged.passUnretained(box).toOpaque()
    let t_model: @convention(c) (UnsafePointer<Float>?, Int, UnsafePointer<Float>?, Int, UnsafeMutablePointer<Float>?, Int, UnsafeMutableRawPointer?) -> Void = { a0, a1, a2, a3, a4, a5, a6 in
    let cb = Unmanaged<Box_odr_fit_fd_f32>.fromOpaque(a6!).takeUnretainedValue()
    return cb.model(UnsafeBufferPointer(start: a0, count: a1), UnsafeBufferPointer(start: a2, count: a3), UnsafeMutableBufferPointer(start: a4, count: a5)) }
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    let c_options = options.c
    var work = [Float](repeating: 0, count: 4 * (max(n, m, q) + 4) * (max(n, m, q) + 4))
    var c_out = rm_optimsmall_odr_f32()
    x.withUnsafeBufferPointer { p_x in
        y.withUnsafeBufferPointer { p_y in
            sigmaX.withUnsafeBufferPointer { p_sigmaX in
                sigmaY.withUnsafeBufferPointer { p_sigmaY in
                    beta.withUnsafeMutableBufferPointer { p_beta in
                        delta.withUnsafeMutableBufferPointer { p_delta in
                            cov.withUnsafeMutableBufferPointer { p_cov in
                                withUnsafePointer(to: c_options) { p_options in
                                    work.withUnsafeMutableBufferPointer { p_work in
                                        status = rm_optimsmall_odr_fit_fd_f32(t_model, ctx, n, m, q, inPtr(p_x), p_x.count, inPtr(p_y), p_y.count, inPtr(p_sigmaX), p_sigmaX.count, inPtr(p_sigmaY), p_sigmaY.count, outPtr(p_beta), p_beta.count, outPtr(p_delta), p_delta.count, outPtr(p_cov), p_cov.count, p_options, outPtr(p_work), p_work.count, &c_out, &detail)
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
    return Odr32(c_out)
}

private final class Box_odr_fit_implicit_f32 {
    let model: (UnsafeBufferPointer<Float>, UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void
    let deriv: (UnsafeBufferPointer<Float>, UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void
    init(model: @escaping (UnsafeBufferPointer<Float>, UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void, deriv: @escaping (UnsafeBufferPointer<Float>, UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void) {
        self.model = model
        self.deriv = deriv
    }
}

/// Calls `rm_optimsmall_odr_fit_implicit_f32`; throws `OptimSmallError` when the status is not 0.
public func odrFitImplicit(_ model: @escaping (UnsafeBufferPointer<Float>, UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void, _ deriv: @escaping (UnsafeBufferPointer<Float>, UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void, _ n: Int, _ m: Int, _ q: Int, _ x: [Float], _ y: [Float], _ sigmaX: [Float], _ sigmaY: [Float], _ beta: inout [Float], _ delta: inout [Float], _ cov: inout [Float], _ options: Options32) throws -> Odr32 {
    let box = Box_odr_fit_implicit_f32(model: model, deriv: deriv)
    let ctx = Unmanaged.passUnretained(box).toOpaque()
    let t_model: @convention(c) (UnsafePointer<Float>?, Int, UnsafePointer<Float>?, Int, UnsafeMutablePointer<Float>?, Int, UnsafeMutableRawPointer?) -> Void = { a0, a1, a2, a3, a4, a5, a6 in
    let cb = Unmanaged<Box_odr_fit_implicit_f32>.fromOpaque(a6!).takeUnretainedValue()
    return cb.model(UnsafeBufferPointer(start: a0, count: a1), UnsafeBufferPointer(start: a2, count: a3), UnsafeMutableBufferPointer(start: a4, count: a5)) }
    let t_deriv: @convention(c) (UnsafePointer<Float>?, Int, UnsafePointer<Float>?, Int, UnsafeMutablePointer<Float>?, Int, UnsafeMutablePointer<Float>?, Int, UnsafeMutableRawPointer?) -> Void = { a0, a1, a2, a3, a4, a5, a6, a7, a8 in
    let cb = Unmanaged<Box_odr_fit_implicit_f32>.fromOpaque(a8!).takeUnretainedValue()
    return cb.deriv(UnsafeBufferPointer(start: a0, count: a1), UnsafeBufferPointer(start: a2, count: a3), UnsafeMutableBufferPointer(start: a4, count: a5), UnsafeMutableBufferPointer(start: a6, count: a7)) }
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    let c_options = options.c
    var work = [Float](repeating: 0, count: 4 * (max(n, m, q) + 4) * (max(n, m, q) + 4))
    var c_out = rm_optimsmall_odr_f32()
    x.withUnsafeBufferPointer { p_x in
        y.withUnsafeBufferPointer { p_y in
            sigmaX.withUnsafeBufferPointer { p_sigmaX in
                sigmaY.withUnsafeBufferPointer { p_sigmaY in
                    beta.withUnsafeMutableBufferPointer { p_beta in
                        delta.withUnsafeMutableBufferPointer { p_delta in
                            cov.withUnsafeMutableBufferPointer { p_cov in
                                withUnsafePointer(to: c_options) { p_options in
                                    work.withUnsafeMutableBufferPointer { p_work in
                                        status = rm_optimsmall_odr_fit_implicit_f32(t_model, t_deriv, ctx, n, m, q, inPtr(p_x), p_x.count, inPtr(p_y), p_y.count, inPtr(p_sigmaX), p_sigmaX.count, inPtr(p_sigmaY), p_sigmaY.count, outPtr(p_beta), p_beta.count, outPtr(p_delta), p_delta.count, outPtr(p_cov), p_cov.count, p_options, outPtr(p_work), p_work.count, &c_out, &detail)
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
    return Odr32(c_out)
}

private final class Box_odr_fixed_f32 {
    let model: (UnsafeBufferPointer<Float>, UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void
    let deriv: (UnsafeBufferPointer<Float>, UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void
    init(model: @escaping (UnsafeBufferPointer<Float>, UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void, deriv: @escaping (UnsafeBufferPointer<Float>, UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void) {
        self.model = model
        self.deriv = deriv
    }
}

/// Calls `rm_optimsmall_odr_fixed_f32`; throws `OptimSmallError` when the status is not 0.
public func odrFixed(_ model: @escaping (UnsafeBufferPointer<Float>, UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void, _ deriv: @escaping (UnsafeBufferPointer<Float>, UnsafeBufferPointer<Float>, UnsafeMutableBufferPointer<Float>, UnsafeMutableBufferPointer<Float>) -> Void, _ n: Int, _ m: Int, _ q: Int, _ x: [Float], _ y: [Float], _ sigmaX: [Float], _ sigmaY: [Float], _ fixed: [Float], _ lower: [Float], _ upper: [Float], _ beta: inout [Float], _ delta: inout [Float], _ cov: inout [Float], _ options: Options32) throws -> Odr32 {
    let box = Box_odr_fixed_f32(model: model, deriv: deriv)
    let ctx = Unmanaged.passUnretained(box).toOpaque()
    let t_model: @convention(c) (UnsafePointer<Float>?, Int, UnsafePointer<Float>?, Int, UnsafeMutablePointer<Float>?, Int, UnsafeMutableRawPointer?) -> Void = { a0, a1, a2, a3, a4, a5, a6 in
    let cb = Unmanaged<Box_odr_fixed_f32>.fromOpaque(a6!).takeUnretainedValue()
    return cb.model(UnsafeBufferPointer(start: a0, count: a1), UnsafeBufferPointer(start: a2, count: a3), UnsafeMutableBufferPointer(start: a4, count: a5)) }
    let t_deriv: @convention(c) (UnsafePointer<Float>?, Int, UnsafePointer<Float>?, Int, UnsafeMutablePointer<Float>?, Int, UnsafeMutablePointer<Float>?, Int, UnsafeMutableRawPointer?) -> Void = { a0, a1, a2, a3, a4, a5, a6, a7, a8 in
    let cb = Unmanaged<Box_odr_fixed_f32>.fromOpaque(a8!).takeUnretainedValue()
    return cb.deriv(UnsafeBufferPointer(start: a0, count: a1), UnsafeBufferPointer(start: a2, count: a3), UnsafeMutableBufferPointer(start: a4, count: a5), UnsafeMutableBufferPointer(start: a6, count: a7)) }
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    let c_options = options.c
    var work = [Float](repeating: 0, count: 4 * (max(n, m, q) + 4) * (max(n, m, q) + 4))
    var c_out = rm_optimsmall_odr_f32()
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
                                                    status = rm_optimsmall_odr_fixed_f32(t_model, t_deriv, ctx, n, m, q, inPtr(p_x), p_x.count, inPtr(p_y), p_y.count, inPtr(p_sigmaX), p_sigmaX.count, inPtr(p_sigmaY), p_sigmaY.count, inPtr(p_fixed), p_fixed.count, inPtr(p_lower), p_lower.count, inPtr(p_upper), p_upper.count, outPtr(p_beta), p_beta.count, outPtr(p_delta), p_delta.count, outPtr(p_cov), p_cov.count, p_options, outPtr(p_work), p_work.count, &c_out, &detail)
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
    return Odr32(c_out)
}

/// Calls `rm_optimsmall_odr_fit_model_f32`; throws `OptimSmallError` when the status is not 0.
public func odrFitModel(_ model: UInt32, _ n: Int, _ x: [Float], _ y: [Float], _ sigmaX: [Float], _ sigmaY: [Float], _ beta: inout [Float], _ delta: inout [Float], _ cov: inout [Float], _ options: Options32) throws -> Odr32 {
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    let c_options = options.c
    var work = [Float](repeating: 0, count: 4 * (n + 4) * (n + 4))
    var c_out = rm_optimsmall_odr_f32()
    x.withUnsafeBufferPointer { p_x in
        y.withUnsafeBufferPointer { p_y in
            sigmaX.withUnsafeBufferPointer { p_sigmaX in
                sigmaY.withUnsafeBufferPointer { p_sigmaY in
                    beta.withUnsafeMutableBufferPointer { p_beta in
                        delta.withUnsafeMutableBufferPointer { p_delta in
                            cov.withUnsafeMutableBufferPointer { p_cov in
                                withUnsafePointer(to: c_options) { p_options in
                                    work.withUnsafeMutableBufferPointer { p_work in
                                        status = rm_optimsmall_odr_fit_model_f32(model, n, inPtr(p_x), p_x.count, inPtr(p_y), p_y.count, inPtr(p_sigmaX), p_sigmaX.count, inPtr(p_sigmaY), p_sigmaY.count, outPtr(p_beta), p_beta.count, outPtr(p_delta), p_delta.count, outPtr(p_cov), p_cov.count, p_options, outPtr(p_work), p_work.count, &c_out, &detail)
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
    return Odr32(c_out)
}

/// Calls `rm_optimsmall_curve_value_f32`; throws `OptimSmallError` when the status is not 0.
public func curveValue(_ curve: UInt32, _ p: [Float], _ x: Float) throws -> Float {
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    var c_out: Float = Float(0)
    p.withUnsafeBufferPointer { p_p in
        status = rm_optimsmall_curve_value_f32(curve, inPtr(p_p), p_p.count, x, &c_out, &detail)
    }
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
    return c_out
}

/// Calls `rm_optimsmall_curve_gradient_f32`; throws `OptimSmallError` when the status is not 0.
public func curveGradient(_ curve: UInt32, _ p: [Float], _ x: Float, _ grad: inout [Float]) throws -> Float {
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    var c_out: Float = Float(0)
    p.withUnsafeBufferPointer { p_p in
        grad.withUnsafeMutableBufferPointer { p_grad in
            status = rm_optimsmall_curve_gradient_f32(curve, inPtr(p_p), p_p.count, x, outPtr(p_grad), p_grad.count, &c_out, &detail)
        }
    }
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
    return c_out
}

/// Calls `rm_optimsmall_curve_start_f32`; throws `OptimSmallError` when the status is not 0.
public func curveStart(_ curve: UInt32, _ x: [Float], _ y: [Float], _ p: inout [Float]) throws {
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    x.withUnsafeBufferPointer { p_x in
        y.withUnsafeBufferPointer { p_y in
            p.withUnsafeMutableBufferPointer { p_p in
                status = rm_optimsmall_curve_start_f32(curve, inPtr(p_x), p_x.count, inPtr(p_y), p_y.count, outPtr(p_p), p_p.count, &detail)
            }
        }
    }
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
}

/// Calls `rm_optimsmall_curve_fit_f32`; throws `OptimSmallError` when the status is not 0.
public func curveFit(_ curve: UInt32, _ x: [Float], _ y: [Float], _ weights: [Float], _ p: inout [Float], _ options: Options32) throws -> Minimum32 {
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    let c_options = options.c
    var work = [Float](repeating: 0, count: rm_optimsmall_curve_work_len(curve, x.count))
    var c_out = rm_optimsmall_minimum_f32()
    x.withUnsafeBufferPointer { p_x in
        y.withUnsafeBufferPointer { p_y in
            weights.withUnsafeBufferPointer { p_weights in
                p.withUnsafeMutableBufferPointer { p_p in
                    withUnsafePointer(to: c_options) { p_options in
                        work.withUnsafeMutableBufferPointer { p_work in
                            status = rm_optimsmall_curve_fit_f32(curve, inPtr(p_x), p_x.count, inPtr(p_y), p_y.count, inPtr(p_weights), p_weights.count, outPtr(p_p), p_p.count, p_options, outPtr(p_work), p_work.count, &c_out, &detail)
                        }
                    }
                }
            }
        }
    }
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
    return Minimum32(c_out)
}

/// Calls `rm_optimsmall_curve_covariance_f32`; throws `OptimSmallError` when the status is not 0.
public func curveCovariance(_ curve: UInt32, _ x: [Float], _ weights: [Float], _ p: [Float], _ cost: Float, _ cov: inout [Float]) throws {
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    var work = [Float](repeating: 0, count: 4 * (max(x.count, weights.count, p.count, cov.count) + 4) * (max(x.count, weights.count, p.count, cov.count) + 4))
    x.withUnsafeBufferPointer { p_x in
        weights.withUnsafeBufferPointer { p_weights in
            p.withUnsafeBufferPointer { p_p in
                cov.withUnsafeMutableBufferPointer { p_cov in
                    work.withUnsafeMutableBufferPointer { p_work in
                        status = rm_optimsmall_curve_covariance_f32(curve, inPtr(p_x), p_x.count, inPtr(p_weights), p_weights.count, inPtr(p_p), p_p.count, cost, outPtr(p_cov), p_cov.count, outPtr(p_work), p_work.count, &detail)
                    }
                }
            }
        }
    }
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
}

/// Calls `rm_optimsmall_curve_value_u_f32`; throws `OptimSmallError` when the status is not 0.
public func curveValueU(_ curve: UInt32, _ p: [Float], _ cov: [Float], _ x: Float) throws -> CurveValueUResult32 {
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    var c_out: Float = Float(0)
    var c_out_sigma: Float = Float(0)
    p.withUnsafeBufferPointer { p_p in
        cov.withUnsafeBufferPointer { p_cov in
            status = rm_optimsmall_curve_value_u_f32(curve, inPtr(p_p), p_p.count, inPtr(p_cov), p_cov.count, x, &c_out, &c_out_sigma, &detail)
        }
    }
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
    return CurveValueUResult32(value: c_out, sigma: c_out_sigma)
}

/// Calls `rm_optimsmall_curve_inverse_f32`; throws `OptimSmallError` when the status is not 0.
public func curveInverse(_ curve: UInt32, _ p: [Float], _ y: Float) throws -> Float {
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    var c_out: Float = Float(0)
    p.withUnsafeBufferPointer { p_p in
        status = rm_optimsmall_curve_inverse_f32(curve, inPtr(p_p), p_p.count, y, &c_out, &detail)
    }
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
    return c_out
}

/// Calls `rm_optimsmall_curve_inverse_u_f32`; throws `OptimSmallError` when the status is not 0.
public func curveInverseU(_ curve: UInt32, _ p: [Float], _ cov: [Float], _ y: Float, _ sigmaY: Float) throws -> CurveInverseUResult32 {
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    var c_out: Float = Float(0)
    var c_out_sigma: Float = Float(0)
    p.withUnsafeBufferPointer { p_p in
        cov.withUnsafeBufferPointer { p_cov in
            status = rm_optimsmall_curve_inverse_u_f32(curve, inPtr(p_p), p_p.count, inPtr(p_cov), p_cov.count, y, sigmaY, &c_out, &c_out_sigma, &detail)
        }
    }
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
    return CurveInverseUResult32(value: c_out, sigma: c_out_sigma)
}

/// Calls `rm_optimsmall_curve_half_response_f32`; throws `OptimSmallError` when the status is not 0.
public func curveHalfResponse(_ curve: UInt32, _ p: [Float]) throws -> Float {
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    var c_out: Float = Float(0)
    p.withUnsafeBufferPointer { p_p in
        status = rm_optimsmall_curve_half_response_f32(curve, inPtr(p_p), p_p.count, &c_out, &detail)
    }
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
    return c_out
}

/// Calls `rm_optimsmall_curve_half_response_u_f32`; throws `OptimSmallError` when the status is not 0.
public func curveHalfResponseU(_ curve: UInt32, _ p: [Float], _ cov: [Float]) throws -> CurveHalfResponseUResult32 {
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    var c_out: Float = Float(0)
    var c_out_sigma: Float = Float(0)
    p.withUnsafeBufferPointer { p_p in
        cov.withUnsafeBufferPointer { p_cov in
            status = rm_optimsmall_curve_half_response_u_f32(curve, inPtr(p_p), p_p.count, inPtr(p_cov), p_cov.count, &c_out, &c_out_sigma, &detail)
        }
    }
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
    return CurveHalfResponseUResult32(value: c_out, sigma: c_out_sigma)
}

/// Calls `rm_optimsmall_nnls_f32`; throws `OptimSmallError` when the status is not 0.
public func nnls(_ a: [Float], _ m: Int, _ n: Int, _ b: [Float], _ x: inout [Float]) throws -> NnlsResult32 {
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    var work = [Float](repeating: 0, count: rm_optimsmall_nnls_work_len(m, n))
    var c_out_residual_norm: Float = Float(0)
    var c_out_iterations: UInt32 = 0
    var c_out_free_count: Int = 0
    a.withUnsafeBufferPointer { p_a in
        b.withUnsafeBufferPointer { p_b in
            x.withUnsafeMutableBufferPointer { p_x in
                work.withUnsafeMutableBufferPointer { p_work in
                    status = rm_optimsmall_nnls_f32(inPtr(p_a), p_a.count, m, n, inPtr(p_b), p_b.count, outPtr(p_x), p_x.count, outPtr(p_work), p_work.count, &c_out_residual_norm, &c_out_iterations, &c_out_free_count, &detail)
                }
            }
        }
    }
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
    return NnlsResult32(residualNorm: c_out_residual_norm, iterations: c_out_iterations, freeCount: c_out_free_count)
}

/// Calls `rm_optimsmall_nnls_weighted_f32`; throws `OptimSmallError` when the status is not 0.
public func nnlsWeighted(_ a: [Float], _ m: Int, _ n: Int, _ b: [Float], _ sigma: [Float], _ x: inout [Float]) throws -> NnlsWeightedResult32 {
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    var work = [Float](repeating: 0, count: rm_optimsmall_nnls_work_len(m, n))
    var c_out_residual_norm: Float = Float(0)
    var c_out_iterations: UInt32 = 0
    var c_out_free_count: Int = 0
    a.withUnsafeBufferPointer { p_a in
        b.withUnsafeBufferPointer { p_b in
            sigma.withUnsafeBufferPointer { p_sigma in
                x.withUnsafeMutableBufferPointer { p_x in
                    work.withUnsafeMutableBufferPointer { p_work in
                        status = rm_optimsmall_nnls_weighted_f32(inPtr(p_a), p_a.count, m, n, inPtr(p_b), p_b.count, inPtr(p_sigma), p_sigma.count, outPtr(p_x), p_x.count, outPtr(p_work), p_work.count, &c_out_residual_norm, &c_out_iterations, &c_out_free_count, &detail)
                    }
                }
            }
        }
    }
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
    return NnlsWeightedResult32(residualNorm: c_out_residual_norm, iterations: c_out_iterations, freeCount: c_out_free_count)
}

/// Calls `rm_optimsmall_bounded_least_squares_f32`; throws `OptimSmallError` when the status is not 0.
public func boundedLeastSquares(_ a: [Float], _ m: Int, _ n: Int, _ b: [Float], _ lower: [Float], _ upper: [Float], _ x: inout [Float]) throws -> BoundedLeastSquaresResult32 {
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    var work = [Float](repeating: 0, count: rm_optimsmall_nnls_work_len(m, n))
    var c_out_residual_norm: Float = Float(0)
    var c_out_iterations: UInt32 = 0
    var c_out_free_count: Int = 0
    a.withUnsafeBufferPointer { p_a in
        b.withUnsafeBufferPointer { p_b in
            lower.withUnsafeBufferPointer { p_lower in
                upper.withUnsafeBufferPointer { p_upper in
                    x.withUnsafeMutableBufferPointer { p_x in
                        work.withUnsafeMutableBufferPointer { p_work in
                            status = rm_optimsmall_bounded_least_squares_f32(inPtr(p_a), p_a.count, m, n, inPtr(p_b), p_b.count, inPtr(p_lower), p_lower.count, inPtr(p_upper), p_upper.count, outPtr(p_x), p_x.count, outPtr(p_work), p_work.count, &c_out_residual_norm, &c_out_iterations, &c_out_free_count, &detail)
                        }
                    }
                }
            }
        }
    }
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
    return BoundedLeastSquaresResult32(residualNorm: c_out_residual_norm, iterations: c_out_iterations, freeCount: c_out_free_count)
}

/// Calls `rm_optimsmall_nnls_covariance_f32`; throws `OptimSmallError` when the status is not 0.
public func nnlsCovariance(_ a: [Float], _ m: Int, _ n: Int, _ x: [Float], _ residualNorm: Float, _ cov: inout [Float]) throws {
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    var work = [Float](repeating: 0, count: 4 * (max(m, n) + 4) * (max(m, n) + 4))
    a.withUnsafeBufferPointer { p_a in
        x.withUnsafeBufferPointer { p_x in
            cov.withUnsafeMutableBufferPointer { p_cov in
                work.withUnsafeMutableBufferPointer { p_work in
                    status = rm_optimsmall_nnls_covariance_f32(inPtr(p_a), p_a.count, m, n, inPtr(p_x), p_x.count, residualNorm, outPtr(p_cov), p_cov.count, outPtr(p_work), p_work.count, &detail)
                }
            }
        }
    }
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
}

/// Calls `rm_optimsmall_nnls_with_sum_constraint_f32`; throws `OptimSmallError` when the status is not 0.
public func nnlsWithSumConstraint(_ a: [Float], _ m: Int, _ n: Int, _ b: [Float], _ total: Float, _ x: inout [Float]) throws -> NnlsWithSumConstraintResult32 {
    var detail = rm_optimsmall_error_detail()
    var status: Int32 = 0
    var work = [Float](repeating: 0, count: rm_optimsmall_nnls_work_len(m, n))
    var c_out_residual_norm: Float = Float(0)
    var c_out_iterations: UInt32 = 0
    var c_out_free_count: Int = 0
    a.withUnsafeBufferPointer { p_a in
        b.withUnsafeBufferPointer { p_b in
            x.withUnsafeMutableBufferPointer { p_x in
                work.withUnsafeMutableBufferPointer { p_work in
                    status = rm_optimsmall_nnls_with_sum_constraint_f32(inPtr(p_a), p_a.count, m, n, inPtr(p_b), p_b.count, total, outPtr(p_x), p_x.count, outPtr(p_work), p_work.count, &c_out_residual_norm, &c_out_iterations, &c_out_free_count, &detail)
                }
            }
        }
    }
    if status != 0 {
        throw OptimSmallError(status: status, detail: detail)
    }
    return NnlsWithSumConstraintResult32(residualNorm: c_out_residual_norm, iterations: c_out_iterations, freeCount: c_out_free_count)
}
