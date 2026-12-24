with Ada.Containers.Indefinite_Vectors;
with Ada.Strings;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions;
with Calibration_Example;
with Optim_Example;

package body Check_Doc is
   use Ada.Strings.Fixed;
   use AUnit.Assertions;
   package Lines is new Ada.Containers.Indefinite_Vectors (Positive, String);

   function Read_File (Path : String) return Lines.Vector;
   function Read_File (Path : String) return Lines.Vector is
      File   : Ada.Text_IO.File_Type;
      Result : Lines.Vector;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Result.Append (Ada.Text_IO.Get_Line (File));
      end loop;
      Ada.Text_IO.Close (File);
      return Result;
   end Read_File;

   function Block
     (Page : Lines.Vector; Opener : String; Nth : Positive := 1)
      return Lines.Vector;
   function Block
     (Page : Lines.Vector; Opener : String; Nth : Positive := 1)
      return Lines.Vector
   is
      Result : Lines.Vector;
      Inside : Boolean := False;
      Seen   : Natural := 0;
   begin
      for Line of Page loop
         if Inside then
            exit when Line = "```";
            Result.Append (Line);
         elsif Line = Opener then
            Seen := Seen + 1;
            Inside := Seen = Nth;
         end if;
      end loop;
      return Result;
   end Block;

   function Image (N : Natural) return String
   is (Trim (Natural'Image (N), Ada.Strings.Left));

   procedure Compare (Got, Want : Lines.Vector; What : String);
   procedure Compare (Got, Want : Lines.Vector; What : String) is
   begin
      Assert
        (Natural (Got.Length) = Natural (Want.Length),
         What
         & ": line count "
         & Image (Natural (Got.Length))
         & " but page has "
         & Image (Natural (Want.Length)));
      for I in 1 .. Natural (Got.Length) loop
         Assert
           (Got (I) = Want (I),
            What
            & " line "
            & Image (I)
            & ": got '"
            & Got (I)
            & "' page has '"
            & Want (I)
            & "'");
      end loop;
   end Compare;

   Output : Lines.Vector;

   procedure Put (Line : String);
   procedure Put (Line : String) is
   begin
      Output.Append (Line);
   end Put;

   procedure Example_Matches_Page (T : in out Fixture) is
      pragma Unreferenced (T);
      Page : constant Lines.Vector := Read_File ("docs/ada.md");
   begin
      Compare
        (Read_File ("ada/examples/optim_example.adb"),
         Block (Page, "```ada"),
         "example code");
      Output.Clear;
      Optim_Example.Run (Put'Access);
      Compare (Output, Block (Page, "```text"), "example output");
   end Example_Matches_Page;

   procedure Calibration_Example_Matches_Page (T : in out Fixture) is
      pragma Unreferenced (T);
      Page : constant Lines.Vector := Read_File ("docs/ada.md");
   begin
      Compare
        (Read_File ("ada/examples/calibration_example.adb"),
         Block (Page, "```ada", 2),
         "calibration example code");
      Output.Clear;
      Calibration_Example.Run (Put'Access);
      Compare (Output, Block (Page, "```text", 2), "calibration output");
   end Calibration_Example_Matches_Page;

   procedure Functions_In_Page (T : in out Fixture) is
      pragma Unreferenced (T);
      Page  : constant Lines.Vector := Read_File ("docs/ada.md");
      Names : constant Lines.Vector :=
        ["Golden",
         "Bracket_Min",
         "Brent_Min",
         "Cholesky_Factor",
         "Cholesky_Solve",
         "Cholesky_Logdet",
         "Cholesky_Inverse",
         "Cholesky_Rank1_Update",
         "Lm_Work_Len",
         "Levenberg_Marquardt",
         "Levenberg_Marquardt_FD",
         "Nelder_Mead_Work_Len",
         "Nelder_Mead",
         "Nelder_Mead_Bounded",
         "Powell_Work_Len",
         "Powell",
         "Powell_Bounded",
         "Curve_Value",
         "Curve_Gradient",
         "Curve_Start",
         "Curve_Work_Len",
         "Curve_Fit",
         "Curve_Covariance",
         "Curve_Value_U",
         "Curve_Inverse",
         "Curve_Inverse_U",
         "Curve_Half_Response",
         "Curve_Half_Response_U",
         "Gradient_FD",
         "Gradient_Richardson",
         "Derivative_Richardson",
         "Hessian_FD",
         "Covariance_Unscaled",
         "Standard_Errors",
         "Correlation",
         "Robust_Work_Len",
         "Levenberg_Marquardt_Robust"];
      Found : Boolean;
   begin
      for Name of Names loop
         Found := False;
         for Line of Page loop
            Found := Found or else Line = "### `" & Name & "`";
         end loop;
         Assert (Found, "docs/ada.md has no section for " & Name);
      end loop;
   end Functions_In_Page;

   procedure Alire_Fields (T : in out Fixture) is
      pragma Unreferenced (T);
      File  : constant Lines.Vector := Read_File ("ada/alire.toml");
      Keys  : constant Lines.Vector :=
        ["description = ",
         "long-description = ",
         "website = ",
         "authors = [""Kevin J. Rice""]",
         "maintainers = [""Kevin J. Rice <info@ricemath.com>""]",
         "maintainers-logins = [""justanyone""]",
         "licenses = ",
         "tags = "];
      Found : Boolean;
   begin
      for Key of Keys loop
         Found := False;
         for Line of File loop
            Found := Found or else Index (Line, Key) = 1;
            if Index (Line, "description = ") = 1 then
               Assert (Line'Length <= 72 + 16, "description over 72");
            end if;
         end loop;
         Assert (Found, "ada/alire.toml has no field " & Key);
      end loop;
   end Alire_Fields;
end Check_Doc;
