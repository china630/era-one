Option Explicit
Public Sub FlagNegatives()
    Dim r As Long
    For r = 1 To 20
        If Cells(r, 1).Value < 0 Then
            Cells(r, 2).Value = "NEG"
        Else
            Cells(r, 2).Value = "OK"
        End If
    Next r
End Sub
