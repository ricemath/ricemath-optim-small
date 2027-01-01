// DO NOT EDIT: written by tools/gen_kotlin.py from the Java package.

package com.ricemath.optimsmall.kotlin

import com.ricemath.optimsmall.OptimSmall

/**
 * Returns the number of work values that a fit with errors in both axes needs.
 *
 * @param n the number of points
 * @param p the number of parameters
 * @param m the number of x values of a point
 * @param q the number of model values of a point
 * @return the length
 */
fun odrWorkLen(
    n: Int,
    p: Int,
    m: Int,
    q: Int,
): Long =
    OptimSmall.odrWorkLen(n, p, m, q)

/**
 * Fits a model to points with errors in x and in y (orthogonal distance regression).
 *
 * @param model the model
 * @param deriv the derivatives of the model
 * @param n the number of points
 * @param m the number of x values of a point
 * @param q the number of model values of a point
 * @param x the x values, n rows of m
 * @param y the y values, n rows of q
 * @param sigmaX the errors of x, as many as x
 * @param sigmaY the errors of y, as many as y
 * @param beta the start parameters; they hold the fitted parameters after the call
 * @param options the options
 * @return the result
 */
fun odrFit(
    model: (DoubleArray, DoubleArray, DoubleArray) -> Unit,
    deriv: (DoubleArray, DoubleArray, DoubleArray, DoubleArray) -> Unit,
    n: Int,
    m: Int,
    q: Int,
    x: DoubleArray,
    y: DoubleArray,
    sigmaX: DoubleArray,
    sigmaY: DoubleArray,
    beta: DoubleArray,
    options: Options = OptimSmall.optionsDefault(),
): OdrResult =
    OptimSmall.odrFit(OptimSmall.FnOdr { a0, a1, a2 -> model(a0, a1, a2) }, OptimSmall.FnOdrDeriv { a0, a1, a2, a3 -> deriv(a0, a1, a2, a3) }, n, m, q, x, y, sigmaX, sigmaY, beta, options)

/**
 * Fits a model to points with errors in x and in y (f32 form). The model works on doubles.
 *
 * @param model the model
 * @param deriv the derivatives of the model
 * @param n the number of points
 * @param m the number of x values of a point
 * @param q the number of model values of a point
 * @param x the x values, n rows of m
 * @param y the y values, n rows of q
 * @param sigmaX the errors of x
 * @param sigmaY the errors of y
 * @param beta the start parameters; they hold the fitted parameters after the call
 * @param options the options
 * @return the result
 */
@JvmName("odrFitF32")
fun odrFit(
    model: (DoubleArray, DoubleArray, DoubleArray) -> Unit,
    deriv: (DoubleArray, DoubleArray, DoubleArray, DoubleArray) -> Unit,
    n: Int,
    m: Int,
    q: Int,
    x: FloatArray,
    y: FloatArray,
    sigmaX: FloatArray,
    sigmaY: FloatArray,
    beta: FloatArray,
    options: Options = OptimSmall.optionsDefaultF32(),
): OdrResult =
    OptimSmall.odrFit(OptimSmall.FnOdr { a0, a1, a2 -> model(a0, a1, a2) }, OptimSmall.FnOdrDeriv { a0, a1, a2, a3 -> deriv(a0, a1, a2, a3) }, n, m, q, x, y, sigmaX, sigmaY, beta, options)

/**
 * Fits a model with errors in x and in y; the derivatives come from finite differences.
 *
 * @param model the model
 * @param n the number of points
 * @param m the number of x values of a point
 * @param q the number of model values of a point
 * @param x the x values, n rows of m
 * @param y the y values, n rows of q
 * @param sigmaX the errors of x
 * @param sigmaY the errors of y
 * @param beta the start parameters; they hold the fitted parameters after the call
 * @param options the options
 * @return the result
 */
fun odrFitFd(
    model: (DoubleArray, DoubleArray, DoubleArray) -> Unit,
    n: Int,
    m: Int,
    q: Int,
    x: DoubleArray,
    y: DoubleArray,
    sigmaX: DoubleArray,
    sigmaY: DoubleArray,
    beta: DoubleArray,
    options: Options = OptimSmall.optionsDefault(),
): OdrResult =
    OptimSmall.odrFitFd(OptimSmall.FnOdr { a0, a1, a2 -> model(a0, a1, a2) }, n, m, q, x, y, sigmaX, sigmaY, beta, options)

/**
 * Fits a model with errors in x and in y; the derivatives come from finite differences (f32 form).
 *
 * @param model the model
 * @param n the number of points
 * @param m the number of x values of a point
 * @param q the number of model values of a point
 * @param x the x values, n rows of m
 * @param y the y values, n rows of q
 * @param sigmaX the errors of x
 * @param sigmaY the errors of y
 * @param beta the start parameters; they hold the fitted parameters after the call
 * @param options the options
 * @return the result
 */
@JvmName("odrFitFdF32")
fun odrFitFd(
    model: (DoubleArray, DoubleArray, DoubleArray) -> Unit,
    n: Int,
    m: Int,
    q: Int,
    x: FloatArray,
    y: FloatArray,
    sigmaX: FloatArray,
    sigmaY: FloatArray,
    beta: FloatArray,
    options: Options = OptimSmall.optionsDefaultF32(),
): OdrResult =
    OptimSmall.odrFitFd(OptimSmall.FnOdr { a0, a1, a2 -> model(a0, a1, a2) }, n, m, q, x, y, sigmaX, sigmaY, beta, options)

/**
 * Fits a model with errors in x and in y with a covariance matrix of the errors of each point.
 *
 * @param model the model
 * @param deriv the derivatives of the model
 * @param n the number of points
 * @param m the number of x values of a point
 * @param q the number of model values of a point
 * @param x the x values, n rows of m
 * @param y the y values, n rows of q
 * @param errCov the covariance of the errors, one block for each point
 * @param beta the start parameters; they hold the fitted parameters after the call
 * @param options the options
 * @return the result
 */
fun odrFitCov(
    model: (DoubleArray, DoubleArray, DoubleArray) -> Unit,
    deriv: (DoubleArray, DoubleArray, DoubleArray, DoubleArray) -> Unit,
    n: Int,
    m: Int,
    q: Int,
    x: DoubleArray,
    y: DoubleArray,
    errCov: DoubleArray,
    beta: DoubleArray,
    options: Options = OptimSmall.optionsDefault(),
): OdrResult =
    OptimSmall.odrFitCov(OptimSmall.FnOdr { a0, a1, a2 -> model(a0, a1, a2) }, OptimSmall.FnOdrDeriv { a0, a1, a2, a3 -> deriv(a0, a1, a2, a3) }, n, m, q, x, y, errCov, beta, options)

/**
 * Fits a model with errors in x and in y with a covariance matrix of the errors (f32 form).
 *
 * @param model the model
 * @param deriv the derivatives of the model
 * @param n the number of points
 * @param m the number of x values of a point
 * @param q the number of model values of a point
 * @param x the x values, n rows of m
 * @param y the y values, n rows of q
 * @param errCov the covariance of the errors, one block for each point
 * @param beta the start parameters; they hold the fitted parameters after the call
 * @param options the options
 * @return the result
 */
@JvmName("odrFitCovF32")
fun odrFitCov(
    model: (DoubleArray, DoubleArray, DoubleArray) -> Unit,
    deriv: (DoubleArray, DoubleArray, DoubleArray, DoubleArray) -> Unit,
    n: Int,
    m: Int,
    q: Int,
    x: FloatArray,
    y: FloatArray,
    errCov: FloatArray,
    beta: FloatArray,
    options: Options = OptimSmall.optionsDefaultF32(),
): OdrResult =
    OptimSmall.odrFitCov(OptimSmall.FnOdr { a0, a1, a2 -> model(a0, a1, a2) }, OptimSmall.FnOdrDeriv { a0, a1, a2, a3 -> deriv(a0, a1, a2, a3) }, n, m, q, x, y, errCov, beta, options)

