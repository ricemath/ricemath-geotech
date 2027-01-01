--  An input can be infinity (a strip has l = infinity): the checks of valid data would stop it.
pragma Validity_Checks (Off);
with Ada.Numerics.Long_Elementary_Functions;

package body Ricemath_Geotech.Uncertainty is

   use Ada.Numerics.Long_Elementary_Functions;

   function Fail (Argument : String) return Eval is
   begin
      return (Status => Out_Of_Range, Argument => Names.To_Bounded_String (Argument), others => <>);
   end Fail;

   function To_Gradient (G : Real_Array) return Gradient_Array is
      Result : Gradient_Array := (others => 0.0);
   begin
      for I in G'Range loop
         Result (I - G'First + 1) := G (I);
      end loop;
      return Result;
   end To_Gradient;

   function Done (Value : Real; Grad : Gradient_Array; D_Gw : Real := 0.0) return Eval is
   begin
      if Is_Finite (Value) and then Is_Finite (D_Gw)
        and then (for all G of Grad => Is_Finite (G))
      then
         return (Value => Value, Grad => Grad, D_Gw => D_Gw, others => <>);
      end if;
      return (Status => Not_Finite, Argument => Names.To_Bounded_String ("result"), others => <>);
   end Done;

   function Valid_Correlation (R : Matrix) return Boolean is
      N   : constant Natural := R'Length (1);
      Tol : constant Real := 1.0E-9;
      L   : Matrix (1 .. N, 1 .. N) := (others => (others => 0.0));
      D, V, P : Real;
   begin
      if R'Length (2) /= N then
         return False;
      end if;
      for I in 1 .. N loop
         if not (abs (R (R'First (1) + I - 1, R'First (2) + I - 1) - 1.0) <= Tol) then
            return False;
         end if;
         for J in 1 .. I - 1 loop
            if not (abs (R (R'First (1) + I - 1, R'First (2) + J - 1)
                         - R (R'First (1) + J - 1, R'First (2) + I - 1)) <= Tol)
            then
               return False;
            end if;
         end loop;
      end loop;
      for J in 1 .. N loop
         D := R (R'First (1) + J - 1, R'First (2) + J - 1);
         for K in 1 .. J - 1 loop
            D := D - L (J, K) * L (J, K);
         end loop;
         if D < -Tol then
            return False;
         end if;
         if D <= Tol then
            for I in J + 1 .. N loop
               V := R (R'First (1) + I - 1, R'First (2) + J - 1);
               for K in 1 .. J - 1 loop
                  V := V - L (I, K) * L (J, K);
               end loop;
               if not (abs V <= Tol) then
                  return False;
               end if;
            end loop;
         else
            P := Sqrt (D);
            L (J, J) := P;
            for I in J + 1 .. N loop
               V := R (R'First (1) + I - 1, R'First (2) + J - 1);
               for K in 1 .. J - 1 loop
                  V := V - L (I, K) * L (J, K);
               end loop;
               L (I, J) := V / P;
            end loop;
         end if;
      end loop;
      return True;
   end Valid_Correlation;

   --  The I-th name of a comma-separated list.
   function Name_At (List : String; I : Positive) return String is
      First : Positive := List'First;
      Count : Positive := 1;
   begin
      for P in List'Range loop
         if List (P) = ',' then
            if Count = I then
               return List (First .. P - 1);
            end if;
            Count := Count + 1;
            First := P + 1;
         end if;
      end loop;
      return List (First .. List'Last);
   end Name_At;

   pragma Annotate (Gnatcheck, Exempt_On, "Metrics_Cyclomatic_Complexity",
                    "one case for each function name: a split would hide the table");
   function Core
     (S           : Settings.Settings_Type;
      Values      : Real_Array;
      Std_Dev     : Real_Array;
      Correlation : Matrix;
      Has_Corr    : Boolean;
      Arg_Names   : String;
      Limits      : Limit_Array;
      F           : Eval_Function) return Uncertain_Result
   is
      N   : constant Natural := Values'Length;
      Res : Uncertain_Result;
      E   : Eval;
      Var, From_Water, From_Local, Std : Real;
      Seam_Warning : Boolean := False;
      Has_Bad_Std_Dev : Boolean := False;

      function Variance (G : Gradient_Array) return Real is
         Sum : Real := 0.0;
      begin
         for I in 1 .. N loop
            for J in 1 .. N loop
               if Has_Corr then
                  declare
                     SI : constant Real := Std_Dev (Std_Dev'First + I - 1);
                     SJ : constant Real := Std_Dev (Std_Dev'First + J - 1);
                     R  : constant Real := Correlation (Correlation'First (1) + I - 1,
                                                         Correlation'First (2) + J - 1);
                  begin
                     if SI /= 0.0 and then SJ /= 0.0 and then R /= 0.0 then
                        Sum := Sum + G (I) * G (J) * SI * SJ * R;
                     end if;
                  end;
               elsif I = J then
                  declare
                     SI : constant Real := Std_Dev (Std_Dev'First + I - 1);
                  begin
                     if SI /= 0.0 then
                        Sum := Sum + G (I) * G (J) * SI * SI;
                     end if;
                  end;
               end if;
            end loop;
         end loop;
         return Sum;
      end Variance;

      function Standard_Deviation (G : Gradient_Array) return Real is
         Var : constant Real := Variance (G);
         Scale : Real := 0.0;
         Scaled : Real := 0.0;
      begin
         if Is_Finite (Var) then
            return Sqrt (Real'Max (Var, 0.0));
         end if;
         for I in 1 .. N loop
            Scale := Real'Max (Scale, abs (G (I) * Std_Dev (Std_Dev'First + I - 1)));
         end loop;
         if not Is_Finite (Scale) then
            Has_Bad_Std_Dev := True;
            return 0.0;
         end if;
         for I in 1 .. N loop
            for J in 1 .. N loop
               declare
                  SI : constant Real := Std_Dev (Std_Dev'First + I - 1);
                  SJ : constant Real := Std_Dev (Std_Dev'First + J - 1);
                  R  : constant Real := (if Has_Corr then
                    Correlation (Correlation'First (1) + I - 1, Correlation'First (2) + J - 1)
                    else (if I = J then 1.0 else 0.0));
               begin
                  if SI /= 0.0 and then SJ /= 0.0 and then R /= 0.0 then
                     Scaled := Scaled + (G (I) * SI / Scale) * (G (J) * SJ / Scale) * R;
                  end if;
               end;
            end loop;
         end loop;
         declare
            Result : constant Real := Scale * Sqrt (Real'Max (Scaled, 0.0));
         begin
            if not Is_Finite (Result) then
               Has_Bad_Std_Dev := True;
               return 0.0;
            end if;
            return Result;
         end;
      end Standard_Deviation;

      function Combined_Standard_Deviation (A, B, C : Real) return Real is
         Scale : constant Real := Real'Max (abs A, Real'Max (abs B, abs C));
      begin
         if Scale = 0.0 then
            return 0.0;
         end if;
         if not Is_Finite (Scale) then
            Has_Bad_Std_Dev := True;
            return 0.0;
         end if;
         declare
            Result : constant Real := Scale * Sqrt ((A / Scale) ** 2 + (B / Scale) ** 2 + (C / Scale) ** 2);
         begin
            if not Is_Finite (Result) then
               Has_Bad_Std_Dev := True;
               return 0.0;
            end if;
            return Result;
         end;
      end Combined_Standard_Deviation;
      SD_Water : constant Real := S.Unit_Weight_Water.Std_Dev;
   begin
      if N = 0 or else N > Max_Inputs or else Std_Dev'Length /= N or else Limits'Length /= N then
         Res.Status := Out_Of_Range;
         Res.Argument := Names.To_Bounded_String ("values");
         return Res;
      end if;
      for I in 1 .. N loop
         if not (Is_Finite (Std_Dev (Std_Dev'First + I - 1)) and then Std_Dev (Std_Dev'First + I - 1) >= 0.0)
         then
            Res.Status := Bad_Std_Dev;
            Res.Argument := Names.To_Bounded_String (Name_At (Arg_Names, I));
            return Res;
         end if;
      end loop;
      if not (Is_Finite (SD_Water) and then SD_Water >= 0.0) then
         Res.Status := Bad_Std_Dev;
         Res.Argument := Names.To_Bounded_String ("unit_weight_water");
         return Res;
      end if;
      if Has_Corr and then (Correlation'Length (1) /= N or else not Valid_Correlation (Correlation)) then
         Res.Status := Bad_Correlation;
         return Res;
      end if;
      declare
         Vals : constant Real_Array (1 .. N) := Values;
      begin
         E := F (S, Vals);
      end;
      if E.Status /= Ok then
         Res.Status := E.Status;
         Res.Argument := E.Argument;
         return Res;
      end if;
      if E.Grad_Unavailable or else not (for all I in 1 .. N => Is_Finite (E.Grad (I))) then
         Res.Status := Unavailable;
         Res.Argument := Names.To_Bounded_String ("derivative");
         return Res;
      end if;
      Var := Variance (E.Grad);
      From_Water := E.D_Gw * SD_Water;
      From_Local := E.D_Local * S.Local_Shear_Fraction.Std_Dev;
      Var := Var + From_Water * From_Water + From_Local * From_Local;
      if Is_Finite (Var) then
         Std := Sqrt (Real'Max (Var, 0.0));
      else
         Std := Combined_Standard_Deviation (Standard_Deviation (E.Grad), From_Water, From_Local);
      end if;
      if E.Has_Seam then
         declare
            SD_G : constant Real := Standard_Deviation (E.Seam_G_Grad);
         begin
            if SD_G > 0.0 and then abs E.Seam_G <= 2.0 * SD_G then
               declare
                  Alt    : constant Real := Standard_Deviation (E.Seam_Alt_Grad);
                  Larger : constant Real := Real'Max (Std, Alt);
               begin
                  if E.Seam_Step <= Larger * (1.0 / 100.0) then
                     Std := Larger;
                     Seam_Warning := True;
                     Res.Output.Warning := Near_Limit;
                     Res.Output.Warning_Input := E.Seam_Input;
                  else
                     Res.Status := Unavailable;
                     Res.Argument := Names.To_Bounded_String ("seam");
                     return Res;
                  end if;
               end;
            end if;
         end;
      end if;
      Res.Output.Value := E.Value;
      Res.Output.Std_Dev := Std;
      Res.Gradient := E.Grad;
      if Has_Bad_Std_Dev or else not Is_Finite (Res.Output.Std_Dev) then
         Res.Status := Not_Finite;
         Res.Argument := Names.To_Bounded_String ("result");
         return Res;
      end if;
      for I in 1 .. N loop
         exit when Seam_Warning;
         declare
            V  : constant Real := Values (Values'First + I - 1);
            SD : constant Real := Std_Dev (Std_Dev'First + I - 1);
            Lm : constant Limit := Limits (Limits'First + I - 1);
         begin
            if V - 2.0 * SD < Lm.Lo or else V + 2.0 * SD > Lm.Hi then
               Res.Output.Warning := Near_Limit;
               Res.Output.Warning_Input := Names.To_Bounded_String (Name_At (Arg_Names, I));
               exit;
            end if;
         end;
      end loop;
      return Res;
   end Core;
   pragma Annotate (Gnatcheck, Exempt_Off, "Metrics_Cyclomatic_Complexity");

   function Propagate
     (S       : Settings.Settings_Type;
      Values  : Real_Array;
      Std_Dev : Real_Array;
      Names   : String;
      Limits  : Limit_Array;
      F       : Eval_Function) return Uncertain_Result
   is
      None : constant Matrix (1 .. 1, 1 .. 1) := (others => (others => 1.0));
   begin
      return Core (S, Values, Std_Dev, None, False, Names, Limits, F);
   end Propagate;

   function Propagate
     (S           : Settings.Settings_Type;
      Values      : Real_Array;
      Std_Dev     : Real_Array;
      Correlation : Matrix;
      Names       : String;
      Limits      : Limit_Array;
      F           : Eval_Function) return Uncertain_Result
   is
   begin
      return Core (S, Values, Std_Dev, Correlation, True, Names, Limits, F);
   end Propagate;

end Ricemath_Geotech.Uncertainty;
