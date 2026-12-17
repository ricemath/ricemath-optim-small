      * Structs of ricemath_optimsmall.h (double versions), C layout.
       01  RM-OPTIONS.
           05  RM-XTOL-ABS        COMP-2.
           05  RM-XTOL-REL        COMP-2.
           05  RM-FTOL-ABS        COMP-2.
           05  RM-FTOL-REL        COMP-2.
           05  RM-GTOL            COMP-2.
           05  RM-MAX-ITER        USAGE UNSIGNED-INT.
           05  RM-MAX-EVALS       USAGE UNSIGNED-INT.
       01  RM-SCALAR.
           05  RM-SCALAR-X        COMP-2.
           05  RM-SCALAR-VALUE    COMP-2.
           05  RM-SCALAR-LO       COMP-2.
           05  RM-SCALAR-HI       COMP-2.
           05  RM-SCALAR-ITER     USAGE UNSIGNED-INT.
           05  RM-SCALAR-EVALS    USAGE UNSIGNED-INT.
           05  RM-SCALAR-STOP     USAGE SIGNED-INT.
           05  FILLER             PIC X(4).
       01  RM-BRACKET.
           05  RM-BRACKET-A       COMP-2.
           05  RM-BRACKET-B       COMP-2.
           05  RM-BRACKET-C       COMP-2.
           05  RM-BRACKET-FA      COMP-2.
           05  RM-BRACKET-FB      COMP-2.
           05  RM-BRACKET-FC      COMP-2.
           05  RM-BRACKET-EVALS   USAGE UNSIGNED-INT.
           05  FILLER             PIC X(4).
       01  RM-MINIMUM.
           05  RM-MIN-VALUE       COMP-2.
           05  RM-MIN-ITER        USAGE UNSIGNED-INT.
           05  RM-MIN-EVALS       USAGE UNSIGNED-INT.
           05  RM-MIN-JACOBIANS   USAGE UNSIGNED-INT.
           05  RM-MIN-STOP        USAGE SIGNED-INT.
       01  RM-ERROR-DETAIL.
           05  RM-DETAIL-CODE     USAGE SIGNED-INT.
           05  RM-DETAIL-SET      USAGE UNSIGNED-INT.
           05  RM-DETAIL-EXPECT   USAGE UNSIGNED-LONG.
           05  RM-DETAIL-FOUND-N  USAGE UNSIGNED-LONG.
           05  RM-DETAIL-INDEX-N  USAGE UNSIGNED-LONG.
           05  RM-DETAIL-EXPECT-V COMP-2.
           05  RM-DETAIL-FOUND-V  COMP-2.
           05  RM-DETAIL-FIELD    PIC X(32).
           05  RM-DETAIL-REASON   PIC X(128).
