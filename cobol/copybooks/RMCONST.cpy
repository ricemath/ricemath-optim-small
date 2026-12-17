      * Status codes, detail bits and stop reasons of ricemath_optimsmall.h.
       01  RM-STATUS-CODES.
           05  RM-OK                       PIC S9(9) COMP-5 VALUE 0.
           05  RM-INVALID-INPUT            PIC S9(9) COMP-5 VALUE 1.
           05  RM-NON-FINITE-VALUE         PIC S9(9) COMP-5 VALUE 2.
           05  RM-ITERATION-LIMIT          PIC S9(9) COMP-5 VALUE 3.
           05  RM-NOT-POSITIVE-DEFINITE    PIC S9(9) COMP-5 VALUE 4.
           05  RM-NULL-POINTER             PIC S9(9) COMP-5 VALUE 5.
           05  RM-PANIC                    PIC S9(9) COMP-5 VALUE 6.
           05  RM-UNKNOWN-ERROR            PIC S9(9) COMP-5 VALUE 7.
       01  RM-DETAIL-BITS.
           05  RM-DETAIL-EXPECTED          PIC S9(9) COMP-5 VALUE 1.
           05  RM-DETAIL-FOUND             PIC S9(9) COMP-5 VALUE 2.
           05  RM-DETAIL-INDEX             PIC S9(9) COMP-5 VALUE 4.
           05  RM-DETAIL-EXPECTED-VALUE    PIC S9(9) COMP-5 VALUE 8.
           05  RM-DETAIL-FOUND-VALUE       PIC S9(9) COMP-5 VALUE 16.
       01  RM-STOP-REASONS.
           05  RM-STOP-TOLERANCE           PIC S9(9) COMP-5 VALUE 0.
           05  RM-STOP-GRADIENT            PIC S9(9) COMP-5 VALUE 1.
           05  RM-STOP-SMALL-STEP          PIC S9(9) COMP-5 VALUE 2.
           05  RM-STOP-NO-PROGRESS         PIC S9(9) COMP-5 VALUE 3.
           05  RM-STOP-UNKNOWN             PIC S9(9) COMP-5 VALUE 4.
