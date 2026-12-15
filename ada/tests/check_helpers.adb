with Ada.Exceptions;
with Ada.Strings.Fixed;
with AUnit.Assertions;
with Fixture_Tables;
with Fixture_Replay;
with Ricemath_Optim_Small.Generic_Floats;

package body Check_Helpers is
   use AUnit.Assertions;
   use Fixture_Tables;
   generic
      type Real is digits <>;
   procedure Helpers (T : in out Fixture);
   procedure Helpers (T : in out Fixture) is
      pragma Unreferenced (T);
      package F is new Ricemath_Optim_Small.Generic_Floats (Real);
      package R is new Fixture_Replay (Real);
      Path : constant String :=
        "tests/fixtures/cases"
        & (if Real'Machine_Mantissa = 24 then "_f32.tsv" else ".tsv");
      Data : constant Table := Read (Path);
      function Oracle (C : Row) return R.Outcome;
      function Oracle (C : Row) return R.Outcome is
         O : R.Outcome (1);
      begin
         O.Values (1) := F.From_F64 (Number (C, Oracle_Col));
         return O;
      end Oracle;
   begin
      --  Go TestFixtureTables gives these counts for the same fixture files.
      Assert
        (Natural (Data.Length)
         = (if Real'Machine_Mantissa = 24 then 469 else 545),
         "Go row counts");
      Assert
        (F.Sqrt (9.0) = 3.0 and F.Exp (0.0) = 1.0 and F.Cos (0.0) = 1.0,
         "Go math helper inputs");
      Assert (abs (F.Cbrt (-8.0) + 2.0) <= 4.0 * F.Epsilon, "cube root");
      Assert
        (F.From_Len (7) = 7.0
         and F.From_U32 (7) = 7.0
         and F.To_F64 (F.From_F64 (0.5)) = 0.5,
         "conversions");
      Assert
        (F.Min (F.NaN, 2.0) = 2.0
         and F.Max (F.NaN, 2.0) = 2.0
         and not F.Is_Finite (F.Infinity),
         "IEEE helpers");
      Assert
        (F.Is_Nan (Number ("NaN")) and Number ("-inf") = -F.Infinity,
         "special fields");
      R.Replay (Path, "problem", Oracle'Access);
      for C of Data loop
         if Field (C, Function_Col) = "problem"
           and then Field (C, Problem_Col) in "cosine" | "exp_lin"
         then
            declare
               X : constant Real := F.From_F64 (Number (C, X0_Col));
               O : R.Outcome := Oracle (C);
            begin
               O.Values (1) :=
                 (if Field (C, Problem_Col) = "cosine"
                  then F.Cos (X)
                  else F.Exp (X) - 2.0 * X);
               Assert (R.Accepts (C, O), "math fixture bound");
               O.Values (1) := F.NaN;
               Assert (not R.Accepts (C, O), "reject NaN");
               O := Oracle (C);
               O.Has_Evals := True;
               O.Evals := Ricemath_Optim_Small.Count'Last;
               if Field (C, Evals_Col) /= "-" then
                  Assert (not R.Accepts (C, O), "reject count");
               end if;
            end;
         end if;
      end loop;
      declare
         Bad : constant Row := Parse_Row ("bad", 42);
      begin
         Assert (False, Natural'Image (Bad.Line));
      exception
         when E : Fixture_Error =>
            Assert
              (Ada.Strings.Fixed.Index
                 (Ada.Exceptions.Exception_Message (E), "42")
               > 0,
               "bad row line");
      end;
   end Helpers;
   procedure Float_Check is new Helpers (Float);
   procedure Long_Check is new Helpers (Long_Float);
   procedure Float_Helpers (T : in out Fixture) renames Float_Check;
   procedure Long_Helpers (T : in out Fixture) renames Long_Check;
end Check_Helpers;
