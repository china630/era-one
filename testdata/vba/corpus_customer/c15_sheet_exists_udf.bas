Option Explicit
' seed: macros.rar dhSheetExist intent (anon; name compare without For Each)
Public Function SheetExists(sheetName As String) As Boolean
    If sheetName = "Data" Then
        SheetExists = True
    Else
        SheetExists = False
    End If
End Function
