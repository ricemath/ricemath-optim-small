# Method: golden

## golden

Derivation: write the interval length as D and place its interior points at
lo + g D and lo + (1-g) D, with 0 < g < 1/2. If the left part survives,
its length is (1-g) D and the old left point must become its right point.
Thus g D = (1-g)^2 D, or g^2 - 3g + 1 = 0. The root in (0,1/2) is
(3-sqrt(5))/2; the other root is outside that range. Reflection gives the
same identity for the other branch. The rounded code constant is
0.3819660112501051. The retained length is (1-g) D and only one new
function value is needed. For a unimodal function, comparing the two values
excludes a part that cannot contain a better minimum. Continuity alone does
not justify this elimination for a multimodal function.

Definition of safeguards: finite distinct endpoints are sorted; options are
validated. Evaluate both interior points; error if both raw values are
nonfinite, otherwise map nonfinite values to positive infinity. Choose x1
on a value tie. If f1 <= f2 keep [lo,x2], otherwise keep [x1,hi]. Stop at
hi-lo <= 2(xtol_abs + xtol_rel |xb|), before checking iteration/evaluation
limits. Return NoProgress if the newly computed left point is >= the retained
right point, or the new right point is <= the retained left point. Limits
return IterationLimit with the best interior point and value. Endpoints are
approached from inside, not evaluated. x and absolute x tolerance have input
units; f has objective units; g and relative tolerance are dimensionless.
Kiefer (1953) is an unread historical see-also, not the basis of this proof.
