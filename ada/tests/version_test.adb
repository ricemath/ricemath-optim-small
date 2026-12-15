with Ada.Text_IO;
with AUnit.Assertions;
with Ricemath_Optim_Small;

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
        (T, Test_Version'Access, "version equals Cargo.toml");
   end Register_Tests;

   overriding
   function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Version");
   end Name;

end Version_Test;
