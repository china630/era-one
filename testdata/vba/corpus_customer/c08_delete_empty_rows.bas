Option Explicit
' seed: yonkov-2018 #3 UsedRange delete-empty intent (anon; indexed loop)
Public Sub DeleteEmptyRows()
    Dim iCounter As Long
    Dim lastRow As Long
    lastRow = 50
    For iCounter = lastRow To 1 Step -1
        If Sheets("Data").Cells(iCounter, 1).Value = "" Then
            Sheets("Data").Cells(iCounter, 1).ClearContents
        End If
    Next iCounter
End Sub
