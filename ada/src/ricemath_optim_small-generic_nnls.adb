with Ricemath_Optim_Small.Generic_Floats;

package body Ricemath_Optim_Small.Generic_Nnls is
   package F is new Ricemath_Optim_Small.Generic_Floats (Real);
   OK : constant L.Status := (Ok => True);
   subtype Small_Vector is L.Vector (0 .. Max_N - 1);
   type Prob is record
      Has_Sigma : Boolean;
      Has_Sum   : Boolean;
      Sum_W     : Real;
      Sum_T     : Real;
      M, N      : Natural;
   end record;
   type Lay is record
      W, S, Flag, R, Qb, Qa : Natural;
   end record;
   function Bad (Name, Reason : String) return L.Status
   is (Ok => False, Error => Types.Invalid (Name, Reason));
   function Fail (S : L.Status) return Outcome
   is (Ok => False, Error => S.Error);
   function Layout (M, N : Natural) return Lay
   is (W    => 0,
       S    => N,
       Flag => 2 * N,
       R    => 4 * N,
       Qb   => 4 * N + M,
       Qa   => 4 * N + 2 * M);
   function Nnls_Work_Len (M, N : Natural) return Long_Long_Integer
   is (Long_Long_Integer (M)
       * Long_Long_Integer (N)
       + 2 * Long_Long_Integer (M)
       + 4 * Long_Long_Integer (N));
   function Scale (P : Prob; Sigma : L.Vector; I : Natural) return Real
   is (if P.Has_Sigma then F.One / Sigma (I) else F.One);
   function Coef (P : Prob; A, Sigma : L.Vector; I, J : Natural) return Real
   is (if P.Has_Sum and then I + 1 = P.M
       then P.Sum_W
       else A (I * P.N + J) * Scale (P, Sigma, I));
   function Rhs (P : Prob; B, Sigma : L.Vector; I : Natural) return Real
   is (if P.Has_Sum and then I + 1 = P.M
       then P.Sum_W * P.Sum_T
       else B (I) * Scale (P, Sigma, I));
   function Norm1 (P : Prob; A, Sigma : L.Vector) return Real;
   function Norm1 (P : Prob; A, Sigma : L.Vector) return Real is
      Best, S : Real;
   begin
      Best := F.Zero;
      for J in 0 .. P.N - 1 loop
         S := F.Zero;
         for I in 0 .. P.M - 1 loop
            S := S + F.Absolute (Coef (P, A, Sigma, I, J));
         end loop;
         Best := F.Max (Best, S);
      end loop;
      return Best;
   end Norm1;
   function Bmax (P : Prob; B, Sigma : L.Vector) return Real;
   function Bmax (P : Prob; B, Sigma : L.Vector) return Real is
      Best : Real := F.Zero;
   begin
      for I in 0 .. P.M - 1 loop
         Best := F.Max (Best, F.Absolute (Rhs (P, B, Sigma, I)));
      end loop;
      return Best;
   end Bmax;
   function Check_Common
     (A_Len    : Natural;
      M, N     : Natural;
      A, B     : L.Vector;
      X_Len    : Natural;
      Work_Len : Natural;
      Need     : Long_Long_Integer) return L.Status;
   function Check_Common
     (A_Len    : Natural;
      M, N     : Natural;
      A, B     : L.Vector;
      X_Len    : Natural;
      Work_Len : Natural;
      Need     : Long_Long_Integer) return L.Status is
   begin
      if M < 1 then
         return Bad ("m", "m must be at least 1");
      elsif N < 1 then
         return Bad ("n", "n must be at least 1");
      elsif N > Max_N then
         return Bad ("n", "n must be at most 64");
      elsif Long_Long_Integer (A_Len) < Long_Long_Integer (M * N) then
         return Bad ("a", "a must hold m * n elements");
      elsif B'Length < M then
         return Bad ("b", "b must hold m elements");
      elsif X_Len < N then
         return Bad ("x", "x must hold n elements");
      elsif Long_Long_Integer (Work_Len) < Need then
         return Bad ("work", "work is shorter than the required length");
      end if;
      for K in 0 .. M * N - 1 loop
         if not F.Is_Finite (A (K)) then
            return Bad ("a", "a must be finite");
         end if;
      end loop;
      for K in 0 .. M - 1 loop
         if not F.Is_Finite (B (K)) then
            return Bad ("b", "b must be finite");
         end if;
      end loop;
      return OK;
   end Check_Common;
   procedure Residual
     (P           : Prob;
      A, B, Sigma : L.Vector;
      X           : L.Vector;
      Work        : in out L.Vector;
      Y           : Lay;
      Norm        : out Real);
   procedure Residual
     (P           : Prob;
      A, B, Sigma : L.Vector;
      X           : L.Vector;
      Work        : in out L.Vector;
      Y           : Lay;
      Norm        : out Real)
   is
      S, Ss : Real;
   begin
      Ss := F.Zero;
      for I in 0 .. P.M - 1 loop
         S := Rhs (P, B, Sigma, I);
         for J in 0 .. P.N - 1 loop
            S := S - Coef (P, A, Sigma, I, J) * X (J);
         end loop;
         Work (Y.R + I) := S;
         Ss := Ss + S * S;
      end loop;
      Norm := F.Sqrt (Ss);
   end Residual;
   procedure Dual
     (P : Prob; A, Sigma : L.Vector; Work : in out L.Vector; Y : Lay);
   procedure Dual
     (P : Prob; A, Sigma : L.Vector; Work : in out L.Vector; Y : Lay)
   is
      S : Real;
   begin
      for J in 0 .. P.N - 1 loop
         S := F.Zero;
         for I in 0 .. P.M - 1 loop
            S := S + Coef (P, A, Sigma, I, J) * Work (Y.R + I);
         end loop;
         Work (Y.W + J) := S;
      end loop;
   end Dual;
   function Free_Count (Work : L.Vector; Y : Lay; N : Natural) return Natural;
   function Free_Count (Work : L.Vector; Y : Lay; N : Natural) return Natural
   is
      Count_Free : Natural := 0;
   begin
      for J in 0 .. N - 1 loop
         if Work (Y.Flag + J) > F.Half then
            Count_Free := Count_Free + 1;
         end if;
      end loop;
      return Count_Free;
   end Free_Count;
   --  Householder QR on the free columns; False for dependent columns.
   procedure Solve_Free
     (P           : Prob;
      A, B, Sigma : L.Vector;
      Work        : in out L.Vector;
      Y           : Lay;
      Fixed       : Small_Vector;
      Done        : out Boolean);
   function Assemble
     (P           : Prob;
      A, B, Sigma : L.Vector;
      Work        : in out L.Vector;
      Y           : Lay;
      Fixed       : Small_Vector) return Natural;
   function Assemble
     (P           : Prob;
      A, B, Sigma : L.Vector;
      Work        : in out L.Vector;
      Y           : Lay;
      Fixed       : Small_Vector) return Natural
   is
      Cols : constant Natural := Free_Count (Work, Y, P.N);
      C    : Natural;
      T    : Real;
   begin
      for I in 0 .. P.M - 1 loop
         T := Rhs (P, B, Sigma, I);
         for J in 0 .. P.N - 1 loop
            T := T - Coef (P, A, Sigma, I, J) * Fixed (J);
         end loop;
         Work (Y.Qb + I) := T;
         C := 0;
         for J in 0 .. P.N - 1 loop
            if Work (Y.Flag + J) > F.Half then
               Work (Y.Qa + I * Cols + C) := Coef (P, A, Sigma, I, J);
               C := C + 1;
            end if;
         end loop;
      end loop;
      for J in 0 .. P.N - 1 loop
         Work (Y.S + J) := F.Zero;
      end loop;
      return Cols;
   end Assemble;
   --  One Householder step on column K; Done is False for a dependent column.
   procedure Reflect
     (M, N, Cols, K : Natural;
      Work          : in out L.Vector;
      Y             : Lay;
      Done          : out Boolean);
   procedure Reflect
     (M, N, Cols, K : Natural;
      Work          : in out L.Vector;
      Y             : Lay;
      Done          : out Boolean)
   is
      Full, Tail, Norm, X0, Alpha, Vk, Utu, D, Fc, S : Real;
   begin
      Done := True;
      Full := F.Zero;
      Tail := F.Zero;
      for I in 0 .. M - 1 loop
         S := Work (Y.Qa + I * Cols + K);
         Full := Full + S * S;
         if I >= K then
            Tail := Tail + S * S;
         end if;
      end loop;
      Norm := F.Sqrt (Tail);
      if Norm
        <= F.Epsilon * F.From_Len (Long_Long_Integer (M + N)) * F.Sqrt (Full)
        or else Norm = F.Zero
      then
         Done := False;
         return;
      end if;
      X0 := Work (Y.Qa + K * Cols + K);
      Alpha := (if X0 > F.Zero then -Norm else Norm);
      Vk := X0 - Alpha;
      Work (Y.Qa + K * Cols + K) := Vk;
      Utu := Tail - X0 * X0 + Vk * Vk;
      for Jj in K + 1 .. Cols - 1 loop
         D := F.Zero;
         for I in K .. M - 1 loop
            D := D + Work (Y.Qa + I * Cols + K) * Work (Y.Qa + I * Cols + Jj);
         end loop;
         Fc := F.Two * D / Utu;
         for I in K .. M - 1 loop
            Work (Y.Qa + I * Cols + Jj) :=
              Work (Y.Qa + I * Cols + Jj) - Fc * Work (Y.Qa + I * Cols + K);
         end loop;
      end loop;
      D := F.Zero;
      for I in K .. M - 1 loop
         D := D + Work (Y.Qa + I * Cols + K) * Work (Y.Qb + I);
      end loop;
      Fc := F.Two * D / Utu;
      for I in K .. M - 1 loop
         Work (Y.Qb + I) := Work (Y.Qb + I) - Fc * Work (Y.Qa + I * Cols + K);
      end loop;
      Work (Y.Qa + K * Cols + K) := Alpha;
   end Reflect;
   procedure Solve_Free
     (P           : Prob;
      A, B, Sigma : L.Vector;
      Work        : in out L.Vector;
      Y           : Lay;
      Fixed       : Small_Vector;
      Done        : out Boolean)
   is
      Cols : constant Natural := Assemble (P, A, B, Sigma, Work, Y, Fixed);
      C    : Natural := 0;
      S    : Real;
   begin
      Done := True;
      for K in 0 .. Cols - 1 loop
         Reflect (P.M, P.N, Cols, K, Work, Y, Done);
         if not Done then
            return;
         end if;
      end loop;
      for K in reverse 0 .. Cols - 1 loop
         S := Work (Y.Qb + K);
         for Jj in K + 1 .. Cols - 1 loop
            S := S - Work (Y.Qa + K * Cols + Jj) * Work (Y.Qb + Jj);
         end loop;
         Work (Y.Qb + K) := S / Work (Y.Qa + K * Cols + K);
      end loop;
      for J in 0 .. P.N - 1 loop
         if Work (Y.Flag + J) > F.Half then
            Work (Y.S + J) := Work (Y.Qb + C);
            C := C + 1;
         end if;
      end loop;
   end Solve_Free;
   function Rank_Error return Outcome
   is (Fail (Bad ("a", "free columns are rank deficient")));
   function No_Convergence (Passes : Count) return Outcome
   is (Ok    => False,
       Error =>
         (Kind           => Iteration_Limit,
          X              => F.NaN,
          Value          => F.NaN,
          IL_Iterations  => Passes,
          IL_Evaluations => 0));
   function Core
     (P           : Prob;
      A, B, Sigma : L.Vector;
      X           : in out L.Vector;
      Work        : in out L.Vector) return Outcome;
   function Core
     (P           : Prob;
      A, B, Sigma : L.Vector;
      X           : in out L.Vector;
      Work        : in out L.Vector) return Outcome
   is
      N             : constant Natural := P.N;
      Y             : constant Lay := Layout (P.M, N);
      Zeros         : constant Small_Vector := [others => F.Zero];
      Tol           : Real;
      Limit         : constant Count := Count (3 * N);
      Passes        : Count := 0;
      Rn, Bw, Wj    : Real;
      Best, Arg     : Natural;
      Alpha, Av, Xj : Real;
      Okay, Done    : Boolean;
   begin
      for J in 0 .. N - 1 loop
         X (J) := F.Zero;
         Work (Y.Flag + J) := F.Zero;
      end loop;
      Tol :=
        F.From_U32 (10) * F.Epsilon * Norm1 (P, A, Sigma) * Bmax (P, B, Sigma);
      loop
         Residual (P, A, B, Sigma, X, Work, Y, Rn);
         Dual (P, A, Sigma, Work, Y);
         Best := N;
         Bw := Tol;
         for J in 0 .. N - 1 loop
            Wj := Work (Y.W + J);
            if Work (Y.Flag + J) < F.Half and then Wj > Bw then
               Bw := Wj;
               Best := J;
            end if;
         end loop;
         if Best = N then
            return
              (Ok            => True,
               Residual_Norm => Rn,
               Iterations    => Passes,
               Free_Count    => Free_Count (Work, Y, N));
         end if;
         if Passes >= Limit then
            return No_Convergence (Passes);
         end if;
         Passes := Passes + 1;
         Work (Y.Flag + Best) := F.One;
         loop
            Solve_Free (P, A, B, Sigma, Work, Y, Zeros, Done);
            if not Done then
               return Rank_Error;
            end if;
            Okay := True;
            Alpha := F.Infinity;
            Arg := N;
            for J in 0 .. N - 1 loop
               if Work (Y.Flag + J) > F.Half and then Work (Y.S + J) <= F.Zero
               then
                  Okay := False;
                  Xj := X (J);
                  Av := Xj / (Xj - Work (Y.S + J));
                  if Av < Alpha then
                     Alpha := Av;
                     Arg := J;
                  end if;
               end if;
            end loop;
            if Okay then
               for J in 0 .. N - 1 loop
                  X (J) := Work (Y.S + J);
               end loop;
               exit;
            end if;
            for J in 0 .. N - 1 loop
               X (J) := X (J) + Alpha * (Work (Y.S + J) - X (J));
            end loop;
            X (Arg) := F.Zero;
            for J in 0 .. N - 1 loop
               if Work (Y.Flag + J) > F.Half and then X (J) <= F.Zero then
                  X (J) := F.Zero;
                  Work (Y.Flag + J) := F.Zero;
               end if;
            end loop;
         end loop;
      end loop;
   end Core;
   function Nnls
     (A    : L.Vector;
      M, N : Natural;
      B    : L.Vector;
      X    : in out L.Vector;
      Work : in out L.Vector) return Outcome
   is
      S : constant L.Status :=
        Check_Common
          (A'Length,
           M,
           N,
           A,
           B,
           X'Length,
           Work'Length,
           (if M >= 1 and then N >= 1 and then N <= Max_N
            then Nnls_Work_Len (M, N)
            else 0));
      P : constant Prob :=
        (Has_Sigma => False,
         Has_Sum   => False,
         Sum_W     => F.Zero,
         Sum_T     => F.Zero,
         M         => M,
         N         => N);
   begin
      if not S.Ok then
         return Fail (S);
      end if;
      return Core (P, A, B, B, X, Work);
   end Nnls;
   function Nnls_Weighted
     (A     : L.Vector;
      M, N  : Natural;
      B     : L.Vector;
      Sigma : L.Vector;
      X     : in out L.Vector;
      Work  : in out L.Vector) return Outcome
   is
      S : constant L.Status :=
        Check_Common
          (A'Length,
           M,
           N,
           A,
           B,
           X'Length,
           Work'Length,
           (if M >= 1 and then N >= 1 and then N <= Max_N
            then Nnls_Work_Len (M, N)
            else 0));
      P : constant Prob :=
        (Has_Sigma => True,
         Has_Sum   => False,
         Sum_W     => F.Zero,
         Sum_T     => F.Zero,
         M         => M,
         N         => N);
   begin
      if not S.Ok then
         return Fail (S);
      elsif Sigma'Length < M then
         return Fail (Bad ("sigma", "sigma must hold m elements"));
      end if;
      for I in 0 .. M - 1 loop
         if not F.Is_Finite (Sigma (I)) or else Sigma (I) <= F.Zero then
            return Fail (Bad ("sigma", "sigma must be finite and positive"));
         end if;
      end loop;
      return Core (P, A, B, Sigma, X, Work);
   end Nnls_Weighted;
   function Block_Step
     (Lower, Upper, X, Work : L.Vector;
      Y                     : Lay;
      N                     : Natural;
      Alpha                 : out Real;
      At_Upper              : out Boolean) return Natural;
   function Block_Step
     (Lower, Upper, X, Work : L.Vector;
      Y                     : Lay;
      N                     : Natural;
      Alpha                 : out Real;
      At_Upper              : out Boolean) return Natural
   is
      Arg    : Natural := N;
      Ratio  : Real;
      Up     : Boolean;
      Xj, Sj : Real;
   begin
      Alpha := F.One;
      At_Upper := False;
      for J in 0 .. N - 1 loop
         if Work (Y.Flag + J) > F.Half then
            Xj := X (J);
            Sj := Work (Y.S + J);
            Up := False;
            if Sj < Lower (J) then
               Ratio := (Xj - Lower (J)) / (Xj - Sj);
            elsif Sj > Upper (J) then
               Ratio := (Upper (J) - Xj) / (Sj - Xj);
               Up := True;
            else
               Ratio := F.Infinity;
            end if;
            if Ratio < Alpha then
               Alpha := Ratio;
               Arg := J;
               At_Upper := Up;
            end if;
         end if;
      end loop;
      return Arg;
   end Block_Step;
   function Release_Candidate
     (Lower, Upper, X, Work : L.Vector; Y : Lay; N : Natural; Tol : Real)
      return Natural;
   function Release_Candidate
     (Lower, Upper, X, Work : L.Vector; Y : Lay; N : Natural; Tol : Real)
      return Natural
   is
      Best   : Natural := N;
      Bw     : Real := Tol;
      Wj, Xj : Real;
      Can    : Boolean;
   begin
      for J in 0 .. N - 1 loop
         if Work (Y.Flag + J) < F.Half then
            Wj := Work (Y.W + J);
            Xj := X (J);
            Can :=
              (Wj > F.Zero and then Xj < Upper (J))
              or else (Wj < F.Zero and then Xj > Lower (J));
            if Can and then F.Absolute (Wj) > Bw then
               Bw := F.Absolute (Wj);
               Best := J;
            end if;
         end if;
      end loop;
      return Best;
   end Release_Candidate;
   function Bounded_Core
     (P            : Prob;
      A, B         : L.Vector;
      Lower, Upper : L.Vector;
      X            : in out L.Vector;
      Work         : in out L.Vector) return Outcome;
   function Bounded_Core
     (P            : Prob;
      A, B         : L.Vector;
      Lower, Upper : L.Vector;
      X            : in out L.Vector;
      Work         : in out L.Vector) return Outcome
   is
      N                        : constant Natural := P.N;
      Y                        : constant Lay := Layout (P.M, N);
      Limit                    : constant Count := Count (3 * N + 10);
      Passes                   : Count := 0;
      Held                     : Small_Vector := [others => F.Zero];
      Xmax, N1, Tol, Rn, Alpha : Real;
      Best, Arg                : Natural;
      At_Upper, Done           : Boolean;
   begin
      Xmax := F.Zero;
      for J in 0 .. N - 1 loop
         X (J) := F.Min (F.Max (F.Zero, Lower (J)), Upper (J));
         Work (Y.Flag + J) := F.Zero;
         if F.Is_Finite (Lower (J)) then
            Xmax := F.Max (Xmax, F.Absolute (Lower (J)));
         end if;
         if F.Is_Finite (Upper (J)) then
            Xmax := F.Max (Xmax, F.Absolute (Upper (J)));
         end if;
      end loop;
      N1 := Norm1 (P, A, B);
      Tol := F.From_U32 (10) * F.Epsilon * N1 * (Bmax (P, B, B) + N1 * Xmax);
      loop
         Residual (P, A, B, B, X, Work, Y, Rn);
         Dual (P, A, B, Work, Y);
         Best := Release_Candidate (Lower, Upper, X, Work, Y, N, Tol);
         if Best = N then
            return
              (Ok            => True,
               Residual_Norm => Rn,
               Iterations    => Passes,
               Free_Count    => Free_Count (Work, Y, N));
         end if;
         if Passes >= Limit then
            return No_Convergence (Passes);
         end if;
         Passes := Passes + 1;
         Work (Y.Flag + Best) := F.One;
         loop
            for J in 0 .. N - 1 loop
               Held (J) :=
                 (if Work (Y.Flag + J) > F.Half then F.Zero else X (J));
            end loop;
            Solve_Free (P, A, B, B, Work, Y, Held, Done);
            if not Done then
               return Rank_Error;
            end if;
            Arg := Block_Step (Lower, Upper, X, Work, Y, N, Alpha, At_Upper);
            if Arg = N then
               for J in 0 .. N - 1 loop
                  if Work (Y.Flag + J) > F.Half then
                     X (J) := Work (Y.S + J);
                  end if;
               end loop;
               exit;
            end if;
            for J in 0 .. N - 1 loop
               if Work (Y.Flag + J) > F.Half then
                  X (J) := X (J) + Alpha * (Work (Y.S + J) - X (J));
               end if;
            end loop;
            X (Arg) := (if At_Upper then Upper (Arg) else Lower (Arg));
            Work (Y.Flag + Arg) := F.Zero;
         end loop;
      end loop;
   end Bounded_Core;
   function Bounded_Least_Squares
     (A            : L.Vector;
      M, N         : Natural;
      B            : L.Vector;
      Lower, Upper : L.Vector;
      X            : in out L.Vector;
      Work         : in out L.Vector) return Outcome
   is
      S : constant L.Status :=
        Check_Common
          (A'Length,
           M,
           N,
           A,
           B,
           X'Length,
           Work'Length,
           (if M >= 1 and then N >= 1 and then N <= Max_N
            then Nnls_Work_Len (M, N)
            else 0));
      P : constant Prob :=
        (Has_Sigma => False,
         Has_Sum   => False,
         Sum_W     => F.Zero,
         Sum_T     => F.Zero,
         M         => M,
         N         => N);
   begin
      if not S.Ok then
         return Fail (S);
      elsif Lower'Length < N or else Upper'Length < N then
         return Fail (Bad ("lower", "lower and upper must hold n elements"));
      end if;
      for J in 0 .. N - 1 loop
         if F.Is_Nan (Lower (J))
           or else F.Is_Nan (Upper (J))
           or else Lower (J) > Upper (J)
         then
            return Fail (Bad ("lower", "need lower <= upper, no NaN"));
         end if;
      end loop;
      return Bounded_Core (P, A, B, Lower, Upper, X, Work);
   end Bounded_Least_Squares;
   function Check_Cov
     (A             : L.Vector;
      M, N          : Natural;
      X             : L.Vector;
      Residual_Norm : Real;
      Cov_Len       : Natural;
      Work_Len      : Natural) return L.Status;
   function Check_Cov
     (A             : L.Vector;
      M, N          : Natural;
      X             : L.Vector;
      Residual_Norm : Real;
      Cov_Len       : Natural;
      Work_Len      : Natural) return L.Status is
   begin
      if M < 1 then
         return Bad ("m", "m must be at least 1");
      elsif N < 1 or else N > Max_N then
         return Bad ("n", "n must be in 1..=64");
      elsif Long_Long_Integer (A'Length) < Long_Long_Integer (M * N) then
         return Bad ("a", "a must hold m * n elements");
      elsif X'Length < N then
         return Bad ("x", "x must hold n elements");
      elsif Cov_Len < N * N then
         return Bad ("cov", "cov must hold n * n elements");
      elsif Work_Len < 2 * N * N then
         return Bad ("work", "work must hold 2 n n elements");
      end if;
      for K in 0 .. M * N - 1 loop
         if not F.Is_Finite (A (K)) then
            return Bad ("a", "a and x must be finite");
         end if;
      end loop;
      for J in 0 .. N - 1 loop
         if not F.Is_Finite (X (J)) then
            return Bad ("a", "a and x must be finite");
         end if;
      end loop;
      if not F.Is_Finite (Residual_Norm) or else Residual_Norm < F.Zero then
         return Bad ("residual_norm", "must be finite and not negative");
      end if;
      return OK;
   end Check_Cov;
   procedure Nnls_Covariance
     (A             : L.Vector;
      M, N          : Natural;
      X             : L.Vector;
      Residual_Norm : Real;
      Cov           : in out L.Vector;
      Work          : in out L.Vector;
      Result        : out L.Status)
   is
      Idx    : array (0 .. Max_N - 1) of Natural := [others => 0];
      P      : Natural := 0;
      S, S2  : Real;
      Status : L.Status;
   begin
      Result := Check_Cov (A, M, N, X, Residual_Norm, Cov'Length, Work'Length);
      if not Result.Ok then
         return;
      end if;
      for J in 0 .. N - 1 loop
         if X (J) > F.Zero then
            Idx (P) := J;
            P := P + 1;
         end if;
      end loop;
      for K in 0 .. N * N - 1 loop
         Cov (K) := F.Zero;
      end loop;
      if P = 0 then
         return;
      elsif M <= P then
         Result :=
           Bad ("m", "m must be larger than the number of free unknowns");
         return;
      end if;
      for R in 0 .. P - 1 loop
         for C in 0 .. R loop
            S := F.Zero;
            for I in 0 .. M - 1 loop
               S := S + A (I * N + Idx (R)) * A (I * N + Idx (C));
            end loop;
            Work (R * P + C) := S;
         end loop;
      end loop;
      declare
         Fac : L.Vector := Work (0 .. P * P - 1);
         Inv : L.Vector (0 .. P * P - 1) := [others => F.Zero];
      begin
         L.Cholesky_Factor (Fac, P, Status);
         if not Status.Ok then
            Result := Status;
            return;
         end if;
         L.Cholesky_Inverse (Fac, P, Inv, Status);
         if not Status.Ok then
            Result := Status;
            return;
         end if;
         S2 :=
           Residual_Norm
           * Residual_Norm
           / F.From_Len (Long_Long_Integer (M - P));
         for R in 0 .. P - 1 loop
            for C in 0 .. P - 1 loop
               Cov (Idx (R) * N + Idx (C)) := S2 * Inv (R * P + C);
            end loop;
         end loop;
      end;
   end Nnls_Covariance;
   function Nnls_With_Sum_Constraint
     (A     : L.Vector;
      M, N  : Natural;
      B     : L.Vector;
      Total : Real;
      X     : in out L.Vector;
      Work  : in out L.Vector) return Outcome
   is
      S     : constant L.Status :=
        Check_Common (A'Length, M, N, A, B, X'Length, Work'Length, 0);
      Plain : constant Prob :=
        (Has_Sigma => False,
         Has_Sum   => False,
         Sum_W     => F.Zero,
         Sum_T     => F.Zero,
         M         => M,
         N         => N);
      N1, W : Real;
   begin
      if not S.Ok then
         return Fail (S);
      elsif Long_Long_Integer (Work'Length) < Nnls_Work_Len (M + 1, N) then
         return
           Fail
             (Bad ("work", "work is shorter than Nnls_Work_Len (m + 1, n)"));
      elsif not F.Is_Finite (Total) or else Total < F.Zero then
         return Fail (Bad ("total", "total must be finite and not negative"));
      end if;
      N1 := Norm1 (Plain, A, B);
      if not (N1 > F.Zero) then
         N1 := F.One;
      end if;
      W := F.From_F64 (1.0e6) * N1;
      return
        Core
          ((Has_Sigma => False,
            Has_Sum   => True,
            Sum_W     => W,
            Sum_T     => Total,
            M         => M + 1,
            N         => N),
           A,
           B,
           B,
           X,
           Work);
   end Nnls_With_Sum_Constraint;
end Ricemath_Optim_Small.Generic_Nnls;
