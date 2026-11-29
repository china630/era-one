Option Explicit
' seed: customer-like threshold flag (inspired by yonkov #10, no FormatConditions)
Public Sub FlagHighValues()
    Dim r As Long
    Dim threshold As Double
    threshold = 100
    For r = 1 To 40
        If Sheets("Data").Cells(r, 1).Value > threshold Then
            Sheets("Data").Cells(r, 2).Value = "HIGH"
        Else
            Sheets("Data").Cells(r, 2).Value = "ok"
        End If
    Next r
End Sub
