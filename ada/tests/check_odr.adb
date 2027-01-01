with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions;
with Fixture_Replay;
with Fixture_Tables;
with Ricemath_Optim_Small;
with Ricemath_Optim_Small.Generic_Floats;
with Ricemath_Optim_Small.Generic_Linalg;
with Ricemath_Optim_Small.Generic_Odr;

package body Check_Odr is
   use AUnit.Assertions;
   use Ricemath_Optim_Small;
   Data_Path : constant String := "tests/data/odr.tsv";
   generic
      type Real is digits <>;
   package Checks is
      procedure Run (Replay : Boolean);
   end Checks;
   package body Checks is
      package F is new Ricemath_Optim_Small.Generic_Floats (Real);
      package R is new Fixture_Replay (Real);
      package L is new Ricemath_Optim_Small.Generic_Linalg (Real, R.Types);
      package O is new Ricemath_Optim_Small.Generic_Odr (Real, R.Types, L);
      type Vec_Access is access L.Vector;
      --  The values of a field of a case in the reference file of the Rust
      --  tests; a field that the case lacks is read from the case york.
      function Field_Of (Name : String; Field : String) return L.Vector;
      function Field_Of (Name : String; Field : String) return L.Vector is
         File  : Ada.Text_IO.File_Type;
         Found : Boolean := False;
         Last  : Vec_Access := new L.Vector'(1 .. 0 => 0.0);
         pragma Unreferenced (Last);
         Count : Natural := 0;
         Text  : String (1 .. 4096);
         Len   : Natural;
         Pick  : Vec_Access;
         procedure Scan (Case_Name : String);
         procedure Scan (Case_Name : String) is
            Tab1, Tab2, From, Comma : Natural;
         begin
            Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Data_Path);
            while not Ada.Text_IO.End_Of_File (File) loop
               Ada.Text_IO.Get_Line (File, Text, Len);
               Tab1 :=
                 Ada.Strings.Fixed.Index (Text (1 .. Len), "" & ASCII.HT);
               if Len > 0 and then Text (1) /= '#' and then Tab1 > 0 then
                  Tab2 :=
                    Ada.Strings.Fixed.Index
                      (Text (Tab1 + 1 .. Len), "" & ASCII.HT);
                  if Tab2 > 0
                    and then Text (1 .. Tab1 - 1) = Case_Name
                    and then Text (Tab1 + 1 .. Tab2 - 1) = Field
                  then
                     Count := 1;
                     for I in Tab2 + 1 .. Len loop
                        if Text (I) = ',' then
                           Count := Count + 1;
                        end if;
                     end loop;
                     Pick := new L.Vector (0 .. Count - 1);
                     From := Tab2 + 1;
                     for K in 0 .. Count - 1 loop
                        Comma :=
                          Ada.Strings.Fixed.Index (Text (From .. Len), ",");
                        if Comma = 0 then
                           Comma := Len + 1;
                        end if;
                        Pick (K) :=
                          Real
                            (Fixture_Tables.Number (Text (From .. Comma - 1)));
                        From := Comma + 1;
                     end loop;
                     Found := True;
                  end if;
               end if;
            end loop;
            Ada.Text_IO.Close (File);
         end Scan;
      begin
         Scan ("york");
         if Name /= "york" then
            Found := False;
            Scan (Name);
            Assert (Found or else Name = "york", "field " & Field);
         end if;
         Assert (Pick /= null, "field " & Field & " of " & Name);
         return Pick.all;
      end Field_Of;
      procedure Close (What : String; A, B, Rel : Real);
      procedure Close (What : String; A, B, Rel : Real) is
      begin
         Assert (abs (A - B) <= Rel * abs (B), What);
      end Close;
      procedure Line (X, Beta : L.Vector; Out_V : out L.Vector);
      procedure Line (X, Beta : L.Vector; Out_V : out L.Vector) is
      begin
         Out_V (0) := Beta (0) + Beta (1) * X (0);
      end Line;
      procedure Line_D (X, Beta : L.Vector; G, Xd : out L.Vector);
      procedure Line_D (X, Beta : L.Vector; G, Xd : out L.Vector) is
      begin
         G (0) := 1.0;
         G (1) := X (0);
         Xd (0) := Beta (1);
      end Line_D;
      procedure Expo (X, Beta : L.Vector; Out_V : out L.Vector);
      procedure Expo (X, Beta : L.Vector; Out_V : out L.Vector) is
      begin
         Out_V (0) := Beta (0) * F.Exp (Beta (1) * X (0));
      end Expo;
      procedure Expo_D (X, Beta : L.Vector; G, Xd : out L.Vector);
      procedure Expo_D (X, Beta : L.Vector; G, Xd : out L.Vector) is
         E : constant Real := F.Exp (Beta (1) * X (0));
      begin
         G (0) := E;
         G (1) := Beta (0) * X (0) * E;
         Xd (0) := Beta (0) * Beta (1) * E;
      end Expo_D;
      procedure Circle (X, Beta : L.Vector; Out_V : out L.Vector);
      procedure Circle (X, Beta : L.Vector; Out_V : out L.Vector) is
      begin
         Out_V (0) :=
           (X (0) - Beta (0))
           * (X (0) - Beta (0))
           + (X (1) - Beta (1)) * (X (1) - Beta (1))
           - Beta (2) * Beta (2);
      end Circle;
      procedure Circle_D (X, Beta : L.Vector; G, Xd : out L.Vector);
      procedure Circle_D (X, Beta : L.Vector; G, Xd : out L.Vector) is
      begin
         G (0) := -2.0 * (X (0) - Beta (0));
         G (1) := -2.0 * (X (1) - Beta (1));
         G (2) := -2.0 * Beta (2);
         Xd (0) := 2.0 * (X (0) - Beta (0));
         Xd (1) := 2.0 * (X (1) - Beta (1));
      end Circle_D;
      function Tight return R.Types.Options_Type;
      function Tight return R.Types.Options_Type is
         Opt : R.Types.Options_Type := R.Types.Default_Options;
      begin
         Opt.Xtol_Abs := 1.0E-14;
         Opt.Xtol_Rel := 1.0E-14;
         Opt.Ftol_Abs := 0.0;
         Opt.Ftol_Rel := 1.0E-15;
         return Opt;
      end Tight;
      procedure Run (Replay : Boolean) is
         Yk     : constant L.Vector := Field_Of ("york", "x");
         N      : constant Natural := Yk'Length;
         Yy     : constant L.Vector := Field_Of ("york", "y");
         Sx     : constant L.Vector := Field_Of ("york", "sx");
         Sy     : constant L.Vector := Field_Of ("york", "sy");
         Want   : constant L.Vector := Field_Of ("york", "beta");
         Want_S : constant L.Vector := Field_Of ("york", "s");
         Loose  : constant Real := (if Replay then 1.0 else 1.0E4);
         Rel    : Real;
         Beta   : L.Vector (0 .. 1);
         Shift  : L.Vector (0 .. N - 1);
         Cov    : L.Vector (0 .. 3);
         Work   :
           constant L.Vector
                      (0 .. Natural (O.Odr_Work_Len (N, 2, 1, 1)) - 1) :=
             [others => 0.0];
         Fit    : O.Fit_Result;
      begin
         Assert (O.Odr_Work_Len (10, 2, 1, 1) = 41, "work length");
         --  Built-in line and polynomial fits replay the York oracle.
         for Model in 0 .. 1 loop
            Beta := Field_Of ("york", "start");
            Fit :=
              O.Odr_Fit_Model
                (Model, N, Yk, Yy, Sx, Sy, Beta, Shift, Cov, Tight, Work);
            Assert (Fit.Ok, "built-in york");
            Close ("built-in b0", Beta (0), Want (0), Loose * 1.0E-9);
            Close ("built-in b1", Beta (1), Want (1), Loose * 1.0E-9);
            Close ("built-in S", Fit.Item.S, Want_S (0), Loose * 1.0E-9);
         end loop;
         --  Given an unknown model, dispatch reports the model input.
         Fit :=
           O.Odr_Fit_Model
             (5, N, Yk, Yy, Sx, Sy, Beta, Shift, Cov, Tight, Work);
         Assert (not Fit.Ok, "unknown model");
         Assert
           (R.Types.Texts.To_String (Fit.Error.Name) = "model", "model field");
         for Use_Fd in Boolean loop
            Beta := Field_Of ("york", "start");
            if Use_Fd then
               Fit :=
                 O.Odr_Fit_FD
                   (Line'Access,
                    N,
                    1,
                    1,
                    Yk,
                    Yy,
                    Sx,
                    Sy,
                    Beta,
                    Shift,
                    Cov,
                    Tight,
                    Work);
            else
               Fit :=
                 O.Odr_Fit
                   (Line'Access,
                    Line_D'Access,
                    N,
                    1,
                    1,
                    Yk,
                    Yy,
                    Sx,
                    Sy,
                    Beta,
                    Shift,
                    Cov,
                    Tight,
                    Work);
            end if;
            Assert (Fit.Ok, "york fit");
            Rel := Loose * (if Use_Fd then 1.0E-6 else 1.0E-9);
            Close ("york b0", Beta (0), Want (0), Rel);
            Close ("york b1", Beta (1), Want (1), Rel);
            Close ("york S", Fit.Item.S, Want_S (0), Rel);
            Assert (Fit.Item.Dof = N - 2, "york dof");
         end loop;
         --  Exponential curve, within 1e-7 of the reference.
         declare
            Ex : constant L.Vector := Field_Of ("expo", "x");
            Ey : constant L.Vector := Field_Of ("expo", "y");
            Ew : constant L.Vector := Field_Of ("expo", "beta");
            Es : constant L.Vector := Field_Of ("expo", "s");
            Ed : constant L.Vector := Field_Of ("expo", "delta");
            Nx : constant Natural := Ex'Length;
            Sh : L.Vector (0 .. Nx - 1);
            Wk :
              constant L.Vector
                         (0 .. Natural (O.Odr_Work_Len (Nx, 2, 1, 1)) - 1) :=
                [others => 0.0];
         begin
            Beta := Field_Of ("expo", "start");
            Fit :=
              O.Odr_Fit
                (Expo'Access,
                 Expo_D'Access,
                 Nx,
                 1,
                 1,
                 Ex,
                 Ey,
                 Field_Of ("expo", "sx"),
                 Field_Of ("expo", "sy"),
                 Beta,
                 Sh,
                 Cov,
                 Tight,
                 Wk);
            Assert (Fit.Ok, "expo fit");
            Close ("expo b0", Beta (0), Ew (0), 1.0E-7 * Loose);
            Close ("expo b1", Beta (1), Ew (1), 1.0E-7 * Loose);
            Close ("expo S", Fit.Item.S, Es (0), 1.0E-7 * Loose);
            Beta := Field_Of ("expo", "start");
            Fit :=
              O.Odr_Fit_Model
                (2,
                 Nx,
                 Ex,
                 Ey,
                 Field_Of ("expo", "sx"),
                 Field_Of ("expo", "sy"),
                 Beta,
                 Sh,
                 Cov,
                 Tight,
                 Wk);
            Assert (Fit.Ok, "built-in expo");
            Close ("built-in expo b0", Beta (0), Ew (0), 1.0E-7 * Loose);
            Close ("built-in expo b1", Beta (1), Ew (1), 1.0E-7 * Loose);
            Close ("built-in expo S", Fit.Item.S, Es (0), 1.0E-7 * Loose);
            for I in Ed'Range loop
               Assert (abs (Sh (I) - Ed (I)) < 1.0E-7 * Loose, "expo delta");
            end loop;
         end;
         --  Circle by the implicit fit.
         declare
            Cx : constant L.Vector := Field_Of ("circle", "x");
            Np : constant Natural := Cx'Length / 2;
            Cb : L.Vector := Field_Of ("circle", "start");
            Cw : constant L.Vector := Field_Of ("circle", "beta");
            Cs : constant L.Vector := Field_Of ("circle", "s");
            Sh : L.Vector (0 .. 2 * Np - 1);
            Cc : L.Vector (0 .. 8);
            Wk :
              constant L.Vector
                         (0 .. Natural (O.Odr_Work_Len (Np, 3, 2, 1)) - 1) :=
                [others => 0.0];
         begin
            Fit :=
              O.Odr_Fit_Implicit
                (Circle'Access,
                 Circle_D'Access,
                 Np,
                 2,
                 1,
                 Cx,
                 [],
                 Field_Of ("circle", "sx"),
                 [],
                 Cb,
                 Sh,
                 Cc,
                 Tight,
                 Wk);
            Assert (Fit.Ok, "circle fit");
            for K in 0 .. 2 loop
               Assert
                 (abs (Cb (K) - Cw (K))
                  < 1.0E-6 * Loose * F.Max (abs Cw (K), 1.0),
                  "circle beta");
            end loop;
            Close ("circle S", Fit.Item.S, Cs (0), 1.0E-6 * Loose);
            Assert (Fit.Item.Dof = Np - 3, "circle dof");
            Cb := Field_Of ("circle", "start");
            Fit :=
              O.Odr_Fit_Model
                (4,
                 Np,
                 Cx,
                 [],
                 Field_Of ("circle", "sx"),
                 [],
                 Cb,
                 Sh,
                 Cc,
                 Tight,
                 Wk);
            Assert (Fit.Ok, "built-in circle");
            Close ("built-in circle S", Fit.Item.S, Cs (0), 1.0E-6 * Loose);
            for K in 0 .. 2 loop
               Assert
                 (abs (Cb (K) - Cw (K))
                  < 1.0E-6 * Loose * F.Max (abs Cw (K), 1.0),
                  "built-in circle beta");
            end loop;
         end;
         --  Given positive x and y = x, the power law starts at an exact fit.
         declare
            Positive_X : L.Vector := Yk;
         begin
            for V of Positive_X loop
               V := abs V + 1.0;
            end loop;
            Beta := [1.0, 1.0];
            Fit :=
              O.Odr_Fit_Model
                (3,
                 N,
                 Positive_X,
                 Positive_X,
                 Sx,
                 Sy,
                 Beta,
                 Shift,
                 Cov,
                 Tight,
                 Work);
            Assert (Fit.Ok and then Fit.Item.S = 0.0, "power law exact");
         end;
         --  Given each fixed-size model with one parameter, reject beta.
         for Model in 0 .. 4 loop
            declare
               B : L.Vector (0 .. 0) := [1.0];
            begin
               if Model /= 1 then
                  Fit :=
                    O.Odr_Fit_Model
                      (Model, N, Yk, Yy, Sx, Sy, B, Shift, Cov, Tight, Work);
                  Assert (not Fit.Ok, "wrong beta count");
                  Assert
                    (R.Types.Texts.To_String (Fit.Error.Name) = "beta",
                     "beta field");
               end if;
            end;
         end loop;
         --  A short sigma_x list is an invalid input.
         Beta := [1.0, 1.0];
         Fit :=
           O.Odr_Fit
             (Line'Access,
              Line_D'Access,
              N,
              1,
              1,
              Yk,
              Yy,
              Sx (0 .. 2),
              Sy,
              Beta,
              Shift,
              Cov,
              Tight,
              Work);
         Assert
           (not Fit.Ok and then Fit.Error.Kind = Invalid_Input,
            "invalid sigma_x");
      end Run;
   end Checks;
   package Long_Checks is new Checks (Long_Float);
   package Float_Checks is new Checks (Float);
   procedure Long_Odr (T : in out Fixture) is
      pragma Unreferenced (T);
   begin
      Long_Checks.Run (True);
   end Long_Odr;
   procedure Float_Odr (T : in out Fixture) is
      pragma Unreferenced (T);
   begin
      Float_Checks.Run (False);
   end Float_Odr;
end Check_Odr;
