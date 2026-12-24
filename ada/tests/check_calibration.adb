with Ada.Strings.Unbounded;
with Ada.Text_IO;
with AUnit.Assertions;
with Fixture_Tables;
with Ricemath_Optim_Small;
with Ricemath_Optim_Small.Generic_Calibration;
with Ricemath_Optim_Small.Generic_Linalg;
with Ricemath_Optim_Small.Generic_Lm;

package body Check_Calibration is
   use AUnit.Assertions;
   use Ada.Strings.Unbounded;
   use Ricemath_Optim_Small;

   Data_Path : constant String := "tests/data/calibration_curves.tsv";

   generic
      type Real is digits <>;
   package Checks is
      procedure Replay (Strict : Boolean);
   end Checks;

   package body Checks is
      package Ty is new Ricemath_Optim_Small.Generic_Types (Real);
      package L is new Ricemath_Optim_Small.Generic_Linalg (Real, Ty);
      package M is new Ricemath_Optim_Small.Generic_Lm (Real, Ty, L);
      package C is new
        Ricemath_Optim_Small.Generic_Calibration (Real, Ty, L, M);

      type Fields is array (1 .. 9) of Unbounded_String;

      function Parse_List (Text : String) return L.Vector;
      function Parse_List (Text : String) return L.Vector is
         V     : L.Vector (0 .. Text'Length);
         N     : Natural := 0;
         First : Positive := Text'First;
      begin
         if Text'Length = 0 then
            return V (0 .. -1);
         end if;
         for I in Text'First .. Text'Last + 1 loop
            if I > Text'Last or else Text (I) = ',' then
               V (N) := Real (Fixture_Tables.Number (Text (First .. I - 1)));
               N := N + 1;
               First := I + 1;
            end if;
         end loop;
         return V (0 .. N - 1);
      end Parse_List;

      function Split (Line : String) return Fields;
      function Split (Line : String) return Fields is
         Result : Fields;
         K      : Positive := 1;
         First  : Positive := Line'First;
      begin
         for I in Line'First .. Line'Last + 1 loop
            if I > Line'Last or else Line (I) = ASCII.HT then
               Assert (K <= 9, "too many columns");
               Result (K) := To_Unbounded_String (Line (First .. I - 1));
               K := K + 1;
               First := I + 1;
            end if;
         end loop;
         Assert (K = 10, "columns in the reference file");
         return Result;
      end Split;

      function Curve_Of (Name : String) return C.Curve_Kind
      is (if Name = "logistic4"
          then C.Logistic_4
          elsif Name = "logistic5"
          then C.Logistic_5
          else C.Michaelis_Menten);

      procedure Close (Got, Want, Rel, Floor : Real; What : String);
      procedure Close (Got, Want, Rel, Floor : Real; What : String) is
      begin
         Assert
           (abs (Got - Want) <= Rel * abs (Want) + Floor,
            What
            & ": got"
            & Long_Float'Image (Long_Float (Got))
            & " want"
            & Long_Float'Image (Long_Float (Want)));
      end Close;

      function Largest (V : L.Vector; From : Natural) return Real;
      function Largest (V : L.Vector; From : Natural) return Real is
         R : Real := 0.0;
      begin
         for I in From .. V'Last loop
            R := Real'Max (R, abs V (I));
         end loop;
         return R;
      end Largest;

      procedure Fit_Row (Cv : C.Curve_Kind; Fd : Fields; Tol_P : Real);
      procedure Fit_Row (Cv : C.Curve_Kind; Fd : Fields; Tol_P : Real) is
         Xs  : constant L.Vector := Parse_List (To_String (Fd (4)));
         Ys  : constant L.Vector := Parse_List (To_String (Fd (5)));
         Ws  : constant L.Vector := Parse_List (To_String (Fd (6)));
         E   : constant L.Vector := Parse_List (To_String (Fd (9)));
         N   : constant Natural := C.Param_Count (Cv);
         P   : L.Vector (0 .. N - 1) := [others => 0.0];
         St  : L.Status;
         O   : Ty.Options_Type := Ty.Default_Options;
         Wk  :
           constant L.Vector
                      (0 .. Natural (C.Curve_Work_Len (Cv, Xs'Length)) - 1) :=
             [others => 0.0];
         Cov : L.Vector (0 .. N * N - 1) := [others => 0.0];
      begin
         C.Curve_Start (Cv, Xs, Ys, P, St);
         Assert (St.Ok, "curve_start");
         O.Xtol_Abs := 1.0E-13;
         O.Xtol_Rel := 1.0E-13;
         O.Max_Iter := 2000;
         O.Max_Evals := 20000;
         declare
            Fit : constant M.Fit_Result :=
              C.Curve_Fit (Cv, Xs, Ys, Ws, P, O, Wk);
         begin
            Assert (Fit.Ok, "curve_fit");
            for I in 0 .. N - 1 loop
               Close (P (I), E (I), Tol_P, Tol_P, "parameter");
            end loop;
            Close (Fit.Item.Value, E (N), 1.0E-6, 1.0E-12, "cost");
            C.Curve_Covariance (Cv, Xs, Ws, P, Fit.Item.Value, Cov, Wk, St);
            Assert (St.Ok, "curve_covariance");
            declare
               Scale : constant Real := Largest (E, N + 1);
            begin
               for I in 0 .. N * N - 1 loop
                  Close
                    (Cov (I),
                     E (N + 1 + I),
                     1.0E-3,
                     1.0E-3 * Scale + 1.0E-14,
                     "covariance");
               end loop;
            end;
         end;
      end Fit_Row;

      procedure Value_Row (Kind : String; Cv : C.Curve_Kind; Fd : Fields);
      procedure Value_Row (Kind : String; Cv : C.Curve_Kind; Fd : Fields) is
         P   : constant L.Vector := Parse_List (To_String (Fd (3)));
         Xs  : constant L.Vector := Parse_List (To_String (Fd (4)));
         Ys  : constant L.Vector := Parse_List (To_String (Fd (5)));
         Cov : constant L.Vector := Parse_List (To_String (Fd (7)));
         Ex  : constant L.Vector := Parse_List (To_String (Fd (8)));
         E   : constant L.Vector := Parse_List (To_String (Fd (9)));
      begin
         if Kind = "value" then
            declare
               G  : L.Vector (0 .. P'Length - 1) := [others => 0.0];
               V  : constant Ty.Result := C.Curve_Value (Cv, P, Xs (0));
               V2 : constant Ty.Result := C.Curve_Gradient (Cv, P, Xs (0), G);
               S  : constant Real := Largest (E, 1);
            begin
               Assert (V.Ok and then V2.Ok, "value");
               Close (V.Value, E (0), 1.0E-13, 1.0E-14, "value");
               Assert (V.Value = V2.Value, "gradient value");
               for I in G'Range loop
                  Close (G (I), E (1 + I), 1.0E-11, 1.0E-13 * S, "gradient");
               end loop;
            end;
         elsif Kind = "value_u" then
            declare
               V : constant C.Pair_Result :=
                 C.Curve_Value_U (Cv, P, Cov, Xs (0));
            begin
               Assert (V.Ok, "value_u");
               Close (V.Value, E (0), 1.0E-13, 1.0E-14, "value");
               Close (V.Sd, E (1), 1.0E-9, 1.0E-14, "sd");
            end;
         elsif Kind = "inverse" then
            declare
               V : constant Ty.Result := C.Curve_Inverse (Cv, P, Ys (0));
            begin
               Assert (V.Ok, "inverse");
               Close (V.Value, E (0), 1.0E-9, 0.0, "inverse");
            end;
         elsif Kind = "inverse_u" then
            declare
               V : constant C.Pair_Result :=
                 C.Curve_Inverse_U (Cv, P, Cov, Ys (0), Ex (0));
            begin
               Assert (V.Ok, "inverse_u");
               Close (V.Value, E (0), 1.0E-9, 0.0, "x");
               Close (V.Sd, E (1), 1.0E-7, 0.0, "sd");
            end;
         elsif Kind = "half" then
            declare
               V : constant Ty.Result := C.Curve_Half_Response (Cv, P);
            begin
               Assert (V.Ok, "half");
               Close (V.Value, E (0), 1.0E-10, 0.0, "half");
            end;
         elsif Kind = "half_u" then
            declare
               V : constant C.Pair_Result :=
                 C.Curve_Half_Response_U (Cv, P, Cov);
            begin
               Assert (V.Ok, "half_u");
               Close (V.Value, E (0), 1.0E-10, 0.0, "half");
               Close (V.Sd, E (1), 1.0E-7, 0.0, "half sd");
            end;
         elsif Kind = "fit_exact" then
            Fit_Row (Cv, Fd, 1.0E-6);
         elsif Kind = "fit_noise" then
            Fit_Row (Cv, Fd, 1.0E-5);
         elsif Kind = "no_curve" then
            declare
               Pp : L.Vector (0 .. C.Param_Count (Cv) - 1) := [others => 0.0];
               St : L.Status;
            begin
               C.Curve_Start (Cv, Xs, Ys, Pp, St);
               Assert
                 (not St.Ok
                  and then St.Error.Kind = Invalid_Input
                  and then Ty.Texts.To_String (St.Error.Name) = "y",
                  "no curve names y");
            end;
         end if;
      end Value_Row;

      procedure Invalid_Input_Checks;
      procedure Invalid_Input_Checks is
         P : constant L.Vector := [0.1, 1.3, 0.7, 4.0];
         V : constant Ty.Result := C.Curve_Inverse (C.Logistic_4, P, 5.0);
         N : constant Ty.Result := C.Curve_Value (C.Logistic_4, P, -1.0);
         G : constant Ty.Result :=
           C.Curve_Value (C.Logistic_5, [0.0, 1.0, 0.0, 1.0, -1.0], 1.0);
      begin
         Assert
           (not V.Ok
            and then V.Error.Kind = Invalid_Input
            and then Ty.Texts.To_String (V.Error.Name) = "y",
            "signal above the plateau names y");
         Assert (not N.Ok, "negative x");
         Assert (not G.Ok, "g not above 0");
      end Invalid_Input_Checks;

      procedure Round_Trip;
      procedure Round_Trip is
         P : constant L.Vector := [0.1, 1.3, 0.7, 4.0];
         Y : constant Ty.Result := C.Curve_Value (C.Logistic_4, P, 2.5);
         X : constant Ty.Result := C.Curve_Inverse (C.Logistic_4, P, Y.Value);
      begin
         Assert (Y.Ok and then X.Ok, "round trip");
         Assert (abs (X.Value - 2.5) <= 1.0E-3, "round trip value");
         Invalid_Input_Checks;
      end Round_Trip;

      procedure Replay (Strict : Boolean) is
         File : Ada.Text_IO.File_Type;
         Rows : Natural := 0;
      begin
         if not Strict then
            Round_Trip;
            return;
         end if;
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Data_Path);
         while not Ada.Text_IO.End_Of_File (File) loop
            declare
               Line : constant String := Ada.Text_IO.Get_Line (File);
            begin
               if Line'Length > 0
                 and then Line (Line'First) /= '#'
                 and then Line (Line'First .. Line'First + 4)
                          /= "kind" & ASCII.HT
               then
                  declare
                     Fd : constant Fields := Split (Line);
                  begin
                     if Strict then
                        Value_Row
                          (To_String (Fd (1)),
                           Curve_Of (To_String (Fd (2))),
                           Fd);
                        Rows := Rows + 1;
                     end if;
                  end;
               end if;
            end;
         end loop;
         Ada.Text_IO.Close (File);
         if Strict then
            Assert (Rows > 0, "no rows");
            Invalid_Input_Checks;
         else
            Round_Trip;
         end if;
      end Replay;
   end Checks;

   package Long_Checks is new Checks (Long_Float);
   package Float_Checks is new Checks (Float);

   procedure Long_Calibration (T : in out Fixture) is
      pragma Unreferenced (T);
   begin
      Long_Checks.Replay (True);
   end Long_Calibration;

   procedure Float_Calibration (T : in out Fixture) is
      pragma Unreferenced (T);
   begin
      Float_Checks.Replay (False);
   end Float_Calibration;
end Check_Calibration;
