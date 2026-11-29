Option Explicit
Public Function Grade(score As Long) As String
    Select Case score
        Case Is >= 90
            Grade = "A"
        Case Is >= 75
            Grade = "B"
        Case Else
            Grade = "C"
    End Select
End Function
