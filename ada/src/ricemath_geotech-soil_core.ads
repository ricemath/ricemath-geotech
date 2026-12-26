with Ricemath_Geotech.Settings;
with Ricemath_Geotech.Uncertainty;

--  The formulas of the module soil (src/soil.rs): values and exact derivatives, and the results
--  with more than one number. The public forms are in Ricemath_Geotech.Soil.
package Ricemath_Geotech.Soil_Core is

   use Ricemath_Geotech.Uncertainty;
   subtype Settings_Type is Settings.Settings_Type;
   subtype V_Array is Real_Array;

   function Eval_Void_Ratio_From_Porosity (S : Settings_Type; V : V_Array) return Eval;
   function Eval_Porosity_From_Void_Ratio (S : Settings_Type; V : V_Array) return Eval;
   function Eval_Void_Ratio_From_Volumes (S : Settings_Type; V : V_Array) return Eval;
   function Eval_Porosity_From_Volumes (S : Settings_Type; V : V_Array) return Eval;
   function Eval_Degree_Of_Saturation (S : Settings_Type; V : V_Array) return Eval;
   function Eval_Water_Content (S : Settings_Type; V : V_Array) return Eval;
   function Eval_Saturation_From_Water_Content (S : Settings_Type; V : V_Array) return Eval;
   function Eval_Unit_Weight_Dry (S : Settings_Type; V : V_Array) return Eval;
   function Eval_Unit_Weight_Moist (S : Settings_Type; V : V_Array) return Eval;
   function Eval_Unit_Weight_Saturated (S : Settings_Type; V : V_Array) return Eval;
   function Eval_Unit_Weight_Buoyant (S : Settings_Type; V : V_Array) return Eval;
   function Eval_Relative_Density (S : Settings_Type; V : V_Array) return Eval;
   function Eval_Effective_Vertical_Stress (S : Settings_Type; V : V_Array) return Eval;
   function Eval_Darcy_Velocity (S : Settings_Type; V : V_Array) return Eval;
   function Eval_Darcy_Flow (S : Settings_Type; V : V_Array) return Eval;
   function Eval_Seepage_Velocity (S : Settings_Type; V : V_Array) return Eval;
   function Eval_Critical_Hydraulic_Gradient (S : Settings_Type; V : V_Array) return Eval;
   function Eval_Exit_Gradient_Safety (S : Settings_Type; V : V_Array) return Eval;
   function Eval_Mohr_Coulomb_Shear_Strength (S : Settings_Type; V : V_Array) return Eval;
   function Eval_Mohr_Coulomb_Safety (S : Settings_Type; V : V_Array) return Eval;

   --  Plain result of an evaluation.
   function To_Result (E : Eval) return Result;

   type Unit_Weights_Result is record
      Status   : Status_Kind := Ok;
      Argument : Names.Bounded_String := Names.Null_Bounded_String;
      Dry, Moist, Saturated, Buoyant : Real := 0.0;
   end record;

   type Relative_Density_Result is record
      Status         : Status_Kind := Ok;
      Argument       : Names.Bounded_String := Names.Null_Bounded_String;
      Value          : Real := 0.0;
      Outside_Limits : Boolean := False;
   end record;

   type Stress_Result is record
      Status   : Status_Kind := Ok;
      Argument : Names.Bounded_String := Names.Null_Bounded_String;
      Total, Pore, Effective : Real := 0.0;
   end record;

   type Seepage_Result is record
      Status   : Status_Kind := Ok;
      Argument : Names.Bounded_String := Names.Null_Bounded_String;
      Velocity, Flow, Seepage_Velocity : Real := 0.0;
   end record;

   type Permeability_Result is record
      Status   : Status_Kind := Ok;
      Argument : Names.Bounded_String := Names.Null_Bounded_String;
      Along, Across : Real := 0.0;
   end record;

   function Unit_Weights_With (S : Settings_Type; Gs, E, Sr : Real) return Unit_Weights_Result;
   function Relative_Density (E, E_Max, E_Min : Real) return Relative_Density_Result;
   function Layered_Vertical_Stress_With
     (S : Settings_Type; Thickness, Unit_Weight : Real_Array; Water_Depth, Z : Real)
      return Stress_Result;
   function Darcy_Seepage (K, I, Area, Porosity : Real) return Seepage_Result;
   function Equivalent_Permeability (Thickness, K : Real_Array) return Permeability_Result;

end Ricemath_Geotech.Soil_Core;