/**
 * Fits an implicit model (the model is zero on the curve) with errors in x and in y.
 *
 * @param model the model
 * @param deriv the derivatives of the model
 * @param n the number of points
 * @param m the number of x values of a point
 * @param q the number of model values of a point
 * @param x the x values, n rows of m
 * @param y the y values, n rows of q
 * @param sigmaX the errors of x
 * @param sigmaY the errors of y
 * @param beta the start parameters; they hold the fitted parameters after the call
 * @param options the options
 * @return the result
 */
fun odrFitImplicit(
    model: (DoubleArray, DoubleArray, DoubleArray) -> Unit,
    deriv: (DoubleArray, DoubleArray, DoubleArray, DoubleArray) -> Unit,
    n: Int,
    m: Int,
    q: Int,
    x: DoubleArray,
    y: DoubleArray,
    sigmaX: DoubleArray,
    sigmaY: DoubleArray,
    beta: DoubleArray,
    options: Options = OptimSmall.optionsDefault(),
): OdrResult =
    OptimSmall.odrFitImplicit(OptimSmall.FnOdr { a0, a1, a2 -> model(a0, a1, a2) }, OptimSmall.FnOdrDeriv { a0, a1, a2, a3 -> deriv(a0, a1, a2, a3) }, n, m, q, x, y, sigmaX, sigmaY, beta, options)

/**
 * Fits an implicit model with errors in x and in y (f32 form).
 *
 * @param model the model
 * @param deriv the derivatives of the model
 * @param n the number of points
 * @param m the number of x values of a point
 * @param q the number of model values of a point
 * @param x the x values, n rows of m
 * @param y the y values, n rows of q
 * @param sigmaX the errors of x
 * @param sigmaY the errors of y
 * @param beta the start parameters; they hold the fitted parameters after the call
 * @param options the options
 * @return the result
 */
@JvmName("odrFitImplicitF32")
fun odrFitImplicit(
    model: (DoubleArray, DoubleArray, DoubleArray) -> Unit,
    deriv: (DoubleArray, DoubleArray, DoubleArray, DoubleArray) -> Unit,
    n: Int,
    m: Int,
    q: Int,
    x: FloatArray,
    y: FloatArray,
    sigmaX: FloatArray,
    sigmaY: FloatArray,
    beta: FloatArray,
    options: Options = OptimSmall.optionsDefaultF32(),
): OdrResult =
    OptimSmall.odrFitImplicit(OptimSmall.FnOdr { a0, a1, a2 -> model(a0, a1, a2) }, OptimSmall.FnOdrDeriv { a0, a1, a2, a3 -> deriv(a0, a1, a2, a3) }, n, m, q, x, y, sigmaX, sigmaY, beta, options)

/**
 * Fits a model with errors in x and in y, with fixed parameters and bounds.
 *
 * @param model the model
 * @param deriv the derivatives of the model
 * @param n the number of points
 * @param m the number of x values of a point
 * @param q the number of model values of a point
 * @param x the x values, n rows of m
 * @param y the y values, n rows of q
 * @param sigmaX the errors of x
 * @param sigmaY the errors of y
 * @param fixed one flag for each parameter: true keeps the start value
 * @param lower the lower bounds of the parameters
 * @param upper the upper bounds of the parameters
 * @param beta the start parameters; they hold the fitted parameters after the call
 * @param options the options
 * @return the result
 */
fun odrFixed(
    model: (DoubleArray, DoubleArray, DoubleArray) -> Unit,
    deriv: (DoubleArray, DoubleArray, DoubleArray, DoubleArray) -> Unit,
    n: Int,
    m: Int,
    q: Int,
    x: DoubleArray,
    y: DoubleArray,
    sigmaX: DoubleArray,
    sigmaY: DoubleArray,
    fixed: BooleanArray,
    lower: DoubleArray,
    upper: DoubleArray,
    beta: DoubleArray,
    options: Options = OptimSmall.optionsDefault(),
): OdrResult =
    OptimSmall.odrFixed(OptimSmall.FnOdr { a0, a1, a2 -> model(a0, a1, a2) }, OptimSmall.FnOdrDeriv { a0, a1, a2, a3 -> deriv(a0, a1, a2, a3) }, n, m, q, x, y, sigmaX, sigmaY, fixed, lower, upper, beta, options)

/**
 * Fits a model with errors in x and in y, with fixed parameters and bounds (f32 form).
 *
 * @param model the model
 * @param deriv the derivatives of the model
 * @param n the number of points
 * @param m the number of x values of a point
 * @param q the number of model values of a point
 * @param x the x values, n rows of m
 * @param y the y values, n rows of q
 * @param sigmaX the errors of x
 * @param sigmaY the errors of y
 * @param fixed one flag for each parameter: true keeps the start value
 * @param lower the lower bounds of the parameters
 * @param upper the upper bounds of the parameters
 * @param beta the start parameters; they hold the fitted parameters after the call
 * @param options the options
 * @return the result
 */
@JvmName("odrFixedF32")
fun odrFixed(
    model: (DoubleArray, DoubleArray, DoubleArray) -> Unit,
    deriv: (DoubleArray, DoubleArray, DoubleArray, DoubleArray) -> Unit,
    n: Int,
    m: Int,
    q: Int,
    x: FloatArray,
    y: FloatArray,
    sigmaX: FloatArray,
    sigmaY: FloatArray,
    fixed: BooleanArray,
    lower: FloatArray,
    upper: FloatArray,
    beta: FloatArray,
    options: Options = OptimSmall.optionsDefaultF32(),
): OdrResult =
    OptimSmall.odrFixed(OptimSmall.FnOdr { a0, a1, a2 -> model(a0, a1, a2) }, OptimSmall.FnOdrDeriv { a0, a1, a2, a3 -> deriv(a0, a1, a2, a3) }, n, m, q, x, y, sigmaX, sigmaY, fixed, lower, upper, beta, options)

/**
 * Fits a fixed model (a line, a polynomial, a exp(b x), a x^b or the circle) with errors in x and in y.
 *
 * @param model the model number: `ODR_LINE`, `ODR_POLYNOMIAL`, `ODR_EXPONENTIAL`, `ODR_POWER` or `ODR_CIRCLE`
 * @param n the number of points
 * @param x the x values
 * @param y the y values
 * @param sigmaX the errors of x
 * @param sigmaY the errors of y
 * @param beta the start parameters; they hold the fitted parameters after the call
 * @param options the options
 * @return the result
 */
fun odrFitModel(
    model: Int,
    n: Int,
    x: DoubleArray,
    y: DoubleArray,
    sigmaX: DoubleArray,
    sigmaY: DoubleArray,
    beta: DoubleArray,
    options: Options = OptimSmall.optionsDefault(),
): OdrResult =
    OptimSmall.odrFitModel(model, n, x, y, sigmaX, sigmaY, beta, options)

/**
 * Fits a fixed model with errors in x and in y (f32 form).
 *
 * @param model the model number
 * @param n the number of points
 * @param x the x values
 * @param y the y values
 * @param sigmaX the errors of x
 * @param sigmaY the errors of y
 * @param beta the start parameters; they hold the fitted parameters after the call
 * @param options the options
 * @return the result
 */
@JvmName("odrFitModelF32")
fun odrFitModel(
    model: Int,
    n: Int,
    x: FloatArray,
    y: FloatArray,
    sigmaX: FloatArray,
    sigmaY: FloatArray,
    beta: FloatArray,
    options: Options = OptimSmall.optionsDefaultF32(),
): OdrResult =
    OptimSmall.odrFitModel(model, n, x, y, sigmaX, sigmaY, beta, options)

