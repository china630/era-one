Option Explicit
Public Sub FillColumn()
    Dim i As Long
    For i = 1 To 10
        Sheets("Data").Range("A" & i).Value = i
    Next i
End Sub
