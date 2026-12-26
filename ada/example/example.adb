with Ada.Text_IO;
with Ricemath_Geotech;      use Ricemath_Geotech;
with Ricemath_Geotech.Settings;
with Ricemath_Geotech.Soil;

procedure Example is
   --  Dry unit weight of a soil with Gs 2.7 and void ratio 0.6.
   Dry : constant Result := Soil.Unit_Weight_Dry (2.7, 0.6);
   --  The same with a standard deviation for each input.
   Unc : constant Uncertain_Result :=
     Soil.Unit_Weight_Dry_U (Settings.Default, (2.7, 0.05), (0.6, 0.02));
   --  A bad input gives a status and the name of the argument, not an exception.
   Bad : constant Result := Soil.Void_Ratio_From_Porosity (1.5);
begin
   Ada.Text_IO.Put_Line ("dry unit weight:" & Long_Float'Image (Dry.Value));
   Ada.Text_IO.Put_Line ("std dev:" & Long_Float'Image (Unc.Output.Std_Dev));
   Ada.Text_IO.Put_Line
     (Status_Kind'Image (Bad.Status) & ": " & Argument_Name (Bad) & " - " & Reason (Bad.Status));
end Example;
