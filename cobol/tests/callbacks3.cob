*> Callbacks for the BFGS tests: the quadratic of tests/bfgs.rs (A_ii = 10 + i, A_ij = 1 / (1 + |i - j|),
*> b_i = (-1)^i (i + 1) / 3, with i from 0). QUADG writes the slope to G and gives the value.
*> QUADV gives the value only. Each one is a COBOL program that the C library calls through a PROCEDURE-POINTER.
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
LINKAGE SECTION.
01 XG.
   05 X COMP-2 OCCURS 32.
01 N USAGE UNSIGNED-LONG.
01 GG.
   05 G COMP-2 OCCURS 32.
01 CTX USAGE POINTER.
01 RESULT COMP-2.
PROCEDURE DIVISION USING XG BY VALUE N BY REFERENCE GG BY VALUE CTX RETURNING RESULT.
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
        COMPUTE G(I) = AX - BI
        COMPUTE RESULT = RESULT + X(I) * (0.5 * AX - BI)
    END-PERFORM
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
LINKAGE SECTION.
01 XG.
   05 X COMP-2 OCCURS 32.
01 N USAGE UNSIGNED-LONG.
01 CTX USAGE POINTER.
01 RESULT COMP-2.
PROCEDURE DIVISION USING XG BY VALUE N BY VALUE CTX RETURNING RESULT.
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
    GOBACK.
END PROGRAM QUADV.
