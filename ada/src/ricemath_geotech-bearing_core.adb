--  An input can be infinity (a strip has l = infinity): the checks of valid data would stop it.
pragma Validity_Checks (Off);
with Ada.Numerics;
with Ada.Numerics.Long_Elementary_Functions;

package body Ricemath_Geotech.Bearing_Core is

   use Ada.Numerics.Long_Elementary_Functions;
   use Ricemath_Geotech.Uncertainty;

   Pi      : constant Real := Ada.Numerics.Pi;
   Half_Pi : constant Real := Pi / 2.0;

   -----------------------------------------------------------------------------------------
   --  Forward-mode numbers

   function Const (X : Real) return Dual is ((V => X, G => (others => 0.0)));

   function Var (X : Real; I : Positive) return Dual is
      R : Dual := (V => X, G => (others => 0.0));
   begin
      if I <= Max_Inputs then
         R.G (I) := 1.0;
      end if;
      return R;
   end Var;

   function "+" (A, B : Dual) return Dual is
      R : Dual;
   begin
      R.V := A.V + B.V;
      for I in R.G'Range loop
         R.G (I) := A.G (I) + B.G (I);
      end loop;
      return R;
   end "+";

   function "-" (A, B : Dual) return Dual is
      R : Dual;
   begin
      R.V := A.V - B.V;
      for I in R.G'Range loop
         R.G (I) := A.G (I) - B.G (I);
      end loop;
      return R;
   end "-";

   function "-" (A : Dual) return Dual is
      R : Dual;
   begin
      R.V := -A.V;
      for I in R.G'Range loop
         R.G (I) := -A.G (I);
      end loop;
      return R;
   end "-";

   function "*" (A, B : Dual) return Dual is
      R : Dual;
   begin
      R.V := A.V * B.V;
      for I in R.G'Range loop
         R.G (I) := A.G (I) * B.V + A.V * B.G (I);
      end loop;
      return R;
   end "*";

   function "/" (A, B : Dual) return Dual is
      R : Dual;
      Q : constant Real := A.V / B.V;
   begin
      R.V := Q;
      for I in R.G'Range loop
         R.G (I) := (A.G (I) - Q * B.G (I)) / B.V;
      end loop;
      return R;
   end "/";

   function K (X : Real) return Dual renames Const;

   --  Chain rule: the new value F and the derivative DF of the function at X.
   function Map (X : Dual; F, DF : Real) return Dual is
      R : Dual;
   begin
      R.V := F;
      for I in R.G'Range loop
         R.G (I) := X.G (I) * DF;
      end loop;
      return R;
   end Map;

   function Exp (X : Dual) return Dual is
      E : constant Real := Ada.Numerics.Long_Elementary_Functions.Exp (X.V);
   begin
      return Map (X, E, E);
   end Exp;

   function Sin (X : Dual) return Dual is
     (Map (X, Ada.Numerics.Long_Elementary_Functions.Sin (X.V),
           Ada.Numerics.Long_Elementary_Functions.Cos (X.V)));

   function Cos (X : Dual) return Dual is
     (Map (X, Ada.Numerics.Long_Elementary_Functions.Cos (X.V),
           -Ada.Numerics.Long_Elementary_Functions.Sin (X.V)));

   function Tan (X : Dual) return Dual is
      T : constant Real := Ada.Numerics.Long_Elementary_Functions.Tan (X.V);
   begin
      return Map (X, T, 1.0 + T * T);
   end Tan;

   function Atan (X : Dual) return Dual is
     (Map (X, Ada.Numerics.Long_Elementary_Functions.Arctan (X.V), 1.0 / (1.0 + X.V * X.V)));

   --  Square root. At 0 the derivative is infinite and the caller gets Not_Finite when it needs it.
   function Sqrt (X : Dual) return Dual is
      S : constant Real := Ada.Numerics.Long_Elementary_Functions.Sqrt (Real'Max (X.V, 0.0));
      D : constant Real := (if X.V > 0.0 then 0.5 / S else Real'Last * 2.0);
   begin
      return Map (X, S, D);
   end Sqrt;

   function Powi (X : Dual; N : Natural) return Dual is
      R : Dual := K (1.0);
   begin
      for I in 1 .. N loop
         R := R * X;
      end loop;
      return R;
   end Powi;

   --  exp(t) - 1 without the cancellation: exp(t) - 1 = 2 u / (1 - u) with u = tanh(t / 2).
   function Expm1 (T : Real) return Real is
      U : constant Real := Tanh (T / 2.0);
   begin
      return 2.0 * U / (1.0 - U);
   end Expm1;

   --  (exp(x) - 1)/x with the value 1 at 0 (a series for small x, so that the value and the
   --  derivative stay exact).
   function Expm1_Over_X (X : Dual) return Dual is
      T      : constant Real := X.V;
      F, DF  : Real;
   begin
      if abs T < 1.0 / 1000.0 then
         F := 1.0 + T * (0.5 + T * (1.0 / 6.0 + T * (1.0 / 24.0 + T * (1.0 / 120.0 + T / 720.0))));
         DF := 0.5 + T * (1.0 / 3.0 + T * (1.0 / 8.0 + T * (1.0 / 30.0 + T / 144.0)));
      else
         declare
            M : constant Real := Expm1 (T);
         begin
            F := M / T;
            DF := (Ada.Numerics.Long_Elementary_Functions.Exp (T) * T - M) / (T * T);
         end;
      end if;
      return Map (X, F, DF);
   end Expm1_Over_X;

   function At_Least_D (A : Dual; Floor : Real) return Dual is (if A.V < Floor then K (Floor) else A);

   -----------------------------------------------------------------------------------------
   --  Checks

   function Bad (Argument : String) return Out_Rec is
     ((Status => Out_Of_Range, Argument => Names.To_Bounded_String (Argument), others => <>));

   function Nonneg (X : Real) return Boolean is (At_Least (X, 0.0));
   function Positive_Real (X : Real) return Boolean is (Above (X, 0.0));
   function Angle (X : Real) return Boolean is (Is_Finite (X) and then X >= 0.0 and then X < Half_Pi);

   function Finite_D (X : Dual) return Boolean is
     (Is_Finite (X.V) and then (for all G of X.G => Is_Finite (G)));

   --  Combine the N values and the factors with the three inputs of the general form.
   function Assemble (C, Q, Gamma, B : Dual; N, P : Triple) return Out_Rec is
      Tc    : constant Dual := C * N (1) * P (1);
      Tq    : constant Dual := Q * N (2) * P (2);
      Tg    : constant Dual := K (0.5) * Gamma * B * N (3) * P (3);
      Total : constant Dual := Tc + Tq + Tg;
   begin
      if not (Finite_D (Total) and then Finite_D (Tc) and then Finite_D (Tq) and then Finite_D (Tg)) then
         return (Status => Not_Finite, Argument => Names.To_Bounded_String ("q_ult"), others => <>);
      end if;
      return (Status => Ok, Argument => Names.Null_Bounded_String,
              Q => Total, Tc => Tc, Tq => Tq, Tg => Tg, N => N, P => P);
   end Assemble;

   function Single (Q : Dual; Name : String) return Out_Rec is
   begin
      if not Finite_D (Q) then
         return (Status => Not_Finite, Argument => Names.To_Bounded_String (Name), others => <>);
      end if;
      return (Status => Ok, Argument => Names.Null_Bounded_String, Q => Q, others => <>);
   end Single;

   function To_Eval (O : Out_Rec; N : Positive; Water : Boolean := False; Local : Boolean := False)
      return Eval
   is
      E : Eval;
   begin
      if O.Status /= Ok then
         return (Status => O.Status, Argument => O.Argument, others => <>);
      end if;
      E.Value := O.Q.V;
      for I in 1 .. Max_Inputs loop
         E.Grad (I) := (if I <= N then O.Q.G (I) else 0.0);
      end loop;
      if Water then
         E.D_Gw := O.Q.G (6);
      end if;
      if Local then
         E.D_Local := O.Q.G (6);
      end if;
      return E;
   end To_Eval;

   -----------------------------------------------------------------------------------------
   --  Factors shared by Meyerhof and Hansen: Nq = Kp exp(pi tan phi), Kp = tan^2(pi/4 + phi/2).
   --  Nc = (Nq - 1) cot(phi) is written without the cancellation at phi = 0:
   --  Nc = 2 cos(phi) exp(x)/(1 - sin(phi)) + pi (exp(x) - 1)/x with x = pi tan(phi); Nc(0) = pi + 2.

   procedure N_Meyerhof_Hansen (Phi : Dual; Kp, Nq, Nc : out Dual) is
      S   : constant Dual := Sin (Phi);
      One : constant Dual := K (1.0);
      X   : constant Dual := K (Pi) * Tan (Phi);
      Ex  : constant Dual := Exp (X);
   begin
      Kp := (One + S) / (One - S);
      Nq := Kp * Ex;
      Nc := K (2.0) * Cos (Phi) * Ex / (One - S) + K (Pi) * Expm1_Over_X (X);
   end N_Meyerhof_Hansen;

   -----------------------------------------------------------------------------------------
   --  Terzaghi

   --  Interpolate ln Ng of the table at phi (rad). Between 0 and 2 degrees Ng is linear from 0.
   --  Outside 0 to 50 degrees the last segment is extended.
   function Ng_Terzaghi (Phi : Dual; Table : Bearing_Table.Table_52) return Dual is
      Deg : constant Dual := Phi * K (180.0 / Pi);
      I   : Positive := 1;
   begin
      while I <= 39 and then Deg.V >= Bearing_Table.Degrees (I + 1) loop
         I := I + 1;
      end loop;
      declare
         D0 : constant Real := Bearing_Table.Degrees (I);
         D1 : constant Real := Bearing_Table.Degrees (I + 1);
         G0 : constant Real := Table.Ng_Terzaghi (I);
         G1 : constant Real := Table.Ng_Terzaghi (I + 1);
         T  : constant Dual := (Deg - K (D0)) / K (D1 - D0);
      begin
         if G0 <= 0.0 then
            return K (G1) * T;
         end if;
         return Exp (K (Log (G0)) + T * K (Log (G1) - Log (G0)));
      end;
   end Ng_Terzaghi;

   function Terzaghi
     (X : Dual_Array; Shape : Terzaghi_Shape; Local : Boolean; Table : Bearing_Table.Table_52)
      return Out_Rec
   is
      One : constant Dual := K (1.0);
   begin
      if not Nonneg (X (1).V) then
         return Bad ("c");
      elsif not Nonneg (X (2).V) then
         return Bad ("q");
      elsif not Nonneg (X (3).V) then
         return Bad ("gamma");
      elsif not Positive_Real (X (4).V) then
         return Bad ("b");
      elsif not Angle (X (5).V) then
         return Bad ("phi");
      elsif not (Is_Finite (X (6).V) and then X (6).V > 0.0 and then X (6).V <= 1.0) then
         return Bad ("local_shear_fraction");
      end if;
      declare
         C   : constant Dual := (if Local then X (6) * X (1) else X (1));
         Phi : constant Dual := (if Local then Atan (X (6) * Tan (X (5))) else X (5));
         --  Nq = exp(2 (3 pi/4 - phi/2) tan phi)/(2 cos^2(pi/4 + phi/2)); 2 cos^2(pi/4 + phi/2) = 1 - sin(phi).
         W   : constant Dual := K (3.0 * Half_Pi) - Phi;
         A   : constant Dual := W * Tan (Phi);
         Den : constant Dual := One - Sin (Phi);
         Nq  : constant Dual := Exp (A) / Den;
         --  Nc = (Nq - 1) cot(phi) = (w (exp(a) - 1)/a + cos(phi))/(1 - sin(phi)); Nc(0) = 3 pi/2 + 1.
         Nc  : constant Dual := (W * Expm1_Over_X (A) + Cos (Phi)) / Den;
         Ng  : constant Dual := Ng_Terzaghi (Phi, Table);
         Sc  : constant Real := (case Shape is when Continuous => 1.0, when others => 13.0 / 10.0);
         Sg  : constant Real :=
           (case Shape is when Continuous => 1.0, when Square => 4.0 / 5.0, when Circular => 3.0 / 5.0);
      begin
         return Assemble (C, X (2), X (3), X (4), [Nc, Nq, Ng], [K (Sc), One, K (Sg)]);
      end;
   end Terzaghi;

   -----------------------------------------------------------------------------------------
   --  Meyerhof

   function Meyerhof (X : Dual_Array) return Out_Rec is
      One : constant Dual := K (1.0);
   begin
      if not Nonneg (X (1).V) then
         return Bad ("c");
      elsif not Nonneg (X (2).V) then
         return Bad ("q");
      elsif not Nonneg (X (3).V) then
         return Bad ("gamma");
      elsif not Positive_Real (X (4).V) then
         return Bad ("b");
      elsif not (X (5).V >= X (4).V) then
         return Bad ("l");
      elsif not Nonneg (X (6).V) then
         return Bad ("df");
      elsif not Angle (X (7).V) then
         return Bad ("phi");
      elsif not Angle (X (8).V) then
         return Bad ("theta");
      elsif X (7).V > 0.0 and then X (8).V > X (7).V then
         return Bad ("theta");
      end if;
      declare
         B     : Dual renames X (4);
         L     : Dual renames X (5);
         Df    : Dual renames X (6);
         Phi   : Dual renames X (7);
         Theta : Dual renames X (8);
         Kk    : constant Dual := Df / B;
         Br    : constant Dual := (if abs L.V > Real'Last then K (0.0) else B / L);
         Inclined : constant Boolean := Theta.V > 0.0;
         Ic    : constant Dual := Powi (One - K (2.0 / Pi) * Theta, 2);
         Nc, Nq, Ng, Sc, Sq, Dc, Dq, Ig, Kp : Dual;
      begin
         if Phi.V = 0.0 then
            --  Table 5-6, undrained column: Nc = pi + 2 (5.14), Nq = 1, Ng = 0.
            N_Meyerhof_Hansen (Phi, Kp, Nq, Nc);
            Nq := One;
            Ng := K (0.0);
            Sc := One + K (1.0 / 5.0) * Br;
            Sq := One;
            Dc := One + K (1.0 / 5.0) * Kk;
            Dq := One;
            Ig := One;
         else
            N_Meyerhof_Hansen (Phi, Kp, Nq, Nc);
            Ng := (Nq - One) * Tan (K (7.0 / 5.0) * Phi);
            declare
               R : constant Dual := Sqrt (Kp);
            begin
               Sc := One + K (1.0 / 5.0) * Br * Kp;
               Sq := One + K (1.0 / 10.0) * Br * Kp;
               Dc := One + K (1.0 / 5.0) * Kk * R;
               Dq := One + K (1.0 / 10.0) * Kk * R;
               Ig := Powi (One - Theta / Phi, 2);
            end;
         end if;
         declare
            Sg : constant Dual := (if Inclined then One else Sq);
         begin
            --  Table 5-6, note A: no shape factors together with an inclined load.
            if Inclined then
               Sc := One;
               Sq := One;
               return Assemble (X (1), X (2), X (3), B, [Nc, Nq, Ng],
                                [Sc * Dc * Ic, Sq * Dq * Ic, Sg * Dq * Ig]);
            end if;
            return Assemble (X (1), X (2), X (3), B, [Nc, Nq, Ng], [Sc * Dc, Sq * Dq, Sg * Dq]);
         end;
      end;
   end Meyerhof;

   -----------------------------------------------------------------------------------------
   --  Brinch Hansen

   pragma Annotate (Gnatcheck, Exempt_On, "Metrics_Cyclomatic_Complexity",
                    "one branch for each bearing factor case of the published form");
   function Hansen (X : Dual_Array) return Out_Rec is
      One : constant Dual := K (1.0);
   begin
      if not Nonneg (X (1).V) then
         return Bad ("c");
      elsif not Nonneg (X (2).V) then
         return Bad ("q");
      elsif not Nonneg (X (3).V) then
         return Bad ("gamma");
      elsif not Positive_Real (X (4).V) then
         return Bad ("b");
      elsif not (X (5).V > 0.0) then
         return Bad ("l");
      elsif not Nonneg (X (6).V) then
         return Bad ("df");
      elsif not Angle (X (7).V) then
         return Bad ("phi");
      elsif not Positive_Real (X (8).V) then
         return Bad ("v");
      elsif not Nonneg (X (9).V) then
         return Bad ("h");
      elsif not Nonneg (X (10).V) then
         return Bad ("ca");
      elsif not Angle (X (11).V) then
         return Bad ("eta");
      elsif not Angle (X (12).V) then
         return Bad ("beta");
      end if;
      declare
         B    : Dual renames X (4);
         L    : Dual renames X (5);
         Df   : Dual renames X (6);
         Phi  : Dual renames X (7);
         V    : Dual renames X (8);
         H    : Dual renames X (9);
         Ca   : Dual renames X (10);
         Eta  : Dual renames X (11);
         Beta : Dual renames X (12);
         --  A strip has L infinite: B/L is 0 and the loads and the area are for one metre of length.
         Strip : constant Boolean := abs L.V > Real'Last;
         Area  : constant Dual := (if Strip then B else B * L);
         Br    : constant Dual := (if Strip then K (0.0) else B / L);
         --  k = Df/B for Df/B < 1, atan(Df/B) in radians otherwise (printed form).
         Ratio_Db : constant Dual := Df / B;
         Kk    : constant Dual := (if Ratio_Db.V < 1.0 then Ratio_Db else Atan (Ratio_Db));
         Half  : constant Dual := K (0.5);
      begin
         if Phi.V = 0.0 then
            --  Table 5-7: Nc = pi + 2, Nq = 1; the lumped factor of the c term is additive (Eq. 5-21).
            declare
               Nc    : constant Dual := K (Pi + 2.0);
               Ic    : Dual := K (0.0);
               Scale : constant Dual := K (Half_Pi + 1.0);
            begin
               if H.V > 0.0 then
                  if not (Area.V * Ca.V >= H.V) then
                     return Bad ("h");
                  end if;
                  Ic := Half - Half * Sqrt (One - H / (Area * Ca));
               end if;
               declare
                  Sc  : constant Dual := (if H.V > 0.0 then K (1.0 / 5.0) * Ic * Br else K (1.0 / 5.0) * Br);
                  Dc  : constant Dual := K (2.0 / 5.0) * Kk;
                  Psi : constant Dual := One + Sc + Dc - Ic - Eta / Scale - Beta / Scale;
               begin
                  return Assemble (X (1), X (2), X (3), B, [Nc, One, K (0.0)], [Psi, One, One]);
               end;
            end;
         end if;
         declare
            Kp, Nq, Nc : Dual;
         begin
            N_Meyerhof_Hansen (Phi, Kp, Nq, Nc);
            declare
               Tanp : constant Dual := Tan (Phi);
               Sinp : constant Dual := Sin (Phi);
               Ng   : constant Dual := K (3.0 / 2.0) * (Nq - One) * Tanp;
               --  Inclined load (Table 5-8), H along B.
               Den    : constant Dual := V + Area * Ca / Tanp;
               Hr     : constant Dual := H / Den;
               Base_Q : constant Dual := One - Half * Hr;
               Base_G : constant Dual := One - (K (7.0 / 10.0) - Eta / K (2.5 * Pi)) * Hr;
            begin
               if not (Base_Q.V > 0.0 and then Base_G.V >= 0.0) then
                  return Bad ("h");
               end if;
               declare
                  Iq : constant Dual := Powi (Base_Q, 5);
                  Ig : constant Dual := Powi (Base_G, 5);
                  Ic : constant Dual := (Iq * Nq - One) / (Nq - One);
                  --  Shape.
                  Sc : constant Dual := One + Br * (Nq / Nc) * Cos (Phi) * Ic;
                  Sq : constant Dual := One + Sinp * Br * Iq;
                  Sg : constant Dual := At_Least_D (One - K (2.0 / 5.0) * Br * Ig, 3.0 / 5.0);
                  --  Depth.
                  T  : constant Dual := One - Sinp;
                  T2 : constant Dual := T * T;
                  Dc : constant Dual := One + Kk * T2 * (Nq / Nc);
                  Dq : constant Dual := One + K (2.0) * Kk * Tanp * T2;
                  --  Base and ground.
                  Bq : constant Dual := Exp (-(K (2.0) * Eta * Tanp));
                  Bg : constant Dual := Exp (-(K (27.0 / 10.0) * Eta * Tanp));
                  Gq : constant Dual := Powi (One - Half * Tan (Beta), 5);
               begin
                  if not (Gq.V > 0.0) then
                     return Bad ("beta");
                  end if;
                  return Assemble (X (1), X (2), X (3), B, [Nc, Nq, Ng],
                                   [Sc * Dc * Ic, Sq * Dq * Iq * Bq * Gq, Sg * Ig * Bg * Gq]);
               end;
            end;
         end;
      end;
   end Hansen;
   pragma Annotate (Gnatcheck, Exempt_Off, "Metrics_Cyclomatic_Complexity");

   -----------------------------------------------------------------------------------------
   --  General form

   function General_Name (I : Positive) return String is
     (case I is
         when 1 => "c", when 2 => "q", when 3 => "gamma", when 4 => "b", when 5 => "nc",
         when 6 => "nq", when 7 => "ng", when 8 => "pc", when 9 => "pq", when others => "pg");

   function General (X : Dual_Array) return Out_Rec is
   begin
      for I in 1 .. 10 loop
         if not (if I = 4 then Positive_Real (X (I).V) else Nonneg (X (I).V)) then
            return Bad (General_Name (I));
         end if;
      end loop;
      return Assemble (X (1), X (2), X (3), X (4), [X (5), X (6), X (7)], [X (8), X (9), X (10)]);
   end General;

   -----------------------------------------------------------------------------------------
   --  Groundwater (derived from hydrostatic pressure)

   function Groundwater (X : Dual_Array; Which : Positive) return Out_Rec is
   begin
      if not Positive_Real (X (1).V) then
         return Bad ("gamma");
      elsif not Positive_Real (X (6).V) then
         return Bad ("unit_weight_water");
      elsif not (Is_Finite (X (2).V) and then X (2).V > X (6).V) then
         return Bad ("gamma_sat");
      elsif not Nonneg (X (3).V) then
         return Bad ("df");
      elsif not Positive_Real (X (4).V) then
         return Bad ("b");
      elsif not Nonneg (X (5).V) then
         return Bad ("dw");
      end if;
      declare
         Gamma : Dual renames X (1);
         Gsat  : Dual renames X (2);
         Df    : Dual renames X (3);
         B     : Dual renames X (4);
         Dw    : Dual renames X (5);
         Gw    : Dual renames X (6);
         Buoyant : constant Dual := Gsat - Gw;
         Surcharge, Weight : Dual;
      begin
         if Dw.V <= Df.V then
            Surcharge := Gamma * Dw + Buoyant * (Df - Dw);
            Weight := Buoyant;
         elsif Dw.V < Df.V + B.V then
            Surcharge := Gamma * Df;
            Weight := Buoyant + (Dw - Df) / B * (Gamma - Buoyant);
         else
            Surcharge := Gamma * Df;
            Weight := Gamma;
         end if;
         if Which = 1 then
            return Single (Surcharge, "surcharge");
         end if;
         return Single (Weight, "weight");
      end;
   end Groundwater;

   -----------------------------------------------------------------------------------------
   --  Factors of safety

   function Gross (X : Dual_Array) return Out_Rec is
   begin
      if not Nonneg (X (1).V) then
         return Bad ("q_ult");
      elsif not Positive_Real (X (2).V) then
         return Bad ("q_applied");
      end if;
      return Single (X (1) / X (2), "factor");
   end Gross;

   function Net (X : Dual_Array) return Out_Rec is
   begin
      if not Nonneg (X (1).V) then
         return Bad ("q_ult");
      elsif not Nonneg (X (3).V) then
         return Bad ("q0");
      elsif not (Is_Finite (X (2).V) and then X (2).V > X (3).V) then
         return Bad ("q_applied");
      end if;
      return Single ((X (1) - X (3)) / (X (2) - X (3)), "factor");
   end Net;

end Ricemath_Geotech.Bearing_Core;
