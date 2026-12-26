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
      Var, R, From_Water : Real;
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
      Var := 0.0;
      for I in 1 .. N loop
         for J in 1 .. N loop
            if Has_Corr then
               R := Correlation (Correlation'First (1) + I - 1, Correlation'First (2) + J - 1);
            elsif I = J then
               R := 1.0;
            else
               R := 0.0;
            end if;
            Var := Var + E.Grad (I) * E.Grad (J) * Std_Dev (Std_Dev'First + I - 1)
              * Std_Dev (Std_Dev'First + J - 1) * R;
         end loop;
      end loop;
      From_Water := E.D_Gw * SD_Water;
      Var := Var + From_Water * From_Water;
      Res.Output.Value := E.Value;
      Res.Output.Std_Dev := Sqrt (Real'Max (Var, 0.0));
      Res.Gradient := E.Grad;
      if not Is_Finite (Res.Output.Std_Dev) then
         Res.Status := Not_Finite;
         Res.Argument := Names.To_Bounded_String ("result");
         return Res;
      end if;
      for I in 1 .. N loop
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