/**
 * Gives the number of scalars needed by BFGS.
 *
 * @param n number of variables, interpreted as an unsigned C size
 * @return workspace length, or unsigned SIZE_MAX (-1L) on overflow
 */
fun bfgsWorkLen(
    n: Long,
): Long =
    OptimSmall.bfgsWorkLen(n)

/**
 * Gives the number of scalars needed by BFGS with finite differences.
 *
 * @param n number of variables, interpreted as an unsigned C size
 * @return workspace length, or unsigned SIZE_MAX (-1L) on overflow
 */
fun bfgsFdWorkLen(
    n: Long,
): Long =
    OptimSmall.bfgsFdWorkLen(n)

/**
 * Returns the number of workspace values that `curveFit(int, double[], double[], double[], double[], Options)` needs.
 *
 * @param curve the curve code, `LOGISTIC4`, `LOGISTIC5` or `MICHAELIS_MENTEN`
 * @param m the number of readings
 * @return the length, or 0 when the curve code is unknown
 */
fun curveWorkLen(
    curve: Int,
    m: Int,
): Long =
    OptimSmall.curveWorkLen(curve, m)

/**
 * Returns the value of a calibration curve.
 *
 * @param curve the curve code
 * @param p the parameters of the curve
 * @param x the concentration, above zero
 * @return the response
 */
fun curveValue(
    curve: Int,
    p: DoubleArray,
    x: Double,
): Double =
    OptimSmall.curveValue(curve, p, x)

/**
 * Returns the value of a calibration curve (f32 form).
 *
 * @param curve the curve code
 * @param p the parameters of the curve
 * @param x the concentration, above zero
 * @return the response
 */
@JvmName("curveValueF32")
fun curveValue(
    curve: Int,
    p: FloatArray,
    x: Float,
): Float =
    OptimSmall.curveValue(curve, p, x)

/**
 * Returns the value of a calibration curve and its derivatives with respect to the parameters.
 *
 * @param curve the curve code
 * @param p the parameters of the curve
 * @param x the concentration, above zero
 * @return the value and the derivatives
 */
fun curveGradient(
    curve: Int,
    p: DoubleArray,
    x: Double,
): CurveGradient =
    OptimSmall.curveGradient(curve, p, x)

/**
 * Returns the value of a calibration curve and its derivatives (f32 form).
 *
 * @param curve the curve code
 * @param p the parameters of the curve
 * @param x the concentration, above zero
 * @return the value and the derivatives
 */
@JvmName("curveGradientF32")
fun curveGradient(
    curve: Int,
    p: FloatArray,
    x: Float,
): CurveGradient =
    OptimSmall.curveGradient(curve, p, x)

/**
 * Returns start parameters for a fit of a calibration curve to readings.
 *
 * @param curve the curve code
 * @param x the concentrations
 * @param y the responses
 * @return the start parameters
 */
fun curveStart(
    curve: Int,
    x: DoubleArray,
    y: DoubleArray,
): DoubleArray =
    OptimSmall.curveStart(curve, x, y)

/**
 * Returns start parameters for a fit of a calibration curve to readings (f32 form).
 *
 * @param curve the curve code
 * @param x the concentrations
 * @param y the responses
 * @return the start parameters
 */
@JvmName("curveStartF32")
fun curveStart(
    curve: Int,
    x: FloatArray,
    y: FloatArray,
): FloatArray =
    OptimSmall.curveStart(curve, x, y)

/**
 * Fits a calibration curve to readings by weighted least squares.
 *
 * @param curve the curve code
 * @param x the concentrations
 * @param y the responses
 * @param weights the weights, one for each reading, 1 / s squared
 * @param p the start parameters; they hold the fitted parameters after the call
 * @param options the options
 * @return the result
 */
fun curveFit(
    curve: Int,
    x: DoubleArray,
    y: DoubleArray,
    weights: DoubleArray,
    p: DoubleArray,
    options: Options = OptimSmall.optionsDefault(),
): Minimum =
    OptimSmall.curveFit(curve, x, y, weights, p, options)

/**
 * Fits a calibration curve to readings by weighted least squares (f32 form).
 *
 * @param curve the curve code
 * @param x the concentrations
 * @param y the responses
 * @param weights the weights, one for each reading, 1 / s squared
 * @param p the start parameters; they hold the fitted parameters after the call
 * @param options the options
 * @return the result
 */
@JvmName("curveFitF32")
fun curveFit(
    curve: Int,
    x: FloatArray,
    y: FloatArray,
    weights: FloatArray,
    p: FloatArray,
    options: Options = OptimSmall.optionsDefaultF32(),
): Minimum =
    OptimSmall.curveFit(curve, x, y, weights, p, options)

/**
 * Returns the covariance matrix of the parameters of a fitted calibration curve.
 *
 * @param curve the curve code
 * @param x the concentrations of the fit
 * @param weights the weights of the fit
 * @param p the fitted parameters
 * @param cost the value of the fit, half the weighted sum of squares
 * @return the covariance matrix, row by row
 */
fun curveCovariance(
    curve: Int,
    x: DoubleArray,
    weights: DoubleArray,
    p: DoubleArray,
    cost: Double,
): DoubleArray =
    OptimSmall.curveCovariance(curve, x, weights, p, cost)

/**
 * Returns the covariance matrix of the parameters of a fitted calibration curve (f32 form).
 *
 * @param curve the curve code
 * @param x the concentrations of the fit
 * @param weights the weights of the fit
 * @param p the fitted parameters
 * @param cost the value of the fit, half the weighted sum of squares
 * @return the covariance matrix, row by row
 */
@JvmName("curveCovarianceF32")
fun curveCovariance(
    curve: Int,
    x: FloatArray,
    weights: FloatArray,
    p: FloatArray,
    cost: Float,
): FloatArray =
    OptimSmall.curveCovariance(curve, x, weights, p, cost)

/**
 * Returns the value of a calibration curve with its standard uncertainty.
 *
 * @param curve the curve code
 * @param p the fitted parameters
 * @param cov the covariance matrix of the parameters, row by row
 * @param x the concentration
 * @return the value and its standard uncertainty
 */
fun curveValueU(
    curve: Int,
    p: DoubleArray,
    cov: DoubleArray,
    x: Double,
): Estimate =
    OptimSmall.curveValueU(curve, p, cov, x)

/**
 * Returns the value of a calibration curve with its standard uncertainty (f32 form).
 *
 * @param curve the curve code
 * @param p the fitted parameters
 * @param cov the covariance matrix of the parameters, row by row
 * @param x the concentration
 * @return the value and its standard uncertainty
 */
@JvmName("curveValueUF32")
fun curveValueU(
    curve: Int,
    p: FloatArray,
    cov: FloatArray,
    x: Float,
): Estimate =
    OptimSmall.curveValueU(curve, p, cov, x)

/**
 * Returns the concentration that gives a response.
 *
 * @param curve the curve code
 * @param p the parameters of the curve
 * @param y the response, inside the two plateaus
 * @return the concentration
 */
fun curveInverse(
    curve: Int,
    p: DoubleArray,
    y: Double,
): Double =
    OptimSmall.curveInverse(curve, p, y)

/**
 * Returns the concentration that gives a response (f32 form).
 *
 * @param curve the curve code
 * @param p the parameters of the curve
 * @param y the response, inside the two plateaus
 * @return the concentration
 */
@JvmName("curveInverseF32")
fun curveInverse(
    curve: Int,
    p: FloatArray,
    y: Float,
): Float =
    OptimSmall.curveInverse(curve, p, y)

