with Ada.Numerics;
with Ada.Numerics.Long_Elementary_Functions;

package body Ricemath_Geotech.Slope_Core is

   use Ada.Numerics.Long_Elementary_Functions;

   Half_Pi : constant Real := Ada.Numerics.Pi / 2.0;

   function Eval_Infinite (S : Settings_Type; V : Real_Array) return Eval is
      pragma Unreferenced (S);
      Beta : constant Real := V (1);
      H : constant Real := V (2);
      Gamma : constant Real := V (3);
      C : constant Real := V (4);
      Phi : constant Real := V (5);
   begin
      if not Within (Beta, 0.0, Half_Pi) or else not (Beta > 0.0 and then Beta < Half_Pi) then
         return Fail ("beta");
      elsif not Above (H, 0.0) then
         return Fail ("h");
      elsif not Above (Gamma, 0.0) then
         return Fail ("gamma");
      elsif not At_Least (C, 0.0) then
         return Fail ("c");
      elsif not Within (Phi, 0.0, Half_Pi) then
         return Fail ("phi");
      end if;
      declare
         Sb : constant Real := Sin (Beta);
         Cb : constant Real := Cos (Beta);
         Tb : constant Real := Sb / Cb;
         Cp : constant Real := Cos (Phi);
         Tp : constant Real := Sin (Phi) / Cp;
         Sc : constant Real := Sb * Cb;
         A : constant Real := C / (Gamma * H);
      begin
         return Done
           (C / (Gamma * H * Cb * Cb * Tb) + Tp / Tb,
            To_Gradient ([-A * (Cb * Cb - Sb * Sb) / (Sc * Sc) - Tp / (Sb * Sb),
                          -A / (H * Sc), -A / (Gamma * Sc), 1.0 / (Gamma * H * Sc),
                          1.0 / (Cp * Cp * Tb)]));
      end;
   end Eval_Infinite;

   function Eval_Infinite_Water (S : Settings_Type; V : Real_Array) return Eval is
      pragma Unreferenced (S);
      Beta : constant Real := V (1);
      H : constant Real := V (2);
      Gamma : constant Real := V (3);
      Gsat : constant Real := V (4);
      Gw : constant Real := V (5);
      C : constant Real := V (6);
      Phi : constant Real := V (7);
      M : constant Real := V (8);
   begin
      if not Within (Beta, 0.0, Half_Pi) or else not (Beta > 0.0 and then Beta < Half_Pi) then
         return Fail ("beta");
      elsif not Above (H, 0.0) then
         return Fail ("h");
      elsif not Above (Gamma, 0.0) then
         return Fail ("gamma");
      elsif not Above (Gsat, 0.0) then
         return Fail ("gamma_sat");
      elsif not Above (Gw, 0.0) then
         return Fail ("gamma_w");
      elsif not At_Least (C, 0.0) then
         return Fail ("c");
      elsif not Within (Phi, 0.0, Half_Pi) then
         return Fail ("phi");
      elsif not Within (M, 0.0, 1.0) then
         return Fail ("m");
      end if;
      declare
         Sb : constant Real := Sin (Beta);
         Cb : constant Real := Cos (Beta);
         Cp : constant Real := Cos (Phi);
         Tp : constant Real := Sin (Phi) / Cp;
         W : constant Real := Gamma * (1.0 - M) + Gsat * M;
         Eff : constant Real := W - Gw * M;
         N : constant Real := C + Eff * H * Cb * Cb * Tp;
         Tau : constant Real := W * H * Sb * Cb;
         F : constant Real := N / Tau;
         function D (Dn, Dt : Real) return Real is ((Dn - F * Dt) / Tau);
      begin
         return Done
           (F,
            To_Gradient
              ([D (-2.0 * Eff * H * Tp * Cb * Sb, W * H * (Cb * Cb - Sb * Sb)),
                D (Eff * Cb * Cb * Tp, W * Sb * Cb),
                D ((1.0 - M) * H * Cb * Cb * Tp, (1.0 - M) * H * Sb * Cb),
                D (M * H * Cb * Cb * Tp, M * H * Sb * Cb),
                D (-M * H * Cb * Cb * Tp, 0.0),
                1.0 / Tau,
                D (Eff * H * Cb * Cb / (Cp * Cp), 0.0),
                D ((Gsat - Gamma - Gw) * H * Cb * Cb * Tp, (Gsat - Gamma) * H * Sb * Cb)]));
      end;
   end Eval_Infinite_Water;

end Ricemath_Geotech.Slope_Core;
