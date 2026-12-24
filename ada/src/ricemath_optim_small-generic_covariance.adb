with Ricemath_Optim_Small.Generic_Floats;

package body Ricemath_Optim_Small.Generic_Covariance is
   package F is new Ricemath_Optim_Small.Generic_Floats (Real);
   function Bad (Name, Reason : String) return L.Status
   is (Ok => False, Error => Types.Invalid (Name, Reason));
   function Check
     (Jac_Len, M, N : Natural; Cost : Real; Cov_Len, Work_Len : Natural)
      return L.Status;
   function Check
     (Jac_Len, M, N : Natural; Cost : Real; Cov_Len, Work_Len : Natural)
      return L.Status is
   begin
      if N = 0 then
         return Bad ("n", "must be positive");
      elsif M <= N then
         return Bad ("m", "must exceed n");
      elsif Long_Long_Integer (Jac_Len)
        < Long_Long_Integer (M) * Long_Long_Integer (N)
      then
         return Bad ("jac", "must have at least m * n elements");
      elsif not F.Is_Finite (Cost) or else Cost < F.Zero then
         return Bad ("cost", "must be finite and nonnegative");
      elsif Long_Long_Integer (Cov_Len) < Long_Long_Integer (N) ** 2 then
         return Bad ("cov", "must have at least n * n elements");
      elsif Long_Long_Integer (Work_Len)
        < Long_Long_Integer (N) ** 2 + Long_Long_Integer (N)
      then
         return Bad ("work", "must have at least n * n + n elements");
      end if;
      return (Ok => True);
   end Check;
   procedure Covariance
     (Jac    : L.Vector;
      M, N   : Natural;
      Cost   : Real;
      Cov    : in out L.Vector;
      Work   : L.Vector;
      Result : out L.Status) is
   begin
      Result := Check (Jac'Length, M, N, Cost, Cov'Length, Work'Length);
      if not Result.Ok then
         return;
      end if;
      declare
         S2 : constant Real :=
           (Cost + Cost) / F.From_Len (Long_Long_Integer (M - N));
         A  : L.Vector (0 .. N * N - 1);
         B  : L.Vector (0 .. N - 1);
         T  : Real;
      begin
         for P in A'Range loop
            T := F.Zero;
            for K in 0 .. M - 1 loop
               T := T + Jac (K * N + P / N) * Jac (K * N + P mod N);
            end loop;
            A (P) := T;
         end loop;
         L.Cholesky_Factor (A, N, Result);
         if not Result.Ok then
            return;
         end if;
         for J in 0 .. N - 1 loop
            B := [others => F.Zero];
            B (J) := F.One;
            L.Cholesky_Solve (A, N, B, Result);
            if not Result.Ok then
               return;
            end if;
            for I in 0 .. N - 1 loop
               Cov (I * N + J) := S2 * B (I);
            end loop;
         end loop;
      end;
   end Covariance;
end Ricemath_Optim_Small.Generic_Covariance;
