*> Callbacks for the BFGS tests: the quadratic of tests/bfgs.rs (A_ii = 10 + i, A_ij = 1 / (1 + |i - j|),
*> b_i = (-1)^i (i + 1) / 3, with i from 0). QUADG writes the n slopes to O(1) to O(n) and the value
*> to O(n + 1). QUADV writes the value to O(1). The adapter in shim/rmcobol_shim.c calls them.
IDENTIFICATION DIVISION.
PROGRAM-ID. QUADG.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 I           PIC S9(4) COMP-5.
01 J           PIC S9(4) COMP-5.
01 AX          COMP-2.
01 AIJ         COMP-2.
01 BI          COMP-2.
01 D           PIC S9(4) COMP-5.
01 RESULT      COMP-2.
LINKAGE SECTION.
01 XG.
   05 X COMP-2 OCCURS 32.
01 N USAGE UNSIGNED-LONG.
01 OG.
   05 O COMP-2 OCCURS 33.
01 OL USAGE UNSIGNED-LONG.
01 CTX USAGE POINTER.
PROCEDURE DIVISION USING XG BY VALUE N BY REFERENCE OG BY VALUE OL BY VALUE CTX.
    MOVE 0 TO RESULT
    PERFORM VARYING I FROM 1 BY 1 UNTIL I > N
        MOVE 0 TO AX
        PERFORM VARYING J FROM 1 BY 1 UNTIL J > N
            IF I = J
                COMPUTE AIJ = 10.0 + (I - 1)
            ELSE
                COMPUTE D = FUNCTION ABS(I - J)
                COMPUTE AIJ = 1.0 / (1.0 + D)
            END-IF
            COMPUTE AX = AX + AIJ * X(J)
        END-PERFORM
        IF FUNCTION MOD(I - 1, 2) = 0
            COMPUTE BI = I / 3.0
        ELSE
            COMPUTE BI = -I / 3.0
        END-IF
        COMPUTE O(I) = AX - BI
        COMPUTE RESULT = RESULT + X(I) * (0.5 * AX - BI)
    END-PERFORM
    COMPUTE O(N + 1) = RESULT
    GOBACK.
END PROGRAM QUADG.

IDENTIFICATION DIVISION.
PROGRAM-ID. QUADV.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 I           PIC S9(4) COMP-5.
01 J           PIC S9(4) COMP-5.
01 AX          COMP-2.
01 AIJ         COMP-2.
01 BI          COMP-2.
01 D           PIC S9(4) COMP-5.
01 RESULT      COMP-2.
LINKAGE SECTION.
01 XG.
   05 X COMP-2 OCCURS 32.
01 N USAGE UNSIGNED-LONG.
01 OG.
   05 O COMP-2 OCCURS 1.
01 OL USAGE UNSIGNED-LONG.
01 CTX USAGE POINTER.
PROCEDURE DIVISION USING XG BY VALUE N BY REFERENCE OG BY VALUE OL BY VALUE CTX.
    MOVE 0 TO RESULT
    PERFORM VARYING I FROM 1 BY 1 UNTIL I > N
        MOVE 0 TO AX
        PERFORM VARYING J FROM 1 BY 1 UNTIL J > N
            IF I = J
                COMPUTE AIJ = 10.0 + (I - 1)
            ELSE
                COMPUTE D = FUNCTION ABS(I - J)
                COMPUTE AIJ = 1.0 / (1.0 + D)
            END-IF
            COMPUTE AX = AX + AIJ * X(J)
        END-PERFORM
        IF FUNCTION MOD(I - 1, 2) = 0
            COMPUTE BI = I / 3.0
        ELSE
            COMPUTE BI = -I / 3.0
        END-IF
        COMPUTE RESULT = RESULT + X(I) * (0.5 * AX - BI)
    END-PERFORM
    MOVE RESULT TO O(1)
    GOBACK.
END PROGRAM QUADV.