/**
 * Returns the concentration that gives a response, with its standard uncertainty.
 *
 * @param curve the curve code
 * @param p the fitted parameters
 * @param cov the covariance matrix of the parameters, row by row
 * @param y the response
 * @param sigmaY the standard uncertainty of the response
 * @return the concentration and its standard uncertainty
 */
fun curveInverseU(
    curve: Int,
    p: DoubleArray,
    cov: DoubleArray,
    y: Double,
    sigmaY: Double,
): Estimate =
    OptimSmall.curveInverseU(curve, p, cov, y, sigmaY)

/**
 * Returns the concentration that gives a response, with its standard uncertainty (f32 form).
 *
 * @param curve the curve code
 * @param p the fitted parameters
 * @param cov the covariance matrix of the parameters, row by row
 * @param y the response
 * @param sigmaY the standard uncertainty of the response
 * @return the concentration and its standard uncertainty
 */
@JvmName("curveInverseUF32")
fun curveInverseU(
    curve: Int,
    p: FloatArray,
    cov: FloatArray,
    y: Float,
    sigmaY: Float,
): Estimate =
    OptimSmall.curveInverseU(curve, p, cov, y, sigmaY)

/**
 * Returns the concentration at half of the response.
 *
 * @param curve the curve code
 * @param p the parameters of the curve
 * @return the concentration at half response
 */
fun curveHalfResponse(
    curve: Int,
    p: DoubleArray,
): Double =
    OptimSmall.curveHalfResponse(curve, p)

/**
 * Returns the concentration at half of the response (f32 form).
 *
 * @param curve the curve code
 * @param p the parameters of the curve
 * @return the concentration at half response
 */
@JvmName("curveHalfResponseF32")
fun curveHalfResponse(
    curve: Int,
    p: FloatArray,
): Float =
    OptimSmall.curveHalfResponse(curve, p)

/**
 * Returns the concentration at half of the response, with its standard uncertainty.
 *
 * @param curve the curve code
 * @param p the fitted parameters
 * @param cov the covariance matrix of the parameters, row by row
 * @return the concentration and its standard uncertainty
 */
fun curveHalfResponseU(
    curve: Int,
    p: DoubleArray,
    cov: DoubleArray,
): Estimate =
    OptimSmall.curveHalfResponseU(curve, p, cov)

/**
 * Returns the concentration at half of the response, with its standard uncertainty (f32 form).
 *
 * @param curve the curve code
 * @param p the fitted parameters
 * @param cov the covariance matrix of the parameters, row by row
 * @return the concentration and its standard uncertainty
 */
@JvmName("curveHalfResponseUF32")
fun curveHalfResponseU(
    curve: Int,
    p: FloatArray,
    cov: FloatArray,
): Estimate =
    OptimSmall.curveHalfResponseU(curve, p, cov)

/**
 * Returns the version of the C library.
 *
 * @return the version text
 */
fun version(): String =
    OptimSmall.version()

/**
 * Returns the default options of the f64 form.
 *
 * @return the options
 */
fun optionsDefault(): Options =
    OptimSmall.optionsDefault()

/**
 * Returns the default options of the f32 form.
 *
 * @return the options
 */
fun optionsDefaultF32(): Options =
    OptimSmall.optionsDefaultF32()

/**
 * Minimizes a function on an interval by golden-section search.
 *
 * @param f the function
 * @param a one end of the interval
 * @param b the other end of the interval
 * @param options the options
 * @return the result
 */
fun golden(
    f: (Double) -> Double,
    a: Double,
    b: Double,
    options: Options = OptimSmall.optionsDefault(),
): Scalar =
    OptimSmall.golden(OptimSmall.Fn1 { a0 -> f(a0) }, a, b, options)

/**
 * Minimizes a function on an interval by golden-section search (f32 form).
 *
 * @param f the function
 * @param a one end of the interval
 * @param b the other end of the interval
 * @param options the options
 * @return the result
 */
@JvmName("goldenF32")
fun golden(
    f: (Float) -> Float,
    a: Float,
    b: Float,
    options: Options = OptimSmall.optionsDefaultF32(),
): Scalar =
    OptimSmall.golden(OptimSmall.Fn1F32 { a0 -> f(a0) }, a, b, options)

/**
 * Minimizes a function on an interval by the method of Brent.
 *
 * @param f the function
 * @param a one end of the interval
 * @param b the other end of the interval
 * @param options the options
 * @return the result
 */
fun brentMin(
    f: (Double) -> Double,
    a: Double,
    b: Double,
    options: Options = OptimSmall.optionsDefault(),
): Scalar =
    OptimSmall.brentMin(OptimSmall.Fn1 { a0 -> f(a0) }, a, b, options)

/**
 * Minimizes a function on an interval by the method of Brent (f32 form).
 *
 * @param f the function
 * @param a one end of the interval
 * @param b the other end of the interval
 * @param options the options
 * @return the result
 */
@JvmName("brentMinF32")
fun brentMin(
    f: (Float) -> Float,
    a: Float,
    b: Float,
    options: Options = OptimSmall.optionsDefaultF32(),
): Scalar =
    OptimSmall.brentMin(OptimSmall.Fn1F32 { a0 -> f(a0) }, a, b, options)

/**
 * Finds a downhill bracket that holds a minimum.
 *
 * @param f the function
 * @param a the first start point
 * @param b the second start point
 * @param options the options
 * @return the bracket
 */
fun bracketMin(
    f: (Double) -> Double,
    a: Double,
    b: Double,
    options: Options = OptimSmall.optionsDefault(),
): Bracket =
    OptimSmall.bracketMin(OptimSmall.Fn1 { a0 -> f(a0) }, a, b, options)

/**
 * Finds a downhill bracket that holds a minimum (f32 form).
 *
 * @param f the function
 * @param a the first start point
 * @param b the second start point
 * @param options the options
 * @return the bracket
 */
@JvmName("bracketMinF32")
fun bracketMin(
    f: (Float) -> Float,
    a: Float,
    b: Float,
    options: Options = OptimSmall.optionsDefaultF32(),
): Bracket =
    OptimSmall.bracketMin(OptimSmall.Fn1F32 { a0 -> f(a0) }, a, b, options)

/**
 * Returns the covariance of the free unknowns of a non-negative fit; an unknown at 0 gives zeros.
 *
 * @param a the matrix, m by n, row by row
 * @param m the number of rows
 * @param n the number of unknowns, 1 to 64
 * @param x the unknowns of the fit
 * @param residualNorm the residual norm of the fit
 * @return the covariance, n by n, row by row
 */
fun nnlsCovariance(
    a: DoubleArray,
    m: Int,
    n: Int,
    x: DoubleArray,
    residualNorm: Double,
): DoubleArray =
    OptimSmall.nnlsCovariance(a, m, n, x, residualNorm)

/**
 * Returns the covariance of the free unknowns of a non-negative fit (f32 form).
 *
 * @param a the matrix, m by n, row by row
 * @param m the number of rows
 * @param n the number of unknowns, 1 to 64
 * @param x the unknowns of the fit
 * @param residualNorm the residual norm of the fit
 * @return the covariance, n by n, row by row
 */
@JvmName("nnlsCovarianceF32")
fun nnlsCovariance(
    a: FloatArray,
    m: Int,
    n: Int,
    x: FloatArray,
    residualNorm: Float,
): FloatArray =
    OptimSmall.nnlsCovariance(a, m, n, x, residualNorm)

/**
 * Solves least squares with every unknown at least 0.
 *
 * @param a the matrix, m by n, row by row
 * @param m the number of rows
 * @param n the number of unknowns, 1 to 64
 * @param b the m measured values
 * @return the unknowns and the residual norm
 */
fun nnls(
    a: DoubleArray,
    m: Int,
    n: Int,
    b: DoubleArray,
): NnlsResult =
    OptimSmall.nnls(a, m, n, b)

