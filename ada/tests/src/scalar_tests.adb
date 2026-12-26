with AUnit.Assertions;
with Ricemath_Geotech.Liquefaction;
with Ricemath_Geotech.Pile;
with Ricemath_Geotech.Settings;
with Scalar_Dispatch;
with Test_Files; use Test_Files;

package body Scalar_Tests is

   use AUnit.Assertions;
   use Ricemath_Geotech;

   Tables : constant array (1 .. 3) of access constant String :=
     [new String'("../tests/data/pile.tsv"), new String'("../tests/data/slope.tsv"),
      new String'("../tests/data/liquefaction.tsv")];

   --  The tolerances of tests/pile.rs, tests/slope.rs and tests/liquefaction.rs: 1e-12 for a value
   --  (1e-9 for the infinite slope) and 1e-9 of the largest derivative for a derivative.
   function Value_Tolerance (Table : Positive) return Real is (if Table = 2 then 1.0E-9 else 1.0E-12);

   function Max_Abs (X : Real_Array) return Real is
      M : Real := 0.0;
   begin
      for V of X loop
         M := Real'Max (M, abs V);
      end loop;
      return M;
   end Max_Abs;

   procedure Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Count : Natural := 0;
      Total : Natural := 0;
   begin
      for Table in Tables'Range loop
         declare
            Rows : constant Text_Vectors.Vector := Lines (Tables (Table).all);
         begin
            Total := Total + Natural (Rows.Length) - 1;
            for R in 2 .. Natural (Rows.Length) loop
               declare
                  Cols  : constant Text_Vectors.Vector := Split (Rows (R), ASCII.HT);
                  Name  : constant String := Cols (1);
                  X     : constant Real_Array := Numbers (Cols (2));
                  Want  : constant Real := Real'Value (Cols (3));
                  Grad  : constant Real_Array := Numbers (Cols (4));
                  Zero  : constant Real_Array (X'Range) := [others => 0.0];
                  Plain : constant Result := Scalar_Dispatch.Plain (Name, X);
                  P     : constant Uncertain_Result := Scalar_Dispatch.Propagated (Name, X, Zero);
                  Scale : constant Real := Real'Max (Max_Abs (Grad), 1.0E-300);
               begin
                  Assert (Plain.Status = Ok, Name & ": status");
                  Assert (Rel_Ok (Plain.Value, Want, Value_Tolerance (Table)), Name & ": value" & Plain.Value'Image);
                  Assert (P.Status = Ok and then P.Output.Value = Plain.Value, Name & ": propagate value");
                  Assert (P.Output.Std_Dev = 0.0, Name & ": std_dev of exact inputs");
                  for I in Grad'Range loop
                     Assert (abs (P.Gradient (I) - Grad (I)) <= 1.0E-9 * Scale, Name & ": gradient" & I'Image);
                  end loop;
                  Count := Count + 1;
               end;
            end loop;
         end;
      end loop;
      Assert (Count = Total, "every line of the tables is replayed");
   end Replay;

   --  One invalid input for each function of the tables: the first input is -1, the others are valid.
   procedure Invalid_Inputs (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Seen : Text_Vectors.Vector;
   begin
      for Table in Tables'Range loop
         declare
            Rows : constant Text_Vectors.Vector := Lines (Tables (Table).all);
         begin
            for R in 2 .. Natural (Rows.Length) loop
               declare
                  Cols : constant Text_Vectors.Vector := Split (Rows (R), ASCII.HT);
                  Name : constant String := Cols (1);
                  X    : Real_Array := Numbers (Cols (2));
               begin
                  if not Seen.Contains (Name) then
                     Seen.Append (Name);
                     X (1) := -1.0;
                     declare
                        Got  : constant Result := Scalar_Dispatch.Plain (Name, X);
                        Zero : constant Real_Array (X'Range) := [others => 0.0];
                        Prop : constant Uncertain_Result := Scalar_Dispatch.Propagated (Name, X, Zero);
                     begin
                        Assert (Got.Status = Out_Of_Range, Name & ": status");
                        Assert (Argument_Name (Got) = Scalar_Dispatch.First_Argument (Name),
                                Name & ": argument " & Argument_Name (Got));
                        Assert (Prop.Status = Out_Of_Range
                                and then Names.To_String (Prop.Argument) = Argument_Name (Got),
                                Name & ": _propagate argument");
                     end;
                  end if;
               end;
            end loop;
         end;
      end loop;
      Assert (Natural (Seen.Length) = 13, "thirteen functions are in the tables");
   end Invalid_Inputs;

   procedure Sets_And_Sums (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Tot : constant Result := Pile.Pile_Total_Capacity ([100.0, 50.0], 25.0);
      Lo  : constant Result := Liquefaction.Magnitude_Scaling_Factor_Set (6.0, Settings.Nceer_Lower);
      Up  : constant Result := Liquefaction.Magnitude_Scaling_Factor_Set (8.0, Settings.Nceer_Upper);
      Ok7 : constant Result := Liquefaction.Magnitude_Scaling_Factor_Set (7.5, Settings.Nceer_Upper);
      Half : Settings.Settings_Type := Settings.Default;
      Neg : constant Uncertain_Result := Pile.Pile_Allowable_Load_U ((1.0, -1.0), (3.0, 0.0));
   begin
      Assert (Tot.Status = Ok and then Tot.Value = 175.0, "pile_total_capacity");
      Assert (Pile.Pile_Total_Capacity ([100.0, -1.0], 25.0).Status = Out_Of_Range
              and then Argument_Name (Pile.Pile_Total_Capacity ([100.0, -1.0], 25.0)) = "side",
              "pile_total_capacity invalid side");
      Assert (Argument_Name (Pile.Pile_Total_Capacity ([1.0], -1.0)) = "tip", "pile_total_capacity invalid tip");
      Assert (Lo.Status = Ok and then Rel_Ok (Lo.Value, 1.7704743258019145556, 1.0E-12), "msf lower set");
      Assert (Up.Status = Out_Of_Range and then Argument_Name (Up) = "m", "msf upper set above its range");
      Assert (Ok7.Status = Ok, "msf upper set at 7.5");
      Half.Equivalent_Stress_Fraction.Value := 0.5;
      Assert (Rel_Ok (Liquefaction.Cyclic_Stress_Ratio_With (Half, 0.2, 1.0E5, 6.0E4, 0.95).Value
                      / Liquefaction.Cyclic_Stress_Ratio (0.2, 1.0E5, 6.0E4, 0.95).Value, 0.5 / 0.65, 1.0E-14),
              "cyclic_stress_ratio_with");
      Half.Equivalent_Stress_Fraction.Value := 0.0;
      Assert (Argument_Name (Liquefaction.Cyclic_Stress_Ratio_With (Half, 0.2, 1.0E5, 6.0E4, 0.95))
              = "equivalent_stress_fraction", "cyclic_stress_ratio_with invalid setting");
      Assert (Neg.Status = Bad_Std_Dev and then Names.To_String (Neg.Argument) = "q_ult",
              "negative standard deviation");
      Assert (Liquefaction.Cyclic_Stress_Ratio_With_U (Settings.Default, (0.2, 0.01), (1.0E5, 0.0), (6.0E4, 0.0),
                                                  (0.95, 0.0)).Output.Std_Dev > 0.0, "cyclic_stress_ratio_u");
   end Sets_And_Sums;

   overriding procedure Register_Tests (T : in out Test) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Replay'Access, "replay of pile.tsv, slope.tsv and liquefaction.tsv");
      Register_Routine (T, Invalid_Inputs'Access, "one invalid input for each function");
      Register_Routine (T, Sets_And_Sums'Access, "sets, sums and settings");
   end Register_Tests;

   overriding function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("pile, slope and liquefaction");
   end Name;

end Scalar_Tests;
