with Ada.Numerics.Long_Elementary_Functions;

package body Ricemath_Geotech.Liquefaction_Core is

   use Ada.Numerics.Long_Elementary_Functions;

   function Eval_Csr (S : Settings_Type; V : Real_Array) return Eval is
      pragma Unreferenced (S);
      F : constant Real := V (1);
      A : constant Real := V (2);
      Sv : constant Real := V (3);
      Se : constant Real := V (4);
      Rd : constant Real := V (5);
   begin
      if not (Is_Finite (F) and then F > 0.0 and then F <= 1.0) then
         return Fail ("equivalent_stress_fraction");
      elsif not At_Least (A, 0.0) then
         return Fail ("a_max_over_g");
      elsif not Above (Sv, 0.0) then
         return Fail ("sigma_v");
      elsif not Above (Se, 0.0) then
         return Fail ("sigma_v_eff");
      elsif not Within (Rd, 0.0, 1.0) then
         return Fail ("r_d");
      end if;
      return Done (F * A * (Sv / Se) * Rd,
                   To_Gradient ([A * (Sv / Se) * Rd, F * (Sv / Se) * Rd, F * A * Rd / Se,
                                 -F * A * Sv * Rd / (Se * Se), F * A * (Sv / Se)]));
   end Eval_Csr;

   function Eval_Msf (S : Settings_Type; V : Real_Array) return Eval is
      pragma Unreferenced (S);
      M : constant Real := V (1);
      N : constant Real := V (2);
   begin
      if not Above (M, 0.0) then
         return Fail ("m");
      elsif not Is_Finite (N) then
         return Fail ("n");
      end if;
      declare
         R : constant Real := M / 7.5;
         Val : constant Real := R ** N;
      begin
         return Done (Val, To_Gradient ([N * Val / M, Val * Log (R)]));
      end;
   end Eval_Msf;

   function Eval_Safety (S : Settings_Type; V : Real_Array) return Eval is
      pragma Unreferenced (S);
      Crr : constant Real := V (1);
      Msf : constant Real := V (2);
      Csr : constant Real := V (3);
   begin
      if not At_Least (Crr, 0.0) then
         return Fail ("crr75");
      elsif not Above (Msf, 0.0) then
         return Fail ("msf");
      elsif not Above (Csr, 0.0) then
         return Fail ("csr");
      end if;
      return Done (Crr * Msf / Csr, To_Gradient ([Msf / Csr, Crr / Csr, -Crr * Msf / (Csr * Csr)]));
   end Eval_Safety;

end Ricemath_Geotech.Liquefaction_Core;
