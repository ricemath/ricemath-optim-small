// DO NOT EDIT. Written by python3 -I tools/gen_swift.py from the C header.

import CRiceMathOptimSmall

public enum Stop: Int32, Sendable {
    case unknown = 4
    case tolerance = 0
    case gradient = 1
    case smallStep = 2
    case noProgress = 3
    init(code: Int32) {
        self = Stop(rawValue: code) ?? .unknown
    }
}

public struct Options: Sendable {
    public var xtolAbs: Double
    public var xtolRel: Double
    public var ftolAbs: Double
    public var ftolRel: Double
    public var gtol: Double
    public var maxIter: UInt32
    public var maxEvals: UInt32
    public init(xtolAbs: Double, xtolRel: Double, ftolAbs: Double, ftolRel: Double, gtol: Double, maxIter: UInt32, maxEvals: UInt32) {
        self.xtolAbs = xtolAbs
        self.xtolRel = xtolRel
        self.ftolAbs = ftolAbs
        self.ftolRel = ftolRel
        self.gtol = gtol
        self.maxIter = maxIter
        self.maxEvals = maxEvals
    }
    init(_ c: rm_optimsmall_options) {
        self.xtolAbs = c.xtol_abs
        self.xtolRel = c.xtol_rel
        self.ftolAbs = c.ftol_abs
        self.ftolRel = c.ftol_rel
        self.gtol = c.gtol
        self.maxIter = c.max_iter
        self.maxEvals = c.max_evals
    }
    var c: rm_optimsmall_options {
        rm_optimsmall_options(xtol_abs: xtolAbs, xtol_rel: xtolRel, ftol_abs: ftolAbs, ftol_rel: ftolRel, gtol: gtol, max_iter: maxIter, max_evals: maxEvals)
    }
}

public struct Options32: Sendable {
    public var xtolAbs: Float
    public var xtolRel: Float
    public var ftolAbs: Float
    public var ftolRel: Float
    public var gtol: Float
    public var maxIter: UInt32
    public var maxEvals: UInt32
    public init(xtolAbs: Float, xtolRel: Float, ftolAbs: Float, ftolRel: Float, gtol: Float, maxIter: UInt32, maxEvals: UInt32) {
        self.xtolAbs = xtolAbs
        self.xtolRel = xtolRel
        self.ftolAbs = ftolAbs
        self.ftolRel = ftolRel
        self.gtol = gtol
        self.maxIter = maxIter
        self.maxEvals = maxEvals
    }
    init(_ c: rm_optimsmall_options_f32) {
        self.xtolAbs = c.xtol_abs
        self.xtolRel = c.xtol_rel
        self.ftolAbs = c.ftol_abs
        self.ftolRel = c.ftol_rel
        self.gtol = c.gtol
        self.maxIter = c.max_iter
        self.maxEvals = c.max_evals
    }
    var c: rm_optimsmall_options_f32 {
        rm_optimsmall_options_f32(xtol_abs: xtolAbs, xtol_rel: xtolRel, ftol_abs: ftolAbs, ftol_rel: ftolRel, gtol: gtol, max_iter: maxIter, max_evals: maxEvals)
    }
}

public struct Scalar: Sendable {
    public var x: Double
    public var value: Double
    public var lo: Double
    public var hi: Double
    public var iterations: UInt32
    public var evaluations: UInt32
    public var stop: Stop
    public init(x: Double, value: Double, lo: Double, hi: Double, iterations: UInt32, evaluations: UInt32, stop: Stop) {
        self.x = x
        self.value = value
        self.lo = lo
        self.hi = hi
        self.iterations = iterations
        self.evaluations = evaluations
        self.stop = stop
    }
    init(_ c: rm_optimsmall_scalar) {
        self.x = c.x
        self.value = c.value
        self.lo = c.lo
        self.hi = c.hi
        self.iterations = c.iterations
        self.evaluations = c.evaluations
        self.stop = Stop(code: c.stop)
    }
}

public struct Scalar32: Sendable {
    public var x: Float
    public var value: Float
    public var lo: Float
    public var hi: Float
    public var iterations: UInt32
    public var evaluations: UInt32
    public var stop: Stop
    public init(x: Float, value: Float, lo: Float, hi: Float, iterations: UInt32, evaluations: UInt32, stop: Stop) {
        self.x = x
        self.value = value
        self.lo = lo
        self.hi = hi
        self.iterations = iterations
        self.evaluations = evaluations
        self.stop = stop
    }
    init(_ c: rm_optimsmall_scalar_f32) {
        self.x = c.x
        self.value = c.value
        self.lo = c.lo
        self.hi = c.hi
        self.iterations = c.iterations
        self.evaluations = c.evaluations
        self.stop = Stop(code: c.stop)
    }
}

