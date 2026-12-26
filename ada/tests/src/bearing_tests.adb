--  An input can be infinity (a strip has l = infinity): the checks of valid data would stop it.
pragma Validity_Checks (Off);
with AUnit.Assertions;
with Ricemath_Geotech.Bearing;
with Ricemath_Geotech.Settings;
with Test_Files; use Test_Files;

package body Bearing_Tests is

   use AUnit.Assertions;
   use Ricemath_Geotech;

   Table : constant String := "../tests/data/bearing.tsv";

   --  Infinity of Real, from a variable so that no static check stops the build.
   function Infinity return Real is
      Big : Real := Real'Last;
   begin
      Big := Big * 2.0;
      return Big;
   end Infinity;

   Inf : constant Real := Infinity;

   --  One number of a table: nan (a derivative that the table does not give), inf or a decimal.
   function Parse (Text : String) return Real is
     (if Text = "inf" then Inf elsif Text = "nan" then 0.0 else Real'Value (Text));

   function Values_Of (Text : String) return Real_Array is
      Parts  : constant Text_Vectors.Vector := Split (Text, ';');
      Result : Real_Array (1 .. Natural (Parts.Length));
   begin
      for I in Result'Range loop
         Result (I) := Parse (Parts (I));
      end loop;
      return Result;
   end Values_Of;

   function Is_Nan (Text : String; I : Positive) return Boolean is (Split (Text, ';') (I) = "nan");

   --  The shape and the kind of shear of the three lines of Terzaghi.
   function Shape_Of (Name : String) return Terzaghi_Shape is
     (if Name = "terzaghi_strip" then Continuous elsif Name = "terzaghi_square_local" then Square else Circular);

   --  The plain call and the _Propagate form (exact inputs) of the function of a line.
   procedure Evaluate
     (Name : String; X : Real_Array; Value : out Real; Prop : out Uncertain_Result;
      Status : out Status_Kind; Argument : out Names.Bounded_String)
   is
      use Ricemath_Geotech.Bearing;
      Zero  : constant Real_Array (X'Range) := [others => 0.0];
      S     : constant Settings.Settings_Type := Settings.Default;
      Local : constant Boolean := Name = "terzaghi_square_local";
      Bearing : Bearing_Result;
      Water   : Groundwater_Result;
      Water_U : Groundwater_Uncertain;
      Foot    : Footing_Result;
      Foot_U  : Footing_Uncertain;
      Plain   : Result;
   begin
      if Name'Length > 9 and then Name (Name'First .. Name'First + 8) = "terzaghi_" then
         Bearing := Terzaghi_Bearing_Capacity (X (1), X (2), X (3), X (4), X (5), Shape_Of (Name), Local);
         Prop := Terzaghi_Bearing_Capacity_Propagate (S, X, Zero, Shape_Of (Name), Local);
      elsif Name = "meyerhof" then
         Bearing := Meyerhof_Bearing_Capacity (X (1), X (2), X (3), X (4), X (5), X (6), X (7), X (8));
         Prop := Meyerhof_Bearing_Capacity_Propagate (X, Zero);
      elsif Name = "hansen" then
         Bearing := Hansen_Bearing_Capacity
           (X (1), X (2), X (3), X (4), X (5), X (6), X (7), X (8), X (9), X (10), X (11), X (12));
         Prop := Hansen_Bearing_Capacity_Propagate (X, Zero);
      elsif Name = "general" then
         Bearing := General_Bearing_Capacity (X (1), X (2), X (3), X (4), X (5), X (6), X (7), X (8), X (9), X (10));
         Prop := General_Bearing_Capacity_Propagate (X, Zero);
      elsif Name = "groundwater_surcharge" or else Name = "groundwater_weight" then
         Water := Groundwater_Bearing_Correction (X (1), X (2), X (3), X (4), X (5));
         Water_U := Groundwater_Bearing_Correction_Propagate (S, X, Zero);
         Value := (if Name = "groundwater_surcharge" then Water.Surcharge else Water.Weight);
         Prop := (if Name = "groundwater_surcharge" then Water_U.Surcharge else Water_U.Weight);
         Status := Water.Status;
         Argument := Water.Argument;
         return;
      elsif Name = "gross_factor_of_safety" then
         Plain := Gross_Factor_Of_Safety (X (1), X (2));
         Prop := Gross_Factor_Of_Safety_Propagate (X, Zero);
         Value := Plain.Value;
         Status := Plain.Status;
         Argument := Plain.Argument;
         return;
      elsif Name = "net_factor_of_safety" then
         Plain := Net_Factor_Of_Safety (X (1), X (2), X (3));
         Prop := Net_Factor_Of_Safety_Propagate (X, Zero);
         Value := Plain.Value;
         Status := Plain.Status;
         Argument := Plain.Argument;
         return;
      else
         Foot := Effective_Footing (X (1), X (2), X (3), X (4));
         Foot_U := Effective_Footing_Propagate (X, Zero);
         Value := (if Name = "effective_footing_b" then Foot.B else Foot.L);
         Prop := (if Name = "effective_footing_b" then Foot_U.B else Foot_U.L);
         Status := Foot.Status;
         Argument := Foot.Argument;
         return;
      end if;
      Value := Bearing.Q_Ult;
      Status := Bearing.Status;
      Argument := Bearing.Argument;
   end Evaluate;

   --  Compare the plain value, the value and the gradient of the _Propagate form with each
   --  reference line. The tolerances are those of tests/bearing.rs: 1e-12 for a value and 1e-9 (or
   --  1e-12 of the largest derivative) for a derivative.
   procedure Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Rows  : constant Text_Vectors.Vector := Lines (Table);
      Count : Natural := 0;
   begin
      for R in 1 .. Natural (Rows.Length) loop
         declare
            Cols  : constant Text_Vectors.Vector := Split (Rows (R), ASCII.HT);
            Name  : constant String := Cols (1);
            X     : constant Real_Array := Values_Of (Cols (2));
            Want  : constant Real := Real'Value (Cols (3));
            Grad  : constant Real_Array := Values_Of (Cols (4));
            Got   : Real;
            P     : Uncertain_Result;
            Stat  : Status_Kind;
            Arg   : Names.Bounded_String;
            Scale : Real := 0.0;
         begin
            Evaluate (Name, X, Got, P, Stat, Arg);
            Assert (Stat = Ok, Name & ": status");
            Assert (Rel_Ok (Got, Want, 1.0E-12), Name & ": value" & Got'Image & " vs" & Want'Image);
            Assert (P.Status = Ok and then P.Output.Value = Got, Name & ": propagate value");
            Assert (P.Output.Std_Dev = 0.0, Name & ": std_dev of exact inputs");
            for I in Grad'Range loop
               if not Is_Nan (Cols (4), I) and then abs Grad (I) > Scale then
                  Scale := abs Grad (I);
               end if;
            end loop;
            for I in Grad'Range loop
               if not Is_Nan (Cols (4), I) then
                  Assert (Rel_Ok (P.Gradient (I), Grad (I), 1.0E-9)
                          or else abs (P.Gradient (I) - Grad (I)) < 1.0E-12 * Scale,
                          Name & ": gradient" & I'Image & P.Gradient (I)'Image & " vs" & Grad (I)'Image);
               end if;
            end loop;
            Count := Count + 1;
         end;
      end loop;
      Assert (Count = Natural (Rows.Length), "every line of the table is replayed");
   end Replay;

   --  One invalid input for each function of the table: the first input is -1, the others are valid.
   procedure Invalid_Inputs (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Rows : constant Text_Vectors.Vector := Lines (Table);
      Seen : Text_Vectors.Vector;

      function First_Argument (Name : String) return String is
        (if Name = "groundwater_surcharge" or else Name = "groundwater_weight" then "gamma"
         elsif Name = "effective_footing_b" or else Name = "effective_footing_l" then "b"
         elsif Name = "gross_factor_of_safety" or else Name = "net_factor_of_safety" then "q_ult"
         else "c");
   begin
      for R in 1 .. Natural (Rows.Length) loop
         declare
            Cols : constant Text_Vectors.Vector := Split (Rows (R), ASCII.HT);
            Name : constant String := Cols (1);
            X    : Real_Array := Values_Of (Cols (2));
         begin
            if not Seen.Contains (Name) then
               Seen.Append (Name);
               X (1) := -1.0;
               declare
                  Got  : Real;
                  P    : Uncertain_Result;
                  Stat : Status_Kind;
                  Arg  : Names.Bounded_String;
               begin
                  Evaluate (Name, X, Got, P, Stat, Arg);
                  Assert (Stat = Out_Of_Range, Name & ": status");
                  Assert (Names.To_String (Arg) = First_Argument (Name), Name & ": argument " & Names.To_String (Arg));
                  Assert (P.Status = Out_Of_Range and then Names.To_String (P.Argument) = First_Argument (Name),
                          Name & ": _propagate argument");
               end;
            end if;
         end;
      end loop;
      Assert (Natural (Seen.Length) = 12, "twelve lines of the table have a different function");
   end Invalid_Inputs;

   --  The forms that the table does not reach: _With, _Table, _U, the second output of the
   --  effective footing and the warning.
   procedure Other_Forms (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use Ricemath_Geotech.Bearing;
      S : constant Settings.Settings_Type := Settings.Default;
      Phi : constant Real := 0.52359877559829887;
      A : constant Bearing_Result := Terzaghi_Bearing_Capacity (0.0, 18000.0, 18000.0, 2.0, Phi, Continuous, False);
      B : constant Bearing_Result :=
        Terzaghi_Bearing_Capacity_Table (S, Ufc_Table_5_2, 0.0, 18000.0, 18000.0, 2.0, Phi, Continuous, False);
      C : constant Bearing_Result :=
        Terzaghi_Bearing_Capacity_With (S, 0.0, 18000.0, 18000.0, 2.0, Phi, Continuous, False);
      Z : constant Measured := Exact (0.0);
      U : constant Uncertain_Result :=
        Terzaghi_Bearing_Capacity_U (S, Z, Exact (18000.0), Exact (18000.0), (2.0, 0.1), Exact (Phi), Continuous, False);
      High : constant Uncertain_Result :=
        Terzaghi_Bearing_Capacity_U (S, Z, Z, Exact (18000.0), Exact (2.0), Exact (1.0), Continuous, False);
      G : constant Groundwater_Result := Groundwater_Bearing_Correction_With (S, 18000.0, 20000.0, 2.0, 1.5, 1.0);
      E : constant Footing_Uncertain := Effective_Footing_U ((2.0, 0.1), Exact (3.0), (0.2, 0.05), Exact (0.1));
   begin
      Assert (A.Status = Ok and then A.Q_Ult = B.Q_Ult and then A.Q_Ult = C.Q_Ult, "table and settings variants");
      Assert (U.Status = Ok and then U.Output.Std_Dev > 0.0, "_u gives a standard deviation");
      Assert (High.Output.Warning = Outside_Calibration, "an angle outside Table 5-2 warns");
      Assert (G.Status = Ok and then abs (G.Surcharge - 28193.35) < 1.0E-6, "groundwater_bearing_correction_with");
      Assert (E.L.Status = Ok and then abs (E.L.Output.Value - 2.8) < 1.0E-12
              and then abs (E.B.Output.Std_Dev - 0.14142135623730951) < 1.0E-12,
              "effective_footing_u");
      Assert (Effective_Footing (2.0, 3.0, 1.0, 0.0).Status = Out_Of_Range
              and then Names.To_String (Effective_Footing (2.0, 3.0, 1.0, 0.0).Argument) = "e_b",
              "an eccentricity that leaves no footing");
      Assert (Gross_Factor_Of_Safety_U (Exact (6.0), (2.0, -1.0)).Status = Bad_Std_Dev, "bad standard deviation");
   end Other_Forms;

   overriding procedure Register_Tests (T : in out Test) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Replay'Access, "replay of tests/data/bearing.tsv");
      Register_Routine (T, Invalid_Inputs'Access, "one invalid input for each function");
      Register_Routine (T, Other_Forms'Access, "the forms that the table does not reach");
   end Register_Tests;

   overriding function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("bearing");
   end Name;

end Bearing_Tests;
