with Ada.Numerics;
with Ada.Numerics.Long_Elementary_Functions;
with Ricemath_Geotech.Uncertainty;

package body Ricemath_Geotech.Slope.Slices is

   use Ada.Numerics.Long_Elementary_Functions;
   use Ricemath_Geotech.Uncertainty;

   Half_Pi : constant Real := Ada.Numerics.Pi / 2.0;
   M_A_Limit : constant Real := 0.2;  --  limit of the Bishop m_a warning (a limit of an algorithm)

   type Six is array (1 .. 6) of Real;
   type Terms is record
      Resist, Drive : Real;
      D_Resist, D_Drive : Six := [others => 0.0];
      D_Resist_F : Real := 0.0;  --  derivative of Resist with respect to the factor (Bishop)
   end record;

   function Bad (Argument : String) return Result is
     (Status => Out_Of_Range, Argument => Names.To_Bounded_String (Argument), Value => 0.0);

   --  The check of the slices of Rust (check_slices); Status Ok when the slices are good.
   function Check (Slices : Slice_Array) return Result is
      Driving : Real := 0.0;
   begin
      if Slices'Length = 0 then
         return Bad ("slices");
      end if;
      for S of Slices loop
         if not At_Least (S.Weight, 0.0) then
            return Bad ("weight");
         elsif not Above (S.Width, 0.0) then
            return Bad ("width");
         elsif not (Is_Finite (S.Alpha) and then S.Alpha > -Half_Pi and then S.Alpha < Half_Pi) then
            return Bad ("alpha");
         elsif not At_Least (S.U, 0.0) then
            return Bad ("u");
         elsif not At_Least (S.C, 0.0) then
            return Bad ("c");
         elsif not Within (S.Phi, 0.0, Half_Pi) or else S.Phi >= Half_Pi then
            return Bad ("phi");
         end if;
         Driving := Driving + S.Weight * Sin (S.Alpha);
      end loop;
      if Driving > 0.0 then
         return (others => <>);
      end if;
      return Bad ("slices");
   end Check;

   function Driving_Sum (Slices : Slice_Array) return Real is
      Sum : Real := 0.0;
   begin
      for S of Slices loop
         Sum := Sum + S.Weight * Sin (S.Alpha);
      end loop;
      return Sum;
   end Driving_Sum;

   function Fellenius_Slices (Slices : Slice_Array) return Result is
      Chk : constant Result := Check (Slices);
      Num, Den : Real := 0.0;
   begin
      if Chk.Status /= Ok then
         return Chk;
      end if;
      for S of Slices loop
         declare
            L : constant Real := S.Width / Cos (S.Alpha);
         begin
            Num := Num + S.C * L + (S.Weight * Cos (S.Alpha) - S.U * L) * Tan (S.Phi);
            Den := Den + S.Weight * Sin (S.Alpha);
         end;
      end loop;
      if not Is_Finite (Num / Den) then
         return (Status => Not_Finite, Argument => Names.To_Bounded_String ("result"), Value => 0.0);
      end if;
      return (Status => Ok, Argument => Names.Null_Bounded_String, Value => Num / Den);
   end Fellenius_Slices;

   function Fellenius_Terms (S : Slice) return Terms is
      Ca : constant Real := Cos (S.Alpha);
      Sa : constant Real := Sin (S.Alpha);
      Cp : constant Real := Cos (S.Phi);
      Tp : constant Real := Tan (S.Phi);
      L  : constant Real := S.Width / Ca;
      Dl : constant Real := S.Width * Sa / (Ca * Ca);
      T  : Terms;
   begin
      T.Resist := S.C * L + (S.Weight * Ca - S.U * L) * Tp;
      T.Drive := S.Weight * Sa;
      T.D_Resist := [Ca * Tp, (S.C - S.U * Tp) / Ca, S.C * Dl + (-S.Weight * Sa - S.U * Dl) * Tp,
                     -L * Tp, L, (S.Weight * Ca - S.U * L) / (Cp * Cp)];
      T.D_Drive := [Sa, 0.0, S.Weight * Ca, 0.0, 0.0, 0.0];
      return T;
   end Fellenius_Terms;

   function Bishop_Terms (S : Slice; F : Real) return Terms is
      Ca : constant Real := Cos (S.Alpha);
      Sa : constant Real := Sin (S.Alpha);
      Cp : constant Real := Cos (S.Phi);
      Tp : constant Real := Tan (S.Phi);
      Ma : constant Real := Ca + Sa * Tp / F;
      Num : constant Real := S.C * S.Width + (S.Weight - S.U * S.Width) * Tp;
      D_Num : constant Six := [Tp, S.C - S.U * Tp, 0.0, -S.Width * Tp, S.Width,
                               (S.Weight - S.U * S.Width) / (Cp * Cp)];
      D_Ma : constant Six := [0.0, 0.0, -Sa + Ca * Tp / F, 0.0, 0.0, Sa / (Cp * Cp * F)];
      T : Terms;
   begin
      T.Resist := Num / Ma;
      T.Drive := S.Weight * Sa;
      for K in 1 .. 6 loop
         T.D_Resist (K) := D_Num (K) / Ma - Num / (Ma * Ma) * D_Ma (K);
      end loop;
      T.D_Drive := [Sa, 0.0, S.Weight * Ca, 0.0, 0.0, 0.0];
      T.D_Resist_F := Num * Sa * Tp / (Ma * Ma * F * F);
      return T;
   end Bishop_Terms;

   function To_Six (S : Slice) return Six is ([S.Weight, S.Width, S.Alpha, S.U, S.C, S.Phi]);

   --  The standard deviation and the gradient from the terms of each slice (slices_uncertain of Rust).
   procedure Uncertain_From_Terms
     (Slices, Std_Devs : Slice_Array; Value, Den, F_Partial : Real; Bishop : Boolean; F : Real;
      Low_M_A : Boolean; Gradient : out Slice_Array; Item : out Slices_Uncertain_Result)
   is
      Var : Real := 0.0;
      T   : Terms;
      G   : Six;
      Sd  : Six;
   begin
      Gradient := [others => <>];
      Item := (others => <>);
      if Std_Devs'Length /= Slices'Length then
         Item := (Status => Out_Of_Range, Argument => Names.To_Bounded_String ("std_devs"), others => <>);
         return;
      end if;
      for I in Slices'Range loop
         Sd := To_Six (Std_Devs (Std_Devs'First + I - Slices'First));
         if not (for all V of Sd => Is_Finite (V) and then V >= 0.0) then
            Item := (Status => Bad_Std_Dev, Argument => Names.To_Bounded_String ("slices"), others => <>);
            return;
         end if;
         T := (if Bishop then Bishop_Terms (Slices (I), F) else Fellenius_Terms (Slices (I)));
         for K in 1 .. 6 loop
            G (K) := (T.D_Resist (K) - Value * T.D_Drive (K)) / Den / F_Partial;
            Var := Var + G (K) * G (K) * Sd (K) * Sd (K);
         end loop;
         if not (for all V of G => Is_Finite (V)) then
            Item := (Status => Not_Finite, Argument => Names.To_Bounded_String ("result"), others => <>);
            return;
         end if;
         Gradient (Gradient'First + I - Slices'First) := (G (1), G (2), G (3), G (4), G (5), G (6));
      end loop;
      Item.Output.Value := Value;
      Item.Output.Std_Dev := Sqrt (Var);
      if Low_M_A then
         Item.Output.Warning := Near_Limit;
         Item.Output.Warning_Input := Names.To_Bounded_String ("alpha");
      end if;
   end Uncertain_From_Terms;

   procedure Fellenius_Slices_Propagate
     (Slices, Std_Devs : Slice_Array; Gradient : out Slice_Array; Item : out Slices_Uncertain_Result)
   is
      F : constant Result := Fellenius_Slices (Slices);
   begin
      Gradient := [others => <>];
      if F.Status /= Ok then
         Item := (Status => F.Status, Argument => F.Argument, others => <>);
         return;
      end if;
      if Gradient'Length /= Slices'Length then
         Item := (Status => Out_Of_Range, Argument => Names.To_Bounded_String ("gradient"), others => <>);
         return;
      end if;
      Uncertain_From_Terms (Slices, Std_Devs, F.Value, Driving_Sum (Slices), 1.0, False, 0.0, False,
                            Gradient, Item);
   end Fellenius_Slices_Propagate;

   function Fellenius_Slices_U (Slices, Std_Devs : Slice_Array) return Slices_Uncertain_Result is
      G    : Slice_Array (Slices'Range);
      Item : Slices_Uncertain_Result;
   begin
      Fellenius_Slices_Propagate (Slices, Std_Devs, G, Item);
      return Item;
   end Fellenius_Slices_U;

   --  The value of the Bishop sum for a factor F, and whether an m_a is below the limit.
   procedure Bishop_Value (Slices : Slice_Array; F : Real; Value : out Real; Low : out Boolean) is
      Num, Den : Real := 0.0;
   begin
      Low := False;
      for S of Slices loop
         declare
            Tp : constant Real := Tan (S.Phi);
            Ma : constant Real := Cos (S.Alpha) + Sin (S.Alpha) * Tp / F;
         begin
            Low := Low or else Ma < M_A_Limit;
            Num := Num + (S.C * S.Width + (S.Weight - S.U * S.Width) * Tp) / Ma;
            Den := Den + S.Weight * Sin (S.Alpha);
         end;
      end loop;
      Value := Num / Den;
   end Bishop_Value;

   function Bishop_Simplified_Slices (Slices : Slice_Array; Max_Iterations : Natural; Tolerance : Real)
     return Bishop_Result
   is
      Chk : constant Result := Check (Slices);
      Fel : Result;
      F, Next : Real;
      Low, Low_Now, Low_Final, Dummy : Boolean := False;
      Out_Res : Bishop_Result;
      Unused : Real;
   begin
      if Chk.Status /= Ok then
         return (Status => Chk.Status, Argument => Chk.Argument, others => <>);
      elsif Max_Iterations = 0 then
         return (Status => Out_Of_Range, Argument => Names.To_Bounded_String ("max_iterations"), others => <>);
      elsif not Above (Tolerance, 0.0) then
         return (Status => Out_Of_Range, Argument => Names.To_Bounded_String ("tolerance"), others => <>);
      end if;
      Fel := Fellenius_Slices (Slices);
      F := (if Fel.Status = Ok and then Fel.Value > 0.0 then Fel.Value else 1.0);
      while Out_Res.Iterations < Max_Iterations loop
         Bishop_Value (Slices, F, Next, Low_Now);
         Out_Res.Iterations := Out_Res.Iterations + 1;
         Low := Low_Now;
         if not (Is_Finite (Next) and then Next > 0.0) then
            return (Status => Not_Finite, Argument => Names.To_Bounded_String ("result"), others => <>);
         end if;
         Dummy := abs (Next - F) <= Tolerance * Next;
         F := Next;
         if Dummy then
            Out_Res.Converged := True;
            exit;
         end if;
      end loop;
      Bishop_Value (Slices, F, Unused, Low_Final);
      Out_Res.Factor := F;
      Out_Res.Low_M_A := Low or else Low_Final;
      return Out_Res;
   end Bishop_Simplified_Slices;

   procedure Bishop_Simplified_Slices_Propagate
     (Slices, Std_Devs : Slice_Array; Max_Iterations : Natural; Tolerance : Real;
      Gradient : out Slice_Array; Item : out Slices_Uncertain_Result)
   is
      O : constant Bishop_Result := Bishop_Simplified_Slices (Slices, Max_Iterations, Tolerance);
      Den, Dg_Df : Real := 0.0;
   begin
      Gradient := [others => <>];
      if O.Status /= Ok then
         Item := (Status => O.Status, Argument => O.Argument, others => <>);
         return;
      elsif not O.Converged then
         Item := (Status => Not_Finite, Argument => Names.To_Bounded_String ("iteration"), others => <>);
         return;
      elsif Gradient'Length /= Slices'Length then
         Item := (Status => Out_Of_Range, Argument => Names.To_Bounded_String ("gradient"), others => <>);
         return;
      end if;
      Den := Driving_Sum (Slices);
      for S of Slices loop
         Dg_Df := Dg_Df + Bishop_Terms (S, O.Factor).D_Resist_F;
      end loop;
      Dg_Df := Dg_Df / Den;
      Uncertain_From_Terms (Slices, Std_Devs, O.Factor, Den, 1.0 - Dg_Df, True, O.Factor, O.Low_M_A,
                            Gradient, Item);
   end Bishop_Simplified_Slices_Propagate;

   function Bishop_Simplified_Slices_U
     (Slices, Std_Devs : Slice_Array; Max_Iterations : Natural; Tolerance : Real)
      return Slices_Uncertain_Result
   is
      G    : Slice_Array (Slices'Range);
      Item : Slices_Uncertain_Result;
   begin
      Bishop_Simplified_Slices_Propagate (Slices, Std_Devs, Max_Iterations, Tolerance, G, Item);
      return Item;
   end Bishop_Simplified_Slices_U;

   pragma Annotate (Gnatcheck, Exempt_On, "Metrics_Cyclomatic_Complexity",
                    "one branch for each slice case of the published form");
   procedure Circle_Slices
     (Height, Beta, Xc, Yc, Radius, X_Left, X_Right, Gamma, C, Phi, Ru : Real;
      Slices : in out Slice_Array; Item : out Result)
   is
      N : constant Natural := Slices'Length;
      Width, Toe, Xm, Dx, Ground, Base, H : Real;
   begin
      Item := (others => <>);
      if not Above (Height, 0.0) then
         Item := Bad ("height");
      elsif not (Is_Finite (Beta) and then Beta > 0.0 and then Beta < Half_Pi) then
         Item := Bad ("beta");
      elsif not (Is_Finite (Xc) and then Is_Finite (Yc)) then
         Item := Bad ("xc");
      elsif not Above (Radius, 0.0) then
         Item := Bad ("radius");
      elsif not (Is_Finite (X_Left) and then Is_Finite (X_Right) and then X_Left < X_Right) then
         Item := Bad ("x_left");
      elsif not Above (Gamma, 0.0) then
         Item := Bad ("gamma");
      elsif not At_Least (C, 0.0) then
         Item := Bad ("c");
      elsif not (Is_Finite (Phi) and then Phi >= 0.0 and then Phi < Half_Pi) then
         Item := Bad ("phi");
      elsif not Within (Ru, 0.0, 1.0) then
         Item := Bad ("ru");
      elsif N = 0 then
         Item := Bad ("out");
      end if;
      if Item.Status /= Ok then
         return;
      end if;
      Width := (X_Right - X_Left) / Real (N);
      Toe := Height / Tan (Beta);
      for I in Slices'Range loop
         Xm := X_Left + Width * (Real (I - Slices'First) + 0.5);
         Dx := Xc - Xm;
         if not (abs Dx < Radius) then
            Item := Bad ("x_left");
            return;
         end if;
         Ground := (if Xm <= 0.0 then Height elsif Xm >= Toe then 0.0 else Height - Xm * Tan (Beta));
         Base := Yc - Sqrt (Radius * Radius - Dx * Dx);
         H := Ground - Base;
         if not (H > 0.0) then
            Item := Bad ("x_right");
            return;
         end if;
         declare
            S : constant Slice :=
              (Weight => Gamma * H * Width, Width => Width, Alpha => Arcsin (Dx / Radius),
               U => Ru * Gamma * H, C => C, Phi => Phi);
         begin
            if not (Is_Finite (S.Weight) and then Is_Finite (S.Alpha) and then Is_Finite (S.U)) then
               Item := (Status => Not_Finite, Argument => Names.To_Bounded_String ("result"), Value => 0.0);
               return;
            end if;
            Slices (I) := S;
         end;
      end loop;
   end Circle_Slices;
   pragma Annotate (Gnatcheck, Exempt_Off, "Metrics_Cyclomatic_Complexity");

end Ricemath_Geotech.Slope.Slices;
