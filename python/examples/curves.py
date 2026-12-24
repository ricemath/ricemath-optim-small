"""Calibration curves: the response of a four parameter logistic curve, read back as a concentration."""

import pyrmathoptimsmall as optim

p = [0.05, 1.3, 0.9, 3.2]
response = optim.curve_value(optim.Curve.LOGISTIC4, p, 1.5)
print(f"curve_value: {response:.6f}")
print(f"curve_inverse: {optim.curve_inverse(optim.Curve.LOGISTIC4, p, response):.6f}")
print(f"curve_half_response: {optim.curve_half_response(optim.Curve.LOGISTIC4, p):.6f}")
try:
    optim.curve_value(9, p, 1.5)
except optim.InvalidInputError:
    print("curve_value with curve 9: InvalidInputError")
