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
      procedure Check (Path : String);
      procedure Check (Path : String) is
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
         Assert (not Data.Is_Empty, "fixture is empty");
      end Check;
   begin
      Check ("tests/fixtures/cases.tsv");
      Check ("tests/fixtures/cases_f32.tsv");
      declare
         R : constant Row := Parse_Row ("a" & ASCII.HT & "b", 42);
      begin
         Assert (R.Line = 0, "bad row accepted");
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
   end Reader;
   generic
      type Real is digits <>;
   procedure Helpers (T : in out Fixture);
   procedure Helpers (T : in out Fixture) is
      pragma Unreferenced (T);
      package F is new Ricemath_Optim_Small.Generic_Floats (Real);
   begin
      --  Given Go's helper inputs, the exact cases give the same values.
      Assert (F.Sqrt (9.0) = 3.0, "sqrt");
      Assert (abs (F.Cbrt (-8.0) + 2.0) <= 4.0 * F.Epsilon, "cbrt");
      Assert (F.Exp (0.0) = 1.0 and F.Cos (0.0) = 1.0, "exp and cos");
      Assert (F.Absolute (-0.0) = 0.0, "absolute zero");
      Assert (not F.Is_Finite (F.Infinity), "infinity");
      Assert (F.Is_Nan (F.NaN), "NaN");
      Assert (F.Min (F.NaN, 2.0) = 2.0, "min NaN");
      Assert (F.Max (F.NaN, 2.0) = 2.0, "max NaN");
      Assert (F.From_Len (7) = 7.0 and F.From_U32 (7) = 7.0, "counts");
      Assert (F.To_F64 (F.From_F64 (0.5)) = 0.5, "conversion");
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
   procedure Replay_Guards (T : in out Fixture) is
      pragma Unreferenced (T);
      package R is new Fixture_Replay (Long_Float);
      function Oracle (C : Row) return R.Outcome;
      function Oracle (C : Row) return R.Outcome is
         O : R.Outcome (Natural'Value (Field (C, Index_Col)) + 1);
      begin
         O.Values := [others => Number (C, Oracle_Col)];
         return O;
      end Oracle;
      Report : constant R.Report :=
        R.Replay ("tests/fixtures/cases.tsv", "problem", Oracle'Access);
   begin
      Assert (Report.Rows > 0 and Report.Failures = 0, "oracle replay");
   end Replay_Guards;
end Check_Helpers;
