Imports System
Imports System.Collections.Generic
Imports System.Globalization
Imports System.IO
Imports System.Linq
Imports System.Reflection
Imports System.Text.RegularExpressions
Imports RiceMath.OptimSmall

' Console tests for Visual Basic. The exit code is 1 when a test fails. Run from the repository root.
Module Program
    Private failures As Integer

    Function Main() As Integer
        Run("numbers only (golden replay)", AddressOf ReplayGolden)
        Run("single", AddressOf SingleForm)
        Run("array (cholesky)", AddressOf ArrayForm)
        Run("record (nnls)", AddressOf RecordForm)
        Run("value with standard deviation (curve value u)", AddressOf MeasuredForm)
        Run("rejected input", AddressOf Rejected)
        Run("page names", AddressOf PageNames)
        Console.WriteLine(If(failures = 0, "vb tests ok", "vb tests failed: " & failures))
        Return If(failures = 0, 0, 1)
    End Function

    Private Sub Run(name As String, test As Action)
        Try
            test()
            Console.WriteLine("ok: " & name)
        Catch e As Exception
            failures += 1
            Console.WriteLine("FAIL: {0}: {1}: {2}", name, e.GetType().Name, e.Message)
        End Try
    End Sub

    Private Sub Check(ok As Boolean, message As String)
        If Not ok Then Throw New InvalidOperationException(message)
    End Sub

    Private Function Num(s As String) As Double
        Return If(s = "-", Double.NaN, Double.Parse(s, CultureInfo.InvariantCulture))
    End Function

    Private Function List(s As String) As Double()
        If s.Length = 0 Then Return New Double() {}
        Return s.Split(","c).Select(Function(v) Double.Parse(v, CultureInfo.InvariantCulture)).ToArray()
    End Function

    Private Function Problem(name As String, x As Double) As Double
        Select Case name
            Case "parabola" : Return (x - 2) * (x - 2)
            Case "cosine" : Return Math.Cos(x)
            Case "exp_lin" : Return Math.Exp(x) - (2 * x)
            Case "recip" : Return x + (1 / x)
            Case "offset" : Return 1000 + ((x - 0.3) * (x - 0.3))
            Case "far" : Return (x - 1000.25) * (x - 1000.25)
            Case "edge" : Return x
            Case Else : Return Double.NaN
        End Select
    End Function

    ' Same rows and same bound as the C# replay of tests/fixtures/cases.tsv.
    Private Sub ReplayGolden()
        Dim rows As Integer = 0
        Dim eps As Double = Math.Pow(2, -52)
        For Each line In File.ReadLines("tests/fixtures/cases.tsv")
            If line.StartsWith("#", StringComparison.Ordinal) OrElse line.StartsWith("function" & vbTab, StringComparison.Ordinal) Then Continue For
            Dim c = line.Split(vbTab(0))
            Dim scalar = c(0) = "golden" OrElse c(0) = "brent_min"
            If Not scalar OrElse c(11) <> "-" OrElse Double.IsNaN(Problem(c(1), 0.5)) Then Continue For
            Dim o = OptimSmall.OptionsDefault()
            Dim xtol = Num(c(6))
            Dim ftol = Num(c(7))
            o = New Options(
                If(Double.IsNaN(xtol), o.XtolAbs, xtol),
                If(Double.IsNaN(xtol), o.XtolRel, xtol),
                If(Double.IsNaN(ftol), o.FtolAbs, ftol),
                If(Double.IsNaN(ftol), o.FtolRel, ftol),
                o.Gtol,
                o.MaxIter,
                If(Double.IsNaN(Num(c(8))), o.MaxEvals, CUInt(Num(c(8)))))
            Dim problemName = c(1)
            Dim f As Fn1 = Function(x As Double) Problem(problemName, x)
            Dim s = If(c(0) = "golden",
                OptimSmall.Golden(f, Num(c(3)), Num(c(4)), o),
                OptimSmall.BrentMin(f, Num(c(3)), Num(c(4)), o))
            Dim got = If(Integer.Parse(c(10), CultureInfo.InvariantCulture) = 0, s.X, s.Value)
            Dim want = Num(c(12))
            Dim bound = Num(c(15)) * Num(c(16)) * If(c(14) = "abs", 1.0, eps)
            Check(Math.Abs(got - want) <= bound, line & ": got " & got & " want " & want)
            rows += 1
        Next
        Check(rows > 20, "too few rows replayed: " & rows)
    End Sub

    Private Sub SingleForm()
        Dim s = OptimSmall.Golden(Function(x As Single) (x - 2.0F) * (x - 2.0F), 0.0F, 5.0F, OptimSmall.OptionsDefaultF32())
        Check(Math.Abs(s.X - 2.0F) < 0.001F, "single golden x " & s.X)
    End Sub

    Private Sub ArrayForm()
        Dim a As Double() = {4, 2, 2, 3}
        OptimSmall.CholeskyFactor(a, 2)
        Dim b As Double() = {8, 7}
        OptimSmall.CholeskySolve(a, 2, b)
        Check(Math.Abs((4 * b(0)) + (2 * b(1)) - 8) < 0.000000001, "cholesky solve row 1")
        Check(Math.Abs((2 * b(0)) + (3 * b(1)) - 7) < 0.000000001, "cholesky solve row 2")
    End Sub

    Private Sub RecordForm()
        Dim a As Double() = {1, 0, 0, 1}
        Dim r = OptimSmall.Nnls(a, 2, 2, New Double() {1, -1})
        Check(Math.Abs(r.X(0) - 1) <= 0.0000000001 AndAlso Math.Abs(r.X(1)) <= 0.0000000001, "nnls x")
        Check(Math.Abs(r.ResidualNorm - 1) <= 0.000000001, "nnls residual " & r.ResidualNorm)
    End Sub

    ' Same file and same tolerances as the C# replay of the value_u rows.
    Private Sub MeasuredForm()
        Dim rows As Integer = 0
        For Each line In File.ReadAllLines("tests/data/calibration_curves.tsv")
            If line.StartsWith("#", StringComparison.Ordinal) Then Continue For
            Dim c = line.Split(vbTab(0))
            If c(0) <> "value_u" Then Continue For
            Dim kind As Curve = If(c(1) = "logistic4", Curve.Logistic4, If(c(1) = "logistic5", Curve.Logistic5, Curve.MichaelisMenten))
            Dim p = List(c(2))
            Dim x = List(c(3))(0)
            Dim cov = List(c(6))
            Dim e = List(c(8))
            Dim r = OptimSmall.CurveValueU(kind, p, cov, x)
            Check(Math.Abs(r.Value - e(0)) <= (0.0000000000001 * Math.Abs(e(0))) + 0.00000000000001, "value " & r.Value & " vs " & e(0))
            Check(Math.Abs(r.Sd - e(1)) <= (0.000000001 * Math.Abs(e(1))) + 0.00000000000001, "sd " & r.Sd & " vs " & e(1))
            rows += 1
        Next
        Check(rows > 0, "no value_u rows replayed")
    End Sub

    Private Sub Rejected()
        Dim caught As OptimSmallException = Nothing
        Try
            OptimSmall.CholeskyFactor(New Double(2) {}, 2)
        Catch e As OptimSmallException
            caught = e
        End Try
        Check(caught IsNot Nothing, "no exception")
        Check(caught.Kind = ErrorKind.InvalidInput, "kind " & caught.Kind.ToString())
        Check(caught.Field.Length > 0 AndAlso caught.Reason.Length > 0, "field and reason are set")
    End Sub

    ' Each name of the page table must be a public method of the assembly.
    Private Sub PageNames()
        Dim text = File.ReadAllText("vb/README.md")
        Dim start = text.IndexOf("## Functions", StringComparison.Ordinal)
        Check(start >= 0, "no Functions section")
        Dim methods = GetType(OptimSmall).GetMethods(BindingFlags.Public Or BindingFlags.Static).Select(Function(m) m.Name).ToHashSet()
        Dim count As Integer = 0
        Dim missing As New List(Of String)
        For Each m As Match In Regex.Matches(text.Substring(start), "^\| `(\w+)`", RegexOptions.Multiline)
            count += 1
            If Not methods.Contains(m.Groups(1).Value) Then missing.Add(m.Groups(1).Value)
        Next
        Check(count > 40, "page lists only " & count & " functions")
        Check(missing.Count = 0, "not in the assembly: " & String.Join(", ", missing))
    End Sub
End Module
