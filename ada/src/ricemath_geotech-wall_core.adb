with Ada.Numerics;
with Ricemath_Geotech.Dual;

package body Ricemath_Geotech.Wall_Core is

   use Ricemath_Geotech.Dual;

   Half_Pi  : constant Real := Ada.Numerics.Pi / 2.0;
   Third_Pi : constant Real := Ada.Numerics.Pi / 4.0 * 2.0 / 3.0 * 2.0;

   function To_Result (E : Eval) return Result is
     (Status => E.Status, Argument => E.Argument, Value => E.Value);

   function Within (X, Lo, Hi : Real) return Boolean is (Is_Finite (X) and then X >= Lo and then X <= Hi);

   --  The value must be finite. As in the Rust crate, a derivative that is not finite is not an
   --  error of the plain call: the propagated forms find it from the standard deviation.
   function Finish (R : Dual.Dual) return Eval is
   begin
      if Is_Finite (R.V) then
         return (Value => R.V, Grad => R.D, others => <>);
      end if;
      return (Status => Not_Finite, Argument => Names.To_Bounded_String ("result"), others => <>);
   end Finish;

   --  One result of a helper: Failed with the argument name, or the value.
   type Step is record
      Bad  : Boolean := False;
      Name : Names.Bounded_String := Names.Null_Bounded_String;
      K    : Dual.Dual;
   end record;

   function Failed (Argument : String) return Step is
     (Bad => True, Name => Names.To_Bounded_String (Argument), K => <>);

   function Quit (S : Step) return Eval is (Fail (Names.To_String (S.Name)));

   type Dual_Array is array (Positive range <>) of Dual.Dual;

   function Inputs (V : V_Array) return Dual_Array is
      R : Dual_Array (1 .. V'Length);
   begin
      for I in R'Range loop
         R (I) := Var (V (V'First + I - 1), I);
      end loop;
      return R;
   end Inputs;

   --  Rankine -------------------------------------------------------------------------------------

   function Rankine_Check (Phi, Beta : Real) return String is
   begin
      if not Within (Phi, 0.0, Half_Pi) then
         return "phi";
      elsif not Within (Beta, 0.0, Half_Pi) then
         return "beta";
      elsif Beta > Phi then
         return "beta";
      end if;
      return "";
   end Rankine_Check;

   function Eval_Rankine_Ka (S : Settings_Type; V : V_Array) return Eval is
      pragma Unreferenced (S);
      X : constant Dual_Array := Inputs (V);
   begin
      if Rankine_Check (V (1), V (2)) /= "" then
         return Fail (Rankine_Check (V (1), V (2)));
      end if;
      declare
         Cb : constant Dual.Dual := Cos (X (2));
         Cp : constant Dual.Dual := Cos (X (1));
         Sq : constant Dual.Dual := Sqrt (Cb * Cb - Cp * Cp);
      begin
         return Finish (Cb * (Cb - Sq) / (Cb + Sq));
      end;
   end Eval_Rankine_Ka;

   function Eval_Rankine_Kp (S : Settings_Type; V : V_Array) return Eval is
      pragma Unreferenced (S);
      X : constant Dual_Array := Inputs (V);
   begin
      if Rankine_Check (V (1), V (2)) /= "" then
         return Fail (Rankine_Check (V (1), V (2)));
      end if;
      declare
         Cb : constant Dual.Dual := Cos (X (2));
         Cp : constant Dual.Dual := Cos (X (1));
         Sq : constant Dual.Dual := Sqrt (Cb * Cb - Cp * Cp);
      begin
         return Finish (Cb * (Cb + Sq) / (Cb - Sq));
      end;
   end Eval_Rankine_Kp;

   function Eval_Rankine_Tension_Crack_Depth (S : Settings_Type; V : V_Array) return Eval is
      pragma Unreferenced (S);
      X : constant Dual_Array := Inputs (V);
   begin
      if not At_Least (V (1), 0.0) then
         return Fail ("c");
      elsif not Above (V (2), 0.0) then
         return Fail ("gamma");
      elsif not Above (V (3), 0.0) then
         return Fail ("ka");
      end if;
      return Finish (X (1) * 2.0 / (X (2) * Sqrt (X (3))));
   end Eval_Rankine_Tension_Crack_Depth;

   --  Lateral force ---------------------------------------------------------------------------------

   function Eval_Lateral (Output : Lateral_Output; Active : Boolean; V : V_Array) return Eval is
      X : constant Dual_Array := Inputs (V);
      K : constant Dual.Dual := X (1);
      G : constant Dual.Dual := X (2);
      H : constant Dual.Dual := X (3);
      C : constant Dual.Dual := X (4);
      Q : constant Dual.Dual := X (5);
   begin
      if not Above (K.V, 0.0) then
         return Fail ("k");
      elsif not Above (G.V, 0.0) then
         return Fail ("gamma");
      elsif not Above (H.V, 0.0) then
         return Fail ("h");
      elsif not At_Least (C.V, 0.0) then
         return Fail ("c");
      elsif not At_Least (Q.V, 0.0) then
         return Fail ("surcharge");
      end if;
      declare
         Two_C_Rk : constant Dual.Dual := C * 2.0 * Sqrt (K);
         Top      : constant Dual.Dual := (if Active then K * Q - Two_C_Rk else K * Q + Two_C_Rk);
         Bottom   : constant Dual.Dual := Top + K * G * H;
         Kept_F   : constant Dual.Dual := H * (Top + Bottom) / 2.0;
         Sum      : constant Dual.Dual := Top + Bottom;
         Cut      : constant Boolean := Top.V < 0.0 and then Active;
         Hp       : constant Dual.Dual := Bottom / (K * G);
         Cut_F    : constant Dual.Dual :=
           (if not Cut then Kept_F elsif Bottom.V <= 0.0 then Const (0.0) else Bottom * Hp / 2.0);
         Kept_Ok  : constant Boolean := abs Sum.V > 0.0;
      begin
         case Output is
            when Top_Pressure =>
               return Finish (Top);
            when Bottom_Pressure =>
               return Finish (Bottom);
            when Force_Kept =>
               return Finish (Kept_F);
            when Arm_Kept =>
               if not Kept_Ok then
                  return Fail ("surcharge");
               end if;
               return Finish (H * (Top * 2.0 + Bottom) / (Sum * 3.0));
            when Force_Cut =>
               return Finish (Cut_F);
            when Arm_Cut =>
               if not Cut then
                  if not Kept_Ok then
                     return Fail ("surcharge");
                  end if;
                  return Finish (H * (Top * 2.0 + Bottom) / (Sum * 3.0));
               elsif Bottom.V <= 0.0 then
                  return Fail ("h");
               end if;
               return Finish (Hp / 3.0);
         end case;
      end;
   end Eval_Lateral;

   function Eval_Lateral_Top_Active (S : Settings_Type; V : V_Array) return Eval is
     (Eval_Lateral (Top_Pressure, True, V));
   function Eval_Lateral_Bottom_Active (S : Settings_Type; V : V_Array) return Eval is
     (Eval_Lateral (Bottom_Pressure, True, V));
   function Eval_Lateral_Force_Kept_Active (S : Settings_Type; V : V_Array) return Eval is
     (Eval_Lateral (Force_Kept, True, V));
   function Eval_Lateral_Arm_Kept_Active (S : Settings_Type; V : V_Array) return Eval is
     (Eval_Lateral (Arm_Kept, True, V));
   function Eval_Lateral_Force_Cut_Active (S : Settings_Type; V : V_Array) return Eval is
     (Eval_Lateral (Force_Cut, True, V));
   function Eval_Lateral_Arm_Cut_Active (S : Settings_Type; V : V_Array) return Eval is
     (Eval_Lateral (Arm_Cut, True, V));
   function Eval_Lateral_Top_Passive (S : Settings_Type; V : V_Array) return Eval is
     (Eval_Lateral (Top_Pressure, False, V));
   function Eval_Lateral_Bottom_Passive (S : Settings_Type; V : V_Array) return Eval is
     (Eval_Lateral (Bottom_Pressure, False, V));
   function Eval_Lateral_Force_Kept_Passive (S : Settings_Type; V : V_Array) return Eval is
     (Eval_Lateral (Force_Kept, False, V));
   function Eval_Lateral_Arm_Kept_Passive (S : Settings_Type; V : V_Array) return Eval is
     (Eval_Lateral (Arm_Kept, False, V));
   function Eval_Lateral_Force_Cut_Passive (S : Settings_Type; V : V_Array) return Eval is
     (Eval_Lateral (Force_Cut, False, V));
   function Eval_Lateral_Arm_Cut_Passive (S : Settings_Type; V : V_Array) return Eval is
     (Eval_Lateral (Arm_Cut, False, V));

   --  Coulomb and Mononobe-Okabe -------------------------------------------------------------------

   function Trig_Check (Phi, Delta_Angle, Beta, Theta : Real) return String is
   begin
      if not Within (Phi, 0.0, Half_Pi) then
         return "phi";
      elsif not Within (Delta_Angle, 0.0, Phi) then
         return "delta";
      elsif not Within (Beta, -Half_Pi, Half_Pi) then
         return "beta";
      elsif not Within (Theta, -Third_Pi, Third_Pi) then
         return "theta";
      end if;
      return "";
   end Trig_Check;

   --  Active coefficient with the seismic angle Psi (0 gives Coulomb). X is phi, delta, beta, theta, psi.
   function Active_K (X : Dual_Array) return Step is
      Phi : constant Dual.Dual := X (1);
      Delta_Angle : constant Dual.Dual := X (2);
      Beta : constant Dual.Dual := X (3);
      Theta : constant Dual.Dual := X (4);
      Psi : constant Dual.Dual := X (5);
      Check : constant String := Trig_Check (Phi.V, Delta_Angle.V, Beta.V, Theta.V);
   begin
      if Check /= "" then
         return Failed (Check);
      elsif not Within (Psi.V, 0.0, Half_Pi) then
         return Failed ("psi");
      end if;
      declare
         R   : constant Dual.Dual := Phi - Beta - Psi;
      begin
         if R.V < 0.0 then
            return Failed ("phi-beta-psi");
         end if;
         declare
            Num  : constant Dual.Dual := Cos (Phi - Theta - Psi);
            N2   : constant Dual.Dual := Num * Num;
            Ct   : constant Dual.Dual := Cos (Theta);
            A    : constant Dual.Dual := Cos (Delta_Angle + Theta + Psi);
            Root : constant Dual.Dual := Sqrt ((Sin (Phi + Delta_Angle) * Sin (R)) / (A * Cos (Beta - Theta)));
            One  : constant Dual.Dual := Root + 1.0;
         begin
            return (Bad => False, Name => Names.Null_Bounded_String,
                    K => N2 / (Cos (Psi) * Ct * Ct * A * One * One));
         end;
      end;
   end Active_K;

   function Passive_K (X : Dual_Array) return Step is
      Phi : constant Dual.Dual := X (1);
      Delta_Angle : constant Dual.Dual := X (2);
      Beta : constant Dual.Dual := X (3);
      Theta : constant Dual.Dual := X (4);
      Psi : constant Dual.Dual := X (5);
      Check : constant String := Trig_Check (Phi.V, Delta_Angle.V, Beta.V, Theta.V);
   begin
      if Check /= "" then
         return Failed (Check);
      elsif not Within (Psi.V, 0.0, Half_Pi) then
         return Failed ("psi");
      end if;
      declare
         Num  : constant Dual.Dual := Cos (Phi + Theta - Psi);
         N2   : constant Dual.Dual := Num * Num;
         Ct   : constant Dual.Dual := Cos (Theta);
         A    : constant Dual.Dual := Cos (Delta_Angle - Theta + Psi);
         Root : constant Dual.Dual :=
           Sqrt ((Sin (Phi + Delta_Angle) * Sin (Phi + Beta - Psi)) / (A * Cos (Beta - Theta)));
         One  : constant Dual.Dual := 1.0 - Root;
      begin
         if One.V <= 0.0 then
            return Failed ("phi");
         end if;
         return (Bad => False, Name => Names.Null_Bounded_String,
                 K => N2 / (Cos (Psi) * Ct * Ct * A * One * One));
      end;
   end Passive_K;

   function Eval_Coulomb_Ka (S : Settings_Type; V : V_Array) return Eval is
      pragma Unreferenced (S);
      X : constant Dual_Array := Inputs (V);
      R : constant Step := Active_K ([X (1), X (2), X (3), X (4), Const (0.0)]);
   begin
      return (if R.Bad then Quit (R) else Finish (R.K));
   end Eval_Coulomb_Ka;

   function Eval_Coulomb_Kp (S : Settings_Type; V : V_Array) return Eval is
      pragma Unreferenced (S);
      X : constant Dual_Array := Inputs (V);
      R : constant Step := Passive_K ([X (1), X (2), X (3), X (4), Const (0.0)]);
   begin
      return (if R.Bad then Quit (R) else Finish (R.K));
   end Eval_Coulomb_Kp;

   function Eval_At_Rest_Coefficient (S : Settings_Type; V : V_Array) return Eval is
      pragma Unreferenced (S);
      X : constant Dual_Array := Inputs (V);
   begin
      if not Within (V (1), 0.0, Half_Pi) then
         return Fail ("phi");
      elsif not At_Least (V (2), 1.0) then
         return Fail ("ocr");
      end if;
      declare
         Sn : constant Dual.Dual := Sin (X (1));
      begin
         return Finish ((1.0 - Sn) * Pow (X (2), Sn));
      end;
   end Eval_At_Rest_Coefficient;

   --  Seismic coefficient: X is phi, delta, beta, theta, kh, kv.
   function Mono (Passive : Boolean; X : Dual_Array) return Step is
      Kh : constant Dual.Dual := X (5);
      Kv : constant Dual.Dual := X (6);
   begin
      if not At_Least (Kh.V, 0.0) then
         return Failed ("kh");
      elsif not Within (Kv.V, -1.0, 1.0) or else Kv.V >= 1.0 then
         return Failed ("kv");
      end if;
      declare
         Psi : constant Dual.Dual := Atan (Kh / (1.0 - Kv));
         Y   : constant Dual_Array (1 .. 5) := [X (1), X (2), X (3), X (4), Psi];
      begin
         return (if Passive then Passive_K (Y) else Active_K (Y));
      end;
   end Mono;

   function Eval_Mononobe_Okabe_Ka (S : Settings_Type; V : V_Array) return Eval is
      pragma Unreferenced (S);
      R : constant Step := Mono (False, Inputs (V));
   begin
      return (if R.Bad then Quit (R) else Finish (R.K));
   end Eval_Mononobe_Okabe_Ka;

   function Eval_Mononobe_Okabe_Kp (S : Settings_Type; V : V_Array) return Eval is
      pragma Unreferenced (S);
      R : constant Step := Mono (True, Inputs (V));
   begin
      return (if R.Bad then Quit (R) else Finish (R.K));
   end Eval_Mononobe_Okabe_Kp;

   function Eval_Mononobe_Okabe_Force (S : Settings_Type; V : V_Array) return Eval is
      pragma Unreferenced (S);
      X : constant Dual_Array := Inputs (V);
   begin
      if not Above (V (7), 0.0) then
         return Fail ("gamma");
      elsif not Above (V (8), 0.0) then
         return Fail ("h");
      end if;
      declare
         R : constant Step := Mono (False, X (1 .. 6));
      begin
         if R.Bad then
            return Quit (R);
         end if;
         return Finish (X (7) * X (8) * X (8) * (1.0 - X (6)) * R.K / 2.0);
      end;
   end Eval_Mononobe_Okabe_Force;

   --  Stability of a gravity wall ---------------------------------------------------------------------

   function Eval_Overturning_Safety_Factor (S : Settings_Type; V : V_Array) return Eval is
      pragma Unreferenced (S);
      X : constant Dual_Array := Inputs (V);
   begin
      if not Above (V (1), 0.0) then
         return Fail ("resisting_moment");
      elsif not Above (V (2), 0.0) then
         return Fail ("overturning_moment");
      end if;
      return Finish (X (1) / X (2));
   end Eval_Overturning_Safety_Factor;

   function Eval_Sliding_Safety_Factor (S : Settings_Type; V : V_Array) return Eval is
      pragma Unreferenced (S);
      X : constant Dual_Array := Inputs (V);
   begin
      if not Above (V (1), 0.0) then
         return Fail ("vertical");
      elsif not Within (V (2), 0.0, Half_Pi) then
         return Fail ("base_friction");
      elsif not At_Least (V (3), 0.0) then
         return Fail ("adhesion");
      elsif not Above (V (4), 0.0) then
         return Fail ("b");
      elsif not At_Least (V (5), 0.0) then
         return Fail ("passive");
      elsif not Above (V (6), 0.0) then
         return Fail ("horizontal");
      end if;
      declare
         T : constant Dual.Dual := Sin (X (2)) / Cos (X (2));
      begin
         return Finish ((X (1) * T + X (3) * X (4) + X (5)) / X (6));
      end;
   end Eval_Sliding_Safety_Factor;

   function Eval_Eccentricity (S : Settings_Type; V : V_Array) return Eval is
      pragma Unreferenced (S);
      X : constant Dual_Array := Inputs (V);
   begin
      if not Above (V (1), 0.0) then
         return Fail ("b");
      elsif not At_Least (V (2), 0.0) then
         return Fail ("resisting_moment");
      elsif not At_Least (V (3), 0.0) then
         return Fail ("overturning_moment");
      elsif not Above (V (4), 0.0) then
         return Fail ("vertical");
      end if;
      return Finish (X (1) / 2.0 - (X (2) - X (3)) / X (4));
   end Eval_Eccentricity;

   function Eval_Base_Pressure_Max (S : Settings_Type; V : V_Array) return Eval is
      pragma Unreferenced (S);
      X : constant Dual_Array := Inputs (V);
   begin
      if not Above (V (1), 0.0) then
         return Fail ("vertical");
      elsif not Above (V (2), 0.0) then
         return Fail ("b");
      elsif not Is_Finite (V (3)) then
         return Fail ("e");
      end if;
      declare
         Vv  : constant Dual.Dual := X (1);
         B   : constant Dual.Dual := X (2);
         Ea  : constant Dual.Dual := Abs_Of (X (3));
         Arm : constant Dual.Dual := B / 2.0 - Ea;
      begin
         if Arm.V <= 0.0 then
            return Fail ("e");
         elsif Ea.V <= B.V / 6.0 then
            return Finish (Vv / B * (Ea * 6.0 / B + 1.0));
         end if;
         return Finish (Vv * 2.0 / (Arm * 3.0));
      end;
   end Eval_Base_Pressure_Max;

   function Eval_Base_Pressure_Min (S : Settings_Type; V : V_Array) return Eval is
      pragma Unreferenced (S);
      X : constant Dual_Array := Inputs (V);
   begin
      if not Above (V (1), 0.0) then
         return Fail ("vertical");
      elsif not Above (V (2), 0.0) then
         return Fail ("b");
      elsif not Is_Finite (V (3)) or else abs V (3) >= V (2) / 2.0 then
         return Fail ("e");
      end if;
      declare
         Vv : constant Dual.Dual := X (1);
         B  : constant Dual.Dual := X (2);
         Ea : constant Dual.Dual := Abs_Of (X (3));
      begin
         if Ea.V <= B.V / 6.0 then
            return Finish (Vv / B * (1.0 - Ea * 6.0 / B));
         end if;
         return Finish (Const (0.0));
      end;
   end Eval_Base_Pressure_Min;

end Ricemath_Geotech.Wall_Core;