/**
 * Solves least squares with every unknown at least 0. (f32 form)
 *
 * @param a the matrix, m by n, row by row
 * @param m the number of rows
 * @param n the number of unknowns, 1 to 64
 * @param b the m measured values
 * @return the unknowns and the residual norm
 */
@JvmName("nnlsF32")
fun nnls(
    a: FloatArray,
    m: Int,
    n: Int,
    b: FloatArray,
): NnlsResultF32 =
    OptimSmall.nnls(a, m, n, b)

/**
 * Solves non-negative least squares with the error sigma of each row.
 *
 * @param a the matrix, m by n, row by row
 * @param m the number of rows
 * @param n the number of unknowns, 1 to 64
 * @param b the m measured values
 * @param sigma the sigma values, one per row
 * @return the unknowns and the residual norm
 */
fun nnlsWeighted(
    a: DoubleArray,
    m: Int,
    n: Int,
    b: DoubleArray,
    sigma: DoubleArray,
): NnlsResult =
    OptimSmall.nnlsWeighted(a, m, n, b, sigma)

/**
 * Solves non-negative least squares with the error sigma of each row. (f32 form)
 *
 * @param a the matrix, m by n, row by row
 * @param m the number of rows
 * @param n the number of unknowns, 1 to 64
 * @param b the m measured values
 * @param sigma the sigma values, one per row
 * @return the unknowns and the residual norm
 */
@JvmName("nnlsWeightedF32")
fun nnlsWeighted(
    a: FloatArray,
    m: Int,
    n: Int,
    b: FloatArray,
    sigma: FloatArray,
): NnlsResultF32 =
    OptimSmall.nnlsWeighted(a, m, n, b, sigma)

/**
 * Solves least squares with a lower and an upper bound on each unknown.
 *
 * @param a the matrix, m by n, row by row
 * @param m the number of rows
 * @param n the number of unknowns, 1 to 64
 * @param b the m measured values
 * @param lower the lower values, one per unknown
 * @param upper the upper values, one per unknown
 * @return the unknowns and the residual norm
 */
fun boundedLeastSquares(
    a: DoubleArray,
    m: Int,
    n: Int,
    b: DoubleArray,
    lower: DoubleArray,
    upper: DoubleArray,
): NnlsResult =
    OptimSmall.boundedLeastSquares(a, m, n, b, lower, upper)

/**
 * Solves least squares with a lower and an upper bound on each unknown. (f32 form)
 *
 * @param a the matrix, m by n, row by row
 * @param m the number of rows
 * @param n the number of unknowns, 1 to 64
 * @param b the m measured values
 * @param lower the lower values, one per unknown
 * @param upper the upper values, one per unknown
 * @return the unknowns and the residual norm
 */
@JvmName("boundedLeastSquaresF32")
fun boundedLeastSquares(
    a: FloatArray,
    m: Int,
    n: Int,
    b: FloatArray,
    lower: FloatArray,
    upper: FloatArray,
): NnlsResultF32 =
    OptimSmall.boundedLeastSquares(a, m, n, b, lower, upper)

/**
 * Solves non-negative least squares with the sum of the unknowns held at total.
 *
 * @param a the matrix, m by n, row by row
 * @param m the number of rows
 * @param n the number of unknowns, 1 to 64
 * @param b the m measured values
 * @param total the wanted sum of the unknowns
 * @return the unknowns and the residual norm
 */
fun nnlsWithSumConstraint(
    a: DoubleArray,
    m: Int,
    n: Int,
    b: DoubleArray,
    total: Double,
): NnlsResult =
    OptimSmall.nnlsWithSumConstraint(a, m, n, b, total)

/**
 * Solves non-negative least squares with the sum of the unknowns held at total. (f32 form)
 *
 * @param a the matrix, m by n, row by row
 * @param m the number of rows
 * @param n the number of unknowns, 1 to 64
 * @param b the m measured values
 * @param total the wanted sum of the unknowns
 * @return the unknowns and the residual norm
 */
@JvmName("nnlsWithSumConstraintF32")
fun nnlsWithSumConstraint(
    a: FloatArray,
    m: Int,
    n: Int,
    b: FloatArray,
    total: Float,
): NnlsResultF32 =
    OptimSmall.nnlsWithSumConstraint(a, m, n, b, total)

/**
 * Replaces the lower triangle of a symmetric matrix with its Cholesky factor.
 *
 * @param a the matrix, row by row, n by n; it is changed in place
 * @param n the size of the matrix
 */
fun choleskyFactor(
    a: DoubleArray,
    n: Int,
) =
    OptimSmall.choleskyFactor(a, n)

/**
 * Replaces the lower triangle of a symmetric matrix with its Cholesky factor (f32 form).
 *
 * @param a the matrix, row by row, n by n; it is changed in place
 * @param n the size of the matrix
 */
@JvmName("choleskyFactorF32")
fun choleskyFactor(
    a: FloatArray,
    n: Int,
) =
    OptimSmall.choleskyFactor(a, n)

/**
 * Solves a system with a Cholesky factor. The answer replaces b.
 *
 * @param l the Cholesky factor, n by n
 * @param n the size of the matrix
 * @param b the right side; it is changed in place
 */
fun choleskySolve(
    l: DoubleArray,
    n: Int,
    b: DoubleArray,
) =
    OptimSmall.choleskySolve(l, n, b)

/**
 * Solves a system with a Cholesky factor (f32 form). The answer replaces b.
 *
 * @param l the Cholesky factor, n by n
 * @param n the size of the matrix
 * @param b the right side; it is changed in place
 */
@JvmName("choleskySolveF32")
fun choleskySolve(
    l: FloatArray,
    n: Int,
    b: FloatArray,
) =
    OptimSmall.choleskySolve(l, n, b)

/**
 * Returns the logarithm of the determinant from a Cholesky factor.
 *
 * @param l the Cholesky factor, n by n
 * @param n the size of the matrix
 * @return the log determinant of the matrix
 */
fun choleskyLogdet(
    l: DoubleArray,
    n: Int,
): Double =
    OptimSmall.choleskyLogdet(l, n)

/**
 * Returns the logarithm of the determinant from a Cholesky factor (f32 form).
 *
 * @param l the Cholesky factor, n by n
 * @param n the size of the matrix
 * @return the log determinant of the matrix
 */
@JvmName("choleskyLogdetF32")
fun choleskyLogdet(
    l: FloatArray,
    n: Int,
): Float =
    OptimSmall.choleskyLogdet(l, n)

/**
 * Returns the inverse of a matrix from its Cholesky factor.
 *
 * @param l the Cholesky factor, n by n
 * @param n the size of the matrix
 * @return the inverse, row by row
 */
fun choleskyInverse(
    l: DoubleArray,
    n: Int,
): DoubleArray =
    OptimSmall.choleskyInverse(l, n)

/**
 * Returns the inverse of a matrix from its Cholesky factor (f32 form).
 *
 * @param l the Cholesky factor, n by n
 * @param n the size of the matrix
 * @return the inverse, row by row
 */
@JvmName("choleskyInverseF32")
fun choleskyInverse(
    l: FloatArray,
    n: Int,
): FloatArray =
    OptimSmall.choleskyInverse(l, n)

/**
 * Updates a Cholesky factor for the matrix plus v times v transposed.
 *
 * @param l the Cholesky factor, n by n; it is changed in place
 * @param n the size of the matrix
 * @param v the vector; the library uses it as work space and changes it
 */
fun choleskyRank1Update(
    l: DoubleArray,
    n: Int,
    v: DoubleArray,
) =
    OptimSmall.choleskyRank1Update(l, n, v)

