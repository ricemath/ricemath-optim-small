with Ricemath_Optim_Small.Generic_Floats;

package body Ricemath_Optim_Small.Generic_Covariance is
   package F is new Ricemath_Optim_Small.Generic_Floats (Real);
   function Bad (Name, Reason : String) return Linalg.Status
   is (Ok => False, Error => Types.Invalid (Name, Reason));
   --  A usize overflow of n * n cannot occur: n is a Natural.
   function Square (Len, N : Natural; Name : String) return Linalg.Status
   is (if N = 0
       then Bad ("n", "must be positive")
       elsif Long_Long_Integer (Len) < Long_Long_Integer (N) ** 2
       then Bad (Name, "must have at least n * n elements")
       else (Ok => True));
   function Check_Inputs
     (Jac_Len, M, N : Natural;
      Cost          : access constant Real;
      Cov_Len       : Natural;
      Work_Len      : Natural) return Linalg.Status is
   begin
      if N = 0 then
         return Bad ("n", "must be positive");
      elsif M < N or else (Cost /= null and then M = N) then
         return Bad ("m", "must exceed n");
      elsif Long_Long_Integer (Jac_Len) < Long_Long_Integer (M) * Long_Long_Integer (N) then
         return Bad ("jac", "must have at least m * n elements");
      elsif Cost /= null
        and then not (F.Is_Finite (Cost.all) and then Cost.all >= 0.0)
      then
         return Bad ("cost", "must be finite and nonnegative");
      elsif Cov_Len < N * N then
         return Bad ("cov", "must have at least n * n elements");
      elsif Work_Len < N * N + N then
         return Bad ("work", "must have at least n * n + n elements");
      end if;
      return (Ok => True);
   end Check_Inputs;
   --  The work vector holds J^T J in its first n * n entries.
   procedure Scaled
     (Jac    : Linalg.Vector;
      M, N   : Natural;
      S2     : Real;
      Cov    : in out Linalg.Vector;
      Work   : in out Linalg.Vector;
      Result : out Linalg.Status)
   is
      B   : Linalg.Vector (0 .. N - 1);
      Sum : Real;
   begin
      for I in 0 .. N - 1 loop
         for J in 0 .. N - 1 loop
            Sum := 0.0;
            for R in 0 .. M - 1 loop
               Sum := Sum + Jac (R * N + I) * Jac (R * N + J);
            end loop;
            Work (I * N + J) := Sum;
         end loop;
      end loop;
      declare
         A : Linalg.Vector renames Work (0 .. N * N - 1);
      begin
         Linalg.Cholesky_Factor (A, N, Result);
         if not Result.Ok then
            return;
         end if;
         for J in 0 .. N - 1 loop
            B := [others => 0.0];
            B (J) := 1.0;
            Linalg.Cholesky_Solve (A, N, B, Result);
            for I in 0 .. N - 1 loop
               Cov (I * N + J) := S2 * B (I);
            end loop;
         end loop;
      end;
   end Scaled;
   procedure Covariance
     (Jac    : Linalg.Vector;
      M, N   : Natural;
      Cost   : Real;
      Cov    : in out Linalg.Vector;
      Work   : in out Linalg.Vector;
      Result : out Linalg.Status)
   is
      C : aliased constant Real := Cost;
   begin
      Result := Check_Inputs (Jac'Length, M, N, C'Access, Cov'Length, Work'Length);
      if Result.Ok then
         Scaled
           (Jac, M, N, (C + C) / F.From_Len (Long_Long_Integer (M - N)),
            Cov, Work, Result);
      end if;
   end Covariance;
   procedure Covariance_Unscaled
     (Jac    : Linalg.Vector;
      M, N   : Natural;
      Cov    : in out Linalg.Vector;
      Work   : in out Linalg.Vector;
      Result : out Linalg.Status) is
   begin
      Result := Check_Inputs (Jac'Length, M, N, null, Cov'Length, Work'Length);
      if Result.Ok then
         Scaled (Jac, M, N, 1.0, Cov, Work, Result);
      end if;
   end Covariance_Unscaled;
   procedure Standard_Errors
     (Cov    : Linalg.Vector;
      N      : Natural;
      SE     : in out Linalg.Vector;
      Result : out Linalg.Status) is
   begin
      Result := Square (Cov'Length, N, "cov");
      if Result.Ok and then SE'Length < N then
         Result := Bad ("se", "must have at least n elements");
      end if;
      for I in 0 .. N - 1 loop
         exit when not Result.Ok;
         if not F.Is_Finite (Cov (I * N + I)) or else Cov (I * N + I) < 0.0 then
            Result := Bad ("cov", "diagonal must be finite and nonnegative");
         end if;
      end loop;
      if Result.Ok then
         for I in 0 .. N - 1 loop
            SE (I) := F.Sqrt (Cov (I * N + I));
         end loop;
      end if;
   end Standard_Errors;
   procedure Correlation
     (Cov    : Linalg.Vector;
      N      : Natural;
      Corr   : in out Linalg.Vector;
      Result : out Linalg.Status)
   is
      Product, Denominator : Real;
   begin
      Result := Square (Cov'Length, N, "cov");
      if Result.Ok and then Long_Long_Integer (Corr'Length) < Long_Long_Integer (N) ** 2 then
         Result := Bad ("corr", "must have at least n * n elements");
      end if;
      for I in 0 .. N - 1 loop
         exit when not Result.Ok;
         if not F.Is_Finite (Cov (I * N + I)) or else Cov (I * N + I) <= 0.0 then
            Result := Bad ("cov", "diagonal must be finite and positive");
         end if;
      end loop;
      if not Result.Ok then
         return;
      end if;
      for I in 0 .. N - 1 loop
         for J in 0 .. N - 1 loop
            if I = J then
               Corr (I * N + J) := 1.0;
            else
               Product := Cov (I * N + I) * Cov (J * N + J);
               if F.Is_Finite (Product) and then Product >= F.Min_Positive then
                  Denominator := F.Sqrt (Product);
               else
                  Denominator := F.Sqrt (Cov (I * N + I)) * F.Sqrt (Cov (J * N + J));
               end if;
               Corr (I * N + J) := Cov (I * N + J) / Denominator;
            end if;
         end loop;
      end loop;
   end Correlation;
end Ricemath_Optim_Small.Generic_Covariance;
