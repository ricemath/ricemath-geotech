with Ada.Numerics;
with Ada.Numerics.Long_Elementary_Functions;

package body Ricemath_Geotech.Settlement_Core is

   use Ada.Numerics.Long_Elementary_Functions;

   Pi    : constant Real := Ada.Numerics.Pi;
   Ln_10 : constant Real := 2.302585092994045684017991454684364;
   Tiny  : constant Real := 1.0 / 1.0E20;   --  stopping tolerance of a series
   Eps   : constant Real := 1.0 / 1.0E16;   --  tolerance of the Newton iteration
   Ring_Steps : constant := 2048;
   T_Switch   : constant Real := 1.0 / 5.0;

   subtype G_Array is Gradient_Array;

   --  The value is finite: the gradient may be infinite (the plain call does not use it).
   function Make (Value : Real; Grad : G_Array) return Eval is
   begin
      if Is_Finite (Value) then
         return (Value => Value, Grad => Grad, others => <>);
      end if;
      return (Status => Not_Finite, Argument => Names.To_Bounded_String ("result"), others => <>);
   end Make;

   function To_Result (E : Eval) return Result is
     (Status => E.Status, Argument => E.Argument, Value => (if E.Status = Ok then E.Value else 0.0));

   function Erfc (X : Real) return Real is
      Pi_Root : constant Real := Sqrt (Pi);
   begin
      if X >= 2.0 then
         declare
            T : Real := X;
         begin
            for K in reverse 1 .. 300 loop
               T := X + (Real (K) / 2.0) / T;
            end loop;
            return Exp (-X * X) / (Pi_Root * T);
         end;
      end if;
      declare
         Term : Real := X;
         Sum  : Real := X;
      begin
         for N in 1 .. 200 loop
            Term := Term * 2.0 * X * X / Real (2 * N + 1);
            Sum := Sum + Term;
            exit when Term < Tiny * Sum;
         end loop;
         return 1.0 - 2.0 / Pi_Root * Exp (-X * X) * Sum;
      end;
   end Erfc;

   --  log(1 + u) without the loss of the small u.
   function Log1p (U : Real) return Real is
      W : constant Real := 1.0 + U;
   begin
      if W = 1.0 then
         return U;
      end if;
      return Log (W) * U / (W - 1.0);
   end Log1p;

   --  exp(y) - 1 without the loss of the small y.
   function Expm1 (Y : Real) return Real is
   begin
      if abs Y < 0.5 then
         declare
            Term : Real := Y;
            Sum  : Real := Y;
         begin
            for N in 2 .. 40 loop
               Term := Term * Y / Real (N);
               Sum := Sum + Term;
               exit when abs Term < Tiny * abs Sum;
            end loop;
            return Sum;
         end;
      end if;
      return Exp (Y) - 1.0;
   end Expm1;

   function Log10 (X : Real) return Real is (Log (X, 10.0));

   function Eval_Point_Load_Stress (S : Settings_Type; V : V_Array) return Eval is
      pragma Unreferenced (S);
      P : constant Real := V (1);
      R : constant Real := V (2);
      Z : constant Real := V (3);
   begin
      if not Is_Finite (P) then return Fail ("load"); end if;
      if not At_Least (R, 0.0) then return Fail ("r"); end if;
      if not Above (Z, 0.0) then return Fail ("z"); end if;
      declare
         D   : constant Real := R * R + Z * Z;
         K   : constant Real := 3.0 * Z * Z * Z / (2.0 * Pi * D * D * Sqrt (D));
         D35 : constant Real := D * D * D * Sqrt (D);
      begin
         return Make (P * K,
                      [K,
                       -15.0 * P * Z * Z * Z * R / (2.0 * Pi * D35),
                       3.0 * P * Z * Z * (3.0 * R * R - 2.0 * Z * Z) / (2.0 * Pi * D35),
                       others => 0.0]);
      end;
   end Eval_Point_Load_Stress;

   function Eval_Line_Load_Stress (S : Settings_Type; V : V_Array) return Eval is
      pragma Unreferenced (S);
      Q : constant Real := V (1);
      X : constant Real := V (2);
      Z : constant Real := V (3);
   begin
      if not Is_Finite (Q) then return Fail ("load"); end if;
      if not Is_Finite (X) then return Fail ("x"); end if;
      if not Above (Z, 0.0) then return Fail ("z"); end if;
      declare
         D : constant Real := X * X + Z * Z;
         K : constant Real := 2.0 * Z * Z * Z / (Pi * D * D);
      begin
         return Make (Q * K,
                      [K,
                       -8.0 * Q * Z * Z * Z * X / (Pi * D * D * D),
                       2.0 * Q * Z * Z * (3.0 * X * X - Z * Z) / (Pi * D * D * D),
                       others => 0.0]);
      end;
   end Eval_Line_Load_Stress;

   function Eval_Strip_Load_Stress (S : Settings_Type; V : V_Array) return Eval is
      pragma Unreferenced (S);
      Q : constant Real := V (1);
      X : constant Real := V (2);
      Z : constant Real := V (3);
      B : constant Real := V (4);
   begin
      if not Is_Finite (Q) then return Fail ("q"); end if;
      if not Is_Finite (X) then return Fail ("x"); end if;
      if not Above (Z, 0.0) then return Fail ("z"); end if;
      if not Above (B, 0.0) then return Fail ("b"); end if;
      declare
         H     : constant Real := B / 2.0;
         T1    : constant Real := Arctan (X + H, Z);
         T2    : constant Real := Arctan (X - H, Z);
         D1    : constant Real := (X + H) * (X + H) + Z * Z;
         D2    : constant Real := (X - H) * (X - H) + Z * Z;
         Alpha : constant Real := T1 - T2;
         Dl    : constant Real := T2;
         Phase : constant Real := Alpha + 2.0 * Dl;
         Phi   : constant Real := Alpha + Sin (Alpha) * Cos (Phase);
         Phi_A : constant Real := 1.0 + Cos (2.0 * Alpha + 2.0 * Dl);
         Phi_D : constant Real := -2.0 * Sin (Alpha) * Sin (Phase);
         F1    : constant Real := Phi_A;
         F2    : constant Real := Phi_D - Phi_A;
      begin
         return Make (Q * Phi / Pi,
                      [Phi / Pi,
                       Q / Pi * (F1 * Z / D1 + F2 * Z / D2),
                       Q / Pi * (F1 * (-(X + H)) / D1 + F2 * (-(X - H)) / D2),
                       Q / Pi * (F1 * 0.5 * Z / D1 - F2 * 0.5 * Z / D2),
                       others => 0.0]);
      end;
   end Eval_Strip_Load_Stress;

   function Eval_Circular_Load_Stress (S : Settings_Type; V : V_Array) return Eval is
      pragma Unreferenced (S);
      Q : constant Real := V (1);
      Z : constant Real := V (2);
      A : constant Real := V (3);
   begin
      if not Is_Finite (Q) then return Fail ("q"); end if;
      if not Above (Z, 0.0) then return Fail ("z"); end if;
      if not Above (A, 0.0) then return Fail ("a"); end if;
      declare
         T   : constant Real := A / Z;
         Sv  : constant Real := 1.0 + T * T;
         W   : constant Real := 1.0 / (Sv * Sqrt (Sv));
         D_A : constant Real := 3.0 * Q * T / (Z * Sv * Sv * Sqrt (Sv));
      begin
         return Make (Q * (1.0 - W), [1.0 - W, -A * D_A / Z, D_A, others => 0.0]);
      end;
   end Eval_Circular_Load_Stress;

   function Eval_Circular_Load_Stress_At (S : Settings_Type; V : V_Array) return Eval is
      pragma Unreferenced (S);
      Q : constant Real := V (1);
      Z : constant Real := V (2);
      R : constant Real := V (3);
      A : constant Real := V (4);
   begin
      if not Is_Finite (Q) then return Fail ("q"); end if;
      if not Above (Z, 0.0) then return Fail ("z"); end if;
      if not At_Least (R, 0.0) then return Fail ("r"); end if;
      if not Above (A, 0.0) then return Fail ("a"); end if;
      declare
         Step : constant Real := Pi / Real (Ring_Steps);
         F, Ka, Kr : Real := 0.0;
      begin
         for I in 0 .. Ring_Steps loop
            declare
               W   : constant Real := (if I = 0 or else I = Ring_Steps then 0.5 else 1.0);
               Psi : constant Real := Step * Real (I);
               Sn  : constant Real := Sin (Psi / 2.0);
               C   : constant Real := Cos (Psi);
               R2  : constant Real := (A - R) * (A - R) + 4.0 * A * R * Sn * Sn;
               U   : constant Real := R2 / (Z * Z);
               H   : constant Real :=
                 (if R2 = 0.0 then 1.5 / (Z * Z) else -Expm1 (-1.5 * Log1p (U)) / R2);
               Dd  : constant Real := R2 + Z * Z;
               Kern : constant Real := 3.0 * Z * Z * Z / (2.0 * Pi * Dd * Dd * Sqrt (Dd));
            begin
               F := F + W * A * (A - R * C) * H;
               Ka := Ka + W * Kern * A;
               Kr := Kr + W * Kern * A * C;
            end;
         end loop;
         declare
            Fv  : constant Real := F * Step / Pi;
            D_A : constant Real := 2.0 * Ka * Step;
            D_R : constant Real := -2.0 * Kr * Step;
            D_Z : constant Real := -(R * D_R + A * D_A) / Z;
         begin
            return Make (Q * Fv, [Fv, Q * D_Z, Q * D_R, Q * D_A, others => 0.0]);
         end;
      end;
   end Eval_Circular_Load_Stress_At;

   --  The influence value of one corner, and its derivatives with respect to the sides.
   function Corner_I (B, L, Z : Real) return Real is
      M     : constant Real := B / Z;
      N     : constant Real := L / Z;
      Vv    : constant Real := M * M + N * N + 1.0;
      Mn    : constant Real := M * N;
      Sv    : constant Real := Sqrt (Vv);
      First : constant Real := 2.0 * Mn * Sv / (Vv + Mn * Mn) * (Vv + 1.0) / Vv;
      Sec   : constant Real := Arctan (2.0 * Mn * Sv, Vv - Mn * Mn);
   begin
      return (First + Sec) / (4.0 * Pi);
   end Corner_I;

   function Corner_I_B (B, L, Z : Real) return Real is
      C2 : constant Real := B * B + Z * Z;
      D  : constant Real := C2 + L * L;
   begin
      return Z * Z * Z * L * (2.0 * L * L + 3.0 * C2) / (2.0 * Pi * C2 * C2 * D * Sqrt (D));
   end Corner_I_B;

   --  The derivative with respect to the side L.
   function Corner_I_L (Side_1, Side_2, Depth : Real) return Real is
   begin
      return Corner_I_B (Side_2, Side_1, Depth);
   end Corner_I_L;

   function Sg (U : Real) return Real is
     (if U > 0.0 then 1.0 elsif U < 0.0 then -1.0 else 0.0);

   type Triple is array (1 .. 3) of Real;

   function Signed_Corner (U, V, Z : Real) return Triple is
      Au : constant Real := abs U;
      Av : constant Real := abs V;
   begin
      return [Sg (U) * Sg (V) * Corner_I (Au, Av, Z),
              Sg (V) * Corner_I_B (Au, Av, Z),
              Sg (U) * Corner_I_L (Au, Av, Z)];
   end Signed_Corner;

   function Eval_Rectangular_Corner_Stress (S : Settings_Type; V : V_Array) return Eval is
      pragma Unreferenced (S);
      Q : constant Real := V (1);
      B : constant Real := V (2);
      L : constant Real := V (3);
      Z : constant Real := V (4);
   begin
      if not Is_Finite (Q) then return Fail ("q"); end if;
      if not Above (B, 0.0) then return Fail ("b"); end if;
      if not Above (L, 0.0) then return Fail ("l"); end if;
      if not Above (Z, 0.0) then return Fail ("z"); end if;
      declare
         I  : constant Real := Corner_I (B, L, Z);
         Ib : constant Real := Corner_I_B (B, L, Z);
         Il : constant Real := Corner_I_L (B, L, Z);
      begin
         return Make (Q * I, [I, Q * Ib, Q * Il, -Q * (B * Ib + L * Il) / Z, others => 0.0]);
      end;
   end Eval_Rectangular_Corner_Stress;

   function Eval_Rectangular_Load_Stress (S : Settings_Type; V : V_Array) return Eval is
      pragma Unreferenced (S);
      Q : constant Real := V (1);
      B : constant Real := V (2);
      L : constant Real := V (3);
      X : constant Real := V (4);
      Y : constant Real := V (5);
      Z : constant Real := V (6);
   begin
      if not Is_Finite (Q) then return Fail ("q"); end if;
      if not Above (B, 0.0) then return Fail ("b"); end if;
      if not Above (L, 0.0) then return Fail ("l"); end if;
      if not Is_Finite (X) then return Fail ("x"); end if;
      if not Is_Finite (Y) then return Fail ("y"); end if;
      if not Above (Z, 0.0) then return Fail ("z"); end if;
      declare
         T1  : constant Triple := Signed_Corner (B - X, L - Y, Z);
         T2  : constant Triple := Signed_Corner (X, L - Y, Z);
         T3  : constant Triple := Signed_Corner (B - X, Y, Z);
         T4  : constant Triple := Signed_Corner (X, Y, Z);
         F   : constant Real := T1 (1) + T2 (1) + T3 (1) + T4 (1);
         F_B : constant Real := T1 (2) + T3 (2);
         F_L : constant Real := T1 (3) + T2 (3);
         F_X : constant Real := -T1 (2) + T2 (2) - T3 (2) + T4 (2);
         F_Y : constant Real := -T1 (3) - T2 (3) + T3 (3) + T4 (3);
         F_Z : constant Real := -(B * F_B + L * F_L + X * F_X + Y * F_Y) / Z;
      begin
         return Make (Q * F, [F, Q * F_B, Q * F_L, Q * F_X, Q * F_Y, Q * F_Z, others => 0.0]);
      end;
   end Eval_Rectangular_Load_Stress;

   function Eval_Primary_Consolidation_Settlement (S : Settings_Type; V : V_Array) return Eval is
      pragma Unreferenced (S);
      H  : constant Real := V (1);
      E0 : constant Real := V (2);
      Cc : constant Real := V (3);
      Cr : constant Real := V (4);
      S0 : constant Real := V (5);
      Ds : constant Real := V (6);
      Pc : constant Real := V (7);
   begin
      if not At_Least (H, 0.0) then return Fail ("h"); end if;
      if not At_Least (E0, 0.0) then return Fail ("e0"); end if;
      if not At_Least (Cc, 0.0) then return Fail ("cc"); end if;
      if not At_Least (Cr, 0.0) then return Fail ("cr"); end if;
      if not Above (S0, 0.0) then return Fail ("sigma0"); end if;
      if not Is_Finite (Ds) then return Fail ("d_sigma"); end if;
      if not Above (Pc, 0.0) then return Fail ("pc"); end if;
      if Pc < S0 then return Fail ("pc"); end if;
      declare
         Sf    : constant Real := S0 + Ds;
      begin
         if not Above (Sf, 0.0) then return Fail ("d_sigma"); end if;
         declare
            K     : constant Real := H / (1.0 + E0);
            Sum_A : constant Real := Cr * Log10 (Sf / S0);
            Sum_B : constant Real := Cr * Log10 (Pc / S0) + Cc * Log10 (Sf / Pc);
            On_B  : constant Boolean := Sf > Pc;

            function Grad_With (B : Boolean) return G_Array is
               L_A : constant Real := Log10 (Sf / S0);
               L_B : constant Real := Log10 (Pc / S0);
               Sm  : constant Real := (if B then Sum_B else Sum_A);
            begin
               if B then
                  return [Sm / (1.0 + E0),
                          -Sm * H / ((1.0 + E0) * (1.0 + E0)),
                          K * Log10 (Sf / Pc),
                          K * L_B,
                          K * (-Cr / S0 + Cc / Sf) / Ln_10,
                          K * Cc / (Ln_10 * Sf),
                          K * (Cr - Cc) / (Ln_10 * Pc),
                          others => 0.0];
               end if;
               return [Sm / (1.0 + E0),
                       -Sm * H / ((1.0 + E0) * (1.0 + E0)),
                       0.0,
                       K * L_A,
                       K * Cr * (1.0 / Sf - 1.0 / S0) / Ln_10,
                       K * Cr / (Ln_10 * Sf),
                       0.0,
                       others => 0.0];
            end Grad_With;

            Result : Eval := Make (K * (if On_B then Sum_B else Sum_A), Grad_With (On_B));
         begin
            if Result.Status = Ok then
               Result.Has_Seam := True;
               Result.Seam_G := Sf - Pc;
               Result.Seam_G_Grad := [5 => 1.0, 6 => 1.0, 7 => -1.0, others => 0.0];
               Result.Seam_Alt_Grad := Grad_With (not On_B);
               Result.Seam_Step := 0.0;
               Result.Seam_Input := Names.To_Bounded_String ("d_sigma");
            end if;
            return Result;
         end;
      end;
   end Eval_Primary_Consolidation_Settlement;

   function Eval_Consolidation_Time_Factor (S : Settings_Type; V : V_Array) return Eval is
      pragma Unreferenced (S);
      Cv : constant Real := V (1);
      T  : constant Real := V (2);
      H  : constant Real := V (3);
   begin
      if not At_Least (Cv, 0.0) then return Fail ("cv"); end if;
      if not At_Least (T, 0.0) then return Fail ("t"); end if;
      if not Above (H, 0.0) then return Fail ("h_dr"); end if;
      return Make (Cv * T / (H * H),
                   [T / (H * H), Cv / (H * H), -2.0 * Cv * T / (H * H * H), others => 0.0]);
   end Eval_Consolidation_Time_Factor;

   type Pair is record
      Value, Slope : Real;
   end record;

   function Degree_And_Slope (T : Real) return Pair is
   begin
      if T >= T_Switch then
         declare
            S, D : Real := 0.0;
         begin
            for K in 0 .. 199 loop
               declare
                  M : constant Real := (2.0 * Real (K) + 1.0) * Pi / 2.0;
                  E : constant Real := Exp (-M * M * T);
               begin
                  S := S + 2.0 / (M * M) * E;
                  D := D + 2.0 * E;
                  exit when E < Tiny;
               end;
            end loop;
            return (1.0 - S, D);
         end;
      end if;
      declare
         Sq   : constant Real := Sqrt (T);
         Isp  : constant Real := 1.0 / Sqrt (Pi);
         S    : Real := Isp;
         D    : Real := 0.5 * Isp;
         Sign : Real := -1.0;
      begin
         for N in 1 .. 39 loop
            declare
               X  : constant Real := Real (N) / Sq;
               Ex : constant Real := Exp (-X * X);
            begin
               exit when Ex < Tiny;
               S := S + 2.0 * Sign * (Ex * Isp - X * Erfc (X));
               D := D + Sign * Ex * Isp;
               Sign := -Sign;
            end;
         end loop;
         return (2.0 * Sq * S, 2.0 * D / Sq);
      end;
   end Degree_And_Slope;

   function Eval_Degree_Of_Consolidation (S : Settings_Type; V : V_Array) return Eval is
      pragma Unreferenced (S);
      T : constant Real := V (1);
   begin
      if not At_Least (T, 0.0) then return Fail ("tv"); end if;
      if T = 0.0 then
         declare
            Zero : Eval := Make (0.0, [others => 0.0]);
         begin
            Zero.Grad_Unavailable := True;
            return Zero;
         end;
      end if;
      declare
         P : constant Pair := Degree_And_Slope (T);
      begin
         return Make (P.Value, [1 => P.Slope, others => 0.0]);
      end;
   end Eval_Degree_Of_Consolidation;

   function Eval_Time_Factor_From_Degree (S : Settings_Type; V : V_Array) return Eval is
      pragma Unreferenced (S);
      U : constant Real := V (1);
   begin
      if not (Is_Finite (U) and then U >= 0.0 and then U < 1.0) then return Fail ("u"); end if;
      if U = 0.0 then
         return Make (0.0, [others => 0.0]);
      end if;
      declare
         T      : Real :=
           (if U < 3.0 / 5.0 then Pi * U * U / 4.0
            else -Log ((1.0 - U) * Pi * Pi / 8.0) / (Pi * Pi / 4.0));
         Lo     : Real := 0.0;
         Hi     : Real := 1000.0;
      begin
         for Iter in 1 .. 200 loop
            declare
               P    : constant Pair := Degree_And_Slope (T);
               F    : constant Real := P.Value - U;
               Next : Real;
               Done : Boolean;
            begin
               if F > 0.0 then
                  Hi := T;
               else
                  Lo := T;
               end if;
               --  An infinite step is a step outside the bracket: the next value is the middle.
               if P.Slope /= 0.0 and then abs F <= abs P.Slope * 1.0E300 then
                  Next := T - F / P.Slope;
               else
                  Next := Hi + 1.0;
               end if;
               if not (Next > Lo and then Next < Hi) then
                  Next := 0.5 * (Lo + Hi);
               end if;
               Done := abs (Next - T) <= Eps * Next or else Hi - Lo <= Eps * Hi;
               T := Next;
               exit when Done;
            end;
         end loop;
         return Make (T, [1 => 1.0 / Degree_And_Slope (T).Slope, others => 0.0]);
      end;
   end Eval_Time_Factor_From_Degree;

   function Eval_Degree_Of_Consolidation_At_Depth (S : Settings_Type; V : V_Array) return Eval is
      pragma Unreferenced (S);
      Zh : constant Real := V (1);
      T  : constant Real := V (2);
   begin
      if not (Is_Finite (Zh) and then Zh >= 0.0 and then Zh <= 2.0) then return Fail ("z_over_h"); end if;
      if not Above (T, 0.0) then return Fail ("tv"); end if;
      declare
         Sm, Dz, Dt : Real := 0.0;
      begin
         for K in 0 .. 399_999 loop
            declare
               M  : constant Real := (2.0 * Real (K) + 1.0) * Pi / 2.0;
               E  : constant Real := Exp (-M * M * T);
               Sn : constant Real := Sin (M * Zh);
               Cs : constant Real := Cos (M * Zh);
            begin
               Sm := Sm + 2.0 / M * Sn * E;
               Dz := Dz + 2.0 * Cs * E;
               Dt := Dt + 2.0 * M * Sn * E;
               exit when E * M < Tiny;
            end;
         end loop;
         return Make (1.0 - Sm, [-Dz, Dt, others => 0.0]);
      end;
   end Eval_Degree_Of_Consolidation_At_Depth;

   --  The second branch of the hand form and its slope.
   function Hand_Second (T : Real) return Pair is
      A : constant Real := 1781.0 / 1000.0;
      B : constant Real := 933.0 / 1000.0;
      P : constant Real := 10.0 ** ((A - T) / B - 2.0);
   begin
      return (1.0 - P, Ln_10 * P / B);
   end Hand_Second;

   function Eval_Degree_Of_Consolidation_Hand (S : Settings_Type; V : V_Array) return Eval is
      pragma Unreferenced (S);
      T : constant Real := V (1);
   begin
      if not At_Least (T, 0.0) then return Fail ("tv"); end if;
      declare
         Ts     : constant Real := 9.0 / 25.0 * Pi / 4.0;
         First  : constant Pair := (Sqrt (4.0 * T / Pi), 1.0 / Sqrt (Pi * T));
         Second : constant Pair := Hand_Second (T);
         Main   : constant Pair := (if T <= Ts then First else Second);
         Alt    : constant Pair := (if T <= Ts then Second else First);
         Result : Eval := Make (Main.Value, [1 => Main.Slope, others => 0.0]);
      begin
         if Result.Status = Ok then
            Result.Has_Seam := True;
            Result.Seam_G := T - Ts;
            Result.Seam_G_Grad := [1 => 1.0, others => 0.0];
            Result.Seam_Alt_Grad := [1 => Alt.Slope, others => 0.0];
            Result.Seam_Step := abs (Sqrt (4.0 * Ts / Pi) - Hand_Second (Ts).Value);
            Result.Seam_Input := Names.To_Bounded_String ("tv");
         end if;
         return Result;
      end;
   end Eval_Degree_Of_Consolidation_Hand;

   function Eval_Immediate_Elastic_Settlement (S : Settings_Type; V : V_Array) return Eval is
      pragma Unreferenced (S);
      Q   : constant Real := V (1);
      B   : constant Real := V (2);
      Es  : constant Real := V (3);
      Nu  : constant Real := V (4);
      Inf : constant Real := V (5);
   begin
      if not Is_Finite (Q) then return Fail ("q"); end if;
      if not Above (B, 0.0) then return Fail ("b"); end if;
      if not Above (Es, 0.0) then return Fail ("es"); end if;
      if not (Is_Finite (Nu) and then Nu >= 0.0 and then Nu <= 0.5) then return Fail ("nu"); end if;
      if not At_Least (Inf, 0.0) then return Fail ("influence"); end if;
      declare
         C     : constant Real := 1.0 - Nu * Nu;
         Value : constant Real := Q * B * C * Inf / Es;
      begin
         return Make (Value,
                      [B * C * Inf / Es,
                       Q * C * Inf / Es,
                       -Value / Es,
                       -2.0 * Nu * Q * B * Inf / Es,
                       Q * B * C / Es,
                       others => 0.0]);
      end;
   end Eval_Immediate_Elastic_Settlement;

   function Eval_Corner_Influence_Factor (S : Settings_Type; V : V_Array) return Eval is
      pragma Unreferenced (S);
      M : constant Real := V (1);
   begin
      if not Above (M, 0.0) then return Fail ("l_over_b"); end if;
      declare
         Sv : constant Real := Sqrt (1.0 + M * M);
      begin
         return Make ((M * Log ((1.0 + Sv) / M) + Log (M + Sv)) / Pi,
                      [1 => Log ((1.0 + Sv) / M) / Pi, others => 0.0]);
      end;
   end Eval_Corner_Influence_Factor;

   function Eval_Centre_Influence_Factor (S : Settings_Type; V : V_Array) return Eval is
      E : constant Eval := Eval_Corner_Influence_Factor (S, V);
   begin
      if E.Status /= Ok then
         return E;
      end if;
      return Make (2.0 * E.Value, [1 => 2.0 * E.Grad (1), others => 0.0]);
   end Eval_Centre_Influence_Factor;

   function Eval_Secondary_Compression_Settlement (S : Settings_Type; V : V_Array) return Eval is
      pragma Unreferenced (S);
      Ca : constant Real := V (1);
      Ep : constant Real := V (2);
      H  : constant Real := V (3);
      T1 : constant Real := V (4);
      T2 : constant Real := V (5);
   begin
      if not At_Least (Ca, 0.0) then return Fail ("c_alpha"); end if;
      if not At_Least (Ep, 0.0) then return Fail ("e_p"); end if;
      if not At_Least (H, 0.0) then return Fail ("h"); end if;
      if not Above (T1, 0.0) then return Fail ("t1"); end if;
      if not (Is_Finite (T2) and then T2 >= T1) then return Fail ("t2"); end if;
      declare
         K     : constant Real := 1.0 + Ep;
         Lg    : constant Real := Log10 (T2 / T1);
         Value : constant Real := Ca * H * Lg / K;
      begin
         return Make (Value,
                      [H * Lg / K,
                       -Value / K,
                       Ca * Lg / K,
                       -Ca * H / (K * Ln_10 * T1),
                       Ca * H / (K * Ln_10 * T2),
                       others => 0.0]);
      end;
   end Eval_Secondary_Compression_Settlement;

end Ricemath_Geotech.Settlement_Core;
