Option Explicit
Private Declare Function GetSystemMetrics Lib "user32" (ByVal nIndex As Long) As Long
Public Sub ShowScreenWidth()
    MsgBox GetSystemMetrics(0)
End Sub
