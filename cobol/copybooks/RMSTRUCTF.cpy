      * Structs of ricemath_optimsmall.h (float versions), C layout.
       01  RM-OPTIONS-F32.
           05  RM-XTOL-ABS-F COMP-1.
           05  RM-XTOL-REL-F COMP-1.
           05  RM-FTOL-ABS-F COMP-1.
           05  RM-FTOL-REL-F COMP-1.
           05  RM-GTOL-F COMP-1.
           05  RM-MAX-ITER-F USAGE UNSIGNED-INT.
           05  RM-MAX-EVALS-F USAGE UNSIGNED-INT.
       01  RM-SCALAR-F32.
           05  RM-SCALAR-X-F COMP-1.
           05  RM-SCALAR-VALUE-F COMP-1.
           05  RM-SCALAR-LO-F COMP-1.
           05  RM-SCALAR-HI-F COMP-1.
           05  RM-SCALAR-ITER-F USAGE UNSIGNED-INT.
           05  RM-SCALAR-EVALS-F USAGE UNSIGNED-INT.
           05  RM-SCALAR-STOP-F USAGE SIGNED-INT.
       01  RM-BRACKET-F32.
           05  RM-BRACKET-A-F COMP-1.
           05  RM-BRACKET-B-F COMP-1.
           05  RM-BRACKET-C-F COMP-1.
           05  RM-BRACKET-FA-F COMP-1.
           05  RM-BRACKET-FB-F COMP-1.
           05  RM-BRACKET-FC-F COMP-1.
           05  RM-BRACKET-EVALS-F USAGE UNSIGNED-INT.
       01  RM-MINIMUM-F32.
           05  RM-MIN-VALUE-F COMP-1.
           05  RM-MIN-ITER-F USAGE UNSIGNED-INT.
           05  RM-MIN-EVALS-F USAGE UNSIGNED-INT.
           05  RM-MIN-JACOBIANS-F USAGE UNSIGNED-INT.
           05  RM-MIN-STOP-F USAGE SIGNED-INT.
