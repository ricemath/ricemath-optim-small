with Ricemath_Optim_Small.Generic_Floats;
with Ricemath_Optim_Small.Generic_Options;

package body Ricemath_Optim_Small.Generic_Odr is
   package F is new Ricemath_Optim_Small.Generic_Floats (Real);
   package O is new Ricemath_Optim_Small.Generic_Options (Real, Types);
   Max_P    : constant := 32;
   Max_M    : constant := 8;
   Max_Q    : constant := 8;
   Inner    : constant := 50;
   function Odr_Work_Len (N, P, M, Q : Natural) return Long_Long_Integer
   is (Long_Long_Integer'Min
         (Long_Long_Integer (N)
          * Long_Long_Integer (M)
          + 2 * Long_Long_Integer (P) * Long_Long_Integer (P)
          + 4 * Long_Long_Integer (P)
          + Long_Long_Integer (M) * Long_Long_Integer (M)
          + 2 * Long_Long_Integer (Q) * Long_Long_Integer (Q)
          + 3 * Long_Long_Integer (M) * Long_Long_Integer (Q)
          + 2 * Long_Long_Integer (Q) * Long_Long_Integer (P)
          + 3 * Long_Long_Integer (Q)
          + 2 * Long_Long_Integer (M),
          Long_Long_Integer (Integer'Last)));
   --  The shape of a problem; the arrays are passed beside it.
   type Prob is record
      N, M, Q, P : Natural;
      Full       : Boolean;
      Implicit   : Boolean;
   end record;
   function Bad (Name, Reason : String) return L.Status
   is (Ok => False, Error => Types.Invalid (Name, Reason));
   function Finite (V : Vector) return Boolean;
   function Finite (V : Vector) return Boolean is
   begin
      return (for all E of V => F.Is_Finite (E));
   end Finite;
   function Finite_Nonneg (V : Vector; Len : Natural) return Boolean;
   function Finite_Nonneg (V : Vector; Len : Natural) return Boolean is
   begin
      return
        V'Length = Len
        and then (for all E of V => F.Is_Finite (E) and then E >= F.Zero);
   end Finite_Nonneg;
   --  The checks of the data, in the order of the Rust code.
   function Check_Data (Pr : Prob; X, Y, Sx, Sy, Cv : Vector) return L.Status;
   function Check_Data (Pr : Prob; X, Y, Sx, Sy, Cv : Vector) return L.Status
   is
      Side : constant Natural := Pr.M + Pr.Q;
   begin
      if X'Length /= Pr.N * Pr.M or else not Finite (X) then
         return Bad ("x", "must have n m finite values");
      end if;
      if not Pr.Implicit
        and then (Y'Length /= Pr.N * Pr.Q or else not Finite (Y))
      then
         return Bad ("y", "must have n q finite values");
      end if;
      if not Pr.Full then
         if not Finite_Nonneg (Sx, Pr.N * Pr.M) then
            return Bad ("sigma_x", "must have n m finite values, at least 0");
         end if;
         if not Pr.Implicit and then not Finite_Nonneg (Sy, Pr.N * Pr.Q) then
            return Bad ("sigma_y", "must have n q finite values, at least 0");
         end if;
         return (Ok => True);
      end if;
      declare
         Diag_Ok : Boolean := True;
      begin
         if Cv'Length = Pr.N * Side * Side then
            for R in 0 .. Pr.N * Side - 1 loop
               Diag_Ok := Diag_Ok and then Cv (R * Side + R mod Side) >= 0.0;
            end loop;
         end if;
         if Cv'Length /= Pr.N * Side * Side
           or else not Finite (Cv)
           or else not Diag_Ok
         then
            return
              Bad
                ("cov",
                 "must have n (m+q)^2 finite values, diagonal at least 0");
         end if;
      end;
      return (Ok => True);
   end Check_Data;
   function Check_Limits
     (P : Natural; Fixed : Flags; Lower, Upper : Vector) return L.Status;
   function Check_Limits
     (P : Natural; Fixed : Flags; Lower, Upper : Vector) return L.Status is
   begin
      if Fixed'Length /= 0 and then Fixed'Length /= P then
         return Bad ("fixed", "must have p values");
      end if;
      if Lower'Length /= 0
        and then (Lower'Length /= P
                  or else (for some E of Lower => F.Is_Nan (E)))
      then
         return Bad ("lower", "must have p values, none NaN");
      end if;
      if Upper'Length /= 0
        and then (Upper'Length /= P
                  or else (for some E of Upper => F.Is_Nan (E)))
      then
         return Bad ("upper", "must have p values, none NaN");
      end if;
      if Lower'Length = P and then Upper'Length = P then
         for I in 0 .. P - 1 loop
            if Lower (I) > Upper (I) then
               return Bad ("lower", "must not exceed upper");
            end if;
         end loop;
      end if;
      return (Ok => True);
   end Check_Limits;
   function Check
     (Pr                 : Prob;
      X, Y, Sx, Sy, Cv   : Vector;
      Beta               : Vector;
      Shift_Len, Cov_Len : Natural;
      Fixed              : Flags;
      Lower, Upper       : Vector;
      Options            : Types.Options_Type;
      Work_Length        : Natural) return L.Status;
   function Check
     (Pr                 : Prob;
      X, Y, Sx, Sy, Cv   : Vector;
      Beta               : Vector;
      Shift_Len, Cov_Len : Natural;
      Fixed              : Flags;
      Lower, Upper       : Vector;
      Options            : Types.Options_Type;
      Work_Length        : Natural) return L.Status
   is
      V : Types.Result;
      D : L.Status;
   begin
      if Pr.P < 1 or else Pr.P > Max_P then
         return Bad ("beta", "must have 1 to 32 values");
      elsif Pr.M < 1 or else Pr.M > Max_M then
         return Bad ("m", "must be 1 to 8");
      elsif Pr.Q < 1 or else Pr.Q > Max_Q then
         return Bad ("q", "must be 1 to 8");
      elsif Pr.N = 0 or else Pr.N * Pr.Q < Pr.P then
         return Bad ("n", "must give n q >= p");
      end if;
      D := Check_Data (Pr, X, Y, Sx, Sy, Cv);
      if not D.Ok then
         return D;
      end if;
      if not Finite (Beta) then
         return Bad ("beta", "must be finite");
      elsif Shift_Len < Pr.N * Pr.M then
         return Bad ("delta", "must have n m values");
      elsif Cov_Len < Pr.P * Pr.P then
         return Bad ("cov", "must have p p values");
      end if;
      D := Check_Limits (Pr.P, Fixed, Lower, Upper);
      if not D.Ok then
         return D;
      end if;
      V := O.Validate (Options);
      if not V.Ok then
         return (Ok => False, Error => V.Error);
      end if;
      if Long_Long_Integer (Work_Length)
        < Odr_Work_Len (Pr.N, Pr.P, Pr.M, Pr.Q)
      then
         return Bad ("work", "shorter than odr_work_len");
      end if;
      return (Ok => True);
   end Check;
   procedure No_Deriv (X, Beta : Vector; G, Xd : out Vector);
   procedure No_Deriv (X, Beta : Vector; G, Xd : out Vector) is
   begin
      G := [others => F.Zero];
      Xd := [others => F.Zero];
      pragma Unreferenced (X, Beta);
   end No_Deriv;
   function Fixed_At (Fixed : Flags; I : Natural) return Boolean
   is (Fixed'Length /= 0 and then Fixed (I));
   function Bound_At (Bound : Vector; I : Natural; Default : Real) return Real
   is (if Bound'Length /= 0 then Bound (I) else Default);
   function Frozen_At
     (Fixed : Flags; Lower, Upper : Vector; I : Natural; B, Gi : Real)
      return Boolean
   is (Fixed_At (Fixed, I)
       or else (B <= Bound_At (Lower, I, -F.Infinity) and then Gi < F.Zero)
       or else (B >= Bound_At (Upper, I, F.Infinity) and then Gi > F.Zero));
   --  The fit. Use_FD takes the derivatives by forward differences.
   function Run
     (Pr               : Prob;
      Model            : Model_Access;
      Deriv            : Deriv_Access;
      Use_FD           : Boolean;
      X, Y, Sx, Sy, Cv : Vector;
      Fixed            : Flags;
      Lower, Upper     : Vector;
      Beta             : in out Vector;
      Shift            : out Vector;
      Cov              : out Vector;
      Options          : Types.Options_Type;
      Work             : Vector) return Fit_Result;
   function Run
     (Pr               : Prob;
      Model            : Model_Access;
      Deriv            : Deriv_Access;
      Use_FD           : Boolean;
      X, Y, Sx, Sy, Cv : Vector;
      Fixed            : Flags;
      Lower, Upper     : Vector;
      Beta             : in out Vector;
      Shift            : out Vector;
      Cov              : out Vector;
      Options          : Types.Options_Type;
      Work             : Vector) return Fit_Result
   is
      Chk : constant L.Status :=
        Check
          (Pr,
           X,
           Y,
           Sx,
           Sy,
           Cv,
           Beta,
           Shift'Length,
           Cov'Length,
           Fixed,
           Lower,
           Upper,
           Options,
           Work'Length);
   begin
      if not Chk.Ok then
         return (Ok => False, Error => Chk.Error);
      end if;
      declare
         N                                      : constant Natural := Pr.N;
         M                                      : constant Natural := Pr.M;
         Q                                      : constant Natural := Pr.Q;
         P                                      : constant Natural := Pr.P;
         Sxx                                    : Vector (0 .. M * M - 1);
         Syy                                    : Vector (0 .. Q * Q - 1);
         Sxy                                    : Vector (0 .. M * Q - 1);
         Xd                                     : Vector (0 .. Q * M - 1);
         Gm                                     : Vector (0 .. Q * P - 1);
         Wg                                     : Vector (0 .. Q * P - 1);
         Om                                     : Vector (0 .. Q * Q - 1);
         U, V, Fv                               : Vector (0 .. Q - 1);
         Xt, Dn                                 : Vector (0 .. M - 1);
         K                                      : Vector (0 .. M * Q - 1);
         A, Lm                                  : Vector (0 .. P * P - 1);
         G, Step, Bt, Rhs                       : Vector (0 .. P - 1);
         Dtrial                                 : Vector (0 .. N * M - 1);
         Evals                                  : Count := 0;
         Free                                   : Natural := P;
         function Is_Fixed (I : Natural) return Boolean
         is (Fixed_At (Fixed, I));
         function Lo (I : Natural) return Real
         is (Bound_At (Lower, I, -F.Infinity));
         function Hi (I : Natural) return Real
         is (Bound_At (Upper, I, F.Infinity));
         function Frozen (I : Natural; B, Gi : Real) return Boolean
         is (Frozen_At (Fixed, Lower, Upper, I, B, Gi));
         function Clamp (I : Natural; Val : Real) return Real
         is (F.Min (F.Max (Val, Lo (I)), Hi (I)));
         procedure Fill_Cov (I : Natural);
         procedure Fill_Cov (I : Natural) is
            Side : constant Natural := M + Q;
            Base : constant Natural := I * Side * Side;
         begin
            if not Pr.Full then
               Sxx := [others => F.Zero];
               Syy := [others => F.Zero];
               Sxy := [others => F.Zero];
               for C in 0 .. M - 1 loop
                  Sxx (C * M + C) := Sx (I * M + C) * Sx (I * M + C);
               end loop;
               for B in 0 .. Q - 1 loop
                  if not Pr.Implicit then
                     Syy (B * Q + B) := Sy (I * Q + B) * Sy (I * Q + B);
                  end if;
               end loop;
            else
               for C in 0 .. M - 1 loop
                  for D in 0 .. M - 1 loop
                     Sxx (C * M + D) := Cv (Base + C * Side + D);
                  end loop;
                  for B in 0 .. Q - 1 loop
                     Sxy (C * Q + B) := Cv (Base + C * Side + M + B);
                  end loop;
               end loop;
               for B in 0 .. Q - 1 loop
                  for D in 0 .. Q - 1 loop
                     Syy (B * Q + D) := Cv (Base + (M + B) * Side + M + D);
                  end loop;
               end loop;
            end if;
         end Fill_Cov;
         --  K = Sxx X' - Sxy and the factor of Omega.
         procedure Build_Omega (I : Natural; S : out L.Status);
         procedure Build_Omega (I : Natural; S : out L.Status) is
            T : Real;
         begin
            for C in 0 .. M - 1 loop
               for B in 0 .. Q - 1 loop
                  T := -Sxy (C * Q + B);
                  for D in 0 .. M - 1 loop
                     T := T + Sxx (C * M + D) * Xd (B * M + D);
                  end loop;
                  K (C * Q + B) := T;
               end loop;
            end loop;
            for B in 0 .. Q - 1 loop
               for D in 0 .. Q - 1 loop
                  T := Syy (B * Q + D);
                  for C in 0 .. M - 1 loop
                     T := T + Xd (B * M + C) * K (C * Q + D);
                     T := T - Xd (D * M + C) * Sxy (C * Q + B);
                  end loop;
                  Om (B * Q + D) := T;
               end loop;
            end loop;
            L.Cholesky_Factor (Om, Q, S);
            if not S.Ok then
               S :=
                 (Ok    => False,
                  Error => (Kind => Not_Positive_Definite, Column => I));
            end if;
         end Build_Omega;
         procedure Fd_Deriv (Xv, Bv : Vector; Gv, Xdv : out Vector);
         procedure Fd_Deriv (Xv, Bv : Vector; Gv, Xdv : out Vector) is
            W     : constant Natural := M + P;
            Xs    : Vector (0 .. M - 1) := Xv;
            Bs    : Vector (0 .. P - 1) := Bv;
            R0    : Vector (0 .. Q - 1);
            Wk    : Vector (0 .. Q - 1);
            Jac   : Vector (0 .. Q * W - 1);
            H0    : constant Real := F.Sqrt (F.Epsilon);
            H, Zj : Real;
         begin
            Model.all (Xs, Bs, R0);
            for J in 0 .. W - 1 loop
               if J < M then
                  Zj := Xs (J);
               else
                  Zj := Bs (J - M);
               end if;
               H := H0 * F.Absolute (Zj);
               if H = F.Zero then
                  H := H0;
               end if;
               if J < M then
                  Xs (J) := Zj + H;
                  H := Xs (J) - Zj;
               else
                  Bs (J - M) := Zj + H;
                  H := Bs (J - M) - Zj;
               end if;
               Model.all (Xs, Bs, Wk);
               if J < M then
                  Xs (J) := Zj;
               else
                  Bs (J - M) := Zj;
               end if;
               if not Finite (Wk) then
                  Gv := [others => F.NaN];
                  return;
               end if;
               for B in 0 .. Q - 1 loop
                  Jac (B * W + J) := (Wk (B) - R0 (B)) / H;
               end loop;
            end loop;
            for B in 0 .. Q - 1 loop
               for C in 0 .. M - 1 loop
                  Xdv (B * M + C) := Jac (B * W + C);
               end loop;
               for J in 0 .. P - 1 loop
                  Gv (B * P + J) := Jac (B * W + M + J);
               end loop;
            end loop;
         end Fd_Deriv;
         procedure Linearize (I : Natural; Bv, Dv : Vector; S : out L.Status);
         procedure Linearize (I : Natural; Bv, Dv : Vector; S : out L.Status)
         is
            T, Yv : Real;
         begin
            for C in 0 .. M - 1 loop
               Xt (C) := X (I * M + C) + Dv (C);
            end loop;
            Model.all (Xt, Bv, Fv);
            if Use_FD then
               Fd_Deriv (Xt, Bv, Gm, Xd);
            else
               Deriv.all (Xt, Bv, Gm, Xd);
            end if;
            Evals := Evals + 1;
            if not (Finite (Fv) and then Finite (Gm) and then Finite (Xd)) then
               S :=
                 (Ok    => False,
                  Error =>
                    (Kind => Non_Finite_Value, NF_Evaluations => Evals));
               return;
            end if;
            for B in 0 .. Q - 1 loop
               Yv := (if Pr.Implicit then F.Zero else Y (I * Q + B));
               T := Yv - Fv (B);
               for C in 0 .. M - 1 loop
                  T := T + Xd (B * M + C) * Dv (C);
               end loop;
               U (B) := T;
               V (B) := T;
            end loop;
            Build_Omega (I, S);
            if S.Ok then
               L.Cholesky_Solve (Om, Q, V, S);
            end if;
         end Linearize;
         procedure Point_Solve
           (I   : Natural;
            Bv  : Vector;
            Dv  : in out Vector;
            Sum : out Real;
            S   : out L.Status);
         procedure Point_Solve
           (I   : Natural;
            Bv  : Vector;
            Dv  : in out Vector;
            Sum : out Real;
            S   : out L.Status)
         is
            Tol  : constant Real := F.Epsilon * 16.0;
            Same : Boolean;
            T    : Real;
         begin
            Sum := F.Zero;
            for Rep in 1 .. Inner loop
               Linearize (I, Bv, Dv, S);
               if not S.Ok then
                  return;
               end if;
               Same := True;
               for C in 0 .. M - 1 loop
                  T := F.Zero;
                  for B in 0 .. Q - 1 loop
                     T := T + K (C * Q + B) * V (B);
                  end loop;
                  Dn (C) := T;
                  Same :=
                    Same
                    and then F.Absolute (T - Dv (C))
                             <= Tol
                                * (F.Absolute (X (I * M + C))
                                   + F.Absolute (T));
               end loop;
               for C in 0 .. M - 1 loop
                  Dv (C) := Dn (C);
               end loop;
               exit when Same;
            end loop;
            Linearize (I, Bv, Dv, S);
            if not S.Ok then
               return;
            end if;
            for B in 0 .. Q - 1 loop
               Sum := Sum + U (B) * V (B);
            end loop;
         end Point_Solve;
         procedure Accumulate;
         procedure Accumulate is
            Col : Vector (0 .. Q - 1);
            S   : L.Status;
         begin
            for J in 0 .. P - 1 loop
               for B in 0 .. Q - 1 loop
                  Col (B) := Gm (B * P + J);
               end loop;
               L.Cholesky_Solve (Om, Q, Col, S);
               if S.Ok then
                  for B in 0 .. Q - 1 loop
                     Wg (B * P + J) := Col (B);
                  end loop;
               end if;
            end loop;
            for J in 0 .. P - 1 loop
               for C in 0 .. P - 1 loop
                  for B in 0 .. Q - 1 loop
                     A (J * P + C) :=
                       A (J * P + C) + Gm (B * P + J) * Wg (B * P + C);
                  end loop;
               end loop;
               for B in 0 .. Q - 1 loop
                  G (J) := G (J) + Gm (B * P + J) * V (B);
               end loop;
            end loop;
         end Accumulate;
         --  S over all points at Bv; with Acc also A and g.
         procedure Total
           (Bv  : Vector;
            Dv  : in out Vector;
            Acc : Boolean;
            Sum : out Real;
            S   : out L.Status);
         procedure Total
           (Bv  : Vector;
            Dv  : in out Vector;
            Acc : Boolean;
            Sum : out Real;
            S   : out L.Status)
         is
            Part : Real;
            Row  : Vector (0 .. M - 1);
         begin
            if Acc then
               A := [others => F.Zero];
               G := [others => F.Zero];
            end if;
            Sum := F.Zero;
            S := (Ok => True);
            for I in 0 .. N - 1 loop
               Fill_Cov (I);
               Row := Dv (I * M .. I * M + M - 1);
               Point_Solve (I, Bv, Row, Part, S);
               Dv (I * M .. I * M + M - 1) := Row;
               if not S.Ok then
                  return;
               end if;
               Sum := Sum + Part;
               if Acc then
                  Accumulate;
               end if;
            end loop;
         end Total;
         function Damped_Step (Lambda : Real) return Boolean;
         function Damped_Step (Lambda : Real) return Boolean is
            Fz : Boolean;
            S  : L.Status;
            V2 : Real;
         begin
            for I in 0 .. P - 1 loop
               Fz := Frozen (I, Beta (I), G (I));
               for J in 0 .. P - 1 loop
                  if Fz or else Frozen (J, Beta (J), G (J)) then
                     V2 := (if I = J then F.One else F.Zero);
                  elsif I = J then
                     V2 := A (I * P + J) * (F.One + Lambda);
                  else
                     V2 := A (I * P + J);
                  end if;
                  Lm (I * P + J) := V2;
               end loop;
               Rhs (I) := (if Fz then F.Zero else G (I));
            end loop;
            L.Cholesky_Factor (Lm, P, S);
            if not S.Ok then
               return False;
            end if;
            Step := Rhs;
            L.Cholesky_Solve (Lm, P, Step, S);
            return S.Ok;
         end Damped_Step;
         procedure Finish_Cov;
         procedure Finish_Cov is
            S  : L.Status;
            Ok : Boolean;
         begin
            for I in 0 .. P - 1 loop
               for J in 0 .. P - 1 loop
                  if not Is_Fixed (I) and then not Is_Fixed (J) then
                     Lm (I * P + J) := A (I * P + J);
                  elsif I = J then
                     Lm (I * P + J) := F.One;
                  else
                     Lm (I * P + J) := F.Zero;
                  end if;
               end loop;
            end loop;
            L.Cholesky_Factor (Lm, P, S);
            Ok := S.Ok;
            if Ok then
               L.Cholesky_Inverse (Lm, P, Cov (0 .. P * P - 1), S);
               Ok := S.Ok;
            end if;
            for I in 0 .. P - 1 loop
               for J in 0 .. P - 1 loop
                  if not Ok then
                     Cov (I * P + J) := F.NaN;
                  elsif Is_Fixed (I) or else Is_Fixed (J) then
                     Cov (I * P + J) := F.Zero;
                  end if;
               end loop;
            end loop;
         end Finish_Cov;
         function Free_Gradient_Max return Real;
         function Free_Gradient_Max return Real is
            R : Real := F.Zero;
         begin
            for I in 0 .. P - 1 loop
               if not Frozen (I, Beta (I), G (I)) then
                  R := F.Max (R, F.Absolute (G (I)));
               end if;
            end loop;
            return R;
         end Free_Gradient_Max;
         function Count_Free return Natural;
         function Count_Free return Natural is
            R : Natural := P;
         begin
            for I in 0 .. P - 1 loop
               if Is_Fixed (I) then
                  R := R - 1;
               end if;
            end loop;
            return R;
         end Count_Free;
         procedure Trial_Point (Bm, Sm : out Real);
         procedure Trial_Point (Bm, Sm : out Real) is
         begin
            Bm := F.Zero;
            Sm := F.Zero;
            for I in 0 .. P - 1 loop
               Bm := F.Max (Bm, F.Absolute (Beta (I)));
            end loop;
            for I in 0 .. P - 1 loop
               Bt (I) := Clamp (I, Beta (I) + Step (I));
               Sm := F.Max (Sm, F.Absolute (Bt (I) - Beta (I)));
            end loop;
         end Trial_Point;
         Sum, Lambda, Sn, Bmax, Smax, Gmax, Ten : Real;
         Iterations                             : Count := 0;
         Stop                                   : Stop_Kind;
         S                                      : L.Status;
         Small, Done                            : Boolean;
      begin
         Free := Count_Free;
         Ten := 10.0;
         Cov := [others => F.Zero];
         Shift := [others => F.Zero];
         Dtrial := [others => F.Zero];
         for I in 0 .. P - 1 loop
            Beta (I) := Clamp (I, Beta (I));
         end loop;
         declare
            Dl : Vector (0 .. N * M - 1) := [others => F.Zero];
         begin
            Total (Beta, Dl, True, Sum, S);
            if not S.Ok then
               return (Ok => False, Error => S.Error);
            end if;
            if not F.Is_Finite (Sum) then
               return
                 (Ok    => False,
                  Error =>
                    (Kind => Non_Finite_Value, NF_Evaluations => Evals));
            end if;
            Lambda := 1.0E-3;
            Stop := Tolerance;
            loop
               Gmax := Free_Gradient_Max;
               if Gmax <= Options.Gtol then
                  Stop := Gradient;
                  exit;
               end if;
               if Iterations >= Options.Max_Iter
                 or else Evals >= Options.Max_Evals
               then
                  return
                    (Ok    => False,
                     Error =>
                       (Kind           => Iteration_Limit,
                        X              => F.NaN,
                        Value          => Sum,
                        IL_Iterations  => Iterations,
                        IL_Evaluations => Evals));
               end if;
               Iterations := Iterations + 1;
               Done := False;
               if not Damped_Step (Lambda) then
                  Lambda := Lambda * Ten;
               else
                  Trial_Point (Bmax, Smax);
                  if Smax <= Options.Xtol_Abs + Options.Xtol_Rel * Bmax then
                     Stop := Small_Step;
                     exit;
                  end if;
                  Dtrial := Dl;
                  Total (Bt, Dtrial, False, Sn, S);
                  if not S.Ok or else not F.Is_Finite (Sn) then
                     Sn := F.Infinity;
                  end if;
                  if Sn > Sum then
                     Lambda := Lambda * Ten;
                     if Lambda > 1.0E30 then
                        Stop := Tolerance;
                        Done := True;
                     end if;
                  else
                     Small :=
                       Sum - Sn
                       <= Options.Ftol_Abs
                          + Options.Ftol_Rel * F.Absolute (Sum);
                     Beta := Bt;
                     Dl := Dtrial;
                     Sum := Sn;
                     Lambda := F.Max (Lambda / Ten, 1.0E-30);
                     Total (Beta, Dl, True, Sn, S);
                     if not S.Ok then
                        return (Ok => False, Error => S.Error);
                     end if;
                     if Small then
                        Stop := Tolerance;
                        Done := True;
                     end if;
                  end if;
               end if;
               exit when Done;
            end loop;
            Shift (0 .. N * M - 1) := Dl;
         end;
         Finish_Cov;
         return
           (Ok   => True,
            Item =>
              (S           => Sum,
               Dof         => N * Q - Free,
               Scale       =>
                 (if N * Q - Free = 0
                  then F.NaN
                  else Sum / F.From_Len (Long_Long_Integer (N * Q - Free))),
               Iterations  => Iterations,
               Evaluations => Evals,
               Stop        => Stop));
      end;
   end Run;
   No_Flags : constant Flags (0 .. -1) := [];
   No_Vec   : constant Vector (0 .. -1) := [];
   function Prob_Of (N, M, Q, P : Natural; Imp : Boolean) return Prob
   is (N        => N,
       M        => M,
       Q        => (if Imp then 1 else Q),
       P        => P,
       Full     => False,
       Implicit => Imp);
   function Odr_Fit
     (Model                  : Model_Access;
      Deriv                  : Deriv_Access;
      N, M, Q                : Natural;
      X, Y, Sigma_X, Sigma_Y : Vector;
      Beta                   : in out Vector;
      Shift                  : out Vector;
      Cov                    : out Vector;
      Options                : Types.Options_Type;
      Work                   : Vector) return Fit_Result is
   begin
      return
        Run
          (Prob_Of (N, M, Q, Beta'Length, False),
           Model,
           Deriv,
           False,
           X,
           Y,
           Sigma_X,
           Sigma_Y,
           No_Vec,
           No_Flags,
           No_Vec,
           No_Vec,
           Beta,
           Shift,
           Cov,
           Options,
           Work);
   end Odr_Fit;
   function Odr_Fit_Cov
     (Model        : Model_Access;
      Deriv        : Deriv_Access;
      N, M, Q      : Natural;
      X, Y, Blocks : Vector;
      Beta         : in out Vector;
      Shift        : out Vector;
      Cov          : out Vector;
      Options      : Types.Options_Type;
      Work         : Vector) return Fit_Result
   is
      Pr : constant Prob :=
        (N        => N,
         M        => M,
         Q        => Q,
         P        => Beta'Length,
         Full     => True,
         Implicit => False);
   begin
      return
        Run
          (Pr,
           Model,
           Deriv,
           False,
           X,
           Y,
           No_Vec,
           No_Vec,
           Blocks,
           No_Flags,
           No_Vec,
           No_Vec,
           Beta,
           Shift,
           Cov,
           Options,
           Work);
   end Odr_Fit_Cov;
   function Odr_Fit_FD
     (Model                  : Model_Access;
      N, M, Q                : Natural;
      X, Y, Sigma_X, Sigma_Y : Vector;
      Beta                   : in out Vector;
      Shift                  : out Vector;
      Cov                    : out Vector;
      Options                : Types.Options_Type;
      Work                   : Vector) return Fit_Result is
   begin
      return
        Run
          (Prob_Of (N, M, Q, Beta'Length, False),
           Model,
           No_Deriv'Access,
           True,
           X,
           Y,
           Sigma_X,
           Sigma_Y,
           No_Vec,
           No_Flags,
           No_Vec,
           No_Vec,
           Beta,
           Shift,
           Cov,
           Options,
           Work);
   end Odr_Fit_FD;
   function Odr_Fit_Implicit
     (Model                  : Model_Access;
      Deriv                  : Deriv_Access;
      N, M, Q                : Natural;
      X, Y, Sigma_X, Sigma_Y : Vector;
      Beta                   : in out Vector;
      Shift                  : out Vector;
      Cov                    : out Vector;
      Options                : Types.Options_Type;
      Work                   : Vector) return Fit_Result is
   begin
      return
        Run
          (Prob_Of (N, M, Q, Beta'Length, True),
           Model,
           Deriv,
           False,
           X,
           Y,
           Sigma_X,
           Sigma_Y,
           No_Vec,
           No_Flags,
           No_Vec,
           No_Vec,
           Beta,
           Shift,
           Cov,
           Options,
           Work);
   end Odr_Fit_Implicit;
   function Odr_Fixed
     (Model                  : Model_Access;
      Deriv                  : Deriv_Access;
      N, M, Q                : Natural;
      X, Y, Sigma_X, Sigma_Y : Vector;
      Fixed                  : Flags;
      Lower, Upper           : Vector;
      Beta                   : in out Vector;
      Shift                  : out Vector;
      Cov                    : out Vector;
      Options                : Types.Options_Type;
      Work                   : Vector) return Fit_Result is
   begin
      return
        Run
          (Prob_Of (N, M, Q, Beta'Length, False),
           Model,
           Deriv,
           False,
           X,
           Y,
           Sigma_X,
           Sigma_Y,
           No_Vec,
           Fixed,
           Lower,
           Upper,
           Beta,
           Shift,
           Cov,
           Options,
           Work);
   end Odr_Fixed;
   function C_Pow (X, Y : Long_Float) return Long_Float;
   pragma Import (C, C_Pow, "pow");
   procedure Model_Value
     (Model : Natural; Point, B : Vector; Out_V : out Vector);
   procedure Model_Value
     (Model : Natural; Point, B : Vector; Out_V : out Vector)
   is
      V : Real := 0.0;
   begin
      case Model is
         when 0 | 1  =>
            for K in reverse B'Range loop
               V := V * Point (0) + B (K);
            end loop;

         when 2      =>
            V := B (0) * F.Exp (B (1) * Point (0));

         when 3      =>
            V :=
              B (0)
              * Real (C_Pow (Long_Float (Point (0)), Long_Float (B (1))));

         when others =>
            V :=
              (Point (0) - B (0))
              * (Point (0) - B (0))
              + (Point (1) - B (1)) * (Point (1) - B (1))
              - B (2) * B (2);
      end case;
      Out_V := [others => V];
   end Model_Value;
   procedure Model_Deriv
     (Model : Natural; Point, B : Vector; G, Xd : out Vector);
   procedure Model_Deriv
     (Model : Natural; Point, B : Vector; G, Xd : out Vector)
   is
      V : Real := 1.0;
   begin
      G := [others => 0.0];
      Xd := [others => 0.0];
      case Model is
         when 0 | 1  =>
            for K in G'Range loop
               G (K) := V;
               V := V * Point (0);
            end loop;
            for K in reverse 1 .. B'Last loop
               Xd (0) := Xd (0) * Point (0) + Real (K) * B (K);
            end loop;

         when 2      =>
            V := F.Exp (B (1) * Point (0));
            G (0) := V;
            G (1) := B (0) * Point (0) * V;
            Xd (0) := B (0) * B (1) * V;

         when 3      =>
            V := Real (C_Pow (Long_Float (Point (0)), Long_Float (B (1))));
            G (0) := V;
            G (1) := B (0) * V * F.Log (Point (0));
            Xd (0) := B (0) * B (1) * V / Point (0);

         when others =>
            G (0) := -2.0 * (Point (0) - B (0));
            G (1) := -2.0 * (Point (1) - B (1));
            G (2) := -2.0 * B (2);
            Xd (0) := 2.0 * (Point (0) - B (0));
            Xd (1) := 2.0 * (Point (1) - B (1));
      end case;
   end Model_Deriv;
   procedure Value_0 (Point, B : Vector; Out_V : out Vector);
   procedure Value_0 (Point, B : Vector; Out_V : out Vector) is
   begin
      Model_Value (0, Point, B, Out_V);
   end Value_0;
   procedure Deriv_0 (Point, B : Vector; G, Xd : out Vector);
   procedure Deriv_0 (Point, B : Vector; G, Xd : out Vector) is
   begin
      Model_Deriv (0, Point, B, G, Xd);
   end Deriv_0;
   procedure Value_1 (Point, B : Vector; Out_V : out Vector);
   procedure Value_1 (Point, B : Vector; Out_V : out Vector) is
   begin
      Model_Value (1, Point, B, Out_V);
   end Value_1;
   procedure Deriv_1 (Point, B : Vector; G, Xd : out Vector);
   procedure Deriv_1 (Point, B : Vector; G, Xd : out Vector) is
   begin
      Model_Deriv (1, Point, B, G, Xd);
   end Deriv_1;
   procedure Value_2 (Point, B : Vector; Out_V : out Vector);
   procedure Value_2 (Point, B : Vector; Out_V : out Vector) is
   begin
      Model_Value (2, Point, B, Out_V);
   end Value_2;
   procedure Deriv_2 (Point, B : Vector; G, Xd : out Vector);
   procedure Deriv_2 (Point, B : Vector; G, Xd : out Vector) is
   begin
      Model_Deriv (2, Point, B, G, Xd);
   end Deriv_2;
   procedure Value_3 (Point, B : Vector; Out_V : out Vector);
   procedure Value_3 (Point, B : Vector; Out_V : out Vector) is
   begin
      Model_Value (3, Point, B, Out_V);
   end Value_3;
   procedure Deriv_3 (Point, B : Vector; G, Xd : out Vector);
   procedure Deriv_3 (Point, B : Vector; G, Xd : out Vector) is
   begin
      Model_Deriv (3, Point, B, G, Xd);
   end Deriv_3;
   procedure Value_4 (Point, B : Vector; Out_V : out Vector);
   procedure Value_4 (Point, B : Vector; Out_V : out Vector) is
   begin
      Model_Value (4, Point, B, Out_V);
   end Value_4;
   procedure Deriv_4 (Point, B : Vector; G, Xd : out Vector);
   procedure Deriv_4 (Point, B : Vector; G, Xd : out Vector) is
   begin
      Model_Deriv (4, Point, B, G, Xd);
   end Deriv_4;
   function Odr_Fit_Model
     (Model, N               : Natural;
      X, Y, Sigma_X, Sigma_Y : Vector;
      Beta                   : in out Vector;
      Shift                  : out Vector;
      Cov                    : out Vector;
      Options                : Types.Options_Type;
      Work                   : Vector) return Fit_Result is
   begin
      if Model > 4 then
         return
           (Ok    => False,
            Error => Types.Invalid ("model", "the model number is unknown"));
      end if;
      if (Model = 1 and then Beta'Length not in 1 .. 6)
        or else (Model = 4 and then Beta'Length /= 3)
        or else (Model not in 1 | 4 and then Beta'Length /= 2)
      then
         return
           (Ok    => False,
            Error =>
              Types.Invalid
                ("beta", "wrong number of parameters for the model"));
      end if;
      case Model is
         when 0      =>
            return
              Odr_Fit
                (Value_0'Access,
                 Deriv_0'Access,
                 N,
                 1,
                 1,
                 X,
                 Y,
                 Sigma_X,
                 Sigma_Y,
                 Beta,
                 Shift,
                 Cov,
                 Options,
                 Work);

         when 1      =>
            return
              Odr_Fit
                (Value_1'Access,
                 Deriv_1'Access,
                 N,
                 1,
                 1,
                 X,
                 Y,
                 Sigma_X,
                 Sigma_Y,
                 Beta,
                 Shift,
                 Cov,
                 Options,
                 Work);

         when 2      =>
            return
              Odr_Fit
                (Value_2'Access,
                 Deriv_2'Access,
                 N,
                 1,
                 1,
                 X,
                 Y,
                 Sigma_X,
                 Sigma_Y,
                 Beta,
                 Shift,
                 Cov,
                 Options,
                 Work);

         when 3      =>
            return
              Odr_Fit
                (Value_3'Access,
                 Deriv_3'Access,
                 N,
                 1,
                 1,
                 X,
                 Y,
                 Sigma_X,
                 Sigma_Y,
                 Beta,
                 Shift,
                 Cov,
                 Options,
                 Work);

         when others =>
            return
              Odr_Fit_Implicit
                (Value_4'Access,
                 Deriv_4'Access,
                 N,
                 2,
                 1,
                 X,
                 Y,
                 Sigma_X,
                 Sigma_Y,
                 Beta,
                 Shift,
                 Cov,
                 Options,
                 Work);
      end case;
   end Odr_Fit_Model;
end Ricemath_Optim_Small.Generic_Odr;
