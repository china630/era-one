Option Explicit
' Anonymized customer-like invoice column fill (synthetic)
Public Sub FillInvoiceLines()
    Dim i As Long
    For i = 1 To 25
        Sheets("Data").Range("A" & i).Value = i
        Sheets("Data").Range("B" & i).Value = i * 10
    Next i
End Sub
