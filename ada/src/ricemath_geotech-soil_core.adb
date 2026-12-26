with Ada.Numerics;
with Ada.Numerics.Long_Elementary_Functions;

package body Ricemath_Geotech.Soil_Core is

   use Ada.Numerics.Long_Elementary_Functions;

   Half_Pi : constant Real := Ada.Numerics.Pi / 2.0;
   type Eval_List is array (Positive range <>) of Eval;

   function To_Result (E : Eval) return Result is
   begin
      return (Status => E.Status, Argument => E.Argument, Value => E.Value);
   end To_Result;

   function Grad (A : Real := 0.0; B : Real := 0.0; C : Real := 0.0; D : Real := 0.0)
     return Gradient_Array is (1 => A, 2 => B, 3 => C, 4 => D, others => 0.0);

   function Water_Ok (S : Settings_Type) return Boolean is (Above (S.Unit_Weight_Water.Value, 0.0));

   function Eval_Void_Ratio_From_Porosity (S : Settings_Type; V : V_Array) return Eval is
      pragma Unreferenced (S);
      N : constant Real := V (1);
   begin
      if not (Is_Finite (N) and then N >= 0.0 and then N < 1.0) then
         return Fail ("porosity");
      end if;
      declare
         D : constant Real := 1.0 - N;
      begin
         return Done (N / D, Grad (1.0 / (D * D)));
      end;
   end Eval_Void_Ratio_From_Porosity;

   function Eval_Porosity_From_Void_Ratio (S : Settings_Type; V : V_Array) return Eval is
      pragma Unreferenced (S);
      E : constant Real := V (1);
   begin
      if not At_Least (E, 0.0) then
         return Fail ("void_ratio");
      end if;
      return Done (E / (1.0 + E), Grad (1.0 / ((1.0 + E) * (1.0 + E))));
   end Eval_Porosity_From_Void_Ratio;

   function Eval_Void_Ratio_From_Volumes (S : Settings_Type; V : V_Array) return Eval is
      pragma Unreferenced (S);
      Vv : constant Real := V (1);
      Vs : constant Real := V (2);
   begin
      if not At_Least (Vv, 0.0) then
         return Fail ("void_volume");
      elsif not Above (Vs, 0.0) then
         return Fail ("solid_volume");
      end if;
      return Done (Vv / Vs, Grad (1.0 / Vs, -Vv / (Vs * Vs)));
   end Eval_Void_Ratio_From_Volumes;

   function Eval_Porosity_From_Volumes (S : Settings_Type; V : V_Array) return Eval is
      pragma Unreferenced (S);
      Vv : constant Real := V (1);
      Vt : constant Real := V (2);
   begin
      if not At_Least (Vv, 0.0) then
         return Fail ("void_volume");
      elsif not Above (Vt, 0.0) then
         return Fail ("total_volume");
      elsif Vv > Vt then
         return Fail ("void_volume");
      end if;
      return Done (Vv / Vt, Grad (1.0 / Vt, -Vv / (Vt * Vt)));
   end Eval_Porosity_From_Volumes;

   function Eval_Degree_Of_Saturation (S : Settings_Type; V : V_Array) return Eval is
      pragma Unreferenced (S);
      Vw : constant Real := V (1);
      Vv : constant Real := V (2);
   begin
      if not At_Least (Vw, 0.0) then
         return Fail ("water_volume");
      elsif not Above (Vv, 0.0) then
         return Fail ("void_volume");
      elsif Vw > Vv then
         return Fail ("water_volume");
      end if;
      return Done (Vw / Vv, Grad (1.0 / Vv, -Vw / (Vv * Vv)));
   end Eval_Degree_Of_Saturation;

   function Eval_Water_Content (S : Settings_Type; V : V_Array) return Eval is
      pragma Unreferenced (S);
      Mw : constant Real := V (1);
      Ms : constant Real := V (2);
   begin
      if not At_Least (Mw, 0.0) then
         return Fail ("water_mass");
      elsif not Above (Ms, 0.0) then
         return Fail ("solid_mass");
      end if;
      return Done (Mw / Ms, Grad (1.0 / Ms, -Mw / (Ms * Ms)));
   end Eval_Water_Content;

   function Eval_Saturation_From_Water_Content (S : Settings_Type; V : V_Array) return Eval is
      pragma Unreferenced (S);
      W  : constant Real := V (1);
      Gs : constant Real := V (2);
      E  : constant Real := V (3);
   begin
      if not At_Least (W, 0.0) then
         return Fail ("water_content");
      elsif not Above (Gs, 0.0) then
         return Fail ("specific_gravity");
      elsif not Above (E, 0.0) then
         return Fail ("void_ratio");
      end if;
      declare
         Sr : constant Real := W * Gs / E;
      begin
         if Sr > 1.0 then
            return Fail ("water_content");
         end if;
         return Done (Sr, Grad (Gs / E, W / E, -Sr / E));
      end;
   end Eval_Saturation_From_Water_Content;

   --  The check of Gs and e of the four unit weights; the name of the argument at fault, or "".
   function Phase_Inputs (Gs, E : Real) return String is
     (if not Above (Gs, 0.0) then "specific_gravity"
      elsif not At_Least (E, 0.0) then "void_ratio" else "");

   function Eval_Unit_Weight_Dry (S : Settings_Type; V : V_Array) return Eval is
      Gs : constant Real := V (1);
      E  : constant Real := V (2);
      Bad : constant String := Phase_Inputs (Gs, E);
   begin
      if Bad /= "" then
         return Fail (Bad);
      elsif not Water_Ok (S) then
         return Fail ("unit_weight_water");
      end if;
      declare
         Gw : constant Real := S.Unit_Weight_Water.Value;
         D  : constant Real := 1.0 + E;
      begin
         return Done (Gs * Gw / D, Grad (Gw / D, -Gs * Gw / (D * D)), Gs / D);
      end;
   end Eval_Unit_Weight_Dry;

   function Eval_Unit_Weight_Moist (S : Settings_Type; V : V_Array) return Eval is
      Gs : constant Real := V (1);
      E  : constant Real := V (2);
      Sr : constant Real := V (3);
      Bad : constant String := Phase_Inputs (Gs, E);
   begin
      if Bad /= "" then
         return Fail (Bad);
      elsif not At_Least (Sr, 0.0) or else Sr > 1.0 then
         return Fail ("saturation");
      elsif not Water_Ok (S) then
         return Fail ("unit_weight_water");
      end if;
      declare
         Gw : constant Real := S.Unit_Weight_Water.Value;
         D  : constant Real := 1.0 + E;
      begin
         return Done ((Gs + Sr * E) * Gw / D,
                      Grad (Gw / D, Gw * (Sr - Gs) / (D * D), E * Gw / D),
                      (Gs + Sr * E) / D);
      end;
   end Eval_Unit_Weight_Moist;

   function Eval_Unit_Weight_Saturated (S : Settings_Type; V : V_Array) return Eval is
      Gs : constant Real := V (1);
      E  : constant Real := V (2);
      Bad : constant String := Phase_Inputs (Gs, E);
   begin
      if Bad /= "" then
         return Fail (Bad);
      elsif not Water_Ok (S) then
         return Fail ("unit_weight_water");
      end if;
      declare
         Gw : constant Real := S.Unit_Weight_Water.Value;
         D  : constant Real := 1.0 + E;
      begin
         return Done ((Gs + E) * Gw / D, Grad (Gw / D, Gw * (1.0 - Gs) / (D * D)), (Gs + E) / D);
      end;
   end Eval_Unit_Weight_Saturated;

   function Eval_Unit_Weight_Buoyant (S : Settings_Type; V : V_Array) return Eval is
      Sat : constant Eval := Eval_Unit_Weight_Saturated (S, V);
      Gs  : constant Real := V (1);
      E   : constant Real := V (2);
   begin
      if Sat.Status /= Ok then
         return Sat;
      end if;
      declare
         Gw : constant Real := S.Unit_Weight_Water.Value;
         D  : constant Real := 1.0 + E;
      begin
         return Done (Sat.Value - Gw, Grad (Gw / D, -(Gs - 1.0) * Gw / (D * D)), (Gs - 1.0) / D);
      end;
   end Eval_Unit_Weight_Buoyant;

   function Eval_Relative_Density (S : Settings_Type; V : V_Array) return Eval is
      pragma Unreferenced (S);
      E : constant Real := V (1);
      Emax : constant Real := V (2);
      Emin : constant Real := V (3);
   begin
      if not At_Least (E, 0.0) then
         return Fail ("void_ratio");
      elsif not At_Least (Emin, 0.0) then
         return Fail ("e_min");
      elsif not Is_Finite (Emax) or else Emax <= Emin then
         return Fail ("e_max");
      end if;
      declare
         R : constant Real := Emax - Emin;
      begin
         return Done ((Emax - E) / R,
                      Grad (-1.0 / R, (E - Emin) / (R * R), (Emax - E) / (R * R)));
      end;
   end Eval_Relative_Density;

   function Eval_Effective_Vertical_Stress (S : Settings_Type; V : V_Array) return Eval is
      pragma Unreferenced (S);
   begin
      if not At_Least (V (1), 0.0) then
         return Fail ("total_stress");
      elsif not Is_Finite (V (2)) then
         return Fail ("pore_pressure");
      end if;
      return Done (V (1) - V (2), Grad (1.0, -1.0));
   end Eval_Effective_Vertical_Stress;

   function Eval_Darcy_Velocity (S : Settings_Type; V : V_Array) return Eval is
      pragma Unreferenced (S);
   begin
      if not Above (V (1), 0.0) then
         return Fail ("permeability");
      elsif not Is_Finite (V (2)) then
         return Fail ("gradient");
      end if;
      return Done (V (1) * V (2), Grad (V (2), V (1)));
   end Eval_Darcy_Velocity;

   function Eval_Darcy_Flow (S : Settings_Type; V : V_Array) return Eval is
      pragma Unreferenced (S);
      K : constant Real := V (1);
      I : constant Real := V (2);
      A : constant Real := V (3);
   begin
      if not Above (K, 0.0) then
         return Fail ("permeability");
      elsif not Is_Finite (I) then
         return Fail ("gradient");
      elsif not Above (A, 0.0) then
         return Fail ("area");
      end if;
      return Done (K * I * A, Grad (I * A, K * A, K * I));
   end Eval_Darcy_Flow;

   function Eval_Seepage_Velocity (S : Settings_Type; V : V_Array) return Eval is
      pragma Unreferenced (S);
      K : constant Real := V (1);
      I : constant Real := V (2);
      N : constant Real := V (3);
   begin
      if not Above (K, 0.0) then
         return Fail ("permeability");
      elsif not Is_Finite (I) then
         return Fail ("gradient");
      elsif not Above (N, 0.0) or else N > 1.0 then
         return Fail ("porosity");
      end if;
      declare
         Q : constant Real := K * I / N;
      begin
         return Done (Q, Grad (I / N, K / N, -Q / N));
      end;
   end Eval_Seepage_Velocity;

   function Eval_Critical_Hydraulic_Gradient (S : Settings_Type; V : V_Array) return Eval is
      pragma Unreferenced (S);
      Gs : constant Real := V (1);
      E  : constant Real := V (2);
   begin
      if not At_Least (Gs, 1.0) then
         return Fail ("specific_gravity");
      elsif not At_Least (E, 0.0) then
         return Fail ("void_ratio");
      end if;
      declare
         D : constant Real := 1.0 + E;
      begin
         return Done ((Gs - 1.0) / D, Grad (1.0 / D, -(Gs - 1.0) / (D * D)));
      end;
   end Eval_Critical_Hydraulic_Gradient;

   function Eval_Exit_Gradient_Safety (S : Settings_Type; V : V_Array) return Eval is
      pragma Unreferenced (S);
      Ic : constant Real := V (1);
      Ie : constant Real := V (2);
   begin
      if not At_Least (Ic, 0.0) then
         return Fail ("critical_gradient");
      elsif not Above (Ie, 0.0) then
         return Fail ("exit_gradient");
      end if;
      return Done (Ic / Ie, Grad (1.0 / Ie, -Ic / (Ie * Ie)));
   end Eval_Exit_Gradient_Safety;

   function Eval_Mohr_Coulomb_Shear_Strength (S : Settings_Type; V : V_Array) return Eval is
      pragma Unreferenced (S);
      C   : constant Real := V (1);
      Sig : constant Real := V (2);
      Phi : constant Real := V (3);
   begin
      if not At_Least (C, 0.0) then
         return Fail ("cohesion");
      elsif not At_Least (Sig, 0.0) then
         return Fail ("effective_stress");
      elsif not (Phi >= 0.0 and then Phi < Half_Pi) then
         return Fail ("friction_angle");
      end if;
      declare
         T : constant Real := Tan (Phi);
      begin
         return Done (C + Sig * T, Grad (1.0, T, Sig * (1.0 + T * T)));
      end;
   end Eval_Mohr_Coulomb_Shear_Strength;

   function Eval_Mohr_Coulomb_Safety (S : Settings_Type; V : V_Array) return Eval is
      pragma Unreferenced (S);
      S1  : constant Real := V (1);
      S3  : constant Real := V (2);
      C   : constant Real := V (3);
      Phi : constant Real := V (4);
   begin
      if not At_Least (S3, 0.0) then
         return Fail ("minor_stress");
      elsif not Is_Finite (S1) or else S1 <= S3 then
         return Fail ("major_stress");
      elsif not At_Least (C, 0.0) then
         return Fail ("cohesion");
      elsif not (Phi >= 0.0 and then Phi < Half_Pi) then
         return Fail ("friction_angle");
      end if;
      declare
         Sn : constant Real := Sin (Phi);
         Cs : constant Real := Cos (Phi);
         P  : constant Real := (S1 + S3) / 2.0;
         Q  : constant Real := (S1 - S3) / 2.0;
         Strength : constant Real := C * Cs + P * Sn;
         A  : constant Real := Sn / (2.0 * Q);
         B  : constant Real := Strength / (2.0 * Q * Q);
      begin
         return Done (Strength / Q, Grad (A - B, A + B, Cs / Q, (P * Cs - C * Sn) / Q));
      end;
   end Eval_Mohr_Coulomb_Safety;

   function Unit_Weights_With (S : Settings_Type; Gs, E, Sr : Real) return Unit_Weights_Result is
      A : constant Eval := Eval_Unit_Weight_Dry (S, (Gs, E));
      B : constant Eval := Eval_Unit_Weight_Moist (S, (Gs, E, Sr));
      C : constant Eval := Eval_Unit_Weight_Saturated (S, (Gs, E));
      D : constant Eval := Eval_Unit_Weight_Buoyant (S, (Gs, E));
   begin
      for X of Eval_List'(A, B, C, D) loop
         if X.Status /= Ok then
            return (Status => X.Status, Argument => X.Argument, others => 0.0);
         end if;
      end loop;
      return (Status => Ok, Argument => Names.Null_Bounded_String,
              Dry => A.Value, Moist => B.Value, Saturated => C.Value, Buoyant => D.Value);
   end Unit_Weights_With;

   function Relative_Density (E, E_Max, E_Min : Real) return Relative_Density_Result is
      X : constant Eval := Eval_Relative_Density (Settings.Default, (E, E_Max, E_Min));
   begin
      if X.Status /= Ok then
         return (Status => X.Status, Argument => X.Argument, others => <>);
      end if;
      return (Status => Ok, Argument => Names.Null_Bounded_String, Value => X.Value,
              Outside_Limits => not (X.Value >= 0.0 and then X.Value <= 1.0));
   end Relative_Density;

   function Layered_Vertical_Stress_With
     (S : Settings_Type; Thickness, Unit_Weight : Real_Array; Water_Depth, Z : Real)
      return Stress_Result
   is
      Top, Total, Pore : Real := 0.0;
      function Bad (Arg : String) return Stress_Result is
        (Status => Out_Of_Range, Argument => Names.To_Bounded_String (Arg), others => <>);
   begin
      if Thickness'Length = 0 or else Thickness'Length /= Unit_Weight'Length then
         return Bad ("thickness");
      elsif not (Water_Depth >= 0.0) then
         return Bad ("water_depth");
      elsif not Water_Ok (S) then
         return Bad ("unit_weight_water");
      end if;
      for I in 0 .. Thickness'Length - 1 loop
         declare
            H : constant Real := Thickness (Thickness'First + I);
            G : constant Real := Unit_Weight (Unit_Weight'First + I);
            Inside : Real;
         begin
            if not Above (H, 0.0) then
               return Bad ("thickness");
            elsif not Above (G, 0.0) then
               return Bad ("unit_weight");
            end if;
            Inside := Real'Min (Real'Max (Z - Top, 0.0), H);
            Total := Total + Inside * G;
            Top := Top + H;
         end;
      end loop;
      if not (Is_Finite (Z) and then Z >= 0.0 and then Z <= Top) then
         return Bad ("z");
      end if;
      Pore := S.Unit_Weight_Water.Value * Real'Max (Z - Water_Depth, 0.0);
      if not (Is_Finite (Total) and then Is_Finite (Pore)) then
         return (Status => Not_Finite, Argument => Names.To_Bounded_String ("result"), others => 0.0);
      end if;
      return (Status => Ok, Argument => Names.Null_Bounded_String,
              Total => Total, Pore => Pore, Effective => Total - Pore);
   end Layered_Vertical_Stress_With;

   function Darcy_Seepage (K, I, Area, Porosity : Real) return Seepage_Result is
      A : constant Eval := Eval_Darcy_Velocity (Settings.Default, (K, I));
      B : constant Eval := Eval_Darcy_Flow (Settings.Default, (K, I, Area));
      C : constant Eval := Eval_Seepage_Velocity (Settings.Default, (K, I, Porosity));
   begin
      for X of Eval_List'(A, B, C) loop
         if X.Status /= Ok then
            return (Status => X.Status, Argument => X.Argument, others => 0.0);
         end if;
      end loop;
      return (Status => Ok, Argument => Names.Null_Bounded_String,
              Velocity => A.Value, Flow => B.Value, Seepage_Velocity => C.Value);
   end Darcy_Seepage;

   function Equivalent_Permeability (Thickness, K : Real_Array) return Permeability_Result is
      H_Sum, Kh, Resistance : Real := 0.0;
      function Bad (Arg : String) return Permeability_Result is
        (Status => Out_Of_Range, Argument => Names.To_Bounded_String (Arg), others => <>);
   begin
      if Thickness'Length = 0 or else Thickness'Length /= K'Length then
         return Bad ("thickness");
      end if;
      for I in 0 .. Thickness'Length - 1 loop
         declare
            H  : constant Real := Thickness (Thickness'First + I);
            Ki : constant Real := K (K'First + I);
         begin
            if not Above (H, 0.0) then
               return Bad ("thickness");
            elsif not Above (Ki, 0.0) then
               return Bad ("permeability");
            end if;
            H_Sum := H_Sum + H;
            Kh := Kh + Ki * H;
            Resistance := Resistance + H / Ki;
         end;
      end loop;
      declare
         Along  : constant Real := Kh / H_Sum;
         Across : constant Real := H_Sum / Resistance;
      begin
         if Is_Finite (Along) and then Is_Finite (Across) and then Across > 0.0 then
            return (Status => Ok, Argument => Names.Null_Bounded_String, Along => Along, Across => Across);
         end if;
         return (Status => Not_Finite, Argument => Names.To_Bounded_String ("result"), others => 0.0);
      end;
   end Equivalent_Permeability;

end Ricemath_Geotech.Soil_Core;