public struct Bracket: Sendable {
    public var a: Double
    public var b: Double
    public var c: Double
    public var fa: Double
    public var fb: Double
    public var fc: Double
    public var evaluations: UInt32
    public init(a: Double, b: Double, c: Double, fa: Double, fb: Double, fc: Double, evaluations: UInt32) {
        self.a = a
        self.b = b
        self.c = c
        self.fa = fa
        self.fb = fb
        self.fc = fc
        self.evaluations = evaluations
    }
    init(_ c: rm_optimsmall_bracket) {
        self.a = c.a
        self.b = c.b
        self.c = c.c
        self.fa = c.fa
        self.fb = c.fb
        self.fc = c.fc
        self.evaluations = c.evaluations
    }
}

public struct Bracket32: Sendable {
    public var a: Float
    public var b: Float
    public var c: Float
    public var fa: Float
    public var fb: Float
    public var fc: Float
    public var evaluations: UInt32
    public init(a: Float, b: Float, c: Float, fa: Float, fb: Float, fc: Float, evaluations: UInt32) {
        self.a = a
        self.b = b
        self.c = c
        self.fa = fa
        self.fb = fb
        self.fc = fc
        self.evaluations = evaluations
    }
    init(_ c: rm_optimsmall_bracket_f32) {
        self.a = c.a
        self.b = c.b
        self.c = c.c
        self.fa = c.fa
        self.fb = c.fb
        self.fc = c.fc
        self.evaluations = c.evaluations
    }
}

public struct Minimum: Sendable {
    public var value: Double
    public var iterations: UInt32
    public var evaluations: UInt32
    public var jacobians: UInt32
    public var stop: Stop
    public init(value: Double, iterations: UInt32, evaluations: UInt32, jacobians: UInt32, stop: Stop) {
        self.value = value
        self.iterations = iterations
        self.evaluations = evaluations
        self.jacobians = jacobians
        self.stop = stop
    }
    init(_ c: rm_optimsmall_minimum) {
        self.value = c.value
        self.iterations = c.iterations
        self.evaluations = c.evaluations
        self.jacobians = c.jacobians
        self.stop = Stop(code: c.stop)
    }
}

public struct Minimum32: Sendable {
    public var value: Float
    public var iterations: UInt32
    public var evaluations: UInt32
    public var jacobians: UInt32
    public var stop: Stop
    public init(value: Float, iterations: UInt32, evaluations: UInt32, jacobians: UInt32, stop: Stop) {
        self.value = value
        self.iterations = iterations
        self.evaluations = evaluations
        self.jacobians = jacobians
        self.stop = stop
    }
    init(_ c: rm_optimsmall_minimum_f32) {
        self.value = c.value
        self.iterations = c.iterations
        self.evaluations = c.evaluations
        self.jacobians = c.jacobians
        self.stop = Stop(code: c.stop)
    }
}

public struct Odr: Sendable {
    public var s: Double
    public var scale: Double
    public var dof: UInt64
    public var iterations: UInt32
    public var evaluations: UInt32
    public var stop: Stop
    public init(s: Double, scale: Double, dof: UInt64, iterations: UInt32, evaluations: UInt32, stop: Stop) {
        self.s = s
        self.scale = scale
        self.dof = dof
        self.iterations = iterations
        self.evaluations = evaluations
        self.stop = stop
    }
    init(_ c: rm_optimsmall_odr) {
        self.s = c.s
        self.scale = c.scale
        self.dof = c.dof
        self.iterations = c.iterations
        self.evaluations = c.evaluations
        self.stop = Stop(code: c.stop)
    }
}

public struct Odr32: Sendable {
    public var s: Float
    public var scale: Float
    public var dof: UInt64
    public var iterations: UInt32
    public var evaluations: UInt32
    public var stop: Stop
    public init(s: Float, scale: Float, dof: UInt64, iterations: UInt32, evaluations: UInt32, stop: Stop) {
        self.s = s
        self.scale = scale
        self.dof = dof
        self.iterations = iterations
        self.evaluations = evaluations
        self.stop = stop
    }
    init(_ c: rm_optimsmall_odr_f32) {
        self.s = c.s
        self.scale = c.scale
        self.dof = c.dof
        self.iterations = c.iterations
        self.evaluations = c.evaluations
        self.stop = Stop(code: c.stop)
    }
}

