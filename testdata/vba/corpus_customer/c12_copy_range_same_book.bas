Option Explicit
' seed: yonkov-2018 #1 reduced — value copy same book (no Clipboard/PasteSpecial)
Public Sub CopyBlockToSheet()
    Dim r As Long
    For r = 4 To 15
        Sheets("Data").Cells(r, 5).Value = Sheets("Data").Cells(r, 2).Value
        Sheets("Data").Cells(r, 6).Value = Sheets("Data").Cells(r, 3).Value
    Next r
End Sub
