// DO NOT EDIT: written by tools/gen_kotlin.py from the Java package.

package com.ricemath.optimsmall.kotlin

import com.ricemath.optimsmall.OptimSmall

/** The exception that a call throws when the library rejects an input. */
typealias OptimSmallException = com.ricemath.optimsmall.OptimSmallException

/** The kind of an error of the library. */
typealias ErrorKind = com.ricemath.optimsmall.ErrorKind

/** Why a search stopped. */
typealias StopReason = OptimSmall.StopReason

/** The result type `Options` of the Java package. */
typealias Options = OptimSmall.Options

/** The result type `NnlsResult` of the Java package. */
typealias NnlsResult = OptimSmall.NnlsResult

/** The result type `NnlsResultF32` of the Java package. */
typealias NnlsResultF32 = OptimSmall.NnlsResultF32

/** The result type `Scalar` of the Java package. */
typealias Scalar = OptimSmall.Scalar

/** The result type `Bracket` of the Java package. */
typealias Bracket = OptimSmall.Bracket

/** The result type `Minimum` of the Java package. */
typealias Minimum = OptimSmall.Minimum

/** The result type `Evaluated` of the Java package. */
typealias Evaluated = OptimSmall.Evaluated

/** The result type `Derivative` of the Java package. */
typealias Derivative = OptimSmall.Derivative

/** The result type `OdrResult` of the Java package. */
typealias OdrResult = OptimSmall.OdrResult

/** The result type `CurveGradient` of the Java package. */
typealias CurveGradient = OptimSmall.CurveGradient

/** The result type `Estimate` of the Java package. */
typealias Estimate = OptimSmall.Estimate

/** The model number of a straight line, beta = [a, b]. */
const val ODR_LINE: Int = 0

/** The model number of a polynomial of degree 0 to 5; beta holds the coefficients, lowest first. */
const val ODR_POLYNOMIAL: Int = 1

/** The model number of a exp(b x), beta = [a, b]. */
const val ODR_EXPONENTIAL: Int = 2

/** The model number of a x^b, beta = [a, b]. */
const val ODR_POWER: Int = 3

/** The model number of the circle, beta = [cx, cy, r]. */
const val ODR_CIRCLE: Int = 4

/** The curve code of the four-parameter logistic, p = [a, b, ln c, d]. */
const val LOGISTIC4: Int = 0

/** The curve code of the five-parameter logistic, p = [a, b, ln c, d, g]. */
const val LOGISTIC5: Int = 1

/** The curve code of the Michaelis-Menten curve, p = [vmax, ln km]. */
const val MICHAELIS_MENTEN: Int = 2

/**
 * Make the options of a search.
 * Each argument that you leave out has the default of the library.
 */
fun options(
    xtolAbs: Double = OptimSmall.optionsDefault().xtolAbs,
    xtolRel: Double = OptimSmall.optionsDefault().xtolRel,
    ftolAbs: Double = OptimSmall.optionsDefault().ftolAbs,
    ftolRel: Double = OptimSmall.optionsDefault().ftolRel,
    gtol: Double = OptimSmall.optionsDefault().gtol,
    maxIter: Int = OptimSmall.optionsDefault().maxIter,
    maxEvals: Int = OptimSmall.optionsDefault().maxEvals,
): Options =
    OptimSmall.Options(xtolAbs, xtolRel, ftolAbs, ftolRel, gtol, maxIter, maxEvals)

/**
 * Make the options of a search (f32 defaults).
 * Each argument that you leave out has the default of the library.
 */
fun optionsF32(
    xtolAbs: Double = OptimSmall.optionsDefaultF32().xtolAbs,
    xtolRel: Double = OptimSmall.optionsDefaultF32().xtolRel,
    ftolAbs: Double = OptimSmall.optionsDefaultF32().ftolAbs,
    ftolRel: Double = OptimSmall.optionsDefaultF32().ftolRel,
    gtol: Double = OptimSmall.optionsDefaultF32().gtol,
    maxIter: Int = OptimSmall.optionsDefaultF32().maxIter,
    maxEvals: Int = OptimSmall.optionsDefaultF32().maxEvals,
): Options =
    OptimSmall.Options(xtolAbs, xtolRel, ftolAbs, ftolRel, gtol, maxIter, maxEvals)
