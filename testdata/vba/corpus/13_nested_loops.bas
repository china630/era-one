Option Explicit
Public Sub MatrixFill()
    Dim r As Long, c As Long
    For r = 1 To 5
        For c = 1 To 5
            Sheets("Data").Cells(r, c).Value = r * c
        Next c
    Next r
End Sub
