Option Explicit
Public Function NormalizeName(s As String) As String
    Dim t As String
    t = Trim(UCase(s))
    NormalizeName = Left(t, 32)
End Function
