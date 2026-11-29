Option Explicit
' seed: macros.rar KillHiddenRows intent — clear "hidden" marker rows (anon)
Public Sub KillHiddenRows()
    Dim r As Long
    For r = 100 To 1 Step -1
        If Sheets("Data").Cells(r, 2).Value = "hidden" Then
            Sheets("Data").Cells(r, 1).ClearContents
            Sheets("Data").Cells(r, 2).ClearContents
        End If
    Next r
End Sub
