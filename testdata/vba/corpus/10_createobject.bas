Option Explicit
Public Sub RunShell()
    Dim sh As Object
    Set sh = CreateObject("WScript.Shell")
    sh.Run "notepad.exe", 1, False
End Sub
