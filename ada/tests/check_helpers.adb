with Ada.Exceptions;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions;
with Fixture_Tables;
with Fixture_Replay;
with Ricemath_Optim_Small.Generic_Floats;

package body Check_Helpers is
   use AUnit.Assertions;
   use Fixture_Tables;
   procedure Reader (T : in out Fixture) is
      pragma Unreferenced (T);
      procedure Check (Path : String; Expected : Natural);
      procedure Check (Path : String; Expected : Natural) is
         Data  : constant Table := Read (Path);
         File  : Ada.Text_IO.File_Type;
         Lines : Natural := 0;
      begin
         --  Given a fixture, count rows independently with Go's line rule.
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
         while not Ada.Text_IO.End_Of_File (File) loop
            declare
               Text : constant String := Ada.Text_IO.Get_Line (File);
            begin
               if Text'Length = 0 or else Text (Text'First) /= '#' then
                  Lines := Lines + 1;
               end if;
            end;
         end loop;
         Ada.Text_IO.Close (File);
         Assert (Natural (Data.Length) = Lines - 1, "Go reader row count");
         Assert (Natural (Data.Length) = Expected, "Go TestFixtureTables");
      end Check;
   begin
      Check ("tests/fixtures/cases.tsv", 545);
      Check ("tests/fixtures/cases_f32.tsv", 469);
      declare
         R : Row;
      begin
         R := Parse_Row ("a" & ASCII.HT & "b", 42);
         Assert (False, "bad row accepted at" & Natural'Image (R.Line));
      exception
         when E : Fixture_Error =>
            Assert
              (Ada.Strings.Fixed.Index
                 (Ada.Exceptions.Exception_Message (E), "42")
               > 0,
               "bad row must name its line");
      end;
      Assert (Values ("")'Length = 0, "empty list");
      Assert (Values ("-")'Length = 0, "missing list");
      declare
         package F is new Ricemath_Optim_Small.Generic_Floats (Long_Float);
         V : Long_Float;
         R : constant Row := Parse_Row (String'[1 .. 18 => ASCII.HT], 43);
      begin
         Assert
           (Field (R, Function_Col) = "" and Field (R, Evals_Col) = "",
            "preserve empty fields");
         Assert
           (F.Is_Nan (Number ("NaN")) and F.Is_Nan (Number ("-")),
            "NaN and missing number");
         Assert
           (Number ("inf") = F.Infinity and Number ("-inf") = -F.Infinity,
            "infinite fields");
         V := Number ("broken", 43);
         Assert (False, "bad number accepted: " & Long_Float'Image (V));
      exception
         when E : Fixture_Error =>
            Assert
              (Ada.Strings.Fixed.Index
                 (Ada.Exceptions.Exception_Message (E), "43")
               > 0,
               "bad number names its line");
      end;
   end Reader;
   generic
      type Real is digits <>;
   procedure Helpers (T : in out Fixture);
   procedure Helpers (T : in out Fixture) is
      pragma Unreferenced (T);
      package F is new Ricemath_Optim_Small.Generic_Floats (Real);
      package R is new Fixture_Replay (Real);
      Data   : constant Table :=
        Read
          (if Real'Machine_Mantissa = 24
           then "tests/fixtures/cases_f32.tsv"
           else "tests/fixtures/cases.tsv");
      Report : R.Report;
   begin
      --  Given Go's helper inputs, the exact cases give the same values.
      Assert (F.Sqrt (9.0) = 3.0, "sqrt");
      Assert (abs (F.Cbrt (-8.0) + 2.0) <= 4.0 * F.Epsilon, "cbrt");
      Assert (F.Exp (0.0) = 1.0 and F.Cos (0.0) = 1.0, "exp and cos");
      Assert
        (Real'Copy_Sign (1.0, F.Absolute (-0.0)) = 1.0,
         "absolute clears zero sign");
      Assert (not F.Is_Finite (F.Infinity), "infinity");
      Assert (F.Is_Nan (F.NaN), "NaN");
      Assert (F.Min (F.NaN, 2.0) = 2.0, "min NaN");
      Assert (F.Max (F.NaN, 2.0) = 2.0, "max NaN");
      Assert (F.From_Len (7) = 7.0 and F.From_U32 (7) = 7.0, "counts");
      Assert (F.To_F64 (F.From_F64 (0.5)) = 0.5, "conversion");
      Assert (abs (F.Cbrt (27.0) - 3.0) <= 4.0 * F.Epsilon, "Go cbrt");
      Assert
        (F.From_Len (4_294_967_296)
         = F.From_U32 (Ricemath_Optim_Small.Count'Last),
         "length saturates");
      Assert (not F.Is_Finite (F.NaN), "NaN is not finite");
      Assert (F.Is_Nan (F.Min (1.0, F.NaN)), "min right NaN");
      Assert (F.Is_Nan (F.Max (1.0, F.NaN)), "max right NaN");
      Assert (F.Is_Nan (F.Sqrt (-1.0)), "sqrt domain");
      Assert (F.Is_Nan (F.Cos (F.Infinity)), "cos infinity");
      Assert (F.Exp (-F.Infinity) = 0.0, "exp negative infinity");
      Assert
        (Real'Copy_Sign (1.0, F.Sqrt (-0.0)) = -1.0
         and Real'Copy_Sign (1.0, F.Cbrt (-0.0)) = -1.0,
         "signed zero");
      Assert (not F.Is_Finite (F.Exp (F.Infinity)), "exp overflow");
      if Real'Machine_Mantissa = 24 then
         Assert (F.From_U32 (16_777_217) = 16_777_216.0, "round count");
         Assert
           (F.From_F64 (Long_Float (Float'Last) + 2.0**102) = Real'Last,
            "round near largest finite");
         Assert
           (not F.Is_Finite (F.From_F64 (Long_Float'Last)),
            "conversion overflows to infinity");
      end if;
      for C of Data loop
         if Field (C, Function_Col) = "problem"
           and then (Field (C, Problem_Col) = "cosine"
                     or else Field (C, Problem_Col) = "exp_lin")
         then
            declare
               X : constant Numbers := Values (Field (C, X0_Col), C.Line);
               V : constant Real := F.From_F64 (X (0));
               O : R.Outcome (1);
            begin
               O.Values (1) :=
                 (if Field (C, Problem_Col) = "cosine"
                  then F.Cos (V)
                  else F.Exp (V) - 2.0 * V);
               R.Check (C, O, Report);
            end;
         end if;
      end loop;
      Assert (Report.Rows > 0 and Report.Failures = 0, "math fixture bounds");
   end Helpers;
   procedure Float_Check is new Helpers (Float);
   procedure Long_Check is new Helpers (Long_Float);
   procedure Float_Helpers (T : in out Fixture) is
   begin
      Float_Check (T);
   end Float_Helpers;
   procedure Long_Helpers (T : in out Fixture) is
   begin
      Long_Check (T);
   end Long_Helpers;
   package R is new Fixture_Replay (Long_Float);
   function Oracle (C : Row) return R.Outcome;
   function Oracle (C : Row) return R.Outcome is
      O : R.Outcome (Natural'Value (Field (C, Index_Col)) + 1);
   begin
      O.Values := [others => Number (C, Oracle_Col)];
      if Field (C, Error_Col) /= "-" then
         O.Has_Error := True;
         declare
            Want : constant String := Field (C, Error_Col);
            use Ricemath_Optim_Small;
         begin
            if Want = "NonFiniteValue" then
               O.Error := (Kind => Non_Finite_Value, NF_Evaluations => 1);
            elsif Want = "IterationLimit" then
               O.Error :=
                 (Kind           => Iteration_Limit,
                  X              => 0.0,
                  Value          => 0.0,
                  IL_Iterations  => 0,
                  IL_Evaluations => 0);
            elsif Want = "NotPositiveDefinite" then
               O.Error := (Kind => Not_Positive_Definite, Column => 0);
            else
               O.Error := R.Types.Invalid (Want (14 .. Want'Last), "");
            end if;
         end;
      elsif Field (C, Evals_Col) /= "-" then
         O.Has_Evals := True;
         O.Evals := Ricemath_Optim_Small.Count'Value (Field (C, Evals_Col));
      end if;
      return O;
   end Oracle;
   procedure Replay_Guards (T : in out Fixture) is
      pragma Unreferenced (T);
      Data    : constant Table := Read ("tests/fixtures/cases.tsv");
      Checked : Boolean := False;
      Report  : R.Report :=
        R.Replay ("tests/fixtures/cases.tsv", "golden", Oracle'Access);
   begin
      Assert (Report.Rows > 0 and Report.Failures = 0, "oracle replay");
      Assert
        (Report.Error_Rows > 0 and Report.Eval_Rows > 0 and Report.X_Rows > 0,
         "all replay routes");
      for C of Data loop
         declare
            Good : R.Report;
            O    : R.Outcome := Oracle (C);
         begin
            R.Check (C, O, Good);
            Assert (Good.Failures = 0, "all rows replay");
            if O.Has_Error then
               Good := (others => <>);
               O.Has_Error := False;
               R.Check (C, O, Good);
               Assert (Good.Failures = 1, "reject missing error");
            end if;
         end;
         if not Checked
           and then Field (C, Function_Col) = "golden"
           and then Field (C, Error_Col) = "-"
         then
            declare
               O     : R.Outcome := Oracle (C);
               Bad   : R.Report;
               Empty : constant R.Outcome (0) :=
                 (Length => 0, Values => [], others => <>);
               package F is new
                 Ricemath_Optim_Small.Generic_Floats (Long_Float);
            begin
               O.Values := [others => F.NaN];
               R.Check (C, O, Bad);
               Assert (Bad.Failures > 0, "reject NaN");
               Bad := (others => <>);
               O := Oracle (C);
               O.Evals := Ricemath_Optim_Small.Count'Last;
               R.Check (C, O, Bad);
               Assert (Bad.Failures > 0, "reject count");
               Bad := (others => <>);
               R.Check (C, Empty, Bad);
               Assert (Bad.Failures > 0, "reject missing value");
               Checked := True;
            end;
         end if;
      end loop;
      begin
         Report :=
           R.Replay ("tests/fixtures/cases.tsv", "absent", Oracle'Access);
         Assert (False, "reject absent function");
      exception
         when R.Replay_Error =>
            null;
      end;
   end Replay_Guards;
end Check_Helpers;
