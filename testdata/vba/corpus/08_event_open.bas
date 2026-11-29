Option Explicit
Private Sub Workbook_Open()
    Sheets("Data").Range("A1").Value = "opened"
End Sub