/**
 * Updates a Cholesky factor for the matrix plus v times v transposed (f32 form).
 *
 * @param l the Cholesky factor, n by n; it is changed in place
 * @param n the size of the matrix
 * @param v the vector; the library uses it as work space and changes it
 */
@JvmName("choleskyRank1UpdateF32")
fun choleskyRank1Update(
    l: FloatArray,
    n: Int,
    v: FloatArray,
) =
    OptimSmall.choleskyRank1Update(l, n, v)

/**
 * Returns the covariance of the fitted parameters, scaled by the cost.
 *
 * @param jac the Jacobian, m by n, row by row
 * @param m the number of residuals
 * @param n the number of parameters
 * @param cost the cost at the solution
 * @return the covariance, n by n, row by row
 */
fun covariance(
    jac: DoubleArray,
    m: Int,
    n: Int,
    cost: Double,
): DoubleArray =
    OptimSmall.covariance(jac, m, n, cost)

/**
 * Returns the covariance of the fitted parameters, scaled by the cost (f32 form).
 *
 * @param jac the Jacobian, m by n, row by row
 * @param m the number of residuals
 * @param n the number of parameters
 * @param cost the cost at the solution
 * @return the covariance, n by n, row by row
 */
@JvmName("covarianceF32")
fun covariance(
    jac: FloatArray,
    m: Int,
    n: Int,
    cost: Float,
): FloatArray =
    OptimSmall.covariance(jac, m, n, cost)

/**
 * Returns the covariance of the fitted parameters when the residual deviation is known.
 *
 * @param jac the Jacobian, m by n, row by row
 * @param m the number of residuals
 * @param n the number of parameters
 * @return the covariance, n by n, row by row
 */
fun covarianceUnscaled(
    jac: DoubleArray,
    m: Int,
    n: Int,
): DoubleArray =
    OptimSmall.covarianceUnscaled(jac, m, n)

/**
 * Returns the covariance of the fitted parameters when the residual deviation is known (f32 form).
 *
 * @param jac the Jacobian, m by n, row by row
 * @param m the number of residuals
 * @param n the number of parameters
 * @return the covariance, n by n, row by row
 */
@JvmName("covarianceUnscaledF32")
fun covarianceUnscaled(
    jac: FloatArray,
    m: Int,
    n: Int,
): FloatArray =
    OptimSmall.covarianceUnscaled(jac, m, n)

/**
 * Returns the standard errors from a covariance matrix.
 *
 * @param cov the covariance, n by n
 * @param n the number of parameters
 * @return the n standard errors
 */
fun standardErrors(
    cov: DoubleArray,
    n: Int,
): DoubleArray =
    OptimSmall.standardErrors(cov, n)

/**
 * Returns the standard errors from a covariance matrix (f32 form).
 *
 * @param cov the covariance, n by n
 * @param n the number of parameters
 * @return the n standard errors
 */
@JvmName("standardErrorsF32")
fun standardErrors(
    cov: FloatArray,
    n: Int,
): FloatArray =
    OptimSmall.standardErrors(cov, n)

/**
 * Returns the correlation matrix from a covariance matrix.
 *
 * @param cov the covariance, n by n
 * @param n the number of parameters
 * @return the correlation, n by n, row by row
 */
fun correlation(
    cov: DoubleArray,
    n: Int,
): DoubleArray =
    OptimSmall.correlation(cov, n)

/**
 * Returns the correlation matrix from a covariance matrix (f32 form).
 *
 * @param cov the covariance, n by n
 * @param n the number of parameters
 * @return the correlation, n by n, row by row
 */
@JvmName("correlationF32")
fun correlation(
    cov: FloatArray,
    n: Int,
): FloatArray =
    OptimSmall.correlation(cov, n)

/**
 * Estimates the gradient by finite differences.
 *
 * @param f the function
 * @param x the point; the library may change it and restores it
 * @return the gradient and the number of evaluations
 */
fun gradientFd(
    f: (DoubleArray) -> Double,
    x: DoubleArray,
): Evaluated =
    OptimSmall.gradientFd(OptimSmall.FnN { a0 -> f(a0) }, x)

/**
 * Estimates the gradient by finite differences (f32 form).
 *
 * @param f the function
 * @param x the point; the library may change it and restores it
 * @return the gradient and the number of evaluations
 */
@JvmName("gradientFdF32")
fun gradientFd(
    f: (FloatArray) -> Float,
    x: FloatArray,
): Evaluated =
    OptimSmall.gradientFd(OptimSmall.FnNF32 { a0 -> f(a0) }, x)

/**
 * Estimates the gradient by Richardson extrapolation.
 *
 * @param f the function
 * @param x the point; the library may change it and restores it
 * @return the gradient and the number of evaluations
 */
fun gradientRichardson(
    f: (DoubleArray) -> Double,
    x: DoubleArray,
): Evaluated =
    OptimSmall.gradientRichardson(OptimSmall.FnN { a0 -> f(a0) }, x)

/**
 * Estimates the gradient by Richardson extrapolation (f32 form).
 *
 * @param f the function
 * @param x the point; the library may change it and restores it
 * @return the gradient and the number of evaluations
 */
@JvmName("gradientRichardsonF32")
fun gradientRichardson(
    f: (FloatArray) -> Float,
    x: FloatArray,
): Evaluated =
    OptimSmall.gradientRichardson(OptimSmall.FnNF32 { a0 -> f(a0) }, x)

/**
 * Estimates the derivative of a function of one number by Richardson extrapolation.
 *
 * @param f the function
 * @param x the point
 * @return the derivative and the number of evaluations
 */
fun derivativeRichardson(
    f: (Double) -> Double,
    x: Double,
): Derivative =
    OptimSmall.derivativeRichardson(OptimSmall.Fn1 { a0 -> f(a0) }, x)

/**
 * Estimates the derivative of a function of one number by Richardson extrapolation (f32 form).
 *
 * @param f the function
 * @param x the point
 * @return the derivative and the number of evaluations
 */
@JvmName("derivativeRichardsonF32")
fun derivativeRichardson(
    f: (Float) -> Float,
    x: Float,
): Derivative =
    OptimSmall.derivativeRichardson(OptimSmall.Fn1F32 { a0 -> f(a0) }, x)

/**
 * Estimates the Hessian by finite differences.
 *
 * @param f the function
 * @param x the point; the library may change it and restores it
 * @return the Hessian, n by n, row by row, and the number of evaluations
 */
fun hessianFd(
    f: (DoubleArray) -> Double,
    x: DoubleArray,
): Evaluated =
    OptimSmall.hessianFd(OptimSmall.FnN { a0 -> f(a0) }, x)

/**
 * Estimates the Hessian by finite differences (f32 form).
 *
 * @param f the function
 * @param x the point; the library may change it and restores it
 * @return the Hessian, n by n, row by row, and the number of evaluations
 */
@JvmName("hessianFdF32")
fun hessianFd(
    f: (FloatArray) -> Float,
    x: FloatArray,
): Evaluated =
    OptimSmall.hessianFd(OptimSmall.FnNF32 { a0 -> f(a0) }, x)

/**
 * Estimates the Jacobian of a vector function by finite differences.
 *
 * @param f the function; it fills m residuals
 * @param x the point; the library may change it and restores it
 * @param r0 the residuals at x, m entries
 * @return the Jacobian, m by n, row by row, and the number of evaluations
 */
fun jacobianFd(
    f: (DoubleArray, DoubleArray) -> Unit,
    x: DoubleArray,
    r0: DoubleArray,
): Evaluated =
    OptimSmall.jacobianFd(OptimSmall.FnVec { a0, a1 -> f(a0, a1) }, x, r0)

/**
 * Estimates the Jacobian of a vector function by finite differences (f32 form).
 *
 * @param f the function; it fills m residuals
 * @param x the point; the library may change it and restores it
 * @param r0 the residuals at x, m entries
 * @return the Jacobian, m by n, row by row, and the number of evaluations
 */
