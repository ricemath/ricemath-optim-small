with Fixture_Tables;
with Fixture_Replay;
with Ricemath_Optim_Small;
with Ricemath_Optim_Small.Generic_Floats;
with Ricemath_Optim_Small.Generic_Linalg;
with Ricemath_Optim_Small.Generic_Lm;

package body Check_Lm is
   use Fixture_Tables;
   use Ricemath_Optim_Small;
   generic
      type Real is digits <>;
   package Checks is
      procedure Run (T : in out Fixture);
   end Checks;
   package body Checks is
      package F is new Ricemath_Optim_Small.Generic_Floats (Real);
      package R is new Fixture_Replay (Real);
      package L is new Ricemath_Optim_Small.Generic_Linalg (Real, R.Types);
      package M is new Ricemath_Optim_Small.Generic_Lm (Real, R.Types, L);
      type Problem is (Rosen_Ls, Exp_Fit, Quad_Fit, Circle);
      Current : Problem := Rosen_Ls;
      --  The data of the fixture problems, as in the generator mirror.
      Exp_Y  : constant array (0 .. 7) of Long_Float :=
        [2.05, 1.18, 0.75, 0.43, 0.29, 0.15, 0.10, 0.06];
      Quad_Y : constant array (0 .. 5) of Long_Float :=
        [1.1, 1.9, 3.2, 4.8, 7.1, 9.9];
      Px     : constant array (0 .. 5) of Long_Float :=
        [4.0, 3.1, 1.0, -1.9, -2.1, 1.2];
      Py     : constant array (0 .. 5) of Long_Float :=
        [2.1, 4.2, 5.0, 2.9, 0.8, -1.0];
      function Count (P : Problem) return Natural
      is (case P is
            when Rosen_Ls => 2,
            when Exp_Fit  => 8,
            when Quad_Fit | Circle => 6);
      procedure Res (X : L.Vector; Rv : out L.Vector);
      procedure Res (X : L.Vector; Rv : out L.Vector) is
      begin
         for K in Rv'Range loop
            declare
               T : constant Real := Real (K);
            begin
               case Current is
                  when Rosen_Ls =>
                     Rv (0) := 10.0 * (X (1) - X (0) * X (0));
                     Rv (1) := 1.0 - X (0);

                  when Exp_Fit =>
                     Rv (K) := X (0) * F.Exp (X (1) * T) - Real (Exp_Y (K));

                  when Quad_Fit =>
                     Rv (K) := X (0) + T * (X (1) + T * X (2)) - Real (Quad_Y (K));

                  when Circle =>
                     declare
                        Dx : constant Real := Real (Px (K)) - X (0);
                        Dy : constant Real := Real (Py (K)) - X (1);
                     begin
                        Rv (K) := F.Sqrt (Dx * Dx + Dy * Dy) - X (2);
                     end;
               end case;
            end;
         end loop;
      end Res;
      procedure Jac (X : L.Vector; J : out L.Vector);
      procedure Jac (X : L.Vector; J : out L.Vector) is
         N : constant Natural := X'Length;
      begin
         if Current = Rosen_Ls then
            J (0 .. 3) := [-20.0 * X (0), 10.0, -1.0, 0.0];
            return;
         end if;
         for K in 0 .. Count (Current) - 1 loop
            declare
               T  : constant Real := Real (K);
               E  : constant Real := F.Exp (X (1) * T);
               Dx : constant Real := Real (Px (K)) - X (0);
               Dy : constant Real := Real (Py (K)) - X (1);
               D  : constant Real := F.Sqrt (Dx * Dx + Dy * Dy);
            begin
               case Current is
                  when Exp_Fit  =>
                     J (K * N .. K * N + 1) := [E, X (0) * T * E];

                  when Quad_Fit =>
                     J (K * N .. K * N + 2) := [1.0, T, T * T];

                  when others   =>
                     J (K * N .. K * N + 2) := [-Dx / D, -Dy / D, -1.0];
               end case;
            end;
         end loop;
      end Jac;
      function List (Text : String) return L.Vector is
         V     : L.Vector (0 .. 2);
         N     : Natural := 0;
         First : Positive := Text'First;
      begin
         for I in Text'First .. Text'Last + 1 loop
            if I > Text'Last or else Text (I) = ',' then
               V (N) := Real (Number (Text (First .. I - 1)));
               N := N + 1;
               First := I + 1;
            end if;
         end loop;
         return V (0 .. N - 1);
      end List;
      function Run_Row (C : Row) return R.Outcome is
         Variant : constant String := Field (C, 3);
         Start   : constant L.Vector := List (Field (C, X0));
         X       : L.Vector :=
           Start (0 .. (if Variant = "empty_x" then -1 else Start'Last));
         Mm      : constant Natural := Natural'Value (Field (C, 10));
         O       : Types_Options := R.Types.Default_Options;
         Lost    : constant Natural := (if Variant = "short_work" then 1 else 0);
         W       : constant L.Vector
           (0 .. Natural (M.Work_Len (Mm, X'Length)) - 1 - Lost) :=
           [others => 0.0];
      begin
         Current := Problem'Value (Field (C, Problem));
         if Field (C, 7) /= "-" then
            O.Xtol_Abs := Real (Number (C, 7));
            O.Xtol_Rel := O.Xtol_Abs;
         end if;
         if Field (C, 8) /= "-" then
            O.Ftol_Abs := Real (Number (C, 8));
            O.Ftol_Rel := O.Ftol_Abs;
         end if;
         if Field (C, 9) /= "-" then
            O.Max_Evals := Count'Value (Field (C, 9));
         end if;
         declare
            Fit : constant M.Fit_Result :=
              (if Field (C, Func) = "levenberg_marquardt_fd"
               then M.Levenberg_Marquardt_FD (Res'Access, X, Mm, O, W)
               else M.Levenberg_Marquardt (Res'Access, Jac'Access, X, Mm, O, W));
            Got : R.Outcome (X'Length + 1);
         begin
            Got.Has_Error := not Fit.Ok;
            if Fit.Ok then
               Got.Values := R.Vector (X) & Fit.Item.Value;
               Got.Has_Evals := True;
               Got.Evals := Fit.Item.Evaluations;
            else
               Got.Error := Fit.Error;
            end if;
            return Got;
         end;
      end Run_Row;
   begin
      null;
   end Checks;
