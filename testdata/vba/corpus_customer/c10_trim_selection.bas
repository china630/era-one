Option Explicit
' seed: yonkov-2018 #7 Trim (anon; indexed)
Public Sub TrimTheSpaces()
    Dim i As Long
    For i = 1 To 100
        If Sheets("Data").Cells(i, 1).Value <> "" Then
            Sheets("Data").Cells(i, 1).Value = Trim(Sheets("Data").Cells(i, 1).Value)
        End If
    Next i
End Sub
