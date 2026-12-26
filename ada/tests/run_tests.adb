with Ada.Command_Line;
with Ada.Text_IO;
with AUnit;
with AUnit.Assertions;
with AUnit.Reporter.Text;
with AUnit.Options;
with AUnit.Test_Results;
with AUnit.Test_Fixtures;
with AUnit.Test_Caller;
with AUnit.Test_Suites;
with Ricemath_Optim_Small;
with Check_Helpers;
with Check_Golden;
with Check_Bracket;
with Check_Linalg;
with Check_Lm;
with Check_Nelder_Mead;
with Check_Powell;
with Check_Bfgs;
with Check_Doc;
with Check_Calibration;
with Check_Nnls;
with Check_Odr;
with Check_Extras;

procedure Run_Tests is
   use AUnit.Assertions;
   use Ricemath_Optim_Small;
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   package Caller is new AUnit.Test_Caller (Fixture);
   procedure Check_Text (Got, Want : String);
   procedure Check_Text (Got, Want : String) is
   begin
      Assert (Got = Want, "got '" & Got & "' want '" & Want & "'");
   end Check_Text;
   generic
      type Real is digits <>;
   procedure Check_Types (T : in out Fixture);
   procedure Check_Types (T : in out Fixture) is
      pragma Unreferenced (T);
      package Types is new Ricemath_Optim_Small.Generic_Types (Real);
      O   : constant Types.Options_Type := Types.Default_Options;
      Eps : constant Real :=
        (if Real'Machine_Mantissa = 24 then 2.0**(-23) else 2.0**(-52));
      E   : constant Types.Error_Type :=
        (Kind           => Iteration_Limit,
         X              => 1.0,
         Value          => 1.5,
         IL_Iterations  => 7,
         IL_Evaluations => 9);
   begin
      Check_Text
        (Types.Message (Types.Invalid ("xtol_abs", "must be finite")),
         "invalid input xtol_abs: must be finite");
      Check_Text
        (Types.Message ((Kind => Non_Finite_Value, NF_Evaluations => 1)),
         "non-finite function value at the start (1 evaluations)");
      Check_Text
        (Types.Message (E),
         "limit reached after 7 iterations and 9 evaluations, best value 1.5");
      Check_Text
        (Types.Message ((Kind => Not_Positive_Definite, Column => 3)),
         "matrix not positive definite at column 3");
      Check_Text (Types.Image (0.125), "0.125");
      Check_Text (Types.Image (-250.0), "-250");
      Check_Text (Types.Image (0.0), "0");
      Check_Text (Types.Image (-0.0), "-0");
      Check_Text
        (Types.Message
           ((Kind => Non_Finite_Value, NF_Evaluations => Count'Last)),
         "non-finite function value at the start (4294967295 evaluations)");
      Assert (O.Ftol_Abs = Eps and then O.Ftol_Rel = Eps, "ftol");
      Assert (O.Xtol_Abs = O.Xtol_Rel, "xtol equal");
      Assert
        (abs (O.Xtol_Abs * O.Xtol_Abs - Eps) <= Eps * 1.0E-3,
         "xtol is the square root of epsilon");
      Assert (O.Gtol = 0.0, "gtol");
      Assert (O.Max_Iter = 10_000 and then O.Max_Evals = 100_000, "max");
   end Check_Types;
   procedure Check_Float is new Check_Types (Float);
   procedure Check_Long is new Check_Types (Long_Float);
   procedure Check_Version (T : in out Fixture);
   procedure Check_Version (T : in out Fixture) is
      pragma Unreferenced (T);
      File  : Ada.Text_IO.File_Type;
      Found : Boolean := False;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "Cargo.toml");
      while not Found and then not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line'Length > 10 and then Line (1 .. 10) = "version = " then
               Found := True;
               Check_Text (Line (11 .. Line'Last), '"' & Version & '"');
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Found, "no version line in Cargo.toml");
   end Check_Version;
   package Helpers is new AUnit.Test_Caller (Check_Helpers.Fixture);
   package Golden is new AUnit.Test_Caller (Check_Golden.Fixture);
   package Bracket is new AUnit.Test_Caller (Check_Bracket.Fixture);
   package Linalg is new AUnit.Test_Caller (Check_Linalg.Fixture);
   package Lm is new AUnit.Test_Caller (Check_Lm.Fixture);
   package Nm is new AUnit.Test_Caller (Check_Nelder_Mead.Fixture);
   package Pw is new AUnit.Test_Caller (Check_Powell.Fixture);
   package Bf is new AUnit.Test_Caller (Check_Bfgs.Fixture);
   package Cal is new AUnit.Test_Caller (Check_Calibration.Fixture);
   package Nn is new AUnit.Test_Caller (Check_Nnls.Fixture);
   package Od is new AUnit.Test_Caller (Check_Odr.Fixture);
   package Ex is new AUnit.Test_Caller (Check_Extras.Fixture);
   package Dc is new AUnit.Test_Caller (Check_Doc.Fixture);
   S        : aliased AUnit.Test_Suites.Test_Suite;
   Result   : AUnit.Test_Results.Result;
   Outcome  : AUnit.Status;
   Reporter : AUnit.Reporter.Text.Text_Reporter;
   use type AUnit.Status;
begin
   S.Add_Test
     (Caller.Create ("Float errors and defaults", Check_Float'Access));
   S.Add_Test
     (Caller.Create ("Long_Float errors and defaults", Check_Long'Access));
   S.Add_Test
     (Caller.Create ("Version equals Cargo.toml", Check_Version'Access));
   S.Add_Test
     (Helpers.Create ("Float helpers", Check_Helpers.Float_Helpers'Access));
   S.Add_Test
     (Helpers.Create ("Long helpers", Check_Helpers.Long_Helpers'Access));
   S.Add_Test
     (Golden.Create ("Float golden", Check_Golden.Float_Golden'Access));
   S.Add_Test (Golden.Create ("Long golden", Check_Golden.Long_Golden'Access));
   S.Add_Test
     (Bracket.Create ("Float bracket", Check_Bracket.Float_Bracket'Access));
   S.Add_Test
     (Bracket.Create ("Long bracket", Check_Bracket.Long_Bracket'Access));
   S.Add_Test
     (Linalg.Create ("Float linalg", Check_Linalg.Float_Linalg'Access));
   S.Add_Test (Linalg.Create ("Long linalg", Check_Linalg.Long_Linalg'Access));
   S.Add_Test (Lm.Create ("Float lm", Check_Lm.Float_Lm'Access));
   S.Add_Test (Lm.Create ("Long lm", Check_Lm.Long_Lm'Access));
   S.Add_Test
     (Nm.Create
        ("Float nelder_mead", Check_Nelder_Mead.Float_Nelder_Mead'Access));
   S.Add_Test
     (Nm.Create
        ("Long nelder_mead", Check_Nelder_Mead.Long_Nelder_Mead'Access));
   S.Add_Test (Pw.Create ("Float powell", Check_Powell.Float_Powell'Access));
   S.Add_Test (Pw.Create ("Long powell", Check_Powell.Long_Powell'Access));
   S.Add_Test (Bf.Create ("Long bfgs", Check_Bfgs.Long_Bfgs'Access));
   S.Add_Test (Bf.Create ("Float bfgs", Check_Bfgs.Float_Bfgs'Access));
   S.Add_Test
     (Cal.Create
        ("Long calibration", Check_Calibration.Long_Calibration'Access));
   S.Add_Test
     (Cal.Create
        ("Float calibration", Check_Calibration.Float_Calibration'Access));
   S.Add_Test (Nn.Create ("Long nnls", Check_Nnls.Long_Nnls'Access));
   S.Add_Test (Nn.Create ("Float nnls", Check_Nnls.Float_Nnls'Access));
   S.Add_Test (Od.Create ("Long odr", Check_Odr.Long_Odr'Access));
   S.Add_Test (Od.Create ("Float odr", Check_Odr.Float_Odr'Access));
   S.Add_Test (Ex.Create ("Float extras", Check_Extras.Float_Extras'Access));
   S.Add_Test (Ex.Create ("Long extras", Check_Extras.Long_Extras'Access));
   S.Add_Test
     (Dc.Create
        ("Example equals page", Check_Doc.Example_Matches_Page'Access));
   S.Add_Test
     (Dc.Create
        ("Calibration example equals page",
         Check_Doc.Calibration_Example_Matches_Page'Access));
   S.Add_Test
     (Dc.Create ("Functions in page", Check_Doc.Functions_In_Page'Access));
   S.Add_Test (Dc.Create ("Alire fields", Check_Doc.Alire_Fields'Access));
   S.Run (AUnit.Options.Default_Options, Result, Outcome);
   AUnit.Reporter.Text.Report (Reporter, Result);
   if Outcome /= AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Run_Tests;
