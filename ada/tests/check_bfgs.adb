with Ada.Text_IO;
with AUnit.Assertions;
with Fixture_Tables;
with Ricemath_Optim_Small;
with Ricemath_Optim_Small.Generic_Bfgs;
with Ricemath_Optim_Small.Generic_Floats;

package body Check_Bfgs is
   use AUnit.Assertions;
   use Ricemath_Optim_Small;

   Data_Path : constant String := "tests/data/bfgs.tsv";

   generic
      type Real is digits <>;
   package Checks is
      procedure Run (Replay : Boolean);
   end Checks;

   package body Checks is
      package Ty is new Ricemath_Optim_Small.Generic_Types (Real);
      package B is new Ricemath_Optim_Small.Generic_Bfgs (Real, Ty);
      package Fl is new Ricemath_Optim_Small.Generic_Floats (Real);

      Rosenbrock : Boolean := False;
      Size       : Natural := 1;

      --  The generator problem: A_ii = 10 + i, A_ij = 1 / (1 + |i - j|),
      --  b_i = (-1)^i (i + 1) / 3.
      procedure Quad (X : B.Vector; G : in out B.Vector; Value : out Real);
      procedure Quad (X : B.Vector; G : in out B.Vector; Value : out Real) is
         Ax, A, Bi : Real;
      begin
         Value := 0.0;
         for I in 0 .. Size - 1 loop
            Ax := 0.0;
            for J in X'Range loop
               A :=
                 (if I = J
                  then Real (10 + I)
                  else Real (1.0 / (1.0 + Long_Float (abs (I - J)))));
               Ax := Ax + A * X (J);
            end loop;
            Bi :=
              Real
                ((if I mod 2 = 0 then 1.0 else -1.0)
                 * (Long_Float (I) + 1.0)
                 / 3.0);
            G (I) := Ax - Bi;
            Value := Value + X (I) * (0.5 * Ax - Bi);
         end loop;
      end Quad;

      procedure Rosen (X : B.Vector; G : in out B.Vector; Value : out Real);
      procedure Rosen (X : B.Vector; G : in out B.Vector; Value : out Real) is
         T : Real;
      begin
         G := [others => 0.0];
         Value := 0.0;
         for I in 0 .. X'Length - 2 loop
            T := X (I + 1) - X (I) * X (I);
            Value := Value + 100.0 * T * T + (1.0 - X (I)) * (1.0 - X (I));
            G (I) := G (I) - 400.0 * X (I) * T - 2.0 * (1.0 - X (I));
            G (I + 1) := G (I + 1) + 200.0 * T;
         end loop;
      end Rosen;

      procedure Grad (X : B.Vector; G : in out B.Vector; Value : out Real);
      procedure Grad (X : B.Vector; G : in out B.Vector; Value : out Real) is
      begin
         if Rosenbrock then
            Rosen (X, G, Value);
         else
            Quad (X, G, Value);
         end if;
      end Grad;

      function Value_Only (X : B.Vector) return Real;
      function Value_Only (X : B.Vector) return Real is
         G : B.Vector (0 .. X'Length - 1);
         V : Real;
      begin
         Quad (X, G, V);
         return V;
      end Value_Only;

      procedure Slope_Fn (X : B.Vector; G : in out B.Vector; Value : out Real);
      procedure Slope_Fn (X : B.Vector; G : in out B.Vector; Value : out Real)
      is
      begin
         G (0) := 1.0;
         Value := X (0);
      end Slope_Fn;

      procedure Not_A_Number
        (X : B.Vector; G : in out B.Vector; Value : out Real);
      procedure Not_A_Number
        (X : B.Vector; G : in out B.Vector; Value : out Real) is
      begin
         G (0) := X (0);
         Value := Fl.NaN;
      end Not_A_Number;

      function Options (Gtol : Real) return Ty.Options_Type;
      function Options (Gtol : Real) return Ty.Options_Type is
         O : Ty.Options_Type := Ty.Default_Options;
      begin
         O.Gtol := Gtol;
         O.Xtol_Abs := 0.0;
         O.Xtol_Rel := 0.0;
         O.Ftol_Abs := 0.0;
         O.Ftol_Rel := 0.0;
         return O;
      end Options;

      function Parse (Text : String) return B.Vector;
      function Parse (Text : String) return B.Vector is
         V     : B.Vector (0 .. Text'Length);
         Count : Natural := 0;
         First : Positive := Text'First;
      begin
         for I in Text'First .. Text'Last + 1 loop
            if I > Text'Last or else Text (I) = ',' then
               V (Count) :=
                 Real (Fixture_Tables.Number (Text (First .. I - 1)));
               Count := Count + 1;
               First := I + 1;
            end if;
         end loop;
         return V (0 .. Count - 1);
      end Parse;

      procedure Near (Got, Want : B.Vector; Tol : Real; What : String);
      procedure Near (Got, Want : B.Vector; Tol : Real; What : String) is
      begin
         for I in Want'Range loop
            Assert (abs (Got (I) - Want (I)) < Tol, What);
         end loop;
      end Near;

      function Start (N : Natural) return B.Vector;
      function Start (N : Natural) return B.Vector is
         X : B.Vector (0 .. N - 1) := [others => 0.0];
      begin
         if Rosenbrock then
            for I in X'Range loop
               X (I) := (if I mod 2 = 0 then -1.2 else 1.0);
            end loop;
         end if;
         return X;
      end Start;

      --  The rows of the reference file.
      procedure Replay_File;
      procedure Replay_File is
         File : Ada.Text_IO.File_Type;
         Rows : Natural := 0;
      begin
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Data_Path);
         while not Ada.Text_IO.End_Of_File (File) loop
            declare
               Line                   : constant String :=
                 Ada.Text_IO.Get_Line (File);
               Tab1, Tab2, Tab3, Tab4 : Natural := 0;
               K                      : Natural := 0;
            begin
               for I in Line'Range loop
                  if Line (I) = ASCII.HT then
                     K := K + 1;
                     case K is
                        when 1      =>
                           Tab1 := I;

                        when 2      =>
                           Tab2 := I;

                        when 3      =>
                           Tab3 := I;

                        when 4      =>
                           Tab4 := I;

                        when others =>
                           null;
                     end case;
                  end if;
               end loop;
               if Tab4 > 0 and then Line (Line'First .. Tab1 - 1) = "bfgs" then
                  declare
                     Name : constant String := Line (Tab1 + 1 .. Tab2 - 1);
                     N    : constant Natural :=
                       Natural'Value (Line (Tab2 + 1 .. Tab3 - 1));
                     Want : constant B.Vector :=
                       Parse (Line (Tab3 + 1 .. Tab4 - 1));
                     Gtol : constant Real :=
                       (if Name = "rosenbrock" then 1.0E-8 else 1.0E-11);
                     Hist : constant Natural :=
                       (if Name = "rosenbrock" then 10 else 40);
                     Tol  : constant Real :=
                       (if Name = "rosenbrock" then 1.0E-5 else 1.0E-9);
                  begin
                     Rosenbrock := Name = "rosenbrock";
                     Size := N;
                     declare
                        X   : B.Vector := Start (N);
                        Y   : B.Vector := Start (N);
                        W   :
                          B.Vector (0 .. Natural (B.Bfgs_Work_Len (N)) - 1);
                        V   :
                          B.Vector
                            (0 .. Natural (B.Lbfgs_Work_Len (N, Hist)) - 1);
                        Fit : B.Fit_Result :=
                          B.Bfgs
                            (Grad'Unrestricted_Access, X, Options (Gtol), W);
                     begin
                        Assert (Fit.Ok, "bfgs " & Name);
                        Assert (Fit.Item.Stop = Gradient, "stop " & Name);
                        Assert
                          (Fit.Item.Jacobians = Fit.Item.Evaluations,
                           "counts");
                        Near (X, Want, Tol, "bfgs " & Name);
                        Fit :=
                          B.Lbfgs
                            (Grad'Unrestricted_Access,
                             Y,
                             Hist,
                             Options (Gtol),
                             V);
                        Assert (Fit.Ok, "lbfgs " & Name);
                        Near (Y, Want, Tol, "lbfgs " & Name);
                        Rows := Rows + 1;
                     end;
                  end;
               end if;
            end;
         end loop;
         Ada.Text_IO.Close (File);
         Assert (Rows >= 20, "rows of the reference file");
      end Replay_File;

      procedure Invalid_Inputs;
      procedure Invalid_Inputs is
         X   : B.Vector (0 .. 0) := [1.0];
         W   : B.Vector (0 .. 7) := [others => 0.0];
         W2  : B.Vector (0 .. 6) := [others => 0.0];
         Bad : Ty.Options_Type := Options (0.0);
         Fit : B.Fit_Result;
         use type Ty.Texts.Bounded_String;
      begin
         Fit := B.Bfgs (Grad'Unrestricted_Access, X, Options (0.0), W2);
         Assert
           (not Fit.Ok
            and then Fit.Error.Kind = Invalid_Input
            and then Fit.Error.Name = Ty.Texts.To_Bounded_String ("work"),
            "short work");
         Bad.Gtol := -1.0;
         Fit := B.Bfgs (Grad'Unrestricted_Access, X, Bad, W);
         Assert
           (not Fit.Ok
            and then Fit.Error.Kind = Invalid_Input
            and then Fit.Error.Name = Ty.Texts.To_Bounded_String ("gtol"),
            "negative gtol");
         Fit := B.Lbfgs (Grad'Unrestricted_Access, X, 0, Options (0.0), W);
         Assert
           (not Fit.Ok
            and then Fit.Error.Kind = Invalid_Input
            and then Fit.Error.Name = Ty.Texts.To_Bounded_String ("history"),
            "history 0");
         Fit :=
           B.Bfgs_Fd (Value_Only'Unrestricted_Access, X, Options (0.0), W2);
         Assert
           (not Fit.Ok and then Fit.Error.Kind = Invalid_Input,
            "short fd work");
         Fit := B.Bfgs (Not_A_Number'Unrestricted_Access, X, Options (0.0), W);
         Assert
           (not Fit.Ok
            and then Fit.Error.Kind = Non_Finite_Value
            and then Fit.Error.NF_Evaluations = 1,
            "nan start");
         Fit := B.Bfgs (Slope_Fn'Unrestricted_Access, X, Options (0.0), W);
         Assert
           (not Fit.Ok and then Fit.Error.Kind = Iteration_Limit,
            "no lower limit");
      end Invalid_Inputs;

      procedure Fd_Gradient;
      procedure Fd_Gradient is
         X    : B.Vector (0 .. 4) := [others => 0.0];
         Want : B.Vector (0 .. 4) := [others => 0.0];
         W    : B.Vector (0 .. Natural (B.Bfgs_Fd_Work_Len (5)) - 1);
         Fit  : B.Fit_Result;
      begin
         Rosenbrock := False;
         Size := 5;
         Fit := B.Bfgs (Grad'Unrestricted_Access, Want, Options (1.0E-11), W);
         Assert (Fit.Ok, "reference run");
         Fit :=
           B.Bfgs_Fd (Value_Only'Unrestricted_Access, X, Options (1.0E-6), W);
         Assert (Fit.Ok, "bfgs_fd");
         Assert (Fit.Item.Evaluations = Fit.Item.Jacobians * 11, "fd count");
         Near (X, Want, 1.0E-4, "bfgs_fd");
      end Fd_Gradient;

      procedure Run (Replay : Boolean) is
      begin
         if Replay then
            Replay_File;
            Fd_Gradient;
         end if;
         Rosenbrock := False;
         Size := 4;
         declare
            X   : B.Vector (0 .. 3) := [others => 0.0];
            W   : B.Vector (0 .. 43);
            Fit : constant B.Fit_Result :=
              B.Bfgs (Grad'Unrestricted_Access, X, Options (1.0E-4), W);
         begin
            Assert (Fit.Ok, "n = 4");
         end;
         Invalid_Inputs;
      end Run;
   end Checks;

   package Long_Checks is new Checks (Long_Float);
   package Float_Checks is new Checks (Float);

   procedure Long_Bfgs (T : in out Fixture) is
      pragma Unreferenced (T);
   begin
      Long_Checks.Run (True);
   end Long_Bfgs;

   procedure Float_Bfgs (T : in out Fixture) is
      pragma Unreferenced (T);
   begin
      Float_Checks.Run (False);
   end Float_Bfgs;
end Check_Bfgs;
