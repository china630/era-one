Option Explicit
' seed: yonkov-2018 #5 blanks→0 (anon; no For Each — parser For-range)
Public Sub FillBlanksWithZero()
    Dim i As Long
    For i = 1 To 50
        If Len(Sheets("Data").Cells(i, 1).Value) = 0 Then
            Sheets("Data").Cells(i, 1).Value = 0
        End If
    Next i
End Sub
