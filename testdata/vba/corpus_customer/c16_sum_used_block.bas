Option Explicit
' seed: macros.rar UsedRange + WorksheetFunction.Max/Sum style (anon)
Public Function SumUsedColumn() As Double
    Dim total As Double
    Dim i As Long
    Dim lastRow As Long
    lastRow = Sheets("Data").UsedRange.Rows.Count
    total = 0
    For i = 1 To lastRow
        total = total + Sheets("Data").Cells(i, 1).Value
    Next i
    SumUsedColumn = total
End Function
