with Fixture_Tables;
with Fixture_Replay;
with Ricemath_Optim_Small;
with Ricemath_Optim_Small.Generic_Floats;
with Ricemath_Optim_Small.Generic_Linalg;

package body Check_Linalg is
   use Fixture_Tables;
   use Ricemath_Optim_Small;
   generic
      type Real is digits <>;
   package Checks is
      procedure Run (T : in out Fixture);
   end Checks;
   package body Checks is
      package F is new Ricemath_Optim_Small.Generic_Floats (Real);
      package R is new Fixture_Replay (Real);
      package L is new Ricemath_Optim_Small.Generic_Linalg (Real, R.Types);
      Data : constant Table :=
        Read
          ("tests/fixtures/cases"
           & (if Real'Machine_Mantissa = 24 then "_f32.tsv" else ".tsv"));
      --  The K-th item of Text, items are cut at Sep.
      function Part
        (Text : String; K : Positive; Sep : Character) return String;
      function List (Text : String) return L.Vector;
      function Part
        (Text : String; K : Positive; Sep : Character) return String
      is
         First : Positive := Text'First;
         Item  : Positive := 1;
      begin
         for I in Text'Range loop
            if Text (I) = Sep then
               if Item = K then
                  return Text (First .. I - 1);
               end if;
               Item := Item + 1;
               First := I + 1;
            end if;
         end loop;
         return (if Item = K then Text (First .. Text'Last) else "");
      end Part;
      function List (Text : String) return L.Vector is
         N : Natural := 0;
      begin
         while Part (Text, N + 1, ',') /= "" loop
            N := N + 1;
         end loop;
         return V : L.Vector (0 .. N - 1) do
            for I in V'Range loop
               V (I) := Real (Number (Part (Text, I + 1, ',')));
            end loop;
         end return;
      end List;
      procedure Replay;
      procedure Replay is
         Rows, Errors : Natural := 0;
      begin
         --  Replay each cholesky_solve row with its precision bound.
         for C of Data loop
            if Field (C, Func) = "cholesky_solve" then
               declare
                  Extra : constant String := Field (C, 10);
                  N     : constant Natural :=
                    Natural'Value (Part (Extra, 1, ';'));
                  A     : L.Vector := List (Part (Extra, 2, ';'));
                  B     : L.Vector := List (Part (Extra, 3, ';'));
                  S     : L.Status;
                  Got   : R.Outcome (B'Length);
               begin
                  Rows := Rows + 1;
                  L.Cholesky_Factor (A, N, S);
                  if S.Ok then
                     L.Cholesky_Solve (A, N, B, S);
                  end if;
                  Got.Has_Error := not S.Ok;
                  if S.Ok then
                     for I in B'Range loop
                        Got.Values (I + 1) := B (I);
                     end loop;
                  else
                     Errors := Errors + 1;
                     Got.Error := S.Error;
                  end if;
                  R.Check (C, Got);
               end;
            end if;
         end loop;
         pragma Assert (Rows = 19 and then Errors = 4);
      end Replay;
      function Msg (S : L.Status) return String
      is (if S.Ok then "ok" else R.Types.Message (S.Error));
      procedure Ports;
      procedure Ports is
         S    : L.Status;
         A    : L.Vector := [4.0, 2.0, 2.0, 3.0];
         B    : L.Vector := [2.0, 1.0];
         One  : L.Vector := [2.0];
         V    : L.Vector := [4.0];
         Out1 : L.Vector (0 .. 0) := [0.0];
      begin
         --  Given the doc sample, the factor and the solve are exact.
         L.Cholesky_Factor (A, 2, S);
         pragma Assert (S.Ok and then A (0) = 2.0 and then A (2) = 1.0);
         L.Cholesky_Solve (A, 2, B, S);
         pragma Assert (S.Ok and then B (0) = 0.5 and then B (1) = 0.0);
         --  Given an indefinite or NaN matrix, the pivot column is named.
         A := [1.0, 2.0, 2.0, 1.0];
         L.Cholesky_Factor (A, 2, S);
         pragma Assert (Msg (S) = "matrix not positive definite at column 1");
         --  Given bad sizes, the checks run in the order n, l, b.
         L.Cholesky_Factor (A, 0, S);
         pragma Assert (Msg (S) = "invalid input n: must be positive");
         L.Cholesky_Solve (A (0 .. 2), 2, B, S);
         pragma
           Assert
             (Msg (S) = "invalid input l: must have at least n * n elements");
         B := [7.0, 8.0];
         L.Cholesky_Solve (A, 2, B (0 .. 0), S);
         pragma
           Assert
             (Msg (S) = "invalid input b: must have at least n elements"
                and then B (0) = 7.0);
         --  Given the one-by-one examples of the Rust docs.
         pragma
           Assert
             (abs (L.Cholesky_Logdet (One, 1).Value - 1.3862944) <= 1.0E-6);
         L.Cholesky_Inverse (One, 1, Out1, S);
         pragma Assert (S.Ok and then Out1 (0) = 0.25);
         One := [3.0];
         L.Cholesky_Rank1_Update (One, 1, V, S);
         pragma Assert (S.Ok and then One (0) = 5.0);
         V := [F.Infinity];
         L.Cholesky_Rank1_Update (One, 1, V, S);
         pragma
           Assert (Msg (S) = "invalid input v: must have n finite elements");
      end Ports;
      procedure Run (T : in out Fixture) is
         pragma Unreferenced (T);
      begin
         Replay;
         Ports;
      end Run;
   end Checks;
   package Float_Check is new Checks (Float);
   package Long_Check is new Checks (Long_Float);
   procedure Float_Linalg (T : in out Fixture) renames Float_Check.Run;
   procedure Long_Linalg (T : in out Fixture) renames Long_Check.Run;
end Check_Linalg;
