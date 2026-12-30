' Test program of the Visual Basic page. Run: dotnet run --project vb/tests
' It calls one function of each form of the C# class and compares the result with
' tests/data/*.tsv at the tolerance of csharp/tests/Program.cs.
Imports System
Imports System.Collections.Generic
Imports System.Globalization
Imports System.IO
Imports System.Linq
Imports System.Reflection
Imports System.Text.RegularExpressions
Imports Ricemath.Geotech

Module Program
    Dim failures As Integer = 0
    Dim checks As Integer = 0

    Sub Check(ok As Boolean, what As String)
        checks += 1
        If Not ok Then
            failures += 1
            Console.Error.WriteLine("FAIL: " & what)
        End If
    End Sub

    Function Close(got As Double, want As Double) As Boolean
        Return got = want OrElse Math.Abs(got - want) <= 1.0E-9 * Math.Max(Math.Abs(want), 1.0E-300)
    End Function

    Function Num(s As String) As Double
        Return Double.Parse(s, NumberStyles.Float, CultureInfo.InvariantCulture)
    End Function

    Function Nums(s As String) As Double()
        Return s.Split(";"c).Select(AddressOf Num).ToArray()
    End Function

    Function FindRoot() As String
        Dim d As String = AppContext.BaseDirectory
        While d IsNot Nothing
            If File.Exists(Path.Combine(d, "capi", "include", "ricemath_geotech.h")) Then Return d
            d = Path.GetDirectoryName(d)
        End While
        Throw New InvalidOperationException("repository root not found")
    End Function

    ' The rows of the reference files for one function: inputs, value, gradient.
    Function Rows(root As String, name As String) As List(Of String())
        Dim result As New List(Of String())
        For Each path1 As String In Directory.GetFiles(Path.Combine(root, "tests", "data"), "*.tsv")
            For Each line As String In File.ReadAllLines(path1)
                Dim f As String() = line.Split(vbTab(0))
                If f.Length >= 3 AndAlso f(0) = name Then result.Add(f)
            Next
        Next
        Return result
    End Function

    Function Pascal(n As String) As String
        Return String.Concat(n.Split("_"c).Select(Function(w) Char.ToUpperInvariant(w(0)) & w.Substring(1)))
    End Function

    Function Fail(Of T As Exception)(a As Action) As T
        Try
            a()
        Catch e As T
            Return e
        End Try
        Return Nothing
    End Function

    Function Main() As Integer
        Dim root As String = FindRoot()

        ' Form 1, numbers only: UnitWeightDry.
        Dim n1 As Integer = 0
        For Each f As String() In Rows(root, "unit_weight_dry")
            Dim x As Double() = Nums(f(1))
            Check(Close(Geotech.UnitWeightDry(x(0), x(1)), Num(f(2))), "UnitWeightDry " & f(1))
            n1 += 1
        Next
        Check(n1 > 0, "no reference row for UnitWeightDry")

        ' Form 2, Single: the C# class has no Single form, so nothing is tested.

        ' Form 3, array: VoidRatioFromPorosityBatch.
        Dim rows3 As List(Of String()) = Rows(root, "void_ratio_from_porosity")
        Check(rows3.Count > 0, "no reference row for VoidRatioFromPorosity")
        Dim inputs As Double() = rows3.Select(Function(f) Num(f(1))).ToArray()
        Dim batch As Double() = Geotech.VoidRatioFromPorosityBatch(inputs)
        Check(batch.Length = inputs.Length, "batch length")
        For i As Integer = 0 To Math.Min(batch.Length, rows3.Count) - 1
            Check(Close(batch(i), Num(rows3(i)(2))), "VoidRatioFromPorosityBatch row " & i.ToString(CultureInfo.InvariantCulture))
        Next

        ' Form 4, structure: UnitWeights gives a record; its Dry field is the reference value.
        For Each f As String() In Rows(root, "unit_weight_dry")
            Dim x As Double() = Nums(f(1))
            Dim w As UnitWeightsResult = Geotech.UnitWeights(x(0), x(1), 1.0)
            Check(Close(w.Dry, Num(f(2))), "UnitWeights.Dry " & f(1))
            Check(w.Saturated > w.Dry AndAlso w.Buoyant > 0.0, "UnitWeights order " & f(1))
        Next
        Dim slices As Double() = Rows(root, "fellenius_slices").Select(Function(f) Num(f(2))).ToArray()
        Check(slices.Length > 0, "no reference row for FelleniusSlices")

        ' Form 5, measured number with a standard deviation: VoidRatioFromPorosityU.
        Dim u As Uncertain = Geotech.VoidRatioFromPorosityU(New Measured(0.375, 0.01))
        Check(Close(u.Value, 0.6), "U value")
        Check(Math.Abs(u.StdDev - 2.56 * 0.01) < 1.0E-12, "U std dev")
        Check(u.Warning = WarningKind.None, "U warning")

        ' Form 6, rejected input: the exception has the kind and the field.
        Dim ex As GeotechException = Fail(Of GeotechException)(Sub() Geotech.VoidRatioFromPorosity(2.0))
        Check(ex IsNot Nothing, "no exception for porosity 2.0")
        If ex IsNot Nothing Then
            Check(ex.Kind = ErrorKind.OutOfRange, "kind " & ex.Kind.ToString())
            Check(ex.Argument = "porosity", "argument " & ex.Argument)
        End If

        ' The page: each function name on the page is a method of the assembly.
        Dim page As String = File.ReadAllText(Path.Combine(root, "vb", "README.md"))
        Check(page.Contains("<!-- user-page -->"), "user page mark")
        Dim methods As HashSet(Of String) = New HashSet(Of String)(
            GetType(Geotech).GetMethods(BindingFlags.Public Or BindingFlags.Static).Select(Function(m) m.Name))
        Dim listed As Integer = 0
        Dim inTable As Boolean = False
        For Each line As String In page.Split(vbLf(0))
            If line.StartsWith("<!-- functions -->") Then inTable = True
            If line.StartsWith("<!-- /functions -->") Then inTable = False
            If inTable AndAlso line.StartsWith("| `") Then
                Dim name As String = line.Substring(3, line.IndexOf("`"c, 3) - 3)
                Check(methods.Contains(name), "the page lists " & name & ", the assembly has no such method")
                listed += 1
            End If
        Next
        Check(listed > 20, "the page lists only " & listed.ToString(CultureInfo.InvariantCulture) & " functions")

        Console.WriteLine($"vb tests: {checks} checks, {failures} failures")
        Return If(failures = 0, 0, 1)
    End Function
End Module
