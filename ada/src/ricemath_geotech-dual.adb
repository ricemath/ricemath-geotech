with Ada.Numerics.Long_Elementary_Functions;

package body Ricemath_Geotech.Dual is

   use Ada.Numerics.Long_Elementary_Functions;

   --  A variable, so that the compiler does not fold the division: 0/0 is the IEEE not-a-number.
   Zero : Real := 0.0;
   pragma Volatile (Zero);

   function Not_A_Number return Real is (Zero / Zero);

   function Const (X : Real) return Dual is (V => X, D => (others => 0.0));

   function Var (X : Real; I : Positive) return Dual is
      R : Dual := (V => X, D => (others => 0.0));
   begin
      R.D (I) := 1.0;
      return R;
   end Var;

   function Map (A : Dual; F, Df : Real) return Dual is
      R : Dual := (V => F, D => A.D);
   begin
      for X of R.D loop
         X := X * Df;
      end loop;
      return R;
   end Map;

   function "+" (A, B : Dual) return Dual is
      R : Dual := (V => A.V + B.V, D => A.D);
   begin
      for I in R.D'Range loop
         R.D (I) := R.D (I) + B.D (I);
      end loop;
      return R;
   end "+";

   function "-" (A, B : Dual) return Dual is
      R : Dual := (V => A.V - B.V, D => A.D);
   begin
      for I in R.D'Range loop
         R.D (I) := R.D (I) - B.D (I);
      end loop;
      return R;
   end "-";

   function "*" (A, B : Dual) return Dual is
      R : Dual := (V => A.V * B.V, D => (others => 0.0));
   begin
      for I in R.D'Range loop
         R.D (I) := A.D (I) * B.V + A.V * B.D (I);
      end loop;
      return R;
   end "*";

   function "/" (A, B : Dual) return Dual is
      R : Dual := (V => A.V / B.V, D => (others => 0.0));
   begin
      for I in R.D'Range loop
         R.D (I) := (A.D (I) * B.V - A.V * B.D (I)) / (B.V * B.V);
      end loop;
      return R;
   end "/";

   function "-" (A : Dual) return Dual is (Const (0.0) - A);
   function "+" (A : Dual; B : Real) return Dual is (A + Const (B));
   function "-" (A : Dual; B : Real) return Dual is (A - Const (B));
   function "*" (A : Dual; B : Real) return Dual is (A * Const (B));
   function "/" (A : Dual; B : Real) return Dual is (A / Const (B));
   function "-" (A : Real; B : Dual) return Dual is (Const (A) - B);

   function Sin (A : Dual) return Dual is (Map (A, Sin (A.V), Cos (A.V)));
   function Cos (A : Dual) return Dual is (Map (A, Cos (A.V), -Sin (A.V)));

   function Sqrt (A : Dual) return Dual is
   begin
      if not (A.V >= 0.0) then
         return Const (Not_A_Number);
      end if;
      declare
         S : constant Real := Sqrt (A.V);
      begin
         return Map (A, S, 1.0 / (2.0 * S));
      end;
   end Sqrt;

   function Atan (A : Dual) return Dual is (Map (A, Arctan (A.V), 1.0 / (1.0 + A.V * A.V)));

   function Abs_Of (A : Dual) return Dual is (if A.V < 0.0 then -A else A);

   function Pow (A, P : Dual) return Dual is
      Value : constant Real := A.V ** P.V;
      Dx    : constant Real := P.V * A.V ** (P.V - 1.0);
      Dp    : constant Real := Value * Log (A.V);
      R     : Dual := (V => Value, D => (others => 0.0));
   begin
      for I in R.D'Range loop
         R.D (I) := Dx * A.D (I) + Dp * P.D (I);
      end loop;
      return R;
   end Pow;

end Ricemath_Geotech.Dual;
