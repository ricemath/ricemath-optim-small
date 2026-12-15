with Ada.Containers.Indefinite_Vectors;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions;
with Optim_Example;

package body Check_Doc is
   use AUnit.Assertions;
   package Lines is new
     Ada.Containers.Indefinite_Vectors (Positive, String);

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

   --  The lines of the first fenced block with the given fence opener.
   function Block (Page : Lines.Vector; Opener : String) return Lines.Vector;
   function Block (Page : Lines.Vector; Opener : String) return Lines.Vector is
      Result : Lines.Vector;
      Inside : Boolean := False;
   begin
      for Line of Page loop
         if Inside then
            exit when Line = "```";
            Result.Append (Line);
         elsif Line = Opener then
            Inside := True;
         end if;
      end loop;
      return Result;
   end Block;

   function Image (N : Natural) return String
   is (Ada.Strings.Fixed.Trim (Natural'Image (N), Ada.Strings.Left));

   procedure Compare (Got, Want : Lines.Vector; What : String);
   procedure Compare (Got, Want : Lines.Vector; What : String) is
   begin
      Assert
        (Natural (Got.Length) = Natural (Want.Length),
         What & ": line count " & Image (Natural (Got.Length)) & " but page has "
         & Image (Natural (Want.Length)));
      for I in 1 .. Natural (Got.Length) loop
         Assert
           (Got (I) = Want (I),
            What & " line " & Image (I) & ": got '" & Got (I) & "' page has '"
            & Want (I) & "'");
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

   procedure Functions_In_Page (T : in out Fixture) is
      pragma Unreferenced (T);
      Page  : constant Lines.Vector := Read_File ("docs/ada.md");
      Names : constant array (Positive range <>) of access constant String :=
        [new String'("Golden"),
         new String'("Bracket_Min"),
         new String'("Brent_Min"),
         new String'("Cholesky_Factor"),
         new String'("Cholesky_Solve"),
         new String'("Cholesky_Logdet"),
         new String'("Cholesky_Inverse"),
         new String'("Cholesky_Rank1_Update"),
         new String'("Lm_Work_Len"),
         new String'("Levenberg_Marquardt"),
         new String'("Levenberg_Marquardt_FD"),
         new String'("Nelder_Mead_Work_Len"),
         new String'("Nelder_Mead"),
         new String'("Nelder_Mead_Bounded"),
         new String'("Powell_Work_Len"),
         new String'("Powell"),
         new String'("Powell_Bounded")];
      Found : Boolean;
   begin
      for Name of Names loop
         Found := False;
         for Line of Page loop
            Found := Found or else Line = "### `" & Name.all & "`";
         end loop;
         Assert (Found, "docs/ada.md has no section for " & Name.all);
      end loop;
   end Functions_In_Page;

   procedure Alire_Fields (T : in out Fixture) is
      pragma Unreferenced (T);
      File : constant Lines.Vector := Read_File ("ada/alire.toml");
      function Has (Prefix : String) return Boolean;
      function Has (Prefix : String) return Boolean is
      begin
         for Line of File loop
            if Line'Length >= Prefix'Length
              and then Line (Line'First .. Line'First + Prefix'Length - 1)
                = Prefix
            then
               return True;
            end if;
         end loop;
         return False;
      end Has;
      function Description_Length return Natural;
      function Description_Length return Natural is
      begin
         for Line of File loop
            if Line'Length > 14
              and then Line (Line'First .. Line'First + 13) = "description = "
            then
               return Line'Length - 14 - 2;
            end if;
         end loop;
         return 0;
      end Description_Length;
   begin
      for Key of
        [new String'("description = "),
         new String'("long-description = "),
         new String'("website = "),
         new String'("authors = [""Kevin J. Rice""]"),
         new String'("maintainers = [""Kevin J. Rice <info@ricemath.com>""]"),
         new String'("maintainers-logins = [""justanyone""]"),
         new String'("licenses = "),
         new String'("tags = ")]
      loop
         Assert (Has (Key.all), "ada/alire.toml has no field " & Key.all);
      end loop;
      Assert
        (Description_Length in 1 .. 72, "description is longer than 72");
   end Alire_Fields;
end Check_Doc;
