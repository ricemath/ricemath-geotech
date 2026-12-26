with Ada.Numerics;
with Ada.Numerics.Long_Elementary_Functions;

package body Ricemath_Geotech.Pile_Core is

   use Ada.Numerics.Long_Elementary_Functions;

   Half_Pi : constant Real := Ada.Numerics.Pi / 2.0;

   function Eval_Alpha_Side (S : Settings_Type; V : Real_Array) return Eval is
      pragma Unreferenced (S);
      A : constant Real := V (1);
      Cu : constant Real := V (2);
      P : constant Real := V (3);
      L : constant Real := V (4);
   begin
      if not At_Least (A, 0.0) then
         return Fail ("alpha");
      elsif not At_Least (Cu, 0.0) then
         return Fail ("cu");
      elsif not Above (P, 0.0) then
         return Fail ("p");
      elsif not Above (L, 0.0) then
         return Fail ("l");
      end if;
      return Done (A * Cu * P * L, To_Gradient ([Cu * P * L, A * P * L, A * Cu * L, A * Cu * P]));
   end Eval_Alpha_Side;

   function Eval_Beta (S : Settings_Type; V : Real_Array) return Eval is
      pragma Unreferenced (S);
      K : constant Real := V (1);
      Delta_A : constant Real := V (2);
   begin
      if not At_Least (K, 0.0) then
         return Fail ("k");
      elsif not Within (Delta_A, 0.0, Half_Pi) or else Delta_A >= Half_Pi then
         return Fail ("delta");
      end if;
      declare
         T : constant Real := Sin (Delta_A) / Cos (Delta_A);
         C : constant Real := Cos (Delta_A);
      begin
         return Done (K * T, To_Gradient ([T, K / (C * C)]));
      end;
   end Eval_Beta;

   function Eval_Beta_Side (S : Settings_Type; V : Real_Array) return Eval is
      pragma Unreferenced (S);
      B : constant Real := V (1);
      Sv : constant Real := V (2);
      P : constant Real := V (3);
      L : constant Real := V (4);
   begin
      if not At_Least (B, 0.0) then
         return Fail ("beta");
      elsif not At_Least (Sv, 0.0) then
         return Fail ("sigma_v_eff");
      elsif not Above (P, 0.0) then
         return Fail ("p");
      elsif not Above (L, 0.0) then
         return Fail ("l");
      end if;
      return Done (B * Sv * P * L, To_Gradient ([Sv * P * L, B * P * L, B * Sv * L, B * Sv * P]));
   end Eval_Beta_Side;

   function Eval_Tip (S : Settings_Type; V : Real_Array) return Eval is
      pragma Unreferenced (S);
      Area : constant Real := V (1);
      C : constant Real := V (2);
      Nc : constant Real := V (3);
      Sv : constant Real := V (4);
      Nq : constant Real := V (5);
   begin
      if not Above (Area, 0.0) then
         return Fail ("area");
      elsif not At_Least (C, 0.0) then
         return Fail ("c");
      elsif not At_Least (Nc, 0.0) then
         return Fail ("nc");
      elsif not At_Least (Sv, 0.0) then
         return Fail ("sigma_v_eff");
      elsif not At_Least (Nq, 0.0) then
         return Fail ("nq");
      end if;
      return Done (Area * (C * Nc + Sv * Nq),
                   To_Gradient ([C * Nc + Sv * Nq, Area * Nc, Area * C, Area * Nq, Area * Sv]));
   end Eval_Tip;

   function Eval_Allowable (S : Settings_Type; V : Real_Array) return Eval is
      pragma Unreferenced (S);
      Q : constant Real := V (1);
      Fs : constant Real := V (2);
   begin
      if not At_Least (Q, 0.0) then
         return Fail ("q_ult");
      elsif not Above (Fs, 0.0) then
         return Fail ("fs");
      end if;
      return Done (Q / Fs, To_Gradient ([1.0 / Fs, -Q / (Fs * Fs)]));
   end Eval_Allowable;

   function Eval_Alpha_Transition (S : Settings_Type; V : Real_Array) return Eval is
      pragma Unreferenced (S);
      Su : constant Real := V (1);
      Pa : constant Real := V (2);
      Coef : constant Real := V (3);
      Ex : constant Real := V (4);
   begin
      if not Above (Su, 0.0) then
         return Fail ("su");
      elsif not Above (Pa, 0.0) then
         return Fail ("pa");
      elsif not Above (Coef, 0.0) then
         return Fail ("coefficient");
      elsif not Is_Finite (Ex) then
         return Fail ("exponent");
      end if;
      declare
         R : constant Real := Su / Pa;
         Pw : constant Real := R ** Ex;
         Val : constant Real := Pw * Coef;
      begin
         return Done (Val, To_Gradient ([Ex * Val / Su, -Ex * Val / Pa, Pw, Val * Log (R)]));
      end;
   end Eval_Alpha_Transition;

   function Eval_Block (S : Settings_Type; V : Real_Array) return Eval is
      pragma Unreferenced (S);
      B : constant Real := V (1);
      L : constant Real := V (2);
      Z : constant Real := V (3);
      Side : constant Real := V (4);
      Base : constant Real := V (5);
   begin
      if not Above (B, 0.0) then
         return Fail ("b");
      elsif not Above (L, 0.0) then
         return Fail ("l");
      elsif not Above (Z, 0.0) then
         return Fail ("z");
      elsif not At_Least (Side, 0.0) then
         return Fail ("side_shear");
      elsif not At_Least (Base, 0.0) then
         return Fail ("base_resistance");
      end if;
      return Done ((B + L) * Z * Side * 2.0 + B * L * Base,
                   To_Gradient ([2.0 * Z * Side + L * Base, 2.0 * Z * Side + B * Base,
                                 2.0 * (B + L) * Side, 2.0 * (B + L) * Z, B * L]));
   end Eval_Block;

   function Eval_Group (S : Settings_Type; V : Real_Array) return Eval is
      pragma Unreferenced (S);
      N : constant Real := V (1);
      Single : constant Real := V (2);
      Eff : constant Real := V (3);
      Block : constant Real := V (4);
   begin
      if not At_Least (N, 1.0) then
         return Fail ("n");
      elsif not At_Least (Single, 0.0) then
         return Fail ("single");
      elsif not (Is_Finite (Eff) and then Eff > 0.0 and then Eff <= 1.0) then
         return Fail ("efficiency");
      elsif not At_Least (Block, 0.0) then
         return Fail ("block");
      end if;
      declare
         Sum : constant Real := N * Single * Eff;
      begin
         if Sum <= Block then
            return Done (Sum, To_Gradient ([Single * Eff, N * Eff, N * Single, 0.0]));
         end if;
         return Done (Block, To_Gradient ([0.0, 0.0, 0.0, 1.0]));
      end;
   end Eval_Group;

end Ricemath_Geotech.Pile_Core;
