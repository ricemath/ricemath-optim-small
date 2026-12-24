with Ricemath_Optim_Small.Generic_Covariance;
with Ricemath_Optim_Small.Generic_Floats;

package body Ricemath_Optim_Small.Generic_Calibration is
   package F is new Ricemath_Optim_Small.Generic_Floats (Real);
   package Cv is new Ricemath_Optim_Small.Generic_Covariance (Real, Types, L);
   OK : constant L.Status := (Ok => True);
   subtype Grad_Vector is L.Vector (0 .. 4);
   function Param_Count (C : Curve_Kind) return Positive
   is (case C is
         when Logistic_4        => 4,
         when Logistic_5        => 5,
         when Michaelis_Menten  => 2);
   function Is_Logistic (C : Curve_Kind) return Boolean
   is (C /= Michaelis_Menten);
   function Bad (Name, Reason : String) return L.Status
   is (Ok => False, Error => Types.Invalid (Name, Reason));
   function Fail (S : L.Status) return Types.Result
   is (Ok => False, Error => S.Error);
   function Fail (S : L.Status) return Pair_Result
   is (Ok => False, Error => S.Error);
   function Ln (V : Real) return Real
   is (F.Log (V));
   --  ln (1 + exp u) and the logistic sigma, without overflow.
   procedure Softplus (U : Real; Value, Sigma : out Real);
   procedure Softplus (U : Real; Value, Sigma : out Real) is
      Q : Real;
   begin
      if U > F.Zero then
         Q := F.Exp (-U);
         Value := U + F.Log1p (Q);
         Sigma := F.One / (F.One + Q);
      else
         Q := F.Exp (U);
         Value := F.Log1p (Q);
         Sigma := Q / (F.One + Q);
      end if;
   end Softplus;
   --  Value F and x slope Dfdx; derivatives for each parameter in G.
   procedure Logistic
     (A, B, Lc, D, Gam, X : Real;
      G                   : out Grad_Vector;
      Fv, Dfdx            : out Real);
   procedure Logistic
     (A, B, Lc, D, Gam, X : Real;
      G                   : out Grad_Vector;
      Fv, Dfdx            : out Real)
   is
      Lx             : constant Real := Ln (X);
      U              : constant Real := B * (Lx - Lc);
      Ln_Den, Sigma  : Real;
   begin
      Softplus (U, Ln_Den, Sigma);
      declare
         S    : constant Real := F.Exp (-Gam * Ln_Den);
         Span : constant Real := A - D;
         Du   : constant Real := -Span * Gam * S * Sigma;
      begin
         G (0) := S;
         G (1) := Du * (Lx - Lc);
         G (2) := -Du * B;
         G (3) := -F.Expm1 (-Gam * Ln_Den);
         G (4) := -Span * S * Ln_Den;
         Fv := D + Span * S;
         Dfdx := Du * B / X;
      end;
   end Logistic;
   procedure Evaluate
     (C        : Curve_Kind;
      P        : L.Vector;
      X        : Real;
      G        : out Grad_Vector;
      Fv, Dfdx : out Real;
      Good     : out Boolean);
   procedure Evaluate
     (C        : Curve_Kind;
      P        : L.Vector;
      X        : Real;
      G        : out Grad_Vector;
      Fv, Dfdx : out Real;
      Good     : out Boolean) is
   begin
      G := [others => F.Zero];
      Fv := F.Zero;
      Dfdx := F.Zero;
      Good := X > F.Zero or else (not Is_Logistic (C) and then X >= F.Zero);
      if not Good or else P'Length /= Param_Count (C) then
         Good := False;
         return;
      end if;
      case C is
         when Michaelis_Menten =>
            declare
               Km  : constant Real := F.Exp (P (1));
               Den : constant Real := Km + X;
            begin
               G (0) := X / Den;
               G (1) := -P (0) * X * Km / (Den * Den);
               Fv := P (0) * X / Den;
               Dfdx := P (0) * Km / (Den * Den);
            end;

         when Logistic_4       =>
            Logistic (P (0), P (1), P (2), P (3), F.One, X, G, Fv, Dfdx);

         when Logistic_5       =>
            Good := P (4) > F.Zero;
            if Good then
               Logistic (P (0), P (1), P (2), P (3), P (4), X, G, Fv, Dfdx);
            end if;
      end case;
   end Evaluate;
   function Check_Params (C : Curve_Kind; P : L.Vector) return L.Status;
   function Check_Params (C : Curve_Kind; P : L.Vector) return L.Status is
   begin
      if P'Length /= Param_Count (C) then
         return Bad ("p", "length must equal Param_Count");
      elsif not (for all V of P => F.Is_Finite (V)) then
         return Bad ("p", "must be finite");
      elsif Is_Logistic (C) and then not (F.Absolute (P (1)) > F.Zero) then
         return Bad ("p", "the slope factor b must not be 0");
      elsif C = Logistic_5 and then not (P (4) > F.Zero) then
         return Bad ("p", "the asymmetry factor g must be above 0");
      end if;
      return OK;
   end Check_Params;
   function Check_X (C : Curve_Kind; X : Real) return L.Status;
   function Check_X (C : Curve_Kind; X : Real) return L.Status
   is (if F.Is_Finite (X)
         and then
           (X > F.Zero or else (not Is_Logistic (C) and then X >= F.Zero))
       then OK
       else
         Bad
           ("x",
            "must be finite and above 0 (Michaelis_Menten: 0 or more)"));
   function Check_Cov (C : Curve_Kind; Cov : L.Vector) return L.Status;
   function Check_Cov (C : Curve_Kind; Cov : L.Vector) return L.Status
   is (if Cov'Length < Param_Count (C) ** 2
         or else not (for all V of Cov => F.Is_Finite (V))
       then Bad ("cov", "must hold n * n finite entries")
       else OK);
   function Curve_Value
     (C : Curve_Kind; P : L.Vector; X : Real) return Types.Result
   is
      S    : L.Status := Check_Params (C, P);
      G    : Grad_Vector;
      Fv, Dfdx : Real;
      Good : Boolean;
   begin
      if S.Ok then
         S := Check_X (C, X);
      end if;
      if not S.Ok then
         return Fail (S);
      end if;
      Evaluate (C, P, X, G, Fv, Dfdx, Good);
      if not Good then
         return Fail (Bad ("p", "not valid"));
      end if;
      return (Ok => True, Value => Fv);
   end Curve_Value;
   function Curve_Gradient
     (C : Curve_Kind; P : L.Vector; X : Real; Grad : in out L.Vector)
      return Types.Result
   is
      S        : L.Status := Check_Params (C, P);
      G        : Grad_Vector;
      Fv, Dfdx : Real;
      Good     : Boolean;
      N        : constant Positive := Param_Count (C);
   begin
      if S.Ok then
         S := Check_X (C, X);
      end if;
      if S.Ok and then Grad'Length < N then
         S := Bad ("grad", "must hold Param_Count entries");
      end if;
      if not S.Ok then
         return Fail (S);
      end if;
      Evaluate (C, P, X, G, Fv, Dfdx, Good);
      if not Good then
         return Fail (Bad ("p", "not valid"));
      end if;
      Grad (0 .. N - 1) := G (0 .. N - 1);
      return (Ok => True, Value => Fv);
   end Curve_Gradient;
   function Check_Data (C : Curve_Kind; X, Y : L.Vector) return L.Status;
   function Check_Data (C : Curve_Kind; X, Y : L.Vector) return L.Status is
      S : L.Status;
   begin
      if X'Length /= Y'Length then
         return Bad ("y", "must have the length of x");
      elsif X'Length < Param_Count (C) then
         return Bad ("x", "needs at least Param_Count points");
      end if;
      for V of X loop
         S := Check_X (C, V);
         if not S.Ok then
            return S;
         end if;
      end loop;
      if not (for all V of Y => F.Is_Finite (V)) then
         return Bad ("y", "must be finite");
      end if;
      return OK;
   end Check_Data;
   --  Sums of a straight-line fit.
   type Line is record
      N, Sx, Sy, Sxx, Sxy : Real := F.Zero;
   end record;
   procedure Add (Ln_Fit : in out Line; X, Y : Real);
   procedure Add (Ln_Fit : in out Line; X, Y : Real) is
   begin
      Ln_Fit.N := Ln_Fit.N + F.One;
      Ln_Fit.Sx := Ln_Fit.Sx + X;
      Ln_Fit.Sy := Ln_Fit.Sy + Y;
      Ln_Fit.Sxx := Ln_Fit.Sxx + X * X;
      Ln_Fit.Sxy := Ln_Fit.Sxy + X * Y;
   end Add;
   procedure Fit_Line
     (Ln_Fit : Line; Slope, Icpt : out Real; Good : out Boolean);
   procedure Fit_Line
     (Ln_Fit : Line; Slope, Icpt : out Real; Good : out Boolean)
   is
      Den : constant Real := Ln_Fit.N * Ln_Fit.Sxx - Ln_Fit.Sx * Ln_Fit.Sx;
   begin
      Slope := F.Zero;
      Icpt := F.Zero;
      Good := False;
      if Ln_Fit.N > F.One and then Den > F.Zero then
         Slope := (Ln_Fit.N * Ln_Fit.Sxy - Ln_Fit.Sx * Ln_Fit.Sy) / Den;
         Icpt := (Ln_Fit.Sy - Slope * Ln_Fit.Sx) / Ln_Fit.N;
         Good := F.Is_Finite (Slope) and then F.Is_Finite (Icpt);
      end if;
   end Fit_Line;
   function No_Curve return L.Status
   is (Bad ("y", "the data has no curve in it"));
   procedure Start_Logistic
     (X, Y : L.Vector; P : in out L.Vector; Result : out L.Status);
   procedure Start_Logistic
     (X, Y : L.Vector; P : in out L.Vector; Result : out L.Status)
   is
      Lo        : Natural := 0;
      Hi        : Natural := 0;
      Fit       : Line;
      Mean      : Real := F.Zero;
      Len       : constant Real := F.From_Len (Long_Long_Integer (X'Length));
      Slope, Ic : Real;
      Good      : Boolean;
      B, Lc     : Real;
   begin
      for I in X'Range loop
         if X (I) < X (Lo) then
            Lo := I;
         end if;
         if X (I) > X (Hi) then
            Hi := I;
         end if;
      end loop;
      declare
         A     : constant Real := Y (Lo);
         D     : constant Real := Y (Hi);
         Span  : constant Real := A - D;
         Scale : constant Real := F.Max (F.Absolute (A), F.Absolute (D));
      begin
         if not (F.Absolute (Span) > 16.0 * F.Epsilon * Scale) then
            Result := No_Curve;
            return;
         end if;
         for I in X'Range loop
            declare
               Lx : constant Real := Ln (X (I));
               T  : constant Real := (Y (I) - D) / Span;
            begin
               Mean := Mean + Lx / Len;
               if T > F.Zero and then T < F.One then
                  Add (Fit, Lx, Ln ((F.One - T) / T));
               end if;
            end;
         end loop;
         B := F.One;
         Lc := Mean;
         Fit_Line (Fit, Slope, Ic, Good);
         if Good and then Slope > F.Zero then
            B := Slope;
            Lc := -Ic / Slope;
         end if;
         P (0) := A;
         P (1) := B;
         P (2) := Lc;
         P (3) := D;
         if P'Length > 4 then
            P (4) := F.One;
         end if;
         Result := OK;
      end;
   end Start_Logistic;
   procedure Start_Mm
     (X, Y : L.Vector; P : in out L.Vector; Result : out L.Status);
   procedure Start_Mm
     (X, Y : L.Vector; P : in out L.Vector; Result : out L.Status)
   is
      Fit        : Line;
      Ymax, Xm   : Real := F.Zero;
      Len        : constant Real := F.From_Len (Long_Long_Integer (X'Length));
      Slope, Ic  : Real;
      Good       : Boolean;
      Vmax, Km   : Real;
   begin
      for I in X'Range loop
         if X (I) > F.Zero and then F.Absolute (Y (I)) > F.Zero then
            Add (Fit, F.One / X (I), F.One / Y (I));
         end if;
         if F.Absolute (Y (I)) > F.Absolute (Ymax) then
            Ymax := Y (I);
         end if;
         Xm := Xm + X (I) / Len;
      end loop;
      if not (F.Absolute (Ymax) > F.Zero) then
         Result := No_Curve;
         return;
      end if;
      Vmax := Ymax + Ymax;
      Km := Xm;
      Fit_Line (Fit, Slope, Ic, Good);
      if Good and then F.Absolute (Ic) > F.Zero and then Slope / Ic > F.Zero
      then
         Vmax := F.One / Ic;
         Km := Slope / Ic;
      end if;
      P (0) := Vmax;
      P (1) := Ln (Km);
      Result := OK;
   end Start_Mm;
   procedure Curve_Start
     (C      : Curve_Kind;
      X, Y   : L.Vector;
      P      : in out L.Vector;
      Result : out L.Status) is
   begin
      Result := Check_Data (C, X, Y);
      if Result.Ok and then P'Length < Param_Count (C) then
         Result := Bad ("p", "must hold Param_Count entries");
      end if;
      if not Result.Ok then
         return;
      elsif Is_Logistic (C) then
         Start_Logistic (X, Y, P, Result);
      else
         Start_Mm (X, Y, P, Result);
      end if;
   end Curve_Start;
   function Curve_Work_Len (C : Curve_Kind; Points : Natural)
      return Long_Long_Integer
   is
      N   : constant Natural := Param_Count (C);
      Cov : constant Long_Long_Integer :=
        Long_Long_Integer (Points) * Long_Long_Integer (N)
        + Long_Long_Integer (N) * Long_Long_Integer (N)
        + Long_Long_Integer (N);
   begin
      return Long_Long_Integer'Max (M.Work_Len (Points, N), Cov);
   end Curve_Work_Len;
   function Check_Weights
     (Weights : L.Vector; Points : Natural) return L.Status
   is (if Weights'Length /= Points
         or else not
           (for all W of Weights => F.Is_Finite (W) and then W >= F.Zero)
       then
         Bad
           ("weights", "must have one finite nonnegative entry per point")
       else OK);
   function Curve_Fit
     (C       : Curve_Kind;
      X, Y    : L.Vector;
      Weights : L.Vector;
      P       : in out L.Vector;
      Options : Types.Options_Type;
      Work    : L.Vector) return M.Fit_Result
   is
      N : constant Positive := Param_Count (C);
      S : L.Status := Check_Data (C, X, Y);
      procedure Resid (Q : L.Vector; R : out L.Vector);
      procedure Resid (Q : L.Vector; R : out L.Vector) is
         G        : Grad_Vector;
         Fv, Dfdx : Real;
         Good     : Boolean;
      begin
         for I in X'Range loop
            Evaluate (C, Q, X (I), G, Fv, Dfdx, Good);
            R (I) := (if Good then Fv - Y (I) else F.NaN);
         end loop;
      end Resid;
      procedure Jac (Q : L.Vector; J : out L.Vector);
      procedure Jac (Q : L.Vector; J : out L.Vector) is
         G        : Grad_Vector;
         Fv, Dfdx : Real;
         Good     : Boolean;
      begin
         for I in X'Range loop
            Evaluate (C, Q, X (I), G, Fv, Dfdx, Good);
            for K in 0 .. N - 1 loop
               J (I * N + K) := (if Good then G (K) else F.NaN);
            end loop;
         end loop;
      end Jac;
   begin
      if S.Ok then
         S := Check_Weights (Weights, X'Length);
      end if;
      if S.Ok and then P'Length /= N then
         S := Bad ("p", "length must equal Param_Count");
      end if;
      if not S.Ok then
         return (Ok => False, Error => S.Error);
      end if;
      return
        M.Levenberg_Marquardt_Weighted
          (Resid'Unrestricted_Access,
           Jac'Unrestricted_Access,
           Weights,
           P,
           X'Length,
           Options,
           Work);
   end Curve_Fit;
   procedure Curve_Covariance
     (C       : Curve_Kind;
      X       : L.Vector;
      Weights : L.Vector;
      P       : L.Vector;
      Cost    : Real;
      Cov     : in out L.Vector;
      Work    : L.Vector;
      Result  : out L.Status)
   is
      Pts      : constant Natural := X'Length;
      N        : constant Positive := Param_Count (C);
      G        : Grad_Vector;
      Fv, Dfdx : Real;
      Good     : Boolean;
   begin
      Result := Check_Params (C, P);
      if Result.Ok then
         Result := Check_Weights (Weights, Pts);
      end if;
      if Result.Ok and then Long_Long_Integer (Work'Length)
        < Long_Long_Integer (Pts) * Long_Long_Integer (N)
      then
         Result := Bad ("work", "must hold Curve_Work_Len entries");
      end if;
      if not Result.Ok then
         return;
      end if;
      declare
         Jw : L.Vector (0 .. Pts * N - 1);
      begin
         for I in X'Range loop
            Result := Check_X (C, X (I));
            if not Result.Ok then
               return;
            end if;
            Evaluate (C, P, X (I), G, Fv, Dfdx, Good);
            if not Good then
               Result := Bad ("p", "not valid");
               return;
            end if;
            for K in 0 .. N - 1 loop
               Jw (I * N + K) := G (K) * F.Sqrt (Weights (I));
            end loop;
         end loop;
         --  Jw is a local array, so the whole of Work is free for the
         --  covariance (it needs N N + N entries from index 0).
         Cv.Covariance (Jw, Pts, N, Cost, Cov, Work, Result);
      end;
   end Curve_Covariance;
   --  Quadratic form max (v^T cov v, 0).
   function Quad (Cov : L.Vector; N : Natural; V : Grad_Vector) return Real;
   function Quad (Cov : L.Vector; N : Natural; V : Grad_Vector) return Real is
      S : Real := F.Zero;
   begin
      for I in 0 .. N - 1 loop
         for J in 0 .. N - 1 loop
            S := S + V (I) * Cov (I * N + J) * V (J);
         end loop;
      end loop;
      return F.Max (S, F.Zero);
   end Quad;
   function Curve_Value_U
     (C : Curve_Kind; P, Cov : L.Vector; X : Real) return Pair_Result
   is
      S        : L.Status := Check_Params (C, P);
      G        : Grad_Vector;
      Fv, Dfdx : Real;
      Good     : Boolean;
   begin
      if S.Ok then
         S := Check_X (C, X);
      end if;
      if S.Ok then
         S := Check_Cov (C, Cov);
      end if;
      if not S.Ok then
         return Fail (S);
      end if;
      Evaluate (C, P, X, G, Fv, Dfdx, Good);
      if not Good then
         return Fail (Bad ("p", "not valid"));
      end if;
      return
        (Ok    => True,
         Value => Fv,
         Sd    => F.Sqrt (Quad (Cov, Param_Count (C), G)));
   end Curve_Value_U;
   function Inverse_T (C : Curve_Kind; P : L.Vector; T : Real) return Real;
   function Inverse_T (C : Curve_Kind; P : L.Vector; T : Real) return Real is
      Lx : Real;
   begin
      case C is
         when Michaelis_Menten =>
            Lx := P (1) + Ln (T / (F.One - T));

         when Logistic_4       =>
            Lx := P (2) + Ln ((F.One - T) / T) / P (1);

         when Logistic_5       =>
            Lx := P (2) + Ln (F.Expm1 (-Ln (T) / P (4))) / P (1);
      end case;
      return F.Exp (Lx);
   end Inverse_T;
   function Curve_Inverse
     (C : Curve_Kind; P : L.Vector; Y : Real) return Types.Result
   is
      S    : constant L.Status := Check_Params (C, P);
      Low  : Real;
      High : Real;
      T    : Real;
   begin
      if not S.Ok then
         return Fail (S);
      elsif not F.Is_Finite (Y) then
         return Fail (Bad ("y", "must be finite"));
      end if;
      High := P (0);
      Low := (if C = Michaelis_Menten then F.Zero else P (3));
      T := (Y - Low) / (High - Low);
      if T > F.Zero and then T < F.One then
         return (Ok => True, Value => Inverse_T (C, P, T));
      end if;
      return Fail (Bad ("y", "the signal is outside the two plateaus"));
   end Curve_Inverse;
   function Curve_Inverse_U
     (C : Curve_Kind; P, Cov : L.Vector; Y, Sigma_Y : Real) return Pair_Result
   is
      R        : constant Types.Result := Curve_Inverse (C, P, Y);
      S        : L.Status;
      G, Dxdp  : Grad_Vector;
      Fv, Dfdx : Real;
      Good     : Boolean;
      Noise    : Real;
   begin
      if not R.Ok then
         return (Ok => False, Error => R.Error);
      end if;
      S := Check_Cov (C, Cov);
      if S.Ok and then (not F.Is_Finite (Sigma_Y) or else Sigma_Y < F.Zero)
      then
         S := Bad ("sigma_y", "must be finite and not negative");
      end if;
      if not S.Ok then
         return Fail (S);
      end if;
      Evaluate (C, P, R.Value, G, Fv, Dfdx, Good);
      if not Good then
         return Fail (Bad ("p", "not valid"));
      elsif not (F.Absolute (Dfdx) > F.Zero and then F.Is_Finite (Dfdx)) then
         return Fail (Bad ("y", "the curve is flat at this signal"));
      end if;
      for I in G'Range loop
         Dxdp (I) := -G (I) / Dfdx;
      end loop;
      Noise := Sigma_Y / Dfdx;
      return
        (Ok    => True,
         Value => R.Value,
         Sd    =>
           F.Sqrt (Quad (Cov, Param_Count (C), Dxdp) + Noise * Noise));
   end Curve_Inverse_U;
   function Curve_Half_Response
     (C : Curve_Kind; P : L.Vector) return Types.Result
   is
      S : constant L.Status := Check_Params (C, P);
   begin
      if not S.Ok then
         return Fail (S);
      elsif Is_Logistic (C) and then not (F.Absolute (P (0) - P (3)) > F.Zero)
      then
         return Fail (Bad ("p", "the two plateaus must differ"));
      end if;
      return (Ok => True, Value => Inverse_T (C, P, F.Half));
   end Curve_Half_Response;
   function Curve_Half_Response_U
     (C : Curve_Kind; P, Cov : L.Vector) return Pair_Result
   is
      R : constant Types.Result := Curve_Half_Response (C, P);
      S : L.Status;
      H : Grad_Vector := [others => F.Zero];
   begin
      if not R.Ok then
         return (Ok => False, Error => R.Error);
      end if;
      S := Check_Cov (C, Cov);
      if not S.Ok then
         return Fail (S);
      end if;
      case C is
         when Michaelis_Menten =>
            H (1) := F.One;

         when Logistic_4       =>
            H (2) := F.One;

         when Logistic_5       =>
            declare
               B   : constant Real := P (1);
               Gam : constant Real := P (4);
               Ln2 : constant Real := Ln (2.0);
               Rr  : constant Real := F.Exp (Ln2 / Gam);
            begin
               H (1) := -Ln (Rr - F.One) / (B * B);
               H (2) := F.One;
               H (4) := -Rr * Ln2 / (Gam * Gam * (Rr - F.One) * B);
            end;
      end case;
      return
        (Ok    => True,
         Value => R.Value,
         Sd    => R.Value * F.Sqrt (Quad (Cov, Param_Count (C), H)));
   end Curve_Half_Response_U;
end Ricemath_Optim_Small.Generic_Calibration;
