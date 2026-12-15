with Ada.Command_Line;
with Ada.Text_IO;
with AUnit;
with AUnit.Assertions;
with AUnit.Reporter.Text;
with AUnit.Options;
with AUnit.Test_Results;
with AUnit.Test_Cases;
with AUnit.Test_Suites;
with Ricemath_Optim_Small;
with Ricemath_Optim_Small.Generic_Types;

procedure Run_Tests is

   generic
      type Real is digits <>;
      Label : String;
   package Optim_Tests is
      type Test is new AUnit.Test_Cases.Test_Case with null record;
      overriding
      procedure Register_Tests (T : in out Test);
      overriding
      function Name (T : Test) return AUnit.Message_String;
   end Optim_Tests;

   package body Optim_Tests is

      use AUnit.Assertions;
      use Ricemath_Optim_Small;

      package Types is new Ricemath_Optim_Small.Generic_Types (Real);

      procedure Check_Text (Got, Want : String);
      procedure Check_Text (Got, Want : String) is
      begin
         Assert (Got = Want, "got '" & Got & "' want '" & Want & "'");
      end Check_Text;

      procedure Test_Invalid (T : in out AUnit.Test_Cases.Test_Case'Class);
      procedure Test_Invalid (T : in out AUnit.Test_Cases.Test_Case'Class) is
         pragma Unreferenced (T);
      begin
         Check_Text
           (Types.Message (Types.Invalid ("xtol_abs", "must be finite")),
            "invalid input xtol_abs: must be finite");
      end Test_Invalid;

      procedure Test_Non_Finite (T : in out AUnit.Test_Cases.Test_Case'Class);
      procedure Test_Non_Finite (T : in out AUnit.Test_Cases.Test_Case'Class)
      is
         pragma Unreferenced (T);
         E : constant Types.Error_Type :=
           (Kind => Non_Finite_Value, NF_Evaluations => 1);
      begin
         Check_Text
           (Types.Message (E),
            "non-finite function value at the start (1 evaluations)");
      end Test_Non_Finite;

      procedure Test_Limit (T : in out AUnit.Test_Cases.Test_Case'Class);
      procedure Test_Limit (T : in out AUnit.Test_Cases.Test_Case'Class) is
         pragma Unreferenced (T);
         E : Types.Error_Type :=
           (Kind           => Iteration_Limit,
            X              => 1.0,
            Value          => 1.5,
            IL_Iterations  => 7,
            IL_Evaluations => 9);
      begin
         Check_Text
           (Types.Message (E),
            "limit reached after 7 iterations and 9 evaluations,"
            & " best value 1.5");
         E.Value := 0.125;
         Check_Text (Types.Image (E.Value), "0.125");
         E.Value := -250.0;
         Check_Text (Types.Image (E.Value), "-250");
         E.Value := 0.0;
         Check_Text (Types.Image (E.Value), "0");
      end Test_Limit;

      procedure Test_Not_Pd (T : in out AUnit.Test_Cases.Test_Case'Class);
      procedure Test_Not_Pd (T : in out AUnit.Test_Cases.Test_Case'Class) is
         pragma Unreferenced (T);
         E : constant Types.Error_Type :=
           (Kind => Not_Positive_Definite, Column => 3);
      begin
         Check_Text
           (Types.Message (E), "matrix not positive definite at column 3");
      end Test_Not_Pd;

      procedure Test_Constants (T : in out AUnit.Test_Cases.Test_Case'Class);
      procedure Test_Constants (T : in out AUnit.Test_Cases.Test_Case'Class) is
         pragma Unreferenced (T);
         O   : constant Types.Options_Type := Types.Default_Options;
         Eps : constant Real :=
           (if Real'Machine_Mantissa = 24 then 2.0**(-23) else 2.0**(-52));
      begin
         Assert (O.Ftol_Abs = Eps and then O.Ftol_Rel = Eps, "ftol");
         Assert (O.Xtol_Abs = O.Xtol_Rel, "xtol equal");
         Assert
           (abs (O.Xtol_Abs * O.Xtol_Abs - Eps) <= Eps * 1.0E-3,
            "xtol is the square root of epsilon");
         Assert (O.Gtol = 0.0, "gtol");
         Assert (O.Max_Iter = 10_000 and then O.Max_Evals = 100_000, "max");
      end Test_Constants;

      overriding
      procedure Register_Tests (T : in out Test) is
         use AUnit.Test_Cases.Registration;
      begin
         Register_Routine
           (T, Test_Invalid'Unrestricted_Access, "invalid input text");
         Register_Routine
           (T, Test_Non_Finite'Unrestricted_Access, "non-finite text");
         Register_Routine
           (T, Test_Limit'Unrestricted_Access, "iteration limit text");
         Register_Routine
           (T, Test_Not_Pd'Unrestricted_Access, "not positive definite text");
         Register_Routine
           (T, Test_Constants'Unrestricted_Access, "public constants");
      end Register_Tests;

      overriding
      function Name (T : Test) return AUnit.Message_String is
         pragma Unreferenced (T);
      begin
         return AUnit.Format ("Optim " & Label);
      end Name;

   end Optim_Tests;

   package Float_Tests is new Optim_Tests (Float, "Float");
   package Long_Tests is new Optim_Tests (Long_Float, "Long_Float");

   package Version_Test is
      type Test is new AUnit.Test_Cases.Test_Case with null record;
      overriding
      procedure Register_Tests (T : in out Test);
      overriding
      function Name (T : Test) return AUnit.Message_String;
   end Version_Test;

   package body Version_Test is

      procedure Test_Version (T : in out AUnit.Test_Cases.Test_Case'Class);
      procedure Test_Version (T : in out AUnit.Test_Cases.Test_Case'Class) is
         pragma Unreferenced (T);
         File  : Ada.Text_IO.File_Type;
         Found : Boolean := False;
      begin
         --  The gate runs the tests from the repository root.
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "Cargo.toml");
         while not Found and then not Ada.Text_IO.End_Of_File (File) loop
            declare
               Line : constant String := Ada.Text_IO.Get_Line (File);
            begin
               if Line'Length > 10 and then Line (1 .. 10) = "version = " then
                  Found := True;
                  AUnit.Assertions.Assert
                    (Line (11 .. Line'Last)
                     = '"' & Ricemath_Optim_Small.Version & '"',
                     "Version differs from Cargo.toml: " & Line);
               end if;
            end;
         end loop;
         Ada.Text_IO.Close (File);
         AUnit.Assertions.Assert (Found, "no version line in Cargo.toml");
      end Test_Version;

      overriding
      procedure Register_Tests (T : in out Test) is
      begin
         AUnit.Test_Cases.Registration.Register_Routine
           (T, Test_Version'Unrestricted_Access, "version equals Cargo.toml");
      end Register_Tests;

      overriding
      function Name (T : Test) return AUnit.Message_String is
         pragma Unreferenced (T);
      begin
         return AUnit.Format ("Version");
      end Name;

   end Version_Test;

   V : aliased Version_Test.Test;
   F : aliased Float_Tests.Test;
   L : aliased Long_Tests.Test;

   S        : aliased AUnit.Test_Suites.Test_Suite;
   Result   : AUnit.Test_Results.Result;
   Outcome  : AUnit.Status;
   Reporter : AUnit.Reporter.Text.Text_Reporter;
   use type AUnit.Status;
begin
   S.Add_Test (V'Unchecked_Access);
   S.Add_Test (F'Unchecked_Access);
   S.Add_Test (L'Unchecked_Access);
   S.Run (AUnit.Options.Default_Options, Result, Outcome);
   AUnit.Reporter.Text.Report (Reporter, Result);
   if Outcome /= AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Run_Tests;
