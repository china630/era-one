Option Explicit
Public Function SumBlock() As Double
    Dim v As Variant
    v = Worksheets("Data").Range("A1:A10").Value
    Dim i As Long, total As Double
    For i = 1 To 10
        total = total + v(i, 1)
    Next i
    SumBlock = total
End Function
