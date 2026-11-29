Option Explicit
Public Sub Orchestrate()
    Call HelperA
    Call HelperB(42)
End Sub
Private Sub HelperA()
End Sub
Private Sub HelperB(x As Long)
    Dim y As Long
    y = x + 1
End Sub
