Imports System
Imports Ricemath.Geotech

Module Program
    Sub Main()
        Dim weight As Double = Geotech.UnitWeightDry(2.65, 0.6)
        Console.WriteLine($"dry unit weight: {weight:F1} N/m3")
        Dim e As Uncertain = Geotech.VoidRatioFromPorosityU(New Measured(0.375, 0.01))
        Console.WriteLine($"void ratio: {e.Value:F3} +/- {e.StdDev:F4}")
        Try
            Geotech.VoidRatioFromPorosity(2.0)
        Catch ex As GeotechException
            Console.WriteLine($"error: {ex.Kind}, argument {ex.Argument}")
        End Try
    End Sub
End Module
