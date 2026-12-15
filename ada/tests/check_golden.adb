with Fixture_Tables;
with Fixture_Replay;
with Ricemath_Optim_Small;
with Ricemath_Optim_Small.Generic_Floats;
with Ricemath_Optim_Small.Generic_Golden;

package body Check_Golden is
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
      package G is new Ricemath_Optim_Small.Generic_Golden (Real, R.Types);
      use type R.Types.Scalar_Type;
      O            : R.Types.Options_Type := R.Types.Default_Options;
      Problem      : Natural := 0;
      Calls        : Count := 0;
      function Objective (X : Real) return Real;
      function Objective (X : Real) return Real is
         C03 : constant Long_Float := 0.3;
      begin
         Calls := Calls + 1;
         case Problem is
            when 0      =>
               return (X - 2.0) * (X - 2.0);

            when 1      =>
               return F.Cos (X);

            when 2      =>
               return F.Exp (X) - 2.0 * X;

            when 3      =>
               return X + 1.0 / X;

            when 4      =>
               return 1000.0 + (X - Real (C03)) * (X - Real (C03));

            when 5      =>
               return (X - 1000.25) * (X - 1000.25);

            when 6      =>
               return X;

            when 7      =>
               return F.NaN;

            when 8      =>
               if X > 2.5 then
                  return F.NaN;
               end if;
               return (X - 1.0) * (X - 1.0);

            when 9      =>
               return (X - 0.5) * (X - 0.5);

            when others =>
               return (X - 1.0) * (X - 1.0);
         end case;
      end Objective;
      Data         : constant Table :=
        Read
          ("tests/fixtures/cases"
           & (if Real'Machine_Mantissa = 24 then "_f32.tsv" else ".tsv"));
      Rows, Errors : Natural := 0;
      S, Up        : G.Scalar_Result;
      Bound        : constant Real :=
        (if Real'Machine_Mantissa = 24 then 1.0E-3 else 1.0E-7);
      procedure Replay;
      procedure Replay is
      begin
         --  Replay each golden row with its precision bound.
         for C of Data loop
            if Field (C, Func) = "golden" then
               Rows := Rows + 1;
               Problem :=
                 (if Field (C, Fixture_Tables.Problem) = "parabola"
                  then 0
                  elsif Field (C, Fixture_Tables.Problem) = "cosine"
                  then 1
                  elsif Field (C, Fixture_Tables.Problem) = "exp_lin"
                  then 2
                  elsif Field (C, Fixture_Tables.Problem) = "recip"
                  then 3
                  elsif Field (C, Fixture_Tables.Problem) = "offset"
                  then 4
                  elsif Field (C, Fixture_Tables.Problem) = "far"
                  then 5
                  elsif Field (C, Fixture_Tables.Problem) = "edge"
                  then 6
                  else 7);
               O := R.Types.Default_Options;
               O.Xtol_Abs := Real (Number (C, 7));
               O.Xtol_Rel := O.Xtol_Abs;
               if Field (C, 8) /= "-" then
                  O.Ftol_Abs := Real (Number (C, 8));
                  O.Ftol_Rel := O.Ftol_Abs;
               end if;
               if Field (C, 9) /= "-" then
                  O.Max_Evals := Count'Value (Field (C, 9));
               end if;
               Calls := 0;
               S :=
                 G.Golden
                   (Objective'Access,
                    Real (Number (C, 4)),
                    Real (Number (C, 5)),
                    O);
               declare
                  Got : R.Outcome (2);
               begin
                  Got.Has_Error := not S.Ok;
                  if S.Ok then
                     Got.Values := [S.Item.X, S.Item.Value];
                     Got.Has_Evals := True;
                     Got.Evals := S.Item.Evaluations;
                     pragma Assert (Calls = S.Item.Evaluations);
                     pragma
                       Assert
                         (S.Item.Low <= S.Item.X
                            and then S.Item.X <= S.Item.High);
                  else
                     Errors := Errors + 1;
                     Got.Error := S.Error;
                  end if;
                  R.Check (C, Got);
               end;
            end if;
         end loop;
         pragma
           Assert
             (Rows = (if Real'Machine_Mantissa = 24 then 35 else 49)
                and then Errors = 7);
      end Replay;
      procedure Properties;
      procedure Properties is
      begin
         --  Reversed bounds keep the vertex, bracket and counts.
         O := R.Types.Default_Options;
         Problem := 10;
         Up := G.Golden (Objective'Access, -2.0, 3.0, O);
         S := G.Golden (Objective'Access, 3.0, -2.0, O);
         pragma Assert (S.Ok and then Up.Ok and then S.Item = Up.Item);
         pragma
           Assert
             (abs (S.Item.X - 1.0) < Bound
                and then S.Item.Stop = Tolerance
                and then S.Item.Evaluations = S.Item.Iterations + 2);
         --  Given zero tolerances, rounding ends the search without progress.
         O.Xtol_Abs := 0.0;
         O.Xtol_Rel := 0.0;
         Problem := 9;
         S := G.Golden (Objective'Access, 0.0, 1.0, O);
         pragma
           Assert
             (S.Ok
                and then S.Item.Stop = No_Progress
                and then abs (S.Item.X - 0.5) < Bound);
         --  Given an edge minimum or NaN trials, retain a finite best point.
         O := R.Types.Default_Options;
         Problem := 6;
         S := G.Golden (Objective'Access, 1.0, 3.0, O);
         pragma
           Assert
             (S.Ok and then S.Item.X > 1.0 and then S.Item.X - 1.0 < Bound);
         Problem := 8;
         S := G.Golden (Objective'Access, 0.0, 3.0, O);
         pragma Assert (S.Ok and then abs (S.Item.X - 1.0) < Bound);
         --  Limits return the best point and counts.
         Problem := 0;
         O.Max_Evals := 6;
         S := G.Golden (Objective'Access, 0.0, 5.0, O);
         pragma
           Assert
             (not S.Ok
                and then S.Error.Kind = Iteration_Limit
                and then S.Error.IL_Evaluations = 6
                and then abs (S.Error.X - 2.0) < 1.0);
         O := R.Types.Default_Options;
         O.Max_Iter := 1;
         S := G.Golden (Objective'Access, 0.0, 5.0, O);
         pragma
           Assert
             (not S.Ok
                and then S.Error.Kind = Iteration_Limit
                and then S.Error.IL_Iterations = 1
                and then S.Error.IL_Evaluations = 3);
      end Properties;
      procedure Input_Order;
      procedure Input_Order is
      begin
         O := R.Types.Default_Options;
         O.Xtol_Abs := -1.0;
         Calls := 0;
         S := G.Golden (Objective'Access, F.NaN, F.Infinity, O);
         pragma
           Assert
             (not S.Ok
                and then R.Types.Message (S.Error)
                         = "invalid input a: must be finite");
         S := G.Golden (Objective'Access, 0.0, F.Infinity, O);
         pragma
           Assert
             (not S.Ok
                and then R.Types.Message (S.Error)
                         = "invalid input b: must be finite");
         pragma Assert (Calls = 0);
      end Input_Order;
      procedure Run (T : in out Fixture) is
         pragma Unreferenced (T);
      begin
         Replay;
         Properties;
         Input_Order;
      end Run;
   end Checks;
   package Float_Check is new Checks (Float);
   package Long_Check is new Checks (Long_Float);
   procedure Float_Golden (T : in out Fixture) renames Float_Check.Run;
   procedure Long_Golden (T : in out Fixture) renames Long_Check.Run;
end Check_Golden;
