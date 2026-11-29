Option Explicit
Public Sub FillGrid()
    Dim r As Long, c As Long
    For r = 1 To 8
        For c = 1 To 4
            Sheets("Data").Cells(r, c).Value = r + c
        Next c
    Next r
End Sub
