--  The settings of the library. Defaults are the lines of spec/settings.tsv.
package Ricemath_Geotech.Settings is

   type Settings_Type is record
      Unit_Weight_Water          : Measured := (Value => 9806.65, Std_Dev => 0.0);
      Local_Shear_Fraction       : Measured := (Value => 2.0 / 3.0, Std_Dev => 0.0);
      Equivalent_Stress_Fraction : Measured := (Value => 0.65, Std_Dev => 0.0);
   end record;

   Default : constant Settings_Type := (others => <>);

end Ricemath_Geotech.Settings;