@JvmName("jacobianFdF32")
fun jacobianFd(
    f: (FloatArray, FloatArray) -> Unit,
    x: FloatArray,
    r0: FloatArray,
): Evaluated =
    OptimSmall.jacobianFd(OptimSmall.FnVecF32 { a0, a1 -> f(a0, a1) }, x, r0)

/**
 * Minimizes a smooth function with the BFGS method; the function gives the gradient.
 *
 * @param f the function: it fills the gradient and returns the value
 * @param x the start point; it holds the best point after the call
 * @param options the options; set gtol, the default is 0
 * @return the result
 */
fun bfgs(
    f: (DoubleArray, DoubleArray) -> Double,
    x: DoubleArray,
    options: Options = OptimSmall.optionsDefault(),
): Minimum =
    OptimSmall.bfgs(OptimSmall.FnGrad { a0, a1 -> f(a0, a1) }, x, options)

/**
 * Minimizes a smooth function with the BFGS method (f32 form).
 *
 * @param f the function: it fills the gradient and returns the value
 * @param x the start point; it holds the best point after the call
 * @param options the options; set gtol, the default is 0
 * @return the result
 */
@JvmName("bfgsF32")
fun bfgs(
    f: (FloatArray, FloatArray) -> Float,
    x: FloatArray,
    options: Options = OptimSmall.optionsDefaultF32(),
): Minimum =
    OptimSmall.bfgs(OptimSmall.FnGradF32 { a0, a1 -> f(a0, a1) }, x, options)

/**
 * Minimizes a smooth function with the BFGS method and a gradient by differences.
 *
 * @param f the function
 * @param x the start point; it holds the best point after the call
 * @param options the options; set gtol, the default is 0
 * @return the result
 */
fun bfgsFd(
    f: (DoubleArray) -> Double,
    x: DoubleArray,
    options: Options = OptimSmall.optionsDefault(),
): Minimum =
    OptimSmall.bfgsFd(OptimSmall.FnN { a0 -> f(a0) }, x, options)

/**
 * Minimizes a smooth function with the BFGS method and a gradient by differences (f32 form).
 *
 * @param f the function
 * @param x the start point; it holds the best point after the call
 * @param options the options; set gtol, the default is 0
 * @return the result
 */
@JvmName("bfgsFdF32")
fun bfgsFd(
    f: (FloatArray) -> Float,
    x: FloatArray,
    options: Options = OptimSmall.optionsDefaultF32(),
): Minimum =
    OptimSmall.bfgsFd(OptimSmall.FnNF32 { a0 -> f(a0) }, x, options)

/**
 * Minimizes a smooth function with the limited-memory BFGS method.
 *
 * @param f the function: it fills the gradient and returns the value
 * @param x the start point; it holds the best point after the call
 * @param history the number of stored pairs
 * @param options the options; set gtol, the default is 0
 * @return the result
 */
fun lbfgs(
    f: (DoubleArray, DoubleArray) -> Double,
    x: DoubleArray,
    history: Int,
    options: Options = OptimSmall.optionsDefault(),
): Minimum =
    OptimSmall.lbfgs(OptimSmall.FnGrad { a0, a1 -> f(a0, a1) }, x, history, options)

/**
 * Minimizes a smooth function with the limited-memory BFGS method (f32 form).
 *
 * @param f the function: it fills the gradient and returns the value
 * @param x the start point; it holds the best point after the call
 * @param history the number of stored pairs
 * @param options the options; set gtol, the default is 0
 * @return the result
 */
@JvmName("lbfgsF32")
fun lbfgs(
    f: (FloatArray, FloatArray) -> Float,
    x: FloatArray,
    history: Int,
    options: Options = OptimSmall.optionsDefaultF32(),
): Minimum =
    OptimSmall.lbfgs(OptimSmall.FnGradF32 { a0, a1 -> f(a0, a1) }, x, history, options)

/**
 * Minimizes a function with the simplex method of Nelder and Mead.
 *
 * @param f the function
 * @param x the start point; it holds the best point after the call
 * @param options the options
 * @return the result
 */
fun nelderMead(
    f: (DoubleArray) -> Double,
    x: DoubleArray,
    options: Options = OptimSmall.optionsDefault(),
): Minimum =
    OptimSmall.nelderMead(OptimSmall.FnN { a0 -> f(a0) }, x, options)

/**
 * Minimizes a function with the simplex method of Nelder and Mead (f32 form).
 *
 * @param f the function
 * @param x the start point; it holds the best point after the call
 * @param options the options
 * @return the result
 */
@JvmName("nelderMeadF32")
fun nelderMead(
    f: (FloatArray) -> Float,
    x: FloatArray,
    options: Options = OptimSmall.optionsDefaultF32(),
): Minimum =
    OptimSmall.nelderMead(OptimSmall.FnNF32 { a0 -> f(a0) }, x, options)

/**
 * Minimizes a function with the simplex method of Nelder and Mead, inside bounds.
 *
 * @param f the function
 * @param x the start point; it holds the best point after the call
 * @param lower the lower bound of each entry
 * @param upper the upper bound of each entry
 * @param options the options
 * @return the result
 */
fun nelderMeadBounded(
    f: (DoubleArray) -> Double,
    x: DoubleArray,
    lower: DoubleArray,
    upper: DoubleArray,
    options: Options = OptimSmall.optionsDefault(),
): Minimum =
    OptimSmall.nelderMeadBounded(OptimSmall.FnN { a0 -> f(a0) }, x, lower, upper, options)

/**
 * Minimizes a function with the simplex method of Nelder and Mead, inside bounds (f32 form).
 *
 * @param f the function
 * @param x the start point; it holds the best point after the call
 * @param lower the lower bound of each entry
 * @param upper the upper bound of each entry
 * @param options the options
 * @return the result
 */
@JvmName("nelderMeadBoundedF32")
fun nelderMeadBounded(
    f: (FloatArray) -> Float,
    x: FloatArray,
    lower: FloatArray,
    upper: FloatArray,
    options: Options = OptimSmall.optionsDefaultF32(),
): Minimum =
    OptimSmall.nelderMeadBounded(OptimSmall.FnNF32 { a0 -> f(a0) }, x, lower, upper, options)

/**
 * Minimizes a function with the direction-set method of Powell.
 *
 * @param f the function
 * @param x the start point; it holds the best point after the call
 * @param options the options
 * @return the result
 */
fun powell(
    f: (DoubleArray) -> Double,
    x: DoubleArray,
    options: Options = OptimSmall.optionsDefault(),
): Minimum =
    OptimSmall.powell(OptimSmall.FnN { a0 -> f(a0) }, x, options)

/**
 * Minimizes a function with the direction-set method of Powell (f32 form).
 *
 * @param f the function
 * @param x the start point; it holds the best point after the call
 * @param options the options
 * @return the result
 */
@JvmName("powellF32")
fun powell(
    f: (FloatArray) -> Float,
    x: FloatArray,
    options: Options = OptimSmall.optionsDefaultF32(),
): Minimum =
    OptimSmall.powell(OptimSmall.FnNF32 { a0 -> f(a0) }, x, options)

/**
 * Minimizes a function with the direction-set method of Powell, inside bounds.
 *
 * @param f the function
 * @param x the start point; it holds the best point after the call
 * @param lower the lower bound of each entry
 * @param upper the upper bound of each entry
 * @param options the options
 * @return the result
 */
fun powellBounded(
    f: (DoubleArray) -> Double,
    x: DoubleArray,
    lower: DoubleArray,
    upper: DoubleArray,
    options: Options = OptimSmall.optionsDefault(),
): Minimum =
    OptimSmall.powellBounded(OptimSmall.FnN { a0 -> f(a0) }, x, lower, upper, options)

