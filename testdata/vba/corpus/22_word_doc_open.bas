Option Explicit
Private Sub Document_Open()
    ThisDocument.Range(0, 0).InsertAfter "opened"
End Sub
