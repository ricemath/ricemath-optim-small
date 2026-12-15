with Fixture_Tables;
with Fixture_Replay;
with Ricemath_Optim_Small;
with Ricemath_Optim_Small.Generic_Floats;
with Ricemath_Optim_Small.Generic_Bracket;

package body Check_Bracket is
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
      package B is new Ricemath_Optim_Small.Generic_Bracket (Real, R.Types);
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

            when others =>
               return F.NaN;
         end case;
      end Objective;
      Data         : constant Table :=
        Read
          ("tests/fixtures/cases"
           & (if Real'Machine_Mantissa = 24 then "_f32.tsv" else ".tsv"));
      Rows, Errors : Natural := 0;
      S            : B.Bracket_Result;
      procedure Replay;
      procedure Replay is
         type Fixture_Problem is
           (Parabola, Cosine, Exp_Lin, Recip, Offset, Far, Edge, Nan_Fn);
      begin
         --  Replay each bracket_min row with its precision bound.
         for C of Data loop
            if Field (C, Func) = "bracket_min" then
               Rows := Rows + 1;
               Problem :=
                 Fixture_Problem'Pos
                   (Fixture_Problem'Value (Field (C, Fixture_Tables.Problem)));
               O := R.Types.Default_Options;
               if Field (C, 9) /= "-" then
                  O.Max_Evals := Count'Value (Field (C, 9));
               end if;
               Calls := 0;
               S :=
                 B.Bracket_Min
                   (Objective'Access,
                    Real (Number (C, 4)),
                    Real (Number (C, 5)),
                    O);
               declare
                  Got : R.Outcome (6);
               begin
                  Got.Has_Error := not S.Ok;
                  if S.Ok then
                     Got.Values :=
                       [S.Item.A,
                        S.Item.B,
                        S.Item.C,
                        S.Item.FA,
                        S.Item.FB,
                        S.Item.FC];
                     Got.Has_Evals := True;
                     Got.Evals := S.Item.Evaluations;
                     pragma Assert (Calls = S.Item.Evaluations);
                     pragma
                       Assert
                         (S.Item.FB <= S.Item.FA
                            and then S.Item.FB <= S.Item.FC);
                  else
                     Errors := Errors + 1;
                     Got.Error := S.Error;
                  end if;
                  R.Check (C, Got);
               end;
            end if;
         end loop;
         pragma Assert (Rows > 0 and then Errors = 4);
      end Replay;
      procedure Properties;
      procedure Properties is
      begin
         --  Given equal values, the pair stays and c grows from b.
         O := R.Types.Default_Options;
         Problem := 0;
         S := B.Bracket_Min (Objective'Access, 5.0, 4.0, O);
         pragma
           Assert
             (S.Ok
                and then S.Item.FB <= S.Item.FA
                and then S.Item.FB <= S.Item.FC
                and then Real'Min (S.Item.A, S.Item.C) < 2.0
                and then 2.0 < Real'Max (S.Item.A, S.Item.C));
         --  Given a small budget, the error has no iterations.
         O.Max_Evals := 3;
         Problem := 6;
         S := B.Bracket_Min (Objective'Access, 3.0, 2.0, O);
         pragma
           Assert
             (not S.Ok
                and then S.Error.Kind = Iteration_Limit
                and then S.Error.IL_Iterations = 0
                and then S.Error.IL_Evaluations = 3);
         --  Given a NaN start value, one evaluation is reported.
         O := R.Types.Default_Options;
         Problem := 7;
         S := B.Bracket_Min (Objective'Access, 0.0, 1.0, O);
         pragma
           Assert
             (not S.Ok
                and then S.Error.Kind = Non_Finite_Value
                and then S.Error.NF_Evaluations = 1);
      end Properties;
      procedure Input_Order;
      procedure Input_Order is
      begin
         O := R.Types.Default_Options;
         O.Xtol_Abs := -1.0;
         Calls := 0;
         S := B.Bracket_Min (Objective'Access, F.NaN, F.Infinity, O);
         pragma
           Assert
             (not S.Ok
                and then R.Types.Message (S.Error)
                         = "invalid input a: must be finite");
         S := B.Bracket_Min (Objective'Access, 1.0, 1.0, O);
         pragma
           Assert
             (not S.Ok
                and then R.Types.Message (S.Error)
                         = "invalid input b: must differ from a");
         S := B.Bracket_Min (Objective'Access, 0.0, 1.0, O);
         pragma
           Assert
             (not S.Ok
                and then R.Types.Message (S.Error)
                         = "invalid input xtol_abs: "
                           & "must be finite and at least 0");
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
   procedure Float_Bracket (T : in out Fixture) renames Float_Check.Run;
   procedure Long_Bracket (T : in out Fixture) renames Long_Check.Run;
end Check_Bracket;