/**
 * Minimizes a function with the direction-set method of Powell, inside bounds (f32 form).
 *
 * @param f the function
 * @param x the start point; it holds the best point after the call
 * @param lower the lower bound of each entry
 * @param upper the upper bound of each entry
 * @param options the options
 * @return the result
 */
@JvmName("powellBoundedF32")
fun powellBounded(
    f: (FloatArray) -> Float,
    x: FloatArray,
    lower: FloatArray,
    upper: FloatArray,
    options: Options = OptimSmall.optionsDefaultF32(),
): Minimum =
    OptimSmall.powellBounded(OptimSmall.FnNF32 { a0 -> f(a0) }, x, lower, upper, options)

/**
 * Fits a curve by least squares with the method of Levenberg and Marquardt.
 *
 * @param residual the function that fills the m residuals
 * @param jacobian the function that fills the m by n Jacobian, row by row
 * @param x the start point; it holds the best point after the call
 * @param m the number of residuals
 * @param options the options
 * @return the result
 */
fun levenbergMarquardt(
    residual: (DoubleArray, DoubleArray) -> Unit,
    jacobian: (DoubleArray, DoubleArray) -> Unit,
    x: DoubleArray,
    m: Int,
    options: Options = OptimSmall.optionsDefault(),
): Minimum =
    OptimSmall.levenbergMarquardt(OptimSmall.FnVec { a0, a1 -> residual(a0, a1) }, OptimSmall.FnVec { a0, a1 -> jacobian(a0, a1) }, x, m, options)

/**
 * Fits a curve by least squares with the method of Levenberg and Marquardt (f32 form).
 *
 * @param residual the function that fills the m residuals
 * @param jacobian the function that fills the m by n Jacobian, row by row
 * @param x the start point; it holds the best point after the call
 * @param m the number of residuals
 * @param options the options
 * @return the result
 */
@JvmName("levenbergMarquardtF32")
fun levenbergMarquardt(
    residual: (FloatArray, FloatArray) -> Unit,
    jacobian: (FloatArray, FloatArray) -> Unit,
    x: FloatArray,
    m: Int,
    options: Options = OptimSmall.optionsDefaultF32(),
): Minimum =
    OptimSmall.levenbergMarquardt(OptimSmall.FnVecF32 { a0, a1 -> residual(a0, a1) }, OptimSmall.FnVecF32 { a0, a1 -> jacobian(a0, a1) }, x, m, options)

/**
 * Fits a curve by least squares; the library estimates the Jacobian.
 *
 * @param residual the function that fills the m residuals
 * @param x the start point; it holds the best point after the call
 * @param m the number of residuals
 * @param options the options
 * @return the result
 */
fun levenbergMarquardtFd(
    residual: (DoubleArray, DoubleArray) -> Unit,
    x: DoubleArray,
    m: Int,
    options: Options = OptimSmall.optionsDefault(),
): Minimum =
    OptimSmall.levenbergMarquardtFd(OptimSmall.FnVec { a0, a1 -> residual(a0, a1) }, x, m, options)

/**
 * Fits a curve by least squares; the library estimates the Jacobian (f32 form).
 *
 * @param residual the function that fills the m residuals
 * @param x the start point; it holds the best point after the call
 * @param m the number of residuals
 * @param options the options
 * @return the result
 */
@JvmName("levenbergMarquardtFdF32")
fun levenbergMarquardtFd(
    residual: (FloatArray, FloatArray) -> Unit,
    x: FloatArray,
    m: Int,
    options: Options = OptimSmall.optionsDefaultF32(),
): Minimum =
    OptimSmall.levenbergMarquardtFd(OptimSmall.FnVecF32 { a0, a1 -> residual(a0, a1) }, x, m, options)

/**
 * Fits a curve by weighted least squares.
 *
 * @param residual the function that fills the m residuals
 * @param jacobian the function that fills the m by n Jacobian, row by row
 * @param weights the m weights
 * @param x the start point; it holds the best point after the call
 * @param m the number of residuals
 * @param options the options
 * @return the result
 */
fun levenbergMarquardtWeighted(
    residual: (DoubleArray, DoubleArray) -> Unit,
    jacobian: (DoubleArray, DoubleArray) -> Unit,
    weights: DoubleArray,
    x: DoubleArray,
    m: Int,
    options: Options = OptimSmall.optionsDefault(),
): Minimum =
    OptimSmall.levenbergMarquardtWeighted(OptimSmall.FnVec { a0, a1 -> residual(a0, a1) }, OptimSmall.FnVec { a0, a1 -> jacobian(a0, a1) }, weights, x, m, options)

/**
 * Fits a curve by weighted least squares (f32 form).
 *
 * @param residual the function that fills the m residuals
 * @param jacobian the function that fills the m by n Jacobian, row by row
 * @param weights the m weights
 * @param x the start point; it holds the best point after the call
 * @param m the number of residuals
 * @param options the options
 * @return the result
 */
@JvmName("levenbergMarquardtWeightedF32")
fun levenbergMarquardtWeighted(
    residual: (FloatArray, FloatArray) -> Unit,
    jacobian: (FloatArray, FloatArray) -> Unit,
    weights: FloatArray,
    x: FloatArray,
    m: Int,
    options: Options = OptimSmall.optionsDefaultF32(),
): Minimum =
    OptimSmall.levenbergMarquardtWeighted(OptimSmall.FnVecF32 { a0, a1 -> residual(a0, a1) }, OptimSmall.FnVecF32 { a0, a1 -> jacobian(a0, a1) }, weights, x, m, options)

/**
 * Fits a curve by robust least squares.
 *
 * @param residual the function that fills the m residuals
 * @param jacobian the function that fills the m by n Jacobian, row by row
 * @param loss the loss: 0 linear, 1 soft L1, 2 Huber, 3 Cauchy
 * @param fScale the scale of the residuals for the loss
 * @param x the start point; it holds the best point after the call
 * @param m the number of residuals
 * @param options the options
 * @return the result
 */
fun levenbergMarquardtRobust(
    residual: (DoubleArray, DoubleArray) -> Unit,
    jacobian: (DoubleArray, DoubleArray) -> Unit,
    loss: Int,
    fScale: Double,
    x: DoubleArray,
    m: Int,
    options: Options = OptimSmall.optionsDefault(),
): Minimum =
    OptimSmall.levenbergMarquardtRobust(OptimSmall.FnVec { a0, a1 -> residual(a0, a1) }, OptimSmall.FnVec { a0, a1 -> jacobian(a0, a1) }, loss, fScale, x, m, options)

/**
 * Fits a curve by robust least squares (f32 form).
 *
 * @param residual the function that fills the m residuals
 * @param jacobian the function that fills the m by n Jacobian, row by row
 * @param loss the loss: 0 linear, 1 soft L1, 2 Huber, 3 Cauchy
 * @param fScale the scale of the residuals for the loss
 * @param x the start point; it holds the best point after the call
 * @param m the number of residuals
 * @param options the options
 * @return the result
 */
@JvmName("levenbergMarquardtRobustF32")
fun levenbergMarquardtRobust(
    residual: (FloatArray, FloatArray) -> Unit,
    jacobian: (FloatArray, FloatArray) -> Unit,
    loss: Int,
    fScale: Float,
    x: FloatArray,
    m: Int,
    options: Options = OptimSmall.optionsDefaultF32(),
): Minimum =
    OptimSmall.levenbergMarquardtRobust(OptimSmall.FnVecF32 { a0, a1 -> residual(a0, a1) }, OptimSmall.FnVecF32 { a0, a1 -> jacobian(a0, a1) }, loss, fScale, x, m, options)
