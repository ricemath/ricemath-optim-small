Imports System
Imports RiceMath.OptimSmall

Module Example
    Sub Main()
        Dim options = OptimSmall.OptionsDefault()
        Dim r = OptimSmall.Golden(Function(x As Double) (x - 2) * (x - 2), 0.0, 5.0, options)
        Console.WriteLine("x = {0:F6}, value = {1:F6}", r.X, r.Value)
    End Sub
End Module