public struct DerivativeRichardsonResult: Sendable {
    public var value: Double
    public var evaluations: UInt32
    public init(value: Double, evaluations: UInt32) {
        self.value = value
        self.evaluations = evaluations
    }
}

public struct DerivativeRichardsonResult32: Sendable {
    public var value: Float
    public var evaluations: UInt32
    public init(value: Float, evaluations: UInt32) {
        self.value = value
        self.evaluations = evaluations
    }
}

public struct CurveValueUResult: Sendable {
    public var value: Double
    public var sigma: Double
    public init(value: Double, sigma: Double) {
        self.value = value
        self.sigma = sigma
    }
}

public struct CurveValueUResult32: Sendable {
    public var value: Float
    public var sigma: Float
    public init(value: Float, sigma: Float) {
        self.value = value
        self.sigma = sigma
    }
}

public struct CurveInverseUResult: Sendable {
    public var value: Double
    public var sigma: Double
    public init(value: Double, sigma: Double) {
        self.value = value
        self.sigma = sigma
    }
}

public struct CurveInverseUResult32: Sendable {
    public var value: Float
    public var sigma: Float
    public init(value: Float, sigma: Float) {
        self.value = value
        self.sigma = sigma
    }
}

public struct CurveHalfResponseUResult: Sendable {
    public var value: Double
    public var sigma: Double
    public init(value: Double, sigma: Double) {
        self.value = value
        self.sigma = sigma
    }
}

public struct CurveHalfResponseUResult32: Sendable {
    public var value: Float
    public var sigma: Float
    public init(value: Float, sigma: Float) {
        self.value = value
        self.sigma = sigma
    }
}

public struct NnlsResult: Sendable {
    public var residualNorm: Double
    public var iterations: UInt32
    public var freeCount: Int
    public init(residualNorm: Double, iterations: UInt32, freeCount: Int) {
        self.residualNorm = residualNorm
        self.iterations = iterations
        self.freeCount = freeCount
    }
}

public struct NnlsResult32: Sendable {
    public var residualNorm: Float
    public var iterations: UInt32
    public var freeCount: Int
    public init(residualNorm: Float, iterations: UInt32, freeCount: Int) {
        self.residualNorm = residualNorm
        self.iterations = iterations
        self.freeCount = freeCount
    }
}

public struct NnlsWeightedResult: Sendable {
    public var residualNorm: Double
    public var iterations: UInt32
    public var freeCount: Int
    public init(residualNorm: Double, iterations: UInt32, freeCount: Int) {
        self.residualNorm = residualNorm
        self.iterations = iterations
        self.freeCount = freeCount
    }
}

public struct NnlsWeightedResult32: Sendable {
    public var residualNorm: Float
    public var iterations: UInt32
    public var freeCount: Int
    public init(residualNorm: Float, iterations: UInt32, freeCount: Int) {
        self.residualNorm = residualNorm
        self.iterations = iterations
        self.freeCount = freeCount
    }
}

public struct BoundedLeastSquaresResult: Sendable {
    public var residualNorm: Double
    public var iterations: UInt32
    public var freeCount: Int
    public init(residualNorm: Double, iterations: UInt32, freeCount: Int) {
        self.residualNorm = residualNorm
        self.iterations = iterations
        self.freeCount = freeCount
    }
}

public struct BoundedLeastSquaresResult32: Sendable {
    public var residualNorm: Float
    public var iterations: UInt32
    public var freeCount: Int
    public init(residualNorm: Float, iterations: UInt32, freeCount: Int) {
        self.residualNorm = residualNorm
        self.iterations = iterations
        self.freeCount = freeCount
    }
}

public struct NnlsWithSumConstraintResult: Sendable {
    public var residualNorm: Double
    public var iterations: UInt32
    public var freeCount: Int
    public init(residualNorm: Double, iterations: UInt32, freeCount: Int) {
        self.residualNorm = residualNorm
        self.iterations = iterations
        self.freeCount = freeCount
    }
}

public struct NnlsWithSumConstraintResult32: Sendable {
    public var residualNorm: Float
    public var iterations: UInt32
    public var freeCount: Int
    public init(residualNorm: Float, iterations: UInt32, freeCount: Int) {
        self.residualNorm = residualNorm
        self.iterations = iterations
        self.freeCount = freeCount
    }
}
