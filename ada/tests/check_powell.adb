with Fixture_Tables;
with Fixture_Replay;
with Ricemath_Optim_Small;
with Ricemath_Optim_Small.Generic_Floats;
with Ricemath_Optim_Small.Generic_Powell;

package body Check_Powell is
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
      package M is new
        Ricemath_Optim_Small.Generic_Powell (Real, R.Types);
      type Shape is
        (Sphere3,
         Rosenbrock,
         Beale,
         Booth,
         Ellipse4,
         Far2,
         Offset2,
         Nan_Fn,
         Nan_Past_Three,
         Raw_Nan,
         Raw_Inf,
         Raw_Neg_Inf,
         Fixed_Box);
      use type M.Vector;
      use type R.Types.Minimum_Type;
      Current : Shape := Sphere3;
      Calls   : Natural := 0;
      Escaped : Boolean := False;
      Weights : constant array (0 .. 3) of Real := [1.0, 10.0, 100.0, 1000.0];
      Centers : constant array (0 .. 3) of Real := [1.0, -1.0, 2.0, 0.5];
      function Sq (V : Real) return Real
      is (V * V);
      --  The test problems of the generator mirror, same operation order.
      function Obj (X : M.Vector) return Real;
      function Obj (X : M.Vector) return Real is
         S : Real := 0.0;
      begin
         Calls := Calls + 1;
         case Current is
            when Sphere3        =>
               return Sq (X (0) - 1.0) + Sq (X (1) + 2.0) + Sq (X (2) - 0.5);

            when Rosenbrock     =>
               return 100.0 * Sq (X (1) - X (0) * X (0)) + Sq (1.0 - X (0));

            when Beale          =>
               declare
                  Y : constant Real := X (1);
                  A : constant Real := 1.5 - X (0) + X (0) * Y;
                  B : constant Real := 2.25 - X (0) + X (0) * (Y * Y);
                  D : constant Real := 2.625 - X (0) + X (0) * (Y * Y * Y);
               begin
                  return Sq (A) + Sq (B) + Sq (D);
               end;

            when Booth          =>
               return
                 Sq (X (0) + 2.0 * X (1) - 7.0)
                 + Sq (2.0 * X (0) + X (1) - 5.0);

            when Ellipse4       =>
               for I in 0 .. 3 loop
                  S := S + Weights (I) * Sq (X (I) - Centers (I));
               end loop;
               return S;

            when Far2           =>
               return Sq (X (0) - 100.5) + 2.0 * Sq (X (1) + 50.25);

            when Offset2        =>
               return 100.0 + (Sq (X (0) - 0.5) + Sq (X (1) - 0.25));

            when Nan_Fn         =>
               return F.NaN;

            when Nan_Past_Three =>
               return (if X (0) > 3.0 then F.NaN else Sq (X (0)) + Sq (X (1)));

            when Raw_Nan        =>
               return F.NaN;

            when Raw_Inf        =>
               return F.Infinity;

            when Raw_Neg_Inf    =>
               return -F.Infinity;

            when Fixed_Box      =>
               Escaped := Escaped or else X (0) /= 1.0;
               return X (0) * X (0);
         end case;
      end Obj;
      function List (Text : String) return M.Vector;
      function List (Text : String) return M.Vector is
         V     : M.Vector (0 .. 5);
         N     : Natural := 0;
         First : Positive := Text'First;
      begin
         for I in Text'First .. Text'Last + 1 loop
            if I > Text'Last or else Text (I) = ',' then
               V (N) := Real (Number (Text (First .. I - 1)));
               N := N + 1;
               First := I + 1;
            end if;
         end loop;
         return V (0 .. N - 1);
      end List;
      function Run_Row (C : Row) return R.Outcome;
      function Run_Row (C : Row) return R.Outcome is
         Variant : constant String := Field (C, 3);
         Start   : constant M.Vector := List (Field (C, X0));
         X       : M.Vector :=
           Start (0 .. (if Variant = "empty_x" then -1 else Start'Last));
         O       : R.Types.Options_Type := R.Types.Default_Options;
         Lost    : constant Natural :=
           (if Variant = "short_work" then 1 else 0);
         Len     : constant Natural := Natural (M.Work_Len (X'Length));
         W       : constant M.Vector (0 .. Len - 1 - Lost) := [others => 0.0];
      begin
         Current := Shape'Value (Field (C, Problem));
         if Field (C, 7) /= "-" then
            O.Xtol_Abs := Real (Number (C, 7));
            O.Xtol_Rel := O.Xtol_Abs;
         end if;
         if Field (C, 8) /= "-" then
            O.Ftol_Abs := Real (Number (C, 8));
            O.Ftol_Rel := O.Ftol_Abs;
         end if;
         if Field (C, 9) /= "-" then
            O.Max_Evals := Count'Value (Field (C, 9));
         end if;
         declare
            Fit : constant M.Fit_Result := M.Powell (Obj'Access, X, O, W);
            Got : R.Outcome (X'Length + 1);
         begin
            Got.Has_Error := not Fit.Ok;
            if Fit.Ok then
               for I in X'Range loop
                  Got.Values (I + 1) := X (I);
               end loop;
               Got.Values (X'Length + 1) := Fit.Item.Value;
               Got.Has_Evals := True;
               Got.Evals := Fit.Item.Evaluations;
            else
               Got.Error := Fit.Error;
            end if;
            return Got;
         end;
      end Run_Row;
      procedure Replay;
      procedure Replay is
         Rows, Errors : Natural := 0;
      begin
         for C of
           Read
             ("tests/fixtures/cases"
              & (if Real'Machine_Mantissa = 24 then "_f32.tsv" else ".tsv"))
         loop
            if Field (C, Func) = "powell" then
               declare
                  Got : constant R.Outcome := Run_Row (C);
               begin
                  Rows := Rows + 1;
                  Errors := Errors + (if Got.Has_Error then 1 else 0);
                  R.Check (C, Got);
               end;
            end if;
         end loop;
         pragma
           Assert
             (Rows = (if Real'Machine_Mantissa = 24 then 30 else 54)
                and then Errors = 6);
      end Replay;
