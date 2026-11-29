Option Explicit
' seed: yonkov-2018 #2 intent (unhide) — EOM v1 rewrite: clear marker col
Public Sub ShowHiddenRows()
    Dim r As Long
    For r = 1 To 50
        Sheets("Data").Cells(r, 3).Value = "visible"
    Next r
End Sub
