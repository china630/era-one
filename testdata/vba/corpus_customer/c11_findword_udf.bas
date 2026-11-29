Option Explicit
' seed: yonkov-2018 #17 UDF intent (anon; PureLang helpers only)
Public Function FindWord(Source As String, Position As Integer) As String
    Dim s As String
    s = Trim(Source)
    If Position <= 0 Then
        FindWord = ""
    Else
        FindWord = Left(s, Position)
    End If
End Function
